---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-112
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
  id: PROJ-006
  stage: STAGE-041
repo:
  id: irradiance

handoff:
  from_agent: claude-opus-5  # from .repo-context tier_map.design (DEC-005)
  to_agent: null                   # filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: null

references:
  decisions: [DEC-095, DEC-084, DEC-088, DEC-094, DEC-087, DEC-060, DEC-043, DEC-044, DEC-091]
  constraints: [no-panics-on-untrusted-input, oracle-must-be-shown-red]
  related_specs: [SPEC-093, SPEC-100, SPEC-110, SPEC-111, SPEC-107]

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
value_link: "the warped developed mix, onyx's export path, runs in about 0.65x of its baseline time and peaks about 121 MB lower on a 60 MP Leica frame, and the mono develop's warp about a third faster, every output byte unchanged"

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
  tokens_estimate: 84000000       # design 25M + build 32M + verify 22M + ship 5M (M spec: four changes, ten mutants, alternating perf rounds in build and verify; SPEC-111 landed at 1.06x of a sum built this way)
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 24292967
      estimated_usd: 17.32
      duration_minutes: 91
      recorded_at: 2026-11-30
      notes: "Design in a side session started by the PROJ-006 orchestrator: reading, a timed profile of the mix's passes and env-switched prototypes of six candidates in scratch worktrees of main 7ef6385 (no repo source edited), a full perf-bench of the chosen four, a re-run of the mix rows with the shrunk scratch, five alternating main-versus-prototype rounds of 12 rows, the main-versus-prototype corpus sweep (1,984 lines a side), DEC-095, this design, HANDOFF-225 and the build prompt. A FLOOR measured just before the commit over transcript a5a45fbf-4196-483f-b4b8-859aa1e5ed01.jsonl (91 unique message.ids, all claude-opus-5-5, no subagents): input 181 + cache-creation 279,530 (all 1-hour) + cache-read 19,824,058 + output 88,730, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x; duration is the transcript first-to-last timestamp. The PR and CI watch that follow are not counted; the ship re-sums the whole transcript. RE-SUMMED AT THE SHIP over the whole transcript (103 unique message.ids, all claude-opus-5-5, no subagents): input 207 + cache-creation 291,600 (all 1-hour) + cache-read 23,903,035 + output 98,125 = 24,292,967, 17.32 USD, same pricing; duration is the transcript first-to-last timestamp. Counted here, so the STAGE-041 orchestration cost must not count this transcript again."
    - cycle: build
      handoff: HANDOFF-225
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 42505738
      estimated_usd: 27.63
      duration_minutes: 143
      recorded_at: 2026-12-01
      notes: "A FLOOR measured over transcript ba9347e0-322d-4749-bdde-95293513e165.jsonl just before the handback commit (123 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 248 + cache-creation 286,065 (all 1-hour) + cache-read 30,882,022 + output 109,592, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is first-to-last transcript timestamp. The PR, CI watch and report that follow are not counted. RE-SUMMED AT THE SHIP over the whole transcript (154 unique message.ids, all claude-opus-5-5, no subagents): input 312 + cache-creation 322,800 (all 1-hour) + cache-read 42,047,704 + output 134,922 = 42,505,738, 27.63 USD, same pricing; duration is the transcript first-to-last timestamp. The PR, its CI watch and the report after the floor account for most of the rise."
    - cycle: verify
      handoff: HANDOFF-226
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 29237238
      estimated_usd: 19.35
      duration_minutes: 122
      recorded_at: 2026-12-01
      notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the handback commit over transcript 79a81a61-2fa6-421e-8b52-fed8550f0b02.jsonl (102 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 208 + cache-creation 258,067 (all 1-hour) + cache-read 22,255,192 + output 66,664, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript first-to-last timestamp at measurement. The commit, PR and CI wait come after. RE-SUMMED AT THE SHIP over the whole transcript (123 unique message.ids, all claude-opus-5-5, no subagents): input 252 + cache-creation 280,944 (all 1-hour) + cache-read 28,871,885 + output 84,157 = 29,237,238, 19.35 USD, same pricing; duration is the transcript first-to-last timestamp."
    - cycle: ship
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 6423298
      estimated_usd: 5.22
      duration_minutes: 40
      recorded_at: 2026-12-01
      notes: "Ship in a side session started by the PROJ-006 orchestrator: re-summing the three earlier transcripts, DEC-095 accepted with amendment lines in DEC-084 items 5 and 6, DEC-088 items 3 and 4, DEC-094 item 4 and DEC-087 item 4, the perf files, four signal notes, the reflection, the STAGE-041 backlog and the brief, archive, brag. A FLOOR, measured from transcript 22913479-5a88-446b-b26c-4563910a1beb.jsonl (41 unique message.ids, all claude-opus-5-5, no subagents) before the commit, the PR and the CI watch: input 84 + cache-creation 147,446 (all 1-hour) + cache-read 6,250,925 + output 24,843, same pricing. Duration is approximate wall time; the transcript's own timestamps cover only its last few minutes, as at the SPEC-111 ship."
  totals:
    tokens_total: 102459241
    estimated_usd: 69.52
    session_count: 4
shipped_at: 2026-12-01
---

# SPEC-112: Cut the developed mix's cost, output-identical

## Context

STAGE-041 (PROJ-006) makes the colour, warp and mixer paths cheaper without changing a
single output. Its backlog's next line is the developed mix's cost: onyx's export path,
`develop_with_into` with `mono_mix` (`DEC-084`, `DEC-088`). At the baseline it took
3,418 ms on the Q3 against 944 ms for the mono develop; on `main` today (`7ef6385`, after
SPEC-110 and SPEC-111) it takes 2,888 ms (`reports/perf/spec-111-verify.toml`). There is no
threaded form of it: `develop_with_into` and `develop_with_scratch_into` are the only
entries (`src/develop.rs:1640`, `:1729`).

### Where the time goes (probed on `main` `7ef6385`)

The design timed `run_mix_passes`' three passes in a scratch copy of `main` (timers only,
`IRR_PROF`; best of 4 per body, release, same machine as the baseline). `unpack` is not in
the row: `perf-bench` unpacks before it times (the `unpack` row: Q3 274 to 279 ms). The
bad-pixel fix is applied at the raw reads inside the strips' normaliser, not as a pass.

