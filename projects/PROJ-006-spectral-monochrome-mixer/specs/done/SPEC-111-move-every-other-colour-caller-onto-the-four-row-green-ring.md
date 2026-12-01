---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-111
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
  decisions: [DEC-094, DEC-093, DEC-042, DEC-044, DEC-060, DEC-084, DEC-087, DEC-088, DEC-091]
  constraints: [no-panics-on-untrusted-input, oracle-must-be-shown-red]
  related_specs: [SPEC-109, SPEC-110, SPEC-107, SPEC-093, SPEC-100]

# Blocking dependencies: specs that must SHIP before this one can start.
# Distinct from references.related_specs (informational). Feeds the ready-set
# (`just ready`) and safe fan-out. Optional; [] = no blockers.
depends_on: []                     # e.g. [SPEC-002]

# Fan-out lease — who/what holds this spec now (`just claim` / `just unclaim`).
# Advisory; null = free. The hard lock for parallel agents is the worktree/branch.
claimed_by: null

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-041's <capability>". Optional; null is acceptable.
value_link: "the sensor-geometry planes, the unwarped colour develop and its threaded form peak about 121 MB lower on a 60 MP Leica frame, every output byte unchanged"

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
  tokens_estimate: 70000000       # design 22M + build 24M + verify 19M + ship 5M (S spec; repeated alternating perf rounds are built into build and verify; recent specs ran 1.2x to 1.6x over)
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 23393492
      estimated_usd: 16.60
      duration_minutes: 64
      recorded_at: 2026-11-30
      notes: "Design in a side session started by the PROJ-006 orchestrator: reading, two scratch-worktree prototypes of the ring (no repo source edited), a full perf-bench of the first, five alternating main-versus-prototype rounds of 14 rows and three of the second, the main-versus-prototype corpus sweep (651 lines a side), DEC-094, this design, HANDOFF-223 and the build prompt. A FLOOR measured just before the commit over transcript 171b8423-aa78-4f46-82ea-0f062b80176b.jsonl (88 unique message.ids, all claude-opus-5-5, no subagents): input 178 + cache-creation 280,221 (all 1-hour) + cache-read 19,727,276 + output 79,264, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The PR and CI watch that follow are not counted; the ship re-sums the whole transcript. RE-SUMMED AT THE SHIP over the whole transcript (98 unique message.ids, all claude-opus-5-5, no subagents): input 198 + cache-creation 290,879 (all 1-hour) + cache-read 23,014,930 + output 87,485 = 23,393,492, 16.60 USD, same pricing; duration is the transcript first-to-last timestamp. Counted here, so the STAGE-041 orchestration cost must not count this transcript again."
    - cycle: build
      handoff: HANDOFF-223
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 26648736
      estimated_usd: 17.92
      duration_minutes: 76
      recorded_at: 2026-11-30
      notes: "FLOOR measured live before the PR over transcript c3eac9a9-bf0d-423e-b2eb-9a6de79d2bd8.jsonl (110 unique message.ids, all claude-opus-5-5, no subagents): input 220 + cache-creation 234,984 (all 1-hour) + cache-read 23,059,509 + output 82,597, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The PR and CI watch are not counted; the ship re-sums. RE-SUMMED AT THE SHIP over the whole transcript (121 unique message.ids, all claude-opus-5-5, no subagents): input 244 + cache-creation 247,279 (all 1-hour) + cache-read 26,309,419 + output 91,794 = 26,648,736, 17.92 USD, same pricing; duration is the transcript first-to-last timestamp (the floor's 85 minutes was measured differently)."
    - cycle: verify
      handoff: HANDOFF-224
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 19839491
      estimated_usd: 13.38
      duration_minutes: 129
      recorded_at: 2026-11-30
      notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the handback commit over transcript 6612bbef-1c86-4c14-a3cb-a999087e3aab.jsonl (84 unique message.ids, all claude-opus-5-5, no subagents): input 170 + cache-creation 210,873 (all 1-hour) + cache-read 16,612,845 + output 49,918, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript first-to-last timestamp at measurement. The commit, PR and CI wait come after. RE-SUMMED AT THE SHIP over the whole transcript (95 unique message.ids, all claude-opus-5-5, no subagents): input 192 + cache-creation 218,476 (all 1-hour) + cache-read 19,564,531 + output 56,292 = 19,839,491, 13.38 USD, same pricing."
    - cycle: ship
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 4179016
      estimated_usd: 3.60
      duration_minutes: 35
      recorded_at: 2026-11-30
      notes: "Ship in a side session started by the PROJ-006 orchestrator: re-summing the three earlier transcripts, DEC-094 accepted with its four amendment lines, the perf files, the two signal notes, the reflection, the STAGE-041 backlog and the brief, archive, brag. A FLOOR, measured from transcript cf7879e1-ce29-4f17-958e-33246958dc41.jsonl (30 unique message.ids, all claude-opus-5-5, no subagents) before the archive, the commit, the PR and the CI watch: input 60 + cache-creation 114,004 (all 1-hour) + cache-read 4,047,341 + output 17,611, same pricing. Duration is approximate wall time; the transcript's own timestamps cover only its last few minutes."
  totals:
    tokens_total: 74060735
    estimated_usd: 51.50
    session_count: 4
shipped_at: 2026-11-30
---

# SPEC-111: Move every other colour caller onto the four-row green ring

## Context

