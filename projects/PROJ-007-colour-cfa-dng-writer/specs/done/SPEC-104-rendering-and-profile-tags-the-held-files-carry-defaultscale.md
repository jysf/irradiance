---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-104
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: S                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: S             # stamped at ship: what it ACTUALLY took, same scale.
                                   #   Expected-vs-actual drift is what `just calibration` reads.
  verify_verdict: approved  # approved | punch-list | rejected — the OUTCOME of the verify
                                   #   cycle, stamped by `just advance-cycle` when the spec leaves
                                   #   verify (same three verdicts Prompt 4 already returns).
                                   #   Recorded in front-matter, not just prose, so "verify never
                                   #   rejects anything" stops being a hunch and becomes a number.
  verify_rounds: [approved]  # every verify outcome, oldest first, appended by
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
  decisions: [DEC-111, DEC-109, DEC-090, DEC-081, DEC-077, DEC-075, DEC-074, DEC-073]                    # [DEC-NNN, DEC-MMM]
  constraints: [no-panics-on-untrusted-input, oracle-must-be-shown-red, test-before-implementation, provenance-recorded-per-algorithm]                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-081, SPEC-102, SPEC-103, SPEC-105, SPEC-132, SPEC-133]                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-103]                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-035's <capability>". Optional; null is acceptable.
value_link: "A re-wrapped DNG keeps the raw-image tags its source carries, colour or mono"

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
      notes: "Main-loop design in the PROJ-007 orchestrating session, which also shipped SPEC-102 and SPEC-103. It cannot be split from that work, so it is not metered here; STAGE-035's orchestration_cost names it at the stage close."
    - cycle: build
      handoff: HANDOFF-277
      agent: claude-opus-5-6
      interface: other
      basis: transcript
      tokens_total: 5904305
      estimated_usd: 6.00
      duration_minutes: 34
      recorded_at: 2027-01-01
      notes: "Re-summed after the session ended, 2027-01-01, over transcript 6b77f34b-6347-4a2e-91ea-c78e3d447df7.jsonl: 26 unique message.ids, largest output each, all claude-opus-5-6, plus one compaction call logged beside it. Input 1,787, cache-creation 405,300 (all 1-hour), cache-read 5,413,906, output 83,312, priced at the rates HANDOFF-214 records. The handback's 5,461,365 tokens and 5.82 USD were a live floor; duration is the handback's. PR 558, squash-merged as 0141b4f."
    - cycle: verify
      handoff: HANDOFF-278
      agent: claude-opus-5-6
      interface: other
      basis: transcript
      tokens_total: 9598947
      estimated_usd: 4.92
      duration_minutes: 20
      recorded_at: 2027-01-01
      notes: "Re-summed after the session ended, 2027-01-01, over transcript 46b28b06-412a-4f2e-821d-30ad7b1265f5.jsonl: 39 unique message.ids, largest output each, all claude-opus-5-6, no compaction. Input 80, cache-creation 258,913 (all 1-hour), cache-read 9,290,611, output 49,343, priced at the rates HANDOFF-214 records. The handback's 8,062,286 tokens and 4.49 USD were a live floor; duration is the handback's. Approved at f3a94c2, one round, FU-1 to FU-3; PR 560, whose commits reached main in the ship PR."
    - cycle: ship
      agent: claude-opus-5-6
      interface: claude-code
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2027-01-01
      notes: "Main-loop ship in the PROJ-007 orchestrating session, which also designed this spec and started its build and verify. It cannot be split from that work, so it is not metered here; STAGE-035's orchestration_cost names it at the stage close."
  totals:
    tokens_total: 15503252
    estimated_usd: 10.92
    session_count: 4
shipped_at: 2027-01-01
---

# SPEC-104: The raw-image tags the held files carry, as typed options

