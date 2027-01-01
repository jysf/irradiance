---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-130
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
  stage: STAGE-047
repo:
  id: irradiance

handoff:
  from_agent: claude-opus-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: claude-opus-5          # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: 2026-12-31

references:
  decisions: [DEC-108, DEC-107, DEC-089, DEC-058, DEC-051, DEC-033, DEC-009, DEC-021]
  constraints: [test-before-implementation, oracle-must-be-shown-red, no-panics-on-untrusted-input, provenance-recorded-per-algorithm, no-new-top-level-deps-without-decision, one-spec-per-pr]
  related_specs: [SPEC-127, SPEC-101]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-127]             # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-047's <capability>". Optional; null is acceptable.
value_link: "STAGE-047: Hable's A to F as an option, so a caller can shape the shoulder and toe while the default output stays the one SPEC-127 ships"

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
  tokens_estimate: 35000000         # [S]; SPEC-127, the same shape at [S], landed at 37.3M
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      recorded_at: 2026-12-31
      notes: "Main-loop design on 2026-12-31 by the SPEC-130 orchestrating session, which also runs this spec's build, verify and ship cycles as separate sessions; its spend is recorded once, as STAGE-047 orchestration, not split here. The design probe ran a double-double oracle over all 2,139,095,040 non-negative finite f32 at eleven constant sets and seven option sets."
    - cycle: build
      handoff: HANDOFF-272
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 14504649
      estimated_usd: 11.02
      duration_minutes: 40
      recorded_at: 2026-12-31
      notes: "Re-summed after the session ended, 2026-12-31, by the orchestrating session over the whole build transcript c4f603f5-0cf5-4b05-b773-f2e01ec44e19.jsonl: 71 unique message.ids, largest output each, all claude-opus-5-5, no subagents. Input 144, cache-creation 215,569 (all 1-hour), cache-read 14,218,618, output 70,318, priced per docs/cost-tracking.md Pricing with 1-hour cache writes at 2x; the ship session re-measured the same transcript and got the same figures. The handback's 11,472,677 tokens and 9.14 USD were a live floor; duration_minutes is the handback's figure, not re-measured. The build is PR 548 (squash-merged as 80926d4). The handback's original note follows. A FLOOR measured over transcript c4f603f5-0cf5-4b05-b773-f2e01ec44e19.jsonl (the session id in this session's tasks path) before the handback commit: 59 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents. Input 118, cache-creation 203,592 (all 1-hour), cache-read 11,208,964, output 60,003, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The handback commit, sync, push and PR come after. Determinism hashes recorded on macOS arm64; the x86_64 CI leg checks them."
    - cycle: verify
      handoff: HANDOFF-273
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 13482435
      estimated_usd: 10.69
      duration_minutes: 45
      recorded_at: 2026-12-31
      notes: "Re-summed after the session ended, 2026-12-31, by the orchestrating session over the whole verify transcript 84edd793-8f8e-4923-9bcd-eb5b4550ee07.jsonl: 70 unique message.ids, largest output each, all claude-opus-5-5, no subagents. Input 142, cache-creation 206,778 (all 1-hour), cache-read 13,194,392, output 81,123, priced as the build; the ship session re-measured the same transcript and got the same figures. The handback's 8,747,275 tokens and 7.62 USD were a live floor; duration_minutes is the handback's figure, not re-measured. Verdict approved at 80926d4, one round, FU-1 to FU-4; the verify is PR 549 (squash-merged as 5e29655). The handback's original note follows. A FLOOR measured over transcript 84edd793-8f8e-4923-9bcd-eb5b4550ee07.jsonl (the session id in this session's tasks path) before the handback commit: 51 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents. Input 102, cache-creation 180,213 (all 1-hour), cache-read 8,504,464, output 62,496, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The commits, sync, push and PR come after. Verdict APPROVED at 80926d4, four follow-ups (FU-1 to FU-4), no ship-blocker."
    - cycle: ship
      agent: claude-opus-5-5
      interface: claude-code
      basis: transcript
      tokens_total: 9958840
      estimated_usd: 7.26
      recorded_at: 2026-12-31
      notes: "A FLOOR measured live over this ship session's own transcript da2b26cd-3510-48a8-8c00-7f99603034e0.jsonl (anchored on the session id in this session's tasks path; the only transcript in this worktree's project directory), before the commit, push, PR and brag entry: 66 unique message.ids, largest output each. Input 132, cache-creation 145,782 (all 1-hour), cache-read 9,776,197, output 36,729, all claude-opus-5-5, no subagents, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. It fixed FU-1 (test code: the double-double rounds a midpoint by the sign of lo; no AC4 count moved), FU-2 and FU-3 (rustdoc) and FU-4 (DEC-108 section 2), accepted DEC-108 and shipped STAGE-047."
  totals:
    tokens_total: 37945924
    estimated_usd: 28.97
    session_count: 4
shipped_at: 2026-12-31
---

# SPEC-130: Tunable Hable constants

## Context

`PROJ-008`, `STAGE-047`, the stage's one backlog line. Framed at SPEC-127's ship
(2026-12-31) at the maintainer's request of 2026-12-30. It follows `SPEC-127` (Hable,
`DEC-107`), which fixed Hable's constants to the 2010 post's values (A 0.15, B 0.50, C 0.10,
D 0.20, E 0.02, F 0.30) and evaluates them in an exact integer form,
`t(42t + 5) / (t(45t + 150) + 18)`, normalised at the shared white point (default 11.2).
Only the exposure and the white point are tunable today.

`PROJ-008`'s brief listed "Exposing Hable's shoulder and toe constants, or any other tuning
surface" as a non-goal. On 2026-12-30 the maintainer moved that line into this stage. The
brief's scope-drift risk (a curve with knobs edges toward competing on render quality) still
applies: the stage is the six published constants, not a general curve editor.

`DEC-108` (proposed with this spec) answers the frame's four open points: the option's shape,
the range checks, the general form (with an exact `F·C`, which the design probe found
necessary), and the determinism and version story. Hable is unreleased; this spec goes in the
same later 0.3.x release as SPEC-127, after PROJ-007's SPEC-102 ships. No release prep here.

## Goal

A caller can set Hable's A to F through `ToneMapOptions::hable`, checked so the curve is
strictly increasing and finite, and evaluated within 1 `f32` ulp of the exact operator, while
Hable at the default constants gives exactly the output SPEC-127 ships.

## Inputs

