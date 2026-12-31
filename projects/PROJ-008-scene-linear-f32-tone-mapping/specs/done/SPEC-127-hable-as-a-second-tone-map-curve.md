---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-127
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
  created_at: 2026-12-30

references:
  decisions: [DEC-107, DEC-089, DEC-105, DEC-033, DEC-009, DEC-021, DEC-016, DEC-051]
  constraints: [no-panics-on-untrusted-input, provenance-recorded-per-algorithm, oracle-must-be-shown-red, test-before-implementation, one-spec-per-pr, library-not-application, no-new-top-level-deps-without-decision]
  related_specs: [SPEC-101, SPEC-128]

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
value_link: "STAGE-039: Hable as the second curve through SPEC-101's shared white_point, so a caller can pick a filmic roll-off"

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
  tokens_estimate: 15000000         # [S], PROJ-005's [S] range 13-20M; SPEC-128 [S] landed at 26.2M
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      recorded_at: 2026-12-30
      notes: "Main-loop design on 2026-12-30 by the SPEC-127 orchestrating session, which also runs this spec's build, verify and ship cycles as separate sessions; its spend is recorded once, as STAGE-039 orchestration, not split here. The design re-ran the Hable probe over all 2,139,095,040 non-negative finite f32 at nine option sets."
    - cycle: build
      handoff: HANDOFF-268
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 14005077
      estimated_usd: 10.10
      duration_minutes: 55
      recorded_at: 2026-12-31
      notes: "Re-summed after the session ended, 2026-12-31, by the orchestrating session over the whole build transcript 85f7f1c5-c918-4015-90d0-c83917631aa1.jsonl: 74 unique message.ids, largest output each, all claude-opus-5-5, no subagents. Input 152, cache-creation 187,150 (all 1-hour), cache-read 13,763,811, output 53,964, priced per docs/cost-tracking.md Pricing with 1-hour cache writes at 2x. The handback's 11,081,247 tokens and 8.37 USD were a live floor; duration_minutes is the handback's figure, not re-measured. The build is PR 536 (squash-merged as 55b89cd). The handback's original note follows. A FLOOR measured over transcript 85f7f1c5-c918-4015-90d0-c83917631aa1.jsonl (the session id in this session's tool-results and tasks paths) after the PR was opened, before the handback commit: 61 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents. Input 124, cache-creation 176,099 (all 1-hour), cache-read 10,857,996, output 47,028, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Determinism hashes recorded on macOS arm64; the x86_64 CI leg checks them."
    - cycle: verify
      handoff: HANDOFF-270
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 9828347
      estimated_usd: 7.47
      duration_minutes: 60
      recorded_at: 2026-12-31
      notes: "Re-summed after the session ended, 2026-12-31, by the orchestrating session over the whole verify transcript 6296caf6-af01-41ea-8335-a201a9df7bed.jsonl: 58 unique message.ids, largest output each, all claude-opus-5-5, no subagents. Input 118, cache-creation 162,486 (all 1-hour), cache-read 9,624,457, output 41,286, priced as the build. The handback's 6,919,093 tokens and 5.51 USD were a live floor taken before the handback commit; duration_minutes is the handback's figure, not re-measured. Verdict approved at 55b89cd, one round, FU-1 to FU-3; the verify is PR 539 (squash-merged as f4abf7a). The handback's original note follows. A FLOOR measured over transcript 6296caf6-af01-41ea-8335-a201a9df7bed.jsonl (the session id in this session's scratchpad tool-results and tasks paths) before the handback commit: 44 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents. Input 88, cache-creation 144,431 (all 1-hour), cache-read 6,746,909, output 27,665, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. APPROVED at 55b89cd with three follow-ups (FU-1 to FU-3), none ship-blocking."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 13516375
      estimated_usd: 9.45
      recorded_at: 2026-12-31
      notes: "A FLOOR measured live over this ship session's own transcript 7a3f2ad3-e692-4ea3-af44-eb9c1c312528.jsonl (anchored on the session id in this session's tool-results and tasks paths; the only transcript in this worktree's project directory), before the commit, push, PR and brag entry: 81 unique message.ids, largest output each, all claude-opus-5-5, no subagents. Input 162, cache-creation 170,849 (all 1-hour), cache-read 13,301,614, output 43,750, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. It fixed FU-1 and FU-3 (doc text) and FU-2 (test code, shown red on a scratch copy), accepted DEC-107, shipped STAGE-039 and framed the tunable-Hable-constants spec in a new stage."
  totals:
    tokens_total: 37349799
    estimated_usd: 27.02
    session_count: 4
shipped_at: 2026-12-31
---

# SPEC-127: Hable as a second tone-map curve

## Context

