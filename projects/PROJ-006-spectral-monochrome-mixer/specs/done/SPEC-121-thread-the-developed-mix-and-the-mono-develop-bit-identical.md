---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes a separate implementer agent — context for the
# implementer lives in handoffs/HANDOFF-*.md, not in the spec itself.

task:
  id: SPEC-121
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
  decisions: [DEC-102, DEC-101, DEC-095, DEC-093, DEC-092, DEC-060, DEC-044, DEC-091]
  constraints: [no-panics-on-untrusted-input, oracle-must-be-shown-red, test-before-implementation]
  related_specs: [SPEC-120, SPEC-112, SPEC-109, SPEC-108, SPEC-051, SPEC-113]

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
value_link: "onyx's export paths, the developed mix and the mono develop, run on the caller's threads with every output byte unchanged: the Q3 mix from about 2.3 s to about 0.3 s and the mono develop from about 0.4 s to about 0.07 s at eight threads"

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
  tokens_estimate: 85000000       # design 30M + build 30M + verify 19M + ship 6M (M: three entries, five banded passes, two new test binaries, rounds in build and verify; SPEC-120 S took 78.4M)
  sessions:
    - cycle: design
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 40027191
      estimated_usd: 27.20
      duration_minutes: 80
      recorded_at: 2026-12-05
      notes: "Design in a side session started by the PROJ-006 orchestrator: a prototype in a scratch worktree of main 79477a6 (the three entries, the banded normalise, gather and framed warp, the mix's per-band strip regions), the failing tests written against main (two binaries not compiling, entries_for_cfa_and_mono red) and green on the prototype, seven mutants shown red, the corpus sweep at threads 2, 8 and 64 (672 lines, zero mismatches), five perf-bench rounds per body, then DEC-102, this design, HANDOFF-244 and the build prompt. No repo source edited. The handback reported a floor of 37,414,118 / 25.76 USD before its CI wait. MEASURED AT THE SHIP over the whole transcript 01c414ab-48d9-42a9-95b7-2746dfec2ad3.jsonl (132 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents, no compaction): input 270 + cache-creation 393,425 (all 1-hour) + cache-read 39,492,873 + output 140,623 = 40,027,191, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is the transcript first-to-last timestamp, the PR and its CI wait included. Counted here, so the STAGE-041 orchestration cost must not count this transcript again."
    - cycle: build
      handoff: HANDOFF-244
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 22163945
      estimated_usd: 15.06
      duration_minutes: 91
      recorded_at: 2026-12-05
      notes: "FLOOR measured after the PR opened, before the CI wait, over transcript 3407fd5d-90f0-439e-9398-53c7e355e085.jsonl (90 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 190 + cache-creation 228,442 (all 1-hour) + cache-read 18,984,744 + output 65,236 = 19,278,612, priced per component at 5 and 25 USD per million (cache reads 0.1x, 1-hour writes 2x), so 13.41 USD. RE-SUMMED AT THE SHIP over the whole transcript (100 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents, no compaction): input 214 + cache-creation 237,090 (all 1-hour) + cache-read 21,856,221 + output 70,420 = 22,163,945, same pricing, so 15.06 USD; duration is the transcript first-to-last timestamp, the CI wait included."
    - cycle: verify
      handoff: HANDOFF-245
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 29505103
      estimated_usd: 18.90
      duration_minutes: 76
      recorded_at: 2026-12-05
      notes: "Verify in a side session started by the PROJ-006 orchestrator. A FLOOR measured before the final commit and the CI wait over transcript 5e82f4f0-dc00-46fc-9588-56553437e4be.jsonl (105 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents): input 244 + cache-creation 266,875 (all 1-hour) + cache-read 24,737,824 + output 54,144 = 25,059,087, priced per component at 5 and 25 USD per million (cache reads 0.1x, 1-hour writes 2x), so 16.39 USD. Verdict approved with no source change; FU-1 to FU-3 follow-ups. RE-SUMMED AT THE SHIP over the whole transcript (119 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents, no compaction): input 274 + cache-creation 277,172 (all 1-hour) + cache-read 29,165,975 + output 61,682 = 29,505,103, same pricing, so 18.90 USD; duration is the transcript first-to-last timestamp, the commit, the PR and the CI wait included."
    - cycle: ship
      agent: claude-opus-5-5
      interface: other
      basis: transcript
      tokens_total: 5490440
      estimated_usd: 4.76
      duration_minutes: 30
      recorded_at: 2026-12-05
      notes: "Ship in a side session started by the PROJ-006 orchestrator: the design, build and verify transcripts re-summed, DEC-102 accepted with an acceptance section and amendment lines in DEC-060 section 2 and DEC-095 item 3, the decisions index, the follow-ups table, the reflection, the timeline, archive, the STAGE-041 backlog and the brief, and signal evidence. A FLOOR, measured from transcript 0b2a1296-66eb-4738-9977-9711ee2d4c54.jsonl (36 unique message.ids, largest output_tokens each, all claude-opus-5-5, no subagents) before the commit, the PR and the CI watch: input 71 + cache-creation 152869 (all 1-hour) + cache-read 5314521 + output 22979, priced at 5 and 25 USD per million, cache reads 0.1x, 1-hour writes 2x. Duration is approximate wall time."
  totals:
    tokens_total: 97186679
    estimated_usd: 65.92
    session_count: 4