- **Files to read:** `src/tone.rs` (`ToneMapOptions` at `:270-301`, `tone_map_param_in_range`
  at `:303`, `hable_h` at `:326`, `hable` at `:332`, `tone_map_f32_into` at `:343-475` with the
  Hable arm at `:453-458`, the source scan at `:719-780`, the defaults unit test at `:882`);
  `src/lib.rs` (the tone-map `Error` variants at `:1468-1493`, `Display` at `:2173-2191`, the
  `CallerError` arm at `:2300-2307`); `tests/tone_map.rs` (the Hable tests at `:500-714`, the
  refusal-order test at `:257`, `nothing_is_written_on_any_refusal` at `:315`, slices at
  `:374`, the rustdoc test at `:417`, the no-panic sweep at `:451-498`);
  `tests/tone_map_oracle.rs` (`bit_distance` at `:68`, `inputs` at `:102`, `library` at `:113`,
  the Hable oracle at `:285-360`, `h_rule` at `:370`, `h_literal` at `:375`); `tests/determinism.rs` (`hash_f32` at `:75`,
  `tone_map_input` at `:1016`, `tone_map_output` at `:1022`, the Hable section from `:1121`
  with `HABLE_COMMITTED` at `:1159`); `tests/error_kind.rs` (`dec_051_table`, the counts at
  `:586-622`); `decisions/DEC-051-…md` (the variant-count paragraph at `:101`);
  `docs/determinism.md` (the Hable row at `:56` and section at `:166`);
  `docs/provenance-ledger.md` (the Hable row at `:52`).
- **External sources:** none to read. `DEC-108` §4 carries every operation. The two-product is
  Dekker 1971 (cited in `DEC-108`); the build writes it from the rule below, not from any
  implementation.

## Outputs

- **Files modified:**
  - `src/tone.rs`: the public `HableConstants` type and its rustdoc, the `hable` field of
    `ToneMapOptions` and its default, the constant checks, a private exact product and the
    general form, the Hable arm's switch between the two forms, the rustdoc of
    `tone_map_f32_into` (the general rule and the new refusal), the module docs, unit tests.
  - `src/lib.rs`: `Error::InvalidHableConstant { constant: char, value: f64 }`, its
    `Display` arm and its `CallerError` arm.
  - `tests/tone_map.rs`, `tests/tone_map_oracle.rs`, `tests/determinism.rs`,
    `tests/error_kind.rs`: below.
  - `decisions/DEC-051-…md`: one sentence for the new variant (the count's own rule).
  - `docs/determinism.md`: the Hable row and section gain the general form and two hashes.
  - `docs/provenance-ledger.md`: the Hable row gains the general form and the exact product.
  - `CHANGELOG.md` (Unreleased): `HableConstants`, `ToneMapOptions::hable`, the new error.
- **Files created:** none.
- **New public items:**
  - `pub struct HableConstants { pub a: f64, pub b: f64, pub c: f64, pub d: f64, pub e: f64,
    pub f: f64 }`, `#[non_exhaustive]`, deriving `Debug, Clone, Copy, PartialEq`, with
    `impl Default` giving `0.15, 0.50, 0.10, 0.20, 0.02, 0.30`. No constructor: build from
    `Default` and set fields (`DEC-058`).
  - `ToneMapOptions::hable: HableConstants`, default `HableConstants::default()`.
    `ToneMapOptions::default()` is otherwise unchanged (curve `ExtendedReinhard`, exposure
    1.0, white point `None`).
  - `Error::InvalidHableConstant { constant: char, value: f64 }`: `constant` is one of
    `'A'`, `'B'`, `'C'`, `'D'`, `'E'`, `'F'`; `value` is that constant as given.
    `ErrorKind::CallerError`.
- **New flags:** none.

### The rule (`DEC-108`), exactly

Checks, run only when `options.curve` is `Hable`, third in the refusal order (after the
exposure and the white point, before the buffer length and the input scan), first failure
wins:

```text
A: finite and TONE_MAP_PARAM_MIN <= A <= TONE_MAP_PARAM_MAX      else InvalidHableConstant('A', A)
B: the same                                                       else ('B', B)
C: finite and TONE_MAP_PARAM_MIN <= C <= 1.0                      else ('C', C)
D: as A                                                           else ('D', D)
E: finite and 0.0 <= E <= TONE_MAP_PARAM_MAX                      else ('E', E)
F: as A                                                           else ('F', F)
joint: E < F * C   (the f64 product)                              else ('E', E)
```

The curve, with `k = options.hable`, `e` the exposure and `w` the resolved white point:

- If `k == HableConstants::default()` (all six fields equal), the arm is SPEC-127's code,
  unchanged: `hable_h` (the integer form) and `hable`.
- Otherwise, once per call, in `f64` basic operations, in this order:

  ```text
  split(a)          = (hi, a - hi)   with c = 134217729.0 * a and hi = c - (c - a)
  two_product(a, b) = (a * b, ((ah * bh - a * b) + ah * bl + al * bh) + al * bl)
                      with (ah, al) = split(a), (bh, bl) = split(b)

  p          = (F - E) * A
  (fch, fcl) = two_product(F, C)
  q          = ((fch - E) + fcl) * B
  df         = D * F
  g(t)       = (t * (p * t + q)) / (t * (A * t + B) + df)
  gw         = g(w)
  ```

  and per sample, as `DEC-107` §3 with `g` for `h`:

  ```text
  if x <= 0.0 -> +0.0
  l = f64::from(x) * e
  if l >= w   -> 1.0
  out = (g(l) / gw) as f32
  ```

- No `mul_add`, no transcendental, no `f32` arithmetic. `134217729.0` is `2²⁷ + 1`. Unlike the
  integer form, the general form is not FMA-blind: contracting every `a·b + c` in `g` moves
  1,823 outputs by 1 ulp at K1 (1, 11.2), 1 at K6 (1, 11.2) and 2 at K6 (1, 4), over every
  non-negative finite `f32` (0 at K1 (1, 4) and (1.3, 4) and K6 (1.3, 4)).
  `two_product`'s second term is the exact error of `a * b`: `fch + fcl` equals `F·C` exactly.

### Design probe (2026-12-31, scratch crate, release build)

The oracle is a double-double evaluation of the exact operator with the given `f64` constants
(Dekker's arithmetic, about 106 significant bits, basic operations only; the code is under
"Failing Tests"), rounded to `f32` correctly (the probe) or by `hi as f32` (the test, which
differs only at near-ties and gives the same counts on the test's input set at every row
pre-registered below). At ship, after verify FU-1, the test rounds correctly too: at an exact
`f32` midpoint `hi` with `lo` not zero it takes the neighbour on `lo`'s side. Every AC4 count
and the green run were re-measured at ship after FU-1's rounding fix and none moved. It ran over every non-negative finite `f32` (2,139,095,040 bit
patterns), at eleven constant sets, each at seven `(exposure, white point)` pairs: (1, 11.2),
(1, 4), (1.3, 4), (1, 2⁻²⁴), (1, 2²⁴), (2²⁴, 11.2), (2⁻²⁴, 11.2).

