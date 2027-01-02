---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-131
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
  id: PROJ-002
  stage: STAGE-048
repo:
  id: irradiance

handoff:
  from_agent: claude-opus-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-024, DEC-031, DEC-052, DEC-084, DEC-106]
  constraints: [oracle-must-be-shown-red, test-before-implementation, one-spec-per-pr, no-new-top-level-deps-without-decision]
  related_specs: [SPEC-031, SPEC-033, SPEC-093, SPEC-129]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-048's <capability>". Optional; null is acceptable.
value_link: "STAGE-048: the measurements themselves, with no change to the library"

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
  tokens_estimate: 12000000         # [S]; SPEC-129 ([M], library and tests) took 16.7M
  sessions:
    - cycle: design
      agent: claude-opus-5-6
      interface: claude-code
      basis: null
      tokens_total: null
      estimated_usd: null
      recorded_at: 2026-12-31
      notes: "Main-loop design in the session that wrote the 2026-12-30 engine review; the spend is not split here. The design ran the measurements and ten library faults."
    - cycle: build
      handoff: HANDOFF-275
      agent: claude-opus-5-6
      interface: other
      basis: transcript
      tokens_total: 5159409
      estimated_usd: 3.33
      duration_minutes: 23
      recorded_at: 2027-01-01
      notes: "Re-summed after the session ended, 2027-01-01, by the orchestrating session over the whole build transcript 61cd9ccd-279e-402f-8801-f7d1bc88de02.jsonl (26 message ids, largest output each, no subagents). The handback's 4,203,419 tokens and 3.02 USD was a live floor; duration_minutes is the handback's figure. The build is PR 559, squash-merged as 52267ea4. The handback's original note follows. Floor: own transcript summed while the session was live, 22 message ids, no subagents; the handback commit and push come after. Input 46, cache creation 191822 (1-hour), cache read 3976970, output 34581, priced at the claude-opus-5-6 rates HANDOFF-214 records."
    - cycle: verify
      handoff: HANDOFF-279
      agent: claude-opus-5-6
      interface: other
      basis: transcript
      tokens_total: 6633355
      estimated_usd: 3.84
      duration_minutes: 24
      recorded_at: 2027-01-01
      notes: "Re-summed after the session ended, 2027-01-01, by the orchestrating session over the whole verify transcript c9a2fbb6-5b03-4ba3-9e26-4ad87c1a79c3.jsonl (31 message ids, largest output each, no subagents). The handback's 5,573,272 tokens and 3.51 USD was a live floor; duration_minutes is the handback's figure. Approved in one round; the verify is PR 561. The handback's original note follows. Floor: own transcript summed while the session was live, 27 message ids, no subagents; the handback commit and push come after. Input 54, cache creation 208116 (1-hour), cache read 5325944, output 39158, priced at the claude-opus-5-6 rates HANDOFF-214 records. Verdict approved at 61e3168c with FU-1 and FU-2."
    - cycle: ship
      agent: claude-opus-5-6
      interface: claude-code
      basis: transcript
      tokens_total: 2032923
      estimated_usd: 0.93
      recorded_at: 2027-01-01
      notes: "A FLOOR, measured live over the orchestrating session's own transcript e4a7fd28-490d-4bfb-a043-2e00ec990f8a.jsonl from the maintainer's go-ahead to ship, before the gates, commit, PR and brag entry: 7 unique message.ids, largest output each, no subagents. It includes the FU-1 fix. Input 20, cache writes 32,848 (all 1-hour), cache reads 1,986,682, output 13,373, at 4, 8, 0.20 and 20 USD per million. The same session's earlier spend on this spec is in STAGE-048's orchestration_cost."
  totals:
    tokens_total: 13825687
    estimated_usd: 8.10
    session_count: 4
shipped_at: 2027-01-01
---

# SPEC-131: Image-quality tests: sharpness, demosaic detail and noise

## Context

`STAGE-048` (`PROJ-002`) adds picture-quality measurements to the test suite. This is its only spec.

The existing tests compare the output with pinned values, with hand-computed values from the same formula, or with a second copy of it. None
compares it with a known true picture. So a formula that was wrong from the start, such as the half-strength demosaic colour correction found
by the review in `docs/reviews/2026-12-30-ir-review-01/`, passes them all.

## Goal

Add `tests/image_quality.rs`, which develops synthetic pictures whose true values are known and checks detail, neutral fringing and noise against
limits set here. Change no library code.

