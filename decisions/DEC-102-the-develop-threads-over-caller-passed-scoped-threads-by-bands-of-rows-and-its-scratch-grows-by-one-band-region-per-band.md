---
# Maps to ContextCore insight.* semantic conventions.

insight:
  id: DEC-102
  type: decision
  confidence: 0.85
  audience:
    - developer
    - agent

agent:
  id: claude-opus-5-5
  session_id: null

project:
  id: PROJ-006
repo:
  id: irradiance

created_at: 2026-12-04
supersedes: null
superseded_by: null
status: accepted                   # proposed by SPEC-121's design (2026-12-04); accepted at the SPEC-121 ship, 2026-12-05 (verify HANDOFF-245 approved it); jysf accepts by merging the ship PR
deciders: [claude, jysf]

affected_scope:
  - src/develop.rs
  - src/color.rs
  - examples/perf-bench.rs
  - tests/support/perf_bench.rs
  - tests/develop_threaded.rs
  - tests/develop_threaded_alloc.rs
  - tests/perf_bench.rs

tags:
  - performance
  - threading
  - stage-041
  - api-contract
---

# DEC-102: the develop threads over caller-passed scoped threads by bands of rows, and its scratch grows by one band region per band

## Decision

Six rules for a threaded form of the develop (`develop_with_into` and
`develop_with_scratch_into`, generic over `DevelopOptions`, so the mono develop with
`mono_mix: None` and the developed mix are both threaded). onyx's DEC-129 set three
conditions: the caller passes the thread count and there is no global pool; the output is
bit-identical for every thread count; the scratch length comes from a `scratch_len` that
takes the thread count. Rules 1 to 4 meet them; rule 5 is what threads cost in
allocations; rule 6 is a tidy.

1. **Three additive public items, the thread count last.**
   `develop_with_into_threaded(sensor, src, dst, options, threads)`,
   `develop_with_scratch_into_threaded(sensor, src, dst, scratch, options, threads)` and
   `scratch_len_threaded(sensor, options, threads)`, all in `irradiance::develop`.
   `threads` is a `usize`, as every other `_threaded` entry takes it
   (`demosaic_into_threaded`, `develop_color_into_threaded`). `threads <= 1` is the
   single-thread develop: the same code with one band, the same allocations, the same
   scratch length. With `threads >= 2` the work runs on `std::thread::scope` threads the
   call spawns and joins before it returns, over the crate's band queue (`run_bands`,
   `DEC-044` as `DEC-093` item 3 split it), which the calling thread drains too: no pool,
   no state kept between calls, no dependency, no `unsafe`. A thread the OS refuses to
   spawn leaves its bands to the others; the output is the same. No existing item changes
   its signature or behaviour.

