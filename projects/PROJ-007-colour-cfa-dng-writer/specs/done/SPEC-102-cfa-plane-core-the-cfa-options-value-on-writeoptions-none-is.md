---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-102
  type: story                      # epic | story | task | bug | chore
  cycle: ship  # frame | design | build | verify | ship
  blocked: false
  priority: medium                 # critical | high | medium | low
  complexity: M                    # XS | S | M | L | XL | XXL — the EXPECTED size, set at design
                                   #   (XL/XXL almost certainly means it's a stage, not a spec)
  complexity_actual: M             # stamped at ship: what it ACTUALLY took, same scale.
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
  from_agent: claude-opus-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-090, DEC-040, DEC-071, DEC-073, DEC-075, DEC-078, DEC-080, DEC-086, DEC-099]  # [DEC-NNN, DEC-MMM]
  constraints: [no-panics-on-untrusted-input, oracle-must-be-shown-red, test-before-implementation, provenance-recorded-per-algorithm]  # [constraint-id-1, constraint-id-2]
  related_specs: [SPEC-061, SPEC-081, SPEC-082, SPEC-094, SPEC-098, SPEC-103, SPEC-105, SPEC-118]  # [SPEC-NNN]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-035's <capability>". Optional; null is acceptable.
value_link: "STAGE-035: the public writer writes a 2×2 Bayer CFA plane with ColorMatrix1 and AsShotNeutral, re-wrapping every held colour DNG bit for bit at every framing"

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
  tokens_estimate: 35000000
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: claude-code
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-11-28
      notes: "Design in the PROJ-007 orchestrator session, after it framed STAGE-035 in the same session (the probe, DEC-090, this design, HANDOFF-214). It cannot be split from the framing work, so it is counted once, in STAGE-035's orchestration_cost at the stage close, not here."
    - cycle: design
      agent: claude-opus-5-6
      interface: claude-code
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-31
      notes: "Design refresh against main 95fbf89, in a session that also did the head-to-head comparison (PR 535). It cannot be split from that work, so it is not metered here; STAGE-035's orchestration_cost names it at the stage close."
    - cycle: build
      handoff: HANDOFF-214
      agent: claude-opus-5-6
      interface: other
      basis: transcript
      tokens_total: 9487522
      estimated_usd: 8.24
      duration_minutes: 34
      recorded_at: 2026-12-31
      notes: "Re-summed after the session ended, 2026-12-31, over transcript 6b80e78d-6015-40ea-9081-ec0ba04c2c3b.jsonl: 45 unique message.ids, largest output each, all claude-opus-5-6, no subagents. Input 94, cache-creation 565,519 (all 1-hour), cache-read 8,824,277, output 97,632, priced at the handback's rates. The one compaction call the handback counted is not in that file, so this is still a small undercount. The handback's 8,872,395 tokens and 7.15 USD were a live floor; duration is the handback's. PR 543, squash-merged as 5a9dde3. Original note: Floor: transcript summed while the session was live, plus one compaction call. Priced at list rates; cache reads at 0.20 per million, 1-hour cache writes at 8."
    - cycle: verify
      handoff: HANDOFF-271
      agent: claude-opus-5-6
      interface: other
      basis: transcript
      tokens_total: 9209084
      estimated_usd: 5.12
      duration_minutes: 20
      recorded_at: 2026-12-31
      notes: "Re-summed after the session ended, 2026-12-31, over transcript b25b62bc-7a5b-4de7-af54-b91697a83c19.jsonl: 35 unique message.ids, largest output each, all claude-opus-5-6, no subagents. Input 74, cache-creation 295,401 (all 1-hour), cache-read 8,864,423, output 49,186, priced at the handback's rates. The handback's 7,144,185 tokens and 4.54 USD were a live floor; duration is the handback's. Approved at 5a9dde3, one round, FU-1 to FU-3; PR 545, squash-merged as dc18732. Original note: Floor: transcript summed while the session was live. Priced per component at the claude-opus-5-6 rates HANDOFF-214 records (4 in, 8 for 1-hour cache writes, 0.20 for cache reads, 20 out, per million)."
    - cycle: ship
      agent: claude-opus-5-6
      interface: claude-code
      tokens_total: null
      estimated_usd: null
      duration_minutes: null
      recorded_at: 2026-12-31
      notes: "Main-loop ship in the PROJ-007 orchestrating session, which also refreshed this design and started the build and verify. It cannot be split from that work, so it is not metered here; STAGE-035's orchestration_cost names it at the stage close."
  totals:
    tokens_total: 18696606
    estimated_usd: 13.36
    session_count: 5
shipped_at: 2026-12-31
---


# SPEC-102: CFA plane core: a 2×2 Bayer CFA plane with `ColorMatrix1` and `AsShotNeutral`, written as tags at every framing

> **Designed 2026-11-28 (DEC-090).** Not split. Sized **M**: one option type, four fields,
> nine refusals, one opcode rule, and the oracles on synthetic and held files. Changed
> from the outline: `ColorMatrix1` and `AsShotNeutral` move here from SPEC-103, because
> dng_validate fails a CFA file with no `ColorMatrix1`. The "no warnings" bar is narrowed
> at the two whole-area framings (DEC-090 item 6). `FixBadPixelsConstant` is refused under
> an odd-origin cut (DEC-090 item 4). And the wasm gate needs no change (Implementation
> Context).
>
> **Refreshed 2026-12-31 against `main` at 95fbf89 (0.3.2 plus unreleased work).** The API,
> the tag table, the refusals and pins C1 to C3 are unchanged, and the probe was re-run
> (Implementation Context, "Refresh"). What changed:
> - SPEC-118 (DEC-099) made the version tags follow the opcodes, so "as 0.2.7" is now "as
>   `main` at the build's base", and a CFA write inherits that rule (§2, AC1, AC2);
> - it also walks every opcode list at every framing, so the odd-origin rule is one
>   argument at one call site, and it ranks after two older checks (§4, §5, AC7);
> - PATCH-008 keeps every value from a `-PB` file out of the committed code and tests
>   (AC8);
> - `Error` has 91 variants, not 83 (AC11), and the line references moved.