## Design

### 1. The pictures

- **Lines.** A neutral cosine pattern, `0.45 + 0.35·cos(2π(kx·x + ky·y)/128 + 0.7)`, on a 128x128 plane. Directions: across (`k, 0`), down
  (`0, k`) and both diagonals (`k, k` and `k, −k`). `k` is 16, 30 or 44 for the demosaic.
- **Light.** Each mosaic sample is the pattern times its channel's `AsShotNeutral`, times 65535, rounded half up. Three sets: balanced `(1, 1, 1)`,
  daylight `(0.50, 1, 0.65)` and warm `(0.80, 1, 0.30)`. They are
  round numbers near real ones. The ten held colour bodies read run from 0.27 to 0.81 in red and 0.28 to 0.81 in blue, so a few lie outside these three.
- **Noise.** A flat grey of 0.45 on a 512x512 mosaic, plus uniform noise 0.04 wide from an integer generator with a fixed seed.
- **Warp lines.** The same pattern along the long side of a 1024x64 and a 64x1024 plane, `k` of 8, 32, 45 and 58, with `kr = [0.93, 0, 0, 0]`, centred.

### 2. The figures

- **Error:** the root-mean-square difference from the true picture, divided by the pattern's own root-mean-square. 0 is perfect; 1 is as bad as
  a flat grey. Measured over `32..96` in both directions, after dividing each channel by its `AsShotNeutral`.
- **Kept** (warp only): the output's root-mean-square contrast over the true pattern's.
- **Fringe:** the root-mean-square distance of R, G and B from their own mean in the colour develop, on the same scale. Neutral input should give 0.
- **Noise:** the output's standard deviation over the input noise's.

### 3. Two-sided limits

Every figure must be within its band of the recorded value, **above or below**. A figure that improves also fails. That is deliberate: a better
picture is still a changed picture, and the change should be seen, decided and recorded. The values describe today's output. They are not targets, and the file's header must say so.

On failure the test prints every figure of that test, not only the first bad one, so that a deliberate change can be read and recorded at once.

### 4. Where the expected values come from

- **Warp:** computed in the test from the kernel's own weights. For a pattern of frequency `f` and a sub-pixel position `t`, the response is
  `H(t) = Σ w_i(t)·e^(2πif(i − t))`. Kept is the root-mean-square of `|H|` over `t`, and error that of `|H − 1|`. No library output is involved.
- **Demosaic, mix, fringe and noise:** the true picture is independent, but the expected error is today's measured value, in the table below.

## Design Probe

Run on 2026-12-31 on an arm64 Mac: `probe/src/bin/qualitydesign.rs` in the review folder, with full output in
`probe/results/qualitydesign.txt`. It takes 4.8 s in a debug build.

**Error, by light, direction and fineness.** "Down" equals "across", and the two diagonals equal each other, to all five printed decimals.

| Light | Lines | Cycles per pixel, each axis | Red | Green | Blue | Mix, luminance | Mix, red filter | Fringe |
|---|---|---|---|---|---|---|---|---|
| balanced | across | 16/128 | 0.104 | 0.000 | 0.104 | 0.023 | 0.113 | 0.090 |
| balanced | across | 30/128 | 0.319 | 0.000 | 0.319 | 0.070 | 0.348 | 0.278 |
| balanced | across | 44/128 | 0.550 | 0.000 | 0.550 | 0.120 | 0.599 | 0.480 |
| balanced | diagonal | 16/128 | 0.155 | 0.146 | 0.155 | 0.113 | 0.143 | 0.120 |
| balanced | diagonal | 30/128 | 0.322 | 0.063 | 0.322 | 0.106 | 0.295 | 0.184 |
| balanced | diagonal | 44/128 | 0.720 | 0.611 | 0.720 | 0.479 | 0.661 | 0.529 |
| daylight | across | 16/128 | 0.000 | 0.000 | 0.048 | 0.005 | 0.008 | 0.022 |
| daylight | across | 30/128 | 0.000 | 0.000 | 0.147 | 0.017 | 0.024 | 0.069 |
| daylight | across | 44/128 | 0.000 | 0.000 | 0.254 | 0.029 | 0.041 | 0.118 |
| daylight | diagonal | 16/128 | 0.043 | 0.027 | 0.067 | 0.026 | 0.053 | 0.049 |
| daylight | diagonal | 30/128 | 0.079 | 0.241 | 0.145 | 0.168 | 0.087 | 0.185 |
| daylight | diagonal | 44/128 | 0.478 | 0.820 | 0.589 | 0.592 | 0.419 | 0.549 |
| warm | across | 16/128 | 0.078 | 0.000 | 0.138 | 0.021 | 0.087 | 0.086 |
| warm | across | 30/128 | 0.239 | 0.000 | 0.377 | 0.062 | 0.265 | 0.249 |
| warm | across | 44/128 | 0.412 | 0.000 | 0.596 | 0.102 | 0.455 | 0.394 |
| warm | diagonal | 16/128 | 0.136 | 0.089 | 0.314 | 0.089 | 0.184 | 0.204 |
| warm | diagonal | 30/128 | 0.281 | 0.307 | 0.551 | 0.242 | 0.378 | 0.386 |
| warm | diagonal | 44/128 | 0.667 | 0.840 | 0.696 | 0.653 | 0.713 | 0.676 |

