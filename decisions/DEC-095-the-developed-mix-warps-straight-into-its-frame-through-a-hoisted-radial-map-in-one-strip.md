---
# Maps to ContextCore insight.* semantic conventions.

insight:
  id: DEC-095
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
status: proposed                   # SPEC-112 design; accepted at its ship (jysf accepts by merging the ship PR)
deciders: [claude, jysf]

affected_scope:
  - src/warp.rs
  - src/develop.rs
  - src/color.rs
  - src/demosaic.rs
  - tests/developed_mix.rs
  - tests/support/developed_mix.rs

tags:
  - performance
  - memory
  - stage-041
---

# DEC-095: the developed mix warps straight into its frame through a hoisted radial map, in one strip

## Decision

Four output-identical changes to how the developed mix (`DEC-084`, `DEC-088`) and the
mono warp do their work. None changes an operation, its operands or its order on any
output value, so every output byte is unchanged.

1. **The warp's geometry is hoisted (`apply_warp_into`, and the mix's warp).** Per call:
   the tangential refusal (only when the plane has at least one pixel, as today, where the
   check sits inside the pixel loop), and `source_coord`'s plane constants `cx`, `cy` and
   `m = hypot(mx, my)`, by the same statements. Per row: `fy − cy`, `dy = (fy − cy)/m`
   and `dy·dy`. Per pixel, in today's order: `fx − cx`, `dx = (fx − cx)/m`,
   `r2 = dx·dx + dy·dy`, `f = kr0 + kr1·r2 + kr2·r2·r2 + kr3·r2·r2·r2`, `x' = cx + f·(fx − cx)`,
   `y' = cy + f·(fy − cy)`, and `(fx, fy)` itself when `m = 0`. Then `bilinear_taps`, the
   four reads by row offset (`y0·w`, `y1·w`, computed once per pixel, where today each read
   does a checked `u64` multiply), and `bilinear_blend`. The mono develop calls
   `apply_warp_into`, so its warped rows get faster too, with its scratch unchanged.
   `warp_sample3` (the colour warp) is not changed here.
