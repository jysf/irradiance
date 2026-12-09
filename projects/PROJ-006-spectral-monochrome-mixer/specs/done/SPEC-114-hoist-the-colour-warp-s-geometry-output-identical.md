---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-114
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
  id: PROJ-006
  stage: STAGE-041
repo:
  id: irradiance

handoff:
  from_agent: claude-opus-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-095, DEC-088, DEC-093, DEC-091]
  constraints: [no-panics-on-untrusted-input, oracle-must-be-shown-red]
  related_specs: [SPEC-112, SPEC-109, SPEC-108, SPEC-100, SPEC-113]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: [SPEC-113]             # built after the harness, so AC7 is judged with its rounds

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-041's <capability>". Optional; null is acceptable.
value_link: "the warped colour develop on the 60 MP Leicas runs faster, single-thread and threaded, every output byte unchanged"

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
  tokens_estimate: 70000000       # design 25M (this session, shared with SPEC-113 and counted here) + build 22M + verify 18M + ship 5M; one function on an existing, tested map (SPEC-110 and SPEC-111, the last S specs, took 93M and 74M)
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 20086269
      estimated_usd: 14.90
      duration_minutes: 53
      recorded_at: 2026-12-01
      notes: "Design of SPEC-113 AND SPEC-114 in one side session started by the PROJ-006 orchestrator, counted whole here (SPEC-113's design entry is null and points here): reading, a scratch-worktree prototype of the colour warp's hoist with four env-switched variants, a Q3 variant probe, the main-versus-prototype corpus sweep (256 lines a side), five alternating rounds of 18 rows, the rounds-data analysis for the slow-child rule, the DEC-091 and DEC-095 amendments, both specs, HANDOFF-227 and HANDOFF-228 and both build prompts. A FLOOR measured before the commit over transcript b0f46dc2-7340-4116-996d-31784d1c0455.jsonl (89 unique message.ids, all claude-opus-5-5, no subagents): input 178 + cache-creation 268,592 (all 1-hour) + cache-read 19,723,265 + output 94,234, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The commit, the PR and the CI watch are not counted; the ship re-sums the whole transcript."
    - cycle: build
      handoff: HANDOFF-228
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 15176854
      estimated_usd: 10.43
      duration_minutes: 100
      recorded_at: 2026-12-01
      notes: "A FLOOR measured before the final commit over transcript 6f62581e-e562-4389-be1a-8f59aa25d6f8.jsonl (unique message.ids, all claude-opus-5-5, no subagents): input + cache creation (all 1-hour) + cache read + output, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The PR, the CI watch and the final report are not counted."
    - cycle: verify
      handoff: HANDOFF-230
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 11446938
      estimated_usd: 8.46
      duration_minutes: 75
      recorded_at: 2026-12-02
      notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the handback commit over transcript d321ecc5-831c-446c-8ba6-a4ac17a7b897.jsonl (68 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 135 + cache-creation 173,245 (all 1-hour) + cache-read 11,229,063 + output 44,495, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript first-to-last timestamp plus the commit; about 33 minutes of it were the AC7 rounds. The PR and CI wait come after."
    - cycle: ship
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 4223922
      estimated_usd: 3.72
      duration_minutes: 30
      recorded_at: 2026-12-02
      notes: "Ship in a side session started by the PROJ-006 orchestrator: the DEC-095 item 1 amendment accepted with an acceptance section, a new signal for the single-sweep sanity bound and the estimate note, the follow-ups table, the reflection, the STAGE-041 backlog and the brief, the perf file's header, archive, brag. A FLOOR, measured from transcript ca9ec4eb-3dba-40f3-9aeb-9a4f8dfe07df.jsonl (29 unique message.ids, all claude-opus-5-5, no subagents) before the commit, the PR and the CI watch: input 59 + cache-creation 123,314 (all 1-hour) + cache-read 4,082,615 + output 17,934, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is approximate wall time; the transcript's own timestamps cover only its last few minutes, as at the SPEC-111 to SPEC-113 ships. The build and verify lines are their own floors, as given to the ship (the verify re-summed the build's transcript and found 15,176,854 exactly at its handback commit); not re-summed here."
  totals:
    tokens_total: 50933983
    estimated_usd: 37.51
    session_count: 4
shipped_at: 2026-12-02
---

# SPEC-114: Hoist the colour warp's geometry, output-identical

## Context

STAGE-041 (PROJ-006) makes the colour, warp and mixer paths cheaper without changing a
single output. SPEC-112 (`DEC-095` item 1) hoisted the warp's geometry for the mono develop
and the developed mix: `RadialMap` (`src/warp.rs:513`) computes `source_coord`'s plane
constants `cx`, `cy` and `m = hypot(mx, my)` once per plane, `fy − cy` and `dy·dy` once per
row, and the rest per pixel by the same statements, so the same bits. On the Q3 that took
the mono warp from about 625 to 337 ms. `DEC-095` left the colour warp out:
`warp_sample3` (`src/warp.rs:769`) still calls `source_coord` (`:343`) at every output
pixel of the warped colour develop, from the ring gather (`src/color.rs:2424`). Each call
re-checks the tangential terms, recomputes the plane constants with a `hypot`, and divides
twice. This is the STAGE-041 candidate "Hoist the colour warp's geometry" (SPEC-112
Non-Goals).

### What the per-pixel geometry costs (measured on `main` `bf1a8c1`, 2026-12-01)

The design prototyped the hoist in a scratch worktree of `main` (env-switched, so one binary
ran each variant; `spec-114-design-prototype.diff.txt` in the notes folder) and timed the Q3
with `perf-bench` (one child per row, best of 5; load 4.1 to 5.5, other sessions' tests
running):

| variant | `colour_u16` | `colour_u16_threaded` | `colour_f32` | `colour_f32_threaded` |
|---|---|---|---|---|
| `main` | 4,023 / 4,104 ms | 559 / 559 | 4,028 | 571 |
| 1: `RadialMap` once per call, `row(y)` per pixel | 3,320 / 3,262 / 3,262 | 483 / 470 / 470 | 3,438 | 482 |
| 2: 1 plus the bilinear taps once for the three planes | 3,450 | 484 | 3,517 | 497 |
| 3: 2 plus `row` once per output row (orientations 1 to 4) | 3,402 / 3,407 | 483 / 485 | 3,515 / 3,445 | 495 / 491 |
| 4: 1 plus the CA column table lent to the band | 3,279 / 3,263 | 469 / 470 | | |

So the per-pixel geometry that the hoist removes costs about **18 %** of the single-thread
warped colour develop (Q3 `colour_u16` 4,015 to 3,285 ms, 0.818x; Q2 0.814x, SL3 0.822x)
and about **16 %** of the threaded one (Q3 `colour_u16_threaded` 561 to 471 ms, 0.839x;
0.831x to 0.841x across the three), by the alternating rounds below, and **all of it is in
variant 1**: the plane constants and the `hypot`. Computing the taps once (2) and the row
geometry once per output row (3) are no faster than 1 (the compiler already shares the three
planes' identical taps, and a row's `dy·dy` is one division and one multiply). Lending the
CA step's column table to the warped band (4, `CaColumns::Table` instead of `Computed`)
gains nothing measurable either. So the spec takes variant 1, the smallest change.

### The prototype, measured whole

Five alternating rounds of `main` and the prototype (variant 1), each binary running one
`perf-bench` child per row (one warm-up, best of 5; the threaded forms at T = 8), the binary
that goes first alternating by round (`spec-114-design-rounds.sh.txt`). The statistic is
the median of the per-child bests, prototype over `main`. 34 minutes; load 3.2 to 5.9 at
the starts of rounds 1 to 4 and of round 5's `main` half, **11.9** at the start of round 5's
prototype half (another session's jobs). No digest mismatch.

| body | entry | `main` median [range] ms | prototype median [range] ms | ratio |
|---|---|---|---|---|
| Q3 | `colour_u16` | 4,014.9 [3,987.2 to 4,024.2] | 3,284.7 [3,272.9 to 3,387.4] | **0.818** |
| Q3 | `colour_u16_threaded` | 561.1 [554.3 to 572.1] | 470.6 [469.7 to 512.6] | **0.839** |
| Q3 | `colour_f32` | 4,056.5 [4,040.1 to 4,104.3] | 3,345.3 [3,338.7 to 3,487.6] | **0.825** |
| Q3 | `colour_f32_threaded` | 570.2 [569.0 to 575.5] | 479.6 [477.4 to 525.2] | **0.841** |
| Q2 | `colour_u16` | 3,153.4 [3,111.6 to 3,212.3] | 2,568.1 [2,558.2 to 2,657.1] | **0.814** |
| Q2 | `colour_u16_threaded` | 454.4 [449.3 to 457.1] | 378.8 [377.4 to 402.4] | **0.834** |
| Q2 | `colour_f32` | 3,191.4 [3,168.1 to 3,269.2] | 2,627.1 [2,611.8 to 2,636.1] | **0.823** |
| Q2 | `colour_f32_threaded` | 459.8 [456.9 to 482.1] | 385.5 [384.0 to 392.5] | **0.838** |
| SL3 | `colour_u16` | 4,123.8 [4,045.9 to 4,199.3] | 3,387.8 [3,365.8 to 3,427.6] | **0.822** |
| SL3 | `colour_u16_threaded` | 540.2 [535.2 to 603.2] | 448.9 [448.3 to 464.0] | **0.831** |
| SL3 | `colour_f32` | 4,170.9 [4,142.7 to 4,313.5] | 3,467.8 [3,439.1 to 3,499.9] | **0.831** |
| SL3 | `colour_f32_threaded` | 551.0 [548.6 to 608.1] | 457.9 [456.8 to 489.8] | **0.831** |
| Pixel 7 Pro | `colour_u16` | 382.3 [382.2 to 391.7] | 380.9 [380.1 to 392.5] | 0.996 |
| Pixel 7 Pro | `colour_u16_threaded` | 54.5 [54.0 to 57.9] | 54.1 [54.1 to 55.5] | 0.993 |
| Pixel 7 Pro | `colour_f32` | 408.6 [403.7 to 414.3] | 390.8 [386.0 to 407.2] | 0.956 |
| Pixel 7 Pro | `colour_f32_threaded` | 54.8 [54.5 to 58.1] | 54.9 [54.5 to 55.0] | 1.002 |
| M11 | `colour_u16` | 1,004.5 [999.7 to 1,028.9] | 1,002.5 [998.4 to 1,017.3] | 0.998 |
| M11 | `colour_u16_threaded` | 139.3 [139.2 to 156.0] | 139.7 [139.2 to 146.2] | 1.003 |

On the three warped Leicas every prototype range lies wholly below `main`'s. The M11 has no
warp and the Pixel 7 Pro's rows do not move either (ranges overlapping), consistent with the
colour develop skipping an optional first warp (`tests/colour_warp.rs`): they are the
control. Peaks were unchanged to within 1 MB (Q3 `colour_u16` 592.1 MB on both).

**Identity.** The design's sweep (`spec-114-design-sweep.rs.txt`: `colour_u16`, `colour_f32`
and both threaded forms at T = 1, 2, 3, 5, 8, 13 and 64, over every DNG under the corpus)
gave **256 lines a side over 16 DNGs, every line identical** (160 digests, 96 refusals: `NotAColorFilterArray` on the six monochrome files). The variant 3 prototype, stopped early to free the machine for the rounds, matched on its first 208 lines.

## Goal

The warped colour develop evaluates its warp through `RadialMap`, built once per call, so
the per-pixel tangential check, plane constants and `hypot` go and the Q2, Q3 and SL3 warped
colour entries run in about 0.82x to 0.84x of today's time, single-thread and threaded. Every
output byte is unchanged.

## Inputs

- **Files to read:**
  - `decisions/DEC-095-the-developed-mix-warps-straight-into-its-frame-through-a-hoisted-radial-map-in-one-strip.md`
    item 1, and its proposed amendment (this design): the colour warp joins it.
  - `DEC-088` item 2 (the warped colour develop's arithmetic), `DEC-093` (the ring
    gather), `DEC-091` and its amendment items 7 to 9 (SPEC-113's rounds).
  - `guidance/signals.yaml`: `closed-form-numeric-needs-extreme-magnitude-fixtures`,
    `single-perf-sweep-cannot-judge-a-thin-time-ceiling`.
  - The notes folder
    `~/Library/Application Support/Claude/side-session-notes/local_b96e1f4e-3647-4291-8ea1-c0380156642b/`:
    `spec-114-design-findings.md`, `spec-114-design-prototype.diff.txt` (env-switched,
    variants 1 to 4; not lint-clean), `spec-114-design-sweep.rs.txt`,
    `spec-114-design-rounds.sh.txt`, `spec-114-design-rounds-output.txt`.
- **Related code paths** (cited from `origin/main` `bf1a8c1`):
  - `src/warp.rs`: `source_coord` `:343` (stays: the bounds rule, the oracles),
    `radial_plan` `:488`, `RadialMap` `:513` (`new`, `row` `:559`, `source` `:575`,
    `sample` `:593`), `read_row_bounds` `:628` (unchanged), `warp_sample3` `:769`,
    `bilinear_sample_with` `:249`; the tests `hoisted_source_is_source_coord_bit_for_bit`
    `:1496`, `verify_extreme_magnitude_warps_match_the_per_pixel_oracle` `:1656`, and the
    helpers `radial_warps`, `RADIAL_PLANES`, `radial_src`.
  - `src/color.rs`: `resolve_colour_warp` `:1857` (refuses a tangential `W` before any
    work), `develop_color_warped` `:1921` (builds `RingStream` `:1940`), `RingStream`
    `:2213`, `stream_ring_band` `:2233` (`CaColumns::Computed` `:2299`, unchanged),
    `RingSink::gather_next` `:2371` (the `sample` closure `:2420`); the tests
    `warped_colour_is_main_s_bytes` `:7177` with `MAIN_RING_PINS` and `ring_fixtures`
    `:6867` (every orientation, T up to 64, the `hostile-huge` and `vanishing-cubic`
    fixtures), `warped_colour_runs_the_ring_and_never_misses` `:7458`.
  - `tests/colour_warp.rs`, `tests/leica_colour.rs` (`DEVELOPED_PINS`),
    `tests/colour_ring_alloc.rs`.

## Outputs

- **Files modified:**
  - `src/color.rs`: `develop_color_warped` builds the plane's `RadialMap` once, from
    `radial_plan(warp, aw, ah)` over the `ActiveArea`, before any band runs (for an
    identity `W` it builds none and the gather copies, as today). `RingStream` carries it.
    The gather's `sample` evaluates `map.row(y)`, `map.source(row, x)` and the bilinear
    kernel of each of the three planes, in `warp_sample3`'s order. Doc lines that cite
    `warp_sample3` move to the map.
  - `src/warp.rs`: a crate-private three-plane sample on `RadialMap` (the design's
    prototype calls it `sample3_per_plane`: the source once, then
    `bilinear_sample_with` per plane, as `warp_sample3` does). `warp_sample3` becomes a
    `#[cfg(test)]` oracle (as `bilinear_sample` did at SPEC-112). Its doc and
    `read_row_bounds`' doc follow.
  - `decisions/DEC-095-*.md`: the amendment to item 1, accepted at ship.
  - `CHANGELOG.md` `[Unreleased]`: one "Changed" line: the warped colour develop is faster;
    output unchanged.
- **Files created:** `reports/perf/spec-114.toml`, the build's full `just perf-bench` at the
  defaults (scalars and digests only, `DEC-091` item 6).
- **No public item, signature, error, flag or dependency changes; no `unsafe`; no output
  change.** `DEVELOP_VERSION` stays `"8"`.

## Acceptance Criteria

Every threshold is pre-registered here. A number outside its bound is reported in the
handback with its cause, never fixed by widening the bound.

- [ ] **AC1, the three-plane sample is `warp_sample3`, bit for bit (tier A, CI).** A unit
      test in `src/warp.rs` checks, at every pixel of `RADIAL_PLANES` for every warp of
      `radial_warps()`, that the new sample on `RadialMap` equals `warp_sample3` on three
      distinct seeded planes (`at(xi, yi, c)` reading plane `c`), and that the source it
      samples at is `source_coord`'s by `f64::to_bits`.
- [ ] **AC2, extreme magnitudes (tier A, CI).** The same comparison over
      `verify_extreme_magnitude_warps_match_the_per_pixel_oracle`'s coefficient sets and
      centres (`kr` at `1e300`, `f64::MAX`, `f64::MIN`, `1e-300`, `f64::MIN_POSITIVE`,
      `1e-320`, negative and zero scales; `cx`, `cy` at `2.5, −1` and `1e300, −1e300`), where
      sources are infinite or NaN (NaN where the oracle's is NaN, the same bits otherwise),
      plus the two ring fixtures' ill-conditioned `W`s (`vanishing-cubic`: `kr3` of order
      `1e-16` beside `kr2`; `hostile-huge`: a huge `kr1`). Signal
      `closed-form-numeric-needs-extreme-magnitude-fixtures`.
- [ ] **AC3, every warped colour pin holds (tier A in CI, tier B locally).**
      `warped_colour_is_main_s_bytes` passes unchanged: all 13 ring fixtures, orientations 1
      to 8, T = 1, 2, 3, 4, 5, 7, 8, 13 and 64, `u16` and `f32`. So do
      `warped_colour_runs_the_ring_and_never_misses` (zero misses), `tests/colour_warp.rs`,
      `tests/colour_ring_alloc.rs` and every corpus pin (`DEVELOPED_PINS`, the threaded
      equalities). `just test` runs with the corpus.
- [ ] **AC4, the refusals and their order are unchanged (tier A, CI).** A tangential `W`
      is still refused by `resolve_colour_warp` before any band runs (so `radial_plan`'s
      own tangential refusal is unreachable from the colour develop), a non-finite `W` by
      the opcode parse, and nothing is written to `dst` before an error. The existing
      refusal tests pass unchanged; a new test in `src/color.rs` runs a warped colour sensor
      whose `W` has `kt ≠ 0` and asserts `UnsupportedWarpTangentialTerms` with `dst`
      untouched (a sentinel), at T = 1 and 8.
- [ ] **AC5, the corpus sweep (local).** The design's sweep binary
      (`spec-114-design-sweep.rs.txt`), `main` against the branch, over every DNG under the
      corpus: every line identical (the design's run: 256 lines a side). And
      `just perf-bench` at the defaults exits 0 against the baseline (every digest).
- [ ] **AC6, peak memory (local, the build's full `just perf-bench`).** Every row's peak RSS
      ≤ **1.01x** its `reports/perf/spec-112-verify.toml` row (the map is a few words; the
      prototype's peaks were unchanged to within 1 MB).
- [ ] **AC7, time (local, repeated runs).** Judged with SPEC-113's rounds if it has shipped
      (`just perf-bench --rounds 5 --against <main's perf-bench>`, the median of each
      binary's non-slow per-child bests), otherwise by hand as SPEC-112's verify did (five
      alternating rounds, the median of per-child bests): at least five rounds, `main` and
      the branch built in two scratch worktrees, no other job of yours running, the load
      recorded. Ceilings on the ratio branch / `main` (the design's five rounds in
      brackets):
      - `colour_u16` and `colour_f32` on the Q2, Q3 and SL3 ≤ **0.87x** [0.814 to 0.831];
      - `colour_u16_threaded` and `colour_f32_threaded` on the same ≤ **0.88x**
        [0.831 to 0.841];
      - the same four on the Pixel 7 Pro and `colour_u16` and its threaded form on the M11
        ≤ **1.04x** [0.956 to 1.003] (no colour warp runs there; a guard against collateral
        codegen).

      A row over its ceiling is re-run for five more rounds before it is reported, and both
      sets are reported. The handback lists every row's median ratio and both ranges, the
      children per row, any slow child and the load. In the build's single full sweep no
      row may be above **1.10x** its `spec-112-verify.toml` row (a sanity bound, not the
      ceiling), and the Q3 `colour_u16` must be ≤ **0.90x** its `spec-112-verify.toml` row
      (3,920 ms there; the prototype's children 3,273 to 3,387 ms, 0.83x to 0.86x).
- [ ] **AC8, the gates.** `just test` (with the corpus), `just lint-ci`, `just fmt-check`,
      `just doc-check`, `just lint-no-allow`, `just wasm-check`, `just validate`,
      `just cost-audit`, `just decisions-audit`, and the `demosaic` fuzz target (it runs the colour develops)
      for at least 10 minutes with no crash.

## Failing Tests

Written during design; the build makes them pass. On `main` AC1's and AC2's tests do not
compile (no three-plane sample on `RadialMap`); AC3's and AC4's pass on `main` (they pin
"unchanged").

- **`src/warp.rs`, `mod tests`:**
  - `"radial_sample3_is_warp_sample3_bit_for_bit"` (AC1).
  - `"radial_sample3_matches_at_extreme_magnitudes"` (AC2).
- **`src/color.rs`, `mod tests`:**
  - `warped_colour_is_main_s_bytes` (unchanged, AC3).
  - `"a_tangential_colour_warp_is_refused_before_any_write"` (AC4).

**Rule-clause map (the `DEC-095` item 1 amendment).**

| clause | test | path that must reach it |
|---|---|---|
| the map over the `ActiveArea` (`aw × ah`), built once per call | AC1; AC3's fixtures with an `ActiveArea` smaller than the plane (`narrow`, `tall`, `overlap`) | `develop_color_warped` → the gather, every orientation |
| `row(y)` and `x` in `ActiveArea` coordinates (crop origin added) | AC3 (fixtures with a non-zero crop origin and odd sizes, orientations 5 to 8) | the gather's `sample` |
| the source by `source_coord`'s statements (`hypot`, `fx − cx` once, `r2` column term first, `f` as written) | AC1, AC2 | `RadialMap::source` from the colour sample |
| the three planes each by the bilinear kernel | AC1 (three distinct planes) | the new sample |
| the identity `W` still copies | `tall-identity` in AC3 | `stream.identity` |
| the refusals and their order | AC4; the existing refusal tests | `resolve_colour_warp` before `radial_plan` |

**Distinguishing fixtures for the pre-registered mutants.** The build shows each red with a
temporary patch (in a scratch copy, or reverted in the same command) and names the failing
test. `RadialMap` itself is SPEC-112's and its own mutants are already red on
`hoisted_source_is_source_coord_bit_for_bit`; they are listed here because the colour path
now depends on them.
1. **`hypot` to `sqrt`**: `m = (mx·mx + my·my).sqrt()` in `RadialMap::new`. Red on
   `hoisted_source_is_source_coord_bit_for_bit` and AC1 (the 13 × 9 and 64 × 48 planes at
   `cx = 0.37`, which SPEC-112's build showed separate them), and on AC2 at the `1e300`
   centres, where `mx·mx` overflows to infinity and `sqrt` gives `inf` against `hypot`'s
   finite `m`.
2. The map built over the sensor plane (`sensor.width × sensor.height`) instead of the
   `ActiveArea`: AC3 (`narrow`, `tall`, `overlap` have an `ActiveArea` inside a larger
   plane).
3. The map built over the crop (`crop_width × crop_height`) instead of the `ActiveArea`:
   AC3 on a fixture whose crop is smaller than its `ActiveArea` (the build names it; if
   none of the 13 has one, it adds a pin fixture with `DefaultCropOrigin` and
   `DefaultCropSize` inside the area, pinned on `main` first).
4. `row(y)` with the crop `y` (no `crop_origin_y`), or `x` without `crop_origin_x`: AC3 on
   the same fixture.
5. The per-row `dy` as `(fy − cy)·(1/m)`: AC1 (the reciprocal rounds; `to_bits` differs on
   most rows), already red on SPEC-112's test.
6. `f` in Horner form: AC1 on the strong-barrel warp.
7. If the build caches `row` per output row: a stale row on orientations 5 to 8 (where a
   crop column is an output row and `y` changes every pixel): AC3 at orientations 5 to 8.
8. The three planes sampled at one plane's values (`at(xi, yi, 0)` for every `c`): AC1.
9. The refusal moved after the bands (the map built lazily in the gather): AC4's sentinel
   (`dst` written before the error). Not reachable from a valid file; the test builds the
   sensor directly.
- **Equivalent, not a mutant:** dropping the identity shortcut and sampling an identity
  `W` through the map gives the same bytes on every fixture (`f = 1` puts each source on
  its own pixel or within an ulp of it), so only time sees it; the build says so and does
  not count it.

**Moved assertions.** None of the pins move. `warp_sample3`'s callers in tests (none on
`main` outside its own module) follow it under `#[cfg(test)]`. Doc lines that say the
colour warp "still calls `source_coord` per pixel" (`DEC-095` item 1's last sentence,
`src/warp.rs` `warp_sample3`'s and `read_row_bounds`' docs, `develop_color_warped`'s doc
at `src/color.rs:1902`) move to the map.

**Claims about existing code** are cited from `origin/main` `bf1a8c1` above.

## Non-Goals

- Any output change, a `DEVELOP_VERSION` bump, a new `Error`, a public item.
- The bilinear taps computed once for the three planes, and the row geometry cached per
  output row: the design measured both and they gain nothing over variant 1; the build may
  add either only if AC1 to AC3 hold and AC7 shows it.
- Lending the CA column table to the warped band (`CaColumns::Computed` stays): measured,
  no gain.
- `read_row_bounds` (the band bound, still `source_coord` at a few candidates per row), the
  CA arithmetic, the ring, the band plan, the mono develop and the mix (SPEC-112).
- A threaded developed mix or threaded sensor-geometry entries (STAGE-041 candidates that
  wait for onyx).
- `unsafe`, SIMD, FMA, new dependencies, a CI time gate.

## Notes for the Implementer

- **Build after SPEC-113** if it has shipped, and judge AC7 with its `--rounds 5
  --against` mode; otherwise use the design's rounds script.
- **The map once, before any band.** `radial_plan(warp, aw, ah)` returns `Identity`,
  `Empty` or `Map`; an identity `W` keeps today's copy path, an empty `ActiveArea` has no
  pixel to gather, and its errors cannot fire here (`resolve_colour_warp` refused a
  tangential `W`, and the opcode parse a non-finite one). Build it in
  `develop_color_warped`, so nothing is written before any error it could return.
- **Same statements, same order.** Call `RadialMap::row` and `RadialMap::source` as they
  are; do not write a colour-local copy of the constants (mutant 1 would then need its own
  test).
- **The read closure.** The gather's `read(x, y, c)` counts ring misses; the three planes'
  reads stay through it, so `warped_colour_runs_the_ring_and_never_misses` still counts
  every read.
- **Pins first, measure second.** Run the tier-B tests and the sweep before the perf runs;
  time only on a quiet machine, none of your own jobs running, the load recorded.
- The `-PB` bodies have no licence: commit only the TOML of scalars and digests.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Give the colour path a one-pixel `ActiveArea` fixture when it first took a map that
   has an `m = 0` branch. The design's mutant list was built from the colour pins, and every
   pin had an area large enough that `m` is never zero, so the verify's V6 (the shortcut
   removed) stayed green on all of them and only the `RadialMap` unit tests caught it. And
   gate a cycle's own sanity sweep on rounds, not on one sweep: three untouched M11 rows
   failed the 1.10x bound from load alone and cost both cycles an investigation.

2. **Does any template, constraint, or decision need updating?**
   — `DEC-095` item 1's amendment is accepted, with an "Accepted at the SPEC-114 ship"
   section (the gather's removed error branch, the fixture gap, the measurements). No
   template change now. Signals: `single-sweep-sanity-bound-trips-on-load` is new (process
   debt, watch, N=1): a row over the single-sweep sanity bound is re-run in rounds against
   `main` before it is reported; the STAGE-041 close decides whether that goes into the
   spec template's perf AC. `token-estimate-undershoots-corpus-probing-specs` records an
   overshoot.

3. **Is there a follow-up spec I should write now before I forget?**
   — No spec now. F-1 (the one-pixel ring fixtures) and F-3 (several body and entry pairs
   per `perf-bench` run) join the existing [XS] harness-edges candidate on STAGE-041.

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — none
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
   — Before, the warped colour develop recomputed its warp's plane constants and a `hypot`
   at every output pixel (Q3 `colour_u16` about 4.0 s single-thread, 560 ms threaded); now
   it builds the radial map once per develop and the Leica colour rows run at 0.77x to
   0.82x of `main` (Q3 `colour_u16` about 3.2 s, threaded about 450 ms), every output byte
   and the peak memory unchanged.

## Follow-ups

Raised in HANDOFF-228 (build) and HANDOFF-230 (verify), numbered as the verify numbered
them. Nothing in the shipped code is open.

| id | finding | disposition |
|---|---|---|
| `F-1` | No colour-path pin has a one-pixel `ActiveArea`, so removing `RadialMap::source`'s `m = 0` shortcut (verify mutant V6) leaves every colour pin green; the `RadialMap` unit tests and the verify's probe catch it | `spec: STAGE-041 candidate line` — folded into the [XS] harness-edges line: a 1 x 1 and a one-pixel-wide ring fixture |
| `F-2` | The 1.10x single-sweep sanity bound failed from load alone: three untouched M11 rows at 1.17x to 1.20x in the build's sweep, about 1.00x in rounds at the build and the verify | `signal: single-sweep-sanity-bound-trips-on-load` — re-run a row over the bound in rounds before reporting it |
| `F-3` | `perf-bench` takes one `--body` / `--entry` pair per run; the build ran nine invocations and the verify eight for their rounds | `spec: STAGE-041 candidate line` — folded into the same [XS] harness-edges line |
