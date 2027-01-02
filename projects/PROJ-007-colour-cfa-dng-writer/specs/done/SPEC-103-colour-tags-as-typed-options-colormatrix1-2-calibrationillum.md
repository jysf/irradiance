---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-103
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
  created_at: 2026-12-31

references:
  decisions: [DEC-109, DEC-090, DEC-078, DEC-076, DEC-073, DEC-075, DEC-081, DEC-099]                    # [DEC-NNN, DEC-MMM]
  constraints: [no-panics-on-untrusted-input, oracle-must-be-shown-red, test-before-implementation, provenance-recorded-per-algorithm]                  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-102, SPEC-085, SPEC-089, SPEC-104, SPEC-105]                # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-102]                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-035's <capability>". Optional; null is acceptable.
value_link: "A re-wrapped colour DNG develops like its source, not only validates"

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
  tokens_estimate: 15000000
  sessions:
    - cycle: design
      agent: claude-opus-5-6
      interface: claude-code
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-31
      notes: "Main-loop design in the PROJ-007 orchestrating session, which also refreshed and shipped SPEC-102. It cannot be split from that work, so it is not metered here; STAGE-035's orchestration_cost names it at the stage close."
    - cycle: build
      handoff: HANDOFF-274
      agent: claude-opus-5-6
      interface: other
      basis: transcript
      tokens_total: 6900342
      estimated_usd: 6.53
      duration_minutes: 24
      recorded_at: 2027-01-01
      notes: "Re-summed after the session ended, 2027-01-01, over transcript ffad4050-a577-4a76-979b-aa9cb3627855.jsonl: 30 unique message.ids, largest output each, all claude-opus-5-6, plus one compaction call logged beside it. Input 1,795, cache-creation 423,785 (all 1-hour), cache-read 6,381,967, output 92,795, priced at the rates HANDOFF-214 records. The handback's 6,317,790 tokens and 6.11 USD were a live floor; duration is the handback's. PR 553, squash-merged as 17b2cbd."
    - cycle: verify
      handoff: HANDOFF-276
      agent: claude-opus-5-6
      interface: other
      basis: transcript
      tokens_total: 12288874
      estimated_usd: 6.66
      duration_minutes: 19
      recorded_at: 2027-01-01
      notes: "Re-summed after the session ended, 2027-01-01, over transcript a72bdcbe-b7a2-4acd-8373-a0724b82fc81.jsonl: 48 unique message.ids, largest output each, all claude-opus-5-6, plus one compaction call logged beside it. Input 1,887, cache-creation 370,134 (all 1-hour), cache-read 11,850,897, output 65,956, priced at the rates HANDOFF-214 records. Includes a later turn that merged main into the verify branch. The handback's 9,609,795 tokens and 5.36 USD were a live floor; duration is the handback's. Approved at 51a92b5, one round, FU-1 to FU-3; PR 555, squash-merged as e18d999."
    - cycle: ship
      agent: claude-opus-5-6
      interface: claude-code
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2027-01-01
      notes: "Main-loop ship in the PROJ-007 orchestrating session, which also designed this spec and started its build and verify. It cannot be split from that work, so it is not metered here; STAGE-035's orchestration_cost names it at the stage close."
  totals:
    tokens_total: 19189216
    estimated_usd: 13.19
    session_count: 4
shipped_at: 2027-01-01
---

# SPEC-103: The remaining colour tags as typed options, so that a re-wrapped colour DNG develops like its source

> **Designed 2026-12-31 (DEC-109).** Not split. Sized **S**: ten fields, no new error
> reason, and oracles that SPEC-102 mostly built. Changed from the outline:
> - `ColorMatrix1` and `AsShotNeutral` shipped in SPEC-102;
> - `AsShotWhiteXY` is left out (DEC-109 item 4);
> - no raw digest is written (DEC-109 item 5);
> - develop equality has one measured exception, at `FullActiveArea` (DEC-109 item 6).
>
> **Corrected at the ship, 2027-01-01.** The exception is wider than this spec says (FU-1). It
> applies near the active area's edge under either framing that cuts, and can reach past 3 rows
> and columns. DEC-109 item 6 has the corrected rule. The Goal, Design §4 and the clause map keep
> the original wording. The measurements below and AC7 are about the ten held files and stand.
> DEC-109 item 3 is also corrected (FU-2); the dng_validate table below was right.

## Context

