---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-133
  type: story                      # epic | story | task | bug | chore
  cycle: build  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: S                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: null          # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: null             # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: []                # every verify outcome, oldest first, appended by
                                   #   `just advance-cycle` each time the spec leaves verify.
                                   #   verify_verdict keeps only the LAST one, so a spec sent
                                   #   back and then approved read as "approved": irradiance's
                                   #   field showed 1 pushback where its handoffs showed 5.

project:
  id: PROJ-007
  stage: STAGE-035
repo:
  id: irradiance

handoff:
  from_agent: claude-opus-5-6  # from .repo-context tier_map.design (DEC-005)
  to_agent: claude-opus-5                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: 2027-01-01

references:
  decisions: [DEC-112, DEC-111, DEC-110, DEC-109, DEC-090, DEC-081, DEC-075, DEC-073]                    # [DEC-NNN, DEC-MMM]
  constraints: [no-panics-on-untrusted-input, oracle-must-be-shown-red, test-before-implementation, provenance-recorded-per-algorithm]                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-081, SPEC-102, SPEC-103, SPEC-104, SPEC-105, SPEC-132]                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-104]                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-035's <capability>". Optional; null is acceptable.
value_link: "A re-wrapped DNG keeps the camera profile its source carries"

# Self-reported AI cost per cycle. Each cycle (design, build, verify,
# ship) appends one entry to sessions[]. Totals are computed at ship.
# Record a REAL tokens_total for metered cycles (build/verify) — the agent
# that runs the cycle writes it from its own interface (/cost, the API
# usage object, or its tool's report). Only un-metered main-loop cycles
# (design/ship) may be null-with-note. `just cost-audit` enforces this on
# shipped specs. See AGENTS.md §4 and docs/cost-tracking.md. interface:
# claude-code | claude-ai | api | ollama | other.
cost:
  # Optional PREDICTION of the total tokens this spec will take, set at
  # design. Never a gate — its only job is to be compared with the actual
  # below (`just calibration`), so you learn whether you systematically
  # under- or over-estimate. null = didn't predict.
  tokens_estimate: 18000000
  sessions:
    - cycle: design
      agent: claude-opus-5-6
      interface: claude-code
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2027-01-01
      notes: "Main-loop design in the PROJ-007 orchestrating session, which also shipped SPEC-102 to SPEC-104. It cannot be split from that work, so it is not metered here; STAGE-035's orchestration_cost names it at the stage close."
  totals:
    tokens_total: 0
    estimated_usd: 0
    session_count: 1
---

# SPEC-133: The camera profile as typed options: name, copyright, embed policy, tables and tone curve

> **Designed 2027-01-01 (DEC-112).** Sized **S**: eight fields and thirteen tags, on the
> patterns and oracles SPEC-103 and SPEC-104 built. Added to the outline:
> `BaselineExposureOffset` and `DefaultBlackRender`. A mono write may carry everything but the
> two hue/saturation tables.

## Context

Fourth spec of STAGE-035 (PROJ-007), split from SPEC-104 (DEC-111 item 1). A source file's
camera profile sits beside its colour matrices, and the writer drops it. Another raw converter
then renders the re-wrapped file with a different look. Five of the seven held colour files
outside the `-PB` set carry profile tags; no held mono file does.

dng_validate misses most mistakes in these tags, so it cannot be the only oracle here.

## Goal

A caller can pass the eight options of DEC-112 item 1. The values are written exactly as given
and read back bit for bit. Input that a reader could not use is refused. A write that gives
none of them is byte-identical to `main`'s.

## Inputs