> **Designed 2027-01-01 (DEC-111).** Split, as the outline allowed. This spec keeps the nine
> tags that describe the raw image. The camera-profile tags moved to SPEC-133. Sized **S**:
> nine fields, one rule each, and oracles that SPEC-102 and SPEC-103 mostly built. Changed
> from the outline:
> - `LinearizationTable`, `RawDataUniqueID` and `DefaultUserCrop` are in;
> - all but `BayerGreenSplit` also work for a mono write.
>
> **Corrected at the ship, 2027-01-01.** DEC-111 item 6 now settles when a source's
> `RawDataUniqueID` may be copied: only when all of its raw samples are written, unchanged
> (FU-1). Item 4's list of values dng_validate complains about is wider, and is no longer
> given as complete (FU-3). The held-file test still copies the ID under every framing,
> because it checks that a given value is kept, not whether copying it is right.

## Context

Third spec of STAGE-035 (PROJ-007). After SPEC-103 a re-wrapped colour file develops like its
source, but it still loses tags that other raw converters read: the pixel scales, the
anti-alias hint, the noise profile, the user crop and the capture's unique ID. Each of the
seven held colour files outside the `-PB` set, and each of the four held mono cameras,
carries at least one of them.

## Goal

A caller can pass all nine tags of DEC-111 item 2, for a colour or a mono plane. The values
are written exactly as given and read back bit for bit. A write that gives none of them is
byte-identical to `main`'s.

## Inputs

- **Files to read:**
  - `src/dng/write.rs`: the module docs (the hints at `:47`, "Tags not written" at `:179`),
    `WriteOptions` (`:306`) and its `Default`, the `Value` enum, `SLOTS` (`:867`), `plan`'s
    step 6b (`:1094`), `check_no_color_tags` (`:1515`), `unsigned_hint` (`:1719`) and the
    entry array;
  - `src/write_types.rs`: `WriteInputError` and its `Display`;
  - `src/ifd.rs`: `linearization_table` (`:948`, read at `:2704`), `Container::payload`
    (`:1424`) and `Container::rationals` (`:1569`).
