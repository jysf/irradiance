---
# Maps to ContextCore insight.* semantic conventions.

insight:
  id: DEC-092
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

created_at: 2026-11-29
supersedes: null
superseded_by: null
status: accepted                   # at the SPEC-108 ship, 2026-11-29 (verify HANDOFF-218 approved it); jysf accepts by merging the ship PR
deciders: [claude, jysf]

affected_scope:
  - src/color.rs
  - src/develop.rs
  - tests/threaded.rs
  - tests/colour_warp.rs
  - tests/leica_colour.rs

tags:
  - performance
  - threading
  - warp
  - stage-041
---

# DEC-092: the warped colour develop threads in two banded phases over one shared, read-only camera buffer

## Decision

When `develop_color_into_threaded` or `develop_color_f32_into_threaded` is called with
`threads >= 2` on a sensor whose first `WarpRectilinear` the colour develop applies
(`DEC-088` item 2), it no longer runs the single-thread body. It runs the same warped body
in two phases, each over disjoint bands, with `std::thread::scope` through the existing
`run_row_bands` (`SPEC-051`, `DEC-044`):

1. **Phase 1, the camera buffer.** The `ActiveArea`-sized interleaved camera buffer
   (`3·A` samples, `DEC-088` item 2) is split into `min(threads, active_height)` bands of
   whole `ActiveArea` rows. Each band develops its own sensor rows through the band
   traversal (`develop_rows_banded`, whose pixels equal the whole plane's, `DEC-044`). When
   the CA step runs, the band develops `H` more rows on each side, clamped to the plane,
   and runs its own `CaDelay` over them, keeping only its own rows. That is the rows form of
   the sensor-geometry plane (`srgb_linear_plane_rows_shifted`, `DEC-087` item 4), so every
   camera sample equals the single-thread buffer's. Each band writes only its own disjoint
   slice of the buffer.
2. **Phase 2, the gather.** After phase 1 has joined, the buffer is read-only. The output
   is split into `min(threads, out_height)` bands of whole output rows. Each band computes
   each of its pixels exactly as the single-thread gather does: the `ActiveArea` position
   from the crop and orientation map (`DEC-043`), `W`'s source coordinate once, the bilinear
   sample of each camera plane (`warp::warp_sample3`; an identity `W` copies), and the
   entry's own store (`store_u16` or `store_f32_quantised`). Each band writes only its own
   disjoint slice of `dst`.
   *Amended by `DEC-093` (the SPEC-109 ship, 2026-11-29):* the two phases over a shared,
   `ActiveArea`-sized camera buffer are replaced by `DEC-093`'s band driver: bands of crop
   rows, each streaming the camera rows its gather reads through its own ring and a
   four-row green ring, at every thread count including one. This decision's threading
   invariance, its CA halo `H` and its band edges stand, and the bytes stay the same.

**Why it is bit-identical for every thread count.** Every output sample is a pure function
of the camera buffer, `W`, the matrix and its own position. Phase 1 produces the same
buffer as the single-thread body, sample for sample, and phase 2 applies the same
arithmetic to each pixel in the same operation order. There is no cross-thread reduction,
and the order in which pixels are visited never enters a value. So the output does not
depend on `threads`, on band edges or on scheduling.

**Every orientation.** Phase 2 reads the buffer at random positions, so it threads the 90°
rotations (orientations 5 to 8) as well. This lifts `DEC-044`'s transposing fallback for
the warped body only. The unwarped colour develop still falls back for orientations 5 to
8, as before. The Leica Q3 and SL3, the bodies this matters for, are orientation 8.

**What does not change.**

- `threads <= 1` is still a straight call to the single-thread entry. The single-thread
  warped body is unchanged.
- The errors and their order are the single-thread entry's. Every check runs on the calling
  thread before any thread is spawned or any sample is written.
- `DEVELOP_VERSION` stays `"8"`. Threading is output-invariant (`DEC-044`).
- Memory: phase 1 holds one band traversal's green rows (its rows plus `BAND_HALO`, and `H`
  each side when the CA step runs) and one CA ring of `3·(2H + 2)·width` samples per running
  band, freed before phase 2. Together they are about one green plane plus `threads` halos
  and rings. That is the single-thread body's green plane, partitioned, so the peak stays
  within a few MB of it (measured: +8.6 MB on the Q3 at 8 threads).
