---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-109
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
  to_agent: claude-opus-5           # HANDOFF-219; filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: 2026-11-29

references:
  decisions: [DEC-093, DEC-092, DEC-088, DEC-087, DEC-044, DEC-042, DEC-091]
  constraints: [no-panics-on-untrusted-input, no-new-top-level-deps-without-decision, no-copyleft-dependencies]
  related_specs: [SPEC-100, SPEC-107, SPEC-108, SPEC-099, SPEC-051]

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
value_link: "lowers the peak memory of the warped colour develop, the path onyx exports the Q2, Q3 and SL3 through, from 1,062 MB to about 0.6 GB on the Q3 (u16), output unchanged and the T = 8 speed-up kept"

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
  tokens_estimate: 60000000        # design 14M + build 24M + verify 18M + ship 4M
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 11670816
      estimated_usd: 9.92
      duration_minutes: 23
      recorded_at: 2026-11-29
      notes: "Design in a side session started by the PROJ-006 orchestrator: reading, a scratch-crate probe of the warp's per-row read span and the ring per band on the Q2, Q3 and SL3 (public API, no source patched), DEC-093, this design, HANDOFF-219 and the build prompt. A FLOOR measured just before the commit over transcript ca3915b2-67ce-4225-9ab9-a168f724f8d3.jsonl (42 unique message.ids, all claude-opus-5-5, no subagents): input 84 + cache-creation 210,571 (all 1-hour) + cache-read 7,840,666 + output 70,947, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript's first-to-last timestamp at measurement. The PR and CI watch that follow are not counted; the ship re-sums the whole transcript. Counted here, so the STAGE-041 orchestration cost must not count this transcript again. Re-summed at ship (2026-11-29) over the whole transcript (55 unique message.ids, all claude-opus-5-5, no subagents): input 114 + cache-creation 224,514 (all 1-hour) + cache-read 11,366,414 + output 79,774, same pricing; duration first-to-last timestamp."
    - cycle: build
      handoff: HANDOFF-219
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 45424144
      estimated_usd: 30.10
      duration_minutes: 84
      recorded_at: 2026-11-29
      notes: "FLOOR measured live before the PR over transcript 8585397d-1f19-41f9-b43a-a061ede625a0.jsonl (129 unique message.ids, all claude-opus-5-5, no subagents): input 264 + cache-creation 366,726 (all 1-hour) + cache-read 37,360,753 + output 140,024, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The PR and CI watch are not counted; the ship re-sums. Re-summed at ship (2026-11-29) over the whole transcript (147 unique message.ids, all claude-opus-5-5, no subagents): input 304 + cache-creation 382,550 (all 1-hour) + cache-read 44,888,303 + output 152,987, same pricing; duration first-to-last timestamp."
    - cycle: verify
      handoff: HANDOFF-220
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 24150876
      estimated_usd: 17.10
      duration_minutes: 60
      recorded_at: 2026-11-29
      notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the handback commit over transcript c09b217e-fea8-408b-bdf0-9b0c790c6282.jsonl (91 unique message.ids, all claude-opus-5-5, no subagents): input 184 + cache-creation 254,329 (all 1-hour) + cache-read 19,147,766 + output 83,559, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript first-to-last timestamp at measurement. The commit, PR and CI wait come after. Re-summed at ship (2026-11-29) over the whole transcript (106 unique message.ids, all claude-opus-5-5, no subagents): input 218 + cache-creation 275,098 (all 1-hour) + cache-read 23,777,291 + output 98,269, same pricing; duration first-to-last timestamp."
    - cycle: ship
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 3888161
      estimated_usd: 3.41
      duration_minutes: 4
      recorded_at: 2026-11-29
      notes: "Ship in a side session started by the PROJ-006 orchestrator: re-summing the three earlier transcripts, DEC-093 promoted with the verify's V-1 and the build's two open questions and its amendment lines in DEC-092, DEC-088 item 2 and DEC-042, reflection, two signals, the STAGE-041 backlog and the brief, archive, brag. A FLOOR, measured from transcript 764c1830-8369-4a32-b503-58def7249e2b.jsonl (29 unique message.ids, all claude-opus-5-5, no subagents) before the commit, the PR and the CI watch: input 60 + cache-creation 108,132 (all 1-hour) + cache-read 3,761,990 + output 17,979, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x; duration is the first-to-last timestamp at measurement."
  totals:
    tokens_total: 85133997
    estimated_usd: 60.53
    session_count: 4
shipped_at: 2026-11-29
---

# SPEC-109: Stream the warped colour develop through a camera-row ring per band, output-identical

## Context

STAGE-041 (PROJ-006) makes the colour, warp and mixer paths cheaper without changing a
single output. This is the third line of its backlog, the memory line: SPEC-100's FU-3.

