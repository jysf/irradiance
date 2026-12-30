---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-128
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
  id: PROJ-008
  stage: STAGE-039
repo:
  id: irradiance

handoff:
  from_agent: claude-opus-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: claude-opus-5          # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: 2026-12-29

references:
  decisions: [DEC-105, DEC-018, DEC-025, DEC-089, DEC-051, DEC-016, DEC-009, DEC-021, DEC-079]
  constraints: [no-panics-on-untrusted-input, provenance-recorded-per-algorithm, oracle-must-be-shown-red, test-before-implementation, one-spec-per-pr, library-not-application, no-new-top-level-deps-without-decision]
  related_specs: [SPEC-101, SPEC-019, SPEC-127]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-039's <capability>". Optional; null is acceptable.
value_link: "STAGE-039: the [0, 1] f32 to sRGB16/sRGB8 encoders, so the tone map's output becomes a displayable image"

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
  tokens_estimate: 15000000         # [S], PROJ-005's [S] range 13-20M
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      recorded_at: 2026-12-29
      notes: "Main-loop design on 2026-12-29 by the STAGE-039 orchestrating session (transcript 1ca9c408-059b-411f-bf83-f77669c0f8ce.jsonl), which also ran SPEC-101's cycles; its spend is recorded once, as STAGE-039 orchestration, not split here. The design ran the quantiser probe over all 1,065,353,217 f32 in [0, 1]."
    - cycle: build
      handoff: HANDOFF-265
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 10099510
      estimated_usd: 7.77
      duration_minutes: 30
      recorded_at: 2026-12-29
      notes: "Re-summed after the session ended, 2026-12-29, by the orchestrating session over the whole build transcript 81eda359-4e3e-48de-b956-55bf7d191d64.jsonl (deduped by message.id, largest output each, all claude-opus-5-5, priced per docs/cost-tracking.md Pricing with 1-hour cache writes at 2x). The handback's 8,043,727 tokens and 6.49 USD were a live floor; duration_minutes is the handback's figure, not re-measured. The build is PR 528 (squash-merged as 22f9f18). The handback's original note follows. A FLOOR measured over transcript 81eda359-4e3e-48de-b956-55bf7d191d64.jsonl (the session id in this session's tool-results and tasks paths) after the PR was opened, before the handback commit: 49 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents. Input 98, cache-creation 157,163 (all 1-hour), cache-read 7,846,672, output 39,794, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The handback commit and push come after. Determinism hashes recorded on macOS arm64; the x86_64 CI leg checks them."
    - cycle: verify
      handoff: HANDOFF-266
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 11372816
      estimated_usd: 8.11
      duration_minutes: 45
      recorded_at: 2026-12-29
      notes: "Re-summed after the session ended, 2026-12-29, by the orchestrating session over the whole verify transcript 718b28f5-b4bf-4067-88e7-49e58d54c364.jsonl (deduped by message.id, largest output each, all claude-opus-5-5, priced as the build). The handback's 8,948,735 tokens and 6.70 USD were a live floor taken before the handback commit; duration_minutes is the handback's figure, not re-measured. Verdict approved at 22f9f18, one round, FU-1 and FU-2; the verify is PR 529 (squash-merged as f63c787). The handback's original note follows. A FLOOR measured over transcript 718b28f5-b4bf-4067-88e7-49e58d54c364.jsonl (the session id in this session's tool-results and tasks paths) before the handback commit: 56 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents. Input 112, cache-creation 156,284 (all 1-hour), cache-read 8,761,986, output 30,353, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Verdict APPROVED at 22f9f18 with FU-1 and FU-2."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 4729868
      estimated_usd: 3.72
      recorded_at: 2026-12-29
      notes: "A FLOOR measured live over this ship session's own transcript d406f1f6-8c23-4eff-9aa0-91bb34e90c65.jsonl (the only transcript in this worktree's project directory, anchored on the session id and on this session's scratch red-proof path), before the commit, push, PR and brag entry: 40 unique message.ids, largest output each, all claude-opus-5-5, no subagents. Input 80, cache-creation 94,485 (all 1-hour), cache-read 4,616,782, output 18,521, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. It fixed FU-1 (doc text) and FU-2 (test code, shown red on a scratch copy) and ran the ship bookkeeping."
  totals:
    tokens_total: 26202194
    estimated_usd: 19.60
    session_count: 4