2. **Bit-identical for every thread count, by construction.** Every check
   (`develop_core`'s steps 0 to 9, the scratch length included) runs on the calling thread
   before any thread is spawned or any sample written, in the single-thread order, so
   every refusal is the single-thread refusal with `dst` and the scratch untouched. The
   bands then partition the writes (`dst`, the normalised `ActiveArea`, or the mix's `A1`)
   into disjoint slices carved with `split_at_mut`; each sample is computed by the same
   operations on the same operands as in the single-thread develop, and nothing is reduced
   across bands. So the bytes depend on neither the thread count, the band edges nor the
   schedule. `DEVELOP_VERSION` (`"9"`) and `MONO_MIX_VERSION` (`"1"`) do not move.

3. **The passes, and how each is banded.** In the single-thread order:
   1. **`FixBadPixelsConstant` stays one pass on the calling thread**, before any band:
      the copy of the raw plane and the fix, unchanged. The fix walks the `ActiveArea` in
      raster order, in place, and a bad pixel's median includes the neighbours the walk
      already fixed (a fixed pixel no longer equals the constant), so its result depends on
      the order. Banded, a stuck column or row would come out different at every band
      seam.
   2. **The normalise** (into `[0, A)` with a warp alone; in place in the plane copy with
      the fix, `DEC-101` item 3) runs over **bands of `ActiveArea` rows**, each sample at its
      own index, as the single-thread loop does it. It **finishes before any warp band
      starts**: the bands are joined (the scope ends) before the warp is planned, because
      the warp's taps can reach any `ActiveArea` row (`SPEC-120` F-4).
   3. **The framed warp** (`DEC-095` item 2, `DEC-101` items 1 and 2) runs over **bands of
      output rows**, each band a contiguous slice of `dst`. Its plan (`radial_plan`, the
      hoisted `RadialMap`, every refusal it makes) is built once, on the calling thread,
      before any band. Under orientations 1 to 4 an output row is a crop row (3 and 4
      flipped: crop rows `ch − oy1 .. ch − oy0`), so a band walks its crop rows whole;
      under 5 to 8 an output row is a crop column (5 and 6: crop columns `oy0 .. oy1`; 7
      and 8: `cw − oy1 .. cw − oy0`), so a band walks every crop row over its column range
      (`SPEC-120` F-4). The walk's affine index is the single-thread walk's, less the
      band's first output index.
   4. **The unwarped mono develop** (the crop, orientation and normalise in one gather)
      runs over **bands of output rows**, each band the single-thread tile walk
      (`for_each_out_pixel_in_rows`, `DEC-062`, `SPEC-108`) clipped to its rows.
   5. **The developed mix's strip pass** runs over **bands of the pass's plane rows**: the
      `ActiveArea` rows with a warp (into `A1`, each band a contiguous run of `A1` rows),
      the crop rows without one. Each band develops its rows plus the band halo (`DEC-044`)
      and, with the CA step, the step's halo `H` (`DEC-087` item 4, `DEC-088` item 3), so
      every mixed value is the whole plane's, as `mono_mix_plane_rows_into`'s strips are
      today (`DEC-095` item 3 kept the mix in one band; this rule splits it). Each band has
      its own region of the scratch (rule 4). Without a warp, under orientations 1 to 4 a
      band is a band of output rows (a contiguous slice of `dst`, crop rows flipped for 3
      and 4); under 5 to 8 a band of crop rows writes one column segment of every output
      row (crop rows `c0 .. c1` are output columns `c0 .. c1` for 5 and 8, `ch − c1 ..
      ch − c0` for 6 and 7), carved on the calling thread as `carve_ring_segments` carves
      the colour develop's (`DEC-093` item 3).
   6. With a warp, the mix's strip bands are joined, then **the framed warp** runs from
      `A1` as in step 3.

4. **`scratch_len_threaded`: one band region per band, exact.** For the mono develop it is
   `scratch_len` at every thread count (`0`, `P` or `A`, `DEC-101` item 4): no pass needs a
   band's own memory. For the developed mix it is `A1` (`A`, with a non-identity warp;
   else 0) plus **`B` band regions**, each the single-thread band's `T + R + C`
   (`DEC-094` item 4, `DEC-088` item 4, `DEC-095` item 4), with
   **`B = max(1, min(threads, rows))`**, `rows` the strip pass's rows (the `ActiveArea`'s
   height with a warp, the crop's height without, under the options' framing). So
   `scratch_len_threaded(.., 0)` and `(.., 1)` equal `scratch_len`. It is checked
   arithmetic with `scratch_len`'s typed overflow refusal.
   `develop_with_scratch_into_threaded` checks the scratch **exactly** against
   `scratch_len_threaded` for its own `threads` (`DEC-060` §1, `DEC-101` item 4), after
   both opcode lists and before any write, and refuses any other length with
   `DevelopScratchWrongLength { expected: that length, actual }`: a single-thread length
   passed with `threads >= 2` to the mix is refused, not silently run on fewer bands.

5. **Allocations.** `develop_with_into_threaded` makes one allocation of exactly
   `scratch_len_threaded` samples (none when it is 0). `develop_with_scratch_into_threaded`
   allocates nothing at `threads <= 1` (`DEC-060` §2). At `threads >= 2` neither form
   allocates a buffer of samples, but both allocate **band bookkeeping**: the band queue and
   results, the per-band row segments of a transposed unwarped mix (one slice per output
   row per band), and what `std::thread` allocates to spawn a scoped thread. It grows with
   the thread count and the output's height, never with its area. Spawning a thread
   allocates in `std`, so no threaded form could keep `DEC-060` §2's "no allocation at
   all"; this rule amends §2 for the threaded scratch form only.