- **Q3** (9536 × 6344 `ActiveArea`, `H = 3`, warp, `DefaultCrop` 9520 × 6336): entry
  2,770 to 2,850 ms = strips 1,975 to 2,005 + warp 625 to 652 + gather 185 to 212.
- **SL3:** strips 2,064 to 2,092, warp 607 to 627, gather 186 to 206.
- **Q2** (8392 × 5632, `H = 3`, warp): strips 1,556 to 1,571, warp 487 to 509, gather 131 to
  139; entry 2,177 ms.
- **Pixel 7 Pro** (3882 × 2924, no CA step, warp): strips 409 to 415, warp 116 to 120, gather
  32 to 35; entry 559 ms.
- **M11** (no warp, no CA step): strips only, 1,089 to 1,118 ms; entry 1,089 ms.

**Inherent and overhead.** The mixed plane's own work (demosaic, the CA resample, the
matrix row, the mix) is what `mix_plane` does over the whole plane: Q3 1,831 to 1,845 ms,
M11 1,016 ms. That is inherent to doing the mix. The rest is overhead:
- **The strips' extra 130 to 170 ms on the Q3** (1,975 to 2,005 against `mix_plane`'s
  1,831 to 1,845). About 110 ms of it is the CA step's column geometry: the mix lends
  `CaDelay` no column table (`src/color.rs:1439`, `None`), so every pixel divides
  `(ax − cx)/m` (`ChromaticShift::column`, `src/warp.rs:894`), where `mix_plane` reads
  `column_table()` (`src/color.rs:1643`). The rest is the strips' halo re-development:
  each 512-row strip edge re-develops `2·BAND_HALO + 1 + 2H` rows (Q3 12 edges; Pixel 5
  edges on 2,924 rows, about 4 %).
- **About half the warp.** `apply_warp_into` (`src/warp.rs:409`, loop `:449`) calls
  `source_coord` (`:339`) per pixel, which re-checks `kt`, recomputes `cx`, `cy` and
  `m = hypot(mx, my)` and divides twice, then `bilinear_sample` (`:226`) does a checked
  `u64` multiply for each of its four reads. Hoisted, the same warp took 337 ms of the
  Q3's 625 (prototype, below). What remains (about 315 to 350 ms) is the bilinear resample
  itself, inherent to applying the warp.
- **The whole gather.** `crop_and_orient_from_active_into` (`src/develop.rs:1455`) is a
  second pass over an `A`-sized buffer `A2` that only exists to be copied, and `A2` is
  121 MB on a 60 MP frame: the difference between the mix's peak (577 MB) and its
  `mix_plane` (337 MB) plus `dst`. Framing, orientation and the store are one index map per
  pixel, which the warp pass can do as it writes.

### The candidates, measured

All prototypes are scratch worktrees of `main` `7ef6385` with their own `target/`, switched
by environment variables (`spec-112-design-prototype.diff.txt`). Q3, best of 3, digests
equal to `main`'s in every run (the harness checks them):

- **(a) Hoisted warp geometry** (`DEC-095` item 1): Q3 entry 2,770 to 2,503 ms (warp 625 to
  337). The mono `develop`, which calls the same `apply_warp_into`, 911 to 594 ms; Pixel
  345 to 287 ms. **Chosen.**
- **(b) The warp written straight into the frame** (item 2): with (a), 2,503 to 2,344 ms
  (warp plus gather 530 to 354). Removes `A2`. **Chosen.**
- **(c) One strip** (item 3): with (a) and (b), Q3 2,344 to 2,332 ms; Pixel 474 to 455 ms
  (4 %). **Chosen**, also because a hostile halo then costs one pass (SPEC-100 FU-2).
- **(d) The CA column geometry in the scratch** (item 4), `dx·dx` per `ActiveArea` column
  as four `u16` words: with (a) to (c), Q3 2,300 to 2,192 ms (two runs each: 2,309 / 2,291
  to 2,192 / 2,191). A `Vec<CaColumn>` instead gave 2,233 / 2,239, slower and an allocation
  the scratch form forbids. **Chosen.**
- **(e) A per-column table for the warp** (`dx·dx` per crop column): 2,201 / 2,209 to
  2,179 / 2,171 (warp 350 to 316 ms), about 1.5 %. **Not chosen**: another region and
  encoding for little; the build may add it only within the same targets.
