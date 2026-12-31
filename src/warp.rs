//! `WarpRectilinear` resampler — `SPEC-018`.
//!
//! Applies the radial (and, if ever non-zero, tangential) geometric
//! correction DNG 1.7.0.0 §6.4.1 defines, over a same-size `u16` plane in
//! [`crate::develop::develop_into`]'s representation (`DEC-018`).
//!
//! # The transform (DNG 1.7.0.0 §6.4.1, p.103-104)
//!
//! For destination pixel `(x, y)`, the polynomial gives the SOURCE pixel to
//! sample — this is already an inverse (destination→source) map, exactly
//! what a resampler needs:
//!
//! ```text
//! cx = x0 + cx_hat*(x1-x0)              cy = y0 + cy_hat*(y1-y0)
//! mx = max(|x0-cx|, |x1-cx|)             my = max(|y0-cy|, |y1-cy|)
//! m  = sqrt(mx^2 + my^2)
//! dx = (x-cx)/m                          dy = (y-cy)/m
//! r  = sqrt(dx^2 + dy^2)                 (normalized to 1.0 at the farthest
//!                                         pixel from the optical center —
//!                                         the image corner, when cx_hat =
//!                                         cy_hat = 0.5; SPIKE-001's
//!                                         "r normalizes to 1.0 at the
//!                                         corner" assumption, confirmed
//!                                         against the spec text itself)
//! f  = kr0 + kr1*r^2 + kr2*r^4 + kr3*r^6
//! x' = cx + f*(x-cx) + m*Δxt             y' = cy + f*(y-cy) + m*Δyt
//! ```
//!
//! where `(x0,y0)`/`(x1,y1)` are the top-left/bottom-right pixel coordinates
//! of the warped (destination) image — here, `(0,0)`/`(width-1,height-1)`.
//! The radial term needs only `r^2` (never `r` itself), so this
//! implementation never calls `sqrt`. With `kt0 = kt1 = 0.0` (every measured
//! Q2M frame — `## Non-Goals`), the tangential term `Δxt = Δyt = 0` and the
//! map collapses to `x' = cx + f*(x-cx)`, `y' = cy + f*(y-cy)` exactly.
//!
//! # Out-of-extent pixels — DNG 1.7.0.0 is silent; this build clamps
//!
//! §6.4.1 states the transform but never addresses a source coordinate
//! landing outside `[0, width) x [0, height)` — confirmed by a full-text
//! search of the specification for "clamp"/"outside"/"extrapolat" near the
//! `WarpRectilinear` section (the only other clamp language in the spec
//! governs `WarpRectilinear2`'s domain-restricted radius, a different,
//! DNG-1.6+ opcode this build does not implement). Every REAL Q2M
//! coefficient set measures `f(r) <= kr0 < 1` for all `r` in `[0,1]`
//! (monotonically decreasing from `kr0` at `r=0`), so `|x'-cx| = f*|x-cx| <=
//! |x-cx|`: the source coordinate for every real frame's destination pixel
//! stays inside the source extent by construction. Out-of-extent sampling
//! can only be exercised by a hand-built `WarpRect` with `f(r) > 1`
//! somewhere (`AC7`'s test). Chosen and recorded here per the spec's own
//! invitation to choose when it is silent: **clamp-to-edge** — the sampled
//! coordinate is clamped into `[0, width-1] x [0, height-1]` before
//! interpolation, so an out-of-extent pixel repeats its nearest edge pixel.
//! The rule rests on §6.4.1's silence, searched above, plus `AC7` — the
//! acceptance criterion that pre-registered it — and not on any weighing of
//! candidates. `DEC-024` records the choice in a single Consequences
//! "Neutral" line: clamp-to-edge, on simplicity and determinism grounds,
//! pinned by `AC7`'s test. It records no alternative against it; its
//! "Alternatives Considered" (Options A, B, C) is entirely kernel and oracle
//! threshold. `DEC-024` does record measured oracle scores — `AC8` is
//! **-60.169** on `L1021223.DNG` — and those measurements are what
//! established that the oracle cannot validate this stage at all, for the
//! reason the Kernel section below states.
//!
//! **Under `Framing::FullActiveArea` no visible sample is clamped**
//! (`SPEC-064`, `DEC-059` §3). There the whole active area is the output, so
//! [`crate::develop::develop_with_into`] first checks the (lerped) warp with
//! this module's private `scale_bounds` and `full_active_area_admits`: with
//! every coefficient finite, the optical centre inside the image and
//! `0 <= f <= 1` on `r^2 in [0, 1]`, each source `c + f*(x - c)` is a convex
//! combination of two points inside the image, so the clamp above never
//! decides a pixel. That is a statement about the source position. Under
//! [`WarpKernel::CatmullRom`] a position within a pixel of the edge still has
//! outer taps outside the image, and those are clamped (`DEC-106`). A
//! warp that fails the check is refused before any write. Under the standard
//! crop the clamp behaves as described above, unchanged (`DEC-059` §4).
//!
//! # Kernel — bilinear by default, Catmull-Rom on request
//!
//! [`WarpKernel`] names the two (`SPEC-129`, `DEC-106`).
//! [`WarpKernel::Bilinear`] is the default and is what every entry point
//! without a kernel argument uses. [`WarpKernel::CatmullRom`] is the cubic
//! Hermite interpolant whose tangents are central differences, applied down
//! the four columns and then across, over 4x4 samples in `f64`. Each tap is
//! clamped into the image. It keeps more fine detail and more noise, can
//! overshoot at a hard edge, and is rounded half up and clamped to
//! `[0, 65535]`. The colour develop and the lateral chromatic-aberration step
//! stay bilinear.
//!
//! ## Why bilinear came first (pre-registered rule, `SPEC-018`'s `## The
//! design decision this spec rests on`)
//!
//! Bilinear is `SPEC-018`'s pre-registered FIRST choice, and it shipped
//! because nothing measured argued for escalating past it — **not** because
//! it scored well through `SPEC-020`'s oracle. That oracle produced no score
//! to ship on: `dnglab`/`rawler` do not implement DNG `OpcodeList`
//! processing, so it cannot see this stage in either direction. `SPEC-021`
//! formally narrowed `SPEC-020`'s oracle scope to exclude warp-bearing pixels
//! (`DEC-026`, amending `DEC-005`) and retired `SPEC-018`'s `#[ignore]`d
//! `AC8`/`AC9` into a passing characterization of that blindness
//! (`tests/warp.rs`'s `warp_pixels_are_below_the_srgb_oracle_baseline`, which
//! measures the warp-bearing score below the no-warp baseline — `DEC-024`
//! Finding 2). The pre-registered escalation trigger was an oracle score
//! below the bar; no such score exists, and a sharper kernel could not have
//! moved a number the reference never computes.
//!
//! What the kernel choice actually rests on is `tests/warp.rs`'s analytic
//! pair, which needs no corpus and no reference decoder: `AC4` reproduces
//! each frame's own `f(1)`-derived corner displacement to within 1 px
//! through this kernel, and `AC10` gives that check teeth — zeroing `kr1`
//! moves the detected peak 339.5 px on `L1021223.DNG`'s coefficients,
//! against a 20 px bar (measured by running the test, not carried forward
//! from a document). `DEC-024` records why chasing a sharper kernel would have
//! been waste then; `DEC-106` records what changed, and why the sharper kernel
//! is an option and not the default. Lanczos-3 remains unimplemented.
//!
//! # Determinism (`DEC-002`)
//!
//! Single-threaded, no `rayon`, no runtime SIMD dispatch, `f64` arithmetic
//! throughout with no data-dependent branching that could vary output
//! byte-for-byte between runs on the same input (`AC12`).
//!
//! # Provenance
//!
//! The transform: DNG 1.7.0.0 §6.4.1, provenance class 1 (published
//! specification). The bilinear kernel: a standard, publicly-documented
//! image-resampling technique (not read from any RAW-decoder
//! implementation), provenance class 1. The Catmull-Rom weights: derived from
//! the cubic Hermite interpolant with central-difference tangents, class 1, no
//! implementation read. See `docs/provenance-ledger.md`.

use crate::opcode::WarpRect;
use crate::Error;

/// The resampling kernel of the lens-correction warp
/// ([`crate::develop::DevelopOptions::warp_kernel`], [`apply_warp_with_into`]):
/// how a source position between photosites becomes one sample (`SPEC-129`,
/// `DEC-106`).
///
/// Both kernels sample the same source positions, so they give the same
/// geometry; only the interpolation differs. A source position that is a whole
/// pixel returns that pixel exactly under either.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum WarpKernel {
    /// Bilinear over the nearest 2x2 samples (`DEC-024`), the default. The
    /// output never leaves the range of the samples it reads, and fine detail
    /// is softened.
    #[default]
    Bilinear,
    /// Catmull-Rom, a separable cubic over the nearest 4x4 samples: sharper
    /// than [`WarpKernel::Bilinear`], and slower. It keeps more of the finest
    /// detail and also more of the noise (about 0.82 of white noise's standard
    /// deviation, against 0.67), and it can overshoot next to hard contrast:
    /// by up to about 7.4% of the step at a straight edge, 15.4% at a corner,
    /// 12.5% on a two-pixel line and 26.6% on a two-by-two dot. For any image
    /// it stays within 28.125% (9/32) of the range of the samples it reads,
    /// above their maximum or below their minimum, before rounding. The result
    /// is clamped to `[0, 65535]`.
    CatmullRom,
}

/// Whether `warp`'s coefficients produce the identity transform: `kr0 = 1.0`,
/// `kr1 = kr2 = kr3 = kt0 = kt1 = 0.0` exactly (`AC5`). Exact float equality
/// is deliberate — this is a literal-coefficient short-circuit for a camera
/// that writes a no-op warp opcode (or a hand-built test fixture), not a
/// tolerance check; real Q2M coefficients never land here.
pub(crate) fn is_identity(warp: &WarpRect) -> bool {
    warp.kr == [1.0, 0.0, 0.0, 0.0] && warp.kt == [0.0, 0.0]
}

/// The exact minimum and maximum of `warp`'s backward radial scale
/// `f(s) = kr0 + kr1·s + kr2·s² + kr3·s³` over `s = r²` in `[0, 1]`
/// (`SPEC-064`, `DEC-059` §3) — the quantity [`source_coord`] multiplies
/// `(x − c)` by.
///
/// Closed form, no sampling and no tolerance: the extrema of a cubic on a
/// closed interval lie at `s = 0`, `s = 1`, or a real root of
/// `f'(s) = kr1 + 2·kr2·s + 3·kr3·s²` strictly inside `(0, 1)`. A linear
/// derivative (`kr3 = 0`) and a constant one (`kr2 = kr3 = 0`) are handled
/// without dividing by zero.
///
/// A NaN coefficient yields a NaN bound (the comparisons below propagate it
/// instead of letting `f64::min` drop it), which
/// [`full_active_area_admits`] refuses.
pub(crate) fn scale_bounds(warp: &WarpRect) -> (f64, f64) {
    let [kr0, kr1, kr2, kr3] = warp.kr;
    let f = |s: f64| kr0 + s * (kr1 + s * (kr2 + s * kr3));

    // f'(s) = a + b·s + c·s², divided through by the largest of |kr1|,
    // |kr2|, |kr3| (which leaves its roots unchanged). Without that, finite
    // but huge coefficients overflow `b·b − 4·a·c` to infinity or NaN, the
    // roots are lost, and an interior peak far above 1 passes (SPEC-064
    // verify). Scaled, |a|, |b|, |c| <= 3, so the discriminant is at most 45.
    // A non-finite scale (an infinite or all-NaN tail) finds no roots; the
    // finiteness clause of `full_active_area_admits` refuses that warp.
    let scale = kr1.abs().max(kr2.abs()).max(kr3.abs());
    let (a, b, c) = if scale > 0.0 && scale.is_finite() {
        (kr1 / scale, 2.0 * (kr2 / scale), 3.0 * (kr3 / scale))
    } else {
        (0.0, 0.0, 0.0)
    };
    let mut roots = [f64::NAN; 2];
    if c != 0.0 {
        let disc = b * b - 4.0 * a * c;
        if disc >= 0.0 {
            // The cancellation-free form: q = -(b + sign(b)·√disc) / 2, then
            // the roots are q / c and a / q.
            let sq = disc.sqrt();
            let q = -0.5 * (b + sq.copysign(b));
            roots[0] = q / c;
            roots[1] = if q != 0.0 { a / q } else { q / c };
        }
    } else if b != 0.0 {
        roots[0] = -a / b;
    }

    let mut min = f(0.0);
    let mut max = min;
    let mut include = |v: f64| {
        if v.is_nan() || min.is_nan() {
            min = f64::NAN;
            max = f64::NAN;
        } else {
            min = min.min(v);
            max = max.max(v);
        }
    };
    include(f(1.0));
    for s in roots {
        // A NaN root (none found) fails both comparisons and is skipped; a
        // NaN coefficient has already made f(1) NaN above.
        if s > 0.0 && s < 1.0 {
            include(f(s));
        }
    }
    (min, max)
}

/// Whether every coefficient and the optical centre of `warp` is finite.
fn is_finite(warp: &WarpRect) -> bool {
    warp.kr.iter().chain(warp.kt.iter()).all(|v| v.is_finite())
        && warp.cx.is_finite()
        && warp.cy.is_finite()
}

/// `DEC-059` §3: whether `warp` (already lerped) can be applied over the
/// whole active area with no sample clamped. True exactly when every
/// coefficient and the optical centre are finite, `0 ≤ cx, cy ≤ 1`, and
/// `bounds` (from [`scale_bounds`]) lie within `[0, 1]`.
///
/// Sufficient, not necessary: `r` is normalised to 1 at the pixel farthest
/// from the centre, and with `0 ≤ f ≤ 1` the source `c + f·(x − c)` is a
/// convex combination of `x` and `c`, both inside the image.
///
/// Every comparison is written so a NaN refuses.
pub(crate) fn full_active_area_admits(warp: &WarpRect, bounds: (f64, f64)) -> bool {
    let finite = is_finite(warp);
    let centre_inside = (0.0..=1.0).contains(&warp.cx) && (0.0..=1.0).contains(&warp.cy);
    let (min, max) = bounds;
    finite && centre_inside && min >= 0.0 && max <= 1.0
}

/// Bilinear-sample `src` (a `width x height` plane) at floating-point
/// coordinate `(x, y)`, clamping out-of-extent coordinates to the nearest
/// edge pixel (module docs, "Out-of-extent pixels").
///
/// Rounds to nearest at the `u16` boundary (`DEC-018`'s convention,
/// `(x + 0.5).floor()`), clamped to `[0, 65535]` — bilinear interpolation of
/// in-range `u16` samples cannot overshoot that range, but the clamp keeps
/// this function total rather than trusting the arithmetic.
///
/// The per-pixel reference since `SPEC-112`: [`apply_warp_into`] reads its four
/// taps by row offset through [`RadialMap::sample`] (`DEC-095` item 1).
#[cfg(test)]
fn bilinear_sample(src: &[u16], width: u32, height: u32, x: f64, y: f64) -> u16 {
    bilinear_sample_with(width, height, x, y, |xi, yi| {
        let index = u64::from(yi)
            .checked_mul(u64::from(width))
            .and_then(|v| v.checked_add(u64::from(xi)))
            .and_then(|v| usize::try_from(v).ok());
        index.and_then(|i| src.get(i).copied()).unwrap_or(0)
    })
}

/// The bilinear kernel (`DEC-024`; the tests' `bilinear_sample` is this over a
/// slice) over a `width x height` plane whose sample at `(xi, yi)` (both
/// already clamped into the plane) is `at(xi, yi)`:
/// the one arithmetic both the warp and the sensor-geometry CA step
/// (`SPEC-099`, `DEC-087` item 3) use, so neither can drift from the other.
///
/// It is its two halves in order (`SPEC-110`): [`bilinear_taps`] (the clamp,
/// the floors, the taps and the weights), the four reads, then
/// [`bilinear_blend`] (the three lerps and the rounding). The CA step calls the
/// halves itself with its ring reads between them.
fn bilinear_sample_with(
    width: u32,
    height: u32,
    x: f64,
    y: f64,
    at: impl Fn(u32, u32) -> u16,
) -> u16 {
    let taps = bilinear_taps(width, height, x, y);
    let v00 = at(taps.x0, taps.y0);
    let v10 = at(taps.x1, taps.y0);
    let v01 = at(taps.x0, taps.y1);
    let v11 = at(taps.x1, taps.y1);
    bilinear_blend(v00, v10, v01, v11, taps.tx, taps.ty)
}

/// The four taps of [`bilinear_sample_with`]'s kernel and their weights: the
/// columns `x0`, `x1` and rows `y0`, `y1` (clamped into the plane) and the
/// fractions `tx`, `ty`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BilinearTaps {
    pub(crate) x0: u32,
    pub(crate) x1: u32,
    pub(crate) y0: u32,
    pub(crate) y1: u32,
    pub(crate) tx: f64,
    pub(crate) ty: f64,
}

/// The coordinate half of [`bilinear_sample_with`] (`SPEC-110`): `(x, y)`
/// clamped into the `width x height` plane, its floors, the next tap clamped
/// to the far edge, and the fractions, by the kernel's own statements.
#[inline(always)]
pub(crate) fn bilinear_taps(width: u32, height: u32, x: f64, y: f64) -> BilinearTaps {
    let max_x = f64::from(width.saturating_sub(1));
    let max_y = f64::from(height.saturating_sub(1));
    let x = x.clamp(0.0, max_x);
    let y = y.clamp(0.0, max_y);

    let x0 = x.floor();
    let y0 = y.floor();
    let x1 = (x0 + 1.0).min(max_x);
    let y1 = (y0 + 1.0).min(max_y);
    let tx = x - x0;
    let ty = y - y0;

    // Each tap is clamped into [0, width-1] or [0, height-1] above; the casts
    // cannot overflow.
    BilinearTaps {
        x0: x0 as u32,
        x1: x1 as u32,
        y0: y0 as u32,
        y1: y1 as u32,
        tx,
        ty,
    }
}

/// The three lerps of [`bilinear_blend`], before the rounding: the unrounded
/// value at the taps' weights.
#[inline(always)]
fn bilinear_lerp(v00: u16, v10: u16, v01: u16, v11: u16, tx: f64, ty: f64) -> f64 {
    let v00 = f64::from(v00);
    let v10 = f64::from(v10);
    let v01 = f64::from(v01);
    let v11 = f64::from(v11);
    let v0 = v00 * (1.0 - tx) + v10 * tx;
    let v1 = v01 * (1.0 - tx) + v11 * tx;
    v0 * (1.0 - ty) + v1 * ty
}

/// The arithmetic half of [`bilinear_sample_with`] (`SPEC-110`): the samples
/// at the taps `(x0, y0)`, `(x1, y0)`, `(x0, y1)`, `(x1, y1)` lerped by `tx`
/// then `ty`, rounded half up and clamped to `[0, 65535]`.
#[inline(always)]
pub(crate) fn bilinear_blend(v00: u16, v10: u16, v01: u16, v11: u16, tx: f64, ty: f64) -> u16 {
    bilinear_round(bilinear_lerp(v00, v10, v01, v11, tx, ty))
}

