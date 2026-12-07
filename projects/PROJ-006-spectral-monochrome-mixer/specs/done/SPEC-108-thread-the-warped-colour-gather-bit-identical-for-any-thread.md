---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-108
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
  to_agent: claude-opus-5           # HANDOFF-217; filled when HANDOFF is created (any agent — see docs/porting.md)
  created_at: 2026-11-29

references:
  decisions: [DEC-092, DEC-088, DEC-087, DEC-044, DEC-091]
  constraints: [no-panics-on-untrusted-input, no-new-top-level-deps-without-decision, no-copyleft-dependencies]
  related_specs: [SPEC-051, SPEC-099, SPEC-100, SPEC-107]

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
value_link: "lowers the run time of the warped colour develop, the colour path onyx exports the Q2, Q3 and SL3 through, about 7x at 8 threads with every output unchanged"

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
  tokens_estimate: 43000000         # design 12M + build 16M + verify 11M + ship 4M
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 16140603
      estimated_usd: 11.74
      duration_minutes: 24
      recorded_at: 2026-11-29
      notes: "Design in a side session started by the PROJ-006 orchestrator: reading, a throwaway prototype of DEC-092 timed with just perf-bench on the Q2, Q3 and SL3 (T = 1 to 33) plus a warp-reach probe, DEC-092, this design, HANDOFF-217 and the build prompt. A FLOOR measured just before the commit over transcript 49041079-bd30-445a-a1f6-1fc4a3c0c4e2.jsonl (64 unique message.ids, all claude-opus-5-5, no subagents): input 127 + cache-creation 211,801 (all 1-hour) + cache-read 11,879,029 + output 53,968, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript's first-to-last timestamp at measurement. The PR and CI watch that follow are not counted; the ship re-sums the whole transcript. Re-summed at ship (2026-11-29) over the whole transcript (79 unique message.ids, all claude-opus-5-5, no subagents): input 161 + cache-creation 224,801 (all 1-hour) + cache-read 15,853,242 + output 62,399, priced as above; the floor was 12,144,925 / 9.41 USD and 12 minutes. Duration is the whole transcript's first-to-last timestamp. Counted here, so the STAGE-041 orchestration cost must not count this transcript again."
    - cycle: build
      handoff: HANDOFF-217
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 13165134
      estimated_usd: 9.58
      duration_minutes: 45
      recorded_at: 2026-11-29
      notes: "A FLOOR measured before the commit and the PR over transcript be221e7e-c968-4cd6-a46c-23e5a7fabb7c.jsonl (57 unique message.ids, all claude-opus-5-5, no subagents): input 122 + cache-creation 175,621 (all 1-hour) + cache-read 9,984,276 + output 41,057, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript's first-to-last timestamp. The PR and CI watch are not counted. Re-summed at ship (2026-11-29) over the whole transcript (70 unique message.ids, all claude-opus-5-5, no subagents): input 152 + cache-creation 188,492 (all 1-hour) + cache-read 12,927,429 + output 49,061, priced as above; the floor was 10,201,076 / 7.78 USD and 34 minutes. Duration is the whole transcript's first-to-last timestamp."
    - cycle: verify
      handoff: HANDOFF-218
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 19164995
      estimated_usd: 13.05
      duration_minutes: 116
      recorded_at: 2026-11-29
      notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the handback commit over transcript 78b4cd9b-1385-414c-8e30-f9d831bc4612.jsonl (86 unique message.ids, claude-opus-5-5, no subagents): input 171 + cache-creation 182,055 (all 1-hour) + cache-read 14,950,999 + output 48,320, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. The duration includes a machine crash and reboot mid-run. The commit, PR and CI wait come after. Re-summed at ship (2026-11-29) over the whole transcript (101 unique message.ids, all claude-opus-5-5, no subagents): input 205 + cache-creation 201,347 (all 1-hour) + cache-read 18,900,144 + output 63,299, priced as above; the floor was 15,181,545 / 10.50 USD and 105 minutes. The crash (about 19:44 to 19:53 UTC) and the resume are both in this one transcript, one sessionId, and the resume appended to the same file: the first interrupted tool result after it is at 19:53:46. Deduplication by message.id counts each assistant message once (198 assistant lines, 102 ids, one of them a synthetic interruption message with no usage counted), so nothing from before the crash is counted twice. Duration is the whole transcript's first-to-last timestamp, crash included."
    - cycle: ship
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 3052424
      estimated_usd: 2.84
      duration_minutes: 3
      recorded_at: 2026-11-29
      notes: "Ship in a side session started by the PROJ-006 orchestrator: re-summing the three earlier transcripts, DEC-092 promoted with the verify's notes and its amendment lines in DEC-088 and DEC-044, reflection, signal, the STAGE-041 backlog and the brief, archive, brag. A FLOOR, measured from transcript ad4fce22-be08-4973-acde-0b612b42ed1c.jsonl (23 unique message.ids, all claude-opus-5-5, no subagents) before the commit, the PR and the CI watch: input 48 + cache-creation 101,139 (all 1-hour) + cache-read 2,936,781 + output 14,456; duration is the first-to-last timestamp at measurement, priced as the design."
  totals:
    tokens_total: 51523156
    estimated_usd: 37.21
    session_count: 4