- **(f) A threaded developed mix.** Not prototyped. It needs a new public entry
  (`develop_with_into_threaded` and a scratch form whose length depends on `threads`), so
  it is a candidate line, not this spec. Its likely size: the SPEC-110 design's eight-thread
  probe of `mono_mix_plane_rows_into` ran the Q3 mix at 0.14x, and the warp tiles by rows
  as SPEC-108's gather does, so the Q3 entry would fall from about 2.2 s to about 0.35 s.
  **Recommended as the next candidate, only if onyx asks** (the same footing as the
  threaded sensor-geometry entries).
- **Not candidates:** removing a redundant copy beyond `A2` (there is none: the strips
  write `A1` once, `dst` once without a warp); reusing SPEC-110's per-row CA work (already
  used by the mix's `CaDelay`; only the column half was missing, which is (d)).

### The prototype, measured whole

(a) to (d) together (`IRR_FUSED=1 IRR_STRIP=0 IRR_ENC=1`, with `scratch_len` shrunk to
`A + T + R` for the allocating form; the column table was a `Vec` in the prototype, so its
`C` was not yet in the scratch):

- **Full `just perf-bench`** at the defaults (511 s, 2026-11-30), against
  `stage-041-baseline.toml`: **exit 0, every digest equal.** `developed_mix` best time and
  peak (baseline ratio): Q2 1,727 ms / 375 MB (0.64x / 0.80x), Q3 2,183 / 458 (0.64x /
  0.79x), SL3 2,215 / 445 (0.64x / 0.79x), M11 1,072 / 348 (0.99x / 0.97x), Pixel 450 / 84
  (0.81x / 0.79x); the scratch forms the same to 1 %. Mono `develop`: Q2 469 ms (0.64x),
  Q3 617 (0.65x), SL3 606 (0.69x), Pixel 289 (0.85x), Q2 Monochrom 495 (0.71x), M11 88
  (1.04x, no warp, untouched). Every other row's peak within 1.002x of `spec-111-verify.toml`.