shipped_at: 2026-12-05
---

# SPEC-121: Thread the developed mix and the mono develop, bit-identical for any thread count

## Context

STAGE-041 (PROJ-006) makes the colour, warp and mixer paths cheaper without changing a
single output. This spec takes the stage's candidate line "a threaded developed mix and
mono develop" (SPEC-112 design candidate (f)), which onyx asked for in its DEC-129
(2026-12-01, `brief.md` "onyx's reply to the STAGE-041 update"): yes, not urgent, generic
over `DevelopOptions` so `develop_with_into_threaded` covers the mono develop too
(`mono_mix: None`), the export path being the same for both. Its three conditions: the
caller passes the thread count and there is no global pool; the output is bit-identical
for every thread count; the scratch length comes from a `scratch_len` that takes the
thread count. onyx would use it from its Darkroom export onwards, where batch export
multiplies the single-thread time.

SPEC-120 (`DEC-101`, shipped 2026-12-04) left the mono develop's warped passes tileable by
rows, and its verify left two notes (F-4) this spec carries: the in-place normalise must
finish before any warp band starts, since the warp's taps can reach any `ActiveArea` row;
and the framed walk bands crop rows, so under orientations 5 to 8 a band of output rows is
a band of crop columns. Its F-5 (the unused `out_height` of `warp_framed_into`) is the
optional tidy this spec takes.

### What the develop does today (`origin/main` `79477a6`)

`develop_with_into` (`src/develop.rs:1718`) and `develop_with_scratch_into` (`:1820`) both
run `develop_core` (`:1997`): every check (steps 0 to 9, the scratch length last,
`plan_scratch` `:2172`), then `run_passes` (`:2257`), all on the calling thread.

- **The mono develop** (`run_passes`, four cases): no opcode, `crop_orient_normalize_for`
  (`:1246`, a gather over output pixels through `for_each_out_pixel_in_rows` `:1211`)
  straight into `dst`; with `FixBadPixelsConstant`, `copy_and_fix_bad_pixels` (`:2207`)
  into scratch `[0, P)` first; with a warp, `normalize_active_area_for` (`:1386`) into
  `[0, A)` or, with the fix, `normalize_active_area_in_place_for` (`:1461`), then
  `warp_framed_into` (`:2469`), whose `framed_walk` (`:2516`) writes each crop pixel to its
  oriented slot by an affine index walk.
- **The fix** (`apply_fix_bad_pixels_constant`, `:990`) walks the `ActiveArea` in raster
  order, in place, and a bad pixel's median includes neighbours already fixed (a fixed
  pixel no longer equals the constant), so its result depends on the walk's order.
- **The developed mix** (`run_mix_passes`, `:2364`): one strip pass
  (`developed_mix_strips`, `src/color.rs:1344`) over the pass's rows in ONE band on scratch
  `T + R + C` (`DEC-095` item 3), into `dst` through `CropScatter` without a warp, or into
  `A1` through `ActiveWindow` (`:1503`) with one; then `warp_framed_into` from `A1`.
  `scratch_len` (`:1773`) is `[A] + T + R + C` (`mix_needed_scratch`, `:1910`).
- **The crate's band machinery** (`src/demosaic.rs`): `run_row_bands` (`:752`, disjoint
  `split_at_mut` bands of a row-major buffer), `run_bands` (`:796`, a shared queue drained
  by `std::thread::scope` threads and the caller; a refused spawn means fewer workers),
  `band_count` (`:834`, `max(1, min(threads, rows))`) and `band_edge` (`:840`). The colour
  develop's warped bands carve `dst` into per-band row segments under every orientation
  (`carve_ring_segments`, `src/color.rs:2142`, `DEC-093` item 3).

### The prototype, measured

A scratch worktree of `main` `79477a6` (`spec-121-design-prototype.diff.txt` in the notes
folder; not lint-clean, `PROTOTYPE` comments): the three entries; `develop_core` and
`run_passes` given `threads`; the normalise, in-place normalise and unwarped gather as row
loops with a band offset, run through `run_row_bands`; `warp_framed_bands`, which plans
the warp once and runs `framed_walk` over output-row bands, each walking the crop
rectangle `crop_ranges_of_out_rows` gives it (rows for 1 to 4, columns for 5 to 8);
`developed_mix_bands` in `src/color.rs`, which carves the scratch into one `T + R + C`
region per band and `dst` or `A1` into band slices (column segments for an unwarped
transposed mix) and runs the single-thread band body (`mix_strips_with` /
`mix_strips_shifted`, now writing through a small `MixSink` trait) on `run_bands`; and
`scratch_len_threaded`. The fix stays one pass on the calling thread.