shipped_at: 2026-12-29
---

# SPEC-128: sRGB16 and sRGB8 encoders for display-linear f32

## Context

This is `PROJ-008` (active), `STAGE-039`, the second of its three specs. The stage file and
`SPEC-101` call it "SPEC-102". That ID belongs to `PROJ-007`, so `just new-spec` minted
SPEC-128 for it on 2026-12-29.

`SPEC-101` shipped `tone::tone_map_f32_into`, which maps scene-linear `f32` into
display-linear `f32` in `[0, 1]` (`DEC-089`). Nothing in `tone` can display that output yet.
The three existing encoders take `u16` (`src/tone.rs:82`, `:100`, `:125`). This spec adds the
last step of `PROJ-008`'s pipeline: `[0, 1]` `f32` to 16- and 8-bit sRGB through the committed
`SRGB_ENCODE_16` / `SRGB_ENCODE_8` tables (`DEC-025`). The sRGB OETF stays a table lookup and
the library runs no transcendental.

The brief fixes the shape: quantise to `u16` with `DEC-018`'s round to nearest, then use the
tables. The film-look app's author accepted the 16-bit quantise before the tables on
2026-11-28. `DEC-105` (proposed with this spec) fixes the rest: the arithmetic, the tie rule,
the clamp of finite values outside `[0, 1]` and the refusal of non-finite ones. Its
alternatives say why each was chosen.

## Goal

`tone::encode_srgb16_from_f32_into` and `tone::encode_srgb8_from_f32_into` encode display-linear
`f32` to sRGB `u16` and `u8`. Each quantises every sample to `u16` full scale by the exact rule
in `DEC-105` and looks it up in the existing table. Non-finite input is refused, with nothing
written.

## Inputs

- **Files to read:** `src/tone.rs` (the encoders at `:82-131`, `require_matching_length` at
  `:63`, `tone_map_f32_into` at `:306-345` as the shape to copy, `TONE_MAP_VERSION` at `:133-139`,
  the source scan in the unit tests); `src/lib.rs` (`NonFiniteToneMapInput` at `:1477` as the
  variant to copy, its `Display` arm at `:2155`, `Error::kind`'s `CallerError` arm at
  `:2266-2268`); `tests/determinism.rs` (`hash_u16` at `:66`, `hash_f32` at `:72`, the tone-map
  section at `:990-1080`); `tests/support/tone_map_sweep.rs` (the sweep generator, reused);
  `tests/tone_oracle.rs` (the existing table oracle, unchanged); `tests/error_kind.rs`;
  `docs/determinism.md` (the `tone` rows at `:53-55`); `docs/provenance-ledger.md` (the sRGB
  row at `:49`).
- **External APIs:** none.

## Outputs

- **Files modified:**
  - `src/tone.rs`: the two functions, a private `quantise_unit_f32(x: f32) -> u16`, the module
    docs (a fifth item under "Three representations", which the build renames to say there
    are several), `TONE_MAP_VERSION`'s rustdoc (it now names the quantiser too), and unit
    tests.
  - `src/lib.rs`: one `Error` variant, its `Display` arm and its `kind` row.
  - `tests/determinism.rs`: a `hash_u8` helper, four hashes, their committed constants and a
    red-proof.
  - `tests/error_kind.rs`: one row and the count comment.
  - `docs/determinism.md`: a row for the two encoders and a short section.
  - `docs/provenance-ledger.md`: a row for the quantiser.
  - `CHANGELOG.md` (Unreleased): the new API.
- **Files created:** `tests/srgb_f32_encode.rs` (behaviour, refusals, the sweep, the oracle
  and its red-proof).
- **New public items in `irradiance::tone`:**

  ```rust
  pub fn encode_srgb16_from_f32_into(src: &[f32], dst: &mut [u16]) -> Result<(), Error>;
  pub fn encode_srgb8_from_f32_into(src: &[f32], dst: &mut [u8]) -> Result<(), Error>;
  ```

- **New `Error` variant** (`ErrorKind::CallerError`, `DEC-051`):
  `NonFiniteSrgbEncodeInput { index: usize }`, the lowest index within the `src` slice
  passed. Its `Display`: "sRGB encode input sample {index} is NaN or infinite, which has no
  display value".