shipped_at: 2026-11-29
---

# SPEC-108: Thread the warped colour gather, bit-identical for any thread count

## Context

STAGE-041 (PROJ-006) makes the colour, warp and mixer paths cheaper without changing a
single output. This is the second line of its backlog, ordered first by the SPEC-107
baseline: SPEC-100's FU-4.

SPEC-100 (`DEC-088` item 2) made the colour develop apply a mandatory first
`WarpRectilinear`: the CA step, then `W` on the camera triple before the matrix. Its
threaded forms fall back to the single-thread body under that warp, so the bytes are the
same by construction. The SPEC-107 baseline (`reports/perf/stage-041-baseline.toml`, M4 Pro,
best of 5, T = 8) shows what that costs:

- Q3 `colour_u16_threaded` 4,273 ms against `colour_u16` 4,309 ms. The SL3 and Q2 are the
  same (4,308 / 4,305 ms and 3,522 / 3,478 ms).
- The unwarped M11 and Pixel 7 Pro thread at 7.2× and 6.9×.

The Q2, Q3 and SL3 are the bodies onyx exports through this path, and the Q3 and SL3 are
orientation 8.

## Goal

With `threads >= 2` and a warp the colour develop applies, `develop_color_into_threaded`
and `develop_color_f32_into_threaded` run the warped body over disjoint bands on `threads`
scoped threads (`DEC-092`). The output stays byte-identical to the single-thread entry for
every thread count, and the Q2, Q3 and SL3 threaded rows run at least 5× faster at T = 8 with
the peak memory unchanged within 2 %.

## Inputs

- **Files to read:**
  - `decisions/DEC-092-*.md`: the rule this spec implements.
  - `decisions/DEC-088-*.md` item 2 (the warped colour develop) and `DEC-087` item 4 (the
    CA delay ring and its rows form).
  - `decisions/DEC-091-*.md`: the measurement rule; the targets below are ratios against
    named rows of `reports/perf/stage-041-baseline.toml`.
  - The prototype this design measured:
    `~/Library/Application Support/Claude/side-session-notes/local_b96e1f4e-3647-4291-8ea1-c0380156642b/spec-108-design-prototype.diff.txt`
    (outside the repo; a throwaway, not lint-clean, see Notes).
- **Related code paths** (cited from `origin/main` at `df8a99e`):
  - `src/color.rs:463` `develop_color_into` and `:554` `develop_color_f32_into`: the warped
    branch at `:472-487` and `:562-575` calls `develop_color_warped`.
  - `src/color.rs:1840` `develop_color_warped`: the camera buffer at `:1863`, filled by
    one whole-plane fused traversal through the `CaDelay` (`:1873-1897`), then the gather
    `for_each_cropped_active_pixel` at `:1917`, reading the buffer through `read`
    (`:1906-1914`) and `warp::warp_sample3`.
  - `src/color.rs:1630` `srgb_linear_plane_rows_shifted`: the CA rows form that phase 1
    copies (the band develops `H` rows each side, the `CaDelay` keeps its own rows).
  - `src/color.rs:1948` `CaDelay`, `:1963` `ca_ring_len`, `:1450` `ActiveWindow`.
  - `src/color.rs:2242` `develop_color_into_threaded` and `:2279`
    `develop_color_f32_into_threaded`: the fallback at `:2253` and `:2290`
    (`threads <= 1 || colour_warp_applies(sensor)`); `colour_warp_applies` at `:1769`.
  - `src/demosaic.rs:584` `develop_rows_banded` (`BAND_HALO` 3 at `:564`) and `:712`
    `run_row_bands` (disjoint bands, a shared queue the calling thread also drains, first
    error by band order).
  - `src/develop.rs:1224` `for_each_cropped_active_pixel`, `:613` `crop_source_coords`
    (private today), `:1190` `for_each_out_pixel` (64-pixel tiles for orientations 5 to 8,
    for the cache).
  - `src/warp.rs:424` `warp_sample3`.
  - `src/lib.rs:204` `DEVELOP_VERSION = "8"`.