- **The failing tests on the prototype:** all 13 pass (`develop_threaded` 9 with the corpus
  set, `develop_threaded_alloc` 4, `entries_for_cfa_and_mono`). `main`'s own suite on the
  prototype (`cargo test --all-features --profile corpus --no-fail-fast`, corpus set):
  1,189 passed and 2 failed, both source-text tests that look for the gather loop inside
  `crop_orient_normalize_into`, which the prototype moved into a row-band helper (moved
  assertions below). Four lib unit tests needed the internal signatures' new arguments.
- **Seven mutants, each red** on the tests named in the mutant list
  (`spec-121-design-mutants.txt`): orientations 3 and 4 unflipped, 7 and 8 as 5 and 6, the
  fix banded, `B = 1`, `B` uncapped, the transposed mix's segments unflipped, the scratch
  checked against the single length.
- **The corpus sweep** (`spec-121-design-thread-sweep.rs.txt`): 672 lines over 16 DNGs (568 develops, 104 refusals), each at threads 2, 8 and 64 through both threaded entries (4,032 threaded calls against `develop_with_into`): zero mismatches, 12 min 50 s (`spec-121-design-thread-sweep-output.txt`).
- **Time, five rounds per body** (`just perf-bench --rounds 5 --entry develop`, the
  prototype's binary alone, T = 8, 2026-12-04 21:10 to 21:22, load 2.8 to 6.0 from
  Safari and WindowServer; median-of-bests, threaded over its single-thread partner in the
  same binary):
  - mono develop: Q3 403.7 to 68.8 ms (**0.170**), Q2 297.0 to 51.8 (**0.174**), SL3 373.9
    to 66.1 (**0.177**), Q2 Monochrom 310.7 to 52.8 (**0.170**), all four with the fix and
    a warp; M11 (no opcode) 101.5 to 13.3 (**0.131**); Pixel 7 Pro (a warp alone) 258.2 to
    33.7 (**0.131**). The single-threaded fix and its copy are what keep the Leicas near
    0.17x: an eight-thread fit puts them at about 20 ms of the Q3's 69.
  - developed mix: Q3 2,285.7 to 302.6 ms (**0.132**), Q2 1,780.5 to 233.5 (**0.131**),
    SL3 2,312.7 to 297.2 (**0.129**), M11 1,114.1 to 146.2 (**0.131**), Pixel 7 Pro 464.3
    to 63.2 (**0.136**). Every range disjoint; three slow children on the threaded Pixel
    and Q2 Monochrom rows (a load spike), re-run by the harness.
- **The single-thread rows against `main`** (`--rounds 5 --against` `main`'s binary,
  21:22 to 21:43, load 1.8 to 8.7): `develop` Q3 0.986, Q2 1.000, SL3 0.992, Q2 Monochrom
  1.003, Pixel 7 Pro 1.028, **M11 1.155** (disjoint); `developed_mix` /
  `developed_mix_scratch` 1.007 to 1.035 (Q3 1.015 / 1.023, M11 1.021 / 1.035). **The
  prototype slows the single-thread unwarped gather**: its band offset is a
  `checked_sub` per output pixel inside the M11's hot loop, and the mix's sink subtracts
  its first index per pixel. The build must keep the one-band hot loops as they are on
  `main` (an offset applied per row, or the one-band path monomorphised with none), and
  AC8's guard holds it to that.
- **Peak RSS** in the same rounds: `develop_threaded` within 0.5 MB of `develop` on every
  body (Q3 456.1 to 456.5 MB); `developed_mix_threaded` 1.010x to 1.014x of
  `developed_mix` (Q3 457.4 to 463.1 MB: seven more band regions), every single-thread
  row's peak as `reports/perf/spec-120.toml`'s.
- Every child's digest equals its partner's and the baseline's (the harness gates it).

## Goal

`develop_with_into_threaded`, `develop_with_scratch_into_threaded` and
`scratch_len_threaded` run the develop (the mono develop and the developed mix, every
`DevelopOptions`) over caller-passed scoped threads by bands of rows, with output
bit-identical to `develop_with_into` for every thread count, and a scratch length that
takes the thread count and is checked exactly.

## Inputs

- **Files to read:**
  - `decisions/DEC-102-the-develop-threads-over-caller-passed-scoped-threads-by-bands-of-rows-and-its-scratch-grows-by-one-band-region-per-band.md`
    (proposed by this design): the six rules.
  - `DEC-101` (the mono develop's passes this tiles, and its acceptance section's two
    notes), `DEC-095` items 2 to 4 (the framed warp, the mix's one strip, the CA column
    table), `DEC-093` item 3 (`run_bands`, the segment carve), `DEC-092` (bit-identity by
    construction), `DEC-044` (the band halo; the colour develop's fallback this spec does
    not copy), `DEC-060` §1 and §2 (exact scratch, no allocation), `DEC-091` items 7 to 9
    (rounds).
  - The design probe in the notes folder
    `~/Library/Application Support/Claude/side-session-notes/local_583344fa-e7de-445f-8f7a-55ed5c422387/`:
    `spec-121-design-findings.md`, `spec-121-design-prototype.diff.txt`,
    `spec-121-design-failing-tests.diff.txt` (the failing tests below, against `main`
    `79477a6`, rustfmt-clean), `spec-121-design-red-on-main.txt`,
    `spec-121-design-thread-sweep.rs.txt`, `spec-121-design-rounds-output.txt`,
    `spec-121-design-mutants.txt`.