- **Options:** none. Neither function takes any.

### The rule (`DEC-105`), exactly

1. If `dst.len() != src.len()`: the existing `OutputBufferWrongLength { expected: src.len(),
   actual: dst.len() }`. Then, if any `src[i]` is NaN or ±inf: `NonFiniteSrgbEncodeInput`
   naming the **lowest** such `i`. Nothing in `dst` is written unless both checks pass.
2. Per sample, in this order:
   ```text
   if x <= 0.0 -> q = 0          (negatives and −0.0)
   if x >= 1.0 -> q = 65535
   q = (f64::from(x) * 65535.0 + 0.5) as u16
   ```
3. `encode_srgb16_from_f32_into` writes `SRGB_ENCODE_16[q]` and `encode_srgb8_from_f32_into`
   writes `SRGB_ENCODE_8[q]`. So each output equals the existing `encode_srgb16_into` /
   `encode_srgb8_into` applied to `q`, bit for bit. The lookup uses `.get(..).copied()
   .unwrap_or(0)`, as the existing encoders do (`src/tone.rs:104-110`).
4. Use `f64` basic operations only: no `mul_add`, no transcendental, no `f32` arithmetic.
   The product is exact, so an FMA would give the same rounding, but the rule is still
   written as separate operations.

### Design probe (2026-12-29, scratch, release build, every `f32` in `[0, 1]`)

Rule 2 ran over all 1,065,353,217 bit patterns from `0x0000_0000` to `0x3f80_0000`, against an
integer oracle computed from the bits (`m · 65535` in `u128`, rounded half up by a shift):