/// [`bilinear_blend`]'s rounding: half up, clamped to `[0, 65535]`.
#[inline(always)]
fn bilinear_round(v: f64) -> u16 {
    let rounded = (v + 0.5).floor().clamp(0.0, f64::from(u16::MAX));
    // `rounded` is finite and inside `[0, 65535]` by the clamp above.
    rounded as u16
}

/// The Catmull-Rom weights of the taps at `-1, 0, 1, 2` for the fraction `t`
/// (`DEC-106` item 3, in exactly this form): the cubic Hermite interpolant
/// whose tangents are the central differences `(p[i+1] - p[i-1]) / 2`.
#[inline(always)]
fn catmull_rom_weights(t: f64) -> [f64; 4] {
    let t2 = t * t;
    let t3 = t2 * t;
    [
        0.5 * (-t3 + 2.0 * t2 - t),
        0.5 * (3.0 * t3 - 5.0 * t2 + 2.0),
        0.5 * (-3.0 * t3 + 4.0 * t2 + t),
        0.5 * (t3 - t2),
    ]
}

/// `w · v`, summed first to last with no fused multiply-add (`DEC-106` item 3).
#[inline(always)]
fn weighted_sum([w0, w1, w2, w3]: [f64; 4], [v0, v1, v2, v3]: [f64; 4]) -> f64 {
    w0 * v0 + w1 * v1 + w2 * v2 + w3 * v3
}

/// Catmull-Rom-sample `src` (a `width × height` plane at row stride `stride`)
/// at `(x, y)` (`SPEC-129`, `DEC-106` item 3): the position clamped into the
/// plane, the four columns of the 4x4 taps summed top to bottom, the four sums
/// left to right, then [`bilinear_round`]. Each tap is clamped into
/// `width × height`, never into the wider plane `stride` walks, so with `src`
/// of at least `(height − 1)·stride + width` samples the `0` fallback never
/// fires.
#[inline(always)]
fn catmull_rom_sample(
    src: &[u16],
    (width, height): (u32, u32),
    stride: usize,
    x: f64,
    y: f64,
) -> u16 {
    let last_x = width.saturating_sub(1);
    let last_y = height.saturating_sub(1);
    let x = x.clamp(0.0, f64::from(last_x));
    let y = y.clamp(0.0, f64::from(last_y));
    let x0 = x.floor();
    let y0 = y.floor();
    let across = catmull_rom_weights(x - x0);
    let down = catmull_rom_weights(y - y0);
    // Inside `[0, last]` by the clamp, so the casts are exact (a NaN is 0).
    let (x0, y0) = (x0 as u32, y0 as u32);

    let to_usize = |v: u32| usize::try_from(v).unwrap_or(usize::MAX);
    // The interior: no tap is clamped, so each row is four samples in a line.
    // The same operations on the same operands as the clamped path below.
    if x0 >= 1 && y0 >= 1 && last_x.saturating_sub(x0) >= 2 && last_y.saturating_sub(y0) >= 2 {
        let r0 = to_usize(y0.saturating_sub(1))
            .wrapping_mul(stride)
            .wrapping_add(to_usize(x0.saturating_sub(1)));
        let r1 = r0.wrapping_add(stride);
        let r2 = r1.wrapping_add(stride);
        let r3 = r2.wrapping_add(stride);
        let line = |r: usize| {
            src.get(r..r.wrapping_add(4))
                .and_then(|s| <&[u16; 4]>::try_from(s).ok())
        };
        if let (Some(v0), Some(v1), Some(v2), Some(v3)) = (line(r0), line(r1), line(r2), line(r3)) {
            let mut columns = [0.0f64; 4];
            for ((((column, &a), &b), &c), &d) in columns.iter_mut().zip(v0).zip(v1).zip(v2).zip(v3)
            {
                *column = weighted_sum(down, [a, b, c, d].map(f64::from));
            }
            return bilinear_round(weighted_sum(across, columns));
        }
    }

    let taps = |i: u32, last: u32| {
        [
            i.saturating_sub(1),
            i,
            i.saturating_add(1).min(last),
            i.saturating_add(2).min(last),
        ]
        .map(to_usize)
    };
    let rows = taps(y0, last_y).map(|r| r.wrapping_mul(stride));
    let columns = taps(x0, last_x).map(|c| {
        let at = |r: usize| f64::from(src.get(r.wrapping_add(c)).copied().unwrap_or(0));
        weighted_sum(down, rows.map(at))
    });
    bilinear_round(weighted_sum(across, columns))
}

/// Inverse-map destination pixel `(x, y)` to its source coordinate, per DNG
/// 1.7.0.0 §6.4.1 (module docs). Never calls `sqrt` — the radial polynomial
/// is expressed in `r^2` throughout.
///
/// # Errors
///
/// [`Error::UnsupportedWarpTangentialTerms`] if `warp.kt != [0.0, 0.0]`
/// (`## Non-Goals`: the pure-radial path is what this build implements).
fn source_coord(
    warp: &WarpRect,
    width: u32,
    height: u32,
    x: u32,
    y: u32,
) -> Result<(f64, f64), Error> {
    if warp.kt != [0.0, 0.0] {
        return Err(Error::UnsupportedWarpTangentialTerms {
            kt0: warp.kt[0],
            kt1: warp.kt[1],
        });
    }

    let x0 = 0.0;
    let y0 = 0.0;
    let x1 = f64::from(width.saturating_sub(1));
    let y1 = f64::from(height.saturating_sub(1));
    let cx = x0 + warp.cx * (x1 - x0);
    let cy = y0 + warp.cy * (y1 - y0);
    let mx = (x0 - cx).abs().max((x1 - cx).abs());
    let my = (y0 - cy).abs().max((y1 - cy).abs());
    let m = mx.hypot(my);

    let fx = f64::from(x);
    let fy = f64::from(y);
    if m == 0.0 {
        // Degenerate 1x1 (or otherwise zero-extent) plane: every pixel IS
        // the optical center, so the identity source coordinate is the only
        // sensible answer and avoids a 0/0 division.
        return Ok((fx, fy));
    }
    let dx = (fx - cx) / m;
    let dy = (fy - cy) / m;
    let r2 = dx * dx + dy * dy;
    let [kr0, kr1, kr2, kr3] = warp.kr;
    let f = kr0 + kr1 * r2 + kr2 * r2 * r2 + kr3 * r2 * r2 * r2;

    // kt0 = kt1 = 0.0 (checked above), so the tangential term is exactly
    // zero and x' = cx + f*(x-cx), y' = cy + f*(y-cy).
    let xp = cx + f * (fx - cx);
    let yp = cy + f * (fy - cy);
    Ok((xp, yp))
}

/// Apply `warp` to `src` with the [`WarpKernel::Bilinear`] kernel: exactly
/// [`apply_warp_with_into`] with that kernel, whose docs state the contract
/// and the errors.
///
/// # Errors
///
/// Those of [`apply_warp_with_into`].
pub fn apply_warp_into(
    warp: &WarpRect,
    width: u32,
    height: u32,
    src: &[u16],
    dst: &mut [u16],
) -> Result<(), Error> {
    apply_warp_with_into(warp, WarpKernel::Bilinear, width, height, src, dst)
}

/// Apply `warp` to `src` (`width x height`) with `kernel`, writing the resampled image
/// into `dst` — same shape as `src` (DNG 1.7.0.0 §6.4.1: the warp maps the
/// input extent to itself, `AC6`).
///
/// A no-op (`is_identity`) copies `src` into `dst` unchanged, bit-for-bit
/// (`AC5`) — no coordinate arithmetic, no rounding, so there is no floating-
/// point path that could disagree with an exact copy, and `kernel` has no
/// effect.
///
/// Under [`WarpKernel::CatmullRom`] the output can go past the samples it is
/// made from at a hard edge (see the kernel's docs); it is clamped to
/// `[0, 65535]`. Every `kernel` value is valid, so none is refused.
///
/// # Required processing — the caller validates
///
/// This is the **applier** of `OpcodeList3`'s `WarpRectilinear`, not a develop
/// entry: it takes no [`crate::ifd::Sensor`], so it cannot see the file's other
/// opcodes or whether a list was unreadable (`SPEC-056`, `DEC-053`). A caller
/// composing its own pipeline from this function owns that question and should
/// ask it first with [`crate::opcode::check_required_processing`]
/// (`DevelopPath::Mono` if it also applies `OpcodeList1`'s
/// `FixBadPixelsConstant`, as [`crate::develop::develop_into`] does).
///
/// # Errors
///
/// - [`Error::WarpSourceWrongLength`] / [`Error::WarpDestWrongLength`] if
///   `src`/`dst` do not hold exactly `width * height` samples.
/// - [`Error::NonFiniteWarpCoefficients`] if any coefficient or the optical
///   centre is NaN or infinite (checked before the identity shortcut).
/// - [`Error::UnsupportedWarpTangentialTerms`] if `warp.kt != [0.0, 0.0]`.
pub fn apply_warp_with_into(
    warp: &WarpRect,
    kernel: WarpKernel,
    width: u32,
    height: u32,
    src: &[u16],
    dst: &mut [u16],
) -> Result<(), Error> {
    let expected =
        u64::from(width)
            .checked_mul(u64::from(height))
            .ok_or(Error::WarpSourceWrongLength {
                expected: u64::MAX,
                actual: src.len(),
            })?;
    let expected_len = usize::try_from(expected).map_err(|_| Error::WarpSourceWrongLength {
        expected,
        actual: src.len(),
    })?;
    if src.len() != expected_len {
        return Err(Error::WarpSourceWrongLength {
            expected,
            actual: src.len(),
        });
    }
    if dst.len() != expected_len {
        return Err(Error::WarpDestWrongLength {
            expected,
            actual: dst.len(),
        });
    }

    if !is_finite(warp) {
        return Err(Error::NonFiniteWarpCoefficients);
    }

    let map = match radial_plan(warp, width, height)? {
        RadialPlan::Identity => {
            dst.copy_from_slice(src);
            return Ok(());
        }
        RadialPlan::Empty => return Ok(()),
        RadialPlan::Map(map) => map,
    };

    // `width > 0` here (`RadialPlan::Empty` covers an empty plane), and
    // `dst.len() == width·height`, so the rows tile `dst` exactly.
    let row_len = usize::try_from(width).unwrap_or(usize::MAX);
    // The kernel is chosen here, outside the pixel loop (`DEC-106`).
    match kernel {
        WarpKernel::Bilinear => {
            warp_rows(&map, dst, row_len, |row, x| map.sample(src, row, x));
        }
        WarpKernel::CatmullRom => {
            warp_rows(&map, dst, row_len, |row, x| {
                map.sample_catmull_rom(src, row, x)
            });
        }
    }

    Ok(())
}

/// [`apply_warp_with_into`]'s pixel loop, one instance per kernel: `sample` of
/// every pixel of the map's plane into `dst`, rows of `row_len` samples.
#[inline(always)]
fn warp_rows(
    map: &RadialMap,
    dst: &mut [u16],
    row_len: usize,
    sample: impl Fn(RadialRow, u32) -> u16,
) {
    for (y, out_row) in (0..map.height).zip(dst.chunks_exact_mut(row_len)) {
        let row = map.row(y);
        for (x, slot) in (0..map.width).zip(out_row.iter_mut()) {
            *slot = sample(row, x);
        }
    }
}

/// What [`apply_warp_with_into`] does with a warp over a `width × height` plane once
/// the buffer lengths are checked (`SPEC-112`, `DEC-095` item 1).
pub(crate) enum RadialPlan {
    /// [`is_identity`]: an exact copy, no arithmetic.
    Identity,
    /// The plane has no pixel: nothing to write, whatever the tangential
    /// terms (the per-pixel loop that refused them never ran).
    Empty,
    /// Every pixel through the hoisted map.
    Map(RadialMap),
}

impl RadialPlan {
    /// The same plan sampling with `kernel` (`SPEC-129`, `DEC-106` item 4). An
    /// identity or empty plan resamples nothing, so it has no kernel.
    pub(crate) fn with_kernel(self, kernel: WarpKernel) -> RadialPlan {
        match self {
            RadialPlan::Map(map) => RadialPlan::Map(RadialMap { kernel, ..map }),
            other => other,
        }
    }
}

/// [`apply_warp_into`]'s checks after the lengths, in its order: the finite
/// check ([`Error::NonFiniteWarpCoefficients`]), the identity shortcut, then
/// the tangential refusal ([`Error::UnsupportedWarpTangentialTerms`]) only
/// for a plane with at least one pixel, where [`source_coord`] used to refuse
/// at the first pixel. The developed mix's framed warp (`DEC-095` item 2)
/// asks the same question over the `ActiveArea`.
pub(crate) fn radial_plan(warp: &WarpRect, width: u32, height: u32) -> Result<RadialPlan, Error> {
    if !is_finite(warp) {
        return Err(Error::NonFiniteWarpCoefficients);
    }
    if is_identity(warp) {
        return Ok(RadialPlan::Identity);
    }
    if width == 0 || height == 0 {
        return Ok(RadialPlan::Empty);
    }
    if warp.kt != [0.0, 0.0] {
        return Err(Error::UnsupportedWarpTangentialTerms {
            kt0: warp.kt[0],
            kt1: warp.kt[1],
        });
    }
    Ok(RadialPlan::Map(RadialMap::new(warp, width, height)))
}

/// [`source_coord`] with its plane constants hoisted (`SPEC-112`, `DEC-095`
/// item 1): `cx`, `cy` and `m = hypot(mx, my)` once per plane by
/// [`source_coord`]'s own statements, `fy − cy` and `dy·dy` once per row
/// ([`RadialMap::row`]), and per pixel the rest in [`source_coord`]'s order
/// ([`RadialMap::source`]). The same operations on the same operands, so the
/// same bits; the tangential terms are the caller's check ([`radial_plan`]).
pub(crate) struct RadialMap {
    cx: f64,
    cy: f64,
    m: f64,
    kr: [f64; 4],
    width: u32,
    height: u32,
    /// The source's row stride: `width` from [`RadialMap::new`], or a wider
    /// plane's width from [`RadialMap::with_stride`] (`SPEC-120`, `DEC-101`
    /// item 2).
    stride: usize,
    /// The kernel the framed warp samples with: [`WarpKernel::Bilinear`] from
    /// [`RadialMap::new`], or [`RadialPlan::with_kernel`]'s (`SPEC-129`).
    kernel: WarpKernel,
}

/// [`RadialMap`]'s per-row geometry: `fy`, `fy − cy` and `dy·dy`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RadialRow {
    fy: f64,
    fyc: f64,
    dyy: f64,
}

impl RadialMap {
    /// The plane constants of a `width × height` plane, by [`source_coord`]'s
    /// statements.
    pub(crate) fn new(warp: &WarpRect, width: u32, height: u32) -> RadialMap {
        let x0 = 0.0;
        let y0 = 0.0;
        let x1 = f64::from(width.saturating_sub(1));
        let y1 = f64::from(height.saturating_sub(1));
        let cx = x0 + warp.cx * (x1 - x0);
        let cy = y0 + warp.cy * (y1 - y0);
        let mx = (x0 - cx).abs().max((x1 - cx).abs());
        let my = (y0 - cy).abs().max((y1 - cy).abs());
        let m = mx.hypot(my);
        RadialMap {
            cx,
            cy,
            m,
            kr: warp.kr,
            width,
            height,
            stride: usize::try_from(width).unwrap_or(usize::MAX),
            kernel: WarpKernel::Bilinear,
        }
    }

    /// The kernel this map was planned with. It is read once, outside a pixel
    /// loop, to pick the sampler; no sampler reads it.
    pub(crate) fn kernel(&self) -> WarpKernel {
        self.kernel
    }

    /// The same map reading its source at row stride `stride` (`SPEC-120`,
    /// `DEC-101` item 2): row `y` of the `width × height` plane starts at
    /// `src[y·stride ..]`, so [`RadialMap::sample`] can read a window of a
    /// wider plane in place. The taps are still clamped into
    /// `width × height`, so no sample outside the window is read. The
    /// geometry, and so every value, is unchanged.
    pub(crate) fn with_stride(self, stride: usize) -> RadialMap {
        RadialMap { stride, ..self }
    }

    /// Row `y`'s geometry: `fy − cy` and `dy·dy` with `dy = (fy − cy)/m`.
    /// With `m = 0` the row is never read but `fy`.
    #[inline(always)]
    pub(crate) fn row(&self, y: u32) -> RadialRow {
        let fy = f64::from(y);
        let fyc = fy - self.cy;
        let dy = fyc / self.m;
        RadialRow {
            fy,
            fyc,
            dyy: dy * dy,
        }
    }

    /// [`source_coord`] of pixel `(x, y)` for `row = self.row(y)`: `(fx, fy)`
    /// when `m = 0`; else `fx − cx` (computed once, where [`source_coord`]
    /// computes it twice to the same bits), `dx`, `r2 = dx·dx + dy·dy`, `f`
    /// as written there, and `(cx + f·(fx − cx), cy + f·(fy − cy))`.
    #[inline(always)]
    pub(crate) fn source(&self, row: RadialRow, x: u32) -> (f64, f64) {
        let fx = f64::from(x);
        if self.m == 0.0 {
            return (fx, row.fy);
        }
        let fxc = fx - self.cx;
        let dx = fxc / self.m;
        let r2 = dx * dx + row.dyy;
        let [kr0, kr1, kr2, kr3] = self.kr;
        let f = kr0 + kr1 * r2 + kr2 * r2 * r2 + kr3 * r2 * r2 * r2;
        (self.cx + f * fxc, self.cy + f * row.fyc)
    }

    /// [`bilinear_sample_with`]'s kernel over `src` (the `width × height` plane, row-major at
    /// the map's stride) at [`RadialMap::source`]: [`bilinear_taps`], the
    /// four reads by row offset (each tap is clamped into the plane, so with
    /// `src` of at least `(height − 1)·stride + width` samples the `0`
    /// fallback never fires), then [`bilinear_blend`].
    #[inline(always)]
    pub(crate) fn sample(&self, src: &[u16], row: RadialRow, x: u32) -> u16 {
        let (sx, sy) = self.source(row, x);
        let taps = bilinear_taps(self.width, self.height, sx, sy);
        let to_usize = |v: u32| usize::try_from(v).unwrap_or(usize::MAX);
        let r0 = to_usize(taps.y0).wrapping_mul(self.stride);
        let r1 = to_usize(taps.y1).wrapping_mul(self.stride);
        let (x0, x1) = (to_usize(taps.x0), to_usize(taps.x1));
        let at = |r: usize, c: usize| src.get(r.wrapping_add(c)).copied().unwrap_or(0);
        let v00 = at(r0, x0);
        let v10 = at(r0, x1);
        let v01 = at(r1, x0);
        let v11 = at(r1, x1);
        bilinear_blend(v00, v10, v01, v11, taps.tx, taps.ty)
    }