- **Related code paths** (cited from `origin/main` `79477a6` above):
  `src/develop.rs` `develop_with_into` `:1718`, `scratch_len` `:1773`,
  `develop_with_scratch_into` `:1820`, `mix_needed_scratch` `:1910`, `develop_core`
  `:1997`, `plan_scratch` `:2172`, `copy_and_fix_bad_pixels` `:2207`, `run_passes` `:2257`,
  `run_mix_passes` `:2364`, `warp_framed_into` `:2469`, `framed_walk` `:2516`, the
  normalise loops `:1386-1530`, `crop_orient_normalize_for` / `_into` `:1246` / `:1317`,
  `for_each_out_pixel_in_rows` `:1211`; `src/color.rs` `developed_mix_strips` `:1344`,
  `mix_strips` `:1390`, `mix_strips_shifted` `:1420`, `mix_strips_with` `:1473`,
  `ActiveWindow` `:1503`, `carve_ring_segments` `:2142`, `CropScatter` `:3302`;
  `src/demosaic.rs` `run_row_bands` `:752`, `run_bands` `:796`, `band_count` `:834`,
  `band_edge` `:840`; `examples/perf-bench.rs` `run_entry`; `tests/support/perf_bench.rs`
  `ENTRIES`, `ANY_SENSOR`, `PARTNERS` (`:27-60`); `app.just:60` (the `*_alloc` re-run in
  debug); `src/lib.rs:220` `DEVELOP_VERSION = "9"`; `src/color.rs:1002`
  `MONO_MIX_VERSION = "1"`.

## Outputs

- **New public functions** (`irradiance::develop`, rule 1):
  - `develop_with_into_threaded(sensor: &Sensor, src: &[u16], dst: &mut [u16], options: &DevelopOptions, threads: usize) -> Result<(), Error>`
  - `develop_with_scratch_into_threaded(sensor: &Sensor, src: &[u16], dst: &mut [u16], scratch: &mut [u16], options: &DevelopOptions, threads: usize) -> Result<(), Error>`
  - `scratch_len_threaded(sensor: &Sensor, options: &DevelopOptions, threads: usize) -> Result<usize, Error>`

  `threads` has no default; `0` and `1` mean one thread (the single-thread develop). Each
  has rustdoc: what it is, the bit-identity, the thread rule (scoped threads, no pool, a
  refused spawn), the scratch formula (`scratch_len_threaded`), the allocations (rule 5),
  and "Errors: exactly the single-thread entry's, in the same order, plus
  `DevelopScratchWrongLength` against `scratch_len_threaded`".
- **Files modified:**
  - `src/develop.rs`: `develop_core`, `plan_scratch`, `mix_needed_scratch`, `run_passes`,
    `run_mix_passes` take the thread count (the single-thread entries pass 1); the three
    normalise and gather loops take a band of rows and a first index; the framed warp
    plans once and walks output-row bands; `warp_framed_into` without `out_height` (F-5);
    the module doc's "Working memory" / threading paragraph and `scratch_len`'s doc (a
    pointer to `scratch_len_threaded`).
  - `src/color.rs`: the mix's strip pass over `B` bands, each with its own `T + R + C`
    region, writing `A1` or `dst` through band slices (column segments for an unwarped
    transposed mix); the single-thread `developed_mix_strips` is the one-band case.
  - `examples/perf-bench.rs` and `tests/support/perf_bench.rs`: two rows,
    `develop_threaded` (any sensor, `develop_with_into_threaded` at the default options
    and `--threads`) and `developed_mix_threaded` (the luma mix), with their partners
    (`develop`, `developed_mix`) in `PARTNERS`, so every child's digest must equal the
    single-thread row's.
  - `app.just:60`: `--test develop_threaded_alloc` joins the `*_alloc` re-run in debug.
  - `CHANGELOG.md` `[Unreleased]` "Added": the three entries, onyx's three conditions as
    the contract, the mix's threaded scratch formula, and the measured times.
  - At ship: `DEC-102` to `accepted`; amendment lines into `DEC-060` §2 and `DEC-095`
    item 3; `just decisions-index`.
- **Files created:** `tests/develop_threaded.rs`, `tests/develop_threaded_alloc.rs` (from
  the failing-tests diff); `reports/perf/spec-121.toml`, the build's full `just perf-bench`
  at the defaults (scalars and digests only, `DEC-091` item 6).
- **No new flags, options, errors or dependencies. No `unsafe`. No output change.** No
  existing public item changes.

## Acceptance Criteria

Every threshold is pre-registered here. A number outside its bound is reported in the
handback with its cause, never fixed by widening the bound.