- **Decisions:** DEC-111 (this spec's), DEC-109 items 2 and 3, DEC-090 item 6, DEC-081 §3,
  DEC-077 §2, DEC-075 §9, DEC-074, DEC-073. DEC-110 (proposed, PR 554) for `NoiseFunction`.
- **Tests to read:** `tests/dng_write_colour.rs`, `tests/dng_write_colour_corpus.rs`,
  `tests/dng_write_corpus.rs` (the mono files and `source_hint`), `tests/dng_write_alloc.rs`,
  and in `tests/support/`: `dng_write_cfa.rs`, `dng_write_oracle.rs`, `dng_write_fuzz.rs`,
  `held_colour.rs`.
- **Corpus and tools:** the ten held colour DNGs (`FILES` in `tests/support/held_colour.rs`)
  and the four held mono DNGs (the list at `tests/dng_write_corpus.rs:96`), dng_validate
  1.7.1 and exiftool, gated as SPEC-103 has them. No value read or derived from a `-PB` file
  may be committed (PATCH-008).

## Outputs

- **`src/ifd.rs`:** `NoiseFunction`, unless SPEC-132 has already landed it (DEC-111 item 8).
- **`src/dng/write.rs`:** the nine fields with their defaults (`&[]` or `None`), nine more
  slots (`SLOTS` 57 → 66), the checks, whatever `Value` variants they need, and the docs
  (Design §4).
- **`src/write_types.rs`:** four reasons at the **end** of `WriteInputError` (Design §3), and
  `RationalInvalid`'s and `ColorTagWithoutCfa`'s docs name the new fields.
- **Tests:** `tests/dng_write_raw_tags.rs` (new, tier A),
  `tests/dng_write_raw_tags_corpus.rs` (new, tier B and tool-gated), and the support, alloc
  and fuzz files extended.
- **Docs:** `CHANGELOG.md` `[Unreleased]` and one `docs/provenance-ledger.md` row (class 1).

## Design

### 1. The fields

DEC-111 item 2's table is the contract: names, tags, types, counts and order within a tag.

### 2. Placement in the IFD

Ascending tag order, in the fixed array:
- 50712 between `CFALayout` (50711) and `BlackLevelRepeatDim` (50713);
- 50718 between `WhiteLevel` (50717) and `DefaultCropOrigin` (50719);
- 50733 between `BaselineSharpness` (50732) and `LinearResponseLimit` (50734);
- 50738 and 50739 between `CameraSerialNumber` (50735) and `CalibrationIlluminant1` (50778);
- 50780 and 50781 between `CalibrationIlluminant2` (50779) and `ActiveArea` (50829);
- 51041 between `OpcodeList2` (51009) or `OpcodeList3` (51022) and 51125, which is last.

`DefaultUserCrop` is written only under `Framing::StandardCrop`. The other eight are written
under every framing. The writer has no `SHORT` slice and no `DOUBLE` today, so
`Value::byte_len` must learn that a `DOUBLE` is 8 bytes. A two-entry table is 4 bytes and is
stored inline. The version tags do not change: the pins below are clean in dng_validate with
the `DNGBackwardVersion` the current rule gives.

### 3. Checks and order

**Step 4b, without a CFA.** `BayerGreenSplit`, when `Some` (whatever its value), is
`ColorTagWithoutCfa { field: "BayerGreenSplit" }`, between `AsShotNeutral` and
`CalibrationIlluminant1`.

**Step 6b, in tag order:**

| Tag | Checks, first failure wins |
|---|---|
| `LinearizationTable` | when not empty: 2 to 65536 entries, else `LinearizationTableLength { actual }` |
| `DefaultScale` | each part in turn: `RationalInvalid` |
| `BaselineExposure`, `BaselineNoise`, `BaselineSharpness`, `LinearResponseLimit` | unchanged |
| `AntiAliasStrength`, `ShadowScale`, `BestQualityScale` | `RationalInvalid` |
| `NoiseProfile` | when not empty: 1 function or one per colour plane, else `NoiseProfileCount { planes, actual }`; then each function finite, scale above 0, offset at least 0, else `NoiseProfileInvalid { index }` |
| `DefaultUserCrop` | the four values, `RationalInvalid`; then the bounds, `DefaultUserCropInvalid` |

- "Colour planes" is `plane_color.len()` with a CFA and 1 without.
- `index` counts functions, not numbers. `WriteInputError` derives `Eq`, so it cannot hold
  the `f64`.
- The bounds are compared by cross-multiplying in `u64`. Each part is below 2^31, so no
  product overflows.
- `BayerGreenSplit` with a CFA, and `RawDataUniqueID`, have no check.

### 4. Docs

- The module docs' hint paragraph becomes a short "Raw-image tags" section with the nine
  rows, the values of DEC-111 item 4 that dng_validate complains about, and the order.
- `linearization_table`: irradiance refuses to develop such a file, and the levels are in
  linearised units.
- `default_user_crop`: fractions of the default crop, written only under `StandardCrop`.
- `raw_data_unique_id`: when to copy a source's ID and when not to (DEC-111 item 6).

## Implementation Context

*Measured 2027-01-01 against `main` at 98b8590, with dng_validate 1.7.1 and an independent
Python builder outside the repo.*

**What the held files carry.** The source's raw IFD is read first, then IFD0. `-PB` files
are not listed.

| File | Tags |
|---|---|
| Canon 5D3, Pixel 4a, Pixel 7 Pro | `DefaultScale`, `BayerGreenSplit`, `AntiAliasStrength`, `ShadowScale`, `BestQualityScale`, `RawDataUniqueID`, `NoiseProfile` |
| Pixel 3a | the same seven and `DefaultUserCrop` |
| Nikon D300S | `DefaultScale`, `BestQualityScale` |
| Leica M10 | `BayerGreenSplit`, `AntiAliasStrength`, `DefaultUserCrop` |
| Leica Q2 | `BayerGreenSplit`, `AntiAliasStrength`, `BestQualityScale`, `RawDataUniqueID`, `DefaultUserCrop` |
| Leica M Typ 246 (mono) | `AntiAliasStrength`, `ShadowScale`, `RawDataUniqueID` |
| Leica M Monochrom (mono) | `AntiAliasStrength` |
| Leica Q2 Monochrom (mono) | `AntiAliasStrength`, `BestQualityScale`, `RawDataUniqueID`, `DefaultUserCrop` |
| Pentax K-3 III Monochrome | `DefaultScale`, `AntiAliasStrength` |

- The 5D3's `NoiseProfile` has 1 function and the Pixels' have 3. The Pixel 3a has it in IFD0
  only.
- No held file carries `LinearizationTable`, so only the synthetic pins cover it.
- Values that a too-strict check would refuse: `AntiAliasStrength` 0/1 (M10, Typ 246), and a
  `DefaultUserCrop` that starts at 0/10000 (M10) or 0/5584 (Q2).

**The held re-wraps.** The builder re-wrapped all ten colour files and all four mono files
with their own tags from this list, at all three framings: 42 files. Every one meets DEC-090
item 6's bar. The mono files are clean at every framing. The colour files are clean at
`StandardCrop` and give exactly the four padding warnings at the other two.

**dng_validate, one tag at a time** (a 64×48 synthetic file, over a CFA base and a mono base
that are both clean):

| Value | Result |
|---|---|
| `DefaultScale` 1, 1 or 2, 1; `BestQualityScale` 1 or 2 | clean |
| `DefaultScale` holding 0/1 or 1/0; `BestQualityScale` 0 or 1/2 | Error |
| `AntiAliasStrength` 0 or 1/0; `ShadowScale` 1 | clean |
| `AntiAliasStrength` 2; `ShadowScale` 0 | Warning |
| `BayerGreenSplit` 500 or 2^32 − 1 | clean with a CFA, Warning on mono |
| `RawDataUniqueID`, any bytes, all zero included | clean |
| `NoiseProfile` with 1, 2 or 3 functions | clean, on mono too |
| `NoiseProfile` with a zero or negative scale, a negative offset, or a NaN | Warning |
| `DefaultUserCrop` whole or inner | clean |
| `DefaultUserCrop` inverted, or past 1 | Error |
| `DefaultUserCrop` holding 0/0 | clean |
| `LinearizationTable` with 256 or 65536 entries, falling values included | clean |
| `LinearizationTable` with 1 entry | Error |

So dng_validate does not catch a wrong function count or a zero denominator in several tags.
The tier A refusal tests carry those.

**Pre-registered bytes.** The builder first reproduced the mono pin (`fb81830e…`), C1, C2, C3
and D1 byte for byte. Each new pin is one of those plus the listed options:

| Pin | Options | MD5 | Length | dng_validate |
|---|---|---|---|---|
| E1 | D1 plus `default_scale` 3/2, 1/1; `bayer_green_split` 500; `anti_alias_strength` 7/10; `shadow_scale` 4/5; `best_quality_scale` 5/4; the ID below; `noise_profile` (2.5e-4, 1.5e-7), (1.25e-4, 0), (3.75e-4, 2.5e-7); and `default_user_crop` 1/4, 1/8, 3/4, 7/8, which must **not** be written | `f96e19ae60246c61dd20c3ff2b8abd39` | 1780 | four padding warnings |
| E2 | C2 plus `linearization_table` 0, 1000, 8000, 30000, 65535; `bayer_green_split` 0; `noise_profile` (2.5e-4, 1.5e-7); `default_user_crop` 1/4, 1/8, 3/4, 7/8 | `f20526eaf79c93419efb62d00c95c033` | 878 | clean |
| E3 | the mono pin plus `linearization_table` 0, 65535; `default_scale` 3/2, 1/1; `anti_alias_strength` 0/1; `shadow_scale` 4/5; `best_quality_scale` 5/4; the ID; `noise_profile` (2.5e-4, 1.5e-7); `default_user_crop` 0/1, 0/1, 1/1, 1/1 | `341df5aca582bb8f7536c24a3b435730` | 748 | clean |

The ID is the 16 bytes `A0` to `AF`. The mono pin is the first MD5 at
`tests/dng_write.rs:2289`.

irradiance reads all three back with no malformed tag. E1 develops to exactly D1's output.
E2 and E3 return their tables, and the develop refuses both with `UnsupportedTag` 50712.

## Acceptance Criteria

Thresholds are pre-registered here. A miss is reported, never fixed by moving a pin or
widening a bound.

- [ ] **AC1. Nothing else moves (tier A and B).** Every existing mono and CFA byte pin and
  every existing writer test passes unedited, bar the moves listed below.
- [ ] **AC2. The tag table (tier A).** Each option alone adds exactly its own row of DEC-111
  item 2, by tag, type, count and value, on a CFA write and (bar `BayerGreenSplit`) on a mono
  one, at each framing. `DefaultUserCrop` adds a row only under `StandardCrop`. With every tag
  the writer can emit at once, IFD0 is in ascending order.
- [ ] **AC3. Pre-registered bytes (tier A).** E1, E2 and E3 give the MD5s and lengths above.
- [ ] **AC4. Round trip (tier A).** `check_round_trip`, extended with the nine fields, finds
  no mismatch at each framing for a CFA and a mono write, and `malformed_tags` is empty.
  `Expected` is derived from the inputs, never from the writer. Every `f64` is compared by its
  bits, and one offset is `-0.0`. A 65536-entry table round-trips.
- [ ] **AC5. Refusals and order (tier A).**
  - Every check of Design §3 is reached and typed, and each is a `CallerError`.
    `written_len` and `write_into` return the same error.
  - One chained fixture holds a fault in every step 6b tag at once, the four existing hints
    included, and fixing each in turn exposes the next, in §3's order. It starts from a fault
    in step 6a and ends at a fault in step 6c. The no-CFA chain gains `BayerGreenSplit`.
  - `DefaultUserCrop` is refused when inverted or empty in either axis, when past 1 in either
    axis, and at every framing. Two fixtures need the cross-multiplication: 1/3 to 3/10, and
    1/2 to 2/4.
  - `NoiseProfile` is refused for 2 functions with a CFA and 3 on mono, and for a zero,
    negative, NaN or infinite scale or offset where the rule says so. The faulty function is
    the last of three in at least one case.
  - These still write: every value of DEC-111 item 4; `AntiAliasStrength` 0/1; a user crop of
    2147483646/2147483647 to 2147483647/2147483647; `BayerGreenSplit` 0 and 2^32 − 1; an
    all-zero ID; a falling table.
- [ ] **AC6. The develop (tier A).** E1 develops through `develop_color_into` to the same
  bytes as D1. E2 (colour) and E3 (mono) are refused with `UnsupportedTag { tag: 50712 }`.
- [ ] **AC7. Held files (tier B, skip loudly by name).** Each of the ten colour and four mono
  files is written at each framing with every one of the nine tags it carries, read from the
  source's raw IFD, then its IFD0. Every tag reads back equal to the source's numbers.
  - `DefaultUserCrop` is present only at `StandardCrop`.
  - The set of tags found in each non-`-PB` file equals the table above, so a helper that
    finds nothing fails.
  - Red-proof: one changed byte in a written `NoiseProfile`, and one in a
    `RawDataUniqueID`, are each reported.
- [ ] **AC8. dng_validate (env-gated, tier B for the held files).** E1 to E3 and every AC7
  output meet DEC-090 item 6's bar exactly. Mono outputs are clean at every framing.
- [ ] **AC9. exiftool (tool-gated).** It reads E1's and E3's tags back: the numbers within
  1e-6 relative, the ID as `A0A1…AF`.
- [ ] **AC10. Allocation, determinism, panics, semver.**
  - A write with every option, and each new refusal, allocates nothing.
  - Two writes into differently filled buffers give identical bytes.
  - The fuzz target decodes all nine options and asserts on `Ok` that each reads back
    unchanged. Every committed seed still decodes to the case it did. One new seed has the
    full set, and one reaches each new reason. It runs clean for 60 seconds.
  - `just semver-check-offline 0.3.2 minor` reports additions only, and `just wasm-check`
    passes.

## Failing Tests

Written first. Each is seen to fail against `main` (the new fields do not exist, so most do
not compile).

- **`tests/dng_write_raw_tags.rs`** (new, tier A): `ac2_each_option_adds_only_its_own_tag`,
  `ac3_pre_registered_raw_tag_bytes`, `ac4_raw_tags_round_trip`,
  `ac5_every_raw_tag_refusal_is_typed`, `ac5_raw_tag_checks_run_in_tag_order`,
  `ac5_shape_only_inputs_still_write`, `ac6_raw_tags_do_not_change_the_develop`,
  `ac6_a_linearization_table_is_refused_by_the_develop`,
  `ac10_raw_tag_write_is_deterministic`.
- **`tests/dng_write_raw_tags_corpus.rs`** (new): one test per held file for AC7 and AC8, so
  they run in parallel, plus `ac7_red_proof_a_changed_byte_is_reported`,
  `ac8_dng_validate_accepts_the_pins` and `ac9_exiftool_reads_the_raw_tags`.
- **`tests/dng_write_alloc.rs`:** `ac10_raw_tag_write_allocates_nothing`.

**Rule-clause map** (each mutant must turn a test red; order mutants first):

| Clause (DEC-111) | Test | Mutant it catches |
|---|---|---|
| 3 step 6b order | ac5 order | `DefaultScale` checked after `BaselineExposure`; the noise values before the count; the user crop before the noise profile |
| 3 order against neighbours | ac5 order | a new check before the strings, or after the EXIF block |
| 3 `BayerGreenSplit` needs a CFA | ac5, no-CFA chain | written on mono; `Some(0)` treated as not given; checked after the illuminants |
| 3 table length | ac5, ac4 | 1 accepted; 65536 refused; 65537 accepted |
| 3 rationals | ac5 | a zero denominator or a negative part accepted; only the first of 2 or 4 checked |
| 3 zero numerator is legal | ac5 still-write, ac7 (M10) | 0/1 refused |
| 3 noise count | ac5 | 2 accepted with a CFA; 3 accepted on mono; 1 refused with a CFA (E2) |
| 3 noise values | ac5, ac4 | infinity accepted; a zero offset or `-0.0` refused; only the first function checked; `index` counting numbers |
| 3 user crop bounds | ac5 | numerators compared alone (1/3 to 3/10); equal edges accepted; past 1 accepted; one axis unchecked; products taken in `u32` |
| 5 user crop framing | ac2, ac3 (E1) | written at `FullSensor`; not checked there |
| 2 types and counts | ac2, ac3 | the table as LONG; `NoiseProfile` as FLOAT; the ID as UNDEFINED; `BayerGreenSplit` as SHORT |
| 2 inline and out-of-line | ac3 (E2, E3) | a two-entry table stored out of line; the next value left on an odd offset |
| 2 order within a tag | ac3 | the two scales swapped; offset before scale; left before top |
| 2 placement | ac2 ascending | 50712 after 50713; 50738 before 50735; 51041 before 51022 |
| 2 as given | ac4 | a rational reduced (E3's 0/1 cannot show it, the round trip uses 2/4); `-0.0` written as `0.0` |
| 2 absent writes nothing | ac1, ac2 | a default `DefaultScale` of 1, 1 written |
| 7 develop refuses the table | ac6 | none in the writer: this pins DEC-077 §2's behaviour for the docs |

**Moved assertions** (pre-approved):
- `tests/dng_write_cfa.rs::ac2_every_tag_at_once_stays_in_ascending_order` gains the nine
  tags in its options and its list.
- `tests/dng_write_colour.rs::ac5_colour_checks_run_in_tag_order`: the no-CFA chain gains a
  `BayerGreenSplit` step.
- `tests/support/dng_write_oracle.rs`: `Expected` and `check_round_trip` gain the nine fields.
- `tests/support/dng_write_fuzz.rs`'s layout table and `tests/dng_write.rs`'s seed test gain
  rows. No existing row changes.

## Non-Goals

- The camera-profile tags (SPEC-133).
- Reading any of these tags into `Sensor` (`NoiseProfile` is SPEC-132), or applying one.
- Developing a file with a `LinearizationTable`.
- `LensInfo`, `MakerNoteSafety`, `NoiseReductionApplied` and `ChromaBlurRadius`.
- Judging a value beyond Design §3. A public builder from a `Sensor` (SPEC-105).

## Notes for the Implementer

- New reasons go at the **end** of `WriteInputError`, or the semver gate fails (signal
  `new-variants-go-at-the-end-of-a-published-enum`). Run that gate early.
- Check `git log origin/main -- src/ifd.rs` for SPEC-132 first. If `NoiseFunction` is there,
  use it. If not, add it exactly as DEC-110 item 2 has it (derives `Debug, Clone, Copy,
  PartialEq`, both fields public, not `#[non_exhaustive]`), and nothing else of SPEC-132's.
- The fuzz format's colour flags word uses bits 0 to 9. Use bit 10 to announce one more flags
  word, with the nine options after the existing colour tags. Check that no committed seed
  sets it. The fuzz `Case` derives `Eq`, so hold each `f64` as its `u64` bits.
- The reader has no `DOUBLE` accessor. In tests, read the bytes through `Container::payload`
  and the container's byte order.
- A `-PB` file's tags are compared at run time only. Print "equal" or "differs", never a
  value or which tags it carries.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Settle what a caller may say with a tag, as well as how it is written. DEC-111 item 6 said
   "the source's raw data" without asking whether a cut file still holds it, although two of the
   three framings cut. The build had to fill the gap, and filled it with a guess.

2. **Does any template, constraint, or decision need updating?**
   — `DEC-111` is accepted at this ship with items 4 and 6 corrected. One new signal,
   `a-stacked-verify-pr-can-merge-into-a-dead-branch`.

3. **Is there a follow-up spec I should write now before I forget?**
   — No. SPEC-133 and SPEC-105 are already framed, and all three follow-ups are fixed here.
   `DEC-111`'s consequences now tell SPEC-105 when it may copy the ID, and that a source's user
   crop needs its default crop.

4. **Where was the worst defect caught?**
   — verify
   *(FU-1, advice in the public docs that the decision did not support. No written byte and no
   check was wrong.)*

5. **What can a user do now that they couldn't before?**
   — Before, a re-wrapped DNG lost the pixel scales, anti-alias hint, noise profile, user crop
   and raw-data ID that other converters read. After, a caller can write all nine tags for a
   colour or a mono plane, and all fourteen held files keep every one they carry, number for
   number (the user crop under `StandardCrop`, by design).

## Follow-ups

| id | finding | disposition |
|---|---|---|
| `FU-1` | The docs said a cut to the active area keeps a source's `RawDataUniqueID` valid, which `DEC-111` item 6 did not settle | `fixed` at ship: item 6 now allows a copy only when all the raw samples are written, unchanged, and `src/dng/write.rs` and `CHANGELOG.md` say the same. Text only |
| `FU-2` | The test reader `read_raw_tags` ignored half a noise function | `fixed` at ship: an odd count is an error. `ac4_an_odd_noise_profile_count_is_reported` was seen to fail on the old reader |
| `FU-3` | Two loose sentences in the "Raw-image tags" docs | `fixed` at ship: the docs name `BayerGreenSplit` and `DefaultUserCrop` as the exceptions, and give dng_validate's complaints as the known ones, widened to what the verify measured. `DEC-111` item 4 too |