The constant sets (A, B, C, D, E, F):

| Name | Constants |
|---|---|
| K0 post | 0.15, 0.50, 0.10, 0.20, 0.02, 0.30 (the defaults) |
| K1 GDC | 0.22, 0.30, 0.10, 0.20, 0.01, 0.30 (as commonly quoted from the GDC 2010 slides; not checked against them) |
| K2 E0 | the post's, E 0 |
| K3 C1 | the post's, C 1 |
| K4 C1, E near F | the post's, C 1, E = `0.3 * (1 - 2⁻³⁰)` |
| K5 E near FC, 2⁻²⁰ | the post's, E = `(0.3 * 0.1) * (1 - 2⁻²⁰)` |
| K6 DEGEN, E near FC, 2⁻⁴⁰ | the post's, E = `(0.3 * 0.1) * (1 - 2⁻⁴⁰)` |
| K7 BIG | A, B, D, F 2²⁴, C 1, E 0 |
| K8 SMALL | A to D and F 2⁻²⁴, E 0 |
| K9 | A, F 2²⁴; B, C, D 2⁻²⁴; E 0 |
| K10 | A, F 2⁻²⁴; B, D 2²⁴; C 0.5; E 2⁻²⁶ |

Over every input, at all 77 pairs of a constant set and an option set (the general form at
K0 too, to measure it, although the library keeps the integer form there):

| Measured | Result |
|---|---|
| The rule (general form, exact `F·C`) against the oracle | at most 1 ulp at all 77 pairs; 0 inputs more than 1 ulp |
| Decreasing steps in input order | 0 at all 77 pairs |
| Outputs outside `[0, 1]`, or `-0.0` | 0 at all 77 pairs |
| Outputs strictly inside `(0, 1)` | at least 855,638,016 per pair |
| The same form with a rounded `F·C`, `q = (F * C - E) * B` | within 1 ulp at every set except K6; at K6 more than 1 ulp off on 518,601,861 to 792,488,809 inputs per option set, by up to 1,024 ulps. At K5 (E 2⁻²⁰ below `F·C`) it is still within 1 ulp, but differs from the oracle on about 500,000 inputs per option set |
| Every `a·b + c` in `g` contracted to `mul_add` (K1 and K6 at (1, 11.2), (1, 4), (1.3, 4)) | 1,823 outputs differ by 1 ulp at K1 (1, 11.2); 1 and 2 at K6 (1, 11.2) and (1, 4); 0 at the other three |

The rounded product fails only when E is very close to `F·C`, but the rule must hold for every
accepted set, and `E < F·C` admits E one `f64` below `F·C`. The exact product costs seven
multiplies and ten additions or subtractions per call.

On the oracle test's own input set (`tests/tone_map_oracle.rs::inputs`, 32,653 points), the
probe gives 0 disagreements of more than 1 ulp for the rule at K0, K1, K2, K3, K6, K7 and K8,
each at eight option sets (the seven above and (1, 1)), and at six single-field sets at
(1, `None`), with at least 13,183 outputs strictly inside `(0, 1)` at each. The six
single-field sets change one constant from the post's: A 0.22, B 0.30, C 0.20, D 0.30, E 0.01,
F 0.40.

Mutants on that input set (disagreements of more than 1 ulp from the oracle, of 32,653):

| Mutant | K1 GDC (1, 11.2) | K6 DEGEN (1, 11.2) | K0 post (1, 11.2) |
|---|---|---|---|
| T1 constants ignored: the integer form for every set | 16,696 | 16,696 | 0 |
| T2 `q = (F * C - E) * B`, the rounded product | 0 | 7,961 | 0 |
| T3 A and B swapped | 16,696 | 14,325 | 16,696 |
| T4 the post's literal form with these constants | 11,868 | 14,033 | 12,028 |
| T5 the general form in `f32` | 2,684 | 3,771 | |
| T6 numerator general, normalised by the integer form's `h(w)` | 16,696 | 14,286 | |
| T7 `q` without its factor B | 16,696 | 11,552 | |
| one true output moved 1 ulp | 0 | 0 | |
| one true output moved 2 ulps | 16,696 | 14,564 | |

T2 is the reason for the exact product: it cannot fail at any non-degenerate set tried (0 at
K1, and 0 at K2, K3, K7 and K8), so its fixture is K6. T1 needs a non-default set. T3 needs
`A ≠ B` (it is 0 at K7 and K8, where they are equal).

The fast-path switch: a predicate that tests five of the six fields (T8, one mutant per
skipped field) takes the integer form at the single-field set that changes only the skipped
field, and gives 16,696 disagreements there, for each of the six.

The general form at the default constants (what dropping the switch would do), against the
integer form, over every non-negative finite `f32`: 1,247 inputs differ at (1, 11.2) (1,242 of
them normal inputs, all by 1 ulp), 147,925 at (1, 4), 87,036 at (1.3, 4), 0 at (1, 2⁻²⁴), 4 at
(1, 2²⁴), 882 at (2²⁴, 11.2), 1,247 at (2⁻²⁴, 11.2). The first normal input that differs at
(1, 11.2) is `f32::from_bits(0x008f_31cc)`: the integer form gives `0x0036_daa0`, the general
form `0x0036_daa1`. At (1, 4) it is `f32::from_bits(0x0080_060a)`: `0x0044_c2a0` against
`0x0044_c2a1`.

The magnitude bounds (a bound, not a measurement): with every accepted constant, `e` and `w`
in `[2⁻²⁴, 2²⁴]`, `l < w` and `x ≥ 2⁻¹⁴⁹`, `F·C ≥ 2⁻⁴⁸`, so `F·C − E ≥ 2⁻¹⁰²` and
`q ≥ 2⁻¹²⁶`; `l ≥ 2⁻¹⁷³`; so `g(l) ≥ 2⁻¹⁷³ · 2⁻¹²⁶ / 2⁹⁷ > 2⁻⁴⁰⁰`, and every numerator and
denominator is below `2⁹⁷`. No intermediate is subnormal, zero (except `g(0)`, never
evaluated) or infinite. The two-product's split needs `|a| < 2⁹⁹⁶`; F and C are at most `2²⁴`.