The demosaic figures are the worst of the four Bayer phases. The phases differ by at most 0.0015. The mix and fringe figures are for RGGB.

**Noise kept:** red 0.838, green 0.955, blue 0.838, in all three lights.

**Colour develop with a warp** (daylight, lines across, `kr = [0.93, 0, 0, 0]` mandatory, output green, rows and columns `12..116`):

| `k` | Kept | Error |
|---|---|---|
| 16 | 0.944 | 0.061 |
| 30 | 0.820 | 0.202 |
| 44 | 0.668 | 0.405 |

**Warp against the weights.** The largest gap between measured and computed was 0.002, over both kernels, both axes and all four `k`.

**Ten faults**, each put into a scratch copy of the library. Figures that moved by more than 0.01, out of those measured:

| Fault | Demosaic (108) | Noise (9) | Mix (72) | Fringe (36) | Mono warp (32) |
|---|---|---|---|---|---|
| P patent divisors, all colour steps | 72 | 6 | 66 | 36 | 0 |
| P1 patent divisors, diagonal step only | 56 | 6 | 46 | 28 | 0 |
| C0 correction dropped at green sites | 72 | 6 | 70 | 36 | 0 |
| G0 green correction dropped | 52 | 9 | 36 | 16 | 0 |
| G1 green follows the wrong axis | 54 | 9 | 36 | 16 | 0 |
| G2 green always averages both axes | 50 | 9 | 34 | 16 | 0 |
| D1 diagonal step always averages | 34 | 6 | 30 | 12 | 0 |
| W1 nearest pixel for bilinear | 0 | 0 | 0 | 0 | 16 |
| W2 bilinear shifted by 0.1 pixel | 0 | 0 | 0 | 0 | 4 |
| W3 cubic weights replaced by linear | 0 | 0 | 0 | 0 | 16 |

W1 and W2 also moved the colour develop's warp figures, 6 and 3 of 6.

## Inputs

- **Read:** the probe above; `tests/demosaic_oracle.rs` and `tests/support/developed_mix.rs` for fixtures; `SPEC-031` for the demosaic formula; `DEC-106` for the cubic weights.
- **External APIs:** none.

## Outputs

- **Created:** `tests/image_quality.rs`.
- **Modified:** `CHANGELOG.md`, one line under Unreleased, only if the file lists test changes.
- **New flags, functions or dependencies:** none.

## Acceptance Criteria

The limits are set here. A figure outside one is reported, never fixed by widening the band.

- [x] **AC1, warp.** For both kernels, both axes and all four `k`, kept and error through `apply_warp_with_into` are within **0.005** of the values computed from the weights.
- [x] **AC2, demosaic.** Every red, green and blue error is within **0.01** of the table, in all four directions. For each, the four Bayer phases agree within **0.005**.
- [x] **AC3, noise.** Each channel is within **0.01** of 0.838, 0.955 and 0.838.
- [x] **AC4, developed pictures.** Both mix columns, the fringe column and the colour warp table are within **0.01**, in all four directions for the first three.
- [x] **AC5, shown red.** In the test, a rewrite of the demosaic from `SPEC-031` equals the library on every sample of the RGGB line pictures. Each of P, P1, C0, G0, G1, G2 and D1
  put into the rewrite breaks AC2's band. Each of W1, W2 and W3 put into a rewritten sampler breaks AC1's.