Second spec of STAGE-035 (PROJ-007). SPEC-102 writes a Bayer plane with `ColorMatrix1` and
`AsShotNeutral`. That satisfies dng_validate, but the develop also reads the second
illuminant's matrix, the forward matrices and the camera calibration. Without them, a
re-wrap of each of the ten held colour files develops differently in almost every pixel.

## Goal

A caller can pass every colour tag the develop reads. The values are written exactly as
given, and a held colour DNG re-wrapped with them develops through `develop_color_into` to
the same bytes as its source, except in the outermost 3 rows and columns in the one case
DEC-109 item 6 names. A write that gives none of the new options is byte-identical to `main`'s.

## Inputs

- **Files to read:**
  - `src/dng/write.rs`: the module docs, `WriteOptions` (`:247`) and its `Default`, the
    constants, `SLOTS`, `plan`'s step "4a, 4b", `check_color_tags`, and the entry array;
  - `src/write_types.rs`: `WriteInputError` (docs only change);
  - `src/ifd.rs`: the reader's shape rules, `ifd0_colour_rationals` (`:2211`) and
    `ifd0_signature` (`:2244`);
  - `src/color.rs`: `resolve_calibration` and `dual_illuminant` (`:4148`), for what the
    develop does with each tag.
- **Decisions:** DEC-109 (this spec's), DEC-090, DEC-078 §7, DEC-076, DEC-073, DEC-075 §9,
  DEC-081 §2, DEC-099.
- **Tests to read:** `tests/dng_write_cfa.rs`, `tests/dng_write_cfa_corpus.rs`,
  `tests/dng_write_alloc.rs`, `tests/support/dng_write_cfa.rs`,
  `tests/support/dng_write_oracle.rs`, `tests/support/dng_write_fuzz.rs`.
- **Corpus and tools:** the ten held colour DNGs (`FILES` in
  `tests/dng_write_cfa_corpus.rs`), dng_validate 1.7.1 and exiftool, gated as SPEC-102 has
  them. No value read or derived from a `-PB` file may be committed (PATCH-008).

## Outputs

- **`src/dng/write.rs`:** the ten fields of DEC-109 item 1 with their defaults (`&[]` or
  `None`), ten more slots (`SLOTS` 47 → 57), the extended step 4b, and the docs (Design §4).
- **`src/write_types.rs`:** rustdoc only. `RationalInvalid`, `ColorTagCount` and `ColorTagWithoutCfa`
  name the longer list of fields. No new reason.
- **Tests:** `tests/dng_write_colour.rs` (new, tier A), `tests/dng_write_colour_corpus.rs`
  (new, tier B and tool-gated), and the support, alloc and fuzz files extended.
- **Docs:** `CHANGELOG.md` `[Unreleased]`, one `docs/provenance-ledger.md` row (class 1),
  and the README's Bayer paragraph if it lists the colour options.

## Design

### 1. The fields

DEC-109 item 1's table is the contract: names, tags, types and counts. "Colours" is
`plane_color.len()`, 3 for everything accepted today.

### 2. Placement in the IFD

Ascending tag order, in the fixed array:
- 50722, 50723, 50724 and 50727 between `ColorMatrix1` (50721) and `AsShotNeutral` (50728);
- 50778 and 50779 between `CameraSerialNumber` (50735) and `ActiveArea` (50829);
- 50931, 50932, 50964 and 50965 between `MaskedAreas` (50830) and `OpcodeList1` (51008).

No new `Value` variant is needed: `SRationals`, `Rationals`, `Short` and `Ascii` cover them.
The version tags do not change (DEC-099): a file with the full set and a
`DNGBackwardVersion` of 1.1.0.0 is clean in dng_validate.

### 3. Checks and order (step 4b, all in tag order)

Without a CFA, the first given tag is `ColorTagWithoutCfa { field }`, in this order:
`ColorMatrix1`, `ColorMatrix2`, `CameraCalibration1`, `CameraCalibration2`,
`AnalogBalance`, `AsShotNeutral`, `CalibrationIlluminant1`, `CalibrationIlluminant2`,
`CameraCalibrationSignature`, `ProfileCalibrationSignature`, `ForwardMatrix1`,
`ForwardMatrix2`. An illuminant or a signature counts as given when it is `Some`, whatever
its value.

With a CFA, in the same order:

| Tag | Checks, first failure wins |
|---|---|
| `ColorMatrix1` | `MissingColorMatrix`, count, zero denominator (unchanged) |
| `ColorMatrix2`, `ForwardMatrix1/2` | when not empty: count 3 × colours, zero denominator |
| `CameraCalibration1/2` | when not empty: count colours × colours, zero denominator |
| `AnalogBalance` | when not empty: count colours, then both parts of every value positive |
| `AsShotNeutral` | unchanged |
| `CalibrationIlluminant1/2` | none |
| `CameraCalibrationSignature`, `ProfileCalibrationSignature` | when `Some`: printable ASCII, at most 1024 bytes |

Everything before step 4b and after it is unchanged.

### 4. Docs

The module docs' CFA table gains the ten rows, and the checks paragraph gains the new
order. A short "Colour tags" section says:
- values are written as given and only their shape is checked;
- the four inputs of DEC-109 item 3, and what dng_validate says about each;
- the develop applies `CameraCalibration1/2` only when the two signatures are equal, and an
  absent signature counts as empty;
- `AsShotWhiteXY` and both raw digests are never written. "Tags not written" names all
  three.

`Framing::FullActiveArea`'s docs say that the outermost 3 rows and columns can develop
differently from a source that stores pixels outside its active area.

## Implementation Context

*Measured 2026-12-31 against `main` at f56fb15, with dng_validate 1.7.1, in a throwaway
crate and an independent Python builder outside the repo. The probe wrote each re-wrap with
today's writer, added the remaining colour tags to the parsed sensor, and compared the
develops.*

**Develop equality.** "Full set" is every colour tag the source has. The source is
developed with its own crop for `StandardCrop`, and with the whole active area as its crop
for the other two framings.

| Files | `FullSensor` | `FullActiveArea` | `StandardCrop` |
|---|---|---|---|
| Canon 5D3 | equal | differs in 33,402 of 22,430,520 pixels, all in the outermost 3 rows and columns | equal |
| Nikon D300S | equal | differs in 7,201 of 12,389,760 pixels, all in the right-hand 3 columns | equal |
| Pixel 3a, 4a and 7 Pro, Leica M10 and Q2, and the three `-PB` files | equal | equal | equal |

- The 5D3 stores pixels outside its active area at the top (80 rows), left (122 columns) and
  right (2 columns), and the D300S stores 32 columns to the right.
  The Q2 stores 32 columns to the right as well and is still equal. Its develop takes the
  lens-warp path; the reason was not traced.
- Written by today's writer (`ColorMatrix1` and `AsShotNeutral` only), every file differs
  from its source at every framing, in over 99% of the pixels of the seven files that are
  not `-PB`.

**Which mistakes the held files can show** (`StandardCrop`, non-`-PB` files):

| Mistake | Develop changes on |
|---|---|
| `ColorMatrix2` missing | all seven |
| the two colour matrices, or the two illuminants, swapped | all seven |
| `ForwardMatrix1/2` swapped or missing | 5D3, Pixel 4a (the only ones with them) |
| `CameraCalibration1/2` swapped | Pixel 4a, Pixel 7 Pro |
| `CameraCalibration1/2` missing | 5D3, Pixel 4a, Pixel 7 Pro |
| one signature missing | 5D3, Pixel 4a (the only ones with them) |
| both signatures missing | **none**: two absent signatures match, like two equal ones |
| `AnalogBalance` missing | **none**: it is 1, 1, 1 wherever it is present |

So the synthetic file D1 below carries the last clause, and the round trip carries "both
signatures missing".

**dng_validate on tag combinations** (a 64×48 synthetic file, crop inset by 4, base tags
from SPEC-102):

| Added to the base | Result |
|---|---|
| `ColorMatrix2` and illuminants 17 and 21; or the full set | clean |
| one illuminant; both illuminants without `ColorMatrix2`; illuminant 255 or 9999 | clean |
| a forward matrix or a calibration without its partner; one signature; empty signatures | clean |
| `ColorMatrix2` with an illuminant missing, equal to the other, or 0 | Warning: "Invalid CalibrationIlluminant pair" |
| `ForwardMatrix1` that does not map to D50 | Error |
| singular `ColorMatrix1` or `ColorMatrix2`, zero `CameraCalibration1`, `AnalogBalance` holding a 0 | Error |
| `AsShotWhiteXY` in place of `AsShotNeutral` | clean |
| `AsShotWhiteXY` beside `AsShotNeutral` | Warning |
| a wrong `NewRawImageDigest`, or a wrong `RawImageDigest` | Error line, though the exit code is 0 |
| a right `RawImageDigest` | clean |

**The ten held files with their full colour set**, built by the independent builder at all
three framings: `StandardCrop` clean, and the two whole-area framings give exactly the four
padding warnings. This is SPEC-102's bar, unchanged.

**No held file carries `AsShotWhiteXY` or `RawImageDigest`.** The 5D3 and the three Pixels
carry `NewRawImageDigest`.

**Pre-registered bytes.** The builder first reproduced the mono pin and C1, C2 and C3 byte
for byte. Each new pin is one of those plus the listed tags:

```text
CM2 = 7000 -1500 -800 -4500 12800 1700 -700 1800 5200      (each over 10000)
CC1 = 10200 0 0 0 10000 0 0 0 9600                         (each over 10000)
CC2 = 9900 0 0 0 10000 0 0 0 10300                         (each over 10000)
FM1 = 4382 4012 1249 2312 7320 368 1145 6 7100             (each over 10000)
FM2 = 3811 4327 1505 1819 7717 464 658 11 7582             (each over 10000)
AB  = 11/10 1/1 9/10
```

| Pin | Options | MD5 | Length | dng_validate |
|---|---|---|---|---|
| D1 | C1 plus CM2, CC1, CC2, AB, illuminants 17 and 21, both signatures `"com.example"`, FM1, FM2 | `c56b68593fe41b6a9c0eb660c0959aaf` | 1592 | four padding warnings |
| D2 | C2 plus CM2, illuminants 17 and 21, camera signature `""`, profile signature `"abc"` | `c5a4771dc0b1a4b1fa93ce5525bfc686` | 904 | clean |
| D3 | C3 plus CC1, AB, `calibration_illuminant_1` 21, and FM2's values as `forward_matrix_1` | `2b9e5549293d80a4dd3e0b83a43acd0a` | 932 | four padding warnings |

irradiance reads each back with no malformed tag and develops it. On D1, every one of these
changes more than 260 of the 420 output samples: dropping any one of the ten tags, or
swapping either pair of matrices, calibrations or illuminants. Dropping **both** signatures
changes none, as explained above.

## Acceptance Criteria

Thresholds are pre-registered here. A miss is reported, never fixed by moving a pin or
widening a bound.

- [ ] **AC1. Nothing else moves (tier A and B).** Every existing mono and CFA byte pin and
  every existing writer test passes unedited, bar the moves listed below.
- [ ] **AC2. The tag table (tier A).** With all ten options given, IFD0 is SPEC-102's table
  plus DEC-109 item 1's rows, by tag, type, count and value, at each framing. Each option
  alone adds exactly its own row, and no option adds none. With every tag the writer can
  emit at once, IFD0 is in ascending order.
- [ ] **AC3. Pre-registered bytes (tier A).** D1, D2 and D3 give the MD5s and lengths above.
- [ ] **AC4. Round trip (tier A).** `check_round_trip`, extended with the ten fields, finds
  no mismatch for the full set at each Bayer phase and framing, and `malformed_tags` is
  empty. `Expected` is derived from the inputs, never from the writer. An empty signature
  reads back as present and empty.
- [ ] **AC5. Refusals and order (tier A).**
  - Every check of Design §3 is reached and typed, and each is a `CallerError`.
    `written_len` and `write_into` return the same error.
  - One chained fixture holds a fault in every tag at once, and fixing each in turn exposes
    the next, in §3's order. It covers count before value for each rational list, and ends
    at the orientation check. A second chain does the same without a CFA.
  - These still write: a negative matrix denominator, a zero matrix numerator, illuminants
    0, 255 and 65535, an empty signature, and the four inputs of DEC-109 item 3.
- [ ] **AC6. Synthetic develop equality (tier A).** At each framing, a file written with
  D1's colour tags develops through `develop_color_into` to the same bytes as a `Sensor`
  built by hand from the same constants. At the two cutting framings the hand-built sensor
  holds the cut plane. Red-proof on D1 itself, with the unpatched file checked first: each
  single mistake the Implementation Context lists for D1, made on the parsed sensor, changes
  the output.
- [ ] **AC7. Held files (tier B, skip loudly by name).** Each of the ten is written at each
  framing with every colour tag it carries.
  - The round trip finds no mismatch, and every colour field equals the source's.
  - **Develop.** At `FullSensor` and `StandardCrop` the develop equals the source's, every
    sample. At `FullActiveArea` it equals, every sample, the develop of the source's
    sensor with its plane cut in the test. It also equals the source's own develop (with
    the whole active area as the crop) at every pixel at least 3 in from each edge, and
    everywhere on a file whose active area is its whole plane.
  - Red-proof: on the Canon 5D3, the written file with `ColorMatrix2` removed does not
    develop like its source. And the edge comparison fails when one sample of the output is
    changed by 1 at a pixel exactly 3 in from an edge, and passes when that pixel is 2 in.