6. **Tidy.** `warp_framed_into` (crate-private) drops its unused `out_height` parameter
   (`SPEC-120` F-5), since the banded walk takes its output rows from the band.

**What does not change.** Every single-thread entry, its scratch length, its allocations
and its output; every refusal and its order; `DEVELOP_VERSION` and `MONO_MIX_VERSION`;
`apply_warp_into`; the colour develop and the sensor-geometry entries; every pinned digest.
The threaded entries' output is the single-thread output by rule 2.

## Context

onyx (the downstream app) asked for it in its DEC-129 (2026-12-01): "Threaded developed
mix: yes, not urgent", generic over `DevelopOptions` so the mono develop is threaded too,
from its Darkroom export onwards, where batch export multiplies the single-thread time.
STAGE-041 carried it as the SPEC-121 candidate line, after SPEC-120 left the mono
develop's passes tileable by rows (`DEC-101`), with the SPEC-120 verify's two notes (the
normalise before any warp band; crop-column bands under orientations 5 to 8).

The SPEC-110 design's probe ran `mono_mix_plane_rows_into` on eight scoped threads at
0.14x of its single-thread time. SPEC-121's design prototype measured the threaded entries
on five rounds at eight threads (Mac16,8, M4 Pro, 14 cores; `SPEC-121` Context), threaded over
single-thread in one binary: the developed mix at 0.129x to 0.136x on the Q2, Q3, SL3, M11
and Pixel 7 Pro (Q3 2,286 to 303 ms); the mono develop at 0.170x to 0.177x on the warped
Leicas, which all carry the fix (Q3 404 to 69 ms), and 0.131x on the M11 and Pixel 7 Pro;
every output equal to the single-thread develop's.

## Alternatives Considered

- **Thread the bad-pixel fix too.** It is order-dependent (rule 3.1). A banded fix would
  need either a two-phase scheme (find the bad pixels in bands, then fix them in raster
  order on one thread, which needs a list of unknown length: an allocation the scratch
  contract has no room for) or band-seam rules that change the output. The fix and its
  copy are about 20 ms of the threaded Q3 mono develop's 69 (an eight-thread fit of the
  prototype's rounds). Rejected for now; a later spec can
  take the two-phase form if the fix ever dominates.
- **Fall back to one thread for the unwarped mix under orientations 5 to 8**, as `DEC-044`
  does for the unwarped colour develop. Simpler, but onyx exports portraits (orientation
  6 or 8) of the unwarped M11 too, which would then run single-threaded. Rejected; the
  column segments are the colour develop's own carve.
- **Band the framed warp by crop rows with carved row segments** (`DEC-093` item 3) rather
  than by output rows. Equivalent output, but every transposed band would need a segment
  list; output-row bands are contiguous slices of `dst` with none. Rejected.
- **One shared CA column table** (`C` once, written before the bands) instead of one per
  band. Saves `(B − 1)·C` samples (`C = 4·aw`, 38,144 on a Q3: under 0.6 MB at eight
  bands) at the cost of a second code path for the table. Rejected; each band runs the
  single-thread band's code on its own region.
- **A `scratch_len_threaded` that does not depend on the band count** (the mix's
  single-thread length times `threads`, or a fixed cap). Simpler to state, but larger
  than needed whenever `threads` exceeds the rows, and onyx asked for the length to come
  from the function, not a formula. Rejected for the exact `B` rule.
- **A thread pool or a parallelism dependency** (`rayon`). onyx's condition rules out a
  global pool, and a dependency needs its own decision for no gain over scoped threads,
  which every threaded entry here already uses. Rejected.
- **Accept a scratch at least `scratch_len_threaded` long.** `DEC-101` item 4 kept the
  exact rule for every scratch; the threaded form follows it. Rejected.