    /// [`RadialMap::sample`] with the Catmull-Rom kernel (`SPEC-129`,
    /// `DEC-106`): [`catmull_rom_sample`] over the same plane, stride and
    /// extent, at the same [`RadialMap::source`].
    #[inline(always)]
    pub(crate) fn sample_catmull_rom(&self, src: &[u16], row: RadialRow, x: u32) -> u16 {
        let (sx, sy) = self.source(row, x);
        catmull_rom_sample(src, (self.width, self.height), self.stride, sx, sy)
    }

    /// The warped colour develop's three-plane sample (`SPEC-114`, `DEC-095`
    /// item 1 as amended; `DEC-088` item 2's arithmetic): for
    /// `row = self.row(y)`, [`RadialMap::source`] once, then
    /// [`bilinear_sample_with`] per plane `c = 0, 1, 2` with
    /// `at(xi, yi, c)` reading plane `c`, the order `warp_sample3` (its test
    /// oracle) evaluates, so each value equals [`apply_warp_into`] on that
    /// plane bit for bit. The caller handles the identity (which
    /// [`apply_warp_into`] copies).
    #[inline(always)]
    pub(crate) fn sample3(
        &self,
        row: RadialRow,
        x: u32,
        at: impl Fn(u32, u32, usize) -> u16,
    ) -> [u16; 3] {
        let (sx, sy) = self.source(row, x);
        [0usize, 1, 2]
            .map(|c| bilinear_sample_with(self.width, self.height, sx, sy, |xi, yi| at(xi, yi, c)))
    }
}

/// The rows of a `width × height` plane that [`RadialMap::sample3`] can read for
/// destination row `y` over the columns `cols.0..=cols.1` (`SPEC-109`,
/// `DEC-093` item 1): the lowest and highest of `floor(sy)` and
/// `min(floor(sy) + 1, height − 1)` over those columns, widened by one row
/// each side and clamped into the plane, inclusive.
///
/// For a fixed row, `sy(x) = cy + f(u)·(y − cy)` with `u = r²`; `u` is
/// monotone in `x` on each side of `cx`, and `f` is a cubic in `u` whose
/// slope `f'(u) = kr1 + 2·kr2·u + 3·kr3·u²` vanishes at most twice. So `sy`
/// is monotone in `x` between the crop's ends, `cx` and the columns where
/// `f'(u) = 0`, and its extremes over the integer columns are among
/// [`source_coord`] at the integer columns next to those breakpoints (one more
/// each side, for the rounding of the breakpoint itself); the one-row widening
/// covers a floating-point wobble across a whole row.
///
/// The whole plane `(0, height − 1)` when the argument does not hold: a
/// non-finite or tangential coefficient, a non-finite breakpoint, or a
/// non-finite `sy` at any candidate (a hostile `W`; a read outside a band's
/// rows would then be a counted miss, never a wrong index).
pub(crate) fn read_row_bounds(
    warp: &WarpRect,
    width: u32,
    height: u32,
    cols: (u32, u32),
    y: u32,
) -> (u32, u32) {
    let last = height.saturating_sub(1);
    let whole = (0, last);
    let (first_col, last_col) = cols;
    if width == 0 || height == 0 || first_col > last_col || last_col >= width {
        return whole;
    }
    if !is_finite(warp) || warp.kt != [0.0, 0.0] {
        return whole;
    }
    // At most 2 ends + 4 about `cx` + 2 roots × 2 sides × 4 = 22 columns.
    let mut candidates = [0u32; 24];
    let mut count = 0usize;
    let mut push = |v: f64| -> bool {
        if !v.is_finite() {
            return false;
        }
        let clamped = v.clamp(f64::from(first_col), f64::from(last_col));
        // `clamped` is finite and inside `first_col..=last_col`, a `u32` range.
        let column = clamped as u32;
        if let Some(slot) = candidates.get_mut(count) {
            *slot = column;
            count = count.saturating_add(1);
        }
        true
    };
    let around = |v: f64| [v.floor() - 1.0, v.floor(), v.ceil(), v.ceil() + 1.0];

    // `source_coord`'s geometry, in its own operation order.
    let x1 = f64::from(width.saturating_sub(1));
    let y1 = f64::from(height.saturating_sub(1));
    let cx = warp.cx * x1;
    let cy = warp.cy * y1;
    let mx = cx.abs().max((x1 - cx).abs());
    let my = cy.abs().max((y1 - cy).abs());
    let m = mx.hypot(my);

    push(f64::from(first_col));
    push(f64::from(last_col));
    for v in around(cx) {
        if !push(v) {
            return whole;
        }
    }
    if m > 0.0 {
        let dy = (f64::from(y) - cy) / m;
        let dy2 = dy * dy;
        let [_, kr1, kr2, kr3] = warp.kr;
        // The roots of `f'(u)`: two for a cubic `f` with a real pair, one for
        // a quadratic, none for a linear or constant `f`.
        let mut roots = [f64::NAN; 2];
        if kr3 != 0.0 {
            // `f'(u) = a·u² + b·u + c`. The stable form of the quadratic
            // formula (`q = −(b + sign(b)·√disc) / 2`, roots `q / a` and
            // `c / q`): the textbook `(−b ± √disc) / 2a` cancels when `a` is
            // tiny beside `b` (a `kr3` of `1e-16` next to `kr2 = 1` puts the
            // root `u = 1/4` at `0`), dropping a breakpoint the bound needs
            // (`SPEC-109` verify).
            let (a, b, c) = (3.0 * kr3, 2.0 * kr2, kr1);
            let disc = b * b - 4.0 * a * c;
            if !disc.is_finite() {
                return whole;
            }
            if disc >= 0.0 {
                let q = -0.5 * (b + disc.sqrt().copysign(b));
                roots = if q == 0.0 {
                    // `b = 0` and `disc = 0`, so `c = 0`: a double root at 0.
                    [0.0, 0.0]
                } else {
                    [q / a, c / q]
                };
            }
        } else if kr2 != 0.0 {
            roots[0] = -kr1 / (2.0 * kr2);
        }
        for u in roots {
            if u.is_nan() {
                continue;
            }
            let d = u - dy2;
            if !d.is_finite() {
                return whole;
            }
            if d > 0.0 {
                let dx = d.sqrt() * m;
                for side in [cx - dx, cx + dx] {
                    for v in around(side) {
                        if !push(v) {
                            return whole;
                        }
                    }
                }
            }
        }
    }

    let (mut min_sy, mut max_sy) = (f64::INFINITY, f64::NEG_INFINITY);
    for &x in candidates.get(..count).unwrap_or(&[]) {
        let Ok((_, sy)) = source_coord(warp, width, height, x, y) else {
            return whole;
        };
        if !sy.is_finite() {
            return whole;
        }
        min_sy = min_sy.min(sy);
        max_sy = max_sy.max(sy);
    }
    if !(min_sy.is_finite() && max_sy.is_finite()) {
        return whole;
    }
    // `bilinear_sample_with`'s rows: the clamped `floor(sy)`, and the next
    // row capped at the last.
    let row = |sy: f64| -> u32 {
        // Clamped into `[0, height − 1]`, so the cast cannot overflow.
        sy.clamp(0.0, y1).floor() as u32
    };
    let low = row(min_sy);
    let high = core::cmp::min(row(max_sy).saturating_add(1), last);
    (
        low.saturating_sub(1),
        core::cmp::min(high.saturating_add(1), last),
    )
}

/// The value `apply_warp_into(warp, width, height, plane_c, ..)` wrote at
/// `(x, y)` before `SPEC-112`, for each of three planes at once (`SPEC-100`,
/// `DEC-088` item 2): `at(xi, yi, c)` reads plane `c` at `(xi, yi)`;
/// [`source_coord`] once, then [`bilinear_sample`]'s kernel per plane. The
/// warped colour develop sampled through it at every output pixel until
/// `SPEC-114` hoisted its geometry into [`RadialMap::sample3`]; it stays as
/// that sample's per-pixel oracle.
///
/// # Errors
///
/// [`Error::UnsupportedWarpTangentialTerms`] if `warp.kt != [0.0, 0.0]`.
#[cfg(test)]
pub(crate) fn warp_sample3(
    warp: &WarpRect,
    width: u32,
    height: u32,
    x: u32,
    y: u32,
    at: impl Fn(u32, u32, usize) -> u16,
) -> Result<[u16; 3], Error> {
    let (sx, sy) = source_coord(warp, width, height, x, y)?;
    Ok([0usize, 1, 2].map(|c| bilinear_sample_with(width, height, sx, sy, |xi, yi| at(xi, yi, c))))
}

// ─────────────────────────────────────────────────────────────────────────────
// SPEC-099, DEC-087 item 3: red and blue resampled to green's geometry
// ─────────────────────────────────────────────────────────────────────────────

/// `T`, the number of intervals of the CA ratio table (`DEC-087` item 3).
const CA_TABLE_INTERVALS: usize = 4096;

/// `T` as `f64`.
const CA_TABLE_INTERVALS_F64: f64 = 4096.0;

/// `T + 1`, the nodes (and table entries) `j = 0..=T`.
pub(crate) const CA_TABLE_LEN: usize = CA_TABLE_INTERVALS + 1;

/// `f(k, s) = k0 + k1·s + k2·s·s + k3·s·s·s`, in exactly this operation order
/// (`DEC-087` item 3; not [`scale_bounds`]' Horner form).
fn radial_scale(k: &[f64; 4], s: f64) -> f64 {
    let [k0, k1, k2, k3] = *k;
    k0 + k1 * s + k2 * s * s + k3 * s * s * s
}

/// The fold check's minimum (`DEC-087` item 3): green's radial map
/// `ρ = r·f_g(r²)` is strictly increasing on `r ∈ [0, 1]` exactly when
/// `q(s) = kr0 + 3·kr1·s + 5·kr2·s² + 7·kr3·s³ > 0` on `s ∈ [0, 1]`, and this is
/// `q`'s minimum there: [`scale_bounds`] (closed form, `DEC-059` §3) of the
/// coefficients `[kr0, 3·kr1, 5·kr2, 7·kr3]`. NaN when a coefficient is NaN.
fn fold_slope_min(green: &WarpRect) -> f64 {
    let [k0, k1, k2, k3] = green.kr;
    let q = WarpRect {
        kr: [k0, 3.0 * k1, 5.0 * k2, 7.0 * k3],
        ..*green
    };
    scale_bounds(&q).0
}