`PROJ-008`, `STAGE-039`, the stage's last backlog line. `SPEC-101` and the stage call this spec
"SPEC-103"; that ID belongs to `PROJ-007`, so SPEC-127 was minted for it at SPEC-101's ship
(2026-12-28). SPEC-101 (extended Reinhard, `DEC-089`) and SPEC-128 (the `f32` sRGB encoders,
`DEC-105`) shipped in 0.3.2. This spec goes in a later 0.3.x release (the stage's "Release
split" note).

`tone_map_f32_into` has one curve, `ToneMapCurve::ExtendedReinhard` (`src/tone.rs:177-208`).
The enum is `#[non_exhaustive]` (`src/tone.rs:176`) so that Hable is additive. `DEC-089` open
questions 4 and 5 already fix two points: Hable's linear white `W` comes through the shared
`white_point` field with a per-curve default of 11.2, and the published 2.0 exposure bias is
left out. `DEC-107` (proposed with this spec) fixes the rest: the constants, the arithmetic
form and the saturation.

Carried in from SPEC-101's verify (HANDOFF-264), dispositioned to this spec at SPEC-101's ship:

- **`SPEC-101/FU-2`: the tone-map hashes do not pin the white-point arithmetic.** Both hash
  option sets in `tests/determinism.rs:1005-1013` are dyadic, where `l / (w * w)` and
  `l / w / w` are equal. The frame asked for a non-dyadic hash with that reorder as its
  red-proof row. **The design probe shows the reorder cannot fail anywhere**: over every
  non-negative finite `f32`, at eight option sets including (1.3, 11.2), (1.7, 5.3) and
  (0.37, 2.9), it changes 0 outputs. The `f64` difference never crosses an `f32` rounding
  boundary, so no hash or test can catch it. This spec adds the non-dyadic hash, with the
  `f32`-arithmetic mutant and a one-bit flip as its red-proof rows, and pins the reorder's
  invisibility as a test, so the finding closes on evidence instead of a missing row.
- **`SPEC-101/FU-3`: the source scan matches only the method-call form.** `banned_calls_in`
  (`src/tone.rs:643-649`) looks for `.mul_add(` and friends (`src/tone.rs:617-640`), so
  `f64::mul_add(..)`, `f64::powf(..)` and a function pointer such as `map(f64::sqrt)` pass
  it. Hable's curve is the next code on that path, so the scan learns the path forms first.

## Goal

`tone_map_f32_into` gains `ToneMapCurve::Hable`: John Hable's Uncharted 2 operator, normalised
at the white point (default 11.2), in the exact cancellation-free `f64` form `DEC-107` fixes,
with an independent oracle and cross-arch hashes. The source scan also catches the path-call
forms, and a non-dyadic Reinhard hash is added, while no existing output changes.

## Inputs

- **Files to read:** `src/tone.rs` (the enum at `:170-208`, `default_white_point` at
  `:210-220`, `extended_reinhard` at `:260-272`, `tone_map_f32_into` at `:274-361` with its
  `match` at `:354-360`, `TONE_MAP_VERSION` at `:145-154`, the scan at `:613-706`, the
  defaults unit test at `:708-723`); `tests/tone_map.rs` (the shapes to copy, the no-panic
  sweep at `:432-472`, the rustdoc test at `:401-430`, slice invariance at `:362-399`);
  `tests/tone_map_oracle.rs` (the oracle shape: `oracle` at `:41`, `disagreements` at `:65`,
  `inputs` at `:89-98`, the red-proof at `:200-267`); `tests/determinism.rs` (the tone-map
  section at `:999-1121`: `tone_map_input` at `:1016`, `TONE_MAP_COMMITTED` at `:1039`,
  `f32_arithmetic_mutant` at `:1071`, the red-proof at `:1085`); `docs/determinism.md` (the
  tone-map row at `:55` and section at `:142`); `docs/provenance-ledger.md` (the Reinhard row
  at `:50`).
- **External source:** John Hable, "Filmic Tonemapping Operators", filmicworlds.com, 5 May
  2010, http://filmicworlds.com/blog/filmic-tonemapping-operators/. The build need not
  re-read it: `DEC-107` §2 and the rule below carry every constant. If the build does read it,
  it reads the formula and constants only (provenance below).

## Outputs

- **Files modified:**
  - `src/tone.rs`: the `Hable` variant and its rustdoc, its `default_white_point` arm, a
    private `hable(x: f32, e: f64, w: f64, hw: f64) -> f32` (or an equivalent shape) and a
    private `hable_h(t: f64) -> f64`, the `Hable` arm of `tone_map_f32_into`'s `match`, the
    rustdoc of `tone_map_f32_into` (both curves' rules), the module docs, the source scan
    (FU-3) and unit tests.
  - `tests/tone_map.rs`: Hable's behaviour tests, and the moved assertions below.
  - `tests/tone_map_oracle.rs`: Hable's independent form, its green run and its red-proof.
  - `tests/determinism.rs`: two Hable hashes, one non-dyadic Reinhard hash, their committed
    constants and red-proofs.
  - `docs/determinism.md`: a Hable row and section, and the non-dyadic hash.
  - `docs/provenance-ledger.md`: a row for Hable.
  - `CHANGELOG.md` (Unreleased): the new variant.
- **Files created:** none.
- **New public item:** `ToneMapCurve::Hable`. `ToneMapCurve::Hable.default_white_point()`
  returns `11.2`. `ToneMapOptions::default()` is unchanged: curve `ExtendedReinhard`,
  exposure 1.0, white point `None`.
- **New errors, options or flags:** none. Hable uses `DEC-089`'s options, ranges and
  refusals, in the same order.

### The rule (`DEC-107`), exactly

With `e = options.exposure` and
`w = options.white_point.unwrap_or(ToneMapCurve::Hable.default_white_point())` (11.2):

```text
h(t) = (t * (42.0 * t + 5.0)) / (t * (45.0 * t + 150.0) + 18.0)

if x <= 0.0 -> +0.0
l = f64::from(x) * e
if l >= w   -> 1.0
out = (h(l) / h(w)) as f32
```

- Write `h` with exactly these operations in this order, in `f64`: no `mul_add`, no
  transcendental, no `f32` arithmetic. `h(w)` may be computed once per call, before the loop;
  it is the same `f64`.
- `h` is the post's `((t(At + CB) + DE) / (t(At + B) + DF)) − E/F` with A 0.15, B 0.50,
  C 0.10, D 0.20, E 0.02, F 0.30, rewritten over a common denominator: the `DE·F` and `E·DF`
  terms cancel, and multiplying through by 1000 leaves integer coefficients. It is the same
  function, not a rescaling.
- The refusals and their order are `DEC-089` §2's, unchanged and shared by both curves.

### Design probe (2026-12-30, scratch crate, release build)

Over every non-negative finite `f32` (2,139,095,040 bit patterns, `0` to `0x7f7f_ffff`), at
nine `(exposure, white point)` option sets: (1, 11.2), (1, 4), (1.3, 11.2), (1, 1),
(1, 2⁻²⁴), (1, 2²⁴), (2²⁴, 11.2), (2⁻²⁴, 11.2) and (1.3, 4). It reproduces an earlier probe
handed over by the STAGE-039 orchestrator.

| Measured | Result |
|---|---|
| Decreasing steps in input order | 0 at every option set |
| Outputs outside `[0, 1]`, or `-0.0` | 0 at every option set |
| Rule vs the independent A–F form (the oracle below) | at most 1 ulp at every option set; 0 inputs more than 1 ulp |
| Every `a·b + c` in `h` contracted to `mul_add` | 0 outputs differ, at every option set |
| `h(l) · (1/h(w))` instead of the divide | at most 1 ulp, on 303 to 297,861 inputs per option set |
| The post's literal form | more than 1 ulp off on 787,882,244 inputs at (1, 11.2), the largest of them about 6.08e-10; largest absolute error 6.0e-8 over the nine sets |
| The same form in `f32` (a GPU port) | up to 5 ulps at (1, 11.2), 6 at (1, 4) and (1.3, 4); 16,777,216 ulps at w = 2⁻²⁴ |
| Reinhard's `l / (w * w)` reordered to `l / w / w` (FU-2) | 0 outputs differ, at (1, 11.2), (1.3, 11.2), (1, 3), (1, 0.7), (1.7, 5.3), (0.37, 2.9), (1, 1e-3) and (1, 100) |

Mutants over all inputs (inputs that differ from the rule, of 2.14e9):

| Mutant | (1, 11.2) | (1, 4) | (2, 11.2) |
|---|---|---|---|
| GDC slide constants (A 0.22, B 0.30, E 0.01) | 1,093,874,408 | 1,082,130,417 | |
| exposure bias 2.0 built in | 1,093,874,481 | 1,082,130,429 | |
| no normalisation by `h(w)` | 1,093,874,479 | 1,082,130,430 | |
| normalised by `h(11.2)` whatever `w` is | 0 | 1,082,130,429 | |
| saturation replaced by a clamp to 1.0 | 0 | 0 | |
| Reinhard computed in the Hable arm | 1,093,874,477 | 1,082,130,419 | |
| exposure dropped from the curve (kept in the `l >= w` test) | 0 | 0 | 1,085,485,875 |
| `f32` arithmetic | 451,809,345 | 628,523,757 | |

Two of these cannot fail where the table says 0, and the tests use them where they can: the
fixed-`h(11.2)` mutant needs `w ≠ 11.2`, and exposure needs `e ≠ 1`. The clamp row cannot
fail at all: `h` is strictly increasing (its derivative's numerator is
`6075t² + 1512t + 90 > 0`), so for `l ≥ w` the ratio is at least 1 and a clamp gives 1.0 too.
The saturation branch is therefore checked only against a mutant with neither branch nor
clamp, whose outputs exceed 1.

On the oracle test's own input set (`tests/tone_map_oracle.rs::inputs`, 32,653 points: the
65,537-stride sweep, `f32::MAX`, six anchors and six negatives), the probe counted the
disagreements of more than 1 ulp from the oracle that AC4 pre-registers below. The library
rule gives 0 at all nine option sets, with at least 13,183 outputs strictly inside `(0, 1)` at
each.

## Acceptance Criteria

Thresholds are pre-registered here. A measured value outside one is reported, never fixed by
widening the bound or editing the number.

- [ ] **AC1, the anchors.** Exact output bits, from the probe:
  - default options with `curve = Hable` (w 11.2): `0.5 → 0x3e3018cf`, `1.0 → 0x3e9bcd48`,
    `2.0 → 0x3efc5fd2`, `4.0 → 0x3f3696c4`, `8.0 → 0x3f6b0405`, `11.2f32 → 0x3f800000` (the
    `f32` 11.2 is below the `f64` 11.2, and the ratio rounds to 1.0), `12.0 → 0x3f800000`;
  - `white_point = Some(4.0)`: `0.5 → 0x3e76e5d8`, `1.0 → 0x3eda716c`, `2.0 → 0x3f30ebe8`,
    `3.0 → 0x3f5ed3c6`, `4.0 → 0x3f800000`.
- [ ] **AC2, range and order.** On `tests/tone_map.rs`'s strided sweep, at the nine probe
  option sets, every Hable output is in `[0, 1]`, never `-0.0`, and non-decreasing in input
  order.
- [ ] **AC3, no cancellation near zero.** At the defaults: `1e-30 → 0x0cf8a0fd` (the literal
  form gives 0), `f32::from_bits(0x007f_ffff) → 0x0031088c`, and the smallest subnormal
  `f32::from_bits(1) → +0.0` (its true value is 0.38 of a subnormal step, so it rounds to 0).
- [ ] **AC4, the oracle.** The independent form below agrees with the library within **1
  `f32` ulp** on the oracle's input set at the nine probe option sets, with more than 10,000
  outputs strictly inside `(0, 1)` at each. It is shown red on each designed fault with these
  exact disagreement counts on that input set, and the true outputs are the green negative
  control (`DEC-009`):

  | Mutant | Option set | Disagreements |
  |---|---|---|
  | H1 GDC slide constants | (1, 11.2) | 16,696 |
  | H2 exposure bias 2.0 built in | (1, 11.2) | 16,696 |
  | H3 no normalisation by `h(w)` | (1, 11.2) | 16,696 |
  | H4 normalised by `h(11.2)` whatever `w` is | (1, 4) | 16,515 |
  | H4 at the default white point (shows why (1, 4) is used) | (1, 11.2) | 0 |
  | H5 no saturation and no clamp | (1, 11.2) | 15,950 |
  | H6 Reinhard computed in the Hable arm | (1, 11.2) | 16,696 |
  | H7 exposure ignored (the curve and the `l >= w` test both run at `e = 1`) | (2, 11.2) | 16,696 |
  | H8 the rule in `f32` | (1, 11.2) | 329 |
  | H9 the post's literal form | (1, 11.2) | 12,028 |
  | H10 negatives through the formula (only `±0.0` clamped) | (1, 11.2) | 5 |

  One true output moved 1 ulp gives 0 disagreements, and moved 2 ulps gives exactly 1.
- [ ] **AC5, exposure before the curve, no built-in bias.** Under Hable at w 11.2, exposure 2
  on `[0.5, 1, 2, 4]` gives the same bits as exposure 1 on `[1, 2, 4, 8]`, and exposure 2 at
  `x = 1.0` gives `0x3efc5fd2`. Exposure 1 at `x = 1.0` gives `0x3e9bcd48`, not the biased
  `0x3efc5fd2` (H2).
- [ ] **AC6, shared refusals and clamps.** Under Hable, every input in SPEC-101's negative
  list (`-0.0`, `-f32::from_bits(1)`, `-f32::MIN_POSITIVE`, `-0.5`, `-1e30`, `f32::MIN`) maps to
  `+0.0`, at the defaults and at (2²⁴, 2⁻²⁴). An out-of-range white point gives
  `InvalidToneMapWhitePoint`, a bad exposure `InvalidToneMapExposure`, a length mismatch
  `OutputBufferWrongLength` and a NaN `NonFiniteToneMapInput` at the lowest index, in
  `DEC-089` §2's order, with `dst` untouched.
- [ ] **AC7, the per-curve default.** `ToneMapCurve::Hable.default_white_point()` has the
  bits of `11.2f64`. Hable with `white_point = None` equals Hable with `Some(11.2)` on the
  strided sweep, and differs from `Some(4.0)` at `x = 1.0` (`0x3e9bcd48` against
  `0x3eda716c`). `ToneMapOptions::default().curve` is still `ExtendedReinhard`.
- [ ] **AC8, no panic, the fuzz substitute.** The SPEC-101 sweep runs under both curves at
  SPEC-101's five corner option sets: every finite case is `Ok` and in `[0, 1]`, every
  non-finite case is refused at index 0, and the case count is **46,080** (was 23,040).
- [ ] **AC9, slice invariance.** Hable at its defaults gives bit-identical output whole and in
  slices, at the same split points SPEC-101 uses.
- [ ] **AC10, determinism.** Three new FNV-1a hashes of `tone_map_input()`, recorded on arm64
  and checked on the x86_64 CI leg, asserted beside `TONE_MAP_VERSION == "1"`:
  - `HABLE_COMMITTED[0]`: Hable, exposure 1.0, white point `None` (11.2);
  - `HABLE_COMMITTED[1]`: Hable, exposure 1.3, white point `Some(4.0)`;
  - `TONE_MAP_NON_DYADIC_COMMITTED`: extended Reinhard, exposure 1.3, white point
    `Some(11.2)` (`SPEC-101/FU-2`).

  Their red-proofs, after a control that reproduces all three:
  - each Hable hash moves under H8 (the rule in `f32`) and under a one-LSB flip of one output
    strictly inside `(0, 1)`;
  - `HABLE_COMMITTED[0]` moves under H2 (bias) and H9 (the literal form);
  - `HABLE_COMMITTED[1]` moves under H4 (`h(11.2)` normalisation), and H4 at the defaults
    reproduces `HABLE_COMMITTED[0]` exactly, which is why the second option set exists;
  - the non-dyadic hash moves under a one-LSB flip, and under Reinhard in `f32` (the existing
    `f32_arithmetic_mutant`) if that mutant differs on the input. The build reports the
    differing count. If it is 0, that row is reported as a finding and dropped, and no input
    is added to make it fail;
  - **FU-2's closure:** Reinhard with `l / w / w` reproduces `TONE_MAP_NON_DYADIC_COMMITTED`
    exactly (`assert_eq!`, with a comment citing this spec's probe). If it ever moves, the
    probe was wrong and the test says so.
- [ ] **AC11, the scan sees the path forms (`SPEC-101/FU-3`).** The scan bans 22 bare names
  (the current list without its punctuation: `powf`, `powi`, `exp`, `exp2`, `ln`, `log`,
  `sqrt`, `cbrt`, `log2`, `log10`, `ln_1p`, `exp_m1`, `tanh`, `sinh`, `cosh`, `sin`, `cos`,
  `tan`, `atan`, `atan2`, `hypot`, `mul_add`). A name is found when the code contains
  `.name(`, or `::name` followed by a character that is not ASCII alphanumeric or `_` (or by
  the end of the text). `banned_calls_in` returns the found names in list order. The shipped
  `src/tone.rs` and `src/tone_table.rs`, Hable included, still scan clean.
- [ ] **AC12, nothing else moves.** `TONE_MAP_COMMITTED`, `SRGB_F32_ENCODE_COMMITTED` and every
  other existing determinism hash, every existing `tone` test except the moved assertions
  below, and the committed tables are unchanged. `TONE_MAP_VERSION` stays `"1"`.
  `[dependencies]` stays empty.
- [ ] **AC13, the documented contract.**
  - The `Hable` variant's rustdoc cites the post (title, site, date), lists `A = 0.15`,
    `B = 0.50`, `C = 0.10`, `D = 0.20`, `E = 0.02`, `F = 0.30` and `W = 11.2`, gives the
    post's operator and the integer form with the reason for it (the literal form cancels near
    zero), and says the post's ×16, exposure bias 2.0 and `pow(1/2.2)` are not part of the
    curve.
  - `tone_map_f32_into`'s rustdoc states Hable's rule exactly as above, beside Reinhard's.
  - The module docs name both curves.
  - No numeric GPU tolerance is stated for Hable. A doc that wants one measures it over the
    whole domain first (`SPEC-101/FU-1`).

## Failing Tests

Written at design; the build makes them pass. "Red" says how each is first seen failing.

- **`src/tone.rs` (unit tests)**
  - `"hable_h_is_the_posts_operator"`: with `A..F` written in the test as the post's
    decimals, `hable_h(t)` equals the post's literal `((t*(A*t+C*B)+D*E)/(t*(A*t+B)+D*F))-E/F`
    within a relative `1e-12` at `t` in `[0.5, 1.0, 2.0, 4.0, 11.2, 100.0]`, and
    `hable_h(0.0) == 0.0`. The coefficients tie back to the constants:
    `(F − E)·A·1000`, `(F·C − E)·B·1000`, `F·A·1000`, `F·B·1000` and `F·D·F·1000` are each
    within `1e-9` of 42, 5, 45, 150 and 18. Red: `hable_h` does not exist.
  - `"hable_default_white_point_is_11_2"`: AC7's first clause, and that
    `ToneMapOptions::default().curve == ExtendedReinhard`. Red: no `Hable` variant.
  - `"the_source_scan_catches_every_banned_call"` (moved, AC11): for each banned name, each of
    `sample.NAME(2.0)`, `f64::NAME(sample)` and `.map(f64::NAME)` is reported as exactly
    `[NAME]`. A planted string holding every name in all three forms reports the full list.
    The shadowing pairs alone report only themselves: `f64::tanh(`, `f64::log2(`,
    `f64::log10(`, `f64::atan2(`, `f64::exp2(`, `f64::exp_m1(`, `f64::ln_1p(`, `f64::sinh(`.
    These report nothing: `let v = a * b + c / d;`, `crate::cosine_table`, `x.tangent(1)`,
    `f64::consts::LN_2`, `self::sinh_table`. Red: today's scan misses `f64::mul_add(` and
    `.map(f64::sqrt)`.
  - `"no_transcendental_on_the_encode_path"` is unchanged in what it asserts, and now runs the
    widened scan.
- **`tests/tone_map.rs`**
  - `"hable_anchors_are_exact"`: AC1.
  - `"hable_output_is_in_range_and_monotonic_on_the_strided_sweep"`: AC2, nine option sets.
  - `"hable_tiny_inputs_do_not_cancel"`: AC3.
  - `"hable_exposure_scales_before_the_curve"`: AC5.
  - `"hable_shares_the_clamp_and_the_refusals"`: AC6.
  - `"hable_none_uses_white_point_11_2"`: AC7.
  - `"hable_rustdoc_states_the_source"`: the doc comment directly above the `Hable` variant
    holds `Filmic Tonemapping Operators`, `2010`, the seven `X = value` constants of AC13,
    `E/F`, `42.0`, `ExposureBias` and `pow`. Red: no variant.
  - Moved, below: `every_sign_and_exponent_never_panics`, `slices_give_bit_identical_output`
    and `rustdoc_states_the_contract`.
- **`tests/tone_map_oracle.rs`**
  - The independent form, written from the post's symbols, not from `src/tone.rs`:

    ```text
    hs(t) = t * ((F - E) * A * t + (F * C - E) * B) / (F * (t * (A * t + B) + D * F))
    x <= 0 -> 0; l = f64::from(x) * e; l >= w -> 1; (hs(l) / hs(w)) as f32
    ```

    with `A..F` as the post's decimals and `None` restated as 11.2 in the test.
  - `"hable_matches_the_independent_form"`: AC4's green run.
  - `"the_hable_oracle_is_red_on_each_designed_fault"`: AC4's table, each count asserted
    exactly, plus the 1- and 2-ulp rows.
- **`tests/determinism.rs`**
  - `"hable_hash_matches_committed"` and `"non_dyadic_tone_map_hash_matches_committed"`: AC10.
  - `"hable_determinism_red_proof"` and `"non_dyadic_tone_map_determinism_red_proof"`: AC10's
    red-proof rows and FU-2's closure.

**Rule-clause map** (`DEC-107`):

| Clause | Test | Where it changes the output |
|---|---|---|
| the post's A–F, not the slides' | `the_hable_oracle_is_red…` (H1), `hable_h_is_the_posts_operator` | any input in `(0, w)` |
| normalised by `h(w)` | H3; anchors | `1.0 → 0x3e9bcd48`; unnormalised it is `h(1)` |
| by `h(w)` of the actual `w`, not of 11.2 | H4 at (1, 4); `HABLE_COMMITTED[1]` | any input under `w = 4` |
| `l >= w → 1.0` | H5; anchors `12.0`, `4.0 @ w 4` | outputs above 1 without it |
| `x <= 0 → +0.0` (shared) | H10; `hable_shares_the_clamp_and_the_refusals` | `-0.5`; `-0.0 → +0.0` |
| exposure multiplies the input | H7 at e 2; `hable_exposure_scales_before_the_curve` | `x = 1.0` at e 2 |
| no bias 2.0 | H2; AC5 | `1.0 → 0x3e9bcd48`, biased `0x3efc5fd2` |
| the cancellation-free form | H9; `hable_tiny_inputs_do_not_cancel` | `1e-30` |
| `f64`, not `f32` | H8; `HABLE_COMMITTED` | 329 of the oracle's points; a fifth of all inputs |
| dispatch to the Hable arm | H6 | any input in `(0, w)` |
| default white point 11.2 (a public value) | `hable_none_uses_white_point_11_2`, `hable_default_white_point_is_11_2` | `x = 1.0` against `w = 4` |
| refusal order (shared, an order word) | `hable_shares_the_clamp_and_the_refusals` | a bad white point and a NaN in one call |
| divide, not multiply by the reciprocal | none: at most 1 ulp, inside the oracle's tolerance and on a handful of inputs; the hashes pin whichever is written, and the rule says divide | — |
| no FMA | the source scan (AC11) | unobservable in output (probe: 0 differences) |

**Distinguishing fixtures.** Each mutant's value at a named point, from the probe:

| Mutant | Fixture | Right | Mutant |
|---|---|---|---|
| H2 bias | `x = 1.0`, defaults | `0x3e9bcd48` | `0x3efc5fd2` |
| H4 `h(11.2)` | any `x` in `(0, 4)` at w 4, e.g. `1.0` | `0x3eda716c` | differs (16,515 of the oracle's points) |
| H4 at w 11.2 | every point | — | identical, 0 differ |
| H5 no saturation, no clamp | `x = 12.0`, defaults | `1.0` | above 1.0 |
| H7 exposure ignored | `x = 1.0`, e 2 | `0x3efc5fd2` | `0x3e9bcd48` |
| H9 literal form | `x = 1e-30` | `0x0cf8a0fd` | `0.0` |
| H10 negatives through | `x = -0.5` | `+0.0` | nonzero |
| FU-2 reorder | every input, (1.3, 11.2) | — | identical, 0 differ (pinned as equal) |

**Moved assertions.**
- `src/tone.rs::the_source_scan_catches_every_banned_call`: rewritten for the bare-name list
  and both forms (AC11). `BANNED_CALLS: [&str; 22]` becomes a list of 22 bare names.
- `tests/tone_map.rs::every_sign_and_exponent_never_panics` (`:432-472`): runs both curves;
  `assert_eq!(cases, 23_040)` becomes `46_080`.
- `tests/tone_map.rs::slices_give_bit_identical_output` (`:362-399`): its option-set array
  gains Hable at its defaults.
- `tests/tone_map.rs::rustdoc_states_the_contract` (`:401-430`): its phrase list gains
  `(t * (42.0 * t + 5.0)) / (t * (45.0 * t + 150.0) + 18.0)`, `h(l) / h(w)` and `11.2`. The
  existing phrases stay.
- `ToneMapCurve::default_white_point`'s rustdoc and `match` gain the Hable arm. The module
  docs (`src/tone.rs:29-33`) name both curves.
- Nothing else: no existing pin, oracle, hash or fixture changes value.

**Claims about existing code**, with where each was read:
- `ToneMapCurve` is `#[non_exhaustive]` and derives `Default` with `#[default]` on
  `ExtendedReinhard` (`src/tone.rs:175-208`).
- `default_white_point` is a `const fn` with one arm (`src/tone.rs:214-219`).
- `tone_map_f32_into` resolves `w` before the length and finiteness checks, then `match`es
  on the curve (`src/tone.rs:339-360`).
- The scan strips everything after `#[cfg(test)]` and `//` comments, and asserts it read code
  (`src/tone.rs:652-685`).
- `tone_map_input()` is the colour fixture's plane followed by the sweep's finite values
  (`tests/determinism.rs:1016-1020`); `hash_f32` is at `:75`.
- `f32_arithmetic_mutant` reads `options.white_point.unwrap_or(4.0)` (`tests/determinism.rs:1071-1083`),
  so it is right for any Reinhard option set with `Some(w)`.
- The oracle's `inputs()` is the 65,537-stride sweep plus `f32::MAX`, six anchors and six
  negatives (`tests/tone_map_oracle.rs:89-98`), 32,653 points.

### Provenance row (draft)

| Module / algorithm | Source | Source licence | Provenance class | Notes |
|---|---|---|---|---|
| `src/tone.rs` — `ToneMapCurve::Hable`: Hable's Uncharted 2 filmic operator on scene-linear `f32` into display-linear `[0, 1]`, per sample, `f64` basic operations | John Hable, "Filmic Tonemapping Operators", filmicworlds.com, 5 May 2010: the operator `((x(Ax+CB)+DE)/(x(Ax+B)+DF)) − E/F`, A 0.15, B 0.50, C 0.10, D 0.20, E 0.02, F 0.30, W 11.2, normalised by its value at W | the page states no licence; only the formula and constants are taken (facts, not code) | 2 — published description | **SPEC-127, DEC-107.** The page prints the operator as a one-line shader expression; this library evaluates its own algebraically equal, cancellation-free form `t(42t+5)/(t(45t+150)+18)`, derived here. The post's ×16, exposure bias 2.0 and `pow(1/2.2)` are not taken. The GDC 2010 slides were not read. No implementation was read. |

## Non-Goals

- Hable's later piecewise power curve, exposed shoulder or toe constants, AgX, or a luminance
  mode (the brief's non-goals).
- A change to `ToneMapOptions::default()`, to the Reinhard arm or its constants, to the
  encoders, or to any committed table.
- A numeric GPU tolerance in the docs (AC13).
- A fuzz target: `DEC-089` §7 holds, and AC8 is the sweep.
- Release prep: SPEC-127 ships in a later 0.3.x release.
- Renaming "SPEC-103" in the brief, the stage or SPEC-101.

## Notes for the Implementer

- Write `h` and the rule in exactly the order given; the hashes pin it. Hoisting `h(w)` out of
  the loop is fine.
- The oracle's counts in AC4 depend on writing `hs` exactly as given, with `A..F` as the
  decimal literals `0.15, 0.50, 0.10, 0.20, 0.02, 0.30`. If a count still differs, report it
  as a finding; do not edit the spec's number.
- The scan's path-form matcher is a few lines over `str::match_indices`: for each name, look
  for `::NAME` and check the next character. Keep it in the test module.
- `TONE_MAP_VERSION` stays `"1"`. Say why in the PR: adding a variant changes no existing
  output, and `TONE_MAP_COMMITTED` proves it.
- Record the three new hashes on arm64 (macOS) and let CI's x86_64 leg check them. A
  disagreement on CI is a finding, not a re-record.
- `cargo semver-checks` should see an additive change to a `#[non_exhaustive]` enum.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Write a probe's summary line from the measured extremes, not from a reading of them. The
   design probe measured the right count and the right largest failing input, then summarised
   them as "every input below about 6.0e-10", which the count itself contradicts (FU-1). And
   when a doc says "stays below 1.0", say whether that is the `f64` value or the cast `f32`:
   the AC1 anchor `11.2f32 → 1.0` already contradicted the sentence the build wrote (FU-3).

2. **Does any template, constraint, or decision need updating?**
   — `DEC-107` is accepted at this ship, with only FU-1's wording changed in option A. No
   template or constraint change. FU-2 widens a hand-written list (the banned names), the same
   shape as `preflight-tool-lists-are-hand-written`, but it is a test-module list fixed here,
   not new evidence for that signal, which is about pre-flight tool lists.

3. **Is there a follow-up spec I should write now before I forget?**
   — Yes, and it is framed at this ship at the maintainer's request (2026-12-30): tunable Hable
   constants, in a new proposed stage of `PROJ-008`. Hable's release belongs to a later 0.3.x
   release, not to this ship.

4. **Where was the worst defect caught?**
   — verify
   *(FU-1, FU-3: two doc claims the measurements contradicted; FU-2: six names missing from a
   test-only list. No code defect: every AC4 count, anchor and hash held at the build.)*

5. **What can a user do now that they couldn't before?**
   — Before, `tone_map_f32_into` had one curve, extended Reinhard. After, a caller can pick
   `ToneMapCurve::Hable`, Hable's filmic operator normalised at a white point (default 11.2),
   computed in an exact cancellation-free form within 1 `f32` ulp of an independent form over
   all 2,139,095,040 non-negative finite `f32` at nine option sets, and pinned by cross-arch
   hashes.

## Follow-ups

| id | finding | disposition |
|---|---|---|
| `FU-1` | `DEC-107` option A and this spec's design-probe table said the literal form is more than 1 ulp off on "every input below about 6.0e-10"; 6.077954e-10 is the largest such input, and 19,849,071 inputs below it are within 1 ulp | `fixed` at ship — `decisions/DEC-107-…md:125` and this spec's probe table: "more than 1 ulp off on 787,882,244 inputs at (1, 11.2), the largest of them about 6.08e-10", the `1e-30` example kept. Doc text only; no rustdoc or doc carried the claim |
| `FU-2` | The source scan's banned-name list missed `sin_cos`, `asin`, `acos`, `asinh`, `acosh` and `atanh`; planted `a.sin_cos()` and `a.asin()` passed | `fixed` at ship — `src/tone.rs:719` (`BANNED_CALLS`, 22 to 28 names) and `src/tone.rs:785` (`the_source_scan_catches_every_banned_call`: each new name in all three forms, and the pairs `asinh`/`asin`, `acosh`/`acos`, `atanh`/`atan`, `sin_cos`/`sin`). Test code only; `src/tone.rs` and `src/tone_table.rs` still scan clean. Shown red on a scratch copy outside the worktree: `a.asin()`, and each of the other five as a path call, planted in the shipped `hable` turns `no_transcendental_on_the_encode_path` red (`calls ["asin"]`), and the old 22-name list fails the widened scan test at `f64::asinh(` |
| `FU-3` | `tone_map_f32_into`'s rustdoc said the output stays below 1.0 below `w`, for Reinhard and for Hable; the `f32` cast can round to exactly 1.0 just below `w` | `fixed` at ship — `src/tone.rs:367-371` (Reinhard) and `src/tone.rs:388-392` (Hable): the `f64` value stays below 1.0, the cast can round to 1.0 just below `w`, so the output never exceeds 1.0 and reaches it at or just below `w`. Doc text only. Each cited case was run through the library on a scratch copy: the largest `f32` below 4.0 under Reinhard's defaults gives `0x3f800000`, and `11.2f32` under Hable's (the AC1 anchor) gives `0x3f800000` |

**The build's deviation (a note, not a finding).** `hable_default_white_point_is_11_2` started
green against the prescribed stub, which already had the `Hable` variant, where the spec
expected it red. The verify found the 11.2 default pinned three other ways:
`hable_none_uses_white_point_11_2` (`None` against `Some(11.2)` on the sweep and against
`Some(4.0)` at `x = 1.0`), the oracle's green run (`None` against a restated 11.2) and
`HABLE_COMMITTED[0]`, which hashes `None`.
