---
# Maps to ContextCore insight.* semantic conventions.

insight:
  id: DEC-093
  type: decision
  confidence: 0.75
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
status: accepted                   # at the SPEC-109 ship, 2026-11-29 (verify HANDOFF-220 approved it after its V-1 fix); jysf accepts by merging the ship PR
deciders: [claude, jysf]

affected_scope:
  - src/color.rs
  - src/demosaic.rs
  - src/warp.rs
  - tests/colour_ring_alloc.rs
  - tests/threaded.rs
  - tests/colour_warp.rs
  - tests/leica_colour.rs

tags:
  - performance
  - memory
  - threading
  - warp
  - stage-041
---

# DEC-093: the warped colour develop streams each band of crop rows through its own camera-row ring and a four-row green ring

## Decision

For a sensor whose first `WarpRectilinear` the colour develop applies (`DEC-088` item 2),
every entry (`develop_color_into`, `develop_color_f32_into` and their threaded forms at any
`threads`) runs one band driver instead of the full camera buffer. After every existing
check, on the calling thread and in today's order:

1. **Row bounds of `W`.** For each crop row, the lowest and highest `ActiveArea` rows its
   bilinear samples can read (`floor(sy)` and `min(floor(sy) + 1, A_h − 1)`), widened by one
   row each side and clamped. For a fixed row, `sy(x) = cy + f(u)(y − cy)` with `u = r²`
   is monotone in `x` between `x = cx`, the crop's ends and the at most two columns each
   side where `f'(u) = 0`, so the extremes are among `source_coord` at the integer columns
   either side of those breakpoints. A non-finite value, or any case outside that argument,
   makes the row's bound the whole `ActiveArea`. Over a band, the suffix minimum of the low
   bound and the prefix maximum of the high bound make arrival and eviction monotone.
2. **Bands of crop rows, every orientation.** `n = band_count(crop_h, threads)` bands with
   `DEC-092`'s `band_edge`. Each band has tiles of `K` crop rows, a develop window (its
   lowest low bound to its highest high bound) and a ring height `R_b`, the largest window a
   tile needs. **Hostile cap:** while `n > 1` and the rings' rows sum to more than `A_h`, halve
   `n` and re-plan, so the rings never hold more than today's buffer whatever `W` is.
3. **`dst` by segments.** A band's output pixels are its output rows (orientations 1 to 4)
   or one column segment of every output row (5 to 8), disjoint across bands, carved on the
   calling thread with `split_at_mut_checked` and handed to `run_row_bands`' queue.
4. **Each band streams.** One band traversal (`develop_rows_banded_in`, `DEC-044`) over its
   window plus the CA halo `H` (`DEC-092`), with a four-row green ring in place of its green
   rows, through a `CaDelay` that keeps the window's rows (the rows form, `DEC-087` item 4),
   into its own ring of camera rows. When a camera row completes, every tile whose rows have
   all arrived is gathered: each pixel's `ActiveArea` position, the identity copy or
   `warp_sample3` on the ring, and the entry's `store`, into the band's segments.
5. **Misses are counted, not possible.** A ring read outside the tile's window returns 0, as
   an out-of-buffer read does today, and is counted; the crate-private report returns the
   count and every test asserts zero.

**The green ring.** The fused kernel (`DEC-042`) finalises green row `y + 1` before it
emits row `y`, and red/blue for row `y` reads green rows `y − 1` to `y + 1` only (the
border path reflects into the same rows). So a four-row ring indexed by `row & 3` holds
every green value the kernel reads. The kernel takes its green indexing as a type
parameter: the plane (`row·w`, today's code, every other caller) and the ring (this path).

**Why it is bit-identical for every thread count.** It is `DEC-092`'s argument: every
output sample is a pure function of the camera samples it reads, `W`, the matrix and its
position. Every camera row a band develops equals the full buffer's row (the band traversal
equals the whole plane, `DEC-044`; the CA rows form equals the whole-plane step, `DEC-087`
item 4; the green ring holds the same values the plane would). The gather is the same
functions in the same order per pixel. Nothing is reduced across bands, so neither
`threads`, the band edges, `K`, the ring heights, the halving nor the schedule enters a
value.

**Recorded at the SPEC-109 ship (2026-11-29), from HANDOFF-219 and HANDOFF-220:**