## Acceptance Criteria

Thresholds are pre-registered here. A measured value outside one is reported, never fixed by
widening the bound or editing the number.

- [ ] **AC1, the defaults do not move.** `HABLE_COMMITTED` and every SPEC-127 Hable test pass
  unchanged. At the default constants the integer form is used:
  `hable(1.0, None)` maps `f32::from_bits(0x008f_31cc)` to `0x0036_daa0` (the general form
  gives `0x0036_daa1`), and `hable(1.0, Some(4.0))` maps `f32::from_bits(0x0080_060a)` to
  `0x0044_c2a0` (general `0x0044_c2a1`). `ToneMapOptions::default().hable` equals
  `HableConstants::default()`, whose six fields have the bits of `0.15`, `0.50`, `0.10`,
  `0.20`, `0.02` and `0.30`.
- [ ] **AC2, the anchors at tuned sets.** Exact output bits, from the probe:
  - K1 GDC, white point `None` (11.2): `1e-30 → 0x0cf97271`, `0.5 → 0x3e8cb72f`,
    `1.0 → 0x3eecd039`, `2.0 → 0x3f2ab652`, `4.0 → 0x3f570ea7`, `8.0 → 0x3f75bf6b`,
    `11.2f32 → 0x3f800000`, `12.0 → 0x3f800000`;
  - K1 GDC, `Some(4.0)`: `0.5 → 0x3ea7814e`, `1.0 → 0x3f0cf2f4`, `2.0 → 0x3f4b3667`,
    `4.0 → 0x3f800000`;
  - K6 DEGEN, `None`: `1e-30 → 0x0000030e`, `0.5 → 0x3e0fbe73`, `1.0 → 0x3e8cb504`;
  - the six single-field sets, `None`, at `x = 1.0`: A 0.22 `0x3ebaccd6`, B 0.30 `0x3ebd7656`,
    C 0.20 `0x3ec73d4a`, D 0.30 `0x3e95ab38`, E 0.01 `0x3ea992b0`, F 0.40 `0x3e9e8281` (the
    default is `0x3e9bcd48`).
- [ ] **AC3, range and order.** On `tests/tone_map.rs`'s strided sweep, at K1, K2, K3, K6, K7
  and K8, each at the nine option sets of `nine_hable_configs`, every output is in `[0, 1]`,
  never `-0.0`, and non-decreasing in input order (the probe: 0 violations over the 32,641
  points, at all 54 combinations).
- [ ] **AC4, the oracle.** The double-double oracle below agrees with the library within **1
  `f32` ulp** on the oracle's input set at K0, K1, K2, K3, K6, K7 and K8, each at eight option
  sets ((1, 11.2), (1, 4), (1.3, 4), (1, 1), (1, 2⁻²⁴), (1, 2²⁴), (2²⁴, 11.2), (2⁻²⁴, 11.2)),
  and at the six single-field sets at (1, `None`), with more than 10,000 outputs strictly
  inside `(0, 1)` at each. It is shown red on each designed fault with these exact counts, and
  the true outputs are the green negative control (`DEC-009`):

  | Mutant | Constant set, option set | Disagreements |
  |---|---|---|
  | T1 constants ignored | K1, (1, 11.2) | 16,696 |
  | T2 the rounded `F·C` | K6, (1, 11.2) | 7,961 |
  | T2 at a non-degenerate set (shows why K6) | K1, (1, 11.2) | 0 |
  | T3 A and B swapped | K1, (1, 11.2) | 16,696 |
  | T4 the post's literal form | K1, (1, 11.2) | 11,868 |
  | T5 the general form in `f32` | K1, (1, 11.2) | 2,684 |
  | T6 normalised by the integer form's `h(w)` | K1, (1, 11.2) | 16,696 |
  | T7 `q` without B | K1, (1, 11.2) | 16,696 |
  | T8 the switch skips field X (six mutants) | the single-field set for X, (1, `None`) | 16,696 each |
  | every true output strictly inside `(0, 1)` moved 1 ulp | K1, (1, 11.2) | 0 |
  | every true output strictly inside `(0, 1)` moved 2 ulps | K1, (1, 11.2) | 16,696 |

  (The last two rows said "one true output moved" until the ship: 16,696 is the count for
  every inside output moved, as the build found. One output moved 1 ulp gives 0 and moved
  2 ulps gives 1, and the test asserts both readings. Reworded at ship, no count changed.)

  The default constants stay under SPEC-127's own oracle (the `hs` form), unchanged.
- [ ] **AC5, the refusals.** Under Hable, each in its own call, with `dst` pre-filled and
  checked unchanged after the call:
  - each of A, B, D and F at `next_down(2⁻²⁴)`, `next_up(2²⁴)`, `0.0`, `-1.0`, NaN, `+inf` and
    `-inf` gives `InvalidHableConstant` naming it, with `value` bit-identical to the input
    (NaN compared with `is_nan`); each at exactly `2⁻²⁴` and `2²⁴` is accepted, with the others
    at the defaults, except that F at `2⁻²⁴` is accepted with E `0.0` (at the default E it
    fails the joint test, since `2⁻²⁴ · 0.1` is below 0.02);
  - C at `next_down(2⁻²⁴)`, `next_up(1.0)`, `0.0`, NaN and `±inf` is refused naming `'C'`; C at
    exactly `1.0` is accepted, and at exactly `2⁻²⁴` with E `0.0` (at the default E the joint
    test refuses it);
  - E at `-f64::from_bits(1)` (the negative subnormal), `-1.0`, NaN, `±inf` and
    `next_up(2²⁴)` is refused naming `'E'`; E at `0.0` and at `-0.0` is accepted, and `-0.0`
    gives output bit-identical to `0.0` on the strided sweep;
  - the joint condition: with the other constants at the defaults (`F * C` is `0.03` in
    `f64`), E `0.03` is refused naming `'E'` with value `0.03`, and E
    `0.029999999999999995` (the next `f64` below) is accepted;
  - the order: A and F both bad names `'A'`; E at `1.0` (which fails the joint test) with F
    NaN names `'F'` (own ranges come before the joint test); a bad white point with a bad A
    gives `InvalidToneMapWhitePoint`; a bad exposure with a bad A gives
    `InvalidToneMapExposure`; a bad A with a wrong-length `dst` gives `InvalidHableConstant`;
    a bad A with a NaN input gives `InvalidHableConstant`;
  - with `curve = ExtendedReinhard`, a constant set with every field NaN is not checked: the
    call is `Ok` and its output is bit-identical to Reinhard's at the same exposure and white
    point on the strided sweep.