- **The corpus sweep** (`spec-112-design-sweep.rs.txt`): 16 DNGs under the corpus, 1,984
  lines a side, main against the prototype. It covers the mono develop and the developed
  mix (two weight sets, the red one-hot set on files under 30 MP) over both framings,
  `warp_alpha` 1, 0.5, 0.37 and 0, `apply_orientation` on and off, both entries, the
  scratch form on garbage-filled scratch and `dst`. **Every line identical**: 1,004 digests,
  324 refusals, 656 `SCRATCHLEN` lines (equal because that run used `main`'s `scratch_len`).
- **Time, on five alternating rounds** (`spec-112-design-rounds.sh.txt`,
  `spec-112-design-rounds-output.txt`, 2026-11-30, about 52 minutes). Each round runs `main`
  and the prototype one after the other, alternating which goes first; each binary runs one
  `perf-bench` child per row (one warm-up, best of 5). A `--body`/`--entry` pair matches by
  substring, so some rows got two or three children a round (`develop` also ran both mix
  rows): 5 to 15 children a row per binary. The statistic is the **median of the per-child
  best times**, prototype over `main`, with each side's range. Load 3.0 to 6.1 (Safari,
  WindowServer and other apps; none of the design's own jobs ran):
  - `developed_mix`: Q3 2,889 to 2,218 ms, **0.768** [main 2,827 to 2,928; proto 2,171 to
    2,237]; Q2 2,264 to 1,754, **0.775**; SL3 2,920 to 2,261, **0.774**; Pixel 567 to 460,
    **0.811**; M11 1,099 to 1,080, **0.983** [1,092 to 1,108; 1,077 to 1,087].
  - `developed_mix_scratch`: Q3 **0.764**, Q2 **0.775**, SL3 **0.774**, Pixel **0.812**,
    M11 **0.983**.
  - Mono `develop`: Q3 936 to 623 ms, **0.665**; Q2 711 to 472, **0.664**; Q2 Monochrom 714
    to 469, **0.657**; Pixel 349 to 294, **0.842**.
  - Untouched: `mix_plane` Q3 **1.005** [1,840 to 1,863; 1,823 to 1,867], M11 **1.002**.

  Every improved row's two ranges are disjoint. The untouched rows sit inside the noise
  SPEC-111's rounds saw (0.98 to 1.02).

## Goal

The developed mix with a warp evaluates its warp once per framed pixel through hoisted
geometry and writes it straight into `dst`, mixes its rows in one band, and reads the CA
step's column geometry from its scratch, so it runs in about two thirds of its baseline
time and peaks about 121 MB lower on a 60 MP frame. Every output byte is unchanged, and the
mono develop's warp gets the same hoisting.

## Inputs

- **Files to read:**
  - `decisions/DEC-095-the-developed-mix-warps-straight-into-its-frame-through-a-hoisted-radial-map-in-one-strip.md`
    (proposed by this design): the four changes and the new scratch.
  - `decisions/DEC-084-*.md` items 5 and 6, `DEC-088` items 3 and 4, `DEC-094` item 4: what
    this amends. `DEC-087` item 4 (the CA delay), `DEC-060` §2 (exact scratch, allocation
    rules), `DEC-043` (the crop scatter), `DEC-044` (bands tile), `DEC-091` (measurement).
  - `guidance/signals.yaml` `single-perf-sweep-cannot-judge-a-thin-time-ceiling`.
  - The probe, in the notes folder
    `~/Library/Application Support/Claude/side-session-notes/local_b96e1f4e-3647-4291-8ea1-c0380156642b/`:
    `spec-112-design-findings.md`, `spec-112-design-prototype.diff.txt` (against `main`
    `7ef6385`; env-switched, with timers; not lint-clean), `spec-112-design-sweep.rs.txt`,
    `spec-112-design-rounds.sh.txt`, `spec-112-design-rounds-output.txt`.
- **Related code paths** (cited from `origin/main` `7ef6385`):
  - `src/warp.rs`: `bilinear_sample` `:226`, `bilinear_sample_with` `:245`,
    `bilinear_taps` `:277`, `bilinear_blend` `:319`, `source_coord` `:339`,
    `apply_warp_into` `:409` (the pixel loop `:449`), `warp_sample3` `:626` (unchanged),
    `CaColumn` `:808`, `ChromaticShift::column` `:894`, `column_table` `:904`,
    `ChromaticShift::resample` `:969`.
  - `src/develop.rs`: `develop_warp` `:591` (an identity warp is `None`),
    `output_coords_from_crop` `:653`, `crop_and_orient_from_active_into` `:1455`,
    `develop_with_into` `:1640`, `scratch_len` `:1692`, `mix_strip_and_ring` `:1796`,
    `mix_needed_scratch` `:1818`, `run_passes` `:2160` (the mono warp cases `:2189`,
    `:2205`), `strips_and_ring` `:2236`, `run_mix_passes` `:2261`; the unit tests
    `ac9_scratch_len_under_the_mix_is_the_strip_formula` `:2884` and
    `scratch_len_never_grows` `:2952`.
  - `src/color.rs`: `developed_mix_strips` `:1342`, `mix_strips` `:1379`,
    `mix_strips_shifted` `:1407` (the strip loop `:1426`, `CaDelay::new(.., None)` `:1439`),
    `mix_strips_with` `:1450` (`:1465`), `ActiveWindow` `:1483`, `srgb_linear_plane_shifted`'s
    column table `:1643`, `CaDelay` `:2464` (`columns` `:2475`), `ca_ring_len` `:2481`,
    `CaDelay::finish_row` `:2592`, `CropScatter` `:3206` (`from_geometry` `:3238`).
  - `src/demosaic.rs`: `MIX_STRIP_ROWS` `:628`, `mix_strip_work_len` `:636`,
    `develop_rows_banded_in` `:654`.
  - Tests: `tests/developed_mix.rs` (`ac3_strip_count_and_the_cap_of_t` `:204`,
    `ac5_the_mix_strips_see_the_fix_across_a_strip_edge` `:388`, `strip_and_ring` `:499`,
    `ac4_ca_strips_tile_across_a_strip_edge` `:561`,
    `ac4_ca_strips_tile_with_an_offset_frame_and_orientation_8` `:588`,
    `ac5_scratch_len_is_the_formula` `:613`, `ac8_the_sizing_entries_check_only_what_they_need`
    `:956`, the pins `:1092`); `tests/support/developed_mix.rs:61-77` (`STRIP_ROWS`,
    `strip_t`, `warp_scratch`); `tests/develop_scratch_alloc.rs` (`ac10_*` `:644`, `:702`,
    `ac5_the_ca_mix_*` `:748`, `:779`); `tests/leica_colour.rs:916` (`scratch_len` is `2A`);
    `tests/warp.rs`, `tests/warp_alpha.rs`, `tests/plane_warp.rs`.
  - `src/lib.rs:204` `DEVELOP_VERSION = "8"`; `src/color.rs:1002` `MONO_MIX_VERSION = "1"`.

## Outputs

- **Files modified:**
  - `src/warp.rs`: a crate-private hoisted form of `source_coord` (the design called it
    `RadialMap`: `new(warp, width, height)` with the plane constants, `row(y)` with
    `fy − cy` and `dy·dy`, and a per-pixel source and sample). `apply_warp_into` uses it,
    reading the four taps by row offset. The tangential refusal moves before the loop but
    fires only when `width·height > 0` (today an empty plane returns `Ok` whatever `kt`).
    `source_coord` stays (the colour warp, the bounds rule and the tests use it).
  - `src/develop.rs`: `run_mix_passes`' warp case runs the strips into `A1`, then one pass
    that evaluates the warp at each crop pixel and writes its oriented output slot (no
    `A2`, no `crop_and_orient_from_active_into` call on this path). `mix_strip_and_ring`
    and `mix_needed_scratch` take `C` and the new formula. The mono develop's `run_passes`
    is unchanged apart from calling the faster `apply_warp_into`.
  - `src/color.rs`: `mix_strips_shifted` and `mix_strips_with` become one band each (no
    strip loop). With the CA step, the band pass first writes the column table into `C` and
    `CaDelay` reads it (a third column source beside `None` and `&[CaColumn]`; how it is
    typed is the build's choice, as long as the per-pixel arithmetic is the same).
  - `src/demosaic.rs`: `MIX_STRIP_ROWS` goes, with the doc lines that name it.
  - Tests and helpers listed under Moved assertions.
  - `CHANGELOG.md` `[Unreleased]`: a "Changed" entry. The developed mix with a warp no
    longer holds a second `ActiveArea`-sized buffer (about 121 MB less on a 60 MP frame)
    and `scratch_len` with `mono_mix` changes: about `A` instead of `2A` with an applied
    warp, and `4·aw` samples more without one when the CA step runs. The mono develop and
    the developed mix with a warp are faster.
  - Doc comments: the module doc's "The developed mix's scratch" (`src/develop.rs:83-94`),
    `mix_needed_scratch`'s and `run_mix_passes`' layout tables, `developed_mix_strips`'
    "in strips of `MIX_STRIP_ROWS` rows", `MixTarget::Active`, `CaDelay`'s "the developed
    mix and the warped colour band lend none", `mix_strip_work_len`'s.
  - `decisions/DEC-095-*.md` to `accepted` at ship; amendment lines into `DEC-084` items 5
    and 6, `DEC-088` item 4 and `DEC-094` item 4, then `just decisions-index`.
- **Files created:** `reports/perf/spec-112.toml`, the build's full `just perf-bench` at the
  defaults (scalars and digests only, `DEC-091` item 6).
- **No new public items, flags, options or dependencies. No `unsafe`. No output change.**
  `scratch_len`'s value changes for the developed mix (AC6); its signature does not.
  `apply_warp_into`'s signature, errors and their order do not change.

## Acceptance Criteria

Every threshold is pre-registered here. A number outside its bound is reported in the
handback with its cause, never fixed by widening the bound.

- [ ] **AC1, the hoisted warp is today's warp, bit for bit (tier A, CI).** A unit test in
      `src/warp.rs` compares, at every pixel, the hoisted source `(x', y')` with
      `source_coord`'s by `f64::to_bits`, and the sampled value with `bilinear_sample`'s.
      Fixtures: planes 1 × 1 (`m = 0`), 1 × 7, 7 × 1, 2 × 2, 13 × 9 and 64 × 48; warps with
      `kr` from a held file, a strong barrel and pincushion, `kr0` alone, every `kr` term
      alone; `cx`, `cy` at 0, 1, 0.5, 0.37 and outside `[0, 1]` (2.5, −1); `lerp` at
      `alpha` 0.25 and 0.5. And `apply_warp_into` on each equals a per-pixel loop of
      `source_coord` and `bilinear_sample` kept in the test as the oracle.
- [ ] **AC2, `apply_warp_into`'s contract holds (tier A, CI).** Its errors and their order
      are unchanged (`tests/warp.rs`, the unit tests at `src/warp.rs:1103-1221`). New: with
      `kt ≠ 0` on a 0 × 5 and a 5 × 0 plane it returns `Ok(())` and writes nothing, as
      today; on a 1 × 1 plane it returns `UnsupportedWarpTangentialTerms` and `dst` is
      untouched.
- [ ] **AC3, the framed warp is the warp then the gather (tier A, CI).** A unit test in
      `src/develop.rs` fills an `ActiveArea` buffer with seeded values and, for each of the
      eight orientations, `apply_orientation` off, `StandardCrop` with odd `crop_origin`
      (and crop size one less than the area in each axis), `FullActiveArea`, and three
      warps, compares the new one-pass write with today's `apply_warp_into` into a second
      buffer followed by `crop_and_orient_from_active_into` (kept as the oracle). Equal
      `dst`, and every `dst` sample written (it starts as a sentinel).
- [ ] **AC4, one band (tier A, CI).** A unit test in `src/color.rs` runs the strip pass
      on an 8 × 1,100 plane, without and with the CA step (`H > 8`), with a normaliser that
      counts its calls (a `Cell`), and asserts each raw row of the band's extent is
      normalised exactly once (the count is `w ×` the band's rows, `start − H − BAND_HALO`
      rounded down to even, to `end + H + BAND_HALO`, clamped). With 512-row strips the count
      is larger, so it fails on `main`.
- [ ] **AC5, the column table is the column (tier A, CI).** A unit test writes the table
      for `ActiveArea` widths 1, 2, 13 and 9,536 and `cx` at 0, 0.5, 0.37 and 1, and checks
      every decoded `dx·dx` against `ChromaticShift::column(ax).dxx` by `to_bits`.
      `ac4_ca_strips_tile_across_a_strip_edge` and
      `ac4_ca_strips_tile_with_an_offset_frame_and_orientation_8` pass on scratch filled
      with `0xA5A5` (the table is written before it is read).
- [ ] **AC6, the scratch.** `scratch_len` with `mono_mix` is `T + R + C` without an
      applied warp and `A + T + R + C` with one, where `T = w·(min(h, 4) + 8)`,
      `R = 3·(2H + 2)·w` and `C = 4·aw` (both 0 without the CA step). The literals in
      Moved assertions pin it. A unit test, `scratch_len_after_the_fused_warp`, checks over
      SPEC-111's grid (widths 1 to 9 and 4,000, heights 1 to 9 and 600 to 1,200, with and
      without a warp, no CA step or `H` 0 to 3) that the new value equals the formula, is at
      most SPEC-111's `A + max(A, T + R)` or `T + R` plus `C`, and is strictly below
      SPEC-111's whenever a warp applies and `A > T + R + C`. On the held files (local):
      Q3 `scratch_len` 60,877,824 with a warp (120,992,768 today), 381,440 at `warp_alpha` 0
      (343,296); Q2 47,600,576 (94,527,488) and 336,832 (303,264); Pixel 7 Pro 11,397,552
      (22,701,936) and 46,584 (unchanged); M11 114,432 (unchanged).
      `develop_with_scratch_into` still allocates nothing and `develop_with_into` exactly
      once: `tests/develop_scratch_alloc.rs` passes unchanged, including the CA cases (a
      `Vec` column table fails `ac5_the_ca_mix_allocates_nothing_with_scratch`).
- [ ] **AC7, bit-identical on every pin (tier A in CI, tier B locally).** Every existing
      pin passes unchanged, among them SPEC-093's and SPEC-100's developed-mix pins and their
      `warp_alpha` and `Framing` variants (`tests/developed_mix.rs:1092`,
      `tests/leica_colour.rs` `DEVELOPED_PINS` `:672`), the mono develop's (`tests/warp.rs`,
      `tests/warp_alpha.rs`, the corpus tests) and every colour, plane and threaded pin.
      `just test` runs with the corpus.