- [ ] **AC1, bit-identical on synthetic fixtures, every thread count (tier A, CI).**
      `tests/develop_threaded.rs`: `threaded_mono_develop_equals_the_single_thread_develop`
      (five mono fixtures, the four cases, three levels modes, two warps, orientations 1
      to 8, both framings, `warp_alpha` 1 and 0.5, orientation applied or not; a stuck
      column and row of bad pixels inside the `ActiveArea`) and
      `threaded_developed_mix_equals_the_single_thread_mix` (nine mix fixtures: odd,
      warped, gained, warped with the fix, the three CA scenes, a 48 × 40 plane with and
      without the warp; orientations 1 to 8, both framings, `warp_alpha` 1, 0.5 and 0,
      orientation applied or not). At threads 0, 1, 2, 3, 4, 7, 8 and 64, both threaded
      entries (the scratch form on `0xA5A5` scratch of exactly `scratch_len_threaded`)
      give `develop_with_into`'s bytes, or its refusal with `dst` untouched; at least
      2,500 and 700 options values develop.
- [ ] **AC2, the scratch length (tier A, CI).** `scratch_len_threaded_is_one_band_region_per_band`:
      the mono develop's equals `scratch_len` at every thread count; the mix's is
      `A1 + B·(T + R + C)` with `B = max(1, min(threads, rows))` (rule 4), checked at
      threads 0 to 70, 1,000 and `usize::MAX` on every mix fixture, both framings,
      `warp_alpha` 1 and 0; at 0 and 1 it equals `scratch_len`.
      `scratch_len_threaded_on_a_hostile_header_is_checked`: on a `u32::MAX` square
      header it is `scratch_len`'s result (the same length or the same typed refusal) at
      every thread count.
- [ ] **AC3, the threaded scratch contract (tier A, CI).**
      `the_threaded_scratch_form_checks_its_own_length_before_any_write`: with eight
      threads on the 48 × 40 mix, the single-thread length and the threaded length ± 1 are
      refused with `DevelopScratchWrongLength { expected: scratch_len_threaded(.., 8),
      actual }`, nothing written to `dst` or the scratch; at one thread the single length
      develops to `develop_with_into`'s bytes.
- [ ] **AC4, the refusals (tier A, CI).** `threaded_refusals_equal_the_single_thread_refusals`:
      an out-of-domain `warp_alpha`, ill-formed weights, a short `src`, a short `dst` (mono
      and mix), a tangential warp and a `FullActiveArea` refusal give the single-thread
      refusal at every thread count, both entries, `dst` untouched.
- [ ] **AC5, the held files (tier B, local).**
      `threaded_develop_equals_the_single_thread_develop_on_held_files`: on the Q2
      Monochrom, Q2, Q3, SL3, M11 and Pixel 7 Pro, the mono develop and (on the colour
      files) the luma mix at the default options, at 2, 3, 8 and 64 threads, both entries,
      equal the single-thread develop. And every existing test passes unchanged except the
      one moved assertion below; `DEVELOP_VERSION` stays `"9"`, `MONO_MIX_VERSION` `"1"`.
- [ ] **AC6, allocations (tier A, CI; its own binary, a process-wide counter).**
      `tests/develop_threaded_alloc.rs`: on a 256 × 192 plane (the four mono cases; the
      mix plain, warped and with the CA step), orientations 1 and 6:
      `the_threaded_scratch_form_allocates_only_band_bookkeeping`: no allocation on any
      thread at 0 and 1 thread; at 2 and 8, the bytes allocated on all threads at most
      `threads·(16·out_height + 4,096) + 16,384` and no single allocation as large as a
      band of output samples (`2·n / threads` bytes).
      `the_allocating_threaded_entry_allocates_its_scratch_once`: at one thread, one
      allocation of exactly `scratch_len_threaded` samples (none when 0); at 2 and 8, the
      largest allocation is exactly that and the rest within the same ceiling.
- [ ] **AC7, the corpus sweep (local).** The design's sweep
      (`spec-121-design-thread-sweep.rs.txt`, copied to `examples/` in a scratch worktree,
      never committed): every DNG under the corpus, the mono develop and the luma mix,
      orientations forced to 1 to 8 (1, 6 and 7 on bodies over 15 MP), both framings,
      `warp_alpha` 1, 0.37 and 0 (1 and 0 over 15 MP), at threads 2, 8 and 64 (`THREADS`),
      both threaded entries against `develop_with_into`: zero mismatches. The design's run:
      672 lines over 16 DNGs (568 develops, 104 refusals), each at threads 2, 8 and 64 through both threaded entries (4,032 threaded calls against `develop_with_into`): zero mismatches, 12 min 50 s (`spec-121-design-thread-sweep-output.txt`).