## Context

This is the first spec of STAGE-035 (PROJ-007, the colour CFA DNG writer). The public
writer (`irradiance::dng::write`, feature `write`, since 0.2.7) writes one mono `LinearRaw` plane
(`src/dng/write.rs:1`). PROJ-007's demo ("turn any photo into a RAW") and every converter
need a Bayer CFA plane. The held colour DNGs give an exact oracle: re-wrap the source, then
re-parse it. The reader already models a general CFA (`Cfa`, `src/ifd.rs:695`; parsed at
`src/ifd.rs:2407`) and the colour tags as exact rationals (`color_matrix_1`
`src/ifd.rs:870`, `as_shot_neutral` `src/ifd.rs:884`, `black_levels_exact`
`src/ifd.rs:925`).

## Goal

A caller passes a `u16` mosaic, a 2×2 Bayer `CfaPattern`, levels (integer or rational),
`ColorMatrix1` and optionally `AsShotNeutral`. The writer returns an uncompressed DNG at any
of the three framings, and it re-parses to the same samples and tags bit for bit with every
photosite's colour unchanged. Every held colour DNG re-wrapped this way passes dng_validate
at DEC-090 item 6's bar. A write with no CFA is byte-identical to
`main`'s at the build's base commit.

## Inputs

- **Files to read:**
  - `src/dng/write.rs`, the whole module: the docs, `WriteOptions`
    (`src/dng/write.rs:158`), `Default` (`:318`), `Value` (`:505`), `SLOTS` (`:597`),
    `plan` with its numbered steps (levels `:740`, orientation `:763`, opcode lists
    `:858`), the entry array (Photometric at `:979`), `walk_list` (`:1215`) and its call
    (`:878`), `LIST_1_POSITION_INDEPENDENT` (`:492`), `serialize`, `emit`.
  - `src/write_types.rs`: `WriteInputError` (`:56`).
  - `src/lib.rs`: `Error::UnsupportedOpcodeForFraming` (`:1398`) and its kind and
    `Display` arms.
  - `src/demosaic.rs`: `BayerPhase::from_cfa` and `from_pattern` (`:170`, `:189`), the
    rule this spec mirrors.