## Outputs

- **Files modified:**
  - `src/color.rs`: the warped body takes a thread count; the two threaded entries route a
    warped sensor to it instead of falling back; doc comments updated (below).
  - `src/develop.rs`: a row-range form of the gather's position map, or
    `crop_source_coords` made `pub(crate)`, whichever the build prefers.
  - `tests/threaded.rs`, `tests/colour_warp.rs`, `tests/leica_colour.rs`: more thread
    counts (Failing Tests).
  - `CHANGELOG.md`: one `[Unreleased]` line under a `### Changed` (or `### Performance`)
    heading: the threaded colour forms now thread a mandatory warp; output unchanged.
- **Files created:** `reports/perf/spec-108.toml`, the build's full `just perf-bench`
  sweep at the defaults (scalars and digests only, `DEC-091` item 6). The stage baseline is
  not replaced.
- **No new public items, flags, options or dependencies.** No `unsafe`.

### The design (`DEC-092`)

When the threaded entry has `threads >= 2` and `colour_warp_applies(sensor)`:

1. Run every check of the single-thread entry, in its order, on the calling thread: the
   same function (`develop_color_into`'s body with a thread count) so the errors cannot
   drift.
2. **Phase 1.** Allocate the `3·A` camera buffer as today. `run_row_bands(camera, 3·aw, ah,
   threads, ..)`: band `[a0, a1)` of `ActiveArea` rows is sensor rows
   `[top + a0, top + a1)`.
   - Without the CA step: `develop_rows_banded` over those rows; each emitted pixel inside
     the `ActiveArea` columns is written at `(y − top − a0)·aw + (x − left)` triples into
     the band's slice.
   - With it: develop `[s0 − H, min(s1 + H, height))` and push through a band-local
     `CaDelay` with `keep = s0..s1` and its own `ca_ring_len(H, width)` ring, flushed at
     the end, exactly as `srgb_linear_plane_rows_shifted` does.
3. **Phase 2.** After the join, `run_row_bands(dst triples, out_w, out_h, threads, ..)`.
   For each output pixel of the band: the `ActiveArea` position of the single-thread map
   (crop origin plus `crop_source_coords`), the identity copy or `warp_sample3`, and the
   entry's own `store`. Visit the band in 64 × 64 tiles (or any order: order never enters
   a value), so orientations 5 to 8 keep the single-thread path's cache behaviour.
4. `threads <= 1` stays a straight call to the single-thread entry, and the single-thread
   warped body stays exactly as it is.

**Bit-identity.** Every output sample is a pure function of the camera buffer, `W`, the
matrix and its position. Phase 1's buffer equals the single-thread buffer sample for
sample (the band traversal equals the whole plane, `DEC-044`; the CA rows form equals the
whole-plane step, `DEC-087` item 4). Phase 2 runs the same per-pixel functions. No value
is reduced across threads.

**Memory.** Phase 1's working memory is one band's green rows plus `BAND_HALO` (and `H`
each side), the `RING` cache, and one CA ring of `3·(2H + 2)·width` samples per running
band. It is freed before phase 2. In all, about one green plane plus a halo and a ring per
band, which is the single-thread green plane, partitioned. The probe measured about +1 MB
per band on the Q3.

### Design probe (2026-11-29, this machine, release, `just perf-bench`)

The prototype (the diff named in Inputs) on `df8a99e`, Mac16,8, M4 Pro, 14 logical cores,
rustc 1.99.1. Best of 5 at T = 8 unless noted; every digest equals `DEVELOPED_PINS` and its
single-thread form, and every run exited 0 against the committed baseline.

- Q3 `colour_u16_threaded`: 586 ms (0.14×), peak 1,070.6 MB (1.01×), `3a822d1812f19464`.
- Q3 `colour_f32_threaded`: 587 ms (0.14×), 1,433.8 MB (1.01×), `6af7d2cd38f95e42`.
- SL3: 592 ms and 596 ms (0.14×), 1,058.2 MB and 1,419.7 MB (1.01×), `1d8d6442e403cd46` and
  `d5f79bb4f80cb5d0`.