- [ ] **AC6, the error's kind and text.** `InvalidHableConstant` is `ErrorKind::CallerError`.
  Its `Display` names the constant's letter and its value, and states the ranges. The
  `DEC-051` table gains it: the enum is 93 variants, `CallerError` 26.
- [ ] **AC7, the exact product.** The private `two_product` returns, for `(0.3, 0.1)`,
  `(0.03, 1.6653345369377347e-18)` (`lo` bits `0x3c3e_b851_eb85_1eb8`); for
  `(1 + 2⁻⁵², 1 + 2⁻⁵²)`, `(1 + 2⁻⁵¹, 2⁻¹⁰⁴)`; for `(2²⁷ + 1, 2²⁷ − 1)`, `(2⁵⁴, −1.0)`; for
  `(2²⁴, 1.0)`, `(2²⁴, 0.0)`. On a grid of 4,096 pairs it is exact, by an integer check: with
  `a = m_a·2^ea`, `b = m_b·2^eb` and `hi = m_h·2^eh` read from the bits (53-bit integer
  mantissas), the residual `R = m_a·m_b − m_h·2^(eh − ea − eb)`, computed in `i128`, satisfies
  `lo == (R as f64) · 2^(ea + eb)`, the power of two built from its bits. The design checked
  the grid exact in rational arithmetic.
- [ ] **AC8, no panic, the fuzz substitute.** The SPEC-101 sweep also runs under Hable at K6,
  K7 and K8, at SPEC-101's five corner option sets: every finite case is `Ok` and in `[0, 1]`,
  every non-finite case is refused at index 0, and the case count is **115,200** (was 46,080).
- [ ] **AC9, slice invariance.** Hable at K1 gives bit-identical output whole and in slices,
  at the same split points SPEC-101 uses.
- [ ] **AC10, determinism.** Two new FNV-1a hashes of `tone_map_input()`, recorded on arm64 and
  checked on the x86_64 CI leg, asserted beside `TONE_MAP_VERSION == "1"`:
  - `HABLE_TUNED_COMMITTED[0]`: Hable at K1, exposure 1.0, white point `None`;
  - `HABLE_TUNED_COMMITTED[1]`: Hable at K6, exposure 1.3, white point `Some(4.0)`.

  Their red-proofs, after a control that reproduces both:
  - each moves under T5 (`f32`) and under a one-LSB flip of one output strictly inside
    `(0, 1)`;
  - `[0]` moves under T1 (constants ignored);
  - `[1]` moves under T2 (the rounded `F·C`), if T2 changes any sample of the hash input. The
    build reports the count of changed samples. If it is 0, the row is reported as a finding and
    dropped, and no input is added: AC4's T2 row is then the pin;
  - FMA: `g` with every `a·b + c` contracted to `mul_add` (`p.mul_add(t, q)`,
    `A.mul_add(t, B)`, `t.mul_add(.., df)`, in the mutant only). The build reports how many hash
    samples it changes at each new hash. If any, a red-proof row asserts the hash moves; if none,
    that is reported and the source scan is the pin;
  - the general form at the default constants: the build reports how many samples of the hash
    input it changes at `HABLE_COMMITTED`'s two option sets. If any, a red-proof row asserts that
    `HABLE_COMMITTED` moves; if none, that is reported and AC1's two pinned inputs are the pin.
- [ ] **AC11, nothing else moves.** `HABLE_COMMITTED`, `TONE_MAP_COMMITTED`,
  `TONE_MAP_NON_DYADIC_COMMITTED`, `SRGB_F32_ENCODE_COMMITTED` and every other existing hash,
  every existing test except the moved assertions below, and the committed tables are
  unchanged. `TONE_MAP_VERSION` stays `"1"`. `[dependencies]` stays empty. The source scan
  still passes on `src/tone.rs` and `src/tone_table.rs`. `just semver-check-offline 0.3.2 patch`
  passes (the design probe ran it on a stub of this API: 229 checks pass on both feature sets).
- [ ] **AC12, the documented contract.**
  - `HableConstants`'s rustdoc names each field with the post's name (A shoulder strength,
    B linear strength, C linear angle, D toe strength, E toe numerator, F toe denominator),
    its default, and its accepted range; states the joint condition `E < F·C` and why the
    ranges keep the curve strictly increasing; and says the defaults use `DEC-107`'s integer
    form and every other set the general form, which may differ from it by 1 ulp at a set one
    `f64` ulp away from the defaults.
  - `ToneMapOptions::hable`'s rustdoc says it is read only by `ToneMapCurve::Hable`.
  - `tone_map_f32_into`'s rustdoc states the general rule exactly as above, beside the integer
    form, and lists `InvalidHableConstant` as the third refusal.
  - No numeric GPU tolerance is stated.

## Failing Tests

Written at design; the build makes them pass. "Red" says how each is first seen failing.

- **`src/tone.rs` (unit tests)**
  - `"hable_constants_default_is_the_posts"`: AC1's last clause. Red: no type.
  - `"two_product_is_exact"`: AC7. The grid is every pair of the 64 values `v₀ =
    TONE_MAP_PARAM_MIN`, `vᵢ₊₁ = vᵢ * 1.69` (from `2⁻²⁴` to about `1.36e7`, inside the
    accepted range). Red: no function.
  - `"tone_map_defaults_are_extended_reinhard_exposure_1_white_none"` (moved): also asserts
    `ToneMapOptions::default().hable == HableConstants::default()`.
  - The source scan tests are unchanged and now scan the new code.