STAGE-041 (PROJ-006) makes the colour, warp and mixer paths cheaper without changing a
single output. This is SPEC-109's FU-1. SPEC-109 (`DEC-093`) gave the fused colour kernel
(`DEC-042`) a green-storage type parameter, `GreenRows`, with two forms: `GreenPlane`
(row `y` at `y·w`) and `GreenRing` (row `y` at `(y & 3)·w`). Only the warped colour develop
uses the ring. Every other caller still keeps a `w·h` green plane, or a band's green rows,
for the whole traversal.

### Which callers still hold the green plane (`origin/main` `5be4531`)

The kernel picks its storage in three places:
- `develop_color_fused_in` (`src/demosaic.rs:947`, `GreenPlane` at `:960`), the whole-plane
  traversal;
- `develop_rows_banded_in` (`src/demosaic.rs:652`, `GreenPlane` at `:663`), the band
  traversal over caller work;
- `develop_rows_banded` (`src/demosaic.rs:584`), which allocates `band_work_len(w, h, rows)`
  (`:598`, `:605`: the band's rows plus `BAND_HALO = 3` each side, even top, plus the
  `RING = 8`-row cache).

The callers, and what each holds today:

1. **Whole plane, `w·h` samples** (a `vec![0u16; expected_src]` beside the traversal):
   - `develop_color_with` (`src/color.rs:632`, allocation `:648`). This is the unwarped
     colour develop, `develop_color_into` and `develop_color_f32_into` (`:467`, `:574`),
     on any body without a mandatory warp: the M11 and the Pixel among the held files. It
     is also the sensor-geometry planes and the mono mix plane without a CA step, through
     `srgb_linear_plane` (`:1592`, `:1612`): the M11 and Pixel `srgb_plane_*` and
     `mix_plane` rows.
   - `srgb_linear_plane_shifted` (`src/color.rs:1642`, allocation `:1655`): the same three
     planes with the CA step (`DEC-087` item 4). These are the Q2, Q3 and SL3
     `srgb_plane_*` and `mix_plane` rows.
2. **A band's green rows, allocated per call** (`develop_rows_banded`):
   - the `_rows_` forms without the CA step (`srgb_linear_plane_rows_with`,
     `src/color.rs:2815`, call `:2832`) and with it (`srgb_linear_plane_rows_shifted`,
     `:1682`, call `:1714`, developing `H` more rows each side): `srgb_linear_plane_rows_into`,
     `srgb_linear_plane_rows_f32_into` and `mono_mix_plane_rows_into`. A strip of `r` rows
     holds `(r + 2H + 7 + 8)·w` samples (even top, `BAND_HALO`, the ring). A whole-height
     call holds about the plane.
   - the threaded unwarped colour develop's bands (`develop_color_bands_with`,
     `src/color.rs:3127`, call `:3163`): `develop_color_into_threaded` and its `f32` form at
     any `threads`. The bands run at once, so together they hold about the plane plus
     `7·w` rows per band edge.
   - `demosaic_into_threaded` (`src/demosaic.rs:479`, call `:509`): the same per band. It
     is not in the harness, but it is the same traversal and moves with it.
3. **A strip's green rows in the caller's scratch** (`develop_rows_banded_in`):
   - the developed mix's strips (`mix_strips_with`, `src/color.rs:1449`, call `:1465`;
     `mix_strips_shifted`, `:1406`, call `:1439`). The strip work is
     `T_H = w·(min(h, S + 2H + 7) + 8)` with `S = 512`
     (`mix_strip_work_len`, `src/demosaic.rs:633`; `DEC-084` item 6 as amended by `DEC-088`
     item 4). It is part of `scratch_len` (`src/develop.rs:1794`, `:1816`): `T_H + R`
     without an applied warp, `A + max(A, T_H + R)` with one. `scratch_len` is an
     exact-length contract (`src/develop.rs:2057`, `DEC-060` §2).

### What each costs today, and what the ring saves

The green plane is `2·w·h` bytes: the `mix_plane` row's `dst_bytes` in
`reports/perf/spec-110-verify.toml`. That is Q2 94.9 MB, Q3 121.0 MB, SL3 121.0 MB,
M11 120.8 MB and Pixel 22.7 MB. The ring is `4·w` samples (Q3 76 KB).

The design prototype (Probe, below) measured each harness row's peak RSS. It is the median
of 5 alternating rounds for the rows the rounds cover, otherwise one full sweep. Baseline
peak, then today's (`spec-110-verify.toml`), then the prototype's:

- **Q3:** `srgb_plane_u16` 700 to 700 to 579 MB (−121); `srgb_plane_f32` 1,063 to 1,063 to
  942 (−121); `mix_plane` 458 to 458 to 337 (−121). `colour_*` and threaded: no change
  (warped, already on the ring). `developed_mix` and its scratch form: no change
  (`A ≥ T + R`, so the scratch stays `2A`).
- **SL3:** `srgb_plane_u16` 688 to 567 (−121), `srgb_plane_f32` 1,051 to 930 (−121),
  `mix_plane` 446 to 325 (−121). The others do not change.
- **Q2:** `srgb_plane_u16` 567 to 472 (−95), `srgb_plane_f32` 851 to 757 (−95),
  `mix_plane` 377 to 282 (−95). The others do not change.