- [x] **AC6, the real library.** In a scratch copy, each of the ten faults put into the library turns at least one test in the file red, and the unchanged copy is green.
  P must turn the mix and the fringe tests red, and W1 the colour warp test. Run by the build and again by verify.
- [x] **AC7, nothing else moves.** `src/` is unchanged, no existing test is edited, and `[dependencies]` stays empty.
- [x] **AC8, both machines, and quick.** The file passes on arm64 and on the x86_64 CI leg with the same bands. In a debug build it takes at most 15 s on the machine used for the build.

## Failing Tests

All in `tests/image_quality.rs`. There is no library change to wait for, so each test is first run with its expected values set to 0 and seen red,
then given the values above. AC5 is the lasting proof.

- `"the_warp_keeps_what_its_weights_say"`: AC1.
- `"neutral_detail_through_the_demosaic"`: AC2.
- `"noise_through_the_demosaic"`: AC3.
- `"neutral_detail_through_the_developed_mix"`: AC4, mix.
- `"neutral_detail_stays_neutral_in_colour"`: AC4, fringe.
- `"the_colour_develop_warp_keeps_its_detail"`: AC4, colour warp.
- `"the_demosaic_rewrite_is_the_library_and_its_faults_are_red"`: AC5, with the number of samples compared asserted.
- `"the_warp_faults_are_red"`: AC5, with the unfaulted sampler as the control.

## Non-Goals

- Changing the demosaic, the warp or any output.
- Real photographs, charts, slanted edges, or scores against other engines.
- A public quality API, a command or a report file.
- Coloured detail. Every picture here is neutral, so a fix that helps neutral detail and harms coloured edges would pass. The spec for
  the demosaic fix must add coloured pictures before it relies on this file.

## Notes for the Implementer

- **Clean room.** Do not open any RAW engine's source. The formula is in `SPEC-031`.
- **The warp must be mandatory** (`flags = 0`) in the colour develop fixture. The colour develop skips an optional one. The design's first version made
  this mistake, and only the faults showed it: the error was above 1 and nothing moved it.
- **Black levels.** The developed-mix fixture carries black levels. Set `black_level`, `black_levels` (four zeros) and `black_levels_exact` to zero together, and white to 65535.
- The daylight red error on straight lines is 0.000 because `0.50` is exactly the strength the shipped formula uses. It is not a mistake in the fixture.
- Blue in warm light is clamped at black on the finer lines, so it does not follow the stage's `K · |g − 1/2| / g` rule there.
- If a figure differs on x86_64, that is a finding. Do not widen the band.
- The probe is our own code and may be read. It is written densely; write the test file plainly.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Plant the faults while writing the measurement, not after it. The design's first colour warp figure measured no warp at all, and only looked
   wrong once no fault moved it. Also state every fault completely: the spec gave W2 no axis, and the build had to infer it from the count.

2. **Does any template, constraint, or decision need updating?**
   — No. The signal `verify-handoff-assumes-the-build-pr-is-still-open` gains evidence: holding the build PR open for the verify worked, but the
   squash merge then made the stacked verify PR conflict until `main` was merged into it.

3. **Is there a follow-up spec I should write now before I forget?**
   — Not now. The demosaic fix (review item R5) is the next use of this file and needs its own spec and decision. What that spec must add first is
   written at the top of `tests/image_quality.rs`, where a failing test sends the reader.

4. **Where was the worst defect caught?**
   — design
   *(The colour warp figure that measured nothing. The verify found no wrong figure and no fault in the library.)*

5. **What can a user do now that they couldn't before?**
   — none
   *(A test-only change. For the maintainer: before, no test knew what a correct picture looks like, and a half-strength colour correction
   passed all of them; after, 695 figures on known pictures are checked on every change, in about 2.5 seconds.)*

## Follow-ups

| id | finding | disposition |
|---|---|---|
| `FU-1` | A failure message did not say that an improvement fails too, that values must not be re-recorded just to pass, or that a deliberate change must be made in the rewrite too | `fixed` — at ship, `tests/image_quality.rs`, `assert_all_inside` and `REWRITE_DIFFERS`. Both messages were seen on a scratch copy of the library with a planted fault |
| `FU-2` | The mix, fringe and colour warp figures cover one Bayer phase, one thread and the middle of the picture, so a demosaic fix made in the developed path would be measured on RGGB only | `closed` — other tests catch all five missed faults today. The trigger is a test that will fail: a demosaic change turns this file red, its message points to the file's header, and the header now lists what to add first |
