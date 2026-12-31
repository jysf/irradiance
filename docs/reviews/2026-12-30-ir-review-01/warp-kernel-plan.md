# Plan: an optional sharper lens-correction kernel

Status: **superseded on 2026-12-30** by `SPEC-129` (`STAGE-046`) and `DEC-106` (proposed), which are the contract.
Two things changed there: the time limit is 2.0x, because a probe predicted 1.7x on one thread and 1.5x on eight,
and the columns are summed before the rows, which was faster. The text below is the original plan.

## Goal

Let a caller choose a sharper resampler for the `WarpRectilinear` lens correction. **The default
does not change by a single bit.**

## Why it must be optional

- `DEC-058` promises that `DevelopOptions::default()` equals `develop_into` forever.
- Adding a field whose default keeps the old output needs no `DEVELOP_VERSION` bump (`DEC-058` §5).
- Onyx draws the same warp in Metal and checks it against irradiance. With an option, Onyx
  adopts the new kernel when its shader is ready. Nothing breaks before that.
- Softer is a legitimate taste. Bilinear also hides noise, unevenly across the frame.

## Evidence

18 of the maintainer's Q2 Monochrom frames, three at each of ISO 200, 400, 800, 1600, 3200 and
6400 ([results](probe/results/q2scan.txt)). Fine contrast kept compared with the uncorrected frame, median per frame:

| | Bilinear (now) | Catmull-Rom | Lanczos3 |
|---|---|---|---|
| Flat areas (mostly grain) | 0.50 to 0.51 | 0.68 to 0.69 | 0.77 to 0.79 |
| Busiest areas (detail plus grain) | 0.44 to 0.72 | 0.58 to 0.86 | 0.65 to 0.93 |
| Visible halos, worst frame, parts per million | - | **0.0** | 25.8 |

A halo here is a pixel more than 1% of full scale outside the range of its 4x4 neighbours.
The gain is the same at every ISO. In crops at 3x, the difference is **subtle**: fine strands and grain are
crisper, and defocused areas look the same. This is a refinement, not a transformation.

## Design

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum WarpKernel {
    /// Today's output, and the default.
    #[default]
    Bilinear,
    /// Sharper: a 4x4 cubic. Can overshoot at hard edges.
    CatmullRom,
}

// new field on DevelopOptions
pub warp_kernel: WarpKernel,
```

**What the user gets.** irradiance offers named choices; the app words them. For Onyx, something like
"Lens correction detail: Smooth / Crisp". If a slider is wanted later, the app can blend the two linear
results, so irradiance needs no strength parameter to version and test.

**Why only Catmull-Rom.** It matches Apple's measured softness, costs less than Lanczos3 and needs no
trigonometry, so it stays bit-identical across machines. The enum is open, so Lanczos3 can be added on request.

**Exact arithmetic (part of the contract).** `f64`, no fused multiply-add. Clamp `(x, y)` into the plane as today, take
the floor and the fraction `t`. Weights for taps -1, 0, 1, 2:

```
w0 = 0.5 * (-t3 + 2*t2 - t)        w1 = 0.5 * (3*t3 - 5*t2 + 2)
w2 = 0.5 * (-3*t3 + 4*t2 + t)      w3 = 0.5 * (t3 - t2)
```

with `t2 = t*t`, `t3 = t2*t`. Clamp each tap's row and column into the active area. Sum four taps
left to right on each row, then the four rows top to bottom. Add 0.5, floor, clamp to 0..65535.
Provenance: Keys, "Cubic convolution interpolation for digital image processing", IEEE TASSP 29(6), 1981,
with a = -0.5. Confirm against the paper at design and add a ledger row. No RAW engine source is needed or allowed.

**Where it applies**

| Path | This change |
|---|---|
| Mono develop | yes |
| Colour file to mono (`mono_mix`) | yes, on the final warp; it shares the same framed warp code |
| Red and blue alignment before the mix | stays bilinear, because Onyx's sensor-geometry planes depend on it |
| Colour develop (`develop_color_*`) | no; it takes no options today. |
| `apply_warp_into` | unchanged; add `apply_warp_with_into` taking the kernel |

**Interactions.** No warp, `warp_alpha` 0 or an identity warp: the kernel has no effect. The `FullActiveArea` bounds rule
stays as it is; the wider taps clamp at the edge. They also reach slightly further towards the Q2M's garbage rows.

**Code touched.** `src/develop.rs` (`warp_framed_planned`, the option, docs), `src/warp.rs` (sampler beside
`RadialMap::sample`), one fuzz option bit, `examples/perf-bench.rs`, README, changelog, ledger. A new decision record
supersedes `DEC-024`'s kernel reasoning and notes that viewport parity under `DEC-084` is per kernel.

## Acceptance criteria (set before building)

| # | Criterion | Falsified by |
|---|---|---|
| 1 | Default and explicit `Bilinear` match all existing pins; `DEVELOP_VERSION` stays 9 | any changed digest |
| 2 | Weights at t = 1/2 are -1/16, 9/16, 9/16, -1/16, and at t = 1/4 are -9/128, 111/128, 29/128, -3/128 | a = -0.75; swapped outer taps |
| 3 | A constant plane is unchanged, at every value tested | weights that do not sum to one |
| 4 | Whole-pixel positions return the source exactly | tap off by one |
| 5 | Straight-edge overshoot is above 7% and at most 7.5% of the step; two-edge corners at most 15.5% | wrong kernel or lost clamp |
| 6 | Synthetic noise kept is 0.82 ± 0.02, against 0.67 ± 0.02 for bilinear | option not wired through |
| 7 | An independent test-side reference agrees on every pixel, edges included | any sampler slip |
| 8 | Same bytes at every thread count, and on x86_64 and arm64 | any non-deterministic step |
| 9 | Mono and `mono_mix` both honour the option | wired on one path only |
| 10 | Q2M develop takes at most 1.5x the bilinear time, at 1 and 8 threads | slower: report it, do not widen the bound |
| 11 | Semver check reports additions only | any break |

Criteria 2 to 6 were checked on a prototype of this arithmetic ([results](probe/results/kernelspec.txt)):
0 of 2,621,440 constant samples changed, overshoot 7.41% and 15.36%, noise 0.820 and 0.674. Criterion 10 is the real risk; the
prototype is not optimised, so the final cost is unknown.

## Steps

1. Quality tests first: grating, noise and edge fixtures that record today's bilinear figures.
2. Sampler, `apply_warp_with_into` and the test-side reference.
3. Option on the mono and `mono_mix` paths, with threading, fuzzing, timing and docs.
4. Independent verify, then release.
5. In Onyx: match the kernel in `Display.metal` at 50% zoom and above, extend the parity test, add the control.

Until step 5, Onyx should not offer "Crisp" for export only, because the preview would no longer match the file.

## Decisions for the maintainer

1. Names: `warp_kernel` with `Bilinear` and `CatmullRom`. My recommendation is to keep technical names here and friendly ones in the app.
2. Whether Onyx makes Crisp its own default. My recommendation is yes, after you compare prints or full-size exports.