- Q2: 442 ms and 445 ms (0.13× and 0.14×), 853.3 MB and 1,133.8 MB (1.01×),
  `15fde0a3aad3b45e` and `bd4bee088e773f2c`.
- Q3 `colour_u16_threaded` by thread count (T = 2, 4 and 14 best of 5; the others one run):
  - T = 1: 4,364 ms, 1,062.0 MB (the single-thread call).
  - T = 2: 2,221 ms (0.52×), 1,063.2 MB.
  - T = 3: 1,620 ms (0.38×), 1,064.2 MB.
  - T = 4: 1,141 ms (0.27×), 1,066.0 MB.
  - T = 5, 6 and 7: 935, 777 and 686 ms; 1,066 to 1,068 MB.
  - T = 9, 11 and 13: 552, 497 and 492 ms; 1,069 to 1,075 MB.
  - T = 14: 460 ms (0.11×), 1,078.7 MB.
  - T = 16: 546 ms, 1,075.4 MB.
  - T = 33: 469 ms, 1,097.9 MB.
  - The digest was `3a822d1812f19464` every time.
- The tier-A thread tests (`tests/threaded.rs`, `tests/colour_warp.rs`) passed unchanged on
  the prototype.
- The warp's vertical reach (for the ring line, not this spec): `max |sy − y|` is 291 rows
  on the Q3, 257 on the Q2 and 24 on the SL3; one warped row spans up to 216, 191 and 21
  source rows; the CA halo `H` is 3 on all three.

## Acceptance Criteria

Every threshold below is pre-registered against a named row of
`reports/perf/stage-041-baseline.toml` (`DEC-091` item 6), measured on the baseline's
machine with `just perf-bench` at the defaults. A number outside its bound is reported in
the handback with its cause, never fixed by widening the bound.

- [ ] **AC1, threads really run under a warp.** `develop_color_into_threaded` and
      `develop_color_f32_into_threaded` with `threads >= 2` on a sensor whose first
      `WarpRectilinear` is mandatory take the banded warped path, for every orientation
      1 to 8, whether or not the CA step runs. A tier-A unit test proves the path is taken
      (Failing Tests), so a build that keeps the fallback fails in CI.
- [ ] **AC2, bit-identical on the synthetic fixtures.** On every Bayer phase and every
      orientation of `tests/threaded.rs`'s odd-top geometry, and on every variant, set
      shape and orientation of `tests/colour_warp.rs`'s AC8, the threaded `u16` and `f32`
      forms equal the single-thread forms bit for bit at T = 1, 2, 3, 4, 5, 7, 8, 13 and at a
      T above the output height and the `ActiveArea` height (64).
- [ ] **AC3, bit-identical on the held warped bodies.** In
      `tests/leica_colour.rs::ac7_the_opcode_files_develop`, the Q2, Q3 and SL3 threaded
      `u16` and `f32` forms equal the single-thread forms at T = 2, 3, 4, 5, 7, 8, 13 and
      16, and the single-thread forms still equal `DEVELOPED_PINS`. Tier B, local only.
- [ ] **AC4, the corpus sweep is unchanged.** `just perf-bench` at the defaults exits 0
      against the committed baseline: every digest on all six bodies equals the baseline,
      every threaded form equals its single-thread form, and the scratch mix equals the
      mix. The sweep is committed as `reports/perf/spec-108.toml` from a clean build
      commit.
- [ ] **AC5, time target at T = 8.** In that sweep, each of these six rows' best time is at
      most **0.20×** its baseline row (a speed-up of at least 5×): Q2, Q3 and SL3
      `colour_u16_threaded` and `colour_f32_threaded`. In ms: Q2 ≤ 704 and ≤ 658, Q3 ≤ 855
      and ≤ 855, SL3 ≤ 862 and ≤ 877. The probe measured 0.13× to 0.14×. Falsifier: any of
      the six above 0.20×.
- [ ] **AC6, peak memory ceiling at T = 8.** Each of those six rows' peak RSS is at most
      **1.02×** its baseline row: Q2 ≤ 863 and ≤ 1,149 MB, Q3 ≤ 1,083 and ≤ 1,452 MB, SL3
      ≤ 1,071 and ≤ 1,440 MB. The probe measured 1.01×. Falsifier: any of the six above
      1.02×.