- [ ] **AC8. dng_validate (env-gated, tier B for the held files).** D1 to D3 and every AC7
  output meet SPEC-102's bar exactly: `StandardCrop` clean, the two whole-area framings
  exactly the four padding warnings.
- [ ] **AC9. exiftool (tool-gated).** It reads D1's ten tags back: the rationals within 1e-6,
  the illuminants as 17 and 21, and both signatures as `com.example`.
- [ ] **AC10. Allocation, determinism, panics, semver.**
  - A write with every option, and each new refusal, allocates nothing.
  - Two writes into differently filled buffers give identical bytes.
  - The fuzz target decodes all ten options and asserts on `Ok` that each reads back
    unchanged. Every committed seed still decodes to the case it did. One new seed has the
    full set, and one per new refusal shape (matrix, `AnalogBalance`, signature). It runs
    clean for 60 seconds.
  - `just semver-check-offline 0.3.2 minor` reports additions only, and `just wasm-check`
    passes.

## Failing Tests

Written first. Each is seen to fail against `main` (the new fields do not exist, so most do
not compile).

- **`tests/dng_write_colour.rs`** (new, tier A): `ac2_colour_tags_match_the_table`,
  `ac2_each_option_adds_only_its_own_tag`, `ac3_pre_registered_colour_bytes`,
  `ac4_full_set_round_trips`, `ac5_every_colour_refusal_is_typed`,
  `ac5_colour_checks_run_in_tag_order`, `ac5_shape_only_inputs_still_write`,
  `ac6_synthetic_develop_equals_a_hand_built_sensor`, `ac10_colour_write_is_deterministic`.