| Measured | Result |
|---|---|
| Rule 2 differs from the integer oracle | 0 inputs |
| Non-decreasing in input order | yes, 0 decreasing steps |
| Exact ties (`x · 65535` a half-integer) | one, `x = 0.5` (`0x3f00_0000`), `q = 32768` |
| Largest `x` with `q = 0` | `0x3700_0080` (7.6295e-6); `0x3700_0081` gives `q = 1` |
| `v / 65535.0` as `f32` (`to_linear_f32_into`'s rule) quantises back to `v`, every `v` in `0..=65535` | 0 failures |
| Mutant: rule 2 in `f32` | differs on 32,768 inputs |
| Mutant: truncation, `(f64::from(x) * 65535.0) as u16` | differs on 75,496,896 inputs |
| Mutant: scale by 65536, clamped to 65535 | differs on 12,615,551 inputs |
| Mutant: round half to even | differs on 0 inputs (the only tie agrees), so it is not a mutant this spec can catch |

## Acceptance Criteria

Thresholds are pre-registered here. A measured value outside one is reported, never fixed by
widening the bound.

- [ ] **AC1, the anchors.** `0.0 → q 0`, `1.0 → q 65535`, `0.5 → q 32768`,
  `f32::from_bits(0x3700_0080) → q 0`, `f32::from_bits(0x3700_0081) → q 1`, and the
  largest `f32` below 1.0 → `q 65535`. These are checked on the private quantiser in a unit
  test, and through both encoders as `SRGB_ENCODE_*[q]` in `tests/srgb_f32_encode.rs`.
- [ ] **AC2, agreement with the `u16` encoders.** For every `v` in `0..=65535`, encoding
  `tone::to_linear_f32_into`'s output for `v` gives the same bits as
  `encode_srgb16_into` / `encode_srgb8_into` on `v`. That is all 65,536 codes, for both
  encoders.
- [ ] **AC3, the clamp.** Every negative finite input and `−0.0` encodes as `q = 0`. Every
  finite input at or above 1.0 (`1.0`, `1.5`, `1e30`, `f32::MAX`) encodes as `q = 65535`,
  for both encoders.
- [ ] **AC4, the oracle.** The private quantiser equals the integer oracle **exactly**, with
  zero tolerance, on the boundary sweep. The boundary sweep is, for every `k` in `0..65535`,
  `c = ((k as f64 + 0.5) / 65535.0) as f32` and the bit patterns one below and one above it
  (196,605 points), plus the
  strided sweep of `[0, 1]` (stride 4,099 over the bit patterns `0..=0x3f80_0000`). Through
  the table, both encoders equal `SRGB_ENCODE_*[oracle(x)]` on the same points. The oracle is
  shown red on each designed fault (below), and the true outputs are the green negative
  control (`DEC-009`).
- [ ] **AC5, refusals.** A length mismatch gives `OutputBufferWrongLength` with
  `expected = src.len()`. A non-finite input gives `NonFiniteSrgbEncodeInput` naming the
  lowest bad index. Length is checked first. `dst` is bit-identical to its prior contents
  after every refusal. Each case runs for both encoders.
- [ ] **AC6, no panic, the fuzz substitute.** The `SPEC-101` sweep
  (`tests/support/tone_map_sweep.rs`, 4,608 bit patterns) never panics in either encoder. The
  count of cases is asserted. Every finite case returns `Ok` with `SRGB_ENCODE_*[oracle(x)]`,
  and every non-finite case returns `NonFiniteSrgbEncodeInput { index: 0 }`.
- [ ] **AC7, determinism.** Four committed FNV-1a hashes are recorded on arm64 and checked on
  the x86_64 CI leg, asserted beside `TONE_MAP_VERSION == "1"`. They are the 16-bit and 8-bit
  encodes of two inputs:
  - (a) `tone_map_input()` itself. This is the unclamped colour plane and the sweep's finite
    values, so it holds negatives and values above 1.0 and exercises the clamp.
  - (b) `tone_map_f32_into(tone_map_input(), Default)`, the end-to-end path.
- [ ] **AC8, slice invariance.** Encoding AC7's input (a) in slices gives output
  bit-identical to encoding it whole. This holds for splits at every 4,096th index and at
  every index of the first 64, for both encoders.
- [ ] **AC9, nothing else moves.** Every existing determinism hash (the four `TONE_MAP` and
  colour ones included), every existing `tone` test and the committed tables are unchanged.
  `[dependencies]` stays empty. The source scan passes on `src/tone.rs` with no new
  allowance.
- [ ] **AC10, the documented contract.** The rustdoc of both functions states:
  - rule 2 exactly, as above;
  - that the output equals the `u16` encoder applied to `q`;
  - that values above 1.0 clip, so a caller who wants highlights rolled off calls
    `tone_map_f32_into` first;
  - the clamp of negatives and the refusal of NaN and ±inf;
  - that the 8-bit encoder goes through the 16-bit `q`, not an 8-bit quantise;
  - slice invariance, and that a refusal's index is relative to the slice passed.

  `tests/srgb_f32_encode.rs::rustdoc_states_the_contract` asserts that the doc comment above
  each `pub fn` contains the rule's `65535.0 + 0.5` line and the phrases `tone_map_f32_into`,
  `clip` and `slice`. It states **no numeric GPU tolerance**. `SPEC-101/FU-1` showed that an
  unmeasured ulp claim in a doc is a defect.

## Failing Tests

Written at design; the build makes them pass. "Red" says how each is seen failing first.

- **`src/tone.rs` (unit tests)**
  - `"quantise_unit_f32_pins_the_anchors"`: AC1 on `quantise_unit_f32`. Red: does not compile
    before the helper exists.
  - `"quantise_unit_f32_matches_the_integer_oracle_on_the_boundary_sweep"`: AC4, exact, on the
    boundary and strided sweeps. The integer oracle lives in the test module and is written
    from `DEC-105`'s text, not from the helper. The test also asserts that the boundary sweep
    holds exactly 196,605 points and that both `q = k` and `q = k + 1` occur among each
    `k`'s three points, so the sweep really straddles every boundary.
- **`tests/srgb_f32_encode.rs`**
  - `"anchors_encode_through_the_tables"`: AC1 through both encoders.
  - `"to_linear_f32_output_encodes_like_the_u16_encoders"`: AC2, all 65,536 codes.
  - `"out_of_range_finite_input_clamps"`: AC3. The negatives are `[-0.0, -f32::from_bits(1),
    -f32::MIN_POSITIVE, -0.5, -1e30, f32::MIN]`; the values above are `[1.0, 1.5, 1e30,
    f32::MAX]`.
  - `"encoders_match_the_integer_oracle"`: AC4's through-the-table check. It carries its own
    copy of the integer oracle, because a test binary cannot reach the unit test's copy.
  - `"the_oracle_is_red_on_each_designed_fault"`: the comparison
    `disagreements(inputs, q_values) -> usize` counts the points where `q_values` differs
    from the integer oracle. On the boundary sweep it is fed:
    - `q` from a reference copy of rule 2 in the test, which must give 0 (the negative
      control);
    - `q` computed in the test by M1 (truncation), M2 (`· 65536`) and M3 (`f32`), each of
      which must give > 0. The probe counts on this sweep are M1 98,303, M2 98,812 and
      M3 32,768, and the test asserts those exact counts;
    - the true `q` with one element moved by 1, which must give exactly 1.

    This is `DEC-021`'s in-process shape: the subject is the comparison over `(input, q)`
    pairs, and a mutant produces such pairs. No crate copy is rebuilt.
  - `"refusals_come_in_rule_order"`: one call with a bad length and a NaN gives
    `OutputBufferWrongLength { expected: 8, actual: 7 }`; with the length fixed it gives
    `NonFiniteSrgbEncodeInput`. Both encoders (AC5).
  - `"non_finite_input_names_the_lowest_bad_index"`: `[0.1, 0.2, 0.5, NaN, 0.3, 0.3, 0.3,
    +inf] → index 3`; `-inf` at 0 → 0; `+inf` only at the last index → `len − 1`. A quiet NaN
    with a payload (`0x7fc0_0001`), a negative NaN (`0xffc0_0000`) and a signalling NaN
    (`0x7f80_0001`) are each refused (AC5).
  - `"nothing_is_written_on_any_refusal"`: `dst` is prefilled with a sentinel (`0xa5a5` for
    `u16`, `0xa5` for `u8`). For both refusals, with the bad input at the **last** index for
    the non-finite case, every `dst` element is unchanged after (AC5).
  - `"empty_buffers_are_ok"`: `src = []`, `dst = []` → `Ok`, both encoders.
  - `"every_sign_and_exponent_never_panics"`: AC6. The case counter is asserted equal to
    `SWEEP_CASES_PER_OPTION_SET` (4,608) per encoder.
  - `"slices_give_bit_identical_output"`: AC8. A second fixture puts NaN at whole-buffer
    index 10 and splits at 8, and asserts the second slice's refusal names index 2.
  - `"rustdoc_states_the_contract"`: AC10. Red: the functions do not exist yet.
- **`tests/determinism.rs`**
  - `"srgb_f32_encode_hash_matches_committed"`: AC7. It asserts `TONE_MAP_VERSION == "1"`,
    asserts that input (a) holds a negative and a value above 1.0, and then compares the four
    hashes with `SRGB_F32_ENCODE_COMMITTED`. The build records the constants on arm64 and the
    x86_64 leg checks them. A disagreement is a finding to report, not a constant to
    re-record.
  - `"srgb_f32_encode_determinism_red_proof"`: the control reproduces the committed hashes
    through the same code path. Each of these must move its hash: the truncation mutant
    (computed in the test, then put through the table) and the true 16-bit output with one
    LSB flipped.
- **`tests/error_kind.rs`**: one row, `CallerError`, with the count comment updated (a moved
  assertion). `every_variant_classified` fails by name until the row is added.

**Rule-clause map** (`DEC-105`):

| Clause | Test | Where it changes the output |
|---|---|---|
| length checked first (an order word) | `refusals_come_in_rule_order` | a bad length and a NaN in one call |
| lowest bad index (an order word) | `non_finite_input_names_the_lowest_bad_index` | NaN at 3 and inf at 7 → 3 |
| scan before write | `nothing_is_written_on_any_refusal` | bad sample at the last index; a build that writes as it goes has written `0..len−1` |
| `x ≤ 0 → 0` | `out_of_range_finite_input_clamps` | `-0.5 → 0` |
| `x ≥ 1 → 65535` | `out_of_range_finite_input_clamps`, anchors | `1.5 → 65535` |
| `· 65535`, not `· 65536` | anchors, the oracle on the boundary sweep | `0x3700_0080 → 0`, `0.75 → 49151` |
| round half up, not truncation | anchors, oracle | `0.5 → 32768`; truncation gives 32767 |
| `f64`, not `f32` | anchors, the oracle on the boundary sweep | `0x3700_0080 → 0`; the sweep holds all 32,768 differing inputs (probe) |
| 8-bit through the 16-bit `q` | `to_linear_f32_output_encodes_like_the_u16_encoders` (8-bit half) | any `v` where an 8-bit quantise would land elsewhere |
| per-sample, no cross-sample state | `slices_give_bit_identical_output` | any split point |
| the new variant is `CallerError` | `tests/error_kind.rs` | its row |

**Distinguishing fixtures** (each mutant's value at the named point; all from the probe or
exact arithmetic):

| Mutant | Fixture | Right | Mutant |
|---|---|---|---|
| M1 truncation | `x = 0.5` | `q 32768` | `q 32767` |
| M2 `· 65536` | `x = 0.75`; `0x3700_0080` | `q 49151`; `q 0` | `q 49152`; `q 1` (98,812 of the boundary sweep's 196,605 points differ) |
| M3 rule 2 in `f32` | `0x3700_0080` | `q 0` | `q 1`; the boundary sweep holds all 32,768 of its differing inputs (probe) |
| M4 negatives not clamped (`-0.5` sent through the cast) | `x = -0.5` | `q 0` | `q 0`, because Rust's `as` saturates; this clamp is unobservable and is pinned only as documented behaviour |
| M5 NaN encoded as 0 instead of refused | `[.., NaN@3, ..]` | `Err` index 3 | `Ok` |
| M6 last bad index | `[.., NaN@3, .., inf@7]` | 3 | 7 |
| M7 write as you go | bad at the last index | sentinel kept | `0..len−1` written |
| M8 non-finite checked before length | bad length and NaN | `OutputBufferWrongLength` | `NonFiniteSrgbEncodeInput` |
| M9 8-bit quantise (`(x · 255 + 0.5)` then a lookup) | AC2's 8-bit half | `encode_srgb8_into(v)` | differs |
| M10 state across samples | split at index 8 | whole = sliced | differs |

M4 needs a word. It cannot fail anywhere: `f64` to `u16` `as` casts saturate at 0, so the
`x <= 0.0` branch only documents the clamp. It stays in the rule for readability, and
`DEC-105` says it is equivalent to the saturating cast. The same holds for `x >= 1.0`. Above
1.0 the cast saturates at 65535, and at exactly `x = 1.0` it gives 65535 too, because 65535.5
truncates.

**Moved assertions.**
- `tests/error_kind.rs`: the table gains one row and the count comment changes.
- `src/tone.rs`'s module docs: the "Three representations" heading and list gain the two
  encoders. `TONE_MAP_VERSION`'s rustdoc gains "and the `f32` encoders' quantiser". These are
  documentation moves, with no assertion behind them.
- No existing behaviour changes, so no existing pin, oracle or fixture moves.

**Claims about existing code**, with where each was read:
- The `u16` encoders look up with `.get(usize::from(sample)).copied().unwrap_or(0)`
  (`src/tone.rs:104-110`, `:128`).
- `require_matching_length(expected, actual)` returns `OutputBufferWrongLength`
  (`src/tone.rs:63-68`).
- `NonFiniteToneMapInput { index }` is the shape to copy (`src/lib.rs:1477-1481`), and it is
  `CallerError` in `kind` (`src/lib.rs:2268`).
- `tests/support/tone_map_sweep.rs` exports `SWEEP_CASES_PER_OPTION_SET = 4,608`
  (`tests/support/tone_map_sweep.rs:19`).
- `tone_map_input()` is the colour fixture's plane followed by the sweep's finite values
  (`tests/determinism.rs:1008-1012`). `hash_u16` and `hash_f32` exist (`:66`, `:72`); there is
  no `hash_u8` yet.

## Non-Goals

- Hable (`SPEC-127`) and its follow-ups `SPEC-101/FU-2` and `FU-3`. That includes the scan's
  path forms: do not widen the source scan here.
- A public quantiser, or an in-place or fused tone-map-and-encode entry (`DEC-105` open
  questions 1 and 2).
- Any new table, a change to the committed tables, or to `tests/tone_oracle.rs`.
- Threading or SIMD.
- A fuzz target (`DEC-089` §6's reasoning applies: no offsets, no indexing; AC6 is the sweep).

## Notes for the Implementer

- Write rule 2 in the given order; the hashes pin it. Use `x <= 0.0` and `x >= 1.0` (NaN is
  already refused). `clippy::indexing_slicing` is deny, so do the lookups with `.get`.
- Share the scan and the per-sample loop between the two encoders through one private
  generic helper or two small ones. Duplicating them is acceptable if it reads more plainly.
- The provenance row is class 1, our own arithmetic (`DEC-018`'s round half up, `DEC-105`),
  with no implementation read.
- Record the hashes on arm64 (macOS) and let CI's x86_64 leg check them. Say in the handback
  which arch recorded them.
- Measure every number you write into a doc. If a doc wants an error figure, measure it over
  the whole domain or leave it out (`SPEC-101/FU-1`).

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Give every committed hash its own red-proof at design, not only the ones the probe was
   about. The design's red-proof shape named only the two 16-bit hashes, so the two 8-bit
   hashes and the new `hash_u8` helper landed with nothing showing they could move (FU-2), and
   the module doc's "the length is the one check" claim was not re-read when the `f32`
   encoders added a second check (FU-1). Both were fixed at this ship.

2. **Does any template, constraint, or decision need updating?**
   — `DEC-105` is accepted at this ship, unchanged. No template or constraint change. FU-2 is
   the same shape as `named-tests-can-pass-vacuously` (a check that would pass whatever its
   input), but one hash helper missing a reference vector is one instance, fixed here, not new
   evidence worth a signal entry.

3. **Is there a follow-up spec I should write now before I forget?**
   — No. Both follow-ups are fixed at this ship. SPEC-127 (Hable) is already framed in
   `STAGE-039`, and the tone mapper's release belongs to `STAGE-040`.

4. **Where was the worst defect caught?**
   — verify
   *(FU-2, a hash with no red-proof, and FU-1, a stale doc claim. Neither is a code defect, and
   the build's one test fix in `4136c33` was caught in build.)*

5. **What can a user do now that they couldn't before?**
   — Before, `tone_map_f32_into`'s `[0, 1]` output could not be displayed without the caller
   writing their own quantiser. After, `tone::encode_srgb16_from_f32_into` and
   `encode_srgb8_from_f32_into` encode it to sRGB through the committed tables, with an exact
   round-half-up quantiser shown equal to an integer oracle over all 1,065,353,217 `f32` in
   `[0, 1]`, deterministic across arches and refusing non-finite input.

## Follow-ups

| id | finding | disposition |
|---|---|---|
| `FU-1` | The module docs' "Caller-owned buffers" section and the `require_matching_length` doc said the length is the only check before an encoder writes; the `f32` encoders and `tone_map_f32_into` also refuse non-finite input (and the tone map bad options) first | `fixed` at ship — `src/tone.rs:56-67` (module docs) and `src/tone.rs:72-77` (`require_matching_length` doc), doc text only |
| `FU-2` | `srgb_f32_encode_determinism_red_proof` moved only the two 16-bit hashes; the two 8-bit hashes and `hash_u8` had no red-proof, so a `hash_u8` that ignored its input would still match its constant | `fixed` at ship — `tests/determinism.rs:1208` (`truncation_mutant_srgb8`, M1 through `SRGB_ENCODE_8`), `tests/determinism.rs:1243` (the 8-bit loop: truncation and a one-LSB flip move hashes 1 and 3), `tests/determinism.rs:1269` (`hash_u8_reads_its_input`: the FNV-1a 64 reference vectors and two inputs one bit apart). Test code only, no constant changed. Shown red on a scratch copy outside the worktree: a `hash_u8` that returns a constant fails `hash_u8_reads_its_input`, the red-proof's control and the committed-hash test; a no-op flip fails the new 8-bit loop with "sRGB8 hash 1 blind to a one-bit output change" |

**The verify's note (not a finding).** None of the four hashes catches M3, the rule computed
in `f32`: it differs on only 32,768 inputs in `[0, 1]`, and none of them is in the hash
inputs. The oracle (`encoders_match_the_integer_oracle`) and the anchors catch it exactly,
which is where `DEC-105` puts the exactness guarantee; the hashes are a cross-arch check, not
the exactness proof. The verify's nit (`.unwrap_or_default()` against `DEC-105`'s
`.unwrap_or(0)`, the same value and unreachable) needs no change.