- [ ] **AC7, nothing else moves.** Every other row of the sweep is within `DEC-091`'s 10 %
      noise band of its baseline time and 2 % of its baseline peak (the unwarped M11 and
      Pixel threaded rows, and every single-thread row, run code this spec does not
      change). Informational: a row outside it is reported with a re-run, not failed.
- [ ] **AC8, errors and versions.** The threaded forms' errors and their order stay the
      single-thread entries' (the existing refusal tests in `tests/colour_warp.rs` AC6 and
      `tests/threaded.rs` pass unchanged). `DEVELOP_VERSION` stays `"8"` and
      `MONO_MIX_VERSION` stays `"1"`. No `unsafe`, no new dependency, and no `pub` item added
      or changed in signature.
- [ ] **AC9, the gates.** `just test`, `just lint-ci`, `just fmt-check`, `just doc-check`,
      `just lint-no-allow`, `just wasm-check` and `just validate` pass; CI is green.

## Failing Tests

All tier A unless marked; CI runs the tier-A ones.

- **`src/color.rs`, `#[cfg(test)] mod tests`** (AC1)
  - `threaded_warped_colour_takes_the_banded_path`: asserts that, for a small synthetic
    sensor with a mandatory `N = 3` warp whose sets differ, for orientations 1 and 8 and
    T = 4, the threaded entry runs phase 1 over `min(T, active_height)` bands and phase 2
    over `min(T, out_height)` bands. The build chooses the observation point (for example a
    crate-private plan function that both the entry and the test call, returning the two
    band counts, or `None` on the fallback). Distinguishing: the fallback mutant (today's
    `colour_warp_applies` early return) returns `None` and fails; the unwarped path is not
    reached because the sensor is warped.
- **`tests/threaded.rs::threaded_colour_develop_with_a_mandatory_warp_equals_single_threaded`**
  (AC2): the thread list `[1, 2, 3, 8]` becomes `[1, 2, 3, 4, 5, 7, 8, 13, 64]`, on every
  Bayer phase and orientation, `u16` and `f32`. Its doc comment says the threaded forms band
  the warped body (`DEC-092`), not that they run the single-thread body.
- **`tests/colour_warp.rs::ac8_threads_give_the_same_bytes`** (AC2): the thread list
  `[2, 3, 8]` becomes `[2, 3, 4, 5, 7, 8, 13, 64]`, over every variant, set shape (`N = 3`
  differing, `N = 3` red-only, `N = 1`) and orientation.
- **`tests/leica_colour.rs::ac7_the_opcode_files_develop`** (AC3, tier B): both thread
  lists `[2, 3, 8]` become `[2, 3, 4, 5, 7, 8, 13, 16]`. Its doc comment drops nothing; the
  test already compares each threaded form with the single-thread form.

**Rule-clause map (`DEC-092`).**

- Phase 1 without the CA step: the `N = 1` and identical-set fixtures of
  `colour_warp.rs` AC8 (`vec![GREEN]`), any T ≥ 2.
- Phase 1 with the CA step, the `H` halo and the band-local ring: the `N = 3` differing-set
  fixtures in both files at T ≥ 5, where a band of the 41-row (and `colour_warp.rs`)
  geometry is a few rows tall, so a band that skips its halo rows reads rows that never
  arrived.
- Phase 1's `ActiveArea` offset (`top`, `left`, the band's first row): the odd-top, odd-left
  geometry of `tests/threaded.rs` (`GEO_W` 22, `GEO_H` 41, `:83-95`).
- Phase 2 on orientations 5 to 8 (the lifted `DEC-044` fallback): orientations 5 to 8 in
  both files.
- Phase 2's band row offset: any T ≥ 2 on any orientation.
- More bands than rows (`min(T, rows)`): T = 64.
- "Every check on the calling thread, in the single-thread order": `colour_warp.rs` AC6's
  refusal tests (`four` at `:320` runs the threaded forms).

**Distinguishing fixtures for the pre-registered mutants.** The build shows each red by a
temporary patch and records the failing test in the handback:

1. The fallback kept (`colour_warp_applies` early return): AC1's unit test fails (the
   output tests cannot see it; that is why AC1 exists).