- **`tests/dng_write_colour_corpus.rs`** (new): one test per held file for AC7, so they run
  in parallel, plus `ac7_red_proof_without_color_matrix_2`,
  `ac8_dng_validate_accepts_colour_outputs_at_the_bar` and
  `ac9_exiftool_reads_the_colour_tags`.
- **`tests/dng_write_alloc.rs`:** `ac10_full_colour_write_allocates_nothing`.

**Rule-clause map** (each mutant must turn a test red; order mutants first):

| Clause (DEC-109) | Test | Mutant it catches |
|---|---|---|
| 2 tag order | ac5 order | forward matrices checked before the signatures; `AnalogBalance` after `AsShotNeutral`; value before count |
| 2 order against neighbours | ac5 order | a new check after the orientation |
| 2 without a CFA | ac5, both chains | an illuminant or a signature written on a mono file; `Some(0)` or `Some("")` treated as not given |
| 2 counts | ac5 | calibration count 3; forward matrix count fixed at 3; `AnalogBalance` count 1 |
| 2 `AnalogBalance` positive | ac5 | zero numerator accepted; negative over negative accepted |
| 2 matrices take any sign | ac5 still-write | negative denominator or zero numerator refused |
| 2 signatures | ac5 | a non-ASCII byte or 1025 bytes accepted; an empty one refused |
| 1 types and counts | ac2, ac3 | `AnalogBalance` as SRATIONAL; a matrix as RATIONAL; an illuminant as LONG; a signature without its NUL |
| 1 placement | ac2 ascending | 50778 after 50829; 50931 before 50829; 50964 after 51008 |
| 1 each field to its own tag | ac3, ac6 | any pair swapped; `ForwardMatrix2` from `forward_matrix_1` |
| 1 empty writes nothing | ac1, ac2 | a default `AnalogBalance` of 1, 1, 1 written |
| 1 signatures written | ac3, ac4 | both dropped (the develop cannot see this one) |
| 3 shape only | ac5 still-write | a bad illuminant pair or a singular matrix refused |
| 5 no digest | ac2 | 51111 or 50972 written |
| 6 the exception is bounded | ac7, its edge red-proof | a comparison that ignores the edge at every framing, or ignores more than 3 rows or columns |