SPEC-100 (`DEC-088` item 2) made the colour develop apply a mandatory first
`WarpRectilinear` by developing the whole plane into an `ActiveArea`-sized interleaved
camera buffer and then gathering every output pixel from it through `W`. SPEC-108
(`DEC-092`) threaded both halves and kept the buffer. On the Leica Q3 (SPEC-107 baseline,
`reports/perf/stage-041-baseline.toml`, and SPEC-108's verify, M4 Pro, best of 5):

- `colour_u16` peaks at 1,062 MB and `colour_f32` at 1,424 MB, single-threaded; the
  threaded forms at T = 8 peak at 1,070.5 MB and 1,432.5 MB.
- The delta less dst is 486 MB: the camera buffer, `3·A` `u16` (363 MB), and the fused
  traversal's `w·h` green plane (121 MB), within 0.4 %.
- The rest is the load (214 MB: the file and the unpacked mosaic) and `dst` (362 MB `u16`,
  724 MB `f32`), which this spec cannot touch.

onyx exports on iPad, where 1 GB for one frame is a real limit. The Q2, Q3 and SL3 export
through this path, and the Q3 and SL3 are orientation 8.

### Where the memory goes, and what can go

- **The camera buffer (363 MB on the Q3).** The gather reads it at `W`'s source
  coordinate, a bilinear tap of two source rows. One output pixel reads near its own
  `ActiveArea` row, so a band of `ActiveArea` rows reads a bounded window of camera rows.
  A ring of those rows replaces the buffer.
- **The green plane (121 MB).** The fused kernel keeps finalised green in a `w·h` plane
  (`src/color.rs:1931`, `src/demosaic.rs:849`), but red/blue for row `y` reads green rows
  `y − 1` to `y + 1` only (`cache_rgb_interior`, `src/demosaic.rs:1126`; the border path
  `green_plane_sample`, `:1225`, reflects into the same three rows), and the frontier
  finalises row `y + 1` before row `y` is emitted (`:940-985`). So four rows suffice. The
  band traversal (`develop_rows_banded_in`, `:652`) keeps its band's green rows the same
  way. A four-row green ring removes the plane. It is a kernel change, so this spec makes
  it a second, monomorphised indexing of the same kernel, used only by the ring path; every
  other caller keeps the plane and its machine code (Non-Goals; FU-1).

### The hard constraint, and the scheme

Under orientations 5 to 8 a band of output rows is a band of `ActiveArea` columns and reads
every camera row, so SPEC-108's output-row bands cannot each own a ring. The scheme bands
the work by **crop rows** (`ActiveArea` rows) instead, in every orientation:

- Band `b` owns crop rows `[c0, c1)`, all crop columns. Its output pixels are a contiguous
  run of output rows (orientations 1 to 4) or, in every output row, one contiguous segment
  of columns (orientations 5 to 8). Those segments are disjoint across bands, so `dst` is
  carved into per-band lists of `&mut` row segments, safely, with `split_at_mut_checked`.
- The band develops the camera rows its gather reads, once, top to bottom, through the
  band traversal with the CA delay (the rows form, `DEC-087` item 4), into its own camera
  ring, and gathers each tile of its crop rows as soon as the rows the tile reads have
  arrived.
- Bands overlap in the camera rows they develop (the warp's reach at each edge). A camera
  row developed by two bands has the same samples in both (the band traversal equals the
  whole plane, `DEC-044`; the CA rows form equals the whole-plane step, `DEC-087` item 4).

**Thread-count invariance** is SPEC-108's argument unchanged: every output sample is a pure
function of the camera samples it reads, `W`, the matrix and its own position; every camera
sample a band reads equals the full buffer's; the per-pixel arithmetic is the same functions
in the same order; nothing is reduced across bands. So no output depends on `threads`, the
band edges, the ring size or the schedule. `threads <= 1` is one band through the same code,
so the single-thread entry and the threaded forms share one warped body (DEC-092's two code
paths become one).

### Design probe (2026-11-29, this machine, release, public API only)

A scratch crate (outside the repo, no source patched) evaluated `W`'s source row
`sy = cy + f(r²)(y − cy)` (`src/warp.rs:286`) at every pixel of the full `ActiveArea` of
each warped body, took each row's bilinear read rows (`floor(sy)` and `floor(sy) + 1`,
clamped, `src/warp.rs:249-255`), and modelled the ring per band for tile heights `K` of
1, 16 and 64 crop rows. The probe is in the notes folder (Inputs).

- **Reach.** `max |sy − y|`: Q2 256.7, Q3 290.6, SL3 24.2 rows. One row's read span, at
  most: Q2 193, Q3 218, SL3 24 rows. Each row's lowest and highest read row are monotone in
  `y` on all three, and the warps pull inward, so the edge rows are never read: one band
  develops 0.978× the `ActiveArea` rows on the Q2 and Q3.
- **Ring per band** (the most rows a band's ring holds; `K = 16`): Q2 206 rows (10.4 MB),
  Q3 230 rows (13.2 MB), SL3 38 rows (2.2 MB). `K = 64` adds about 40 rows; `K = 1` saves
  about 12.
- **Sum over the bands at T = 8** (each band sized to its own window, `K = 16`): Q2 1,064
  rows (53.6 MB), Q3 1,178 rows (67.4 MB), SL3 212 rows (12.1 MB). At `K = 64`: 70.9, 86.7
  and 33.9 MB.
- **Re-developed rows.** Camera rows developed over all bands, against the `ActiveArea`
  height (each band adds `2H + 2·BAND_HALO + 1` = 13 rows of halo):
  - Q3: 0.981× at T = 2, 1.018× at T = 4, 1.093× at T = 8, 1.205× at T = 14. The busiest
    band at T = 8 develops 1.161× an even share.
  - Q2: 1.096× at T = 8, busiest band 1.165×. SL3: 1.023× at T = 8, busiest 1.029×.
- **A chunked develop** (no kernel change: develop each band in strips of `C` rows through
  the existing traversal, a fresh CA delay per strip, as the developed mix does) needs
  `C` more ring rows and 13 halo rows per strip. On the Q3 at T = 8: `C = 128` gives rings
  of 126 MB plus 23 MB of green work and 1.195× the rows (busiest band 1.276×); `C = 64`
  gives 97 + 13 MB and 1.306× (1.391×). That is about twice the memory and three times the
  re-developed work of the streamed band, and it would likely miss the time ceiling. This is
  why the green ring is in scope.

So the ring costs, on the Q3 at T = 8, about 67 MB plus re-developing about 9 % of the rows,
against 484 MB for the buffer and the green plane.

## Goal

The warped colour develop (both entries and both threaded forms, every orientation) holds,
per band of crop rows, a ring of the camera rows its gather reads and a four-row green ring,
instead of the full camera buffer and green plane, output byte-identical for every thread
count. On the Q2, Q3 and SL3 the `u16` peaks fall to at most 0.70× and the `f32` peaks to at
most 0.78× their baselines, with the T = 8 times no worse than 1.10× SPEC-108's.

## Inputs

- **Files to read:**
  - `decisions/DEC-093-*.md`: the rule this spec implements (proposed by this design).
  - `decisions/DEC-092-*.md`: the threading it keeps, its CA halo `H` (including why `H − 1`
    is equivalent), and its band edges.
  - `decisions/DEC-088-*.md` item 2 (the warped colour develop), `DEC-087` item 4 (the CA
    delay ring and its rows form), `DEC-044` (band traversal equals the whole plane),
    `DEC-042` (the fused kernel and its green plane).
  - `decisions/DEC-091-*.md`: the measurement rule; the targets below are against named
    rows of `reports/perf/stage-041-baseline.toml` and SPEC-108's verify numbers.
  - The probe:
    `~/Library/Application Support/Claude/side-session-notes/local_b96e1f4e-3647-4291-8ea1-c0380156642b/spec-109-design-probe.rs.txt`
    and its output `spec-109-design-probe-output.txt` (outside the repo).
- **Related code paths** (cited from `origin/main` at `d881674`):
  - `src/color.rs:1880` `develop_color_warped`: the camera buffer at `:1905`; with
    `threads >= 2`, `fill_camera_banded` (`:2005`) then `gather_warped_banded` (`:2070`);
    otherwise the green plane at `:1931`, the whole-plane traversal through the `CaDelay`,
    and the gather `for_each_cropped_active_pixel` reading the buffer through `read`.
  - `src/color.rs:2153` `CaDelay` (its ring `ca_ring_len` at `:2168`, `push`, `flush`,
    `keep`), `:1480` `ActiveWindow`, `:1660` `srgb_linear_plane_rows_shifted` (the rows
    form this spec's band develop repeats).
  - `src/color.rs:464` `develop_color_into` and `:571` `develop_color_f32_into` (their
    `_with_threads` bodies at `:473` and `:577`); `:2452` `develop_color_into_threaded`,
    `:2464` `develop_color_into_threaded_bands`, `:2507` and `:2518` the `f32` pair.
  - `src/demosaic.rs:652` `develop_rows_banded_in` (caller-owned `work`: `RING` rows, then
    the band's green rows), `:613` `band_extent`, `:565` `BAND_HALO` (3), `:876` `RING` (8),
    `:882` `develop_color_fused_in` (the green frontier at `:940-985`, red/blue at
    `:987-1027`), `:1126` `cache_rgb_interior` (`g_at` at `:1140`), `:1225`
    `green_plane_sample`, `:712` `run_row_bands`, `:777` `band_count`, `:783` `band_edge`.
  - `src/develop.rs:613` `crop_source_coords`, `:652` `output_coords_from_crop`, `:1177`
    `ORIENT_TILE` (64), `:1252` `for_each_cropped_active_pixel_in_rows`.
  - `src/warp.rs:286` `source_coord` (`sy = cy + f·(y − cy)`, `f = kr0 + kr1·r² + kr2·r⁴ +
    kr3·r⁶`), `:240` `bilinear_sample_with` (clamps, reads rows `floor(sy)` and
    `min(floor(sy) + 1, h − 1)`), `:424` `warp_sample3`.
  - `src/color.rs:5715` `threaded_warped_colour_takes_the_banded_path` (SPEC-108 AC1 and
    the verify's narrow two-column strong-CA case, `:5725-5737`).
  - `src/lib.rs:204` `DEVELOP_VERSION = "8"`.

## Outputs

- **Files modified:**
  - `src/color.rs`: the warped body becomes the band driver below, for every thread count;
    `fill_camera_banded` and `gather_warped_banded` go; doc comments move (below).
  - `src/demosaic.rs`: the fused kernel's green indexing becomes a type parameter with two
    implementations (the plane, today's, and a four-row ring); a band traversal form that
    takes the ring; `run_row_bands`' queue split out so a band can carry a list of row
    segments.
  - `src/warp.rs`: a crate-private per-row bound of `W`'s read rows.
  - `src/develop.rs`: whatever the gather needs to map a band's tile (likely
    `crop_source_coords` / `output_coords_from_crop` used as today, `pub(crate)` already).
  - `tests/threaded.rs`, `tests/colour_warp.rs`, `tests/leica_colour.rs` (Failing Tests).
  - `CHANGELOG.md`: one `[Unreleased]` line: the warped colour develop no longer holds a
    full camera-RGB buffer or green plane; peak memory about 0.6× on the Leica Q3; output
    unchanged.
- **Files created:**
  - `tests/colour_ring_alloc.rs`: the CI memory guard (Failing Tests).
  - `reports/perf/spec-109.toml`: the build's full `just perf-bench` sweep at the defaults
    (scalars and digests only, `DEC-091` item 6). The stage baseline is not replaced.
- **No new public items, flags, options or dependencies.** No `unsafe`. No output change.

### The design (`DEC-093`)

For a sensor whose first `WarpRectilinear` the colour develop applies, every entry
(`develop_color_into`, `develop_color_f32_into` and the threaded forms at any `threads`)
runs, after every existing check on the calling thread in today's order:

1. **Row bounds.** For each crop row `c` (`ActiveArea` row `a = crop_origin_y + c`),
   `[lo(a), hi(a)]`, the lowest and highest `ActiveArea` rows the bilinear sample of any
   crop column of that row can read, widened by one row each side and clamped to
   `[0, A_h − 1]`. Computed without visiting every pixel: for fixed `a`, `sy(x)` is
   monotone in `x` between the breakpoints `x = 0`, `x = A_w − 1`, `x = cx` and the columns
   where `f'(u) = 0` on each side of `cx` (`f` is a cubic in `u = r²`, so at most two), so
   the extremes are among `source_coord` at the integer columns either side of each
   breakpoint inside the crop (at most about 12 evaluations a row). Any non-finite `sy`, or a
   coefficient set where the argument does not hold, makes that row's bound the whole
   `[0, A_h − 1]`. Then the suffix minimum of `lo` and the prefix maximum of `hi` over each
   band (so eviction and arrival are monotone). The bound is conservative by construction;
   a read outside it is a miss (item 5).
2. **The band plan.** `n = band_count(crop_h, threads)` bands of crop rows with
   `band_edge` (`u128`, `DEC-092`). For each band, its tiles of `K` crop rows (`K = 16` on
   orientations 5 to 8, where one tile row is an output column; any `K ≥ 1` on 1 to 4; the
   build may choose `K` in `1..=64` and records it), its develop window
   `[min lo, max hi]` and its ring height `R_b = max over its tiles of
   (prefix-max hi − suffix-min lo + 1)`. **Hostile cap:** while `n > 1` and
   `sum R_b > A_h`, halve `n` (`n = ⌈n / 2⌉`) and re-plan. So the rings together never hold
   more rows than today's buffer (a hostile `W` cannot multiply memory by `threads`), and
   `n = 1` always fits (`R_1 ≤ A_h`). Deterministic, and output-invariant like every band
   choice.
3. **`dst` carving.** Each band's output pixels as a list of disjoint `&mut` row segments:
   for orientations 1 to 4 its output rows (crop rows `[c0, c1)`, or `[ch − c1, ch − c0)`
   for 3 and 4), each a whole row; for 5 to 8 one column segment of every output row
   (output columns `[c0, c1)` for 5 and 8, `[ch − c1, ch − c0)` for 6 and 7,
   `src/develop.rs:613-635`). Built once on the calling thread with `split_at_mut_checked`.
   The bands run on `run_row_bands`' queue (split out to take a payload per band: the
   spawned threads and the calling thread drain it, first error by band order, a refused
   spawn means fewer workers).
4. **Each band.** It allocates its camera ring (`3·A_w·R_b` `u16`), a slot table for its
   window (`ActiveArea` row to ring offset, no per-sample division), its band traversal's
   work (`RING` rows plus the four-row green ring) and, with the CA step, its `CaDelay`
   ring (`ca_ring_len(H, width)`). It runs one band traversal over sensor rows
   `[top + lo_b − H, top + hi_b + 1 + H)` clamped to the plane (no `H` without the CA step),
   with the green ring, through a `CaDelay` with `keep = top + lo_b .. top + hi_b + 1` (or
   straight, without the CA step), writing each `ActiveArea` pixel into its ring slot
   (`ActiveWindow`). When `ActiveArea` row `a` completes, it gathers every pending tile
   whose prefix-max `hi` is at most `a`, in order. Each tile pixel is computed exactly as
   today: its `ActiveArea` position (crop origin plus `crop_source_coords`), the identity
   copy or `warp_sample3` reading the ring, and the entry's `store`, into its segment.
   After the traversal it flushes the delay and gathers any tile left.
5. **Misses.** The ring read checks that the row is in the current tile's window. A row
   outside it is a miss: it reads `0`, as an out-of-buffer read does today, and the band
   counts it. No miss is reachable when the bound is right; the count is returned to the
   crate-private `_bands` report (AC1), and every tier-A test asserts it is zero.

**What does not change.** The errors and their order (every check before item 1, on the
calling thread). `DEVELOP_VERSION` `"8"`, `MONO_MIX_VERSION` `"1"`. The unwarped colour
develop, the sensor-geometry planes, the mixer, the developed mix and their scratch forms
(they keep the green plane and their code; Non-Goals). The CA halo `H` (`DEC-092`).

**Memory, projected** (load and `dst` from the baseline, the probe's rings at `K = 16`,
plus about 2 to 4 MB of band work, delay rings, slot tables and segment lists):

- Q3 `u16`: T = 1 about 591 MB (0.56× of 1,062); T = 8 about 648 MB (0.61×).
- Q3 `f32`: T = 1 about 953 MB (0.67× of 1,424); T = 8 about 1,010 MB (0.71×).
- Q2 `u16`: about 478 and 522 MB (0.56× and 0.62× of 846). `f32`: about 759 and 803 MB
  (0.67× and 0.71× of 1,126).
- SL3 `u16`: about 568 and 580 MB (0.54× and 0.55× of 1,050). `f32`: about 930 and 942 MB
  (0.66× and 0.67× of 1,412).
- Saved on the Q3: about 471 MB single-threaded and about 422 MB at T = 8 against
  SPEC-108's measured peaks, `u16` and `f32` alike.

**Time, projected.** Single-threaded, the band develops 0.978× the rows (the never-read edge
rows go) and the gather is unchanged, so about 1.0× the baseline. At T = 8 the busiest band
develops 1.16× an even share on the Q2 and Q3 (1.03× on the SL3), and develop and gather now
share one band rather than two barriers. If the develop is half of a band's time, that is
about +8 % against SPEC-108 on the Q2 and Q3 and +2 % on the SL3, inside the 1.10× ceiling
but not by much. If it fails, the lever is cost-balanced band edges (narrower edge bands;
the probe puts the busiest band 3 % above an ideal split, so balancing buys little) or a
smaller `K`; the number is reported, not widened.

## Acceptance Criteria

Every threshold below is pre-registered against a named row of
`reports/perf/stage-041-baseline.toml` (`DEC-091` item 6) or SPEC-108's verify numbers
(HANDOFF-218, `just perf-bench` on `58d711f`), measured on the baseline's machine with
`just perf-bench` at the defaults (T = 8 for the threaded rows). A number outside its bound
is reported in the handback with its cause, never fixed by widening the bound.

- [ ] **AC1, the ring path runs, and never misses.** Every warped entry, single-thread and
      threaded at any `threads`, runs the band driver for every orientation 1 to 8, with and
      without the CA step. The crate-private report (today's
      `develop_color_into_threaded_bands`, extended; the single-thread entry gets the same
      observation point) returns the band count, each band's ring rows and the miss count. A
      tier-A unit test asserts the band count is `band_count(crop_h, T)` (or the halved count
      on the hostile fixture), every ring is shorter than `A_h` on a fixture whose reach is
      small, and the misses are zero (Failing Tests).
- [ ] **AC2, bit-identical to `main` on the synthetic fixtures.** Before the change, the
      build computes FNV-1a digests on `main` of the warped single-thread `u16` and `f32`
      outputs of every fixture of `tests/threaded.rs`'s warped test and `tests/colour_warp.rs`
      AC8 (every Bayer phase, variant, set shape and orientation), plus the new fixtures
      below, and pins them in a tier-A test. After it, every entry at T = 1, 2, 3, 4, 5, 7, 8,
      13 and 64 equals the pins. The old body is gone, so the pins are the only tier-A
      oracle for "unchanged".
- [ ] **AC3, bit-identical on the held warped bodies.** In
      `tests/leica_colour.rs::ac7_the_opcode_files_develop`, the Q2, Q3 and SL3
      single-thread `u16` and `f32` forms still equal `DEVELOPED_PINS`, and the threaded
      forms equal them at T = 2, 3, 4, 5, 7, 8, 13 and 16. Tier B, local only.
- [ ] **AC4, the corpus sweep is unchanged.** `just perf-bench` at the defaults exits 0
      against the committed baseline (every digest on all six bodies, every threaded form
      equal to its single-thread form, the scratch mix equal to the mix), committed as
      `reports/perf/spec-109.toml` from a clean build commit. And a throwaway main-versus-
      branch sweep over every colour DNG of the corpus, `u16` and `f32`, at T = 1, 2, 3, 4,
      5, 7, 8, 13, 16, 20 and 64, matches line for line (the SPEC-108 verify's form; its
      count of lines is recorded).
- [ ] **AC5, peak memory ceilings.** In that sweep, each row's peak RSS is at most its
      bound, as a ratio of its baseline row:
      - **`u16`, at most 0.70×:** `colour_u16` and `colour_u16_threaded` on the Q2 (≤ 592 MB,
        both), the Q3 (≤ 743 MB) and the SL3 (≤ 735 MB).
      - **`f32`, at most 0.78×:** `colour_f32` and `colour_f32_threaded` on the Q2 (≤ 878 MB),
        the Q3 (≤ 1,111 MB) and the SL3 (≤ 1,101 MB).
      - Projected 0.54× to 0.62× (`u16`) and 0.66× to 0.71× (`f32`). Falsifier: any of the
        twelve above its bound.
- [ ] **AC6, the T = 8 time ceiling.** Each of the six threaded warped rows' best time is at
      most 1.10× SPEC-108's verify time: Q2 `colour_u16_threaded` ≤ 526 ms and
      `colour_f32_threaded` ≤ 531 ms, Q3 ≤ 669 and ≤ 662 ms, SL3 ≤ 692 and ≤ 682 ms (0.15× to
      0.16× of their baseline rows). Falsifier: any of the six above its bound.
- [ ] **AC7, the single-thread time ceiling.** Each of the six single-thread warped rows
      (`colour_u16`, `colour_f32` on the Q2, Q3 and SL3) is at most 1.10× its baseline row:
      Q2 ≤ 3,826 and ≤ 3,765 ms, Q3 ≤ 4,740 and ≤ 4,846 ms, SL3 ≤ 4,736 and ≤ 4,844 ms.
      Projected about 1.0×. Falsifier: any of the six above its bound.
- [ ] **AC8, nothing else moves.** Every other row (the M11, Pixel and Q2 Monochrom rows,
      and every non-colour entry on the warped bodies) is within `DEC-091`'s 10 % time and
      2 % peak noise bands of its baseline. They run code whose machine code this spec
      keeps (the plane indexing of the kernel). Informational: a row outside is reported
      with a re-run, not failed.
- [ ] **AC9, errors, versions, scratch.** The errors and their order stay as today (the
      refusal tests in `tests/colour_warp.rs` AC6 and `tests/threaded.rs` pass unchanged).
      `DEVELOP_VERSION` stays `"8"` and `MONO_MIX_VERSION` `"1"`. The scratch forms still
      allocate nothing (`tests/develop_scratch_alloc.rs` and the other `*_alloc` binaries
      pass unchanged). No `unsafe`, no new dependency, no `pub` item added or changed.
- [ ] **AC10, the CI memory guard.** `tests/colour_ring_alloc.rs` (tier A) shows the warped
      colour develop's largest live allocation is a ring, not a buffer (Failing Tests).
- [ ] **AC11, the gates.** `just test`, `just lint-ci`, `just fmt-check`, `just doc-check`,
      `just lint-no-allow`, `just wasm-check` and `just validate` pass; CI is green.

## Failing Tests

All tier A unless marked; CI runs the tier-A ones.

- **`src/color.rs`, `#[cfg(test)] mod tests`**
  - `warped_colour_is_main_s_bytes` (AC2): the pinned digests, computed on `main` before
    the change (the build records the commit), for each fixture and orientation, `u16` and
    `f32`, compared at every listed thread count. It passes on `main` by construction; it is
    the oracle the rest of the change is held to.
  - `warped_colour_runs_the_ring_and_never_misses` (AC1): replaces
    `threaded_warped_colour_takes_the_banded_path` (`:5715`, moved assertion below). Same
    three cases (the `N = 3` differing sets, `N = 1`, the verify's narrow two-column
    strong-red `ActiveArea`, `:5725-5737`), orientations 1 to 8, T = 1, 2, 4, 7, 22 and
    `usize::MAX`: the report's band count, each ring's rows equal to what the bound predicts
    for the fixture (a value the test computes from the bound function, plus a hand-checked
    one for one case), and zero misses; and the output equals the pins.
  - `ring_bands_overlap_when_the_reach_exceeds_a_band` (AC1, AC2): a new fixture, a strong
    barrel `W` on a tall narrow `ActiveArea` (for example 6 × 48 at T = 8, six-row bands)
    whose reach is larger than a band, so neighbouring bands develop shared rows and the
    edge bands' windows reach past their own rows. Equals the pins at every T; misses zero.
  - `the_hostile_cap_halves_the_bands` (AC1): a `W` whose read rows span the whole
    `ActiveArea` for every row (for example `kr = [0, 0, 0, 0]`, every read at the optical
    centre, plus a variant with a huge `kr1`), at T = 8: the report shows `n` halved until
    the rings' rows sum to at most `A_h` (the expected `n` stated in the test), no miss, and
    the pinned bytes.
  - `row_bounds_contain_every_read` (AC1): for a grid of radial sets (barrel, pincushion,
    a cubic with both critical points inside `[0, 1]`, centres at 0, 0.5 and 1, one-pixel and
    two-pixel axes) on small planes, the bound function's `[lo, hi]` for every row contains
    `floor(sy)` and `min(floor(sy) + 1, h − 1)` of every column, computed by brute force
    with `source_coord`. Distinguishing: a bound that drops the critical-point candidates
    fails on the two-critical-point set.
- **`src/demosaic.rs`, `#[cfg(test)] mod tests`**
  - `green_ring_traversal_equals_the_plane` (AC2): `develop_rows_banded_in` with the
    four-row green ring emits the same `(pixel, r, g, b)` sequence as with the plane, for
    every Bayer phase, odd and even band tops, bands at the top and bottom edges (where the
    border path reflects), and the whole plane.
- **`tests/colour_ring_alloc.rs`** (AC10, new): a counting global allocator, as
  `tests/develop_scratch_alloc.rs` uses. On a synthetic warped colour sensor of
  64 × 256 with a small reach (a few rows) and the CA step, at T = 1 and T = 4, the largest
  single allocation made inside `develop_color_into` / `develop_color_into_threaded`
  (excluding `src` and `dst`, which the test owns) is at most a quarter of the `3·A` camera
  buffer, and no allocation is the `w·h` green plane's size or larger. It fails on `main`,
  where the buffer and the green plane are allocated. Runs in the suite's debug pass with
  the other `*_alloc` binaries (`app.just`'s third test command), so opt-level 3 cannot
  hide it.
- **`tests/threaded.rs::threaded_colour_develop_with_a_mandatory_warp_equals_single_threaded`**
  (AC2): the thread list becomes `[1, 2, 3, 4, 5, 7, 8, 13, 64]` (already SPEC-108's); its
  doc comment says one ring path for every thread count (`DEC-093`).
- **`tests/colour_warp.rs::ac8_threads_give_the_same_bytes`** (AC2): unchanged lists; doc
  comment as above.
- **`tests/leica_colour.rs::ac7_the_opcode_files_develop`** (AC3, tier B): unchanged lists;
  it already compares with `DEVELOPED_PINS`.

**Rule-clause map (`DEC-093`).**

- Item 1, the bound and its breakpoints: `row_bounds_contain_every_read`; the ring rows in
  `warped_colour_runs_the_ring_and_never_misses`.
- Item 1, the non-finite fallback: `the_hostile_cap_halves_the_bands`' huge-`kr1` variant.
- Item 1, suffix-min and prefix-max: `ring_bands_overlap_when_the_reach_exceeds_a_band`
  (a barrel whose per-row bounds are not monotone at the band's edge rows would need it;
  the probe found all three bodies monotone, so the fixture must be one where the raw
  per-row bounds of a tile are not, and the test says which rows).
- Item 2, `band_count` and `band_edge`: T = 22 and `usize::MAX` in the AC1 test.
- Item 2, the hostile cap: `the_hostile_cap_halves_the_bands`.
- Item 3, the carving, for each orientation's flip and transpose: orientations 1 to 8 at
  T ≥ 2 in the AC1 and AC2 tests.
- Item 4, the band develop window with `H` (CA) and without (`N = 1`): the AC1 cases; the
  narrow strong-red case kills a halo two rows short (`DEC-092`; `H − 1` stays equivalent).
- Item 4, gathering a tile only when its rows have arrived: the overlap fixture (a tile
  gathered one row early reads a row not yet written, a miss).
- Item 4, the green ring: `green_ring_traversal_equals_the_plane`, and the AC2 pins.
- Item 5, misses: every tier-A test asserts zero.
- "Every check on the calling thread, in today's order": `colour_warp.rs` AC6's refusal
  tests.

**Distinguishing fixtures for the pre-registered mutants.** The build shows each red by a
temporary patch (kept in a scratch copy, or reverted in the same command) and records the
failing test in the handback:

1. The bound drops the critical-point candidates: `row_bounds_contain_every_read` on the
   two-critical-point set.
2. The bound's one-row widening removed: may be equivalent on every fixture (a read row is
   an integer the candidates already reach); if it survives, the handback says so and why,
   as `DEC-092` did for `H − 1`.
3. A tile gathered when its prefix-max `hi` is one row ahead of the arrived rows (`<` for
   `≤`): the overlap fixture's miss count.
4. The ring height one row short (`R_b − 1`): a miss on the overlap fixture.
5. Orientation 6 carved as 5 (no column flip): orientation 6 at T ≥ 2, the pins.
6. The band develop window without the CA halo: the narrow strong-red case at T ≥ 2.
7. The green ring at three rows: `green_ring_traversal_equals_the_plane`.
8. The hostile cap removed: `the_hostile_cap_halves_the_bands` (its band count, and the
   rings' sum above `A_h`).

**Moved assertions and text.**

- `src/color.rs:5715` `threaded_warped_colour_takes_the_banded_path` asserts the report is
  `Some((min(T, A_h), min(T, out_h)))`, SPEC-108's two phases. It becomes the AC1 test above
  (one band count, ring rows, misses), and the single-thread entry reports too (it reported
  `None` for `threads <= 1`).
- `src/color.rs:1860-1879` (`develop_color_warped`'s doc: the buffer, the two phases),
  `:1995-2004` and `:2061-2069` (the two phase functions, which go), the threaded entries'
  docs at `:2428-2432`, and `develop_color_into`'s doc at `:392` ("`3·A` samples besides the
  green plane, and its threaded forms band it"): the ring per band of crop rows (`DEC-093`).
- `src/demosaic.rs:798-848` (`develop_color_fused`'s doc, "keeps the finalised green in a
  caller-owned `w·h` `green` plane"): the green indexing is a parameter; the plane is one
  form, the four-row ring the other.
- `tests/threaded.rs:384-391` and `tests/colour_warp.rs` AC8's doc: one ring path.

## Non-Goals

- The green ring for every other colour caller (the unwarped develop, the sensor-geometry
  planes, the mixer, the developed mix's strips). It would take about 121 MB off the M11's
  and the warped bodies' other entries, but it changes their memory and their scratch sizes.
  FU-1, its own backlog line.
- A tiled or streaming raw decode, or a smaller `dst` (the caller's).
- Speeding up the warp gather or the CA step (SPEC-099 FU-8, its own line).
- Threading the unwarped colour develop's orientations 5 to 8 (`DEC-044`'s fallback stays).
- A new public entry, option, thread pool or dependency.

## Notes for the Implementer

- **The kernel change first, alone.** Make the green indexing a generic parameter of
  `develop_color_fused_in` (a small trait, or a const generic row mask: the plane computes
  `row·w`, the ring `(row & 3)·w`), pass the plane everywhere, and check that the gates and
  `just perf-bench`'s unwarped rows are unchanged before building on it. Compute the three
  green row offsets once per row, not per pixel; the plane form must stay today's code.
- **Reuse the rows form.** The band develop is `srgb_linear_plane_rows_shifted`'s shape
  (`src/color.rs:1660`) with a ring sink: `CaDelay` with `keep`, flushed at the end.
- **Row completion.** `CaDelay::finish` hands a row on pixel by pixel; the ring sink knows a
  row is complete when its last `ActiveArea` column is written. Without the CA step the
  traversal emits row-major too.
- **No per-sample division in `read`.** A slot table indexed by `a − lo_b`, or a
  power-of-two `R_b` with a mask (it can double the ring; prefer the table).
- **Panic-free.** Every index through `.get`, every count checked or saturating
  (`DEC-009`); the probe in the notes folder is a measurement aid with raw arithmetic.
- **The pins first.** Compute AC2's digests on `main` before touching the code and commit
  the test with them; it is the only tier-A proof the bytes did not move.
- **Hostile inputs.** SPEC-100 FU-2 (a hostile halo makes each strip develop the whole
  plane) still holds; the hostile cap bounds the rings, not the halo.
- The perf sweep takes about 12 minutes and needs a quiet machine. Run it in the background
  from a clean commit and record the machine state.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Name an ill-conditioned coefficient fixture in the design's Failing Tests, and require
   the stable root form for item 1's breakpoints. The design argued the bound's monotonicity
   exactly but said nothing about how the roots of `f'` are computed, and every held file's
   coefficients are well-conditioned, so the build's corpus sweep, tier-A pins and mutants
   all passed on the textbook formula; only the verify's vanishing-`kr3` fixture showed the
   ring silently reading 0. Also price the ring gather's per-read cost in the design probe:
   the first build was about 12 % slow and spent a profiling and re-measure round on it.

2. **Does any template, constraint, or decision need updating?**
   — DEC-093 is promoted to accepted at this ship. It now records the verify's V-1 (the
   roots of `f'` by the stable form `q = −(b + sign(b)·√disc) / 2`, roots `q / a` and
   `c / q`, pinned by the `vanishing-cubic` fixtures and two seeded sweeps), that the
   hostile cap folds small planes to one band by design with the output unaffected, that
   the one-row widening makes the no-widening, one-row-early, `H − 1` and `H − 2` mutants
   equivalent, and the verify's numbers. Its amendment lines are written into DEC-092,
   DEC-088 item 2 and DEC-042. No template change. Signal
   `closed-form-numeric-needs-extreme-magnitude-fixtures` takes its second instance (N=2,
   broadened to ill-conditioned coefficients: numeric code needs adversarial fixtures beyond
   the corpus). Signal `token-estimate-undershoots-corpus-probing-specs` takes this spec as
   an undershoot of about 1.4 times, not the several-fold kind, so it stays at N=2.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new one. SPEC-109 FU-1, the four-row green ring for every other colour caller, is
   already a STAGE-041 candidate line after the CA-step speed-up, and neither the build nor
   the verify filed another.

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
   — Before, a Leica Q3 warped colour develop (`u16`) peaked at 1,062 MB, about 1.07 GB at
   8 threads, because it held a full `ActiveArea` camera buffer (363 MB) and a green plane
   (121 MB). Now each band of crop rows streams through its own camera-row ring and a
   four-row green ring, and the peak is 592 MB single-threaded and 660 MB at 8 threads
   (0.56× and 0.62×; `f32` 954 and 1,022 MB, 0.67× and 0.72×), at about 0.62 s at 8 threads
   (619 and 632 ms), SPEC-108's speed-up kept and every output byte unchanged.