2. Phase 1 develops a band without its `H` halo: the `N = 3` differing-set cases at T ≥ 5.
3. Phase 1 writes at `(y − top)·aw` without the band's `− a0`: any T ≥ 2.
4. Phase 2 drops the vertical flip or the transposition for one orientation (for example
   uses orientation 1's map for 8): that orientation at any T ≥ 2.
5. Phase 2 band offset `oy` instead of `oy − oy0`: any T ≥ 2.

**Moved assertions and text.** No assertion encodes the fallback by value: the threaded
outputs were equal to the single-thread outputs before and stay equal. The text that
describes the fallback moves:

- `src/color.rs:391-393` (`develop_color_into`'s doc: "its threaded forms run it on one
  thread"): the threaded forms band it (`DEC-092`).
- `src/color.rs:2220-2222` and `:2268-2270` (the threaded entries' docs): a mandatory warp
  is threaded over two banded phases, every orientation included.
- `src/color.rs:1765-1768` (`colour_warp_applies`' doc, "the threaded forms ask this to
  fall back"), if the function stays.
- `tests/threaded.rs:384-387` (the test's doc).

## Non-Goals

- The camera-RGB ring (SPEC-100 FU-3) and dropping the green plane. That is the next
  backlog line; `DEC-092` records what it must keep.
- Threading the unwarped colour develop's orientations 5 to 8 (`DEC-044`'s fallback for
  the unwarped body stays).
- Threading the single-thread entries, the sensor-geometry planes, the mixer or the
  developed mix, or speeding up the CA step itself (SPEC-099 FU-8, its own line).
- A new public entry, option, thread-pool or dependency.

## Notes for the Implementer

- The prototype is a measurement aid, not the code to land. It has raw `+`, `-`, `*`, `/`,
  `%` and `as` casts that the crate's panic-free lints (`DEC-009`) reject. Write the real
  code with the crate's checked or saturating forms, as `develop_color_bands_with` does.
- Keep one source of truth for the checks: route the threaded entry through the same
  function as `develop_color_into` with a thread count, rather than repeating the checks.
- `run_row_bands` needs `T: Send` and a `Sync` closure, so the normalizer and `store`
  need `Sync` bounds on the warped body; `develop_color_bands_with` already has them.
- Phase 2's tiles: the prototype used 64 × 64 tiles inside each band. `ORIENT_TILE` at
  `src/develop.rs:1177` (64, private) is the single-thread tile size; reuse it.
- The perf sweep takes about 12 minutes and needs a quiet machine. Run it in the
  background from a clean commit, as SPEC-107 did, and record the machine state.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Put a fixture in the design's Failing Tests whose real CA reach sits at the halo
   bound. The design named "a band that skips its halo rows" as a mutant, and the build
   killed the no-halo case, but the fixtures' reach sat two or more rows under `H` (the
   bound uses the half-diagonal, the reach the half-height), so `H − 2` passed until the
   verify built a narrow two-column strong-CA case. And name the band-walk invariant as a
   tier-A test: a gather band that visits rows outside its range is invisible in the
   output and costs only time.

2. **Does any template, constraint, or decision need updating?**
   — DEC-092 is promoted to accepted at this ship. It now records the CA halo bound and
   that the `H − 1` mutant is equivalent by construction (`H = ⌈B⌉ + 1`, a bilinear read
   lies at most `⌊B⌋ + 1` rows away), the `u128` band edges, the verify's measured numbers,
   and that the ring spec carries the narrow strong-CA fixture. Its amendment lines are
   written into DEC-088 item 2 and DEC-044. No template change. Signal
   `token-estimate-undershoots-corpus-probing-specs` takes this spec as a mild undershoot
   (about 1.2 times the four-cycle estimate), not the several-fold kind it tracks, so it
   stays at N=2.

3. **Is there a follow-up spec I should write now before I forget?**
   — No new one. The camera-RGB ring (SPEC-100 FU-3) is the next STAGE-041 line, already
   rewritten by this design to keep DEC-092's invariance (one ring per `ActiveArea` band,
   about 260 MB off at T = 8); its spec should carry the verify's narrow strong-CA fixture.
   No follow-up was filed by the build or the verify.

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
   — Before, the threaded colour develop fell back to one thread on every body with a
   mandatory warp, so a Leica Q3 export took 4.3 s at 8 threads (4,273 ms against 4,309 ms
   single-threaded). Now it runs in two banded phases and takes about 0.61 s at 8 threads
   (608.1 ms `u16`, 602.1 ms `f32`, 0.14× the baseline) at the same peak memory (1.01×),
   with the Q2 and SL3 at 0.14× to 0.15× too and every output byte unchanged.