/// The table node `s_j` for `σ_j` (`DEC-087` item 3): `1` at and beyond green's
/// rim (`σ ≥ f_g(1)·f_g(1)`), else the bisection of `h(s) = s·f_g(s)·f_g(s)`
/// against `σ` on `[0, 1]`, run until the midpoint equals an end.
fn table_node(green: &[f64; 4], sigma: f64) -> f64 {
    let rim = radial_scale(green, 1.0);
    if sigma >= rim * rim {
        return 1.0;
    }
    let (mut lo, mut hi) = (0.0f64, 1.0f64);
    loop {
        let mid = 0.5 * (lo + hi);
        // Halving an interval of doubles reaches an end in at most about 1100
        // steps; a NaN `h` compares false and moves `hi`, so it ends too.
        if mid == lo || mid == hi {
            break;
        }
        let fm = radial_scale(green, mid);
        if mid * fm * fm < sigma {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// The ratio `k` at `σ` from a table `t[0..=T]` (`DEC-087` item 3):
/// `u = min(σ·T, T)`, `j = min(⌊u⌋, T − 1)`, `k = t[j] + (t[j+1] − t[j])·(u − j)`.
///
/// The per-pixel reference of [`ChromaticShift::value`]; the CA step computes
/// the same operations split by [`ChromaticShift::interval`] and
/// [`ChromaticShift::ratio_at`] (`SPEC-110`).
#[cfg(test)]
fn ratio(table: &[f64], sigma: f64) -> f64 {
    let u = (sigma * CA_TABLE_INTERVALS_F64).min(CA_TABLE_INTERVALS_F64);
    // `u` is in [0, T] (σ ≥ 0), so the cast is exact; a NaN casts to 0.
    let j = (u.floor() as usize).min(CA_TABLE_INTERVALS.saturating_sub(1));
    let t0 = table.get(j).copied().unwrap_or(1.0);
    let t1 = table.get(j.saturating_add(1)).copied().unwrap_or(t0);
    t0 + (t1 - t0) * (u - j as f64)
}

/// [`ChromaticShift::row`]: a row's part of the CA step (`SPEC-110`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct CaRow {
    /// The row lies in the `ActiveArea`.
    pub(crate) inside: bool,
    /// `fy − cy`.
    pub(crate) fyc: f64,
    /// `dy·dy`.
    pub(crate) dyy: f64,
}

/// The `u16` words of one column in the developed mix's column table
/// ([`ChromaticShift::write_column_words`], `SPEC-112`): an `f64`'s bits.
pub(crate) const CA_COLUMN_WORDS: usize = 4;

/// [`ChromaticShift::column`]: a column's part of the CA step (`SPEC-110`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct CaColumn {
    /// `fx − cx`.
    pub(crate) fxc: f64,
    /// `dx·dx`.
    pub(crate) dxx: f64,
}

/// Where [`ChromaticShift::resample_column`] reads camera samples (`SPEC-110`): the
/// delay ring (`color::CaDelay`), or a test's plane. A trait, not a closure,
/// so the per-pixel path inlines whole.
pub(crate) trait CaSamples {
    /// The handle of plane row `r` (the ring: the index of its first sample).
    fn row(&self, r: u32) -> usize;
    /// Camera plane `c`'s sample at plane column `x` of the row `row`.
    fn sample(&self, row: usize, x: u32, c: usize) -> u16;
    /// A test's view of one plane's intermediates: `k`, the source, the taps
    /// and the unrounded blend.
    #[cfg(test)]
    fn trace(&self, _c: usize, _k: f64, _source: (f64, f64), _taps: &BilinearTaps, _v: f64) {}
}

/// The CA step of the sensor-geometry entries, resolved once per call
/// (`SPEC-099`, `DEC-087` item 3): the `ActiveArea`, the optical centre and
/// `m`, the ratio table `t_c` of each plane that is resampled (red, blue), and
/// the halo `H` in rows.
pub(crate) struct ChromaticShift {
    /// The `ActiveArea`'s origin in plane coordinates and its size.
    left: u32,
    top: u32,
    width: u32,
    height: u32,
    /// The optical centre and `m`, in `ActiveArea`-relative coordinates.
    cx: f64,
    cy: f64,
    m: f64,
    /// `t_c[0..=T]` for red (plane 0) and blue (plane 2); `None` for a plane
    /// whose set equals green's, which is not resampled. Fixed-size arrays,
    /// not `Vec`s, so resolving the step allocates nothing and the developed
    /// mix's scratch form stays allocation-free (`SPEC-100`, `DEC-088` item 3).
    tables: [Option<[f64; CA_TABLE_LEN]>; 2],
    /// `H = ⌈B⌉ + 1`, capped at the `ActiveArea`'s height.
    halo: usize,
}

impl ChromaticShift {
    /// Resolve the step for green's set and the red and blue sets that differ
    /// from it (`None`: equal to green's), over the `ActiveArea`
    /// `(left, top, width, height)`.
    ///
    /// `Ok(None)` when there is nothing to do: no plane differs, or `m == 0`
    /// (a one-pixel `ActiveArea`: every pixel is the optical centre).
    ///
    /// # Errors
    ///
    /// [`Error::UnsupportedWarpFold`] when [`fold_slope_min`] is not `> 0`.
    pub(crate) fn new(
        green: &WarpRect,
        red: Option<&WarpRect>,
        blue: Option<&WarpRect>,
        (left, top, width, height): (u32, u32, u32, u32),
    ) -> Result<Option<ChromaticShift>, Error> {
        if red.is_none() && blue.is_none() {
            return Ok(None);
        }
        // Geometry exactly as `source_coord`, over the ActiveArea.
        let x1 = f64::from(width.saturating_sub(1));
        let y1 = f64::from(height.saturating_sub(1));
        let cx = green.cx * x1;
        let cy = green.cy * y1;
        let mx = cx.abs().max((x1 - cx).abs());
        let my = cy.abs().max((y1 - cy).abs());
        let m = mx.hypot(my);
        if m == 0.0 {
            return Ok(None);
        }

        let slope_min = fold_slope_min(green);
        // A NaN refuses too.
        if slope_min.is_nan() || slope_min <= 0.0 {
            return Err(Error::UnsupportedWarpFold { slope_min });
        }

        // The nodes are shared by both planes; each plane divides its own
        // scale by green's at every node.
        // On the stack, in the same order and arithmetic as the `Vec`s they
        // replaced (`SPEC-100`): node `j` is `table_node(σ_j)`, `σ_j = j / T`.
        let mut nodes = [0.0f64; CA_TABLE_LEN];
        for (j, node) in nodes.iter_mut().enumerate() {
            *node = table_node(&green.kr, j as f64 / CA_TABLE_INTERVALS_F64);
        }
        let table = |set: &WarpRect| -> [f64; CA_TABLE_LEN] {
            nodes.map(|s| radial_scale(&set.kr, s) / radial_scale(&green.kr, s))
        };
        let tables = [red.map(table), blue.map(table)];

        // B = m · max_j max(|t[j] − 1|, |t[j+1] − 1|) · √((j+1)/T): on interval
        // j the ratio is linear between its nodes and √σ ≤ √((j+1)/T), so no
        // source row lies farther than B from its pixel's row.
        let mut bound = 0.0f64;
        for t in tables.iter().flatten() {
            for (j, pair) in t.windows(2).enumerate() {
                let [a, b] = pair else { continue };
                let reach = (a - 1.0).abs().max((b - 1.0).abs());
                let radius = ((j as f64 + 1.0) / CA_TABLE_INTERVALS_F64).sqrt();
                // `max` would drop a NaN; keep it, so the halo falls back to
                // the whole ActiveArea below.
                let term = m * reach * radius;
                bound = if term.is_nan() || bound.is_nan() {
                    f64::NAN
                } else {
                    bound.max(term)
                };
            }
        }
        let rows = usize::try_from(height).unwrap_or(usize::MAX);
        let halo = if bound.is_finite() && bound < f64::from(height) {
            // `bound` is finite, non-negative and below `height`, so the cast
            // is exact.
            (bound.ceil() as usize).saturating_add(1).min(rows)
        } else {
            rows
        };

        Ok(Some(ChromaticShift {
            left,
            top,
            width,
            height,
            cx,
            cy,
            m,
            tables,
            halo,
        }))
    }

    /// `H`: the rows on each side of a pixel's row its resampled value reads.
    pub(crate) fn halo(&self) -> usize {
        self.halo
    }

    /// The per-row geometry of plane row `y` (`SPEC-110`): whether the row is
    /// in the `ActiveArea`, `fy − cy` and `dy·dy` with `dy = (fy − cy)/m`,
    /// `fy = y − top`: the operations the tests' per-pixel reference
    /// `ChromaticShift::value` does per pixel.
    pub(crate) fn row(&self, y: u32) -> CaRow {
        let inside = y.checked_sub(self.top).is_some_and(|ay| ay < self.height);
        let fy = f64::from(y.wrapping_sub(self.top));
        let fyc = fy - self.cy;
        let dy = fyc / self.m;
        CaRow {
            inside,
            fyc,
            dyy: dy * dy,
        }
    }

    /// The `ActiveArea` column of plane column `x`, or `None` in the masked
    /// border (which passes through unresampled).
    #[inline(always)]
    pub(crate) fn active_column(&self, x: u32) -> Option<u32> {
        x.checked_sub(self.left).filter(|&ax| ax < self.width)
    }

    /// The per-column geometry of `ActiveArea` column `ax` (`SPEC-110`):
    /// `fx − cx` and `dx·dx` with `dx = (fx − cx)/m`, `fx = ax`: the
    /// operations the tests' per-pixel reference `ChromaticShift::value`
    /// does per pixel.
    #[inline(always)]
    pub(crate) fn column(&self, ax: u32) -> CaColumn {
        let fx = f64::from(ax);
        let fxc = fx - self.cx;
        let dx = fxc / self.m;
        CaColumn { fxc, dxx: dx * dx }
    }

    /// [`ChromaticShift::column`] of every `ActiveArea` column, in order: the
    /// table the two sensor-geometry users lend their [`ChromaticShift`]'s
    /// delay (16 bytes a column).
    pub(crate) fn column_table(&self) -> Vec<CaColumn> {
        (0..self.width).map(|ax| self.column(ax)).collect()
    }

    /// Write the developed mix's column table into `words` (`SPEC-112`,
    /// `DEC-095` item 4): for each `ActiveArea` column `ax`, in order,
    /// [`ChromaticShift::column`]`(ax).dxx`'s bit pattern as
    /// [`CA_COLUMN_WORDS`] `u16` words, low word first. Columns past
    /// `words` are not written ([`ChromaticShift::column_from_words`] then
    /// computes them).
    pub(crate) fn write_column_words(&self, words: &mut [u16]) {
        let (cells, _) = words.as_chunks_mut::<CA_COLUMN_WORDS>();
        for (ax, cell) in (0..self.width).zip(cells) {
            let bytes = self.column(ax).dxx.to_bits().to_le_bytes();
            let (pairs, _) = bytes.as_chunks::<2>();
            for (word, &pair) in cell.iter_mut().zip(pairs) {
                *word = u16::from_le_bytes(pair);
            }
        }
    }

    /// [`ChromaticShift::column`]`(ax)` with `dx·dx` read back from the table
    /// [`ChromaticShift::write_column_words`] wrote (exact, by
    /// `f64::from_bits`) and `fx − cx` by the same statement: the same values,
    /// without the division. A column outside `words` is computed.
    ///
    /// The four words are read as one exact-length slice and combined by
    /// shifts, which the compiler folds into one load; assembling them through
    /// a byte array instead cost the Q3's band about 130 ms more than computing
    /// the column (`SPEC-112` build).
    #[inline(always)]
    pub(crate) fn column_from_words(&self, words: &[u16], ax: u32) -> CaColumn {
        let i = usize::try_from(ax)
            .unwrap_or(usize::MAX)
            .wrapping_mul(CA_COLUMN_WORDS);
        let cell = words
            .get(i..i.wrapping_add(CA_COLUMN_WORDS))
            .and_then(|q| <&[u16; CA_COLUMN_WORDS]>::try_from(q).ok());
        let Some(&[w0, w1, w2, w3]) = cell else {
            return self.column(ax);
        };
        // Low word first; each shift is by a constant below 64.
        let bits = u64::from(w0) | u64::from(w1) << 16 | u64::from(w2) << 32 | u64::from(w3) << 48;
        let fx = f64::from(ax);
        CaColumn {
            fxc: fx - self.cx,
            dxx: f64::from_bits(bits),
        }
    }

    /// Red's and blue's tables, `None` for a plane that is not resampled.
    #[inline(always)]
    fn tables(&self) -> [Option<&[f64; CA_TABLE_LEN]>; 2] {
        let [red, blue] = &self.tables;
        [red.as_ref(), blue.as_ref()]
    }

    /// The table interval of a pixel, shared by red and blue (`SPEC-110`):
    /// `σ = dx·dx + dy·dy` (the column's term first), `u = min(σ·T, T)`,
    /// `j = min(⌊u⌋, T − 1)`, and `u − j`.
    #[inline(always)]
    fn interval(column: CaColumn, row: CaRow) -> (usize, f64) {
        let sigma = column.dxx + row.dyy;
        let u = (sigma * CA_TABLE_INTERVALS_F64).min(CA_TABLE_INTERVALS_F64);
        // `u` is in [0, T] (σ ≥ 0), so the cast is exact; a NaN casts to 0.
        let j = (u.floor() as usize).min(CA_TABLE_INTERVALS.saturating_sub(1));
        (j, u - j as f64)
    }

    /// The ratio `k = t[j] + (t[j+1] − t[j])·frac` of one plane's table at a
    /// pixel's interval.
    #[inline(always)]
    fn ratio_at(table: &[f64; CA_TABLE_LEN], j: usize, frac: f64) -> f64 {
        let t0 = table.get(j).copied().unwrap_or(1.0);
        let t1 = table.get(j.saturating_add(1)).copied().unwrap_or(t0);
        t0 + (t1 - t0) * frac
    }

    /// One plane's source at a pixel with ratio `k` (`SPEC-110`):
    /// `(cx + k·(fx − cx), cy + k·(fy − cy))`, `ActiveArea`-relative.
    #[inline(always)]
    fn source(&self, k: f64, column: CaColumn, row: CaRow) -> (f64, f64) {
        let sx = self.cx + k * column.fxc;
        let sy = self.cy + k * row.fyc;
        (sx, sy)
    }

    /// [`bilinear_taps`] over the `ActiveArea` at source `(sx, sy)`, the taps
    /// moved to plane coordinates (saturating, as the reads of the tests'
    /// per-pixel reference `ChromaticShift::value` are).
    #[inline(always)]
    fn taps(&self, sx: f64, sy: f64) -> BilinearTaps {
        let taps = bilinear_taps(self.width, self.height, sx, sy);
        BilinearTaps {
            x0: self.left.saturating_add(taps.x0),
            x1: self.left.saturating_add(taps.x1),
            y0: self.top.saturating_add(taps.y0),
            y1: self.top.saturating_add(taps.y1),
            tx: taps.tx,
            ty: taps.ty,
        }
    }

    /// Red and blue at `ActiveArea` column `ax` of a row inside the
    /// `ActiveArea` (`DEC-087` item 3, `SPEC-110`), reading camera samples
    /// from `samples`: the column's geometry from `columns` when lent (else
    /// [`ChromaticShift::column`]), the interval both planes share, then per
    /// resampled plane, red first, its ratio, source, taps, four reads and
    /// [`bilinear_blend`]. A plane that is not resampled keeps its value. The
    /// same operations on the same operands as [`ChromaticShift::value`].
    ///
    /// The lookup and [`ChromaticShift::resample_column`]; the delay does the
    /// lookup through its column source (`SPEC-112`), so only the tests call
    /// this.
    #[cfg(test)]
    #[inline(always)]
    pub(crate) fn resample<S: CaSamples>(
        &self,
        samples: &S,
        columns: Option<&[CaColumn]>,
        row: CaRow,
        ax: u32,
        rgb: [u16; 3],
    ) -> [u16; 3] {
        let column = usize::try_from(ax)
            .ok()
            .and_then(|i| columns.and_then(|t| t.get(i)))
            .copied()
            .unwrap_or_else(|| self.column(ax));
        self.resample_column(samples, column, row, rgb)
    }

    /// The tests' `ChromaticShift::resample` with the column's geometry in hand
    /// (`SPEC-112`: the developed mix reads it from its scratch,
    /// [`ChromaticShift::column_from_words`]).
    #[inline(always)]
    pub(crate) fn resample_column<S: CaSamples>(
        &self,
        samples: &S,
        column: CaColumn,
        row: CaRow,
        [r, g, b]: [u16; 3],
    ) -> [u16; 3] {
        let interval = Self::interval(column, row);
        let [red, blue] = self.tables();
        let r = match red {
            Some(t) => self.resample_plane(samples, t, interval, column, row, 0),
            None => r,
        };
        let b = match blue {
            Some(t) => self.resample_plane(samples, t, interval, column, row, 2),
            None => b,
        };
        [r, g, b]
    }

    /// One plane's resampled value at a pixel: [`ChromaticShift::resample_column`]'s
    /// per-plane half.
    #[inline(always)]
    fn resample_plane<S: CaSamples>(
        &self,
        samples: &S,
        table: &[f64; CA_TABLE_LEN],
        (j, frac): (usize, f64),
        column: CaColumn,
        row: CaRow,
        c: usize,
    ) -> u16 {
        let k = Self::ratio_at(table, j, frac);
        let (sx, sy) = self.source(k, column, row);
        let taps = self.taps(sx, sy);
        let row0 = samples.row(taps.y0);
        let row1 = samples.row(taps.y1);
        let v00 = samples.sample(row0, taps.x0, c);
        let v10 = samples.sample(row0, taps.x1, c);
        let v01 = samples.sample(row1, taps.x0, c);
        let v11 = samples.sample(row1, taps.x1, c);
        let v = bilinear_lerp(v00, v10, v01, v11, taps.tx, taps.ty);
        #[cfg(test)]
        samples.trace(c, k, (sx, sy), &taps, v);
        bilinear_round(v)
    }

    /// Whether plane pixel `(x, y)` lies inside the `ActiveArea` (the masked
    /// border passes through unresampled).
    #[cfg(test)]
    pub(crate) fn contains(&self, x: u32, y: u32) -> bool {
        x.checked_sub(self.left).is_some_and(|ax| ax < self.width)
            && y.checked_sub(self.top).is_some_and(|ay| ay < self.height)
    }

    /// The resampled value of camera plane `c` (0 red, 2 blue) at plane pixel
    /// `(x, y)` inside the `ActiveArea`, or `None` when that plane is not
    /// resampled. `at(px, py)` reads plane `c`'s camera sample at **plane**
    /// coordinates; every read lies inside the `ActiveArea` and within
    /// [`ChromaticShift::halo`] rows of `y`.
    ///
    /// `DEC-087` item 3: `σ = dx·dx + dy·dy`, `u = min(σ·T, T)`,
    /// `j = min(⌊u⌋, T − 1)`, `k = t[j] + (t[j+1] − t[j])·(u − j)`, the source
    /// `(cx + k·(x − cx), cy + k·(y − cy))`, and [`bilinear_sample`]'s kernel
    /// clamped to the `ActiveArea`, rounded half up.
    ///
    /// The per-pixel reference (`SPEC-110`), kept as it was written: the CA
    /// step computes the same operations once per row ([`ChromaticShift::row`]),
    /// once per column ([`ChromaticShift::column`]) and once per pixel for both
    /// planes, then per plane ([`ChromaticShift::resample`]).
    #[cfg(test)]
    pub(crate) fn value(
        &self,
        c: usize,
        x: u32,
        y: u32,
        at: impl Fn(u32, u32) -> u16,
    ) -> Option<u16> {
        let table = match c {
            0 => self.tables.first(),
            2 => self.tables.get(1),
            _ => None,
        }?
        .as_ref()?
        .as_slice();
        let fx = f64::from(x.wrapping_sub(self.left));
        let fy = f64::from(y.wrapping_sub(self.top));
        let dx = (fx - self.cx) / self.m;
        let dy = (fy - self.cy) / self.m;
        let k = ratio(table, dx * dx + dy * dy);
        let sx = self.cx + k * (fx - self.cx);
        let sy = self.cy + k * (fy - self.cy);
        let (left, top) = (self.left, self.top);
        Some(bilinear_sample_with(
            self.width,
            self.height,
            sx,
            sy,
            |xi, yi| at(left.saturating_add(xi), top.saturating_add(yi)),
        ))
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;

    fn identity_warp() -> WarpRect {
        WarpRect {
            kr: [1.0, 0.0, 0.0, 0.0],
            kt: [0.0, 0.0],
            cx: 0.5,
            cy: 0.5,
            planes: 1,
        }
    }

    #[test]
    fn identity_warp_is_the_identity_transform() {
        let src: Vec<u16> = (0..12u16).collect();
        let mut dst = vec![0u16; 12];
        apply_warp_into(&identity_warp(), 4, 3, &src, &mut dst).expect("fits");
        assert_eq!(dst, src);
    }

    #[test]
    fn wrong_length_buffers_are_rejected_not_panicked() {
        let warp = identity_warp();
        let src = vec![0u16; 11]; // one short for 4x3=12
        let mut dst = vec![0u16; 12];
        assert!(matches!(
            apply_warp_into(&warp, 4, 3, &src, &mut dst),
            Err(Error::WarpSourceWrongLength { .. })
        ));

        let src = vec![0u16; 12];
        let mut dst = vec![0u16; 11];
        assert!(matches!(
            apply_warp_into(&warp, 4, 3, &src, &mut dst),
            Err(Error::WarpDestWrongLength { .. })
        ));
    }

    #[test]
    fn nonzero_tangential_terms_are_a_stop_and_report_finding() {
        let warp = WarpRect {
            kr: [1.0, 0.0, 0.0, 0.0],
            kt: [0.01, 0.0],
            cx: 0.5,
            cy: 0.5,
            planes: 1,
        };
        let src = vec![0u16; 12];
        let mut dst = vec![0u16; 12];
        let err = apply_warp_into(&warp, 4, 3, &src, &mut dst)
            .expect_err("non-zero tangential must be reported, not applied");
        assert!(
            matches!(err, Error::UnsupportedWarpTangentialTerms { .. }),
            "{err:?}"
        );
    }

    #[test]
    fn non_finite_warp_is_refused_not_resampled_to_black() {
        let src = vec![100u16, 200, 300, 400];
        for bad in [f64::NAN, f64::INFINITY] {
            let mut warps = Vec::new();
            for i in 0..4 {
                let mut w = identity_warp();
                w.kr[i] = bad;
                warps.push(w);
            }
            let mut w = identity_warp();
            w.cx = bad;
            warps.push(w);
            let mut w = identity_warp();
            w.cy = bad;
            warps.push(w);
            for warp in warps {
                let mut dst = vec![7u16; 4];
                let err = apply_warp_into(&warp, 2, 2, &src, &mut dst)
                    .expect_err("non-finite warp must be refused");
                assert!(
                    matches!(err, Error::NonFiniteWarpCoefficients),
                    "{warp:?}: {err:?}"
                );
                assert_eq!(dst, vec![7u16; 4], "nothing written on refusal");
            }
        }
    }

    #[test]
    fn outside_pixels_follow_the_dng_spec_rule() {
        // kr0 = 3.0 pushes pixel (3,3)'s source to (6.0, 6.0) — the source
        // COORDINATE clamps to (3,3) before any index is computed; a buggy
        // implementation that instead computed a raw out-of-bounds index
        // (18, for a 16-element buffer) and fell back to 0 on a failed
        // lookup would produce 0, not the edge pixel's value, so this
        // discriminates clamp-to-edge from "zero" or an unclamped cast
        // (`6.0 as u32 = 6`, which would also miss the edge value).
        let warp = WarpRect {
            kr: [3.0, 0.0, 0.0, 0.0],
            kt: [0.0, 0.0],
            cx: 0.5,
            cy: 0.5,
            planes: 1,
        };
        let width = 4u32;
        let height = 4u32;
        let mut src = vec![100u16; 16];
        // Bottom-right pixel (3,3) is the edge (6.0, 6.0) clamps to — set it
        // to a distinct value so clamping is observable.
        src[3 * 4 + 3] = 4242;
        let mut dst = vec![0u16; 16];
        apply_warp_into(&warp, width, height, &src, &mut dst).expect("fits");
        assert_eq!(
            dst[3 * 4 + 3],
            4242,
            "clamp-to-edge must sample the edge pixel, not 0 or a wrapped index"
        );
    }

    // ── SPEC-129 / DEC-106 item 3: the Catmull-Rom kernel ──────────────────

    /// The weights at the quarters and the half, by hand from `DEC-106` item 3.
    /// Every one is a dyadic rational, so the equality is exact.
    #[test]
    fn catmull_rom_weights_are_exact() {
        assert_eq!(catmull_rom_weights(0.0), [0.0, 1.0, 0.0, 0.0]);
        assert_eq!(
            catmull_rom_weights(0.5),
            [-1.0 / 16.0, 9.0 / 16.0, 9.0 / 16.0, -1.0 / 16.0]
        );
        assert_eq!(
            catmull_rom_weights(0.25),
            [-9.0 / 128.0, 111.0 / 128.0, 29.0 / 128.0, -3.0 / 128.0]
        );
        assert_eq!(
            catmull_rom_weights(0.75),
            [-3.0 / 128.0, 29.0 / 128.0, 111.0 / 128.0, -9.0 / 128.0]
        );
    }

    /// SPEC-129 AC4: at every whole-pixel position of F1's 61x47 plane, the
    /// border included, the sampler returns the source sample.
    #[test]
    fn catmull_rom_at_integers_is_the_source() {
        let (w, h) = (61u32, 47u32);
        let src: Vec<u16> = (0..h)
            .flat_map(|y| (0..w).map(move |x| (x, y)))
            .map(|(x, y)| u16::try_from((7919 * x + 104_729 * y + 31 * x * y) % 65_536).unwrap())
            .collect();
        let mut checked = 0;
        for y in 0..h {
            for x in 0..w {
                assert_eq!(
                    catmull_rom_sample(&src, (w, h), w as usize, f64::from(x), f64::from(y)),
                    src[(y * w + x) as usize],
                    "({x}, {y})"
                );
                checked += 1;
            }
        }
        assert_eq!(checked, 61 * 47);
    }

    /// SPEC-129/FU-3: the order of the sums is part of the contract (`DEC-106`
    /// item 3). At these positions the exact result is halfway between two
    /// samples, so the order decides the rounding. The values were computed
    /// outside the library. Each path's pair of positions goes red on rows
    /// first, on either sum taken last to first or in pairs, and on a fused
    /// multiply-add.
    #[test]
    fn catmull_rom_sums_in_the_contract_order() {
        let (w, h) = (10u32, 8u32);
        let src: Vec<u16> = (0..h)
            .flat_map(|y| (0..w).map(move |x| (x, y)))
            .map(|(x, y)| u16::try_from(16_000 * ((7 * x + 3 * y + 2 * x * y) % 5)).unwrap())
            .collect();
        for (path, x, y, want) in [
            ("interior", 5.5, 2.9, 51_922),
            ("interior", 1.1, 2.5, 30_998),
            ("clamped", 8.5, 5.3, 29_233),
            ("clamped", 8.5, 4.7, 29_532),
        ] {
            let got = catmull_rom_sample(&src, (w, h), w as usize, x, y);
            assert_eq!(got, want, "{path} ({x}, {y})");
        }
    }

    // ── SPEC-112 / DEC-095 item 1: the hoisted radial map ───────────────────

    /// Today's (`main` `cdb8192`) pixel loop of `apply_warp_into`, kept as the
    /// oracle: `source_coord` and `bilinear_sample` at every pixel.
    fn per_pixel_warp(
        warp: &WarpRect,
        width: u32,
        height: u32,
        src: &[u16],
        dst: &mut [u16],
    ) -> Result<(), Error> {
        for y in 0..height {
            for x in 0..width {
                let (sx, sy) = source_coord(warp, width, height, x, y)?;
                let value = bilinear_sample(src, width, height, sx, sy);
                let index = u64::from(y)
                    .checked_mul(u64::from(width))
                    .and_then(|v| v.checked_add(u64::from(x)))
                    .and_then(|v| usize::try_from(v).ok());
                if let Some(slot) = index.and_then(|i| dst.get_mut(i)) {
                    *slot = value;
                }
            }
        }
        Ok(())
    }

    /// AC1's planes.
    const RADIAL_PLANES: [(u32, u32); 6] = [(1, 1), (1, 7), (7, 1), (2, 2), (13, 9), (64, 48)];

    /// AC1's warps: `kr` from a held file (the Q2M set), a strong barrel and a
    /// pincushion, `kr0` alone and each `kr` term alone, over the optical
    /// centres 0, 1, 0.5, 0.37 and outside `[0, 1]`, and two lerps.
    fn radial_warps() -> Vec<WarpRect> {
        let held = [0.999251106, -0.0613765129, -0.0939155414, 0.0558820092];
        let sets = [
            held,
            [1.0, -0.35, 0.12, -0.04],
            [0.97, 0.21, 0.08, 0.03],
            [0.93, 0.0, 0.0, 0.0],
            [1.0, -0.07, 0.0, 0.0],
            [1.0, 0.0, -0.09, 0.0],
            [1.0, 0.0, 0.0, 0.11],
        ];
        let centres = [
            (0.5, 0.5),
            (0.0, 0.0),
            (1.0, 1.0),
            (0.37, 0.37),
            (0.37, 0.61),
            (2.5, -1.0),
        ];
        let mut warps = Vec::new();
        for kr in sets {
            for (cx, cy) in centres {
                let warp = WarpRect {
                    kr,
                    kt: [0.0, 0.0],
                    cx,
                    cy,
                    planes: 1,
                };
                warps.push(warp);
                for alpha in [0.25, 0.5] {
                    warps.push(warp.lerp(alpha));
                }
            }
        }
        warps
    }

    fn radial_src(width: u32, height: u32) -> Vec<u16> {
        (0..width * height)
            .map(|i| u16::try_from((i * 7919 + 1234) % 60000 + 17).unwrap())
            .collect()
    }

    /// SPEC-112 AC1: the hoisted source is `source_coord`'s, by `to_bits`, and
    /// the sampled value is `bilinear_sample`'s, at every pixel.
    #[test]
    fn hoisted_source_is_source_coord_bit_for_bit() {
        let mut checked = 0usize;
        for warp in radial_warps() {
            for (w, h) in RADIAL_PLANES {
                let src = radial_src(w, h);
                let map = RadialMap::new(&warp, w, h);
                for y in 0..h {
                    let row = map.row(y);
                    for x in 0..w {
                        let (sx, sy) = map.source(row, x);
                        let (ox, oy) = source_coord(&warp, w, h, x, y).unwrap();
                        assert_eq!(
                            (sx.to_bits(), sy.to_bits()),
                            (ox.to_bits(), oy.to_bits()),
                            "{warp:?} {w}x{h} at ({x}, {y})"
                        );
                        assert_eq!(
                            map.sample(&src, row, x),
                            bilinear_sample(&src, w, h, ox, oy),
                            "{warp:?} {w}x{h} at ({x}, {y})"
                        );
                        checked += 1;
                    }
                }
            }
        }
        assert!(checked > 100_000, "{checked} pixels");
    }

    /// SPEC-112 AC1: `apply_warp_into` equals today's per-pixel loop on every
    /// fixture.
    #[test]
    fn apply_warp_into_equals_the_per_pixel_oracle() {
        for warp in radial_warps() {
            for (w, h) in RADIAL_PLANES {
                let src = radial_src(w, h);
                let n = (w * h) as usize;
                let mut got = vec![0xA5A5u16; n];
                let mut want = vec![0x5A5Au16; n];
                apply_warp_into(&warp, w, h, &src, &mut got).unwrap();
                per_pixel_warp(&warp, w, h, &src, &mut want).unwrap();
                assert_eq!(got, want, "{warp:?} {w}x{h}");
            }
        }
    }

    /// AC1's plane grid: every `w × h` up to 48 × 48 at AC1's optical centres.
    /// Whether `hypot` and `(mx·mx + my·my).sqrt()` round `m` alike depends on
    /// the plane and on the platform's `hypot` (macOS and glibc differ on the
    /// 13 × 9 plane), so mutant 1 needs many planes to be seen on both.
    fn radial_grid() -> impl Iterator<Item = (u32, u32, f64, f64)> {
        let centres = [
            (0.5, 0.5),
            (0.0, 0.0),
            (1.0, 1.0),
            (0.37, 0.37),
            (0.37, 0.61),
            (2.5, -1.0),
        ];
        (1u32..=48).flat_map(move |w| {
            (1u32..=48).flat_map(move |h| centres.into_iter().map(move |(cx, cy)| (w, h, cx, cy)))
        })
    }

    /// SPEC-112 AC1 over the plane grid: the hoisted source is
    /// `source_coord`'s, by `to_bits`, at the first, middle and last pixel of
    /// every plane, for the strong barrel.
    #[test]
    fn hoisted_source_is_source_coord_over_a_plane_grid() {
        for (w, h, cx, cy) in radial_grid() {
            let warp = WarpRect {
                kr: [1.0, -0.35, 0.12, -0.04],
                kt: [0.0, 0.0],
                cx,
                cy,
                planes: 1,
            };
            let map = RadialMap::new(&warp, w, h);
            for (x, y) in [(0, 0), (w / 2, h / 2), (w - 1, h - 1)] {
                let (sx, sy) = map.source(map.row(y), x);
                let (ox, oy) = source_coord(&warp, w, h, x, y).unwrap();
                assert_eq!(
                    (sx.to_bits(), sy.to_bits()),
                    (ox.to_bits(), oy.to_bits()),
                    "{w}x{h} centre ({cx}, {cy}) at ({x}, {y})"
                );
            }
        }
    }

    /// SPEC-112 AC1, mutant 1: on this platform some plane of the grid rounds
    /// `m = hypot(mx, my)` differently from `(mx·mx + my·my).sqrt()`, so a
    /// hoisted `m` that dropped `hypot` would fail the grid test above (and,
    /// where the plane is among `RADIAL_PLANES`, the two whole-plane tests).
    #[test]
    fn the_fixtures_separate_hypot_from_sqrt() {
        let separated = radial_grid()
            .filter(|&(w, h, cx, cy)| {
                let x1 = f64::from(w.saturating_sub(1));
                let y1 = f64::from(h.saturating_sub(1));
                let cx = 0.0 + cx * (x1 - 0.0);
                let cy = 0.0 + cy * (y1 - 0.0);
                let mx = (0.0 - cx).abs().max((x1 - cx).abs());
                let my = (0.0 - cy).abs().max((y1 - cy).abs());
                mx.hypot(my).to_bits() != (mx * mx + my * my).sqrt().to_bits()
            })
            .count();
        eprintln!("planes where hypot and sqrt differ: {separated}");
        assert!(separated > 0, "no plane tells hypot from sqrt");
    }

    /// SPEC-112 AC2: the tangential refusal keeps today's place. An empty plane
    /// is `Ok` whatever `kt` (the per-pixel check never ran), with nothing
    /// written; a 1 × 1 plane refuses with `dst` untouched.
    #[test]
    fn tangential_terms_on_an_empty_plane_are_ok() {
        let warp = WarpRect {
            kr: [0.98, -0.02, 0.0, 0.0],
            kt: [0.01, -0.02],
            cx: 0.5,
            cy: 0.5,
            planes: 1,
        };
        for (w, h) in [(0u32, 5u32), (5, 0), (0, 0)] {
            let src: Vec<u16> = Vec::new();
            let mut dst: Vec<u16> = Vec::new();
            assert!(
                apply_warp_into(&warp, w, h, &src, &mut dst).is_ok(),
                "{w}x{h}"
            );
            assert!(dst.is_empty());
        }
        let src = vec![1234u16];
        let mut dst = vec![7u16];
        let err = apply_warp_into(&warp, 1, 1, &src, &mut dst).unwrap_err();
        assert!(
            matches!(
                err,
                Error::UnsupportedWarpTangentialTerms { kt0, kt1 } if kt0 == 0.01 && kt1 == -0.02
            ),
            "{err:?}"
        );
        assert_eq!(dst, vec![7u16], "nothing written on refusal");
        // The finite check still comes first, on an empty plane too.
        let mut bad = warp;
        bad.kr[0] = f64::NAN;
        assert!(matches!(
            apply_warp_into(&bad, 0, 5, &[], &mut []),
            Err(Error::NonFiniteWarpCoefficients)
        ));
    }

    /// SPEC-112 verify (`closed-form-numeric-needs-extreme-magnitude-fixtures`):
    /// AC1 with finite coefficients of extreme magnitude, where the scale `f`
    /// and the source coordinates overflow to infinity or become NaN, tiny
    /// ones that collapse every source onto the centre, and negative scales.
    /// The hoisted source is `source_coord`'s (NaN where it is NaN, the same
    /// bits otherwise), the hoisted sample is `bilinear_sample`'s, and
    /// `apply_warp_into` equals the per-pixel oracle, on AC1's planes.
    #[test]
    fn verify_extreme_magnitude_warps_match_the_per_pixel_oracle() {
        let sets = [
            [1e300, 1e300, -1e300, 1e300],
            [f64::MAX, f64::MIN, 0.0, f64::MAX],
            [f64::MAX, f64::MAX, 0.0, 0.0],
            [1e6, -1e8, 1e10, -1e12],
            [1e-300, 0.0, 0.0, 0.0],
            [f64::MIN_POSITIVE, f64::MIN_POSITIVE, 0.0, 0.0],
            [-3.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0, 1e-320],
        ];
        let centres = [(0.5, 0.5), (0.37, 0.61), (2.5, -1.0), (1e300, -1e300)];
        let mut nan = 0usize;
        for kr in sets {
            for (cx, cy) in centres {
                let warp = WarpRect {
                    kr,
                    kt: [0.0, 0.0],
                    cx,
                    cy,
                    planes: 1,
                };
                for (w, h) in RADIAL_PLANES {
                    let src = radial_src(w, h);
                    let map = RadialMap::new(&warp, w, h);
                    for y in 0..h {
                        let row = map.row(y);
                        for x in 0..w {
                            let (sx, sy) = map.source(row, x);
                            let (ox, oy) = source_coord(&warp, w, h, x, y).unwrap();
                            let same = |a: f64, b: f64| {
                                (a.is_nan() && b.is_nan()) || a.to_bits() == b.to_bits()
                            };
                            assert!(
                                same(sx, ox) && same(sy, oy),
                                "{warp:?} {w}x{h} ({x}, {y}): ({sx}, {sy}) vs ({ox}, {oy})"
                            );
                            nan += usize::from(ox.is_nan() || oy.is_nan());
                            assert_eq!(
                                map.sample(&src, row, x),
                                bilinear_sample(&src, w, h, ox, oy),
                                "{warp:?} {w}x{h} ({x}, {y})"
                            );
                        }
                    }
                    let n = (w * h) as usize;
                    let mut got = vec![0xA5A5u16; n];
                    let mut want = vec![0x5A5Au16; n];
                    apply_warp_into(&warp, w, h, &src, &mut got).unwrap();
                    per_pixel_warp(&warp, w, h, &src, &mut want).unwrap();
                    assert_eq!(got, want, "{warp:?} {w}x{h}");
                }
            }
        }
        assert!(nan > 0, "no fixture reached a NaN source");
    }

    // ── SPEC-114 / DEC-095 item 1 amendment: the colour warp's sample ──────

    /// Three distinct seeded planes of `width × height`, plane `c` at
    /// `planes[c]`.
    fn radial_planes3(width: u32, height: u32) -> [Vec<u16>; 3] {
        let n = u64::from(width * height);
        [(7919u64, 1234u64), (104_729, 77), (15_485_863, 40_000)].map(|(k, b)| {
            (0..n)
                .map(|i| u16::try_from((i * k + b) % 60_000 + 17).unwrap())
                .collect()
        })
    }

    /// `warp` over every `RADIAL_PLANES` plane: at every pixel the source of
    /// [`RadialMap::sample3`] is `source_coord`'s (NaN where it is NaN, the
    /// same bits otherwise) and its three values are `warp_sample3`'s on
    /// three distinct planes. Returns the pixels whose source was NaN.
    fn check_sample3_against_warp_sample3(warp: &WarpRect) -> usize {
        let same = |a: f64, b: f64| (a.is_nan() && b.is_nan()) || a.to_bits() == b.to_bits();
        let mut nan = 0usize;
        for (w, h) in RADIAL_PLANES {
            let planes = radial_planes3(w, h);
            let at = |xi: u32, yi: u32, c: usize| {
                let i = usize::try_from(yi * w + xi).unwrap();
                planes[c][i]
            };
            let map = RadialMap::new(warp, w, h);
            for y in 0..h {
                let row = map.row(y);
                for x in 0..w {
                    let (sx, sy) = map.source(row, x);
                    let (ox, oy) = source_coord(warp, w, h, x, y).unwrap();
                    assert!(
                        same(sx, ox) && same(sy, oy),
                        "{warp:?} {w}x{h} ({x}, {y}): ({sx}, {sy}) vs ({ox}, {oy})"
                    );
                    nan += usize::from(ox.is_nan() || oy.is_nan());
                    assert_eq!(
                        map.sample3(row, x, at),
                        warp_sample3(warp, w, h, x, y, at).unwrap(),
                        "{warp:?} {w}x{h} ({x}, {y})"
                    );
                }
            }
        }
        nan
    }

    /// SPEC-114 AC1: the three-plane sample on the hoisted map is
    /// `warp_sample3`, bit for bit, at every pixel of AC1's planes for every
    /// warp of `radial_warps`.
    #[test]
    fn radial_sample3_is_warp_sample3_bit_for_bit() {
        let warps = radial_warps();
        for warp in &warps {
            check_sample3_against_warp_sample3(warp);
        }
        assert_eq!(warps.len(), 7 * 6 * 3);
    }

    /// SPEC-114 AC2 (`closed-form-numeric-needs-extreme-magnitude-fixtures`):
    /// AC1 over the extreme-magnitude sets and centres of
    /// `verify_extreme_magnitude_warps_match_the_per_pixel_oracle`, where
    /// sources are infinite or NaN, plus the ring fixtures' ill-conditioned
    /// `W`s: `vanishing-cubic` (`kr3 = 1e-16` beside `kr2`) and
    /// `hostile-huge` (`kr1 = 1e308`).
    #[test]
    fn radial_sample3_matches_at_extreme_magnitudes() {
        let sets = [
            [1e300, 1e300, -1e300, 1e300],
            [f64::MAX, f64::MIN, 0.0, f64::MAX],
            [f64::MAX, f64::MAX, 0.0, 0.0],
            [1e6, -1e8, 1e10, -1e12],
            [1e-300, 0.0, 0.0, 0.0],
            [f64::MIN_POSITIVE, f64::MIN_POSITIVE, 0.0, 0.0],
            [-3.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0, 1e-320],
            [1.0, -2.0, 2.0, 1e-16],
            [1.0, 1e308, 0.0, 0.0],
        ];
        let centres = [(0.5, 0.5), (0.37, 0.61), (2.5, -1.0), (1e300, -1e300)];
        let mut nan = 0usize;
        for kr in sets {
            for (cx, cy) in centres {
                let warp = WarpRect {
                    kr,
                    kt: [0.0, 0.0],
                    cx,
                    cy,
                    planes: 1,
                };
                nan += check_sample3_against_warp_sample3(&warp);
            }
        }
        assert!(nan > 0, "no fixture reached a NaN source");
    }

    #[test]
    fn warp_output_is_bit_identical_across_two_runs() {
        let warp = WarpRect {
            kr: [0.999251106, -0.0613765129, -0.0939155414, 0.0558820092],
            kt: [0.0, 0.0],
            cx: 0.5,
            cy: 0.5,
            planes: 1,
        };
        let width = 64u32;
        let height = 48u32;
        let src: Vec<u16> = (0..width * height)
            .map(|i| u16::try_from(i % 4096).unwrap())
            .collect();
        let mut dst1 = vec![0u16; (width * height) as usize];
        let mut dst2 = vec![0u16; (width * height) as usize];
        apply_warp_into(&warp, width, height, &src, &mut dst1).expect("fits");
        apply_warp_into(&warp, width, height, &src, &mut dst2).expect("fits");
        assert_eq!(dst1, dst2, "same input must produce bit-identical output");
    }

    // ── SPEC-064 / DEC-059 §3: the FullActiveArea bounds rule (AC9) ─────────

    fn warp_with(kr: [f64; 4], cx: f64, cy: f64) -> WarpRect {
        WarpRect {
            kr,
            kt: [0.0, 0.0],
            cx,
            cy,
            planes: 1,
        }
    }

    /// `f(s)` at an endpoint, written out here (not via `scale_bounds`).
    fn f_at(kr: [f64; 4], s: f64) -> f64 {
        kr[0] + kr[1] * s + kr[2] * s * s + kr[3] * s * s * s
    }

    #[test]
    fn scale_bounds_match_the_probe() {
        // (label, kr, cx, cy, probe min, probe max) — SPEC-064 §1, α = 1.
        // Every held set has its extrema at the endpoints, so `f(0)` and
        // `f(1)` give the exact expectation; the probe's 9-digit values are
        // checked to their printed precision.
        type ProbeCase = (&'static str, [f64; 4], f64, f64, f64, f64);
        let cases: [ProbeCase; 5] = [
            (
                "L1021223",
                [
                    0.999_251_106,
                    -0.061_376_512_877_263_58,
                    -0.093_915_541_393_360_16,
                    0.055_882_009_215_291_75,
                ],
                0.5,
                0.5,
                0.899_841_061,
                0.999_251_106,
            ),
            (
                "L1026016",
                [
                    0.999_251_106,
                    -0.041_845_169_276_595_75,
                    -0.102_311_478_808_510_63,
                    0.057_876_719_170_212_77,
                ],
                0.5,
                0.5,
                0.912_971_177,
                0.999_251_106,
            ),
            (
                "L1026192",
                [
                    0.999_251_106,
                    -0.032_331_453_292_576_424,
                    -0.104_204_110_174_672_49,
                    0.056_364_293_537_117_91,
                ],
                0.5,
                0.5,
                0.919_079_836,
                0.999_251_106,
            ),
            (
                "Pixel 3a",
                [
                    0.980_158_686_637_878_4,
                    0.091_988_243_162_631_99,
                    -0.177_878_528_833_389_28,
                    0.107_260_853_052_139_28,
                ],
                0.501_746_677_217_029_4,
                0.502_773_708_767_361_2,
                0.980_158_687,
                1.001_529_254,
            ),
            (
                "Pixel 7 Pro",
                [
                    0.989_696_025_848_388_7,
                    0.009_945_581_667_125_225,
                    -0.003_183_106_426_149_606_7,
                    0.003_037_228_714_674_711_2,
                ],
                0.499_835_510_096_680_2,
                0.491_674_211_869_976_9,
                0.989_696_026,
                0.999_495_730,
            ),
        ];
        for (label, kr, cx, cy, probe_min, probe_max) in cases {
            let warp = warp_with(kr, cx, cy);
            let (min, max) = scale_bounds(&warp);
            let ends = (f_at(kr, 0.0), f_at(kr, 1.0));
            let (want_min, want_max) = (ends.0.min(ends.1), ends.0.max(ends.1));
            assert!(
                (min - want_min).abs() < 1e-12,
                "{label}: min {min} vs {want_min}"
            );
            assert!(
                (max - want_max).abs() < 1e-12,
                "{label}: max {max} vs {want_max}"
            );
            assert!(
                (min - probe_min).abs() < 1e-9,
                "{label}: min {min} vs probe {probe_min}"
            );
            assert!(
                (max - probe_max).abs() < 1e-9,
                "{label}: max {max} vs probe {probe_max}"
            );
            let admitted = full_active_area_admits(&warp, (min, max));
            assert_eq!(
                admitted,
                label != "Pixel 3a",
                "{label}: admitted {admitted}"
            );
        }

        // An interior peak: f(0) = f(1) = 0.9, f(0.5) = 1.05 (spec Notes).
        let peak = warp_with([0.9, 0.6, -0.6, 0.0], 0.5, 0.5);
        let (min, max) = scale_bounds(&peak);
        assert!((max - 1.05).abs() < 1e-12, "interior max {max}");
        assert!((min - 0.9).abs() < 1e-12, "interior min {min}");
        assert!(!full_active_area_admits(&peak, (min, max)));

        // A true cubic with both an interior maximum and an interior minimum:
        // f(s) = 0.5 + s(s - 0.3)(s - 1) = 0.5 + 0.3 s - 1.3 s^2 + s^3, so
        // f(0) = f(1) = 0.5 with a bump above between 0 and 0.3 and a dip
        // below between 0.3 and 1. f'(s) = 0.3 - 2.6 s + 3 s^2, roots
        // s = (2.6 -/+ sqrt(3.16)) / 6.
        let kr = [0.5, 0.3, -1.3, 1.0];
        let disc: f64 = 2.6 * 2.6 - 4.0 * 3.0 * 0.3;
        let roots = [(2.6 - disc.sqrt()) / 6.0, (2.6 + disc.sqrt()) / 6.0];
        let values = [
            f_at(kr, 0.0),
            f_at(kr, 1.0),
            f_at(kr, roots[0]),
            f_at(kr, roots[1]),
        ];
        let want_min = values.iter().copied().fold(f64::INFINITY, f64::min);
        let want_max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let (min, max) = scale_bounds(&warp_with(kr, 0.5, 0.5));
        assert!(
            (min - want_min).abs() < 1e-12,
            "two-root min {min} vs {want_min}"
        );
        assert!(
            (max - want_max).abs() < 1e-12,
            "two-root max {max} vs {want_max}"
        );
        assert!(
            want_max > f_at(kr, 0.0).max(f_at(kr, 1.0)),
            "the max is interior"
        );
        assert!(
            want_min < f_at(kr, 0.0).min(f_at(kr, 1.0)),
            "the min is interior"
        );
    }

    #[test]
    fn scale_bounds_degenerate_cubics() {
        // kr3 = 0: a linear derivative (the interior-peak fixture above is
        // also this shape).
        let (min, max) = scale_bounds(&warp_with([1.0, -0.2, 0.1, 0.0], 0.5, 0.5));
        assert!(
            (min - 0.9).abs() < 1e-12 && (max - 1.0).abs() < 1e-12,
            "{min} {max}"
        );
        // kr2 = kr3 = 0: a constant derivative.
        let (min, max) = scale_bounds(&warp_with([1.0, -0.1, 0.0, 0.0], 0.5, 0.5));
        assert!(
            (min - 0.9).abs() < 1e-12 && (max - 1.0).abs() < 1e-12,
            "{min} {max}"
        );
        // kr1 = kr2 = kr3 = 0: a zero derivative, f constant.
        let (min, max) = scale_bounds(&warp_with([0.75, 0.0, 0.0, 0.0], 0.5, 0.5));
        assert_eq!((min, max), (0.75, 0.75));
        // A double root (zero discriminant) at s = 0.5: f' = 3(s - 0.5)^2.
        let (min, max) = scale_bounds(&warp_with([0.5, 0.75, -1.5, 1.0], 0.5, 0.5));
        assert!(
            (min - 0.5).abs() < 1e-12 && (max - 0.75).abs() < 1e-12,
            "{min} {max}"
        );
        // Negative discriminant: no real root, endpoints only.
        let (min, max) = scale_bounds(&warp_with([0.5, 0.1, 0.0, 0.1], 0.5, 0.5));
        assert!(
            (min - 0.5).abs() < 1e-12 && (max - 0.7).abs() < 1e-12,
            "{min} {max}"
        );
        // The identity and lerp(0) of any warp are admitted.
        let identity = warp_with([1.0, 0.0, 0.0, 0.0], 0.5, 0.5);
        assert!(full_active_area_admits(&identity, scale_bounds(&identity)));
        // f < 0 somewhere is refused; so is a centre outside the image.
        let negative = warp_with([-0.5, 0.0, 0.0, 0.0], 0.5, 0.5);
        assert!(!full_active_area_admits(&negative, scale_bounds(&negative)));
        let off = warp_with([1.0, -0.1, 0.0, 0.0], 1.5, 0.5);
        assert!(!full_active_area_admits(&off, scale_bounds(&off)));
        let off = warp_with([1.0, -0.1, 0.0, 0.0], 0.5, -0.1);
        assert!(!full_active_area_admits(&off, scale_bounds(&off)));
        // A centre on the image edge is inside.
        let edge = warp_with([1.0, -0.1, 0.0, 0.0], 0.0, 1.0);
        assert!(full_active_area_admits(&edge, scale_bounds(&edge)));
        // The scale's own bounds are inclusive too: f falls from 1 at the
        // centre to exactly 0 at the corner (every corner pixel samples the
        // centre), so DEC-059 §3's 0 <= f <= 1 admits it (SPEC-064 verify).
        let to_zero = warp_with([1.0, -1.0, 0.0, 0.0], 0.5, 0.5);
        assert_eq!(scale_bounds(&to_zero), (0.0, 1.0));
        assert!(full_active_area_admits(&to_zero, scale_bounds(&to_zero)));
    }

    #[test]
    fn scale_bounds_huge_coefficients_keep_the_interior_peak() {
        // SPEC-064 verify: f(0) = f(1) = 0.5 (the s^2 and s^3 terms cancel at
        // s = 1), but f(2/3) = 0.5 + k·4/27, far above 1. Unscaled, the
        // derivative's discriminant overflows (b·b for k = 1e154 and up; b
        // itself at k = 1e308), the interior root is lost, and the bounds
        // came back as [0.5, 0.5], so the predicate admitted the warp.
        for k in [1e153, 1e154, 1e200, 1e308] {
            let warp = warp_with([0.5, 0.0, k, -k], 0.5, 0.5);
            let (min, max) = scale_bounds(&warp);
            assert_eq!(min, 0.5, "k = {k:e}: min");
            let want = 0.5 + k * (4.0 / 27.0);
            assert!(
                ((max - want) / want).abs() < 1e-12,
                "k = {k:e}: max {max:e}, want {want:e}"
            );
            assert!(!full_active_area_admits(&warp, (min, max)), "k = {k:e}");
        }
    }

    #[test]
    fn scale_bounds_nan_refuses() {
        for i in 0..4 {
            let mut kr = [1.0, -0.1, 0.0, 0.0];
            kr[i] = f64::NAN;
            let warp = warp_with(kr, 0.5, 0.5);
            let bounds = scale_bounds(&warp);
            assert!(
                bounds.0.is_nan() || bounds.1.is_nan(),
                "kr[{i}] NaN: bounds {bounds:?} must carry the NaN"
            );
            assert!(!full_active_area_admits(&warp, bounds), "kr[{i}] NaN");
            // Even if a caller hands in clean bounds, the warp's own NaN
            // refuses.
            assert!(!full_active_area_admits(&warp, (0.5, 0.9)), "kr[{i}] NaN");
        }
        for (cx, cy) in [(f64::NAN, 0.5), (0.5, f64::NAN), (f64::INFINITY, 0.5)] {
            let warp = warp_with([1.0, -0.1, 0.0, 0.0], cx, cy);
            assert!(
                !full_active_area_admits(&warp, scale_bounds(&warp)),
                "{cx} {cy}"
            );
        }
        let mut kt = warp_with([1.0, -0.1, 0.0, 0.0], 0.5, 0.5);
        kt.kt = [f64::NAN, 0.0];
        assert!(!full_active_area_admits(&kt, scale_bounds(&kt)), "kt NaN");
        // NaN bounds on a clean warp refuse too.
        let clean = warp_with([1.0, -0.1, 0.0, 0.0], 0.5, 0.5);
        assert!(!full_active_area_admits(&clean, (f64::NAN, 0.9)));
        assert!(!full_active_area_admits(&clean, (0.5, f64::NAN)));
    }

    // ── SPEC-099 / DEC-087 item 3: the CA rule ──────────────────────────────

    fn shift_of(green: [f64; 4], red: Option<[f64; 4]>, w: u32, h: u32) -> ChromaticShift {
        let warp = |kr| warp_with(kr, 0.5, 0.5);
        let (g, r) = (warp(green), red.map(warp));
        ChromaticShift::new(&g, r.as_ref(), None, (0, 0, w, h))
            .expect("admitted")
            .expect("a step")
    }

    #[test]
    fn ca_table_and_bound_on_a_hand_checkable_set() {
        // Green the identity, red kr0 = 1.02: every node's ratio is exactly
        // 1.02 / 1 = 1.02, and B = 0.02·m (the largest term is at j = T − 1,
        // where √((j+1)/T) = 1).
        let s = shift_of([1.0, 0.0, 0.0, 0.0], Some([1.02, 0.0, 0.0, 0.0]), 400, 300);
        let table = s.tables[0].as_ref().unwrap();
        assert_eq!(table.len(), CA_TABLE_INTERVALS + 1);
        assert!(table.iter().all(|&t| t == 1.02), "every node is 1.02");
        assert!(s.tables[1].is_none(), "blue is not resampled");
        let m = 199.5f64.hypot(149.5);
        assert_eq!(s.m, m);
        let bound = m * (1.02f64 - 1.0).abs();
        assert_eq!(s.halo, bound.ceil() as usize + 1, "H = ⌈B⌉ + 1 ({bound})");
        assert_eq!(s.halo, 6);
        // H is capped at the ActiveArea's height.
        let s = shift_of([1.0, 0.0, 0.0, 0.0], Some([1.5, 0.0, 0.0, 0.0]), 400, 20);
        assert_eq!(s.halo, 20);
        // SPEC-099 verify: the bound's radius is √((j+1)/T), so the last
        // interval reaches √1 = 1. With a constant ratio 1 + ε and m·ε just
        // above 6, B is just above 6 and H = 8; a radius of √(j/T) would give
        // B = m·ε·√(4095/4096), just below 6, and H = 7.
        let eps = 6.0001 / m;
        let s = shift_of(
            [1.0, 0.0, 0.0, 0.0],
            Some([1.0 + eps, 0.0, 0.0, 0.0]),
            400,
            300,
        );
        let reach = s.tables[0].as_ref().unwrap()[CA_TABLE_INTERVALS] - 1.0;
        assert!(m * reach > 6.0 && m * reach * (4095.0f64 / 4096.0).sqrt() < 6.0);
        assert_eq!(s.halo, 8, "H = ⌈B⌉ + 1 with B = m·ε·√(T/T)");
    }

    #[test]
    fn ca_bisection_inverts_a_known_map() {
        // f_g = 0.5: h(s) = s·0.25, so s = 4σ below the rim σ = 0.25, and 1 at
        // and beyond it.
        let g = [0.5, 0.0, 0.0, 0.0];
        for sigma in [0.0, 0.01, 0.1, 0.2, 0.249] {
            let s = table_node(&g, sigma);
            assert!((s - 4.0 * sigma).abs() <= 4e-16, "σ {sigma}: s {s}");
        }
        assert_eq!(table_node(&g, 0.25), 1.0, "at the rim");
        assert_eq!(table_node(&g, 0.3), 1.0, "beyond the rim, held");
        // A real green (the CC0 Q2's): h(s_j) reproduces σ_j to the last bits.
        let g = [
            0.999_251_106,
            -0.047_206_985_980_232_964,
            -0.098_559_910_071_302_5,
            0.055_324_309_073_773_385,
        ];
        let rim = radial_scale(&g, 1.0);
        for j in [1usize, 100, 2048, 3000] {
            let sigma = j as f64 / CA_TABLE_INTERVALS_F64;
            assert!(sigma < rim * rim);
            let s = table_node(&g, sigma);
            let f = radial_scale(&g, s);
            assert!((s * f * f - sigma).abs() < 1e-15, "j {j}");
        }
    }

    #[test]
    fn ca_ratio_interpolates_and_clamps_at_the_rim() {
        let table: Vec<f64> = (0..=CA_TABLE_INTERVALS).map(|j| j as f64).collect();
        // Linear between nodes (not the nearest node).
        assert_eq!(ratio(&table, 10.25 / CA_TABLE_INTERVALS_F64), 10.25);
        assert_eq!(ratio(&table, 10.75 / CA_TABLE_INTERVALS_F64), 10.75);
        // σ = 1 reaches the last node exactly; beyond it, u is clamped to T.
        assert_eq!(ratio(&table, 1.0), 4096.0);
        assert_eq!(ratio(&table, 1.5), 4096.0);
        assert_eq!(ratio(&table, 0.0), 0.0);
    }

    #[test]
    fn ca_fold_boundary_refuses() {
        let red = warp_with([1.02, 0.0, 0.0, 0.0], 0.5, 0.5);
        // q = 0.5 − 0.5·s²: its minimum is exactly 0, at s = 1.
        let green = warp_with([0.5, 0.0, -0.1, 0.0], 0.5, 0.5);
        let r = ChromaticShift::new(&green, Some(&red), None, (0, 0, 10, 10));
        assert!(
            matches!(r, Err(Error::UnsupportedWarpFold { slope_min }) if slope_min == 0.0),
            "{:?}",
            r.err()
        );
        // Just inside: q(1) > 0.
        let green = warp_with([0.5, 0.0, -0.099, 0.0], 0.5, 0.5);
        assert!(ChromaticShift::new(&green, Some(&red), None, (0, 0, 10, 10)).is_ok());
        // A NaN slope refuses.
        let green = warp_with([f64::NAN, 0.0, 0.0, 0.0], 0.5, 0.5);
        let r = ChromaticShift::new(&green, Some(&red), None, (0, 0, 10, 10));
        assert!(matches!(r, Err(Error::UnsupportedWarpFold { slope_min }) if slope_min.is_nan()));
        // m = 0 (a one-pixel ActiveArea) is no step, even folding.
        let green = warp_with([1.0, -2.0, 0.0, 0.0], 0.5, 0.5);
        assert!(matches!(
            ChromaticShift::new(&green, Some(&red), None, (3, 4, 1, 1)),
            Ok(None)
        ));
        // Nothing differs: no step.
        assert!(matches!(
            ChromaticShift::new(&green, None, None, (0, 0, 10, 10)),
            Ok(None)
        ));
    }

    #[test]
    fn ca_value_samples_inside_the_active_area_only() {
        // ActiveArea at (left 2, top 1), 6 × 4; red magnified 1.5×: a corner
        // source falls outside and clamps to the ActiveArea's edge.
        let red = warp_with([1.5, 0.0, 0.0, 0.0], 0.5, 0.5);
        let green = warp_with([1.0, 0.0, 0.0, 0.0], 0.5, 0.5);
        let s = ChromaticShift::new(&green, Some(&red), None, (2, 1, 6, 4))
            .unwrap()
            .unwrap();
        assert!(s.contains(2, 1) && s.contains(7, 4));
        assert!(!s.contains(1, 1) && !s.contains(8, 1) && !s.contains(2, 0) && !s.contains(2, 5));
        let reads = std::cell::RefCell::new(Vec::new());
        let at = |x: u32, y: u32| {
            reads.borrow_mut().push((x, y));
            u16::try_from(x * 100 + y).unwrap()
        };
        // Pixel (2, 1) is the ActiveArea's top-left: source (-1.25, -0.75)
        // relative, clamped to (0, 0) relative = plane (2, 1).
        assert_eq!(s.value(0, 2, 1, at), Some(201));
        assert!(reads
            .borrow()
            .iter()
            .all(|&(x, y)| (2..8).contains(&x) && (1..5).contains(&y)));
        assert_eq!(s.value(2, 2, 1, |_, _| 7), None, "blue is not resampled");
        assert_eq!(s.value(1, 2, 1, |_, _| 7), None, "green is never resampled");
    }

    #[test]
    fn ca_m_is_hypot() {
        // The step's m is source_coord's own `hypot` (DEC-087 item 3).
        let red = warp_with([1.02, 0.0, 0.0, 0.0], 0.07, 0.6);
        let green = warp_with([1.0, 0.0, 0.0, 0.0], 0.07, 0.6);
        let s = ChromaticShift::new(&green, Some(&red), None, (0, 0, 6, 40))
            .unwrap()
            .unwrap();
        let (cx, cy) = (0.07 * 5.0, 0.6 * 39.0);
        let mx = f64::abs(cx).max((5.0 - cx).abs());
        let my = f64::abs(cy).max((39.0 - cy).abs());
        assert_eq!(s.m, mx.hypot(my));
        // On macOS's libm the two forms round apart here, so this test turns a
        // sqrt mutant red (SPEC-099 build); glibc's hypot rounds them alike, so
        // the difference is not asserted (it is platform-dependent).
    }

    /// SPEC-099 verify: [`ca_m_is_hypot`] separates `hypot` from the naive
    /// `sqrt(mx² + my²)` only where the platform's libm rounds them apart, and
    /// its one geometry does so on macOS but not under glibc, so the sqrt
    /// mutant survived on Linux. This sweep of off-centre geometries asserts
    /// `m` is `hypot` on each, and that the two forms differ somewhere on this
    /// platform, so the sweep has teeth wherever it runs.
    #[test]
    fn ca_m_is_hypot_across_geometries() {
        let red = [1.02, 0.0, 0.0, 0.0];
        let green = [1.0, 0.0, 0.0, 0.0];
        let mut apart = 0usize;
        let mut cases = 0usize;
        for (w, h) in [(6u32, 40u32), (7, 9), (13, 31), (29, 17), (40, 6), (3, 57)] {
            for cxh in [0.07, 0.13, 0.31, 0.62, 0.77, 0.91] {
                for cyh in [0.6, 0.11, 0.37, 0.83] {
                    let r = warp_with(red, cxh, cyh);
                    let g = warp_with(green, cxh, cyh);
                    let s = ChromaticShift::new(&g, Some(&r), None, (0, 0, w, h))
                        .unwrap()
                        .unwrap();
                    let (x1, y1) = (f64::from(w - 1), f64::from(h - 1));
                    let (cx, cy) = (cxh * x1, cyh * y1);
                    let mx = cx.abs().max((x1 - cx).abs());
                    let my = cy.abs().max((y1 - cy).abs());
                    let m = mx.hypot(my);
                    assert_eq!(s.m, m, "{w}x{h} centre ({cxh}, {cyh})");
                    cases += 1;
                    if m != (mx * mx + my * my).sqrt() {
                        apart += 1;
                    }
                }
            }
        }
        assert!(
            apart > 0,
            "hypot and sqrt(mx² + my²) agree on all {cases} geometries on this platform"
        );
    }

    /// SPEC-109 AC1 (`DEC-093` item 1): for a grid of radial sets (barrel,
    /// pincushion, a quadratic `f` with one critical point, cubics with both
    /// critical points inside `[0, 1]`, a fold, a constant `f`), optical
    /// centres at the corners, the middle and off it, planes with one- and
    /// two-pixel axes and larger ones, and the whole row or a middle run of
    /// columns, [`read_row_bounds`] contains `floor(sy)` and
    /// `min(floor(sy) + 1, h − 1)` of every column of every row, by brute
    /// force with [`source_coord`]; and it is tight, within two rows of the
    /// brute-force extremes each side, so it is not the whole plane by
    /// default. Dropping the critical-point candidates (mutant 1) fails the
    /// two-critical-point sets on the 200 × 150 plane.
    #[test]
    fn row_bounds_contain_every_read() {
        let sets: [[f64; 4]; 9] = [
            [1.0, -0.05, -0.05, 0.0],
            [1.0, 0.08, 0.02, 0.0],
            [1.0, 0.4, -0.5, 0.0],
            [0.8, 2.25, -6.0, 4.0],
            [1.0, -0.6, 1.5, -1.0],
            [1.0, 0.0, -0.9, 0.0],
            [0.0, 0.0, 0.0, 0.0],
            [0.75, 0.0, 0.0, 0.0],
            [
                0.999_251_106,
                -0.061_376_512_877_263_58,
                -0.093_915_541_393_360_16,
                0.055_882_009_215_291_75,
            ],
        ];
        let centres = [(0.0, 0.0), (0.5, 0.5), (1.0, 1.0), (0.3, 0.7)];
        let planes = [
            (1u32, 1u32),
            (1, 7),
            (2, 2),
            (2, 9),
            (9, 1),
            (9, 2),
            (40, 30),
            (200, 150),
        ];
        for kr in sets {
            for (cx, cy) in centres {
                let warp = WarpRect {
                    kr,
                    kt: [0.0, 0.0],
                    cx,
                    cy,
                    planes: 1,
                };
                for (w, h) in planes {
                    let last = h - 1;
                    for cols in [(0, w - 1), (w / 4, w - 1 - w / 4)] {
                        for y in 0..h {
                            let (lo, hi) = read_row_bounds(&warp, w, h, cols, y);
                            let (mut min, mut max) = (u32::MAX, 0);
                            for x in cols.0..=cols.1 {
                                let (_, sy) = source_coord(&warp, w, h, x, y).unwrap();
                                let y0 = sy.clamp(0.0, f64::from(last)).floor() as u32;
                                let y1 = (y0 + 1).min(last);
                                min = min.min(y0);
                                max = max.max(y1);
                            }
                            let case =
                                format!("{kr:?} centre ({cx}, {cy}) {w}x{h} {cols:?} row {y}");
                            assert!(
                                lo <= min && max <= hi,
                                "{case}: [{lo}, {hi}] vs [{min}, {max}]"
                            );
                            assert!(
                                min <= lo + 2 && hi <= max + 2,
                                "{case}: [{lo}, {hi}] vs [{min}, {max}]"
                            );
                        }
                    }
                }
            }
        }
    }

    /// SPEC-109 (`DEC-093` item 1): a non-finite or tangential `W`, an empty
    /// or out-of-plane column run and a zero-height plane take the whole
    /// plane, never a panic.
    #[test]
    fn row_bounds_of_a_hostile_warp_are_the_whole_plane() {
        let base = WarpRect {
            kr: [1.0, -0.05, 0.0, 0.0],
            kt: [0.0, 0.0],
            cx: 0.5,
            cy: 0.5,
            planes: 1,
        };
        let hostile = [
            WarpRect {
                kr: [f64::NAN, 0.0, 0.0, 0.0],
                ..base
            },
            WarpRect {
                kr: [1.0, f64::INFINITY, 0.0, 0.0],
                ..base
            },
            WarpRect {
                cx: f64::NAN,
                ..base
            },
            WarpRect {
                kt: [0.001, 0.0],
                ..base
            },
            WarpRect {
                kr: [1.0, 1e308, 1e308, 1e308],
                ..base
            },
            WarpRect {
                kr: [1.0, 1e300, -1e300, 1e-300],
                ..base
            },
        ];
        for warp in hostile {
            for y in [0u32, 5, 9] {
                assert_eq!(
                    read_row_bounds(&warp, 20, 10, (0, 19), y),
                    (0, 9),
                    "{warp:?} row {y}"
                );
            }
        }
        assert_eq!(read_row_bounds(&base, 20, 10, (5, 4), 3), (0, 9));
        assert_eq!(read_row_bounds(&base, 20, 10, (0, 20), 3), (0, 9));
        assert_eq!(read_row_bounds(&base, 20, 0, (0, 19), 0), (0, 0));
        assert_eq!(read_row_bounds(&base, 0, 10, (0, 0), 0), (0, 9));
    }

    /// The brute-force read rows of row `y` over `cols`: the lowest
    /// `floor(sy)` and highest `min(floor(sy) + 1, h − 1)` of every column.
    fn brute_read_rows(warp: &WarpRect, w: u32, h: u32, cols: (u32, u32), y: u32) -> (u32, u32) {
        let last = h - 1;
        let (mut min, mut max) = (u32::MAX, 0);
        for x in cols.0..=cols.1 {
            let (_, sy) = source_coord(warp, w, h, x, y).unwrap();
            let y0 = sy.clamp(0.0, f64::from(last)).floor() as u32;
            min = min.min(y0);
            max = max.max((y0 + 1).min(last));
        }
        (min, max)
    }

    /// SPEC-109 verify (`DEC-093` item 1): a cubic `f` whose `kr3` is tiny
    /// beside `kr2` (`1 − u/2 + u² + 1e-16·u³`, the float noise a fitted
    /// quadratic can carry) has its interior critical point at `u = 1/4`.
    /// The textbook quadratic formula for the roots of `f'` cancels to
    /// `u = 0` there and drops that breakpoint, so the bound missed rows the
    /// warp reads by about ten rows on a 2000 × 1500 plane; the stable form
    /// (`c / q`) keeps it.
    #[test]
    fn row_bounds_hold_with_a_vanishing_cubic_term() {
        for kr3 in [1e-16, -1e-16, 1e-13, 1e-10, 1e-300] {
            let warp = WarpRect {
                kr: [1.0, -0.5, 1.0, kr3],
                kt: [0.0, 0.0],
                cx: 0.5,
                cy: 0.5,
                planes: 1,
            };
            let (w, h) = (2000u32, 1500u32);
            for y in (0..h).step_by(7) {
                let (lo, hi) = read_row_bounds(&warp, w, h, (0, w - 1), y);
                let (min, max) = brute_read_rows(&warp, w, h, (0, w - 1), y);
                assert!(
                    lo <= min && max <= hi,
                    "kr3 {kr3:e} row {y}: [{lo}, {hi}] vs [{min}, {max}]"
                );
            }
        }
    }

    /// SPEC-109 verify (`DEC-093` item 1): a seeded sweep of radial sets with
    /// coefficients from `1e-18` to `1e6` in magnitude and either sign,
    /// optical centres inside and outside `[0, 1]`, odd and even planes and
    /// column runs: [`read_row_bounds`] contains every read row.
    #[test]
    fn row_bounds_contain_every_read_of_a_seeded_sweep() {
        let mut state = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let mut unit = || (next() >> 11) as f64 / (1u64 << 53) as f64;
        for case in 0..3000 {
            let coefficient = |unit: &mut dyn FnMut() -> f64| {
                let pick = unit();
                if pick < 0.15 {
                    return 0.0;
                }
                let magnitude = 10f64.powf(unit() * 24.0 - 18.0);
                if unit() < 0.5 {
                    -magnitude
                } else {
                    magnitude
                }
            };
            let kr = [
                1.0 + (unit() - 0.5),
                coefficient(&mut unit),
                coefficient(&mut unit),
                coefficient(&mut unit),
            ];
            let warp = WarpRect {
                kr,
                kt: [0.0, 0.0],
                cx: unit() * 1.6 - 0.3,
                cy: unit() * 1.6 - 0.3,
                planes: 1,
            };
            let w = 1 + (unit() * 300.0) as u32;
            let h = 1 + (unit() * 300.0) as u32;
            let a = (unit() * f64::from(w)) as u32 % w;
            let b = (unit() * f64::from(w)) as u32 % w;
            let cols = (a.min(b), a.max(b));
            for y in 0..h {
                let (lo, hi) = read_row_bounds(&warp, w, h, cols, y);
                let (min, max) = brute_read_rows(&warp, w, h, cols, y);
                assert!(
                    lo <= min && max <= hi,
                    "case {case} {warp:?} {w}x{h} {cols:?} row {y}: [{lo}, {hi}] vs [{min}, {max}]"
                );
            }
        }
    }

    // ── SPEC-110: the faster CA step, bit for bit ──────────────────────────

    /// `bilinear_sample_with`'s body at `b236929`, copied verbatim, returning
    /// its taps, weights and unrounded value with the result.
    #[allow(clippy::type_complexity)]
    fn kernel_b236929(
        width: u32,
        height: u32,
        x: f64,
        y: f64,
        at: impl Fn(u32, u32) -> u16,
    ) -> ([u32; 4], [f64; 2], f64, u16) {
        let max_x = f64::from(width.saturating_sub(1));
        let max_y = f64::from(height.saturating_sub(1));
        let x = x.clamp(0.0, max_x);
        let y = y.clamp(0.0, max_y);

        let x0 = x.floor();
        let y0 = y.floor();
        let x1 = (x0 + 1.0).min(max_x);
        let y1 = (y0 + 1.0).min(max_y);
        let tx = x - x0;
        let ty = y - y0;

        let sample = |xi: f64, yi: f64| -> f64 {
            let xi = xi as u32; // clamped into [0, width-1] above; cast cannot overflow
            let yi = yi as u32; // clamped into [0, height-1] above; cast cannot overflow
            f64::from(at(xi, yi))
        };

        let v00 = sample(x0, y0);
        let v10 = sample(x1, y0);
        let v01 = sample(x0, y1);
        let v11 = sample(x1, y1);
        let v0 = v00 * (1.0 - tx) + v10 * tx;
        let v1 = v01 * (1.0 - tx) + v11 * tx;
        let v = v0 * (1.0 - ty) + v1 * ty;

        let rounded = (v + 0.5).floor().clamp(0.0, f64::from(u16::MAX));
        // `rounded` is finite and inside `[0, 65535]` by the clamp above.
        (
            [x0 as u32, x1 as u32, y0 as u32, y1 as u32],
            [tx, ty],
            v,
            rounded as u16,
        )
    }

    /// A seeded xorshift64.
    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
    }

    /// `SPEC-110` (rule-clause map, "the kernel's split"): `bilinear_taps`,
    /// the four reads and `bilinear_blend` equal `b236929`'s kernel by bits
    /// (taps, weights, the unrounded value, the result) on a seeded million
    /// coordinates over a 7 × 5 plane with `u16::MAX` samples, and on the
    /// non-finite and edge inputs; `bilinear_sample_with` (now the halves)
    /// equals it too.
    #[test]
    fn bilinear_split_equals_the_kernel() {
        let (w, h) = (7u32, 5u32);
        let mut rng = Rng(0x5eed_0110_cafe_f00d);
        let plane: Vec<u16> = (0..w * h)
            .map(|i| match i % 5 {
                0 => u16::MAX,
                1 => 0,
                _ => rng.next() as u16,
            })
            .collect();
        let at = |x: u32, y: u32| plane[(y * w + x) as usize];
        let specials = [
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            -0.0,
            0.0,
            1.0,
            2.5,
            3.0,
            3.5,
            4.0,
            4.5,
            5.0,
            6.0,
            6.5,
            7.0,
            -1.0,
            -0.5,
            1e300,
            -1e300,
            f64::MIN_POSITIVE,
            f64::EPSILON,
            1.0 - f64::EPSILON,
            4.0 - f64::EPSILON,
            6.0 - f64::EPSILON,
        ];
        let mut points: Vec<(f64, f64)> = Vec::new();
        for &x in &specials {
            for &y in &specials {
                points.push((x, y));
            }
        }
        for _ in 0..1_000_000 {
            let x = (rng.next() % 9_000) as f64 / 1_000.0 - 1.0;
            let y = (rng.next() % 7_000) as f64 / 1_000.0 - 1.0;
            let x = if rng.next().is_multiple_of(4) {
                f64::from_bits(rng.next() % 0x4020_0000_0000_0000)
            } else {
                x
            };
            points.push((x, y));
        }
        for (x, y) in points {
            let (taps, weights, v, want) = kernel_b236929(w, h, x, y, at);
            let t = bilinear_taps(w, h, x, y);
            let case = format!("({x:e}, {y:e})");
            assert_eq!([t.x0, t.x1, t.y0, t.y1], taps, "{case}: taps");
            assert_eq!(t.tx.to_bits(), weights[0].to_bits(), "{case}: tx");
            assert_eq!(t.ty.to_bits(), weights[1].to_bits(), "{case}: ty");
            let reads = (
                at(t.x0, t.y0),
                at(t.x1, t.y0),
                at(t.x0, t.y1),
                at(t.x1, t.y1),
            );
            let lerp = bilinear_lerp(reads.0, reads.1, reads.2, reads.3, t.tx, t.ty);
            assert_eq!(lerp.to_bits(), v.to_bits(), "{case}: unrounded blend");
            let got = bilinear_blend(reads.0, reads.1, reads.2, reads.3, t.tx, t.ty);
            assert_eq!(got, want, "{case}: blend");
            assert_eq!(bilinear_sample_with(w, h, x, y, at), want, "{case}: kernel");
        }
    }

    /// The camera sample of plane `c` at plane `(x, y)` in the AC1 sweep: a
    /// ramp plus a hash, over the full `u16` range, computed (no plane is
    /// allocated, so a 65,535-wide `ActiveArea` costs nothing).
    fn synthetic(x: u32, y: u32, c: usize) -> u16 {
        let hash = x
            .wrapping_mul(0x9e37_79b1)
            .wrapping_add(y.wrapping_mul(0x85eb_ca6b))
            .wrapping_add(c as u32 * 0x27d4_eb2f);
        let hash = (hash ^ (hash >> 15)).wrapping_mul(0x2c1b_3c6d);
        let ramp = x.wrapping_mul(13).wrapping_add(y.wrapping_mul(7)) as u16;
        if hash.is_multiple_of(7) {
            u16::MAX
        } else {
            ramp ^ ((hash >> 16) as u16 & 0x0fff)
        }
    }

    /// One plane's intermediates at a pixel.
    #[derive(Debug, Clone, Copy)]
    struct Trace {
        k: f64,
        source: (f64, f64),
        taps: [u32; 4],
        weights: [f64; 2],
        v: f64,
    }

    /// [`CaSamples`] over [`synthetic`] (a row's handle is the row), recording
    /// each plane's trace.
    struct Traced {
        traces: core::cell::RefCell<Vec<(usize, Trace)>>,
    }

    impl CaSamples for Traced {
        fn row(&self, r: u32) -> usize {
            r as usize
        }
        fn sample(&self, row: usize, x: u32, c: usize) -> u16 {
            synthetic(x, row as u32, c)
        }
        fn trace(&self, c: usize, k: f64, source: (f64, f64), taps: &BilinearTaps, v: f64) {
            self.traces.borrow_mut().push((
                c,
                Trace {
                    k,
                    source,
                    taps: [taps.x0, taps.x1, taps.y0, taps.y1],
                    weights: [taps.tx, taps.ty],
                    v,
                },
            ));
        }
    }

    /// `ChromaticShift::value` and `ratio` at `b236929`, copied verbatim (the
    /// table chosen by plane, `at` reading [`synthetic`]), with the kernel above:
    /// plane `c`'s trace and value at plane pixel `(x, y)`.
    fn value_b236929(s: &ChromaticShift, c: usize, x: u32, y: u32) -> Option<(Trace, u16)> {
        let table = match c {
            0 => s.tables.first(),
            2 => s.tables.get(1),
            _ => None,
        }?
        .as_ref()?
        .as_slice();
        let at = |px: u32, py: u32| synthetic(px, py, c);
        let fx = f64::from(x.wrapping_sub(s.left));
        let fy = f64::from(y.wrapping_sub(s.top));
        let dx = (fx - s.cx) / s.m;
        let dy = (fy - s.cy) / s.m;
        let sigma = dx * dx + dy * dy;
        // `ratio`, verbatim.
        let u = (sigma * CA_TABLE_INTERVALS_F64).min(CA_TABLE_INTERVALS_F64);
        let j = (u.floor() as usize).min(CA_TABLE_INTERVALS.saturating_sub(1));
        let t0 = table.get(j).copied().unwrap_or(1.0);
        let t1 = table.get(j.saturating_add(1)).copied().unwrap_or(t0);
        let k = t0 + (t1 - t0) * (u - j as f64);
        let sx = s.cx + k * (fx - s.cx);
        let sy = s.cy + k * (fy - s.cy);
        let (left, top) = (s.left, s.top);
        let (taps, weights, v, out) = kernel_b236929(s.width, s.height, sx, sy, |xi, yi| {
            at(left.saturating_add(xi), top.saturating_add(yi))
        });
        let taps = [
            left.saturating_add(taps[0]),
            left.saturating_add(taps[1]),
            top.saturating_add(taps[2]),
            top.saturating_add(taps[3]),
        ];
        Some((
            Trace {
                k,
                source: (sx, sy),
                taps,
                weights,
                v,
            },
            out,
        ))
    }

    /// One AC1 geometry: the `ActiveArea` `(left, top, width, height)`, the
    /// optical centre and green's, red's and blue's sets (`None`: equal to
    /// green's).
    struct Geometry {
        name: String,
        area: (u32, u32, u32, u32),
        centre: (f64, f64),
        green: [f64; 4],
        red: Option<[f64; 4]>,
        blue: Option<[f64; 4]>,
    }

    impl Geometry {
        fn new(
            name: &str,
            area: (u32, u32, u32, u32),
            centre: (f64, f64),
            [green, red, blue]: [Option<[f64; 4]>; 3],
        ) -> Geometry {
            Geometry {
                name: name.to_owned(),
                area,
                centre,
                green: green.expect("green"),
                red,
                blue,
            }
        }

        fn shift(&self) -> ChromaticShift {
            let warp = |kr| warp_with(kr, self.centre.0, self.centre.1);
            let (g, r, b) = (warp(self.green), self.red.map(warp), self.blue.map(warp));
            ChromaticShift::new(&g, r.as_ref(), b.as_ref(), self.area)
                .expect("admitted")
                .expect("a step")
        }
    }

    /// The rows the AC1 sweep visits on an `ActiveArea` `h` rows high with
    /// centre row `cy` (`ActiveArea`-relative): every row up to 512, else rows
    /// 0, 1, `cy` rounded down and up, the last two and 64 seeded rows.
    fn sweep_rows(h: u32, cy: f64, seed: u64) -> Vec<u32> {
        if h <= 512 {
            return (0..h).collect();
        }
        let mut rows = vec![0, 1, cy.floor() as u32, cy.ceil() as u32, h - 2, h - 1];
        let mut rng = Rng(seed | 1);
        rows.extend((0..64).map(|_| (rng.next() % u64::from(h)) as u32));
        rows.sort_unstable();
        rows.dedup();
        rows
    }

    /// AC1's comparison over one geometry: at every visited pixel of the
    /// `ActiveArea`, `resample` with the column table and without it gives,
    /// for each resampled plane, `value_b236929`'s `k`, source, taps, weights
    /// and unrounded blend by bits and its `u16`, equal to `value`'s too;
    /// green and a plane that is not resampled keep their input. Returns the
    /// pixels compared.
    fn assert_fast_path_equals_value(g: &Geometry) -> usize {
        let s = g.shift();
        let table = s.column_table();
        assert_eq!(table.len(), g.area.2 as usize, "{}: a column each", g.name);
        let (left, top, w, h) = g.area;
        let mut pixels = 0;
        for ay in sweep_rows(h, s.cy, u64::from(w) << 32 | u64::from(h)) {
            let y = top + ay;
            let row = s.row(y);
            assert!(row.inside, "{}: row {y}", g.name);
            for ax in 0..w {
                let x = left + ax;
                assert_eq!(s.active_column(x), Some(ax), "{}: column {x}", g.name);
                let want = [0usize, 2].map(|c| value_b236929(&s, c, x, y));
                for columns in [Some(table.as_slice()), None] {
                    let traced = Traced {
                        traces: core::cell::RefCell::new(Vec::new()),
                    };
                    let input = [101u16, 202, 303];
                    let got = s.resample(&traced, columns, row, ax, input);
                    let traces = traced.traces.into_inner();
                    let case = format!("{}: ({x}, {y}), table {}", g.name, columns.is_some());
                    assert_eq!(got[1], input[1], "{case}: green passes");
                    let mut seen = traces.iter();
                    for (i, c) in [(0usize, 0usize), (1, 2)] {
                        let Some((trace, out)) = want[i] else {
                            assert_eq!(got[c], input[c], "{case}: plane {c} not resampled");
                            continue;
                        };
                        let &(tc, t) = seen.next().expect("a trace per resampled plane");
                        assert_eq!(tc, c, "{case}: red before blue");
                        assert_eq!(t.k.to_bits(), trace.k.to_bits(), "{case} c{c}: k");
                        assert_eq!(
                            t.source.0.to_bits(),
                            trace.source.0.to_bits(),
                            "{case} c{c}: sx"
                        );
                        assert_eq!(
                            t.source.1.to_bits(),
                            trace.source.1.to_bits(),
                            "{case} c{c}: sy"
                        );
                        assert_eq!(t.taps, trace.taps, "{case} c{c}: taps");
                        assert_eq!(
                            t.weights[0].to_bits(),
                            trace.weights[0].to_bits(),
                            "{case} c{c}: tx"
                        );
                        assert_eq!(
                            t.weights[1].to_bits(),
                            trace.weights[1].to_bits(),
                            "{case} c{c}: ty"
                        );
                        assert_eq!(t.v.to_bits(), trace.v.to_bits(), "{case} c{c}: blend");
                        assert_eq!(got[c], out, "{case} c{c}: value");
                        assert_eq!(
                            s.value(c, x, y, |px, py| synthetic(px, py, c)),
                            Some(out),
                            "{case} c{c}: value() itself"
                        );
                    }
                    assert!(seen.next().is_none(), "{case}: no extra plane");
                }
                pixels += 1;
            }
        }
        pixels
    }

    const AC1_GREEN: [f64; 4] = [1.0, -0.05, -0.05, 0.0];
    const AC1_RED: [f64; 4] = [1.08, -0.04, -0.05, 0.01];
    const AC1_BLUE: [f64; 4] = [0.94, -0.06, -0.04, 0.0];

    /// The Leica Q2's sets (red, green, blue; `tests/leica_colour.rs`'s Q2
    /// row; the Q2 is CC0) and `ActiveArea`, and a synthetic 60 MP geometry
    /// whose sets bend the other way (`kr1 > 0`, `kr2 < 0`), chosen by hand
    /// (`PATCH-008`: no set or size read from a file without a licence).
    fn leica_geometries() -> Vec<Geometry> {
        let q2 = [
            [
                0.9996216308165431,
                -0.04787844936561948,
                -0.09821650922200259,
                0.05547169955651253,
            ],
            [
                0.999251106,
                -0.047206985980232964,
                -0.0985599100713025,
                0.055324309073773385,
            ],
            [
                0.9991769974193434,
                -0.04597953970427109,
                -0.09942464206440757,
                0.055257758618096245,
            ],
        ];
        let synthetic = [
            [
                0.996173208455913,
                0.0194126638702155,
                -0.0231189045623779,
                0.00160347221886541,
            ],
            [
                0.995528061734119,
                0.0198473021165582,
                -0.0235068719204331,
                0.00147719538094263,
            ],
            [
                0.995702446918331,
                0.0203119856047728,
                -0.0236894205172046,
                0.00128466790311812,
            ],
        ];
        [
            ("Q2", q2, 8392, 5632),
            ("synthetic 60 MP", synthetic, 9600, 6400),
        ]
        .into_iter()
        .map(|(name, [r, g, b], w, h)| {
            Geometry::new(name, (0, 0, w, h), (0.5, 0.5), [Some(g), Some(r), Some(b)])
        })
        .collect()
    }

    /// `SPEC-110` AC1: the per-row, per-column and per-pixel resample, with
    /// the column table and without, against `value` (kept as the reference)
    /// at the level of `f64` bits, on the Leica geometries (sampled rows,
    /// every column) and `tests/plane_warp.rs`'s sets on 48 × 40, whole and
    /// with the `ActiveArea` offset from the plane origin.
    #[test]
    fn ca_fast_path_equals_value_bit_for_bit() {
        let mut geometries = leica_geometries();
        let sets = [Some(AC1_GREEN), Some(AC1_RED), Some(AC1_BLUE)];
        geometries.push(Geometry::new("48 x 40", (0, 0, 48, 40), (0.5, 0.5), sets));
        geometries.push(Geometry::new(
            "48 x 40 at (3, 2)",
            (3, 2, 43, 37),
            (0.4, 0.55),
            sets,
        ));
        geometries.push(Geometry::new(
            "only blue",
            (0, 0, 48, 40),
            (0.3, 0.6),
            [Some(AC1_GREEN), None, Some(AC1_BLUE)],
        ));
        geometries.push(Geometry::new(
            "only red",
            (5, 7, 30, 20),
            (0.6, 0.3),
            [Some(AC1_GREEN), Some(AC1_RED), None],
        ));
        // A steep ratio: red's scale grows by 1e6 per unit of σ from 1.1, so
        // within a few intervals of the centre a table step `(t1 − t0)·frac`
        // is hundreds of times `t0` (a full-mantissa 1.1), and a fused ratio
        // rounds differently at many of the hundreds of pixels there. (On the
        // Leica sets a step is about 1e-6 of `t0`, and a fused ratio differs
        // only at rare rounding ties; with `t0 = 1` exactly, adding it after
        // the product's rounding is exact, so a fused ratio cannot differ.)
        geometries.push(Geometry::new(
            "steep red",
            (0, 0, 512, 512),
            (0.5, 0.5),
            [Some(AC1_GREEN), Some([1.1, 1e6, 0.0, 0.0]), Some(AC1_BLUE)],
        ));
        for g in &geometries {
            let n = assert_fast_path_equals_value(g);
            assert!(n >= g.area.2 as usize * 6, "{}: {n} pixels", g.name);
        }
    }

    /// `SPEC-110` AC2 (signal `closed-form-numeric-needs-extreme-magnitude-fixtures`):
    /// the AC1 comparison on the extreme and ill-conditioned coefficient sets
    /// and sizes. The node and rim pixels are found by a search, recorded in
    /// the assertions.
    #[test]
    fn ca_fast_path_extreme_coefficients() {
        let scaled = |k: [f64; 4], by: f64| k.map(|v| v * by);
        let one_ulp = {
            let mut k = AC1_GREEN;
            k[0] = f64::from_bits(k[0].to_bits() + 1);
            k
        };
        // q(s) = kr0 + 3·kr1·s, least at s = 1: 1 + 3·kr1 = 1e-12.
        let near_fold = [1.0, (1e-12 - 1.0) / 3.0, 0.0, 0.0];
        let slope = fold_slope_min(&warp_with(near_fold, 0.5, 0.5));
        assert!(
            slope > 0.0 && slope < 1e-11,
            "near fold: slope_min {slope:e}"
        );
        let mut geometries = vec![
            Geometry::new(
                "vanishing cubic",
                (0, 0, 48, 40),
                (0.5, 0.5),
                [
                    Some([1.0, -0.05, -0.05, 1e-16]),
                    Some([1.002, -0.05, -0.05, 0.0]),
                    Some(AC1_BLUE),
                ],
            ),
            Geometry::new(
                "one ulp",
                (0, 0, 48, 40),
                (0.3, 0.6),
                [Some(AC1_GREEN), Some(one_ulp), None],
            ),
            Geometry::new(
                "near fold",
                (0, 0, 48, 40),
                (0.5, 0.5),
                [
                    Some(near_fold),
                    Some(scaled(near_fold, 1.001)),
                    Some(scaled(near_fold, 0.999)),
                ],
            ),
            Geometry::new(
                "capped halo",
                (0, 0, 48, 8),
                (0.5, 0.5),
                [Some(AC1_GREEN), Some(scaled(AC1_GREEN, 1.4)), None],
            ),
        ];
        for (cx, cy) in [(0.5, 0.5), (0.0, 0.0), (1.0, 1.0)] {
            geometries.push(Geometry::new(
                &format!("65535 x 65535, centre ({cx}, {cy})"),
                (0, 0, 65_535, 65_535),
                (cx, cy),
                [Some(AC1_GREEN), Some(scaled(AC1_GREEN, 1.01)), None],
            ));
        }
        geometries.push(Geometry::new(
            "65535 x 65535, red 1 + 1e-9",
            (0, 0, 65_535, 65_535),
            (0.5, 0.5),
            [
                Some([1.0, 0.0, 0.0, 0.0]),
                Some([1.0 + 1e-9, 0.0, 0.0, 0.0]),
                Some([1.0 - 1e-9, 0.0, 0.0, 0.0]),
            ],
        ));
        for (w, h) in [(2, 1), (1, 2), (2, 2)] {
            for centre in [(0.5, 0.5), (0.0, 0.0), (1.0, 1.0)] {
                geometries.push(Geometry::new(
                    &format!("{w} x {h} at {centre:?}"),
                    (1, 1, w, h),
                    centre,
                    [Some(AC1_GREEN), Some(AC1_RED), Some(AC1_BLUE)],
                ));
            }
        }
        for centre in [
            (0.0, 0.0),
            (1.0, 1.0),
            (0.0, 1.0),
            (1.0, 0.0),
            (0.5, 0.0),
            (0.0, 0.5),
        ] {
            geometries.push(Geometry::new(
                &format!("48 x 40 at {centre:?}"),
                (0, 0, 48, 40),
                centre,
                [Some(AC1_GREEN), Some(AC1_RED), Some(AC1_BLUE)],
            ));
        }

        // A table node away from the centre (σ·T an exact integer, 0 < σ < 1)
        // and the rim (σ exactly 1), over small square ActiveAreas with
        // centre 0.5.
        let mut node = None;
        for n in 2u32..=64 {
            let s = Geometry::new(
                "probe",
                (0, 0, n, n),
                (0.5, 0.5),
                [Some(AC1_GREEN), Some(AC1_RED), None],
            )
            .shift();
            for ay in 0..n {
                for ax in 0..n {
                    let (c, r) = (s.column(ax), s.row(ay));
                    let sigma = c.dxx + r.dyy;
                    let u = sigma * CA_TABLE_INTERVALS_F64;
                    if node.is_none() && sigma > 0.0 && sigma < 1.0 && u == u.floor() {
                        node = Some((n, ax, ay, sigma));
                    }
                }
            }
        }
        // The rim: the corner pixel of a w × h ActiveArea, centre 0.5, where
        // σ rounds to exactly 1.
        let mut rim = None;
        'rim: for h in 2u32..=64 {
            for w in 2u32..=64 {
                let s = Geometry::new(
                    "probe",
                    (0, 0, w, h),
                    (0.5, 0.5),
                    [Some(AC1_GREEN), Some(AC1_RED), None],
                )
                .shift();
                if s.column(0).dxx + s.row(0).dyy == 1.0 {
                    rim = Some((w, h, 0, 0));
                    break 'rim;
                }
            }
        }
        let (n, ax, ay, sigma) = node.expect("a pixel on a table node");
        assert_eq!((n, ax, ay, sigma), (11, 2, 1, 0.5), "the node pixel found");
        let s = Geometry::new(
            "node",
            (0, 0, n, n),
            (0.5, 0.5),
            [Some(AC1_GREEN), Some(AC1_RED), None],
        )
        .shift();
        assert_eq!(
            ChromaticShift::interval(s.column(ax), s.row(ay)),
            (2048, 0.0)
        );
        let (rw, rh, rx, ry) = rim.expect("a pixel with σ = 1");
        assert_eq!((rw, rh, rx, ry), (5, 2, 0, 0), "the rim pixel found");
        let s = Geometry::new(
            "rim",
            (0, 0, rw, rh),
            (0.5, 0.5),
            [Some(AC1_GREEN), Some(AC1_RED), None],
        )
        .shift();
        assert_eq!(
            ChromaticShift::interval(s.column(rx), s.row(ry)),
            (CA_TABLE_INTERVALS - 1, 1.0)
        );
        geometries.push(Geometry::new(
            "node",
            (0, 0, n, n),
            (0.5, 0.5),
            [Some(AC1_GREEN), Some(AC1_RED), Some(AC1_BLUE)],
        ));
        geometries.push(Geometry::new(
            "rim",
            (0, 0, rw, rh),
            (0.5, 0.5),
            [Some(AC1_GREEN), Some(AC1_RED), Some(AC1_BLUE)],
        ));

        for g in &geometries {
            let n = assert_fast_path_equals_value(g);
            assert!(n > 0, "{}", g.name);
        }
        let capped = geometries
            .iter()
            .find(|g| g.name == "capped halo")
            .expect("capped");
        assert_eq!(
            capped.shift().halo(),
            8,
            "the halo is capped at the ActiveArea's height"
        );
    }

    /// `SPEC-110` verify: the AC1 comparison on magnitudes and shapes the
    /// design's list leaves out. A red set whose ratio overflows (`t1 − t0` is
    /// `∞ − ∞`, so `k` is NaN at most pixels), one at the bottom of the
    /// subnormals (`k` about `5e-324`, every source at the centre), a negative
    /// ratio (the source mirrored through the centre and clamped), a tiny
    /// `kr1` beside `kr0 = 1`, optical centres off the frame and off-centre on
    /// a full-size Leica `ActiveArea`, one-pixel-wide and one-pixel-high
    /// `ActiveArea`s 65,535 long, odd sizes, and an `ActiveArea` whose origin
    /// sits a few pixels below `u32::MAX` (every tap saturates). Each is
    /// admitted by `ChromaticShift::new` and equal to `value` by bits,
    /// with the column table and without.
    #[test]
    fn verify_ca_fast_path_hostile_magnitudes() {
        let sets = |red: [f64; 4]| [Some(AC1_GREEN), Some(red), Some(AC1_BLUE)];
        let near_max = u32::MAX - 8;
        let q2 = leica_geometries()
            .into_iter()
            .find(|g| g.name == "Q2")
            .expect("Q2");
        let mut geometries = vec![
            Geometry::new(
                "overflowing ratio",
                (0, 0, 48, 40),
                (0.5, 0.5),
                sets([1e308, 1e308, 1e308, 1e308]),
            ),
            Geometry::new(
                "subnormal ratio",
                (0, 0, 48, 40),
                (0.3, 0.7),
                sets([5e-324, 0.0, 0.0, 0.0]),
            ),
            Geometry::new(
                "negative ratio",
                (2, 1, 45, 37),
                (0.5, 0.5),
                sets([-1.0, 0.0, 0.0, 0.0]),
            ),
            Geometry::new(
                "tiny kr1",
                (0, 0, 48, 40),
                (0.5, 0.5),
                [
                    Some([1.0, 0.0, 0.0, 0.0]),
                    Some([1.0, 1e-300, 0.0, 0.0]),
                    Some([1.0, -1e-15, 0.0, 0.0]),
                ],
            ),
            Geometry::new(
                "centre off the frame",
                (0, 0, 47, 39),
                (2.5, -1.5),
                sets(AC1_RED),
            ),
            Geometry::new("1 x 65535", (0, 0, 1, 65_535), (0.5, 0.5), sets(AC1_RED)),
            Geometry::new("65535 x 1", (0, 0, 65_535, 1), (0.5, 0.5), sets(AC1_RED)),
            Geometry::new("3 x 7 odd", (1, 2, 3, 7), (0.13, 0.87), sets(AC1_RED)),
            Geometry::new(
                "origin near u32::MAX",
                (near_max, near_max, 5, 6),
                (0.2, 0.9),
                sets(AC1_RED),
            ),
            Geometry::new(
                "Q2 off-centre",
                q2.area,
                (0.13, 0.87),
                [q2.green.into(), q2.red, q2.blue],
            ),
        ];
        geometries.push(Geometry::new(
            "Q2 corner centre",
            q2.area,
            (1.0, 0.0),
            [q2.green.into(), q2.red, q2.blue],
        ));
        let mut nan_k = 0usize;
        let s = geometries[0].shift();
        for ay in 0..40 {
            for ax in 0..48 {
                let row = s.row(ay);
                let interval = ChromaticShift::interval(s.column(ax), row);
                if let [Some(t), _] = s.tables() {
                    nan_k +=
                        usize::from(ChromaticShift::ratio_at(t, interval.0, interval.1).is_nan());
                }
            }
        }
        assert!(nan_k > 0, "the overflowing set makes some k NaN");
        for g in &geometries {
            let n = assert_fast_path_equals_value(g);
            assert!(n > 0, "{}", g.name);
        }
    }
}