- **Decisions:**
  - DEC-090 (this spec's decision);
  - DEC-075 (layout, §5 and §9);
  - DEC-073 (the framing table);
  - DEC-040 (the phase origin);
  - DEC-078 §7 (tag shapes);
  - DEC-080 (error types in every build);
  - DEC-086 (the SDK's `BayerPhase` origin);
  - DEC-099 (the version tags and the walk of every opcode list; amends DEC-075 §3).
- **Tests to read:**
  - `tests/dng_write.rs`: `tags_match_the_spec_table` `:227`, `every_refusal_is_typed`
    `:454`, `checks_run_in_the_documented_order` `:1036`,
    `fuzz_seeds_reach_their_named_outcome` `:1643`, the oracle-2 pins `:2187`, and
    SPEC-118's version tests from `:2609`;
  - `tests/support/dng_write_oracle.rs`: `Expected` `:39`, `expected` `:55`,
    `check_round_trip` `:109`, `options_from_sensor` `:234`;
  - `tests/dng_write_corpus.rs`: oracles 4 to 8, with the dng_validate harness at `:459`,
    and `HELD_MONO_VERSIONS` (the six held mono files);
  - `tests/dng_write_alloc.rs` (refusals counted at `:170`);
  - `tests/support/dng_write_fuzz.rs` (`Case` `:46`, `decode` `:221`);
  - `tests/error_kind.rs` (`every_variant_classified` `:557`).
- **External:** dng_validate 1.7.1, outside the repo
  (`~/PSeven/experiments/crustimg_redo_plus/tools/dng_sdk/build/dng_validate`), gated on
  `$IRRADIANCE_DNG_VALIDATE`. exiftool and dnglab are tool-gated as today.
- **Corpus:** the ten held colour DNGs (tier B, `$IRRADIANCE_CORPUS_DIR`). Each file skips
  loudly by name:
  - `CANON-EOS-5D-MARK-III/5G4A9394.DNG`
  - `NIKON-D300S/_DSC4615.DNG`
  - `GOOGLE-PIXEL-3A/IMG_20190918_164153.dng`
  - `GOOGLE-PIXEL-4A/PXL_20201121_100251397.dng`
  - `GOOGLE-PIXEL-7-PRO/PXL_20221204_063131635.dng`
  - `LEICA-M10/f5381888.dng`
  - `LEICA-Q2/L1000750.DNG`
  - `LEICA-M11-PB/leica_m11_01.dng`, `LEICA-Q3-PB/leica_q3_01.dng` and
    `LEICA-SL3-PB/leica_sl3_01.dng`: local only, never committed, and nor is
    any value read from them (PATCH-008).

## Outputs

- **`src/dng/write.rs`:**
  - `CfaPattern<'a>` and `CfaPattern::new`;
  - the four new `WriteOptions` fields with their defaults (`cfa: None`, the three slices
    empty);
  - `Value` variants for `SRATIONAL` and `RATIONAL` slices (`BYTE` slices reuse
    `Value::Bytes`);
  - six new slots (`SLOTS` 41 → 47);
  - plan steps 4, 4a and 4b (DEC-090 item 5);
  - the list-1 allow-list made empty for an odd-origin CFA cut (item 4);
  - the module docs: the title, the CFA tag table, the checks order, a "Tags not written"
    paragraph (item 7) and a "Camera name" paragraph (item 8).
- **`src/write_types.rs`:** eight `WriteInputError` reasons, with `Display` arms:
  `BlackLevelBothForms`, `CfaRepeatDimInvalid`,
  `CfaPatternCount { expected: u32, actual: usize }`, `CfaPlaneColorInvalid`,
  `CfaPatternColorInvalid { index: usize }`, `MissingColorMatrix`,
  `ColorTagCount { field: &'static str, expected: usize, actual: usize }`,
  `ColorTagWithoutCfa { field: &'static str }`.
- **`src/lib.rs`:** `Error::UnsupportedCfaForWriting { repeat_dim: [u16; 2], colors: usize }`
  (`ErrorKind::Unsupported`), with its `Display` and kind arms.
- **Tests:**
  - `tests/dng_write_cfa.rs` (new, tier A);
  - `tests/dng_write_cfa_corpus.rs` (new, tier B and tool-gated);
  - `tests/dng_write_alloc.rs`, `tests/dng_write.rs` (the mono pins),
    `tests/support/dng_write_oracle.rs`, `tests/support/dng_write_fuzz.rs`,
    `fuzz/fuzz_targets/dng_write.rs`, `fuzz/seeds/dng_write/` and `tests/error_kind.rs`,
    all extended.
- **Docs:**
  - `CHANGELOG.md` `[Unreleased]`, Added;
  - a `docs/provenance-ledger.md` row (class 1: DNG 1.7.1 and TIFF/EP CFA tags,
    `ColorMatrix1`, `AsShotNeutral`, `BlackLevel` RATIONAL);
  - DEC-090 (proposed here), with its dated amendment line in DEC-075 §5.
- **New options and their defaults:** `cfa: None` (mono, as today). `color_matrix_1`,
  `as_shot_neutral` and `black_level_exact` are empty (no tag).
  `CfaPattern::new(repeat_dim, pattern)` has `plane_color` `[0, 1, 2]`.

## Design

### 1. The API (`DEC-090` item 1)

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct CfaPattern<'a> {
    /// `CFARepeatPatternDim` as `[rows, cols]`.
    pub repeat_dim: [u16; 2],
    /// `CFAPattern`: `rows × cols` colour codes, row-major, relative to the active
    /// area's origin (DEC-040).
    pub pattern: &'a [u8],
    /// `CFAPlaneColor`: which colour each plane holds. Default `[0, 1, 2]`.
    pub plane_color: &'a [u8],
}
impl<'a> CfaPattern<'a> {
    pub const fn new(repeat_dim: [u16; 2], pattern: &'a [u8]) -> Self;
}
// on WriteOptions<'a>:
pub cfa: Option<CfaPattern<'a>>,
pub color_matrix_1: &'a [Rational],
pub as_shot_neutral: &'a [Rational],
pub black_level_exact: &'a [Rational],
```

The struct is `Copy` and its fields borrow, so `WriteOptions` stays `Clone` with no
allocation. "Colours" in the rules below means `plane_color.len()`.

### 2. What is written (`DEC-090` item 2)

With `cfa: Some(p)`, the writer adds or changes these tags:
- `PhotometricInterpretation` becomes 32803;
- `CFARepeatPatternDim` SHORT ×2;
- `CFAPattern` BYTE ×(rows·cols);
- `CFAPlaneColor` BYTE ×colours;
- `CFALayout` SHORT 1;
- `ColorMatrix1` SRATIONAL ×(3·colours);
- `AsShotNeutral` RATIONAL ×colours, when non-empty.

With `black_level_exact` non-empty, `BlackLevel` is `RATIONAL` in the same slot (mono or
CFA). Everything else is the mono writer's tag set and DEC-075 layout, unchanged. That
covers framing as tags, the opcode lists verbatim, the EXIF block, XMP, the descriptive
tags, the hints and the preview. The version tags follow
DEC-099 for a CFA write exactly as for a mono one: `DNGBackwardVersion` is 1.1.0.0 with no
opcode list, else the highest of 1.3.0.0 and every mandatory opcode's version, and
`DNGVersion` is the higher of 1.4.0.0 and that. No CFA tag raises either, and the CFA code
touches neither.

### 3. Acceptance in this stage (`DEC-090` item 3)

`UnsupportedCfaForWriting` is returned unless all of these hold:
- `repeat_dim == [2, 2]`;
- `plane_color == [0, 1, 2]`;
- the pattern has exactly one 0, two 1s on a diagonal (slots 0 and 3, or 1 and 2) and
  one 2.

This is `BayerPhase::from_pattern` restated (`src/demosaic.rs:189`). The writer must not
call crate develop code for the check: it is restated in the writer, so a change to the
develop's acceptance does not silently change what is written. The pairing test (AC6)
ties the two together.

### 4. Phase and opcode list 1 (`DEC-090` item 4)

The writer never rewrites `CFAPattern`, the black levels or an opcode list. Step 7
already passes list 1's allow-list to `walk_list` as an argument (DEC-099 item 5). This
spec chooses that argument:
- normally `LIST_1_POSITION_INDEPENDENT`;
- empty when `cfa.is_some()`, the framing cuts, and `active.top` or `active.left` is odd.

So a list-1 `FixBadPixelsConstant` there is
`UnsupportedOpcodeForFraming { list: 1, opcode_id: 4, framing }`. Mono writes and
`FullSensor` are unchanged.

### 5. Checks and order (`DEC-090` item 5)

The full order:
1. The pixel budget.
2. The sample count.
3. The geometry.
4. The levels:
   1. `BlackLevelRepeatDimInvalid`;
   2. `BlackLevelBothForms`;
   3. `BlackLevelCount` (for the form given);
   4. `RationalInvalid { field: "BlackLevel" }`.
5. The CFA (4a in DEC-090):
   1. `CfaRepeatDimInvalid`;
   2. `CfaPatternCount`;
   3. `CfaPlaneColorInvalid`;
   4. `CfaPatternColorInvalid`;
   5. `UnsupportedCfaForWriting`.
6. The colour tags (4b in DEC-090), in tag order:
   - without a CFA, `ColorTagWithoutCfa { "ColorMatrix1" }`, then
     `{ "AsShotNeutral" }`;
   - with a CFA:
     1. `MissingColorMatrix`;
     2. `ColorTagCount { "ColorMatrix1" }`;
     3. `RationalInvalid { "ColorMatrix1" }`;
     4. `ColorTagCount { "AsShotNeutral" }`;
     5. `RationalInvalid { "AsShotNeutral" }`.
7. The orientation, the strings, the hints, the EXIF block, the XMP packet and the
   preview, all unchanged.
8. The opcode lists, DEC-099 item 5's order unchanged:
   1. empty lists;
   2. the walk of lists 1, 2 and 3, each well-formed;
   3. `UnsupportedOpcodeVersion` for a mandatory opcode newer than 1.7.1.0;
   4. list 1's allow-list under a cut, with §4's choice.
9. The output size.

`write_into` then checks `dst`.

`BlackLevelCount` keeps its meaning for the exact form. The expected count is
rows × cols of `BlackLevelRepeatDim`, or 1 when it is absent. An empty slice is allowed
only when `black_level_repeat_dim` is `None`.

### 6. The dng_validate bar (`DEC-090` item 6)

The oracle (AC9) passes when the output has no `Error` line. At `StandardCrop` it must
also have no `Warning` line. At `FullSensor` and `FullActiveArea` its `Warning` lines must
be exactly these four, and nothing else:

```text
*** Warning: Too little padding on left edge of CFA image (possible interpolation artifacts) ***
*** Warning: Too little padding on top edge of CFA image (possible interpolation artifacts) ***
*** Warning: Too little padding on right edge of CFA image (possible interpolation artifacts) ***
*** Warning: Too little padding on bottom edge of CFA image (possible interpolation artifacts) ***
```

### 7. Mono

A `WriteOptions` with `cfa: None` and the three new slices empty takes no new branch that
emits a byte. The new slots stay `None`, and Photometric stays 34892. The first build
commit pins the mono outputs before any `src/` edit (AC1).

## Implementation Context

*Probed 2026-11-28 against `main` at e450c8f, dng_validate 1.7.1 and the ten held colour
DNGs. The probe consists of:*
- *a throwaway crate on the public API (`Container`, `Sensor`, `unpack_into`,
  `demosaic_into`) that dumps each sensor's tags and plane;*
- *an independent Python TIFF builder (DEC-075's layout: IFD0 at 8, ascending tags,
  out-of-line values in tag order at even offsets, the strip last at an even offset);*
- *dng_validate runs.*

*It lives in this session's scratchpad. Nothing from it was committed.*

**Refresh (2026-12-31, `main` at 95fbf89, dng_validate 1.7.1).** The probe was rebuilt from
the design session's scripts, on today's crate, with DEC-099's version rule added to the
builder. These were measured again and hold:
- the mono "no metadata" pin and C1, C2 and C3: the same MD5s and lengths;
- the minimal tag set table, the crop padding, the odd `ActiveArea` and the pattern results;
- the phase oracle and its two mutants;
- all ten held files at all three framings: `StandardCrop` clean, the two whole-area
  framings exactly the four padding warnings.

*Corrected at the ship:* this note first said that everything below was measured again. The
held-file table's `BlackLevel` types were not, and seven of the ten were wrong (FU-3).

New facts:
- **Versions.** Every held colour file's mandatory opcodes declare 1.3.0.0. So the Pixels,
  Q2, Q3 and SL3 re-wraps carry `DNGBackwardVersion` 1.3.0.0, and the 5D3, D300S, M10 and
  M11 (no lists) carry 1.1.0.0. No held file shows the rule rising, so AC2 uses a
  synthetic list.
- **`demosaic_into` on the sources** (AC8) refuses the Q2, Q3 and SL3, whose `OpcodeList1`
  requires opcode 4. It accepts the other seven.

**The builder is a layout oracle.** It reproduces the existing mono pin
`fb81830e8abeee795eb1c5ecb660209f` ("no metadata", `tests/dng_write.rs:2187`) byte for
byte. So the CFA pins below are DEC-075's layout with DEC-090's tag table, computed outside
the writer.

**The minimal tag set**, measured on a 64×48 RGGB synthetic file:

| Added to the mono tags + CFA tags | dng_validate |
|---|---|
| nothing | **Error**: "PhotometricInterpretation requires use of ColorMatrix1 tag" |
| `ColorMatrix1` | Warning: "Neither AsShotNeutral nor AsShotWhiteXY included (legal but not recommended)" + the four padding warnings |
| `ColorMatrix1` + `CalibrationIlluminant1` | same |
| `ColorMatrix1` + `AsShotNeutral` | the four padding warnings only (crop = whole image) |
| + `CFAPlaneColor`, `CFALayout`, RATIONAL `BlackLevel` 2×2 | same |

**Crop padding:** with the crop inset by 1 on each side the four warnings remain. With an
inset of 2, 4, 6, 8 or 10 the file is clean. An odd `ActiveArea` (1, 1, 48, 64) with an
inset crop is clean.

**Patterns:**
- `[0, 0, 1, 2]` and `[0, 1, 2, 1]` (2×2, not Bayer) are clean in dng_validate. That is
  why they are `Unsupported` here, not `CallerError`.
- `[0, 1, 1, 3]` with `CFAPlaneColor` `[0, 1, 2]` is an **Error**: "CFAPattern contains
  colors not included in the CFAPlaneColor tag". That backs `CfaPatternColorInvalid`.
- A four-colour 2×2 with a 12-entry `ColorMatrix1` and a 3-entry `AsShotNeutral` warns
  about the count (STAGE-036's).

**The held colour DNGs**, all ten decoded by `unpack_into`:

| File | Plane | `ActiveArea` (t, l, b, r) | `DefaultCrop` origin, size | Pattern | `BlackLevel` |
|---|---|---|---|---|---|
| Canon 5D3 | 5920×3950 | 80, 122, 3950, 5918 | (18, 16) 5760×3840 | RGGB | 2×2 RATIONAL (denominator 256) |
| Nikon D300S | 4352×2868 | 0, 0, 2868, 4320 | (15, 10) 4288×2848 | RGGB | 1 SHORT |
| Pixel 3a | 4032×3024 | 0, 0, 3024, 4032 | (8, 8) 4016×3008 | BGGR | 2×2 RATIONAL (denominator 256) |
| Pixel 4a | 4032×3024 | 0, 0, 3024, 4032 | (8, 8) 4016×3008 | RGGB | 2×2 RATIONAL (denominator 256) |
| Pixel 7 Pro | 3882×2924 | 0, 0, 2924, 3882 | (8, 8) 3866×2908 | BGGR | 2×2 RATIONAL (denominator 256), the only fractional one of the seven non-PB files |
| Leica M10 | 5984×3992 | none | (4, 4) 5976×3984 | RGGB | 1 LONG |
| Leica Q2 | 8424×5632 | 0, 0, 5632, 8392 | (12, 24) 8368×5584 | GBRG | 2×2 SHORT |
| Leica M11 (PB) | 9536×6336 | none | (4, 4) 9528×6328 | RGGB | 1 LONG |
| Leica Q3 (PB) | 9536×6344 | 0, 0, 6344, 9536 | (4, 4) 9520×6336 | RGGB | type not recorded here (PATCH-008) |
| Leica SL3 (PB) | 9536×6344 | 0, 0, 6344, 9536 | (4, 4) 9520×6336 | RGGB | type not recorded here (PATCH-008) |

*The `BlackLevel` column was corrected at the ship (FU-3), from each file's tag type.* The
types do not affect the design: the reader widens `SHORT` and `LONG` alike, and AC8's helper
picks the exact form from the file.

Every file carries `ColorMatrix1` and `AsShotNeutral`, and every one has an even `ActiveArea`
origin. None has a list-1 opcode other than `FixBadPixelsConstant`, so the probe dropped
none under a cut. Re-wrapped with the minimal set:
- **at `StandardCrop`, all ten are clean**;
- **at `FullSensor` and `FullActiveArea`, all ten give exactly the four padding warnings**.

The re-wraps carry each source's opcode lists verbatim, its exact rational `BlackLevel`
(the 5D3 and the Pixels) and the version tags DEC-099 gives (see "Refresh").

**Pre-registered MD5s** (AC3), from the builder, each read back by irradiance with no
malformed tag. They use the 20×14 `plane(20, 14)` of `tests/dng_write.rs:67`,
`margin_area()` = (2, 3, 12, 17) (an **odd** left origin), `UniqueCameraModel`
`"irradiance test mono"` (the file's `MODEL`), and these colour tags:

```text
ColorMatrix1  = 8000/10000 -2000/10000 -1000/10000 -4000/10000 12000/10000 2000/10000 -500/10000 1500/10000 6000/10000
AsShotNeutral = 5/10 1/1 6/10
```

| Pin | Options | MD5 | Length | dng_validate |
|---|---|---|---|---|
| C1 | `FullSensor`, `active_area` = margin, RGGB, `black_level_repeat_dim` [2, 2], `black_level` [64, 65, 66, 67], `white_level` 60000 | `91840a53f769dd4e9990ca43a74835e5` | 1064 | four padding warnings |
| C2 | `StandardCrop`, margin, `default_crop` (2, 2) 10×6, BGGR, [2, 2], `black_level_exact` 262172/256, 262224/256, 262223/256, 262178/256 | `f8ac9a705dc55defa1fccfd4226afbce` | 772 | clean |
| C3 | `FullActiveArea`, margin, GBRG, `orientation` 6, no levels | `fdb344a1b5b48e059837e338a3f1bc18` | 716 | four padding warnings |

`white_level` is 65535 (the default) where not given, and `plane_color` is the default.

**The phase oracle**, pre-flighted. The fixture is a 20×14 plane with `ActiveArea`
(1, 1, 13, 19), odd in both axes. Its mosaic is RGGB from the `ActiveArea` origin, margin
included, with constant R 1000, G 2000, B 3000. `demosaic_into` gives `(1000, 2000, 3000)`
at every active pixel on:
- the source (`FullSensor` with the tag);
- the `FullActiveArea` cut with the pattern verbatim.

It gives `(3000, 2000, 1000)` at every pixel on the two mutants:
- the cut with the pattern re-phased by the origin's parity (`[2, 1, 1, 0]`);
- `FullSensor` with the `ActiveArea` tag dropped.

Constant channels make the expected triple exact at every pixel, borders included (the
reflect border keeps the phase).

**wasm:** `scripts/wasm-check.sh:68` already builds the whole library with
`--features write`, so the CFA path is compiled by the existing gate. The outline's "add a
CFA write to `wasm-check`" needs no change. AC11 records it.

## Questions for design (answered)

- **The API shape:** a borrowed general `CfaPattern` on `WriteOptions`, with the colour
  fields beside it under the `Sensor` names (DEC-090 item 1 and its alternatives).
- **The check order:** levels, then CFA, then colour tags, all before the orientation
  (§5).
- **The minimal tag set:** `ColorMatrix1` is required (an Error without it).
  `AsShotNeutral` is optional (a Warning without it). The whole-area framings keep four
  padding warnings by definition (§6).
- **Per-channel and RATIONAL levels:** the existing repeat-dim rule, plus
  `black_level_exact` and `BlackLevelBothForms`.

## Acceptance Criteria

Every threshold is pre-registered here. A miss is reported, never fixed by moving a pin or
widening a bound.

- [ ] **AC1. Mono unchanged (tier A and B).**
  - Pins recorded on `main` before any `src/` edit, in the first build commit, as SPEC-082
    did:
    - the three oracle-2 MD5s stay as `main` has them (SPEC-118 moved the third, "three
      lists", to `c8346b2031f5f0b7321656ba00f98ee9`);
    - new MD5 pins for the mono outputs of `round_trip_holds_with_a_preview`'s inputs (both
      preview colours);
    - new MD5 pins for every SPEC-081 field set with a preview;
    - in `tests/dng_write_corpus.rs`, the MD5 of each of the six held mono files'
      re-wraps (`HELD_MONO_VERSIONS`'s list) at all three framings.
  - The baseline is `main` at the build's base, not 0.2.7: DEC-099 changed the version
    bytes of a write with a mandatory opcode above 1.3.0.0.
  - After the change every pin holds, and every existing writer test passes unedited
    (bar the moves listed under Failing Tests).
- [ ] **AC2. The tag table (tier A).** A CFA write's IFD0 is exactly the mono table with
  DEC-090 item 2's rows, by tag, type, count and value, at each framing. Absent
  `as_shot_neutral` writes no `AsShotNeutral`. Mono with `black_level_exact` writes
  `BlackLevel` RATIONAL.

  The version tags follow DEC-099 on a CFA write, at each framing: no list gives
  1.4.0.0 / 1.1.0.0 (`DNGVersion` / `DNGBackwardVersion`); a list 3 with a mandatory
  opcode declaring 1.3.0.0 gives 1.4.0.0 / 1.3.0.0, and 1.6.0.0 gives 1.6.0.0 / 1.6.0.0;
  an optional opcode declaring 1.6.0.0 gives 1.4.0.0 / 1.3.0.0.
- [ ] **AC3. Pre-registered bytes (tier A).** C1, C2 and C3 from the Implementation
  Context give the MD5s and lengths in the table.
- [ ] **AC4. Round trip (tier A).** These are written and re-parsed:
  - each of the four Bayer phases;
  - at each framing;
  - with and without `active_area`;
  - with LONG 1×1, LONG 2×2 and RATIONAL 2×2 levels;
  - with and without `AsShotNeutral`;
  - with all three opcode lists at `FullSensor`.

  `check_round_trip`, extended with the CFA and colour fields, finds no mismatch:
  - samples over the written region;
  - `color_filter` (`repeat_dim`, `pattern`, `plane_color` `[0, 1, 2]`, `layout` 1);
  - `black_levels` and `black_levels_exact`;
  - `color_matrix_1` and `as_shot_neutral`, as exact rationals;
  - the crop, `Orientation` and opcode bytes;
  - `malformed_tags`, which is empty.

  The extended `Expected` is derived from the inputs and the framing table, never from the
  writer.
- [ ] **AC5. Phase (tier A).** On the Implementation Context's odd-origin fixture, every
  framing gives `(1000, 2000, 3000)` at every active pixel through `demosaic_into`.
  Red-proof: the two mutant files, built by patching the written bytes in the test (the
  re-phased `CFAPattern`, and `FullSensor` with the `ActiveArea` entry removed), give
  `(3000, 2000, 1000)`. The negative control (the unpatched file) is checked first.
- [ ] **AC6. Refusals, kinds and order (tier A).**
  - Each reason of §5 is reached and typed: `CallerError`, except
    `UnsupportedCfaForWriting` and the list-1 refusal, which are `Unsupported`.
  - `written_len` and `write_into` return the same error.
  - `checks_run_in_the_documented_order` gains a pair per adjacent step. Each pair is a
    fixture that triggers both faults and shows the earlier one wins: levels then CFA, the
    CFA's five in order, CFA then colour tags, the colour tags' five in order, colour
    tags then orientation, a non-Bayer pattern then `MissingColorMatrix`.
  - **The pairing test.** For each of the 81 patterns in `{0, 1, 2}^4` and each of
    `plane_color` `[0, 1, 2]`, `[2, 1, 0]` and `[0, 1, 1]`, the writer accepts exactly
    when `demosaic_into` accepts. The two sides: `demosaic_into` accepts a hand-built
    `Sensor` with that CFA, and the writer accepts a write with that `CfaPattern` plus
    valid colour tags. When both refuse, the writer's error kind is `Unsupported` or
    `CallerError` as §5 ranks it.
  - The non-Bayer 2×2 patterns `[0, 0, 1, 2]` and `[0, 1, 2, 1]`, a 4×4 and a
    four-colour plane colour are `UnsupportedCfaForWriting` with their `repeat_dim` and
    `colors`.
- [ ] **AC7. `FixBadPixelsConstant` under an odd-origin cut (tier A).** A CFA write with
  `active_area` (2, 3, ..) or (3, 2, ..) and a list-1 `FixBadPixelsConstant`:
  - is `UnsupportedOpcodeForFraming { list: 1, opcode_id: 4, framing }` at
    `FullActiveArea` and at `StandardCrop`;
  - writes at `FullSensor`;
  - writes at an even origin (2, 2, ..) at every framing.

  The same mono writes at the odd origins still write (DEC-075 §5 unchanged).

  The older checks still win at an odd origin under a cut: a malformed list 3 beside that
  list 1 is `MalformedOpcodeList { list: 3 }`, and a mandatory `FixBadPixelsConstant`
  declaring 1.8.0.0 is `UnsupportedOpcodeVersion`.
- [ ] **AC8. Held colour files (tier B, skip loudly by name).** The three `-PB` files are
  reached through `Manifest::entry`, which skips them by name when the local pin file is
  absent. No value read or derived from them (an MD5, a level, a count) goes into the
  tests: every check compares the output with the source at run time, and `just pb-guard`
  passes. Each present file of the
  ten is written at each framing. Its options come from a test helper
  `cfa_options_from_sensor` in `tests/support/dng_write_oracle.rs`. That is the mono
  helper plus `cfa`, `color_matrix_1`, `as_shot_neutral`, and `black_level_exact` when the
  source's is non-empty (then `black_level` is empty). The public from-sensor builder is
  SPEC-105's.

  Each output round-trips (AC4's checks) against the source:
  - samples equal the source's cut;
  - levels, CFA, `ColorMatrix1`, `AsShotNeutral`, opcode bytes, `Orientation` and the
    crop are equal, the crop by the framing table.

  At `FullSensor`, `demosaic_into` of the written file equals the source's for the files
  whose `demosaic_into` accepts the source. The written plane and tags are the source's,
  so this is exact. A file whose source the primitive refuses (its required opcodes) is
  refused identically. The Pixel 7 Pro's `black_levels_exact` reads back as its four
  rationals.
- [ ] **AC9. dng_validate (env-gated `$IRRADIANCE_DNG_VALIDATE`, tier B for the held
  files; a SKIP line when unset, a failure when set but unusable).**
  - Every AC8 output, and C1 to C3, meets §6's bar exactly: `StandardCrop` clean, the two
    whole-area framings exactly the four padding lines, never an `Error`.
  - Red-proof, with the negative control first: a test-writer copy of C2 with
    `ColorMatrix1` removed gives the `ColorMatrix1` Error line. A copy of C2 with
    `DefaultCropOrigin` and `DefaultCropSize` patched to the whole area gives the four
    padding lines, so the oracle tells the two bars apart.
  - Outputs go to the OS temp dir and are deleted.
- [ ] **AC10. Tools (tool-gated, local).**
  - `exiftool` reads back C2's `CFARepeatPatternDim`, `CFAPattern2`, `CFAPlaneColor`,
    `CFALayout`, `ColorMatrix1`, `AsShotNeutral` and `BlackLevel` (as decimals within
    1e-6 of the rationals).
  - `dnglab`'s raw checksum of each held file's `FullSensor` re-wrap equals the source's.
    Where dnglab cannot read a source, a SKIP line names the file.
- [ ] **AC11. No allocation, determinism, panic-freedom, semver, wasm.**
  - `written_len` and `write_into` with every new option set (a CFA, rational levels,
    `AsShotNeutral`, every SPEC-081 field and a preview) allocate nothing, and the new
    refusals allocate nothing (`tests/dng_write_alloc.rs`).
  - Two writes into differently-filled buffers give identical bytes.
  - The fuzz target decodes a CFA selector (none, a Bayer phase, a malformed or
    non-Bayer shape), the three colour slices and the exact levels. On an `Ok` it asserts
    that the CFA, colour and level tags read back unchanged. One seed per new reason, and
    `fuzz_seeds_reach_their_named_outcome` is extended.
  - `just semver-check-offline 0.3.2 minor` reports additions only (0.3.2 is in the local
    registry cache; the recipe's default baseline is still 0.3.0).
  - `just wasm-check` passes with no script change.
  - The fuzz target's DEC-099 property (its item 5) still holds with a CFA.
  - `tests/error_kind.rs` classifies the new variant: 91 variants become 92, and
    `Unsupported` 31 becomes 32. Recount if another spec adds one first.

## Failing Tests

Written first. Each is seen to fail (it does not compile, it refuses, or it mismatches)
against `main`.

- **`tests/dng_write_cfa.rs`** (new, tier A):
  - `ac2_cfa_tags_match_the_table`
  - `ac2_cfa_write_follows_the_version_rule`
  - `ac3_pre_registered_cfa_bytes`
  - `ac4_round_trip_every_phase_framing_and_level_form`
  - `ac5_phase_survives_an_odd_origin_cut`, with its red-proof
  - `ac6_every_new_refusal_is_typed`
  - `ac6_new_checks_run_in_order`
  - `ac6_writer_accepts_what_demosaic_accepts`
  - `ac7_fix_bad_pixels_under_an_odd_origin_cut`
  - `ac7_older_opcode_checks_win_at_an_odd_origin`
  - `ac11_cfa_write_is_deterministic`

  Red on `main`: `CfaPattern` and the new fields do not exist.
- **`tests/dng_write_cfa_corpus.rs`** (new):
  - `ac8_held_colour_files_round_trip_at_every_framing`
  - `ac9_dng_validate_accepts_cfa_outputs_at_the_bar`, with its red-proof
  - `ac10_exiftool_reads_the_cfa_tags`
  - `ac10_dnglab_raw_checksums_match`
- **`tests/dng_write.rs`:** `ac1_mono_outputs_are_byte_identical_to_the_base`, the new mono
  pins added before any `src/` edit (green on `main` by construction: that is the point).
- **`tests/dng_write_corpus.rs`:** `ac1_held_mono_rewraps_are_byte_identical`, likewise.
- **`tests/dng_write_alloc.rs`:** `ac11_cfa_write_allocates_nothing`.
- **`tests/error_kind.rs`:** the new variant in `every_variant_classified`.

**Rule-clause map** (each mutant must turn a test red; write the order mutants first):

| Clause (DEC-090) | Test | Mutant it catches |
|---|---|---|
| 1 `None` is mono | ac1 pins | Photometric 32803 or a CFA tag emitted for `None` |
| 1 `CfaPattern::new` default plane colour | ac2 | `plane_color` `[]` or `[0, 1, 1]` |
| 2 tag types | ac2, ac3 | `CFAPattern` as SHORT; `ColorMatrix1` as RATIONAL; `AsShotNeutral` as SRATIONAL; `BlackLevel` exact as SRATIONAL |
| 2 `CFAPlaneColor` and `CFALayout` always written | ac2, ac3 | omitted when default |
| 2 tag order | `ac2_every_tag_at_once_stays_in_ascending_order` (added at the build: ac3 cannot catch this, because no registered file carries `Copyright`) | 33421/33422 placed after 33432 |
| 2 versions follow DEC-099 | ac2 versions | the CFA path fixing backward at 1.1.0.0 or 1.3.0.0, or `DNGVersion` at 1.4.0.0 |
| 3 Bayer only | ac6 pairing | accept greens not diagonal; accept `[0, 0, 1, 2]`; accept `plane_color` `[2, 1, 0]` |
| 4 pattern verbatim | ac5, ac4 | re-phase by the origin's parity under a cut |
| 4 `FullSensor` keeps `ActiveArea` | ac5 | drop the tag at `FullSensor` |
| 4 odd-origin list-1 rule | ac7 | rule ignored; applied to mono; applied at even origins; applied at `FullSensor`; only `top` checked |
| 4 list-1 rule ranks last | ac7 older checks | the odd-origin refusal placed before the walk or before the version ceiling |
| 5 levels order | ac6 order | `BlackLevelBothForms` after the count |
| 5 exact levels values | ac6 | negative numerator accepted |
| 5 CFA order | ac6 order | plane colour before the pattern count; support before shape |
| 5 colour order | ac6 order | `ColorTagCount` before `MissingColorMatrix`; colour tags before the CFA |
| 5 counts by colours | none in this stage | `ColorMatrix1` fixed at 9: **equivalent here**, because every plane colour other than `[0, 1, 2]` is refused before the colour tags. STAGE-036 makes it observable and must test it |
| 5 `AsShotNeutral` positive | ac6 | zero numerator accepted |
| 5 without a CFA | ac6 | colour tags written on a mono file |
| 5 size query parity | ac6, fuzz | a check in `write_into` only |
| 6 the bar | ac9 + red-proof | a harness that ignores Warnings; one that allows any Warning at whole-area framings |
| 7, 8 | docs review (verify) | not testable; the verify reads the module docs |

**Distinguishing fixtures:**
- The order pairs must each fail both checks, for example a 3-entry pattern with a
  repeated plane colour.
- The phase fixture's origin is odd in both axes, so a top-only or left-only re-phase also
  fails.
- AC7 uses origins odd in one axis each.

**Moved assertions** (pre-approved):
- `tests/error_kind.rs::every_variant_classified` gains the new variant, and its two counts
  move (AC11).
- `every_refusal_is_typed` and `checks_run_in_the_documented_order` gain rows. No existing
  row changes.
- The module docs' first line ("The mono `u16` DNG writer") is reworded.
- No mono pin moves.

## Non-Goals

- Patterns other than the 2×2 Bayer phases, plane colours other than `[0, 1, 2]`, and
  `CFALayout` other than 1 (STAGE-036).
- `ColorMatrix2`, `CalibrationIlluminant1/2`, `ForwardMatrix1/2`, `CameraCalibration1/2`,
  their signatures, `AnalogBalance` and `AsShotWhiteXY` (SPEC-103).
- Develop equality through `develop_color_into` (SPEC-103).
- The rendering and profile tags and `LinearizationTable` (SPEC-104).
- `NewRawImageDigest` (SPEC-103's DEC).
- A public `WriteOptions` from a `Sensor` (SPEC-105). The test helper here is not public.
- `BlackLevelDeltaH/V`, per-channel `WhiteLevel`.
- Compression and tiles (STAGE-037).
- Rewriting `CFAPattern`, `BayerPhase` or any opcode list; insetting the crop.
- Committing any `-PB` file, any written re-wrap or any dng_validate output.

## Notes for the Implementer

- Pin the mono outputs (AC1) in the first commit, before touching `src/`. That is the
  SPEC-082 lesson, and the stage design note asks for it.
- The fixed-size entry array keeps planning allocation-free. Add six slots at their tag
  positions:
  - 33421 and 33422 after `XMLPacket` (700) and before `Copyright` (33432);
  - 50710 and 50711 after `LocalizedCameraModel` (50709) and before
    `BlackLevelRepeatDim` (50713);
  - 50721 after `DefaultCropSize` (50720);
  - 50728 before `BaselineExposure` (50730).
- `Rational` is `{ num: i32, den: i32 }` (`src/ifd.rs:663`). `RATIONAL` fields are
  written as `u32` after §5's positivity checks, so a cast is safe only after the check.
  Use `u32::try_from`, never `as`.
- The pairing test builds a `Sensor` by hand, as `tests/demosaic_oracle.rs:46`
  (`fixture_sensor`) does. Reuse that shape rather than writing a file.
- The dng_validate harness in `tests/dng_write_corpus.rs` (`:459` onward) prints SKIP when
  the env var is unset. Reuse it through a support module rather than copying it.
- Corpus: `IRRADIANCE_CORPUS_DIR=~/PSeven/experiments/crustimg_redo_plus/images`. Never
  copy a `-PB` file, a re-wrap or an SDK output into the repo. Run `just pb-guard` before
  the push.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Re-check every column of a table before writing "measured again". The refresh re-ran the
   probe and said that everything below it held, but the held-file table's `BlackLevel` types
   were never compared, and seven of ten were wrong (FU-3). Also, search for every text that
   describes a rule the spec changes: FU-1 is a message the odd-origin rule made untrue.

2. **Does any template, constraint, or decision need updating?**
   — `DEC-090` is accepted at this ship, unchanged. One new signal,
   `new-variants-go-at-the-end-of-a-published-enum`: the build put eight reasons in the middle of
   `WriteInputError`, which renumbered 13 published variants, and only the semver gate caught it.

3. **Is there a follow-up spec I should write now before I forget?**
   — No. SPEC-103, SPEC-104 and SPEC-105 are already framed, and all three follow-ups are fixed
   here, so nothing is handed to SPEC-106.

4. **Where was the worst defect caught?**
   — build
   *(the enum order, by the semver gate. The verify found wording only: no written byte and no
   check was wrong.)*

5. **What can a user do now that they couldn't before?**
   — Before, the writer took one monochrome plane. After, a caller can write a 2×2 Bayer plane
   with `ColorMatrix1`, `AsShotNeutral` and exact rational black levels. All ten held colour DNGs
   round-trip at all three framings and pass dng_validate at the DEC-090 bar.

## Follow-ups

| id | finding | disposition |
|---|---|---|
| `FU-1` | The odd-origin refusal said opcode 4 "names stored-plane positions"; it names a Bayer phase. The variant's rustdoc and `write_into`'s "Errors" had the same gap | `fixed` at ship: `src/lib.rs` (`UnsupportedOpcodeForFraming`'s message and rustdoc) and `src/dng/write.rs` (`write_into`, "Errors"). Text only |
| `FU-2` | `src/dng/mod.rs` and several places in `README.md` still called the writer monochrome | `fixed` at ship: both reworded. The README gains a Bayer example, compiled by `tests/readme_examples.rs`, and says that Bayer writing is not released yet. The 0.2.7 and PROJ-005 lines stay: they describe what that release shipped. `docs/head-to-head.md` stays: it is a dated comparison |
| `FU-3` | The held-file table's `BlackLevel` type was wrong on seven of ten rows | `fixed` at ship: this spec's table, from each file's tag type (exiftool). The Q3 and SL3 rows now give no type (PATCH-008). The refresh note's "measured again" claim is corrected |

**From the build, not numbered:** the rule-clause map credited AC3 with a tag-order mutant it cannot
catch. The map now names the test the build added for it.