- [ ] **AC8, the corpus sweep (local).** The design's sweep binary
      (`spec-112-design-sweep.rs.txt`), main against the branch, over every DNG under the
      corpus: every digest and refusal line identical. `SCRATCHLEN` lines differ exactly as
      AC6's formula says (the build lists the count; the design's run used `main`'s formula,
      so it has no expected count to copy). And `just perf-bench` at the defaults exits 0
      against the baseline (every digest).
- [ ] **AC9, versions and refusals.** `DEVELOP_VERSION` is `"8"` and `MONO_MIX_VERSION`
      `"1"`. Every refusal test passes unchanged: the errors, their order, nothing written
      to `dst` or the scratch before them (`tests/developed_mix.rs` `ac8_*`, `ac6_*`).
- [ ] **AC10, peak memory (local, the build's full `just perf-bench`).** Each row's peak
      RSS:
      - `developed_mix` and `developed_mix_scratch` on the Q2, Q3, SL3 and Pixel ≤
        **0.84x** their `stage-041-baseline.toml` row (prototype 0.79x to 0.80x);
      - `developed_mix` and `developed_mix_scratch` on the M11 ≤ **1.02x** their
        `spec-111-verify.toml` row (prototype 1.00x);
      - every other row ≤ **1.02x** its `spec-111-verify.toml` row.

      Peak RSS repeats to within about 1 MB, so one sweep judges these.
- [ ] **AC11, time (local, repeated runs).** Pre-registered under the signal
      `single-perf-sweep-cannot-judge-a-thin-time-ceiling`. Alternating rounds of `main`
      and the branch, built in two scratch worktrees from the same `origin/main` commit and
      the build head; at least **five** rounds; in each, each binary runs one `perf-bench`
      child per row (the default best of 5), and the binary that goes first alternates. The
      statistic per row is the **median of the per-child best times on the branch over the
      median of `main`'s**. Ceilings (the design's measurement in brackets):
      - `developed_mix` and `developed_mix_scratch` on the Q2, Q3 and SL3 ≤ **0.82x**
        [0.764 to 0.775];
      - the same two on the Pixel ≤ **0.86x** [0.811, 0.812];
      - the same two on the M11 ≤ **1.01x** [0.983];
      - mono `develop` on the Q2, Q3, SL3 and Q2 Monochrom ≤ **0.72x** [0.657 to 0.665; the
        SL3 0.66x of `spec-111-verify.toml` in the prototype's sweep], on the Pixel ≤
        **0.90x** [0.842];
      - `mix_plane` on the Q3 and M11 ≤ **1.04x** [1.002, 1.005] (code this spec does not
        touch; a guard against collateral codegen).

      A row over its ceiling is re-run for five more rounds before it is reported, and both
      sets are reported. The handback lists every row's median ratio and range, the
      children per row and the load. In the build's single full sweep, no row may be above
      **1.10x** its `spec-111-verify.toml` row (a sanity bound, not the ceiling), and the
      Q3 `developed_mix` must be ≤ **0.70x** its `stage-041-baseline.toml` row (prototype
      0.64x).
- [ ] **AC12, the gates.** `just test` (with the corpus), `just lint-ci`, `just fmt-check`,
      `just doc-check`, `just lint-no-allow`, `just wasm-check`, `just validate`,
      `just cost-audit`, `just decisions-audit`. The `develop` and `demosaic` fuzz targets
      (they run the mono develop and the developed mix) each run for at least 10 minutes
      with no crash.

## Failing Tests

Written during design; the build makes them pass. On `main`, AC3's and AC5's tests cannot
compile (no one-pass writer, no column table), AC4 counts more than one pass, AC6's new
literals fail on `main`'s formula, and AC2's 1 × 1 case passes on `main` already (it pins
the order, not a change).

- **`src/warp.rs`, `mod tests`:**
  - `"hoisted_source_is_source_coord_bit_for_bit"` (AC1).
  - `"apply_warp_into_equals_the_per_pixel_oracle"` (AC1).
  - `"tangential_terms_on_an_empty_plane_are_ok"` (AC2).
- **`src/develop.rs`, `mod tests`:**
  - `"framed_warp_equals_the_warp_then_the_gather"` (AC3).
  - `"scratch_len_after_the_fused_warp"` (AC6), replacing `scratch_len_never_grows`.
  - `ac9_scratch_len_under_the_mix_is_the_strip_formula` (moved, AC6).
- **`src/color.rs`, `mod tests`:**
  - `"the_mix_develops_its_rows_in_one_band"` (AC4).
  - `"the_mix_column_table_is_the_column"` (AC5).

**Rule-clause map (`DEC-095`).**

| clause | test | path that must reach it |
|---|---|---|
| item 1, hoisted geometry | AC1 (both tests); AC7's mono and mix pins; AC8 | `apply_warp_into` from the mono develop (`run_passes` both warp cases) and from AC1 directly; the mix's one-pass writer |
| item 1, the `kt` refusal on an empty plane | `tangential_terms_on_an_empty_plane_are_ok` | `apply_warp_into` with `width·height = 0` |
| item 2, framed write | AC3; `ac4_ca_strips_tile_with_an_offset_frame_and_orientation_8`; AC7; AC8's orientation-off and `FullActiveArea` lines | `run_mix_passes`' warp case, every orientation |
| item 3, one band | `the_mix_develops_its_rows_in_one_band`; `ac5_the_mix_strips_see_the_fix_across_a_strip_edge` | `mix_strips_with` and `mix_strips_shifted`, both targets |
| item 4, the column table | `the_mix_column_table_is_the_column`; the two `ac4_ca_strips_*` on `0xA5A5` scratch; `develop_scratch_alloc` | `mix_strips_shifted`, with and without a warp (`warp_alpha` 0) |
| the scratch formula | AC6's literals and `scratch_len_after_the_fused_warp`; `verify_the_mix_on_planes_under_four_rows` (runs on exactly `scratch_len`) | `mix_needed_scratch`; both entries |

**Distinguishing fixtures for the pre-registered mutants.** The build shows each red with a
temporary patch, in a scratch copy or reverted in the same command, and names the failing
test.
1. `m` recomputed without `hypot` (`(mx·mx + my·my).sqrt()`): AC1 on the 13 × 9 and
   64 × 48 planes with `cx = 0.37` (the two differ in the last bit there; the build checks
   that the fixture separates them, and picks another `cx` if not).
2. The per-row `dy` as `(fy − cy)·(1/m)` (a reciprocal hoisted per call): AC1 (`to_bits`
   on the source differs on most rows; the reciprocal rounds). Swapping the terms of
   `r2` is **not** a mutant: IEEE addition is commutative, so it is bit-equal.
3. `f` in Horner form: AC1 (the bits of `f` differ on the strong-barrel warp).
4. The framed writer walking `crop_source_coords` with x and y swapped for orientations 5
   to 8: AC3.
5. The framed writer evaluating the warp at crop coordinates without adding
   `crop_origin`: AC3 (odd origins) and AC7.
6. Keeping the 512-row strips: AC4 (count).
7. The column table's words decoded high word first: AC5 and the CA tile tests.
8. The table indexed by plane column instead of `ActiveArea` column: AC5's
   `the_mix_column_table_is_the_column` and `ac4_ca_strips_tile_with_an_offset_frame_and_orientation_8`
   (its `ActiveArea` starts at column 0, so the build adds a fixture with a non-zero left
   edge if the existing one cannot separate them).
9. `scratch_len` keeping `A + max(A, T + R)`: AC6's literals.
10. `C` sized by the plane width instead of the `ActiveArea` width: AC6's Q2 literal
    (8,424 against 8,392) and a tier-A literal with a masked border.

**Moved assertions and text (pre-approved).**
- `src/develop.rs:2884` `ac9_scratch_len_under_the_mix_is_the_strip_formula`: the tall
  warped fixture `19,728 + max(19,728, 240) = 39,456` becomes `19,728 + 240 = 19,968`; the
  8 × 8 warped fixture `64 + max(64, 96) = 160` stays 160 (`64 + 96`). The fixtures without
  a warp and without the CA step (240, 220) do not move. Its doc lines move.
- `src/develop.rs:2952` `scratch_len_never_grows`: replaced by
  `scratch_len_after_the_fused_warp` (AC6), which keeps SPEC-111's formula as the
  reference.
- `tests/support/developed_mix.rs:61-77`: `STRIP_ROWS` goes (or stays, renamed, only if a
  test still needs a row count near the old edge); `warp_scratch(w, h, active)` becomes
  `active + strip_t(w, h)`; a `ca_columns(aw) = 4·aw` helper joins them.
- `tests/developed_mix.rs:499` `strip_and_ring` returns `T`, `R` and `C`.
- `tests/developed_mix.rs:613` `ac5_scratch_len_is_the_formula`: the plain warped fixture
  `warp_scratch(22, 18, 280)` follows the helper (`280 + 22·12 = 544`, was 560); the CA
  cases become `T + R + C` (`C = 4·20 = 80`) and `280 + T + R + C`; the tall CA warped case
  `2·8800` becomes `8800 + T + R + C` (`C = 32`); its doc moves.
- `tests/developed_mix.rs:956` `ac8_the_sizing_entries_check_only_what_they_need`: F7 and
  F14 follow `warp_scratch`; F10 becomes `active + t + r + c`.
- `tests/developed_mix.rs:799`: follows `warp_scratch`.
- `tests/leica_colour.rs:916`: "`scratch_len` is `2A`" becomes `A + T + R + C`, computed
  from the file's widths and the halo (tier B).
- `tests/developed_mix.rs:204` `ac3_strip_count_and_the_cap_of_t` and `:388`
  `ac5_the_mix_strips_see_the_fix_across_a_strip_edge`: the assertions hold (one band is
  one more tiling); the docs that say "strip edge" say what the fixture now covers (rows
  that were strip edges, kept as regression fixtures).
- `tests/developed_mix.rs:406` and the other relational scratch assertions (a warp needs
  more than none) hold: `A + T + R + C > T + R + C`.
- The module doc (`src/develop.rs:83-94`): "in strips of 512 rows" and "`A + max(A, T)`,
  the mono develop's own `2A`" move.

**Claims about existing code** are cited from `origin/main` `7ef6385` above.

## Non-Goals

- Any output change, a `DEVELOP_VERSION` or `MONO_MIX_VERSION` bump, a new `Error`.
- A threaded developed mix (candidate (f): new public API, only if onyx asks).
- Fusing the warp into the mono develop's gather (its `scratch_len` is released; a
  candidate for the maintainer).