`ColorTagCount` with the counts fixed at 9 and 3 is **equivalent in this stage**, as it was in
SPEC-102: only three colours are accepted. STAGE-036 makes it observable.

**Moved assertions** (pre-approved):
- `tests/dng_write_cfa.rs::ac2_every_tag_at_once_stays_in_ascending_order` gains the ten tags
  in its options and its list.
- `tests/support/dng_write_oracle.rs`: `Expected`, `check_round_trip` and
  `cfa_options_from_sensor` gain the ten fields. SPEC-102's AC7 to AC10 then write the full
  set, and their expected results do not change.
- `tests/support/dng_write_fuzz.rs`'s layout table and `tests/dng_write.rs`'s seed test gain
  rows. No existing row changes.

## Non-Goals

- `AsShotWhiteXY`, and any raw digest (DEC-109 items 4 and 5).
- Checking illuminant pairs, matrix inverses or the D50 rule.
- `ReductionMatrix1/2`, the third illuminant and `IlluminantData`.
- The rendering and profile tags, and `RawDataUniqueID` (SPEC-104).
- A public builder from a `Sensor` (SPEC-105).
- Any change to the reader, the develop or `DEVELOP_VERSION`.

## Notes for the Implementer

- No new `WriteInputError` reason is planned. If one turns out to be needed, it goes at the
  **end** of the enum, or the semver gate fails (signal
  `new-variants-go-at-the-end-of-a-published-enum`). Run that gate early.