- **`tests/tone_map.rs`**
  - `"hable_default_constants_take_the_integer_form"`: AC1's pinned inputs.
  - `"hable_tuned_anchors_are_exact"`: AC2.
  - `"hable_tuned_output_is_in_range_and_monotonic"`: AC3.
  - `"hable_constants_are_range_checked"`: AC5's first four bullets.
  - `"hable_constant_refusals_come_in_rule_order"`: AC5's order bullet.
  - `"reinhard_ignores_the_hable_constants"`: AC5's last bullet.
  - `"hable_constants_rustdoc_states_the_contract"`: the doc comment directly above
    `pub struct HableConstants` holds `shoulder strength`, `linear strength`, `linear angle`,
    `toe strength`, `toe numerator`, `toe denominator`, `0.15`, `0.50`, `0.10`, `0.20`,
    `0.02`, `0.30`, `E < F·C` and `DEC-107`. Red: no type.
  - Moved, below: `rustdoc_states_the_contract`, `every_sign_and_exponent_never_panics`,
    `slices_give_bit_identical_output`, `nothing_is_written_on_any_refusal`.
- **`tests/tone_map_oracle.rs`**
  - The double-double oracle, written from the operator's symbols (not from `src/tone.rs`), in
    basic `f64` operations:

    ```text
    two_sum(a, b)   = (s, (a - (s - bb)) + (b - bb))  with s = a + b, bb = s - a
    quick(a, b)     = (s, b - (s - a))                with s = a + b
    split, two_prod as the rule's split and two_product
    add(x, y)       = s = two_sum(x.hi, y.hi); t = two_sum(x.lo, y.lo);
                      s = quick(s.hi, s.lo + t.hi); quick(s.hi, s.lo + t.lo)
    mul(x, y)       = p = two_prod(x.hi, y.hi); quick(p.hi, p.lo + (x.hi * y.lo + x.lo * y.hi))
    div(x, y)       = q1 = x.hi / y.hi; r = add(x, -mul(q1, y));
                      q2 = r.hi / y.hi; r = add(r, -mul(q2, y));
                      q3 = r.hi / y.hi; add(quick(q1, q2), q3)

    P  = mul(two_sum(F, -E), A)
    Q  = mul(add(two_prod(F, C), -E), B)
    DF = two_prod(D, F)
    N(t) = mul(t, add(mul(P, t), Q))
    G(t) = add(mul(t, add(two_prod(A, t), B)), DF)

    x <= 0 -> 0; l = f64::from(x) * e; l >= w -> 1
    out = div(mul(N(l), G(w)), mul(G(l), N(w))).hi as f32
    (at ship, FU-1: rounded correctly instead, by lo's sign at an exact f32 midpoint hi)
    ```

    (`-mul(..)` negates both halves; a plain `f64` operand is `(v, 0.0)`.) `N/G` is the
    operator times `F`, like the library's `g`; the ratio is the curve. The white point
    `None` is restated as 11.2 in the test.
  - `"hable_tuned_matches_the_double_double_oracle"`: AC4's green run.
  - `"the_tuned_hable_oracle_is_red_on_each_designed_fault"`: AC4's table, each count asserted
    exactly. The mutants, each the general rule with one fault:
    - T1: the integer form `h_rule` for every set;
    - T2: `q = (F * C - E) * B`;
    - T3: the general rule with `a` and `b` exchanged;
    - T4: `h_literal(t, [a, b, c, d, e, f])` (the existing helper) for `g`, normalised by
      itself at `w`;
    - T5: `p, q, A, B, df` computed in `f64` as in the rule, then each cast to `f32`;
      `l = x * (e as f32)` in `f32`; saturate when `f64::from(l) >= w`; `g` in `f32` on `l`
      and on `w as f32`; the ratio in `f32`;
    - T6: `g(l) / h_rule(w)`;
    - T7: `q = (fch - E) + fcl`, no factor B;
    - T8: the switch `k == default` computed over five fields, one mutant per skipped field.
- **`tests/determinism.rs`**
  - `"hable_tuned_hash_matches_committed"`: AC10's hashes.
  - `"hable_tuned_determinism_red_proof"`: AC10's red-proof rows.
- **`tests/error_kind.rs`** (moved): the table gains
  `(Error::InvalidHableConstant { constant: 'A', value: f64::NAN }, CallerError)`.

**Rule-clause map** (`DEC-108`):

| Clause | Test | Where it changes the output |
|---|---|---|
| the constants are read (§1) | T1; `hable_tuned_anchors_are_exact` | `1.0` at K1: `0x3eecd039`, the default `0x3e9bcd48` |
| read only under Hable (§1, §3) | `reinhard_ignores_the_hable_constants` | an all-NaN set under Reinhard is `Ok` |
| each range, inclusive at both ends (§2) | `hable_constants_are_range_checked` | `next_down(2⁻²⁴)` refused, `2⁻²⁴` accepted, per constant |
| C at most 1 (§2) | the same | `next_up(1.0)` refused, `1.0` accepted |
| E may be 0, not negative (§2) | the same | `-f64::from_bits(1)` refused, `0.0` and `-0.0` accepted |
| `E < F·C`, the `f64` product, strict (§2) | the same | E `0.03` refused, `0.029999999999999995` accepted |
| order: A to F, then joint (§2, an order word) | `hable_constant_refusals_come_in_rule_order` | E `1.0` with F NaN names `'F'` |
| third in the refusal order (§3) | the same | white point before; length and NaN after |
| `dst` untouched on refusal (§3) | `nothing_is_written_on_any_refusal` (moved) | a pre-filled `dst` |
| defaults take the integer form (§4, §5) | `hable_default_constants_take_the_integer_form`; `HABLE_COMMITTED` | `0x008f_31cc → 0x0036_daa0` |
| every field enters the switch (§5) | T8, six single-field sets | `1.0` at each single-field set |
| the exact `F·C` (§4) | T2 at K6; `two_product_is_exact` | 7,961 of the oracle's points at K6 |
| `q` carries B, `p` and the denominator carry A (§4) | T3, T7 | any input in `(0, w)` at K1 |
| normalised by `g(w)` of this set (§4) | T6 | any input in `(0, w)` at K1 |
| no cancellation near zero (§4) | T4; AC2's `1e-30` anchors | `1e-30` at K1 |
| `f64`, not `f32` (§4) | T5; `HABLE_TUNED_COMMITTED` | 2,684 of the oracle's points at K1 |
| `F` dropped from `g` | none: it cancels in the ratio; the hash pins whichever is written, and the rule says dropped | — |
| no FMA (§4) | the source scan; `HABLE_TUNED_COMMITTED[0]` if the FMA row of AC10 changes a hash sample | contracting every `a·b + c` in `g` to `mul_add` moves 1,823 outputs by 1 ulp at K1 (1, 11.2) over every input, so here it is observable, unlike `DEC-107`'s integer form |
| strictly increasing for every accepted set (§2) | AC3; the probe over every input | — |
| `TONE_MAP_VERSION` stays `"1"` (§6) | `HABLE_COMMITTED`, `TONE_MAP_COMMITTED` unchanged | — |

