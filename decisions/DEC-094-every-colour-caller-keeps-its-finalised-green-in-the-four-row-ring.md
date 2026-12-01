---
# Maps to ContextCore insight.* semantic conventions.

insight:
  id: DEC-094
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

created_at: 2026-11-30
supersedes: null
superseded_by: null
status: accepted                   # at the SPEC-111 ship, 2026-11-30 (verify HANDOFF-224 approved it); jysf accepts by merging the ship PR
deciders: [claude, jysf]

affected_scope:
  - src/demosaic.rs
  - src/color.rs
  - src/develop.rs
  - tests/colour_ring_alloc.rs
  - tests/support/developed_mix.rs
  - tests/developed_mix.rs

tags:
  - performance
  - memory
  - stage-041
---

# DEC-094: every colour caller keeps its finalised green in the four-row ring

## Decision

The fused colour kernel (`DEC-042`) keeps its finalised green in `DEC-093`'s four-row
ring (`GreenRing`, row `y` at `(y & 3)·w`) for **every** caller, not only the warped
colour develop. No caller holds a `w·h` green plane or a band's green rows any more.

1. **The whole-plane traversal** (`develop_color_fused`) allocates one work buffer of
   `(RING + GREEN_RING_ROWS)·w` samples (the normalised-row ring, then the green ring) and
   takes no `green` argument. Its callers stop allocating the `w·h` plane:
   `develop_color_with` (the unwarped colour develop, `u16` and `f32`; the sensor-geometry
   planes and the mono mix plane without a CA step) and `srgb_linear_plane_shifted` (the
   same planes with the CA step).
2. **The band traversal** (`develop_rows_banded`, `develop_rows_banded_in`) uses the ring.
   The allocating form allocates `band_ring_work_len(w)` whatever the band's height; the
   caller-work form reads its green ring from the caller's `work`. Its callers: the
   `_rows_` forms of the sensor-geometry planes (with and without the CA step), the
   threaded unwarped colour develop's bands, `demosaic_into_threaded`, and the developed
   mix's strips. `develop_rows_banded_ring_in` (`SPEC-109`) becomes the one band form.
3. **The ring's height.** `GreenRing` holds `min(h, 4)` rows for a plane or band of `h`
   rows (`h < 4` uses slots `0..h` only, since `y & 3 = y` there). So no traversal's
   work grows on any input, however small.
4. **The developed mix's scratch.** The strip work `T_H = w·(min(h, S + 2H + 7) + 8)`
   (`DEC-084` item 6, `DEC-088` item 4) becomes `T = w·(min(h, 4) + 8)`, independent of
   the strip height `S` and the CA halo `H`. `scratch_len` is `T + R` without an applied
   warp and `A + max(A, T + R)` with one (`R = 3·(2H + 2)·w`, unchanged). The strips
   themselves (`S = 512`, `DEC-084` item 5) and the CA ring are unchanged, so
   `develop_with_scratch_into` still allocates nothing and `develop_with_into` still makes
   exactly one allocation of `scratch_len` samples. On every input the new `scratch_len` is
   at most today's.
   *Amended by `DEC-095` (the SPEC-112 ship, 2026-12-01):* the strips (`S = 512`) are gone;
   the mix runs one band. `scratch_len` gains `C = 4·aw` (the CA column table) and loses the
   `max`: `T + R + C` without an applied warp, `A + T + R + C` with one. So it is no longer
   at most this item's number on every input: it grows by `C` at `warp_alpha` 0 when the CA
   step runs.
5. **The plane form stays only as a test oracle.** `GreenPlane` and the plane-indexed band
   form become `#[cfg(test)]`, kept so the tests can compare every traversal against the
   plane, as `SPEC-109`'s `green_ring_traversal_equals_the_plane` does. Production code has
   one green storage and one monomorphised kernel per sink.