- **The CA halo `H`.** Phase 1's halo is `H = ⌈B⌉ + 1` rows each side, the CA step's own
  ring bound. A bilinear CA read lies at most `⌊B⌋ + 1` rows away, so `H − 1` rows give the
  same bytes unless `B` is an exact integer, where the extra row is read with weight 0. The
  verify's `H − 1` mutant therefore survives and is equivalent by construction, not a test
  gap; `H − 2` is killed by a narrow two-column strong-CA fixture (recorded at the SPEC-108
  ship from HANDOFF-218).
- **Band edges** are `⌊rows · i / bands⌋` computed in `u128`, with
  `bands = max(min(threads, rows), 1)` (`band_count`, shared with `run_row_bands`), so a
  thread count above the row count gives one-row bands and `usize::MAX` is safe.

**The ring that follows (SPEC-100 FU-3).** The next STAGE-041 spec replaces the full camera
buffer with a ring. It must keep this decision's thread-count invariance and speed-up.
Under orientations 5 to 8 a band of output rows is a band of `ActiveArea` columns and reads
every camera row, so a ring cannot feed it. The ring spec therefore bands by `ActiveArea`
rows: each band holds its own ring, develops its own camera rows and gathers its own warped
rows, and scatters into `dst` through per-output-row segments, which are disjoint. That is
a different phase 2 from this one, but the same invariance argument, and the same tests.
Its bands need the same CA halo, so it carries the verify's narrow two-column strong-CA
fixture (HANDOFF-218), the one that kills a halo two rows short.

The design probe measured what that ring costs. `W`'s vertical reach, `max |sy − y|` over
the `ActiveArea` (every 8th column), is 291 rows on the Q3, 257 on the Q2 and 24 on the
SL3, and one warped row reads a span of up to 216, 191 and 21 source rows. The CA halo is
3 rows on all three. So on the Q3:

- One ring is about 220 rows × 9,536 × 3 samples × 2 bytes, about 13 MB.
- Eight banded rings are about 100 MB against today's 363 MB buffer, a saving of about
  260 MB rather than 360 MB.
- Each band also develops the camera rows its neighbours need, up to about 290 rows at each
  edge band boundary near the top and bottom of the frame and few near the middle.

The ring spec pre-registers that trade. It is not this decision's to settle.

## Context

`DEC-088` item 2 made the threaded colour forms run the single-thread body under a
mandatory warp, so the bytes were the same by construction. The SPEC-107 baseline
(`reports/perf/stage-041-baseline.toml`, M4 Pro, best of 5, T = 8) shows the cost:

- The Q3 `colour_u16_threaded` takes 4,273 ms against 4,309 ms single-threaded, and the SL3
  and Q2 the same.
- The unwarped M11 and Pixel 7 Pro thread at 7.2× and 6.9×.

The SPEC-108 design probe (2026-11-29, the same machine, a throwaway patch of exactly this
shape, `just perf-bench` at T = 8):

- Q3 `colour_u16_threaded` 586 ms (0.14× the baseline), peak 1,070.6 MB (1.01×), digest
  `3a822d1812f19464`, the pin.