- The fuzz format's preview-flags byte has one free bit, 7 (`& 128`). Use it to announce one
  more flags word with the ten options after the existing lists, so that old seeds keep
  their meaning. Check that no committed seed already sets it.
- `Sensor::calibration_illuminant_1` is an `Option<u32>` and the option is an
  `Option<u16>`. Signatures are `Option<Vec<u8>>` against `Option<&str>`. The test helper
  converts both and fails loudly if it cannot.
- `develop_color_into_threaded` gives the same bytes as `develop_color_into` and makes AC7
  faster. Use it there, and the single-threaded entry in AC6.
- Do not print two whole images on a mismatch. Report a count and the largest distance from
  an edge. For a `-PB` file, print only "equal" or "differs".

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Not turn a measurement on ten files into "nothing else may differ". The held files showed the
   edge difference at one framing, and DEC-109 stated that as the rule. The cause it named, pixels
   the cut removed, already implied `StandardCrop` too, and `DEC-075` §5 had recorded the
   bad-pixel half. A synthetic source with a margin would have shown it at design.

2. **Does any template, constraint, or decision need updating?**
   — `DEC-109` is accepted at this ship with items 3 and 6 corrected, and STAGE-035's develop
   criterion is widened to match. One new signal,
   `a-rule-measured-on-held-files-needs-a-synthetic-counterexample`.

3. **Is there a follow-up spec I should write now before I forget?**
   — No. SPEC-104 and SPEC-105 are already framed, and all three follow-ups are fixed here, so
   nothing is handed to SPEC-106.

4. **Where was the worst defect caught?**
   — verify
   *(FU-1, a false statement in the public docs. No written byte and no check was wrong.)*

5. **What can a user do now that they couldn't before?**
   — Before, a re-wrapped colour DNG kept only `ColorMatrix1` and `AsShotNeutral`, and developed
   differently from its source in over 99% of its pixels (measured on the seven held files that are
   not `-PB`). After, a caller can write every colour tag the develop reads, and all ten held files
   develop to the same bytes as their source at `FullSensor` and `StandardCrop`.

## Follow-ups

| id | finding | disposition |
|---|---|---|
| `FU-1` | The develop exception is wider than `DEC-109` item 6 and the docs said | `fixed` at ship: `DEC-109` item 6, STAGE-035's criterion, `src/dng/write.rs` ("Colour tags"), `src/write_types.rs` (`FullActiveArea` and `StandardCrop`), `CHANGELOG.md` and `README.md`. Text only |
| `FU-2` | Three statements about what dng_validate complains about were too broad | `fixed` at ship: `DEC-109` item 3 and the "Colour tags" docs. Both now also say that the develop falls back to the first illuminant for a code it does not know, without a warning from dng_validate |
| `FU-3` | Two signature mutants survived: checking the profile signature only beside the camera one, and trimming spaces | `fixed` at ship: `ac5_every_colour_refusal_is_typed` checks each signature alone, and `ac5_shape_only_inputs_still_write` round-trips leading and trailing spaces. Each test was seen to fail on its mutant, on a scratch copy |