## Consequences

- **Positive:** onyx's export path (the developed mix) and its Monochrom path (the mono
  develop) run on its own threads with bit-identical output: the Q3 mix from about 2.3 s to
  0.30 s and the mono develop from about 0.40 s to 0.07 s at eight threads.
- **Negative:** three more public items. The mix's threaded scratch grows by one band
  region per band (the prototype's Q3 peak 457.4 to 463.1 MB at eight threads). The threaded scratch form allocates
  band bookkeeping (rule 5). The bad-pixel fix and its copy stay single-threaded, which
  bounds the mono develop's speed-up on the Leicas.
- **Neutral:** every single-thread entry is unchanged in behaviour, scratch and
  allocations.

## Accepted at the SPEC-121 ship (2026-12-05)

Design PR 460 (merged as `41ac9f4`), build PR 461 (merged as `0720f14`), verify PR 462
(approved at `eeb7026`, merged into the build and on `main` at `a1c224d`).

- **The build's departures stand.** The one-band hot loops are `main`'s: the unwarped
  gather takes its band offset once per row, and the single-thread mix writes through
  `main`'s slot write (`SlotSink`); only the banded sinks carry an offset. So the
  prototype's single-thread M11 slowdown (1.155x) is gone. `for_each_out_pixel` takes a
  row range (its `_in_rows` twin merged into it); `scratch_len` and `scratch_len_threaded`
  share one body, so the refusal order is the same by construction; `warp_framed_into`
  dropped `out_height` (rule 6) and `Plan.out_height` with it. The oracle's needle in
  `tests/develop_oracle.rs` moved four columns (rustfmt), the same text and count, the
  fault still shown red.
- **Rules 3.1 and 3.2 are held by structure.** The fix is called on the calling thread
  with no thread count; the normalise and the warp are two calls, each with its own scope,
  so the normalise's threads are joined before the warp is planned. No mutant can express
  a fused scope without restructuring; the verify checked it by reading.
- **Rule 4's growth is unbounded by design.** `B` grows with `threads` up to the strip
  pass's rows: the Q3 luma mix's `scratch_len_threaded` is 121.8 MB at one thread,
  169.8 MB at 64, 883.9 MB at 1,000 and 4,960.7 MB at `usize::MAX` (about 6,300 bands and
  threads), exact and typed. A caller should pass about the available core count
  (`SPEC-121` FU-1, a rustdoc sentence).
- **Measured.** Eleven pre-registered mutants red at the build, twelve more at the verify.
  The corpus sweep (672 lines over 16 DNGs, 104 refusals) with zero mismatches at threads
  2, 8 and 64 (build) and 3, 7 and 13 (verify); the verify's adversarial shapes at up to
  `usize::MAX` threads (1,920 mono and 2,304 mix options values) and a threaded fuzz copy
  (9,330,551 runs) with none. Five rounds at eight threads, threaded over single-thread
  in one binary: the developed mix 0.133x to 0.140x (build) and 0.134x to 0.138x
  (verify), Q3 about 2.2 s to 0.30 s; the mono develop 0.165x to 0.174x on the warped
  Leicas (Q3 about 415 to 69 ms) and 0.130x to 0.145x on the M11 and Pixel 7 Pro. The
  single-thread rows against `main`'s binary 0.979x to 1.026x (build) and 0.982x to
  1.022x (verify), every one under the 1.04x guard; neither run had a quiet machine
  (`SPEC-121` FU-3). Peaks: `develop_threaded` within 0.5 MB of `develop`,
  `developed_mix_threaded` 1.010x to 1.014x of `developed_mix` (Q3 457.4 to 463.1 MB).

## Amends

Recorded at the SPEC-121 ship (2026-12-05), as amendment lines in the earlier records
(written there in italics):

- `DEC-060` §2: the threaded scratch form allocates band bookkeeping at `threads >= 2`
  (rule 5); the single-thread scratch form still allocates nothing.
- `DEC-095` item 3: the mix's strip pass runs in one band single-threaded and in `B` bands
  threaded (rule 3.5).