- [ ] **AC8, time (local, rounds).** On a quiet machine with the load recorded, the
      statistic per row is the median-of-bests (`DEC-091` item 9).
      - **The threaded rows**, judged within the branch's own binary (`main` has no such
        row): `just perf-bench --rounds 5 --body <S> --entry develop` per body, the ratio
        of the threaded row's median to its single-thread partner's, at T = 8 (the
        default):
        - mono `develop_threaded` on the Q2, Q3, SL3 and Q2 Monochrom ≤ **0.24x**
          [0.170 to 0.177];
        - mono `develop_threaded` on the M11 and Pixel 7 Pro ≤ **0.20x** [0.131];
        - `developed_mix_threaded` on the Q2, Q3, SL3, M11 and Pixel 7 Pro ≤ **0.18x**
          [0.129 to 0.136].
      - **The single-thread rows**, a guard (their path gains a band offset and a sink):
        `just perf-bench --rounds 5 --against` `main`'s binary (built from the
        `origin/main` commit the branch is cut from, in a scratch worktree with its own
        `target/`; the harness starts both from equal-length links), `--entry develop`,
        one body per run. `main` has no threaded rows, so those two rows print "no
        children" and the run exits 1 for that reason alone; read every other row.
        - `develop`, `developed_mix` and `developed_mix_scratch` on the Q2, Q3, SL3, M11,
          Pixel 7 Pro (and `develop` on the Q2 Monochrom) ≤ **1.04x** [0.986 to 1.035, and
          the prototype's M11 `develop` at 1.155, which the build must not repeat].
      A row over its ceiling is re-run for five more rounds before it is reported, and
      both sets are reported.
- [ ] **AC9, peak memory (local, the build's full `just perf-bench`).** Each row's peak
      RSS against `reports/perf/spec-120.toml` (the last full sweep):
      - every row that exists on `main` ≤ **1.02x** its row [the prototype's rounds: 1.000];
      - `develop_threaded` ≤ **1.01x** its body's `develop` row in the same sweep [1.001];
      - `developed_mix_threaded` ≤ **1.03x** its body's `developed_mix` row in the same
        sweep [1.010 to 1.014].

      Peak RSS repeats to within about 1 MB, so one sweep judges these. In the same sweep
      no time row that exists on `main` may be above **1.10x** its `spec-120.toml` row (a
      sanity bound, not the ceiling).
- [ ] **AC10, the gates.** `just test` (with the corpus), `just lint-ci`, `just fmt-check`,
      `just doc-check`, `just lint-no-allow`, `just wasm-check` (threads compile there;
      `std::thread::scope` on wasm32 is a run-time refusal, which `run_bands` already
      turns into "the calling thread runs every band"), `just validate`,
      `just cost-audit`, `just decisions-audit`. The `develop` fuzz target for at least
      10 minutes with no crash.

## Failing Tests

Written during design against `main` `79477a6`: `spec-121-design-failing-tests.diff.txt` in
the notes folder (rustfmt-clean; apply it with `git apply` on the build branch first). On
`main` both new test binaries fail to compile (the three entries do not exist) and
`entries_for_cfa_and_mono` fails (the two rows do not exist)
(`spec-121-design-red-on-main.txt`). On the prototype every test passes.

- **`tests/develop_threaded.rs`** (new): AC1 to AC5's seven tests.
- **`tests/develop_threaded_alloc.rs`** (new): AC6's two tests.
- **`tests/perf_bench.rs`:** `entries_for_cfa_and_mono` (moved, below).

**Rule-clause map (`DEC-102`).**

| clause | test | path that must reach it |
|---|---|---|
| rule 1, `threads <= 1` is the single-thread develop | AC1, AC2 and AC6 at threads 0 and 1 | each entry's one-band path |
| rule 1, scoped threads, a refused spawn | `run_bands` (unchanged, `SPEC-051`'s tests) | every banded pass |
| rule 2, every check before any thread or write | AC3, AC4 (`dst` and scratch untouched at every thread count) | `develop_core` before `run_passes` |
| rule 3.1, the fix on one thread before any band | AC1's `FixOnly` and `FixAndWarp` cases with the stuck column and row, threads ≥ 2 | `copy_and_fix_bad_pixels` |
| rule 3.2, the normalise in bands, finished before the warp | AC1 `WarpOnly` / `FixAndWarp`, every orientation | the two normalise loops, then the warp |
| rule 3.3, the framed warp by output rows, 1 to 4 and 5 to 8 | AC1 (mono and mix with a warp), all eight orientations, the 61 × 47 fixture (crop wider than tall) | `warp_framed_bands` and its range map |
| rule 3.4, the unwarped gather by output rows | AC1 `Plain` / `FixOnly`, every orientation | the gather's band loop |
| rule 3.5, the mix's strips by rows, halo, CA, column segments | AC1's mix fixtures (the CA scenes, the 48 × 40, orientations 5 to 8 without the warp) | `developed_mix_bands` |
| rule 4, `B`, exact length | AC2, AC3 | `scratch_len_threaded`, `develop_core`'s check |
| rule 5, allocations | AC6 | both entries, threads 0, 1, 2, 8 |
| rule 6, `out_height` gone | compile (no test) | `warp_framed_into` |

**Distinguishing fixtures for the pre-registered mutants.** The build shows each red with a
temporary patch, in a scratch copy or reverted in the same command (never left in `src/`),
and names the failing test. The design showed mutants 1, 2, 5, 6, 7, 8 and 10 red on the prototype
(`spec-121-design-mutants.txt`).
1. Orientations 3 and 4 unflipped in the output-row range map (crop rows `oy0..oy1`): AC1
   (every warped fixture at orientations 3 and 4, threads ≥ 2; at one thread the single
   range hides it).
2. Orientations 7 and 8 taken as 5 and 6 (crop columns `oy0..oy1`): AC1 at 7 and 8.
3. The framed band's first output index left at 0: AC1 (every warped case, threads ≥ 2).
4. The in-place normalise's band offset taken from the `ActiveArea` row, not the plane row
   (`a0·W` for `(top + a0)·W`): AC1 `FixAndWarp` (the inset fixtures, `top ≥ 1`).
5. The fix banded: each band fixes only its own plane rows (a band-local slice): AC1
   `FixOnly` and `FixAndWarp` on the 37 × 29 and 61 × 47 fixtures (the stuck column runs
   through every seam).
6. `B = threads` (not capped at the rows): AC2 (threads above a fixture's rows; the
   develop still works, so only the length test sees it).
7. `B = 1` in `scratch_len_threaded` while the develop bands: AC2, and AC1's scratch form
   refused.
8. The unwarped transposed mix's segment start not flipped for 6 and 7: AC1's mix
   fixtures without the warp at orientations 6 and 7.
9. The unwarped mix's output-row bands not flipped for 3 and 4: AC1's mix at 3 and 4.
10. The threaded scratch form checked against `scratch_len` instead of
    `scratch_len_threaded`: AC3.
11. The unwarped mono gather's band first index left at 0: AC1 `Plain` and `FixOnly`.

**Moved assertions (pre-approved).**
- In the failing-tests diff: `tests/perf_bench.rs` `entries_for_cfa_and_mono`: the entry
  list gains `develop_threaded` after `develop` and `developed_mix_threaded` at the end; a
  mono file has 13 entries, three measured (`unpack`, `develop`, `develop_threaded`) and
  ten `n/a`.
- Not in the diff (they read source text or call internals, so they follow the build's
  code): `src/develop.rs` `both_gathers_walk_through_the_traversal_helper` and
  `tests/develop_oracle.rs` `inject_orientation_identity_fault` (used by
  `the_oracle_is_red_on_an_orientation_fault`) look for the gather loop and its one
  `crop_source_coords` call in the body of `fn crop_orient_normalize_into(`; if the loop
  moves or calls `for_each_out_pixel_in_rows`, both point at the function that now holds
  it, with the same counts (one walk through the traversal helper, no own row loop, one
  `crop_source_coords` call that the fault perturbs) and the oracle still shown red. The
  lib unit tests that call `mix_strips_with`, `mix_strips_shifted` (`src/color.rs`, near
  `:6640` and `:6735`) and `mix_needed_scratch` (`src/develop.rs`, near `:3535`) take the
  new arguments with one band and their values unchanged.

**Claims about existing code** are cited from `origin/main` `79477a6` above.

## Non-Goals

- Any output change, a `DEVELOP_VERSION` or `MONO_MIX_VERSION` bump, a new `Error`.
- Threading the bad-pixel fix or its copy (`DEC-102` Alternatives).
- A threaded `develop_into` without options, a threaded colour develop with options, the
  threaded sensor-geometry entries (dropped by onyx's DEC-129).
- Changing any single-thread entry's scratch, allocations or behaviour.
- A pool, a dependency, `unsafe`, SIMD, a CI time gate.
- The harness edges (the STAGE-041 [XS] line), including an exact-match `--entry`.

## Notes for the Implementer

- **Apply the failing-tests diff first** and watch it go red on your branch before any
  source change (two binaries do not compile; `entries_for_cfa_and_mono` fails).
- **Same statements, same order, per sample.** Every band runs the single-thread body on
  its own rows; only the slice it writes and the first index change. The one-band path is
  the single-thread develop (`threads <= 1` must not spawn or allocate more).
- **Checks before threads.** Plan the warp (`radial_plan`, the map) and carve every band
  slice and scratch region on the calling thread, before `run_bands`. A band body cannot
  fail after that; keep its `Result` for the typed unreachable fallbacks.
- **The fix stays put** (rule 3.1), and the normalise's scope must end before the warp's
  begins (rule 3.2): two `run_row_bands` calls, never one.
- **Bounds.** Every read and write stays a `get` / `get_mut` with a fallback; band edges
  come from `band_edge`, so they are a pure function of `(rows, threads)` and the scratch
  length matches the bands the develop runs.
- **Pins first, measure second.** Run the tier-B tests and the sweep before the perf runs.
  Time only on a quiet machine, none of your own jobs running.
- The `-PB` bodies have no licence: commit only the TOML of scalars and digests.

---

## Reflection

*Appended during **ship**. Three questions, short answers.*

1. **What would I do differently next time?**
   — Write the caller's side of an unbounded parameter into the design's Outputs: rule 4
   lets the mix's scratch and threads grow with `threads` up to the rows (Q3 4.96 GB at
   `usize::MAX`), and the rustdoc says so without telling a caller what to pass (FU-1). Say
   whether the fuzz run an AC names reaches the entries the spec adds (it did not, FU-2).
   Count the corpus by what the sweep walks (16 DNGs), not by the manifest (17 files). Run
   clippy, not only rustfmt, over the design's failing tests: four `.clone()` calls on a
   `Copy` type had to go at the build. And start the rounds first, while the machine is
   quietest (FU-3).

2. **Does any template, constraint, or decision need updating?**
   — `DEC-102` is accepted, with an "Accepted at the SPEC-121 ship" section; amendment lines
   go into `DEC-060` §2 (the threaded scratch form allocates band bookkeeping at two or more
   threads and checks against `scratch_len_threaded`) and `DEC-095` item 3 (the strip pass
   runs in `B` bands threaded). No template change now. Signals: two new,
   `fuzz-ac-does-not-reach-the-new-entries` and `perf-rounds-ran-on-a-loaded-machine`
   (process debt, watch, N=1 each); notes on `design-failing-tests-not-rustfmt-clean` (the
   rustfmt fix held; clippy is the gap left), `token-estimate-undershoots-corpus-probing-specs`
   (this spec's estimate) and `spec-cost-totals-not-checked-against-sessions` (checked here:
   the totals equal the four sessions).

3. **Is there a follow-up spec I should write now before I forget?**
   — No spec now. FU-1 (one rustdoc sentence) and FU-2 (the threaded equality in the
   committed `develop` fuzz target) join STAGE-041's [XS] line, or go as one small patch,
   the maintainer's call. That line and the stage close are what is left of STAGE-041.

4. **Where was the worst defect caught?** — one word from a fixed vocabulary so
   the defect-escape distribution is greppable across specs:
   `design` | `build` | `verify` | `ship` | `escaped` (reached prod/runtime) |
   `none` (clean first try).
   — design
   *(Runtime/operational defects — the escape-prone class — only exist once the
   artifact meets its real host. `escaped` here is a signal to strengthen the
   §12 behavioral pre-flight for that surface.)* The prototype's banded gather slowed the
   single-thread M11 mono develop to 1.155x of `main` (a `checked_sub` per pixel); the
   design measured it and pre-registered a 1.04x guard, and the build kept `main`'s
   one-band hot loops (1.023x at the build, 0.982x at the verify). No output defect was
   found in any cycle.

5. **What can a user do now that they couldn't before?** — one sentence,
   before → after; quote the confirming number if one exists, name the outcome
   if not. Write `none` if this spec has no user-visible outcome — that is a
   real, greppable result, not a blank. This is the line a downstream work-log's
   `impact` field is transcribed from, and both halves are already written above
   (## Context is the before, ## Goal is the after): confirm the prediction,
   don't reconstruct it from memory.
   — Before, onyx's export paths ran the developed mix and the mono develop on one thread
   (the Q3 luma mix about 2.2 s, the Q3 mono develop about 415 ms); now
   `develop_with_into_threaded` and its scratch form run them on the caller's threads with
   every output byte unchanged at every thread count, at eight threads the Q3 mix in about
   0.30 s (0.133x to 0.140x on five bodies) and the Q3 mono develop in about 69 ms (0.165x
   to 0.174x on the warped Leicas, 0.130x to 0.145x on the M11 and Pixel 7 Pro).

## Follow-ups

Raised in HANDOFF-245 (verify); the build (HANDOFF-244) raised none. Nothing in the shipped
code is open: each is a doc line, a test-harness addition or a process note.

| id | finding | disposition |
|---|---|---|
| `FU-1` | The developed mix's threaded scratch and spawned threads grow with `threads` up to the strip pass's rows (Q3 luma mix 121.8 MB at 1 thread, 169.8 MB at 64, 883.9 MB at 1,000, 4,960.7 MB at `usize::MAX`, about 6,300 threads). `DEC-102` rule 4 states it and the length is exact and typed, but the rustdoc of `develop_with_into_threaded` and `scratch_len_threaded` does not tell a caller to pass about the available core count | `spec: STAGE-041 [XS] line` — one rustdoc sentence on the two entries, taken with the [XS] harness line or as one small patch with FU-2, the maintainer's call |
| `FU-2` | The committed `develop` fuzz target never calls the threaded entries, so AC10's ten-minute run reached only the shared checks and the single-thread passes; the verify's scratch copy (both threaded entries at 2 to 10 threads, asserting the single-thread result and bytes) ran 9,330,551 inputs with no crash or mismatch | `spec: STAGE-041 [XS] line` — add the threaded equality to `fuzz/fuzz_targets/develop.rs`, with FU-1; the class goes to `signal: fuzz-ac-does-not-reach-the-new-entries` |
| `FU-3` | AC8 asks for a quiet machine; neither the build's rounds (load 4.6 to 24.4) nor the verify's (4.3 to 10.3) had one. The two sets agree on every ceiling, and the M11 single-thread row moved from 1.023x to 0.982x, which reads as noise | `signal: perf-rounds-ran-on-a-loaded-machine` |