- **Files to read:**
  - `src/dng/write.rs`: the module docs ("Raw-image tags" at `:77`, "Colour tags", "Tags not
    written" at `:213`, the checks' order), `WriteOptions` (`:342`) and its `Default`,
    `CfaPattern::new` (`:558`), the `Value` enum (`:878`), `SLOTS` (`:991`), `plan`'s step 6b
    (`:1214`) and its entry array (`:1428`), `check_no_color_tags` (`:1684`),
    `check_noise_profile` (`:1816`) and `is_ascii_field` (`:1862`);
  - `src/write_types.rs`: `WriteInputError` and its `Display`;
  - `src/ifd.rs`: `TAG_BASELINE_EXPOSURE_OFFSET` (`:216`) and `Sensor::baseline_exposure_ev`.
- **Decisions:** DEC-112 (this spec's), DEC-111 items 3 and 4, DEC-110, DEC-109 items 2 and 3,
  DEC-090 item 6, DEC-081 §2 and §3, DEC-075 §9, DEC-073.
- **Tests to read:** `tests/dng_write_raw_tags.rs` and `tests/dng_write_raw_tags_corpus.rs`
  (the pattern to follow), `tests/dng_write_alloc.rs`, and in `tests/support/`:
  `dng_write_cfa.rs`, `dng_write_oracle.rs`, `dng_write_fuzz.rs`, `held_colour.rs`.
- **Corpus and tools:** the ten held colour DNGs (`FILES` in `tests/support/held_colour.rs`),
  dng_validate 1.7.1 and exiftool, gated as SPEC-104 has them. Nothing read or derived from a
  `-PB` file may be committed (PATCH-008).

## Outputs

- **`src/dng/write.rs`:** the eight fields with their defaults, `ProfileHueSatMap` and
  `ProfileLookTable` with `new`, thirteen more slots (`SLOTS` 66 → 79), the checks, whatever
  `Value` variants they need, and the docs (Design §4).
- **`src/write_types.rs`:** six reasons at the **end** of `WriteInputError` (Design §3).
  `RationalInvalid`'s and `ColorTagWithoutCfa`'s docs name the new fields.
- **Tests:** `tests/dng_write_profile.rs` (new, tier A), `tests/dng_write_profile_corpus.rs`
  (new, tier B and tool-gated), and the support, alloc and fuzz files extended.
- **Docs:** `CHANGELOG.md` `[Unreleased]` and one `docs/provenance-ledger.md` row (class 1).

## Design

### 1. The fields and types

DEC-112 items 1 and 2 are the contract: names, tags, types, counts and order within a tag.

### 2. Placement in the IFD

Ascending tag order, in the fixed array:
- 50936 to 50942 between `ProfileCalibrationSignature` (50932) and `ForwardMatrix1` (50964);
- 50981 and 50982 between `ForwardMatrix2` (50965) and `OpcodeList1` (51008);
- 51107 to 51110 between `NoiseProfile` (51041) and `DefaultUserCrop` (51125).

The writer has no `FLOAT` today, so `Value::byte_len` must learn that a `FLOAT` is 4 bytes. The
version tags do not change: the pins below are clean in dng_validate with the
`DNGBackwardVersion` the current rule gives.

### 3. Checks and order

**Step 4b, without a CFA.** `ColorTagWithoutCfa { field }`:
- `"ProfileHueSatMapDims"` between `ProfileCalibrationSignature` and `ForwardMatrix1`;
- `"ProfileLookTableDims"` last, after `ForwardMatrix2`.

With a CFA, step 4b does not look at the profile.

**Step 6b, in tag order** (between `BestQualityScale` and `NoiseProfile`, but for the offset):

| Tag | Checks, first failure wins |
|---|---|
| `ProfileName` | `ProfileTextInvalid { field }` |
| `ProfileHueSatMap` | `ProfileTableDimsInvalid { field: "ProfileHueSatMapDims" }`; then `data_1`'s count and its values; then, unless it is empty, `data_2`'s count and its values |
| `ProfileToneCurve` | when not empty: fewer than 2 points, `ProfileToneCurveLength { actual }`; then `ProfileToneCurveInvalid { index }` |
| `ProfileCopyright` | `ProfileTextInvalid { field }` |
| `ProfileLookTable` | as the hue/saturation map, with `"ProfileLookTableDims"` and `"ProfileLookTableData"` |
| `NoiseProfile` | unchanged |
| `BaselineExposureOffset` | a zero denominator, `RationalInvalid { field }` |
| `DefaultUserCrop` | unchanged |

- A table's count is `ProfileTableCount { field, dims, actual }`, in entries, with `field` the
  data tag's name. It carries `dims` and not the product, because three `u32`s can overflow a
  `u64`. Multiply with checks: an overflow is a mismatch.
- A table's values are `ProfileTableInvalid { field, index }`, where `index` counts entries.
- The curve's `index` is the first point that holds a value that is not finite, or whose x is
  not above the x before it.
- `ProfileEmbedPolicy`, both encodings and `DefaultBlackRender` have no check.

### 4. Docs

- The module docs gain a "Camera profile" section after "Colour tags": the thirteen rows,
  DEC-112 item 6's list (as the ones we know of), and item 7's two warnings. The order
  paragraph gains the new checks. "Tags not written" names DEC-112 item 8's tags.
- `profile_embed_policy` explains its four values. `profile_tone_curve` has the HDR warning.
- The type docs give the entry order with a short example.

## Implementation Context

*Measured 2027-01-01 against `main` at 1cce5f1, with dng_validate 1.7.1, exiftool, and an
independent Python builder outside the repo.*

**What the held files carry,** all in IFD0. `-PB` files are not listed.

| File | Tags |
|---|---|
| Canon 5D3, Pixel 4a | `ProfileName`, `ProfileHueSatMapDims` (90, 30, 1) with both data tags, `ProfileEmbedPolicy` 0, `ProfileCopyright`, `ProfileLookTableDims` (36, 8, 16) with its data |
| Pixel 3a, Pixel 7 Pro | `ProfileName`, `ProfileEmbedPolicy` 0 |
| Leica M10 | `ProfileName` (ending in spaces), `ProfileLookTableDims` (3, 2, 1) with its data, `ProfileLookTableEncoding` 0 |
| Nikon D300S, Leica Q2, and the four held mono files | none |

- Every string is `ASCII`. Every table value is finite, and every zero-saturation entry has a
  value scale of exactly 1. The hue shifts are often negative.
- So no held file outside the `-PB` set covers the tone curve, `ProfileHueSatMapEncoding`, the
  offset, the black render or UTF-8 text. The synthetic pins do.
- Design §3's table, curve and text checks refuse none of the ten held colour files.

**The held re-wraps.** The builder re-wrapped the ten colour files with their own profile tags
at all three framings. All 30 meet DEC-090 item 6's bar: clean at `StandardCrop`, exactly the
four padding warnings at the other two.

**dng_validate, one fault at a time** (a 64×48 synthetic file, over a clean CFA base and a clean
mono base; the same on both unless noted):

| Input | Result |
|---|---|
| Name empty, with trailing spaces, of 2000 bytes, or UTF-8 as `BYTE` or as `ASCII` | clean |
| A `BYTE` name without its NUL | Warning |
| Dimensions without data; data without dimensions; an encoding without a table; `Data2` without `Data1` | clean |
| A data count that does not match the dimensions | Warning |
| One saturation division | clean |
| A table value that is NaN or negative, or a hue shift of 720 | clean |
| A zero-saturation entry with a value scale of 2 | Warning with a CFA, clean on mono |
| Encoding 1, for 2.5-D and 3-D tables; encoding 7; embed policy 4; black render 7 | clean |
| A tone curve with one point, or with an odd count | Warning |
| A tone curve whose x repeats or falls, holds a NaN, passes 1, starts at 0.1 or ends at 0.5 | clean |
| `BaselineExposureOffset` as `SRATIONAL`, ±7/10 or 1/0 | clean |
| `BaselineExposureOffset` as `RATIONAL` | Warning |
| Every tag at once, with both illuminants | clean with a CFA |

**Pre-registered bytes.** The builder first reproduced the mono pin (`fb81830e…`), C1, C2, C3
and D1 byte for byte. Each new pin is one of those plus the listed options:

| Pin | Options | MD5 | Length | dng_validate |
|---|---|---|---|---|
| F1 | D1 plus every option below the table | `3aa22a5d60479c175116969a8b4d9048` | 1976 | four padding warnings |
| F2 | C2 plus `profile_name` empty; a hue/saturation map of dims 1, 2, 1 with `data_1` (0, 1, 1), (12.5, 0.75, 1.25) alone; `profile_embed_policy` 0; a look table of dims 3, 2, 1 with six entries (0, 1, 1) and encoding 0 | `f9bea8abff11a364dfc9ef104570b5f1` | 976 | clean |
| F3 | the mono pin plus `profile_name` "Mono"; `profile_tone_curve` (0, 0), (1, 1); `profile_embed_policy` 0; `profile_copyright` "(c) 2027", a line feed, "irradiance"; `baseline_exposure_offset` 2/6; `default_black_render` 0 | `55f3b3ae8ca433bbcbf4ab6c8a4e6f94` | 670 | clean |

F1's options:
- `profile_name` "Probe" and two spaces; `profile_copyright` "© 2027 irradiance", so a `BYTE`;
- a hue/saturation map of dims 2, 2, 1 and encoding 0, with `data_1`
  (0, 1, 1), (12.5, 0.75, 1.25), (0, 1, 1), (−30, 1.5, 0.5) and `data_2`
  (0, 1, 1), (−4.25, 1.125, 0.875), (0, 1, 1), (60, 0.25, 2);
- a look table of dims 1, 2, 2 and encoding 1, with
  (0, 1, 1), (5, 0.5, 1.5), (0, 1, 1), (−7.5, 2, 0.625);
- `profile_tone_curve` (0, 0), (0.25, 0.375), (1, 1); `profile_embed_policy` 3;
- `baseline_exposure_offset` −7/10; `default_black_render` 1.

irradiance reads all three back with no malformed tag, and the two offsets as −7/10 and 2/6. F1
develops to exactly D1's output and F2 to C2's. exiftool reads every value of all three,
including the ©.

## Acceptance Criteria

Thresholds are pre-registered here. A miss is reported, never fixed by moving a pin or
widening a bound.

- [ ] **AC1. Nothing else moves (tier A and B).** Every existing byte pin and every existing
  writer test passes unedited, bar the moves listed below.
- [ ] **AC2. The tag table (tier A).** Each option alone adds exactly its own rows of DEC-112
  item 1, by tag, type, count and value, on a CFA write and (bar the two tables) on a mono
  one, at each framing. With every tag the writer can emit at once, IFD0 is in ascending order.
- [ ] **AC3. Pre-registered bytes (tier A).** F1, F2 and F3 give the MD5s and lengths above.
- [ ] **AC4. Round trip (tier A).** `check_round_trip`, extended with the eight options, finds
  no mismatch at each framing for a CFA and a mono write, and `malformed_tags` is empty.
  `Expected` is derived from the inputs, never from the writer. Every `f32` is compared by its
  bits; the values include `-0.0`, a subnormal and `f32::MAX`. A 90 × 30 × 1 map with both
  tables and a 36 × 8 × 16 look table, every entry distinct, round-trip. The reader reports a
  wrong type and a count that is not whole entries, points or dimensions, and a red-proof shows
  each.
- [ ] **AC5. Refusals and order (tier A).**
  - Every check of Design §3 is reached and typed, and each is a `CallerError`. `written_len`
    and `write_into` return the same error.
  - One chained fixture holds a fault in every step 6b tag at once, the older ones included, and
    fixing each in turn exposes the next, in §3's order. The no-CFA chain gains the two tables.
  - Dimensions are refused for hue 0, saturation 0 and 1, and value 0, with the data length
    that the product would ask for. Dimensions of `u32::MAX` three times give a typed
    `ProfileTableCount` and no panic.
  - Counts are refused one entry short and one long, for each of the three data tags. NaN and
    both infinities are refused in each of an entry's three places, the last entry included.
  - The curve is refused for one point, for a repeated and a falling x at the last point, and for
    a value that is not finite in x and in y.
  - Text is refused for a NUL at the start, middle and end, and at 1025 bytes. It is written at
    1024 bytes, counted in bytes and not characters.
  - Every input of DEC-112 item 6 still writes, and so do a negative scale and a curve that
    passes 1.
- [ ] **AC6. The develop (tier A).** F1 develops through `develop_color_into` to D1's bytes and
  F2 to C2's. F3 develops to the mono pin's. F1's `baseline_exposure_offset` reads back as
  −7/10.
- [ ] **AC7. Held files (tier B, skip loudly by name).** Each of the ten colour files is written
  at each framing with every one of the thirteen tags it carries. Every tag reads back equal to
  the source's numbers and bytes.
  - The set of tags found in each non-`-PB` file equals the table above, so a helper that finds
    nothing fails.
  - Red-proof: one changed byte in a written `ProfileHueSatMapData2`, and one in a
    `ProfileName`, are each reported.
- [ ] **AC8. dng_validate (env-gated, tier B for the held files).** F1 to F3 and every AC7
  output meet DEC-090 item 6's bar exactly.
- [ ] **AC9. exiftool (tool-gated).** It reads F1's and F3's tags back: the numbers within 1e-6
  relative, the strings exactly, the © included.
- [ ] **AC10. Allocation, determinism, panics, semver.**
  - A write with every option, and each new refusal, allocates nothing.
  - Two writes into differently filled buffers give identical bytes.
  - The fuzz target decodes all eight options and asserts on `Ok` that each reads back
    unchanged. Every committed seed still decodes to the case it did. One new seed has the full
    set, and one reaches each new reason. It runs clean for 60 seconds.
  - `just semver-check-offline 0.3.2 minor` reports additions only, and `just wasm-check`
    passes.

## Failing Tests

Written first. Each is seen to fail against `main` (the new fields do not exist, so most do
not compile).

- **`tests/dng_write_profile.rs`** (new, tier A): `ac2_each_option_adds_only_its_own_tags`,
  `ac3_pre_registered_profile_bytes`, `ac4_the_profile_round_trips`,
  `ac4_the_reader_reports_a_malformed_profile`, `ac5_every_profile_refusal_is_typed`,
  `ac5_profile_checks_run_in_tag_order`, `ac5_shape_only_inputs_still_write`,
  `ac6_the_profile_does_not_change_the_develop`, `ac10_profile_write_is_deterministic`.
- **`tests/dng_write_profile_corpus.rs`** (new): one test per held file for AC7 and AC8, so they
  run in parallel, plus `ac7_red_proof_a_changed_byte_is_reported`,
  `ac8_dng_validate_accepts_the_pins` and `ac9_exiftool_reads_the_profile`.
- **`tests/dng_write_alloc.rs`:** `ac10_profile_write_allocates_nothing`.

**Rule-clause map** (each mutant must turn a test red; order mutants first):

| Clause (DEC-112) | Test | Mutant it catches |
|---|---|---|
| 3 step 6b order | ac5 order | the copyright before the map; the look table after the noise profile; the offset before the noise profile, or after the user crop |
| 3 order within a table | ac5 order | the count before the dimensions; the values before the count; `data_2` before `data_1` |
| 3 tables need a CFA | ac5, no-CFA chain | written on mono; the map checked after `ForwardMatrix1`; the tone curve refused on mono (F3) |
| 3 dimensions | ac5 | saturation 1 accepted; hue 0 or value 0 accepted; hue 1 refused (F2); hue and saturation swapped |
| 3 table length | ac5 | one long accepted; the product in wrapping `u32`; `data_2` unchecked; counted in numbers |
| 3 table values | ac5, ac4 | infinity accepted; only the first entry, or the first place, checked; a negative value or `-0.0` refused |
| 3 curve | ac5 | one point accepted; a repeated x accepted; y compared and not x; the last point unchecked; x above 1 refused |
| 4 text | ac5, ac3 | a NUL accepted; 1025 bytes accepted; length in characters; © refused |
| 4 text type | ac3 (F1, F3), ac2 | UTF-8 written as `ASCII`; 7-bit text as `BYTE`; the NUL left out of a `BYTE` count; a line feed making it a `BYTE` |
| 5 offset type | ac2, ac3 | written as `RATIONAL`; a negative value refused; 2/6 reduced |
| 2 entry order | ac3, ac4 | the three numbers of an entry, or a point's x and y, swapped |
| 1 types and counts | ac2 | a dimension as `SHORT`; a count in entries; a policy or an encoding as `SHORT` |
| 1 placement | ac2 ascending | 50937 before 50936; 50981 before 50965; 51109 before 51041 |
| 1 absent writes nothing | ac1, ac2, F2 | a default policy of 0; an empty `Data2` tag; an encoding of 0 when `None` |
| 1 every framing | ac2 | the profile written only under `StandardCrop` |
| 6 still written | ac5 still-write | any of item 6's inputs refused |

**Moved assertions** (pre-approved):
- `tests/dng_write_cfa.rs::ac2_every_tag_at_once_stays_in_ascending_order` gains the thirteen
  tags in its options and its list.
- `tests/dng_write_raw_tags.rs::ac5_raw_tag_checks_run_in_tag_order` and
  `tests/dng_write_colour.rs::ac5_colour_checks_run_in_tag_order` may gain steps for the new
  checks. No existing step is dropped or reordered.
- `tests/support/dng_write_oracle.rs`: `Expected` and `check_round_trip` gain the eight options.
- `tests/support/dng_write_fuzz.rs`'s layout table and `tests/dng_write.rs`'s seed test gain
  rows, and the seed test's count goes up by the new seeds. No existing row changes.

## Non-Goals

- Applying a profile, or reading one into `Sensor`.
- DEC-112 item 8's tags.
- Judging a value beyond Design §3, or enforcing an embed policy.
- A public builder from a parsed file (SPEC-105).

## Notes for the Implementer

- New reasons go at the **end** of `WriteInputError`, or the semver gate fails (signal
  `new-variants-go-at-the-end-of-a-published-enum`). Run that gate early.
- `WriteInputError` derives `Eq`, so no reason may hold an `f32`.
- The fuzz format's raw-tag flags word uses bits 0 to 8. Use bit 9 to announce one more flags
  word, with the eight options after the raw-image tags. Check that no committed seed sets it.
  The fuzz `Case` derives `Eq`, so hold each `f32` as its `u32` bits.
- The reader has no `FLOAT` accessor. Read the bytes through `Container::payload` and the
  container's byte order, as `units` in `tests/support/dng_write_oracle.rs` does. It must
  report left-over values, which is what SPEC-104's FU-2 was about.
- F2's empty name is one NUL, stored inline.
- A `-PB` file's tags are compared at run time only. Print "equal" or "differs", never a value
  or which tags it carries.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — <answer>

2. **Does any template, constraint, or decision need updating?**
   — <answer — if yes but not done this session, record it in
   `/guidance/signals.yaml`: `type: lesson` (with its N-count) for a recurring
   coding pattern, `type: process-debt` for tooling/process friction. A close
   then forces the decision. See `docs/signals.md`.>

3. **Is there a follow-up spec I should write now before I forget?**
   — <answer>

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — <one word>
   *(Runtime/operational defects — the escape-prone class — only exist once the
   artifact meets its real host. `escaped` here is a signal to strengthen the
   §12 behavioral pre-flight for that surface.)*

5. **What can a user do now that they couldn't before?** — one sentence,
   before → after; quote the confirming number if one exists, name the outcome
   if not. Write `none` if this spec has no user-visible outcome — that is a
   real, greppable result, not a blank. This is the line a downstream work-log's
   `impact` field is transcribed from, and both halves are already written above
   (## Context is the before, ## Goal is the after): confirm the prediction,
   don't reconstruct it from memory.
   — <answer | none>