- **The roots of `f'` use the numerically stable form (verify V-1, ship-blocking, fixed).**
  Item 1's breakpoints are the roots of `f'(u) = a·u² + b·u + c`. `read_row_bounds`
  (`src/warp.rs`) finds them as `q = −(b + sign(b)·√disc) / 2`, roots `q / a` and `c / q`,
  never the textbook `(−b ± √disc) / 2a`. With `kr3` tiny beside `kr2` (a fitted quadratic
  with float noise in `kr3`, say `1e-16`), `a` is tiny, the textbook form cancels, and the
  interior critical point is lost: the bound then misses rows the warp reads, and the ring
  reads them as 0, silently. The build shipped the textbook form; no held file triggers it
  (the corpus's coefficients are well-conditioned), so only an adversarial fixture found it.
  On a 96 × 80 plane with `kr = [1, −2, 2, 1e-16]` the textbook form gave 1,104 misses at
  orientation 1 and bytes that changed with `threads`. Pinned by the ring fixtures
  `vanishing-cubic` and `vanishing-cubic-ca` (`a_vanishing_cubic_term_never_misses`, in
  `src/color.rs`, whose digests were computed on `main` at `ed02a01`), by
  `row_bounds_hold_with_a_vanishing_cubic_term` (`kr3` of ±1e-16, 1e-13, 1e-10 and 1e-300,
  in `src/warp.rs`), and by two seeded sweeps: `row_bounds_contain_every_read_of_a_seeded_sweep`
  (3,000 brute-force cases) and `the_ring_never_misses_on_a_seeded_sweep` (48 sensors, every
  orientation, T = 1 to 22, zero misses and the same bytes at every count).
- **The hostile cap folds small planes to one band, by design.** Item 2's halving runs while
  the rings sum past `A_h`. On a small plane a single tile's window is already a large share
  of `A_h`, so every small tier-A plane collapses to one band at any `threads`. That is the
  cap doing its job (the rings never exceed today's buffer), and the output is unaffected:
  the bytes are the single-band bytes, which are `main`'s. Multi-band coverage therefore
  lives on the 160- and 400-row fixtures the build added, and the halving itself is pinned by
  the verify's `capped` fixture (T = 8 and 7 run 4 bands, 6 runs 3, 5 runs 5; a
  decrement-by-one cap fails it). Its `<` against `<=` survives only on an exact tie.
- **The one-row widening makes four mutants equivalent.** Item 1 widens each row's bound by
  one row each side, so the edge row of every window is developed but never read. Hence the
  bound without the widening, the tile gathered one row early, and the CA halo at `H − 1`
  and at `H − 2` all give the same bytes on every fixture: equivalent by construction, not
  test gaps. Their sharper neighbours are red: the tile one row late, the two-row variants,
  and `H − 3`, which the verify's `edge-centre-ca` fixture kills (optical centre on the top
  row, red and blue 1 % outward, so the CA reach nears `B` at the lower bands' interior
  edges; `the_ca_halo_holds_at_interior_band_edges`, T = 4 and 8). The build's `K = 16`
  stands (32 and 64 measured no faster, and larger).
- **Measured at the verify** (HANDOFF-220, `just perf-bench` on `d760452`, M4 Pro, best of
  5, exit 0 against the baseline, a quiet machine): Q3 `u16` 592 MB single-threaded and
  660 MB at T = 8 (0.56× and 0.62× of 1,062), `f32` 954 and 1,022 MB (0.67× and 0.72×);
  Q2 `u16` 478 and 527 MB, `f32` 759 and 809 MB; SL3 `u16` 569 and 603 MB, `f32` 931 and
  964 MB. T = 8 times against SPEC-108's: Q2 501 and 518 ms, Q3 619 and 632 ms, SL3 586 and
  605 ms, every one under its 1.10× bound. Single-thread 1.01× to 1.05× the baseline; the
  other 57 rows within noise. A main-versus-branch sweep of 10 colour DNGs, `u16` and `f32`,
  single and T = 1 to 64 (266 lines) matched.

**What does not change.** The errors and their order. `DEVELOP_VERSION` `"8"`.
`DEC-092`'s CA halo `H = ⌈B⌉ + 1` and its band edges. Every other colour caller keeps the
green plane and its code. The scratch forms allocate nothing.
*Amended by `DEC-094` (the SPEC-111 ship, 2026-11-30):* "every other colour caller keeps the
green plane and its code" no longer holds. Every caller of the fused kernel keeps its green
in this four-row ring (`min(h, 4)` rows); the plane form is a `#[cfg(test)]` oracle only.

## Context

The SPEC-107 baseline and SPEC-108's verify (M4 Pro, best of 5): the Q3 `colour_u16` peaks at
1,062 MB single-threaded and 1,070.5 MB at T = 8, `colour_f32` at 1,424 and 1,432.5 MB. Of
that, 363 MB is the `3·A` camera buffer and 121 MB the green plane. `DEC-092` recorded
the constraint this decision answers: under orientations 5 to 8 a band of output rows reads
every camera row, so the ring must band by `ActiveArea` rows and scatter through per-row
segments.