**Why it is bit-identical.** `DEC-093`'s argument, applied to every caller: the kernel
finalises green row `y + 1` before it emits row `y`, and the red/blue of row `y`, the
interior and the reflecting border alike, read green rows `y − 1` to `y + 1` only. Four
slots keep those three rows and the frontier row apart, so every green read returns the
value the plane would. The green the kernel hands to `emit` is read from the same slot
before the frontier moves. Nothing else reads green after the traversal: the CA step's
`CaDelay` receives each pixel's triple by value through `emit` and keeps its own ring
(`DEC-087` item 4), so `H`, its halo and its ring are untouched. The band extents
(`BAND_HALO`, the even local top), the row ranges, the strips and the thread bands are
unchanged, so every caller emits the same pixels in the same order with the same values.

**What does not change.** Every output byte and every pinned digest. `DEVELOP_VERSION`
`"8"` and `MONO_MIX_VERSION` `"1"`. The errors and their order. The `_rows_` forms' row-range
contract and the threaded forms' invariance in `threads` (`DEC-044`). The warped colour
develop (`DEC-093`), which already uses the ring. The CA step and its ring.

## Context

The SPEC-109 ring left every other caller on the plane, at a cost of `2·w·h` bytes each
(121 MB on the Q3, SL3 and M11, 95 MB on the Q2, 23 MB on the Pixel). The SPEC-111 design
prototype (a scratch copy of `main` `5be4531` switching the four places that choose the
storage) ran the full `just perf-bench` with every digest equal to the baseline's, and the
target rows' peaks fell by exactly that: Q3 `srgb_plane_u16` 700 to 579 MB, `mix_plane` 458
to 338 MB; M11 `colour_u16` 710 to 589 MB, its threaded form 712 to 592 MB; Pixel
`mix_plane` 84 to 61 MB. The developed mix's scratch falls only where no warp applies
(the M11: about 10 MB); with a warp, `A` dominates `max(A, T + R)` on every held file.
Time, judged on five alternating rounds of `main` and the prototype (median of each
binary's five per-child best times): 0.990× to 1.016× across the Q3, M11, Pixel and Q2
target rows. A variant that took the three green row slices once per row was 0.986× to
0.995× on the Q3 and 1.016× to 1.028× on the M11 and Pixel: codegen either way, so the
decision keeps the kernel's indexing and changes only where the storage is chosen.

## Alternatives Considered

- **Option A: leave the callers on the plane.** Keeps about 121 MB per 60 MP frame in every
  sensor-geometry plane and unwarped colour develop, which onyx's iPad export and viewport
  call most.
- **Option B: the ring everywhere, keep the developed mix's `scratch_len`.** The scratch
  form would accept a buffer larger than it uses. `scratch_len` is an exact-length contract
  (`DEC-060` §2), so the numbers would describe memory that is never touched; and the
  allocating form would still allocate it.
- **Option C (chosen): the ring everywhere, `scratch_len` shrinks.** One green storage in
  production, the largest saving, and `scratch_len` keeps describing what the mix uses. A
  caller that sizes its scratch with `scratch_len` (the documented way) needs no change; a
  caller that hard-coded today's number gets `DevelopScratchWrongLength`, a typed error,
  and the change is a `CHANGELOG` "Changed" line.
- **Option D: also drop the developed mix's strips.** With a four-row ring the strips no
  longer bound the green memory, so one pass over the rows would save the strips' halo
  re-development (`2·BAND_HALO + 1 + 2H` rows per 512-row strip, a few percent). It changes `DEC-084` item 5 and the
  mix's time, not its memory, so it belongs to the developed-mix-cost line of STAGE-041,
  not here.
- **Option E: a two-row ring.** The kernel reads three green rows and writes a fourth while
  they are live; fewer than four slots alias (`SPEC-109`'s mutant 7 showed three fail).

## Consequences

- **Positive:** about 121 MB off every 60 MP sensor-geometry plane and unwarped colour
  develop, single-threaded or threaded; the `_rows_` forms allocate `12·w` samples of green
  and ring whatever the strip height; the developed mix's scratch is a fixed `12·w` plus its
  CA ring without a warp. One green storage in production.
- **Negative:** `scratch_len` returns a smaller number for the developed mix on every file
  without an applied warp. A consumer that stored the old number must re-query it.
- **Neutral:** time. The ring's writes stay in cache instead of streaming a plane; the
  spec measures it on alternating runs and pre-registers a ceiling.

## Validation

- SPEC-111's acceptance criteria: every pinned digest holds; the main-versus-branch corpus
  sweep over every affected entry and tiling is identical; the per-row peak targets; the
  time ceilings judged on repeated alternating runs; `DEVELOP_VERSION` and
  `MONO_MIX_VERSION` unchanged; the scratch forms allocate nothing; the allocation-size
  test covers every caller.
- Revisit if a kernel change makes red/blue read green further than one row away (the ring
  would then need more slots, and the ring-versus-plane tests fail first).

## Accepted at the SPEC-111 ship (2026-11-30)

Design PR 406, build PR 407 (merged as `4c8ac64`), verify PR 408 (approved, merged as
`465032e`).

- **Option C, the shrinking `scratch_len`, is the maintainer's choice** (the design PR's open
  question called it "option A"). The developed mix's `scratch_len` is now `T + R` without an
  applied warp and `A + max(A, T + R)` with one, `T = w·(min(h, 4) + 8)`: on the M11, from
  5,025,472 samples to 114,432. That is acceptable because the developed mix is unreleased
  (`SPEC-093` is in `[Unreleased]`; no published version has `mono_mix`), and `CHANGELOG.md`
  `[Unreleased]` carries a "Changed" entry telling a consumer to size the scratch with
  `scratch_len` and not keep an old number.
- **The ring's row cap is tied to the mix's scratch by a test.** The build's mutant 2 (the
  ring's rows uncapped, `GREEN_RING_ROWS` for every height) was red only on a row-count
  assertion, because the scratch formula reads the constant, not `GreenRing::rows`. The
  verify added `verify_the_mix_on_planes_under_four_rows`, which runs the developed mix on
  planes of 1 to 6 rows on exactly `scratch_len` samples; under that mutant the mix refuses.
  It also added `ring_equals_the_plane_on_narrow_planes_and_every_band` (widths and heights
  1 to 9, every phase and odd origin, every band on garbage-filled work against the plane
  oracle).
- **Measured at the verify** (`reports/perf/spec-111-verify.toml`, `just perf-bench`, exit 0
  against the baseline): every pre-registered peak met, about 121 MB lower on each 60 MP
  sensor-geometry plane and unwarped colour develop (Q3 `mix_plane` 458 to 337 MB, M11
  `colour_u16` 710 to 589 MB), every other row within 1.003× of SPEC-110's. Time on five
  alternating rounds of `main` and the branch: the 14 rows at 0.983× to 1.021× against a
  1.04× ceiling; the M11 `mix_plane` 1.021× reproduces (a real cost of about 2 %). A
  main-versus-branch sweep of 1,094 lines a side: every output line identical, 16
  `SCRATCHLEN` lines smaller.

## Amends

Recorded at the SPEC-111 ship (2026-11-30), as amendment lines in the earlier records
(written there in italics):

- `DEC-093`: "Every other colour caller keeps the green plane and its code" no longer holds;
  every caller uses the ring (this decision).
- `DEC-042`: the fused kernel's green storage is the four-row ring for every caller; the
  plane form is a test oracle.
- `DEC-084` item 6 and `DEC-088` item 4: the developed mix's strip work is
  `T = w·(min(h, 4) + 8)`, independent of `S` and `H`.

## References

- Related specs: SPEC-111 (this), SPEC-109 (FU-1), SPEC-093, SPEC-100, SPEC-107, SPEC-110
- Related decisions: DEC-093, DEC-042, DEC-044, DEC-060, DEC-084, DEC-087, DEC-088, DEC-091
- Stage: `projects/PROJ-006-spectral-monochrome-mixer/stages/STAGE-041-performance-and-memory.md`
