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
status: accepted                   # the item 1 amendment for the colour warp proposed by SPEC-114's design (2026-12-01), accepted at the SPEC-114 ship, 2026-12-02 (verify HANDOFF-230 approved it). The rest: at the SPEC-112 ship, 2026-12-01 (verify HANDOFF-226 approved it); jysf accepts by merging the ship PR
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
   *Amendment proposed by SPEC-114's design (2026-12-01), accepted at the SPEC-114 ship
   (2026-12-02):* the
   warped colour develop joins item 1. `develop_color_warped` builds the plane's
   `RadialMap` once per call, over the `ActiveArea` (`radial_plan(warp, aw, ah)`), before
   any band runs; the ring gather evaluates `row(y)` and `source(row, x)` at each output
   pixel's `ActiveArea` position and samples each of the three camera planes with the
   bilinear kernel, in `warp_sample3`'s order, which becomes a test oracle. The same
   operations on the same operands, so every byte is unchanged. The tangential refusal
   stays where it is (`resolve_colour_warp`, before any work), so `radial_plan`'s own
   refusal cannot fire there; an identity `W` still copies. The design measured the per-row
   hoist, sharing the taps across planes and lending the CA column table to the warped
   band: none gained anything over building the map once, so none is part of the rule.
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
   *Amended by `DEC-101` (the SPEC-120 ship, 2026-12-04):* the mono develop no longer keeps
   its passes. It runs this same framed warp (`warp_framed_into`, which now takes a row
   stride: `aw` from a compacted `ActiveArea`, the plane width `W` from a plane copy
   normalized in place), so its second `ActiveArea` buffer and its gather pass go too. The
   "What does not change" line about the mono develop's `scratch_len` is superseded by
   `DEC-101` item 4 (`A` with a warp alone, `P` with the fix and a warp).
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
   *Amended by `DEC-102` (the SPEC-121 ship, 2026-12-05):* one band single-threaded; the
   threaded entries run the strip pass in `B = max(1, min(threads, rows))` bands, each
   with its own `T + R + C` scratch region and its own halo, so every mixed value is still
   the whole plane's.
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

## Accepted at the SPEC-112 ship (2026-12-01)

Design PR 411, build PR 412 (merged as `402f5ed`), verify PR 413 (approved, merged as
`2921226`).

- **The new `scratch_len` is the maintainer's choice.** With the mix it is `T + R + C`
  without an applied warp and `A + T + R + C` with one. It shrinks with a warp (Q3 and SL3
  120,992,768 samples to 60,877,824, Q2 94,527,488 to 47,600,576, Pixel 7 Pro 22,701,936 to
  11,397,552) and grows by `C = 4·aw` at `warp_alpha` 0 on the three Leicas with a CA step
  (Q2 by 33,568, Q3 and SL3 by 38,144); the M11 (no warp, no CA step) is unchanged at
  114,432. That is acceptable because the developed mix is unreleased, and `CHANGELOG.md`
  `[Unreleased]` carries a "Changed" entry. The verify pins the held Leicas' numbers as
  literals (`verify_the_developed_mix_scratch_literals_on_the_held_leicas`).
- **Item 4's decode form matters for time, not output.** The build found that decoding the
  four words through a byte array (`to_le_bytes` and `from_le_bytes`) cost the Q3 band
  about 130 ms more than dividing per pixel; an exact four-word slice and shifts gave the
  prototype's speed. The verify's mutant v14 (the mix lends no table and divides per pixel)
  is output-equivalent, so only a timing run guards that the table is used.
- **Two test gaps the verify closed.** The framed warp's step guards and identity case
  (mutants v9, v10) survived the build's tests, whose one area and crops were too large;
  `verify_framed_warp_on_tiny_areas_every_crop_and_extreme_warps` kills both. A CA band
  halo one row short at the top (v15) survived because the build's starts all hit the
  parity that the band's even rounding hides;
  `verify_the_ca_band_develops_h_rows_each_side_at_every_parity` kills it. No defect in the
  shipped code.
- **Measured at the verify** (`reports/perf/spec-112-verify.toml`, `just perf-bench`, exit 0
  against the baseline): `developed_mix` peaks Q2 0.800x (374 MB), Q3 0.792x (457 MB), SL3
  0.787x (445 MB), Pixel 7 Pro 0.788x (84 MB) of the baseline, the M11 1.000x of SPEC-111's,
  every other row within 1.0022x. Time on five alternating rounds of `main` and the branch
  (median of per-child bests): `developed_mix` Q3 0.777x, Q2 0.782x, SL3 0.783x, Pixel
  0.803x, M11 0.982x; the mono `develop` 0.647x to 0.658x on the warped Leicas, Pixel
  0.829x; the untouched `mix_plane` 0.977x and 1.002x. A main-versus-branch sweep of 2,836
  lines a side: every digest and refusal identical, 172 `SCRATCHLEN` lines changed, each by
  the formula.

## Accepted at the SPEC-114 ship (2026-12-02)

Item 1's colour-warp amendment. Design PR 417 (shared with SPEC-113), build PR 423
(merged as `744eb8f`), verify PR 424 (approved, merged as `fecaa8d`).

- **The gather can no longer fail mid-band.** The build removed the gather's error branch
  (and `RingSink`'s stored result): `RadialMap::sample3` cannot fail, and the only error the
  old per-pixel path could raise (a tangential `W`) is refused by `resolve_colour_warp`
  before any band, as before. `radial_plan` runs before any band, and its own errors are
  unreachable from the colour develop (the opcode parse refuses a non-finite `W`, and
  `is_identity` needs `kt = 0`). The verify judged this sound; its mutant that swallows the
  plan's error survives as an equivalent, which is the evidence it is unreachable.
- **One fixture gap, not a defect.** Removing `RadialMap::source`'s `m = 0` shortcut is red
  on the `RadialMap` unit tests and the verify's probe, but green on every colour pin: no
  colour pin has a one-pixel `ActiveArea`. A 1 x 1 and a one-pixel-wide ring fixture are a
  STAGE-041 [XS] candidate.
- **Measured.** Five alternating rounds against `main`'s binary (`just perf-bench --rounds 5
  --against`, equal-length links), at the build and again at the verify: every Leica colour
  row at 0.77x to 0.82x, every range disjoint (Q3 `colour_u16` about 4.0 s to 3.2 s,
  0.774x at the verify; threaded 0.802x to 0.822x), against ceilings of 0.87x and 0.88x; the
  Pixel 7 Pro and M11 guards 0.993x to 1.011x. Peaks within 1.0032x of
  `reports/perf/spec-112-verify.toml` at the build (`reports/perf/spec-114.toml`) and 0.998x
  to 1.006x per row in the verify's rounds. A main-versus-branch sweep of 256 lines a side
  over 16 DNGs and the verify's 400 randomised develops (CFA phases, 1 x 1 areas, crops,
  every orientation, T from 1 to 64): every line identical.

## Amends

Recorded at the SPEC-112 ship (2026-12-01), as amendment lines in the earlier records
(written there in italics):

- `DEC-084` item 5: the mix runs as one band, not 512-row strips, and with a warp it
  writes straight into `dst` (no `A2`, no gather). Item 6: the new `scratch_len`.
- `DEC-088` item 3 ("Where"): one band with `H` rows each side, not each strip. Item 4: the
  new `scratch_len`.
- `DEC-094` item 4: the strips it kept at `S = 512` are gone, and `C` joins the scratch.
- `DEC-087` item 4 (`SPEC-110`'s amendment): the developed mix now lends `CaDelay` a column
  table, held in its scratch; the warped colour band still lends none.