The SPEC-109 design probe (2026-11-29, public API, every pixel of each `ActiveArea`):

- `W`'s reach `max |sy − y|`: Q2 256.7, Q3 290.6, SL3 24.2 rows; one row's read span at most
  193, 218 and 24 rows; the per-row low and high bounds monotone in `y` on all three.
- Ring per band at `K = 16`: Q2 206 rows (10.4 MB), Q3 230 (13.2 MB), SL3 38 (2.2 MB). Their
  sum over 8 bands: 53.6, 67.4 and 12.1 MB.
- Camera rows developed over the bands: Q3 0.978× the `ActiveArea` at T = 1 (the warp pulls
  inward, so the edge rows are never read), 1.093× at T = 8 (busiest band 1.161× an even
  share); Q2 1.096× (1.165×); SL3 1.023× (1.029×).
- Projected peaks on the Q3: `u16` about 591 MB at T = 1 and 648 MB at T = 8 (0.56× and
  0.61× of 1,062); `f32` about 953 and 1,010 MB (0.67× and 0.71× of 1,424).

## Alternatives Considered

- **Option A: keep the buffer.** Simple and proven; leaves about 480 MB on the Q3 and keeps
  the `f32` form at 1.4 GB.
- **Option B: band phase 2 by camera rows and scatter forward.** Each output pixel's
  bilinear tap reads two camera rows, which can straddle a band edge, so an output pixel
  would have two owners. The gather direction is the natural one; this is not.
- **Option C: SPEC-108's output-row bands, each with a camera-row ring.** Under orientations
  5 to 8 each band reads every camera row, so each ring is the whole buffer and each band
  develops the whole plane.
- **Option D: crop-row bands with a chunked develop** (each band developed in strips through
  today's traversal with a fresh CA delay per strip, as the developed mix does; no kernel
  change). The ring must hold a strip more and each strip re-develops 13 halo rows. On the
  Q3 at T = 8: rings of 126 MB plus 23 MB of green at `C = 128`, with 1.195× the rows
  (busiest band 1.276×). About twice the memory and three times the re-developed work of
  option E, and likely over the time ceiling.
- **Option E (chosen): crop-row bands, each streamed once through a camera-row ring and a
  four-row green ring.** The smallest ring, no strip halos, one code path for every thread
  count. It costs a kernel change, kept to a second monomorphised indexing so no other
  caller's code moves.
- **Option F: a power-of-two ring with a mask.** Cheaper indexing, up to twice the ring;
  left to the build only if the slot table measures slower.

## Consequences

- **Positive:** the warped colour develop's peak falls by about 420 to 470 MB on the Q3, the
  `u16` forms to about 0.6× and the `f32` forms to about 0.7× their baselines, and the single
  and threaded forms share one body instead of two.
- **Negative:** at T = 8 the bands re-develop about 9 % of the rows on the Q2 and Q3, and the
  edge bands carry most of it, so the threaded time may rise by up to about 8 % against
  SPEC-108. The fused kernel gains a type parameter. The bound adds an argument that must
  hold for every radial `W`; the hostile cap and the whole-row fallback make a failure of it
  cost memory, not bytes, and the miss count makes it visible to tests.
- **Neutral:** single-threaded time is about unchanged (the never-read edge rows are no
  longer developed).

## Validation

- SPEC-109's acceptance criteria: every pinned digest holds; tier-A digests computed on
  `main` before the change hold at every thread count; the main-versus-branch corpus sweep at
  T = 1 to 64 matches; the Q2, Q3 and SL3 `u16` peaks at most 0.70× and `f32` at most 0.78×
  their baselines; the T = 8 times at most 1.10× SPEC-108's verify; the single-thread times at
  most 1.10× the baseline; a tier-A allocation guard shows no buffer-sized allocation.
- Revisit if a held body's ring at T = 8 sums to more than a quarter of its camera buffer,
  if the T = 8 time rises more than 10 % against SPEC-108, or if a radial `W` is found whose
  read rows escape the bound.

## Amends

Recorded at the SPEC-109 ship (2026-11-29), as amendment lines in the earlier records
(written there in italics):

- `DEC-092`: the two phases over a shared buffer are replaced by this decision's band
  driver; its threading invariance, CA halo and band edges stand.
- `DEC-088` item 2: the warped colour develop holds a ring of camera rows per band, not an
  `ActiveArea`-sized buffer.
- `DEC-042`: the fused kernel's green storage is a parameter; the warped colour develop uses
  a four-row ring.

## References

- Related specs: SPEC-109 (this), SPEC-108, SPEC-100 (FU-3), SPEC-099, SPEC-107, SPEC-051
- Related decisions: DEC-092, DEC-088, DEC-087, DEC-044, DEC-042, DEC-091
- Stage: `projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