- **M11:** `colour_u16` 710 to 589 (−121), `colour_f32` 1,071 to 951 (−121),
  `colour_u16_threaded` 712 to 592 (−120), `colour_f32_threaded` 1,074 to 953 (−120),
  `srgb_plane_u16` 710 to 590 (−121), `srgb_plane_f32` 1,073 to 952 (−121), `mix_plane` 469
  to 348 (−121), `developed_mix` 357 to 348 (−10), `developed_mix_scratch` 357 to 348 (−10;
  scratch 10.1 MB to 0.23 MB).
- **Pixel 7 Pro:** `colour_u16` 129 to 106 (−23), `colour_f32` 196 to 174 (−23), both
  threaded forms −23, `srgb_plane_u16` 129 to 107 (−23), `srgb_plane_f32` 198 to 175 (−23),
  `mix_plane` 84 to 61 (−23). `developed_mix`: no change (warp applied, `2A`).
- **Q2 Monochrom:** no colour entry; no change.

The brief's estimate, about 121 MB off the M11's `colour_*` and `srgb_plane_*` rows and the
warped bodies' `srgb_plane_*` rows, holds exactly. It also holds for `mix_plane` on every
body, for the threaded M11 rows, and, scaled by the plane, for the Pixel and Q2.

Not in the harness:
- **The `_rows_` forms** (onyx's viewport tiles through them). A strip of `r` rows drops from
  `(r + 2H + 15)·w` samples of green and ring to a fixed `12·w`. A 256-row Q3 strip with
  `H = 0` goes from 5.2 MB to 0.23 MB; a whole-height call, from 121 MB to 0.23 MB.
- **`demosaic_into_threaded`:** the bands' summed green rows, about `2·w·h` bytes, become
  `T·12·w` samples.

### Interaction with the CA step

The green ring sits upstream of the CA step and does not touch it. The kernel finalises
green row `y + 1` before it emits row `y`, and hands each pixel's `(r, g, b)` to `emit` by
value. `CaDelay` (`src/color.rs`, `DEC-087` item 4) keeps those triples in its own
`2H + 2`-row ring and resamples red and blue from it; it never reads the green store. So
the CA halo `H`, the rows a band or strip develops (`s − H .. e + H`, then `BAND_HALO` for
the traversal) and the delay ring are unchanged. The warped colour band (`DEC-093`) already
runs exactly this pairing, the green ring inside the traversal and `CaDelay` after it, and
SPEC-109's verify swept it at T = 1 to 64.

### The `_rows_` forms and the threaded unwarped colour forms

Both keep their row ranges, band edges and halos. The band extent (`band_extent`,
`src/demosaic.rs:612`: rows `s0 − 3` rounded down to even, to `s1 + 3`) and the `keep` filter
(`:734`, `:744`) are untouched. Only the green index changes, from `(y − lo)·w` to
`((y − lo) & 3)·w`. SPEC-109 AC2 (`green_ring_traversal_equals_the_plane`,
`src/demosaic.rs:2274`) already shows the ring band traversal emits the plane's
`(pixel, r, g, b)` sequence for every Bayer phase, odd and even tops, edge bands, one-row
bands and the whole plane, on planes of 1 to 19 rows. So:
- a `_rows_` call over any range emits the same values as today, and tilings still equal
  the whole plane (`DEC-087` item 4, `DEC-044`);
- the threaded colour forms' bands are `run_row_bands`' (`DEC-044`), unchanged, and each
  band's pixels are a pure function of its rows. So the output is invariant in `threads`,
  as today.

### Time, probed

The ring changes no arithmetic, but it changes how green is indexed. Per interior pixel the
kernel reads up to nine green samples, each as `G::row_base(row, w) + col` and a bounds check
(`cache_rgb_interior`, `src/demosaic.rs:1280`, `g_at` at `:1294`), plus one more for the
emitted `g` (`:1173`). With the plane, `(y ± 1)·w` is a fixed offset from `y·w`. With the
ring, each `(row & 3)·w` is its own computation.

The design measured two shapes against `main` in the same session. Each was a scratch
worktree with its own `target/`, so the code in this branch was not touched. Same machine
as the baseline: Mac16,8, M4 Pro, release. Load 2 to 6 from Safari, WindowServer and
`AdaL`; none of the design's own jobs ran while it timed.

- **The plain ring.** The prototype changes only the four places that choose the storage
  (`spec-111-design-prototype.diff.txt`, part 1). Its full `just perf-bench` at the defaults
  (547 s, 2026-11-30) **exited 0 against the baseline: every digest equal**. That sweep's
  times sat 0 to 4 % above `spec-110-verify.toml` on every row, the untouched `unpack` and
  `develop` rows included, so a sweep against yesterday's file cannot judge 2 %.
- **The plain ring, judged on alternating runs.** Five rounds. Each round runs `main` and
  the prototype one after the other, alternating which goes first. Each binary runs one
  `perf-bench` child per row (one warm-up, best of 5). The statistic is the **median of the
  five per-child best times**, branch over `main`, with the range in brackets
  (`spec-111-design-rounds-output.txt`):
  - Q3 `srgb_plane_u16` 1,847 to 1,850 ms, **1.001** [main 1,846 to 1,895; ring 1,847 to
    1,875]; `srgb_plane_f32` 1,747 to 1,775 ms, **1.016**; `mix_plane` 1,829 to 1,840 ms,
    **1.006**; `developed_mix` **1.003**, its scratch form **1.004**.
  - M11 `colour_u16` 1,018 to 1,010 ms, **0.992**; `colour_u16_threaded` **0.990**;
    `mix_plane` 988 to 1,001 ms, **1.013**; `developed_mix` **1.009**, scratch form
    **1.008**.
  - Pixel `mix_plane` **1.010**, `colour_u16` **1.013**, `colour_u16_threaded` **1.002**.
  - Q2 `mix_plane` **1.007**.

  Within a binary, the five children spread by 0.2 to 3 %: one slow child in five, the
  signal's slow mode, at most. The median removes it.
- **The hoisted form.** The interior took the three green row slices once per row, and the
  emitted `g` read the middle slice (`spec-111-design-prototype.diff.txt`, part 2). Three
  alternating rounds, same statistic:
  - Q3 `srgb_plane_u16` **0.994**, `srgb_plane_f32` **0.995**, `mix_plane` **0.986**;
  - M11 `colour_u16` **1.016**, `mix_plane` **1.028**, `colour_u16_threaded` **0.989**;
  - Pixel `colour_u16` **1.020**, `mix_plane` **1.016**.

  It helps the bodies with the CA step and costs the unwarped ones. The spreads were 0.1 to
  0.3 %, so both effects are real and both are codegen. Every digest was still equal (the
  rounds ran with the baseline's digest gate).

**Conclusion.** The ring costs between −1 % and +1.6 % in the plain form, and −1.4 % to
+2.8 % in the hoisted one, depending on the body. Neither form costs time in a way that
matters against 121 MB. The design takes **the plain ring**: the smaller change, and
the best worst case. It pre-registers a ceiling that both forms' measured worst cases sit
under, with a margin about five times the per-row spread of the medians. The build may
try the hoist or another indexing only if it stays under the same ceiling on the same
statistic. The threaded forms do not move (their bands already held only a band's
rows).

**The corpus sweep, probed.** The sweep binary (Inputs), `main` against the plain ring: 16 DNGs under the corpus, 651 lines a side (619 output lines: 373 digests and 248 identical refusals, plus 32 `SCRATCHLEN` lines), 494 s each, run side by side. Every output line identical. The 18 `SCRATCHLEN` lines that differ are the 9 files without an applied warp, under both framings, each smaller (the M11 5,025,472 to 114,432 samples; the 5D Mark III 3,119,840 to 71,040). The binary is AC4's.

## Goal

Every colour caller keeps its finalised green in the four-row ring, so none holds a `w·h`
green plane or a band's green rows. Every output byte is unchanged. The sensor-geometry
planes, the unwarped colour develop and the threaded unwarped colour develop each peak about
`2·w·h` bytes lower (121 MB on a 60 MP Leica), and their time is unchanged within a
pre-registered ceiling.

## Inputs

- **Files to read:**
  - `decisions/DEC-094-every-colour-caller-keeps-its-finalised-green-in-the-four-row-ring.md`
    (proposed by this design): the rule this spec builds.
  - `decisions/DEC-093-*.md`: the ring, the type parameter, why four rows.
  - `decisions/DEC-042-*.md` (the fused kernel), `DEC-044` (bands), `DEC-060` §2 (exact
    scratch), `DEC-084` item 6 and `DEC-088` item 4 (the developed mix's scratch formula,
    which this spec amends), `DEC-087` item 4 (the CA delay ring, untouched), `DEC-091`
    (measurement).
  - `guidance/signals.yaml` `single-perf-sweep-cannot-judge-a-thin-time-ceiling` (why the
    time ceiling is judged on repeated runs).
  - The probe, in the notes folder
    `~/Library/Application Support/Claude/side-session-notes/local_b96e1f4e-3647-4291-8ea1-c0380156642b/`:
    `spec-111-design-findings.md`, `spec-111-design-prototype.diff.txt` (the two prototypes
    as diffs against `main` `5be4531`; not lint-clean), `spec-111-design-sweep.rs.txt` (the
    corpus sweep binary), `spec-111-design-rounds.sh.txt` (the alternating rounds) and
    `spec-111-design-rounds-output.txt`.
- **Related code paths** (cited from `origin/main` at `5be4531`):
  - `src/demosaic.rs`: `develop_rows_banded` `:584`, `band_work_len` `:605`,
    `band_extent` `:612`, `MIX_STRIP_LOCAL_ROWS` `:620`, `MIX_STRIP_ROWS` `:625`,
    `mix_strip_work_len` `:633`, `develop_rows_banded_in` `:652`, `band_ring_work_len`
    `:669`, `develop_rows_banded_ring_in` `:679`, `develop_rows_banded_green_in` `:696`,
    `develop_color_fused` `:914`, `RING` `:941`, `develop_color_fused_in` `:947`,
    `GreenRows` `:973`, `GreenPlane` `:984`, `GREEN_RING_ROWS` `:1005`, `GreenRing`
    `:1011` (`rows` `:1026`), `develop_color_fused_green_in` `:1032`,
    `cache_rgb_interior` `:1280`, `green_plane_sample` `:1379`; the test
    `green_ring_traversal_equals_the_plane` `:2274`.
  - `src/color.rs`: `develop_color_with` `:632`; `srgb_linear_plane` `:1592`;
    `srgb_linear_plane_shifted` `:1642`; `srgb_linear_plane_rows_shifted` `:1682`;
    `srgb_linear_plane_rows_with` `:2815`; `develop_color_bands_with` `:3127`;
    `mix_strips_shifted` `:1406`, `mix_strips_with` `:1449`; the warped band
    `stream_ring_band` `:2218` (unchanged).
  - `src/develop.rs`: `mix_strip_and_ring` `:1794`, `mix_needed_scratch` `:1816`, the
    exact-length check `:2057`, the unit test `ac9_scratch_len_under_the_mix_is_the_strip_formula`
    `:2881`.
  - `tests/support/developed_mix.rs:62` (`STRIP_ROWS`, `RING_ROWS`, `strip_t`,
    `warp_scratch`), `tests/developed_mix.rs:473` (the CA strip formula),
    `tests/colour_ring_alloc.rs:133` (SPEC-109's allocation guard),
    `tests/develop_scratch_alloc.rs` (the scratch form allocates nothing).
  - `src/lib.rs:204` `DEVELOP_VERSION = "8"`; `src/color.rs:1002` `MONO_MIX_VERSION = "1"`.

## Outputs

- **Files modified:**
  - `src/demosaic.rs`: the three storage choices become `GreenRing`.
    - `develop_color_fused` allocates one `(RING + GREEN_RING_ROWS)·w` work buffer and loses
      its `green` argument.
    - `develop_rows_banded` allocates `band_ring_work_len(w)`.
    - `develop_rows_banded_in` is the ring form (`develop_rows_banded_ring_in` folds into it,
      or stays as its alias; the build's choice).
    - `GreenRing::rows(h)` returns `min(h, GREEN_RING_ROWS)` (`DEC-094` item 3).
    - `mix_strip_work_len(w, h, halo)` returns `w·(min(h, 4) + RING)` and no longer reads
      `halo` (keep or drop the parameter).
    - `GreenPlane`, `band_work_len` and `MIX_STRIP_LOCAL_ROWS` become `#[cfg(test)]` (the
      oracle forms), or go if no test needs them.
  - `src/color.rs`: `develop_color_with` and `srgb_linear_plane_shifted` stop allocating the
    plane. Doc comments that say "the `w·h` green plane" move (the list is below).
  - `src/develop.rs`: `mix_strip_and_ring` and the doc on `mix_needed_scratch` take the new
    `T`; the unit test's literals move (below).
  - `tests/support/developed_mix.rs`, `tests/developed_mix.rs:473`: the formula helpers
    move to `T = w·(min(h, 4) + 8)`.
  - `tests/colour_ring_alloc.rs`: extended (AC7).
  - `CHANGELOG.md` `[Unreleased]`: a "Changed" entry. The colour, sensor-geometry and mix
    entries no longer hold a full-size green plane (about 121 MB less on a 60 MP frame).
    `scratch_len` with `mono_mix` now returns a smaller number on a file without an
    applied warp, so a caller should size the scratch with `scratch_len` rather than keep an
    old value.
  - `decisions/DEC-094-*.md`: status to `accepted` at ship. At ship, amendment lines go
    into `DEC-093`, `DEC-042`, `DEC-084` item 6 and `DEC-088` item 4.
- **Files created:** `reports/perf/spec-111.toml`, the build's full `just perf-bench` sweep
  at the defaults (scalars and digests only, `DEC-091` item 6).
- **No new public items, flags, options or dependencies. No `unsafe`. No output change.**
  `scratch_len`'s value changes for the developed mix (AC6); its signature does not.

## Acceptance Criteria

Every threshold is pre-registered here. A number outside its bound is reported in the
handback with its cause, never fixed by widening the bound.

- [ ] **AC1, the whole-plane traversal against the plane (tier A, CI).** A crate unit test
      runs `develop_color_fused` (the ring) and the plane-indexed traversal (the
      `#[cfg(test)]` oracle) over the same fixtures as `green_ring_traversal_equals_the_plane`
      (four phases, three origins, heights 1, 2, 3, 4, 5, 6, 12 and 19, width 13), and over a
      65 × 7 plane whose interior is wider than a cache line of green. The emitted
      `(pixel, r, g, b)` sequences are equal.
- [ ] **AC2, the band traversal still equals the plane (tier A, CI).**
      `green_ring_traversal_equals_the_plane` passes with the band form now being the ring
      form and the oracle the `#[cfg(test)]` plane form. A three-slot ring
      (`GREEN_RING_MASK = 2`, `rows = 3`) fails it and AC1; a ring that reads the emitted
      `g` after the frontier moves fails AC1.
- [ ] **AC3, bit-identical on every pinned digest (tier A in CI, tier B locally).** Every
      existing pin passes unchanged. That covers the colour, sensor-geometry, mix and
      developed pins in `tests/leica_colour.rs`, `tests/colour_warp.rs`,
      `tests/plane_warp.rs`, `tests/developed_mix.rs`, `tests/threaded.rs`, the corpus
      tests, and SPEC-109's ring fixtures. `just test` runs with the corpus.
- [ ] **AC4, the corpus sweep is unchanged (local).** The design's sweep binary
      (`spec-111-design-sweep.rs.txt`), main against the branch, over every DNG under the
      corpus. It covers the three whole planes; the three `_rows_` forms at strips of 1
      (files under 30 MP), 37 and 1,024 rows and a seeded irregular tiling; `colour_u16`
      and `colour_f32`; both threaded forms at T = 1, 2, 3, 5, 8, 13 and 64;
      `demosaic_into` and `demosaic_into_threaded` at T = 2, 3, 8 and 64; and the developed
      mix and its scratch form under both framings. Every digest line is identical. The
      `SCRATCHLEN` lines differ only where AC6 says. And `just perf-bench` at the defaults
      exits 0 against the baseline (every digest).
- [ ] **AC5, versions and errors.** `DEVELOP_VERSION` is `"8"` and `MONO_MIX_VERSION`
      `"1"`. Every refusal test passes unchanged: the errors, their order, and nothing
      written before them.
- [ ] **AC6, the developed mix's scratch.** `scratch_len` with `mono_mix` is
      `T + R` without an applied warp and `A + max(A, T + R)` with one, where
      `T = w·(min(h, 4) + 8)` and `R = 3·(2H + 2)·w` (0 without the CA step).
      `ac9_scratch_len_under_the_mix_is_the_strip_formula` pins the new literals. A new
      test, `scratch_len_never_grows`, checks the new value against the old formula, kept
      in the test as the reference. Over widths 1 to 9 and 4,000, heights 1 to 9 and 600 to
      1,200, with and without a warp, `H` in 0 to 3, the new value is never larger. It is
      strictly smaller whenever `h ≥ 5` and no warp applies. `develop_with_scratch_into`
      still allocates nothing and `develop_with_into` exactly once
      (`tests/develop_scratch_alloc.rs` unchanged).
- [ ] **AC7, no allocation scales with the plane (tier A, CI).** `tests/colour_ring_alloc.rs`
      gains a second `#[test]` body in the same binary (or a second binary; the counting is
      process-wide). It runs these entries on the fixture at heights 256 and 1,024 (width
      64), plain and with the CA warp:
      - `develop_color_into` and `develop_color_f32_into`, and both threaded forms at T = 4;
      - `srgb_linear_plane_into`, `srgb_linear_plane_f32_into` and `mono_mix_plane_into`;
      - the three `_rows_` forms over the whole height and over rows 100 to 164;
      - `demosaic_into_threaded` at T = 4.

      For each entry, the largest single allocation is the same at both heights, and below
      `w·64·2` bytes (64 rows of green). On `main` the whole-plane and whole-height entries
      allocate `w·h` and fail both checks. The existing SPEC-109 test stays as it is.
- [ ] **AC8, peak memory (local, `just perf-bench`).** Pre-registered as each row's peak RSS
      over its baseline row of `reports/perf/stage-041-baseline.toml`, in the build's full
      sweep:
      - `srgb_plane_u16` ≤ **0.86×** on the Q2, Q3, SL3, M11 and Pixel (probe 0.82× to
        0.83×);
      - `srgb_plane_f32` ≤ **0.91×** on the same five (probe 0.88× to 0.89×);
      - `mix_plane` ≤ **0.78×** on the same five (probe 0.73× to 0.75×);
      - `colour_u16` and `colour_u16_threaded` ≤ **0.86×** on the M11 and Pixel (probe
        0.82× to 0.83×);
      - `colour_f32` and `colour_f32_threaded` ≤ **0.91×** on the M11 and Pixel (probe
        0.88× to 0.89×);
      - `developed_mix` and `developed_mix_scratch` on the M11 ≤ **0.985×** (probe 0.972×,
        about 10 MB);
      - every other row ≤ **1.02×** its SPEC-110 verify row (`spec-110-verify.toml`).

      Peak RSS repeats to within about 1 MB, so one sweep judges these.
- [ ] **AC9, time (local, repeated runs).** Pre-registered under the signal
      `single-perf-sweep-cannot-judge-a-thin-time-ceiling`. Not one sweep: alternating
      rounds of `main` and the branch, built in two scratch worktrees from the same
      `origin/main` commit and the build head. At least **five** rounds. In each round,
      each binary runs one `perf-bench` child per row (`--body`, `--entry`, the default
      best of 5), and the binary that goes first alternates. The statistic per row is the
      **median of the five per-child best times on the branch over the median of `main`'s**.
      The ceiling is **1.04×** on each of these rows:
      - Q3 `srgb_plane_u16`, `srgb_plane_f32`, `mix_plane`, `developed_mix`,
        `developed_mix_scratch`;
      - M11 `colour_u16`, `colour_u16_threaded`, `mix_plane`, `developed_mix`,
        `developed_mix_scratch`;
      - Pixel `colour_u16`, `colour_u16_threaded`, `mix_plane`;
      - Q2 `mix_plane`.

      These cover every changed caller on a body with the CA step, an unwarped body and a
      small body. The design measured 0.990 to 1.016 (Time, probed). A row over 1.04× is
      re-run for five more rounds before it is reported, and both sets are reported. The
      handback lists every row's median ratio and range, and the load during the rounds.
      In the build's single full sweep, no row may be above **1.10×** its
      `spec-110-verify.toml` row; that is a sanity bound, not the ceiling.
- [ ] **AC10, the gates.** `just test` (with the corpus), `just lint-ci`, `just fmt-check`,
      `just doc-check`, `just lint-no-allow`, `just wasm-check`, `just validate`,
      `just cost-audit`. The `demosaic` fuzz target (it runs the colour, sensor-geometry, row-band,
      mix and developed-mix entries; command in `fuzz/fuzz_targets/demosaic.rs:25`) runs for
      at least 10 minutes with no crash.

## Failing Tests

Written during design; the build makes them pass. On `main`, AC1's test cannot compile
(`develop_color_fused` still takes `green`). AC6's new literals and `scratch_len_never_grows`
fail on `main`'s formula. AC7 fails on `main`: the whole-plane entries' largest allocation is
the plane, and it grows with the height.

- **`src/demosaic.rs`, `#[cfg(test)] mod tests`:**
  - `"whole_plane_ring_traversal_equals_the_plane"` (AC1): the fixtures above. It compares
    the ring `develop_color_fused` with the `#[cfg(test)]` plane traversal (today's
    `develop_color_fused_in` over `GreenPlane`) by their emitted sequences.
  - `"green_ring_traversal_equals_the_plane"` (AC2): unchanged in what it asserts. Its
    plane side calls the `#[cfg(test)]` plane band form.
  - `"green_ring_rows_never_exceed_the_height"`: `GreenRing::rows(h)` is `min(h, 4)` for
    `h` in 0 to 9. A one-, two- and three-row plane develops with `min(h, 4)` rows of green
    work and equals the plane.
- **`src/develop.rs`, `mod tests`:**
  - `ac9_scratch_len_under_the_mix_is_the_strip_formula` (moved, AC6):
    - tall 20 × 1100, no warp: `20·(4 + 8) = 240` (was 10,540);
    - small 8 × 8 with a warp: `64 + max(64, 8·12 = 96) = 160` (was 192);
    - tall with a warp: `19,728 + max(19,728, 240) = 39,456` (unchanged);
    - at `warp_alpha` 0: 240 (was 10,540);
    - a 20 × 3 plane, no warp: `20·(3 + 8) = 220` (new: the `min(h, 4)` clause).
  - `"scratch_len_never_grows"` (AC6): the sweep above. The old formula,
    `w·(min(h, 512 + 2H + 7) + 8) + R`, is written in the test as the reference.
- **`tests/colour_ring_alloc.rs`** (AC7): `"no_colour_entry_allocates_by_the_plane_height"`.
- **`tests/developed_mix.rs`, `tests/support/developed_mix.rs`:** the helpers that encode
  `DEC-084` item 6 move to the new `T` (moved assertions, below).

**Rule-clause map (`DEC-094`).**

| clause | test | path that must reach it |
|---|---|---|
| item 1, whole plane on the ring | `whole_plane_ring_traversal_equals_the_plane`; AC3's pins; AC4; AC7 | `develop_color_with` (M11, Pixel, tier-A plain fixtures) and `srgb_linear_plane_shifted` (CA fixtures, Q2/Q3/SL3) |
| item 2, band on the ring | `green_ring_traversal_equals_the_plane`; AC4's rows tilings and threaded lines; AC7 | `_rows_` forms with and without CA; `develop_color_bands_with`; `demosaic_into_threaded`; the mix strips |
| item 3, `min(h, 4)` rows | `green_ring_rows_never_exceed_the_height`; AC6's 20 × 3 literal | planes of 1 to 3 rows, and the mix's `T` |
| item 4, the mix's `T` | `ac9_…` literals; `scratch_len_never_grows`; `develop_scratch_alloc` | `mix_strip_and_ring`, both framings (AC4) |
| item 5, plane as oracle | AC1, AC2 compile and compare against it | `#[cfg(test)]` only |

**Distinguishing fixtures for the pre-registered mutants.** The build shows each red with a
temporary patch, in a scratch copy or reverted in the same command, and names the failing
test.
1. A three-slot ring (`rows = 3`, mask `y % 3` or `& 2`): AC1 and AC2. Red/blue of row `y`
   reads green `y + 1`, written into `y − 2`'s slot, which `y − 1`'s reads of `y − 2`
   still need on the next row.
2. `GreenRing::rows` returning 4 for every `h` (dropping `min`): `green_ring_rows_never_exceed_the_height`,
   and AC6's 20 × 3 literal (240 instead of 220).
3. `mix_strip_work_len` keeping `min(h, S + 2H + 7)`: AC6's literals and `scratch_len_never_grows`
   (equal, not smaller, at `h ≥ 5`).
4. The emitted `g` read from row `y − 1`'s slot (`G::row_base(y − 1, w)`): AC1 and AC2.
5. `develop_rows_banded` still allocating `band_work_len`: AC7 (largest allocation grows with
   the height on the whole-height `_rows_` call).

**Moved assertions and text (pre-approved).**
- `src/develop.rs:2881` `ac9_scratch_len_under_the_mix_is_the_strip_formula`: its doc and
  three literals as above, plus one new literal.
- `tests/support/developed_mix.rs:61-75`: `STRIP_ROWS`, `strip_t` and `warp_scratch` encode
  `T = w·(min(h, S + 7) + RING)`. `strip_t` becomes `w·(min(h, 4) + RING)`. `STRIP_ROWS`
  stays if a test still names the strip height (`tests/developed_mix.rs:354`, the strips
  are unchanged).
- `tests/developed_mix.rs:473`: the CA strip formula `min(h, S + 2H + 7)` becomes
  `min(h, 4)`.
- The relational assertions at `tests/developed_mix.rs:269`, `:351`, `:406`, `:417` and
  `:427`, and `tests/leica_colour.rs:916` ("`scratch_len` is 2A"), hold as written. The
  build confirms them. `:406` (a warp needs more scratch than none) holds because
  `A + max(A, T + R) > T + R`.
- Doc comments that describe the plane: `develop_color_fused` (`src/demosaic.rs:860-913`,
  "only the `w·h` green plane", "a short `green` plane"); `GreenRows`, `GreenPlane` and
  `GreenRing` (`:965-1029`: "every caller's", "the warped colour develop's");
  `develop_rows_banded` and `band_work_len` (`:595-604`); `MIX_STRIP_ROWS` and
  `mix_strip_work_len` (`:620-632`); `develop_color_f32_into` (`src/color.rs`, "The only
  internal scratch is the `width·height` green plane"); `develop_color_with` (`:647`); and
  `check_plane_buffers`' and `check_color_buffers`' "the green-plane size".

**Claims about existing code** are cited from `origin/main` `5be4531` above.

## Non-Goals

- Any output change, a `DEVELOP_VERSION` or `MONO_MIX_VERSION` bump, a new `Error`.
- Dropping the developed mix's strips (`DEC-094` option D). With a four-row ring the strips
  no longer bound green memory, so one pass would save their halo re-development (a time
  win of a few percent). It belongs to the developed-mix-cost candidate line.
- Threaded sensor-geometry entries (a candidate line, only if onyx asks).
- Changing the warped colour develop (`DEC-093`), the CA step, `H` or `ca_ring_len`.
- Changing the harness (the slow-mode-child line is its own candidate).
- `unsafe`, SIMD, new dependencies, a CI time gate.

## Notes for the Implementer

- **Write the two oracles first, on `main`.** Copy today's `develop_color_fused_in` over
  `GreenPlane` and today's `band_work_len` band form into `#[cfg(test)]` items before you
  switch anything. Then AC1 and AC2 compare the new code against today's.
- **Keep the kernel's green indexing as it is.** Change only where the storage is chosen:
  `G = GreenRing` in the whole-plane and band traversals, and the work sizes. The design's
  hoisted form (three row slices per row) was faster on the CA bodies and slower on the
  unwarped ones (Time, probed). Try it, or any other indexing, only if AC9 holds for it
  on the same statistic.
- **`GreenRing::rows(h) = min(h, 4)`** keeps the developed mix's scratch from growing on a
  plane under four rows. The warped band's `band_ring_work_len(w)` stays `12·w`; the
  traversal takes `work.get_mut(..needed)`, so a longer buffer is fine there.
- **Pins first, measure second.** Run the tier-B tests and the main-versus-branch sweep
  before the perf runs.
- **Time only on a quiet machine,** with none of your own jobs running, and record the load.
  Alternate main and branch binaries (two scratch worktrees, each with its own
  `target/`). The design's `spec-111-design-rounds.sh.txt` does this.
- The `-PB` bodies have no licence. Commit only the TOML of scalars and digests.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Tie every pair of numbers the decision says must agree to a test that runs the
   consequence, not one that asserts the number. `DEC-094` item 3 caps the ring at
   `min(h, 4)` rows and item 4 sizes the mix's scratch with the same `min(h, 4)`, but the
   scratch formula reads the constant, so the build's mutant 2 (the cap removed) was red
   only on a row-count assertion. The verify closed it with
   `verify_the_mix_on_planes_under_four_rows`, which runs the developed mix on 1 to 6-row
   planes on exactly `scratch_len`. A design that names such a pair should name that test.
   Also count the corpus sweep's expected differences from the sweep, not by hand: the
   design said 18 `SCRATCHLEN` lines (9 files), the build and verify found 16 (8).

2. **Does any template, constraint, or decision need updating?**
   — `DEC-094` is accepted with the maintainer's choice that `scratch_len` shrinks (the
   developed mix is unreleased; `CHANGELOG.md` has the "Changed" entry) and the verify's
   test tying the ring's cap to the scratch. Its amendment lines are written into
   `DEC-093`, `DEC-042`, `DEC-084` item 6 and `DEC-088` item 4. No template change.
   Signal `single-perf-sweep-cannot-judge-a-thin-time-ceiling` records that its fix (1),
   time judged on five alternating rounds, worked here: it judged a 1.04× ceiling cleanly
   and told the M11 `mix_plane`'s real 2 % from noise (stays N=1). Signal
   `token-estimate-undershoots-corpus-probing-specs` takes this spec as a landing within
   about a tenth of a four-cycle estimate that priced the rounds and mutants.

3. **Is there a follow-up spec I should write now before I forget?**
   — No spec now. The developed-mix-cost line on STAGE-041's backlog gains two notes: the
   M11 `mix_plane` pays a real cost of about 2 % for the ring (reproduced at design, build
   and verify, with non-overlapping ranges at the verify), and this design's option D,
   dropping the mix's strips now that the ring bounds green, could save their halo
   re-development, a few percent.

4. **Where was the worst defect caught?**
   — verify

5. **What can a user do now that they couldn't before?**
   — Before, every sensor-geometry plane and unwarped colour develop held a full `w·h` green
   plane (121 MB on a 60 MP Leica); now it holds a four-row ring, so each peaks about 121 MB
   lower (Q3 `mix_plane` 458 to 337 MB, M11 `colour_u16` 710 to 589 MB, `srgb_plane_u16`
   0.82× to 0.83× of its baseline on the Q2, Q3, SL3, M11 and Pixel) at the same time
   (0.983× to 1.021× on five alternating rounds) with every output byte unchanged.
