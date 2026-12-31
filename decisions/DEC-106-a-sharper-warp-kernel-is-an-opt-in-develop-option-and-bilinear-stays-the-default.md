---
# Maps to ContextCore insight.* semantic conventions.

insight:
  id: DEC-106
  type: decision
  confidence: 0.85
  audience:
    - developer
    - agent

agent:
  id: claude-opus-5-6
  session_id: null

project:
  id: PROJ-002
repo:
  id: irradiance

created_at: 2026-12-30
supersedes: null                   # additive; amends DEC-024's "no sharper kernel" reasoning, which stays the default's record
superseded_by: null
status: accepted                   # proposed at SPEC-129's design, 2026-12-30; accepted at its ship, 2026-12-31
deciders: [claude, jysf]

affected_scope:
  - src/warp.rs
  - src/develop.rs
  - tests/warp_kernel.rs
  - projects/PROJ-002-bayer-colour-develop/specs/SPEC-129-a-catmull-rom-option-for-the-lens-correction-warp.md

tags:
  - warp
  - kernel
  - resampling
  - options
  - determinism
  - stage-046
---

# DEC-106: a sharper warp kernel is an opt-in develop option, and bilinear stays the default

## Decision

1. **An option, not a replacement.** `DevelopOptions` gains `warp_kernel: WarpKernel`. The
   `#[non_exhaustive]` enum has `Bilinear`, the default, and `CatmullRom`. `Bilinear` is today's
   output bit for bit.
2. **No version bump.** `DEVELOP_VERSION` stays `"9"`: no existing (input, options) pair changes
   (`DEC-058` §5).
3. **The arithmetic is the contract.** `CatmullRom` is a separable 4x4 cubic in `f64`, with no fused
   multiply-add. The source position is clamped into the plane as for bilinear. Its floor is
   `(x0, y0)` and its fraction `(tx, ty)`. The taps are `x0 − 1 ..= x0 + 2` and `y0 − 1 ..= y0 + 2`,
   each clamped into the plane. With `t2 = t·t` and `t3 = t2·t`, the weights are:

   ```text
   w0 = 0.5 · (−t3 + 2·t2 − t)
   w1 = 0.5 · (3·t3 − 5·t2 + 2)
   w2 = 0.5 · (−3·t3 + 4·t2 + t)
   w3 = 0.5 · (t3 − t2)
   ```

   Each of the four columns is summed first, top to bottom, with the `ty` weights. The four column
   sums are then summed left to right with the `tx` weights. The result is rounded half up and
   clamped to `[0, 65535]`, as bilinear's is.
4. **Where it applies.** The final lens-correction warp of the mono develop and of the developed mix
   (`mono_mix`), at every framing, orientation, `warp_alpha` and thread count. When no warp is
   applied, the option has no effect.
5. **Where it does not.** The chromatic-aberration step (`DEC-087`) and `sensor_geometry_*` planes stay
   bilinear. So does the colour develop, which takes no options. `apply_warp_into` keeps its
   signature and output; `apply_warp_with_into` takes the kernel.
6. **Parity is per kernel.** `DEC-084`'s rule holds for each kernel: the developed mix equals the mono
   develop of the mixed plane with the same `warp_kernel`. A viewport that draws the warp itself
   matches only the kernel it implements.

## Context

`DEC-024` shipped bilinear as the pre-registered first choice. It recorded that no oracle could judge
the warp, so no measurement argued for a sharper kernel. That measurement now exists. On 18 Q2
Monochrom frames at ISO 200 to 6400, bilinear kept 0.50 to 0.51 of the finest contrast in flat areas and
Catmull-Rom kept 0.68 to 0.69 (`docs/reviews/2026-12-30-ir-review-01/probe/results/q2scan.txt`).

The maintainer asked for the sharper warp to be optional and under the user's control (2026-12-30).

### Why columns first

Catmull-Rom is separable, so either order is valid. A prototype measured both on an 8368x5584 plane.
Columns first took 516 to 526 ms on one thread and rows first 546 to 554 ms. No sample differed between the two orders on
the fixtures probed, so those fixtures cannot pin the order; it is fixed by this text. The `SPEC-129` verify found positions
where the order does change a sample, and a unit test of the sampler now pins it at four such positions.

## Alternatives Considered

- **Make Catmull-Rom the default.** Rejected. `DEC-058` §2 promises that the default is `develop_into`
  forever, and Onyx's viewport compares itself with that output.
- **Lanczos3.** Not now. It keeps more contrast (0.77 to 0.79) but makes visible halos: up to 25.8 pixels per
  million on the 18 frames, against 0.0 for Catmull-Rom. It also needs a sine, which is not
  bit-identical across platforms without a committed table. The enum is open, so it can follow.
- **A strength number.** Rejected. An app can blend the two linear results. A number here would be a
  second contract to version and test.
- **Sharpen after a bilinear warp.** Rejected. The softness varies with the sub-pixel position, so one filter would
  over-sharpen some areas and under-sharpen others.

## Consequences

- The sharper develop costs time. The prototype predicts about 1.7 times today's develop on one thread and
  about 1.5 times on eight. `SPEC-129` sets the limit at 2.0.
- It can overshoot at a hard edge: 7.4% of the step on a straight edge and 15.4% at a corner. Small details
  overshoot more: 12.5% on a two-pixel line and 26.6% on a two-by-two dot. No image can exceed 28.125% (9/32) of the
  range of the samples read. The clamp hides this only at black and white.
- It keeps more noise as well as more detail: 0.82 of white noise, against 0.67 for bilinear.
- `DEC-059` §3 still guarantees that a `FullActiveArea` source position is inside the image. The wider taps
  can still be clamped at the border, by at most one more row or column than bilinear's.
- A caller that caches pixels already keys on the options (`DEC-058` §5), so it needs no change.

## Validation

`SPEC-129`'s tests: the unchanged pins of the default, exact values and digests computed by a prototype
outside the library, an independent reference, the pre-registered overshoot and noise bounds, and equality
across threads and between the mono develop and the developed mix.

## Open questions

None. The maintainer approved the names `warp_kernel`, `Bilinear` and `CatmullRom` on 2026-12-30. An app words them for its
users, for example "Smooth" and "Crisp".

## References

- `DEC-024` (bilinear, clamp to edge), `DEC-058` (options and versions), `DEC-059` (`warp_alpha`),
  `DEC-084` and `DEC-095` (the developed mix and its warp), `DEC-087` (the per-plane step),
  `DEC-102` (threads).
- `SPEC-129`; `docs/reviews/2026-12-30-ir-review-01/report.md`.