**Distinguishing fixtures.** Each mutant's value at a named point, from the probe:

| Mutant | Fixture | Right | Mutant |
|---|---|---|---|
| T1 constants ignored | `x = 1.0`, K1, `None` | `0x3eecd039` | `0x3e9bcd48` |
| T2 rounded `F·C` | K6, (1, 11.2) | — | 7,961 of 32,653 disagree |
| T2 at K1 | every point | — | 0 disagree (not a fixture for T2) |
| T3 A, B swapped | K7 or K8 | — | 0 disagree (A = B there); K1 is the fixture |
| T4 literal form | `x = 1e-30`, K1 | `0x0cf97271` | cancels |
| T4 at E 0 (K2, K7, K8) | every point | — | 0 disagree (no `E/F` to cancel) |
| T8 skipping E | `x = 1.0`, E 0.01 set | `0x3ea992b0` | `0x3e9bcd48` |
| the general form at the defaults | `f32::from_bits(0x008f_31cc)`, (1, `None`) | `0x0036_daa0` | `0x0036_daa1` |

**Moved assertions.**
- `src/tone.rs::tone_map_defaults_are_extended_reinhard_exposure_1_white_none`: gains the
  `hable` default (AC1).
- `tests/tone_map.rs::every_sign_and_exponent_never_panics` (`:451-498`): its option-set list
  gains Hable at K6, K7 and K8 at the five corner option sets; `assert_eq!(cases, 46_080)`
  becomes `115_200`.
- `tests/tone_map.rs::slices_give_bit_identical_output` (`:374`): its option-set array gains
  Hable at K1.
- `tests/tone_map.rs::nothing_is_written_on_any_refusal` (`:315`): its `cases` array gains an
  `InvalidHableConstant` case (Hable, A NaN); the array length 4 becomes 5.
- `tests/tone_map.rs::rustdoc_states_the_contract` (`:417`): its phrase list gains
  `two_product(F, C)`, `(t * (p * t + q)) / (t * (A * t + B) + df)` and
  `InvalidHableConstant`. The existing phrases stay.
- `tests/error_kind.rs`: the table's new row, `declared.len()` 92 → 93 with the message's list
  gaining `DEC-108`, `CallerError` 25 → 26, and the bucket comment.
- `decisions/DEC-051-…md:101`: append "`SPEC-130` (`DEC-108`) adds one:
  `InvalidHableConstant` → **`CallerError`** (Hable's constants are the caller's argument),
  making `CallerError` 26 and the enum 93."
- Nothing else: no existing pin, oracle, hash or fixture changes value.

**Claims about existing code**, with where each was read:
- `ToneMapOptions` is `#[non_exhaustive]` with three public fields, and its `Default` is built
  inside the crate (`src/tone.rs:274-301`); no integration test or example builds it with a
  struct literal (every test goes through `Default`: `tests/tone_map.rs:26`,
  `tests/tone_map_oracle.rs:39`, `tests/determinism.rs:1141`).
- `tone_map_f32_into` checks exposure, then white point, then length, then finiteness, and
  then `match`es on the curve (`src/tone.rs:432-458`).
- The Hable arm computes `hable_h(w)` once and calls `hable` per sample (`src/tone.rs:453-458`).
- `TONE_MAP_PARAM_MIN` and `_MAX` are `2⁻²⁴` and `2²⁴` (`src/tone.rs:162`, `:169`).
- The oracle's `inputs()` is 32,653 points (`tests/tone_map_oracle.rs:102-111`), and
  `h_literal` takes `[f64; 6]` (`tests/tone_map_oracle.rs:375`).
- `HABLE_COMMITTED` hashes Hable's defaults and (1.3, `Some(4.0)`)
  (`tests/determinism.rs:1130-1159`).
- The DEC-051 table has 92 variants, 25 `CallerError` (`tests/error_kind.rs:589`, `:620`).

### Provenance row (draft: the Hable row's Notes gain this, the row stays one row)

| Module / algorithm | Source | Source licence | Provenance class | Notes |
|---|---|---|---|---|
| `src/tone.rs` — `ToneMapCurve::Hable` with tunable constants (`HableConstants`): the operator in a general cancellation-free form, `g(t) = t(p·t + q) / (t(A·t + B) + DF)`, with `F·C` computed exactly by a two-product | Hable 2010 (as the existing row); T. J. Dekker, "A floating-point technique for extending the available precision", Numerische Mathematik 18 (1971), 224–242: the exact product of two `f64` with the split by `2²⁷ + 1` | a published paper; only the algorithm is taken | 2 — paper | **SPEC-130, DEC-108.** Appended to the SPEC-127 row. The general form is the same algebra as `DEC-107` §3 with the factor F dropped (it cancels in the ratio); the exact product keeps `F·C − E` from cancelling when E is close to `F·C`. No implementation was read. Verified against a double-double oracle of the exact operator within 1 `f32` ulp (`tests/tone_map_oracle.rs`), red on nine designed mutant kinds with pre-registered counts; the probe ran the oracle over every non-negative finite `f32` at eleven constant sets. |

## Non-Goals

- A curve editor, other constants (W stays the shared `white_point`), Hable's 2017 piecewise
  curve, AgX, a luminance mode, presets (a GDC preset or named sets), a constructor.
- Any change to the Reinhard arm, `ToneMapCurve`, the default output of either curve, the
  encoders, or any committed table or hash.
- A `w`-dependent acceptance rule (C above 1, E at or above `F·C`): `DEC-108` option B.
- A numeric GPU tolerance in the docs, a fuzz target (`DEC-089` §7; AC8 is the sweep), threading
  or SIMD.
- Release prep, and the brief's line 131 ("Hable's shoulder constants are not exposed"), which
  ship updates.

## Notes for the Implementer

- Write the general form and `two_product` in exactly the given order; the hashes pin it. Keep
  the default arm SPEC-127's code, byte for byte.
- The switch is `options.hable == HableConstants::default()` (derived `PartialEq`); no default
  field is zero or NaN, so it is the bitwise test.
- AC4's counts depend on the oracle and the mutants being written as given. If a count still
  differs, report it as a finding; do not edit the spec's number or add inputs.