2. **The mix's warp writes straight into `dst`.** With a non-identity warp, the strip pass
   still mixes the `ActiveArea` into `A1`. Then one pass evaluates the warp at each pixel
   of the crop rectangle (`ActiveArea` coordinates `crop_origin + (x, y)`, over the whole
   `ActiveArea`'s `width × height` as today) and writes it to that pixel's oriented output
   slot, by the crop-and-orientation map the mono gather uses
   (`output_coords_from_crop`, as an affine index walk like `CropScatter`, `DEC-043`).
   The value at an `ActiveArea` pixel does not depend on which other pixels are evaluated,
   or in what order, so `dst` equals today's warp into `A2` followed by
   `crop_and_orient_from_active_into`. `A2` and the gather pass go. This amends `DEC-084`
   item 5 ("the mono develop's own passes run unchanged") for the mix only; the mono
   develop keeps its passes.
3. **One strip.** The mix's rows go through the band traversal as one band: rows
   `start..end` (the framed rows without a warp, the `ActiveArea` rows with one), and with
   the CA step rows `start − H .. end + H` clamped to the plane, one `CaDelay` keeping
   `start..end`. `MIX_STRIP_ROWS` goes. Since `DEC-094` the strip work does not depend on
   the strip height, so the scratch does not grow; the strips' halo re-development
   (`2·BAND_HALO + 1 + 2H` rows per 512-row strip edge) goes. Any tiling of a band gives
   the plane's values (`DEC-044`, `DEC-087` item 4), so one band is one more tiling of the
   same values. A hostile halo (`H` at the `ActiveArea` height, SPEC-100 FU-2) now develops
   the plane once instead of once per strip. This amends `DEC-084` item 5 ("in strips of
   512 rows").
4. **The CA step's column geometry lives in the mix's scratch.** When the CA step runs,
   the strip pass first writes, for each `ActiveArea` column `ax`, `dx·dx` with
   `dx = (ax − cx)/m` (`ChromaticShift::column`'s statements) into `C = 4·aw` samples of
   the scratch: the `f64`'s bit pattern as four `u16` words, low word first. The delay
   reads `dx·dx` back with `f64::from_bits` (exact) and computes `fx − cx` per pixel (one
   subtraction, the same statement as today). So each pixel does the same arithmetic on the
   same values as `ChromaticShift::column` gives today, without the per-pixel division.
   The sensor-geometry entries keep their `Vec<CaColumn>` (`SPEC-110`); the mix cannot
   allocate.

**The scratch.** With `T = w·(min(h, 4) + 8)` (`DEC-094` item 4), `R = 3·(2H + 2)·w` and
`C = 4·aw` (both 0 without the CA step; `w` the plane width, `aw` the `ActiveArea`'s),
`scratch_len` with the mix is `T + R + C` without an applied warp and `A + T + R + C`
with one, laid out `| A1 | T | R | C |`. The held warped files size at about `A`, half of
today's `2A` (Q3 120,992,768 samples to 60,877,824). Without a warp the number grows by
`C` when the CA step runs (the Q2 at `warp_alpha` 0: by 33,568 samples) and is unchanged
otherwise. With a warp it is smaller than today's whenever `A ≥ T + R + C`, which holds on
every held file, and larger by at most `C` on planes a few dozen rows tall.
`develop_with_scratch_into` still allocates nothing and `develop_with_into` makes its one
allocation of exactly `scratch_len` samples (`DEC-060` §2). The developed mix is
unreleased, so the change is a `CHANGELOG` "Changed" line, as `DEC-094`'s was.

**What does not change.** Every output byte and pinned digest; `DEVELOP_VERSION` `"8"` and
`MONO_MIX_VERSION` `"1"`; every refusal and its order (`DEC-084` item 7, `DEC-088` item 5);
`apply_warp_into`'s signature, errors and their order; the mono develop's passes and
`scratch_len`; the colour develop and the sensor-geometry entries.

## Context

On the Q3 the developed mix took 3,418 ms at the STAGE-041 baseline and 2,770 to 2,890 ms
on `main` after SPEC-110 and SPEC-111, against 938 ms for the mono develop. The SPEC-112
design timed its passes on `main` `7ef6385` (a scratch copy with timers): the strips
1,975 to 2,005 ms, the warp 625 to 650 ms, the gather 185 to 212 ms. The strips are within
about 8 % of `mix_plane` (1,831 to 1,845 ms), the same mix over the whole plane; the gap is
the per-pixel column division (about 110 ms) and the strips' halo rows. The warp recomputed
`hypot`, the plane's constants and two divisions at every pixel; hoisting them halved it
(625 to 337 ms). The gather is a second `A`-sized pass and the `A2` buffer, 121 MB, is the
whole difference between the mix's peak and the mono develop's working set.

A prototype of all four changes (scratch worktrees of `main`, digests gated by
`just perf-bench` against the baseline and by a main-versus-prototype sweep of 16 DNGs,
1,984 lines a side, all identical) measured the Q3 `developed_mix` at 2,183 to 2,215 ms
and 458 MB (577 MB today), and the mono `develop` at 594 to 617 ms (938 ms today).

## Alternatives Considered

- **Leave the warp per pixel.** Keeps about 300 ms of recomputed constants on every warped
  60 MP frame, in the mix and the mono develop alike.
- **A per-column table for the warp too** (`dx·dx` per crop column, like item 4). Measured
  1.5 % on the Q3 mix (350 to 316 ms of warp); another scratch region and a second
  encoding for little. Not taken; the build may add it only within the same targets.
- **The column table as a `Vec<CaColumn>`.** Measured, it is slightly slower than the
  encoded table (Q3 2,233 against 2,192 ms) and it is an allocation, which the scratch form
  forbids.
- **Keep the strips.** They cost the Pixel about 4 % (five strip edges on 2,924 rows) and
  the Leicas under 1 %, and they made a hostile halo multiply the work.
- **Fuse the warp into the mono develop too.** It would drop the mono develop's `A2` and
  gather as well, but its `scratch_len` (`2A`) is released (0.2.7), so shrinking it is a
  behaviour change for published callers. A candidate line for the maintainer, not this
  decision.
- **A threaded developed mix.** The largest win left (the SPEC-110 design's eight-thread
  probe of the sensor-geometry rows forms ran at 0.13x to 0.15x). It needs a new public
  entry, so it is a candidate line, only if onyx asks.
- **SIMD, FMA, reassociation, `f32`.** Each changes values or needs intrinsics; out of the
  stage's scope.

## Consequences

- **Positive:** the warped developed mix runs at about 0.77x of `main` (0.64x of the
  baseline) and peaks about 121 MB lower on a 60 MP frame (about 0.79x of the baseline); the
  mono develop's warped rows run at about 0.65x. One band per mix, so a hostile halo costs
  one pass.
- **Negative:** `scratch_len` with the mix changes again (smaller with a warp, `C` larger
  without one when the CA step runs). A consumer that stored the number gets
  `DevelopScratchWrongLength` and must re-query. The mix's scratch now holds `f64` bit
  patterns in `u16` words, which a reader of the layout must know (the layout stays
  private, `DEC-060` §3).
- **Neutral:** the unwarped M11 and the mono develop's unwarped rows do not move.