- Q3 `colour_f32_threaded` 587 ms, 1,433.8 MB, digest `6af7d2cd38f95e42`, the pin.
- SL3 `colour_u16_threaded` 592 ms, `colour_f32_threaded` 596 ms, both at their pins.
- Q2 `colour_u16_threaded` 442 ms (0.13×), `colour_f32_threaded` 445 ms, both at their pins.
- The Q3 at T = 1, 2, 3, 4, 5, 6, 7, 9, 11, 13, 14, 16 and 33 gave the pinned digest every
  time. T = 2 took 0.52× the baseline, T = 4 0.27×, T = 14 0.11×. The peak grew by about
  1 MB per band: 1,063 MB at T = 2, 1,078.7 MB at T = 14, 1,097.9 MB at T = 33.
- The tier-A thread tests (`tests/threaded.rs`, `tests/colour_warp.rs`) passed unchanged.

## Alternatives Considered

- **Option A: keep the single-thread fallback.** Correct and simple, but it leaves about
  3.7 s of the Q3's 4.3 s on the table on the bodies onyx exports.
- **Option B: one fused pass per band of output rows, each band developing the camera rows
  it needs into a band-local buffer.** It skips the shared buffer, but under orientations 5
  to 8 an output row band reads every camera row. Each band would then develop the whole
  plane, so the work would be multiplied by the band count. For orientations 1 to 4 the
  overlap is the warp's vertical reach on each band, which costs memory for no gain over
  option C.
- **Option C (chosen): two phases over one shared buffer.** Each phase is embarrassingly
  parallel, both reuse code that is already proven bit-identical in bands
  (`develop_rows_banded`, the CA rows form, `run_row_bands`), and the buffer already exists.
- **Option D: merge with the ring (SPEC-100 FU-3) into one spec.** One structural change
  instead of two. But together they are an L spec, which the template splits. The ring's
  banding under the transposing orientations (per-output-row segments) is new code that
  this spec does not need, and the speed win, the larger one, would wait for it. The ring
  constraint above keeps the two compatible.

## Consequences

- **Positive:** the warped colour develop's threaded forms run about 7× faster on the Q2,
  Q3 and SL3. Every output is unchanged, and the existing tests at 2, 3 and 8 threads now
  exercise a real banded path instead of a fallback.
- **Negative:** the warped body has two code paths, one-thread and banded, where it had one.
  Both feed the same per-pixel functions, and the tests compare them at many thread counts.
- **Neutral:** the peak memory is unchanged within about 1 %. The memory win is the ring's.

## Validation

- SPEC-108's acceptance criteria: every pinned digest holds, the threaded forms equal the
  single-thread forms at every listed thread count on the tier-A fixtures (every Bayer phase
  and orientation, CA halo wider than a band) and on the held warped bodies, and the T = 8
  time and peak targets hold against the SPEC-107 baseline.
- Revisit if a body's T = 8 speed-up falls below 5× on this machine, or if the ring spec
  finds it cannot keep the invariance.
- **Measured at the verify** (HANDOFF-218, `just perf-bench` on `58d711f`, M4 Pro, best of
  5, T = 8, exit 0 against the baseline): Q2 478.0 and 482.6 ms (0.14× and 0.15×), Q3 608.1
  and 602.1 ms (0.14×), SL3 629.3 and 620.1 ms (0.15× and 0.14×), every peak 1.01× its
  baseline. Every other row within 1.05× time and 1.01× peak. An independent main-versus-PR
  sweep over 16 DNGs at T = 1 to 64 matched all 400 lines.

## Amends

Recorded at the SPEC-108 ship (2026-11-29), as amendment lines in the earlier records
(written there in italics):

- `DEC-088` item 2, last bullet: with an applied warp the threaded forms run this
  decision's two banded phases, not the single-thread body. The bytes stay the same.
- `DEC-044`: the transposing-orientation fallback no longer applies to the warped colour
  body.

## References

- Related specs: SPEC-108 (this), SPEC-100 (FU-4; FU-3, the ring), SPEC-099 (the CA rows
  form), SPEC-051 (the threaded forms), SPEC-107 (the baseline)
- Related decisions: DEC-044, DEC-087, DEC-088, DEC-091
- Stage: `projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