- K4 to K6 build E by `f64` arithmetic: `0.3 * 0.1` is `0.03` in `f64`, and
  `0.03 * (1.0 - 1.0 / 1_099_511_627_776.0)` is K6's E. Write it that way in the tests.
- `TONE_MAP_VERSION` stays `"1"`. Say why in the PR: no existing output changes, and
  `HABLE_COMMITTED` and `TONE_MAP_COMMITTED` prove it.
- Record the two new hashes on arm64 (macOS) and let CI's x86_64 leg check them. A
  disagreement on CI is a finding, not a re-record.

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Round a double-double oracle correctly from the start, not by `hi as f32`. The design
   probe rounded correctly and the test did not, and the spec called the difference "only at
   near-ties", which reads as rare. The verify found it structural: near zero the curve is
   linear, so the same midpoint mantissas repeat in every tiny binade (1,528 inputs at K1
   (1, 11.2) over every `f32`). A four-line rounding rule removed the question (FU-1). And
   state a monotonicity condition as what it is: `E < F·C` is kept for the slope at 0 and the
   magnitude bound, not because the curve needs it to increase (FU-4).

2. **Does any template, constraint, or decision need updating?**
   — `DEC-108` is accepted at this ship, with only §2's sentence on what monotonicity needs
   reworded (FU-4); the rule is unchanged. No template or constraint change. FU-2 is the
   second ship running where a "stays below 1.0" sentence in the tone map's rustdoc was true
   only at the defaults or only before the cast (SPEC-127 FU-3 was the first), so when a doc
   generalises a rule, re-read each claim it inherits against the new inputs. Below the bar for
   a signal: both were caught at verify and are doc-only.

3. **Is there a follow-up spec I should write now before I forget?**
   — No. STAGE-047's backlog is complete with this spec. Hable and its constants ship in the
   held 0.3.3 release, after SPEC-102; PROJ-008 stays open until then.

4. **Where was the worst defect caught?**
   — verify
   *(FU-1: the test oracle's tie-to-even rounding, at most 1 ulp, no count moved when fixed;
   FU-2 to FU-4: three sentences the measurements contradicted. No library defect: every AC4
   count, anchor and hash held at the build, and the verify's independent probe found 0 inputs
   more than 1 ulp from the correctly rounded exact curve over every `f32`.)*

5. **What can a user do now that they couldn't before?**
   — Before, Hable's six constants were fixed to the 2010 post's values. After, a caller can
   set A to F through `ToneMapOptions::hable`, checked so every accepted set is strictly
   increasing; the verify measured 0 inputs more than 1 ulp from the exact curve over all
   2,139,095,040 non-negative finite `f32` at more than 200 constant-and-option runs, and the
   default output is bit-identical to SPEC-127's (`HABLE_COMMITTED` unchanged).

## Follow-ups

| id | finding | disposition |
|---|---|---|
| `FU-1` | `tests/tone_map_oracle.rs` rounded the double-double by `hi as f32`, so at an exact `f32` midpoint `hi` with `lo` not zero the tie went to even, the wrong way; 1 ulp wrong on 1,528 inputs at K1 (1, 11.2) over every `f32` | `fixed` at ship — `tests/tone_map_oracle.rs:715` and `:726` (`round_to_f32`: at an exact midpoint `hi` with `lo` not zero, the neighbour on `lo`'s side; basic operations only, no `mul_add`) and `:879` (`the_double_double_rounds_a_midpoint_by_the_sign_of_lo`: input `0x000b_8b6c` at K1 (1, 11.2) gives `0x0004_6fdf`, where tie-to-even gave `0x0004_6fde`; checked in exact rationals with Python `fractions`, where the exact value is `0x46fde + 0.5000000000008` quanta of `2⁻¹⁴⁹`). A scan of every positive `f32` below `0x4100_0000` at K1 (1, 11.2) found the old and new roundings differ on 1,528 inputs, the verify's count. Test code only. The green run stays at 0 disagreements at all 62 combinations, and the red-proof re-run gives every AC4 count unchanged: **no count moved** |
| `FU-2` | `tone_map_f32_into`'s rustdoc said the `f64` ratio stays below 1.0 below `w` and reaches 1.0 at or just below `w`; true only at the defaults, since at an accepted flat-topped set it is exactly 1.0 below `w` on many inputs | `fixed` at ship — `src/tone.rs:597-605`: the exact curve is below 1.0 below `w` at every accepted set, but the ratio and the cast can round it to 1.0 there; at the defaults only just below `w` (`11.2f32`), at a set whose shoulder flattens well before `w` on many inputs, and those 1.0s are the correctly rounded curve; no output above 1.0 was found at the sets the design and the verify measured. Rustdoc only, no number not measured |
| `FU-3` | `HableConstants`'s rustdoc said a set one ulp from the defaults differs from the default output "on a few inputs"; the verify measured up to 192,028 | `fixed` at ship — `src/tone.rs:314`: "on some inputs". Rustdoc only |
| `FU-4` | `DEC-108` §2 said both `C ≤ 1` and `E < F·C` are needed for the curve to increase; at `E = F·C` exactly, `q = 0` and the curve is still strictly increasing while `p > 0` | `fixed` at ship, before accepting `DEC-108` — `decisions/DEC-108-…md:74-80`: monotonicity needs `C ≤ 1` and `E ≤ F·C`, not both with equality (at `C = 1` and `E = F·C = F`, `p = q = 0` and the curve is zero); the strict `E < F·C` is kept for a positive slope at 0 and the `q > 0` magnitude bound. The rule is unchanged |

**The build's deviations from HANDOFF-272 (notes, not findings).**
- AC4's last two rows said "one true output moved 1 ulp / 2 ulps". 16,696 is the count for
  every output strictly inside `(0, 1)` moved 2 ulps; one output moved gives 0 and 1. The test
  asserted both readings and its message already said "every inside output moved"; at ship
  the spec's AC4 rows are reworded to say so, with the old label noted. No count changed.
- AC10's fused-multiply-add row and its general-form-at-the-defaults row changed 0 hash
  samples, so the build dropped both and pinned each zero as an equality
  (`tests/determinism.rs:1595`), leaving the source scan and AC1's two pinned inputs as their
  gates. The verify found both sound.
- The constants' rustdoc test skips the attribute lines between the doc comment and
  `pub struct HableConstants` (`tests/tone_map.rs:1098`), since the derive and
  `non_exhaustive` sit between them. Sound: it skips only lines starting `#[`.