- Hoisting the colour warp's geometry (`warp_sample3`, `src/warp.rs:626`, still calls
  `source_coord` per pixel). The same change would apply there; a follow-up candidate.
- The warp's own per-column table (candidate (e)), unless the build adds it within AC11.
- The CA step's arithmetic, `H`, `ca_ring_len`, the mix kernel, the band traversal.
- `unsafe`, SIMD, FMA, new dependencies, a CI time gate.

## Notes for the Implementer

- **Write the oracles first, on `main`.** Copy today's per-pixel warp loop
  (`source_coord` + `bilinear_sample`) and today's warp-then-gather into `#[cfg(test)]`
  items before changing anything, so AC1 and AC3 compare against today.
- **Same statements, same order.** Write the hoisted per-pixel code as the design's
  prototype does: compute `fx − cx` once and use it in both `dx` and `x'`, which is what
  `source_coord` computes twice; keep `r2 = dx·dx + dy·dy` with the column term first;
  keep `f` as written (not Horner); keep `m == 0` returning `(fx, fy)`.
- **Bounds.** The four reads use `get` and fall back to 0 as today; the taps are clamped
  into the plane, and the length was checked, so the fallback never fires.
- **The framed write.** `output_coords_from_crop` (`src/develop.rs:653`) and an affine walk
  (base, `step_x`, `step_y`) as `CropScatter::from_geometry` (`src/color.rs:3238`) builds
  them; the build may reuse `CropScatter` itself (it is in `color.rs`). Iterate crop rows
  in `ActiveArea` order, so the warp's per-row geometry is computed once per row.
- **The column table.** Write it at the start of the CA band, from
  `ChromaticShift::column(ax).dxx` (or the same statements), so AC5 compares like with
  like. `fx − cx` stays per pixel: `CaColumn { fxc: f64::from(ax) − cx, dxx }`.
- **Pins first, measure second.** Run the tier-B tests and the sweep before the perf runs.
- **Time only on a quiet machine,** none of your own jobs running, the load recorded;
  alternate `main` and the branch from two scratch worktrees with their own `target/`
  (`spec-112-design-rounds.sh.txt`).
- The `-PB` bodies have no licence: commit only the TOML of scalars and digests.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Give every guard and every rounding its own fixture at design. The verify's mutants v9
   and v10 (the framed warp's step guards swapped; an identity warp skipping the gather)
   survived the build's tests because AC3 had one 23 × 17 area, crops at least 9 wide and
   only non-identity warps; v15 (the CA band's top halo one row short) survived because
   every AC4 start hit the parity the band's even rounding hides. Size-1 crops, the
   identity warp and both parities of `start − H` would have been named with the guards.
   Also state the read form when a time target depends on it: `DEC-095` item 4 said "four
   `u16` words", and the build's first decode, through a byte array, was about 130 ms
   slower on the Q3 than the per-pixel division it replaced.

2. **Does any template, constraint, or decision need updating?**
   — `DEC-095` is accepted with the maintainer's choice of the new `scratch_len` (about `A`
   with a warp, `4·aw` more at `warp_alpha` 0 on the three Leicas with a CA step; the mix is
   unreleased and `CHANGELOG.md` has the "Changed" entry). Its amendment lines are written
   into `DEC-084` items 5 and 6, `DEC-088` items 3 and 4, `DEC-094` item 4 and `DEC-087`
   item 4. No template change now. Signals: `a-designed-mutant-must-be-able-to-fail-on-its-fixture`
   records a fourth recurrence since codification (guards at size 1 and the identity, a
   halo's parity), its wording to the STAGE-041 close; `single-perf-sweep-cannot-judge-a-thin-time-ceiling`
   records that alternating rounds worked again; `token-estimate-undershoots-corpus-probing-specs`
   records a mild undershoot; `closed-form-numeric-needs-extreme-magnitude-fixtures` was
   applied (V-3) and found nothing.

3. **Is there a follow-up spec I should write now before I forget?**
   — No spec now. Three candidate lines go on STAGE-041's backlog from the Non-Goals: a
   threaded developed mix (new public API, about 0.35 s on the Q3 by the SPEC-110 probe's
   scaling, only if onyx asks); the mono develop's warp fused into its gather (its released
   `scratch_len` of `2A` would shrink, so the maintainer's call); and the colour warp's
   `warp_sample3` hoisted the way item 1 hoisted `apply_warp_into`.

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — verify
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
   — Before, the warped developed mix (onyx's export path) took 2.8 to 2.9 s on a 60 MP
   Leica (3.4 s at the STAGE-041 baseline) and peaked at 577 MB; now it takes about 2.2 s
   (0.78x of `main` on five alternating rounds, 0.64x of the baseline) and peaks at 457 MB
   (0.79x), the mono develop's warped rows run at about 0.65x, and every output byte is
   unchanged.
