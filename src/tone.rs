//! Tone curve and the three output encoders (`SPEC-019`, `DEC-025`).
//!
//! `develop::develop_into` produces a **scene-linear `u16`** image (`DEC-018`).
//! That is the image; it is not yet the representation a consumer displays. A
//! scene-linear image shown directly is far too dark — the display path needs
//! the output colour space's transfer function. This module is that additive
//! layer, and it does **not** reopen `DEC-018`: `develop_into` is untouched.
//!
//! # The curve — the sRGB OETF, and why
//!
//! The measured Leica Q2 Monochrom frame carries **no** profile tone curve
//! (`SPEC-019` Context: no `ProfileToneCurve`, `LinearizationTable`,
//! `TransferFunction` or `RenderingIntent`; `PhotometricInterpretation =
//! Linear Raw`, one sample). The only transfer between the scene-linear plane
//! and the display-referred sRGB reference (`dnglab analyze --srgb`,
//! `docs/oracle-contract.md`) is therefore the output space's own transfer
//! function: the **sRGB OETF** (opto-electronic transfer function, IEC
//! 61966-2-1). Honouring a per-file profile/linearization curve is the next
//! wave (`SPEC-019` Non-Goals) — there is none here to honour. See `DEC-025`.
//!
//! # The representations
//!
//! - [`to_linear_f32_into`] — **scene-linear** `f32` in `[0.0, 1.0]`. The tone
//!   curve is **not** applied; this is `develop_into`'s own value rescaled
//!   (`v / 65535.0`).
//! - [`encode_srgb16_into`] — **display-referred** 16-bit sRGB `u16`, directly
//!   comparable to `dnglab analyze --srgb`'s 16-bit sRGB PNM.
//! - [`encode_srgb8_into`] — **display-referred** 8-bit sRGB `u8`.
//! - [`tone_map_f32_into`] — **display-linear** `f32` in `[0.0, 1.0]` from
//!   **scene-linear** `f32` of any magnitude (`SPEC-101`, `DEC-089`): the
//!   unclamped plane [`crate::color::srgb_linear_plane_f32_into`] emits
//!   (`DEC-079`) rolls off through [`ToneMapCurve::ExtendedReinhard`] or
//!   [`ToneMapCurve::Hable`] (`SPEC-127`, `DEC-107`) instead of clipping at
//!   white. Hable's constants A to F are tunable through
//!   [`ToneMapOptions::hable`] (`SPEC-130`, `DEC-108`).
//! - [`encode_srgb16_from_f32_into`] / [`encode_srgb8_from_f32_into`] —
//!   **display-referred** 16-bit / 8-bit sRGB from **display-linear** `f32`,
//!   such as [`tone_map_f32_into`]'s output (`SPEC-128`, `DEC-105`): each
//!   sample is quantised to `u16` full scale by round half up in `f64`, then
//!   looked up in the same committed tables the `u16` encoders use.
//!
//! # Determinism — two bases (`AC4`/`AC7`, `DEC-002`, `DEC-089`)
//!
//! The sRGB mapping is a committed, generated const lookup table
//! (`crate::tone_table`, produced by `examples/gen-tone-table.rs`). The
//! library runs **no** `powf`/`exp`/`ln` on the encode path — it does an
//! integer lookup — and `to_linear_f32_into` is a single IEEE division. The
//! transcendental runs exactly once, in the generator, producing committed
//! bytes that are byte-identical on macOS and Linux. The encoders'
//! determinism follows from the committed integer table, not from matching a
//! runtime float; the tone map's follows from basic `f64` operations
//! (`+ − × ÷`, no fused multiply-add, one cast to `f32`), for both curves, as
//! the colour path's does (`DEC-033`, `DEC-089`, `DEC-107`, `DEC-108`). The `f32` encoders' quantiser is one exact
//! `f64` product and one rounding before the integer lookup (`DEC-105`).
//! [`TONE_MAP_VERSION`] names the tone map's arithmetic and the `f32`
//! encoders' quantiser.
//!
//! # Caller-owned buffers (`DEC-016`)
//!
//! Each encoder writes a `dst` the caller owns and sized, exactly as
//! `plane::unpack_into` / `develop::develop_into` do. Every function here
//! checks its preconditions before it writes anything, and reports a failed
//! one as a typed error, never a panic (`no-panics-on-untrusted-input`). Each
//! checks the length: a `dst` whose length does not equal the source returns
//! [`Error::OutputBufferWrongLength`]. The length is not the only check. The
//! `f32` encoders also refuse non-finite input
//! ([`Error::NonFiniteSrgbEncodeInput`]), and [`tone_map_f32_into`] refuses bad
//! options and non-finite input; each function's `# Errors` section gives its
//! order. On any refusal `dst` is not written (`SPEC-128/FU-1`).

use crate::tone_table::{SRGB_ENCODE_16, SRGB_ENCODE_8};
use crate::Error;

/// Error unless `dst` holds exactly as many elements as the `linear` source.
///
/// Every function in this module checks the length before writing into the
/// caller's buffer; a mismatch is reported, never panicked on. It is not the
/// only precondition: the `f32` paths also check their input (and the tone map
/// its options) before the first write (`SPEC-128/FU-1`).
fn require_matching_length(expected: usize, actual: usize) -> Result<(), Error> {
    if expected != actual {
        return Err(Error::OutputBufferWrongLength { expected, actual });
    }
    Ok(())
}

/// Scene-linear `f32` in `[0.0, 1.0]`: `dst[i] = linear[i] / 65535.0`.
///
/// The tone curve is **not** applied — this is `develop_into`'s scene-linear
/// `u16` output rescaled to `[0.0, 1.0]`, nothing more (`AC1`). `0 → 0.0`,
/// `65535 → 1.0`. The division is the only arithmetic and is IEEE-deterministic
/// (`65535.0` is exactly representable in `f32`), so the output is
/// byte-identical across platforms.
///
/// # Errors
///
/// [`Error::OutputBufferWrongLength`] if `dst.len() != linear.len()`.
pub fn to_linear_f32_into(linear: &[u16], dst: &mut [f32]) -> Result<(), Error> {
    require_matching_length(linear.len(), dst.len())?;
    for (out, &sample) in dst.iter_mut().zip(linear.iter()) {
        *out = f32::from(sample) / 65535.0;
    }
    Ok(())
}

/// Display-referred 16-bit sRGB `u16` via the committed `SRGB_ENCODE_16`
/// table (`AC2`).
///
/// `0 → 0`, `65535 → 65535`; monotonic non-decreasing across the full domain;
/// within ±1 of the analytic sRGB OETF (`tests/tone_oracle.rs`, `AC5`).
/// Directly comparable to `dnglab analyze --srgb`'s 16-bit sRGB PNM.
///
/// # Errors
///
/// [`Error::OutputBufferWrongLength`] if `dst.len() != linear.len()`.
pub fn encode_srgb16_into(linear: &[u16], dst: &mut [u16]) -> Result<(), Error> {
    require_matching_length(linear.len(), dst.len())?;
    for (out, &sample) in dst.iter_mut().zip(linear.iter()) {
        // `sample` is a `u16`, so `usize::from(sample)` is always in
        // `0..=65535` — in bounds for a `[_; 65536]` table. `.get()` keeps the
        // path total without `indexing_slicing`; the `0` fallback is
        // unreachable and exists only to stay panic-free.
        *out = SRGB_ENCODE_16
            .get(usize::from(sample))
            .copied()
            .unwrap_or(0);
    }
    Ok(())
}

/// Display-referred 8-bit sRGB `u8` via the committed `SRGB_ENCODE_8` table
/// (`AC3`).
///
/// `0 → 0`, `65535 → 255`; monotonic non-decreasing; within ±1 of the analytic
/// sRGB OETF (`tests/tone_oracle.rs`, `AC5`); the 8-bit rounding of the same
/// curve [`encode_srgb16_into`] encodes.
///
/// # Errors
///
/// [`Error::OutputBufferWrongLength`] if `dst.len() != linear.len()`.
pub fn encode_srgb8_into(linear: &[u16], dst: &mut [u8]) -> Result<(), Error> {
    require_matching_length(linear.len(), dst.len())?;
    for (out, &sample) in dst.iter_mut().zip(linear.iter()) {
        *out = SRGB_ENCODE_8.get(usize::from(sample)).copied().unwrap_or(0);
    }
    Ok(())
}

/// The tone map's arithmetic version (`SPEC-101`, `DEC-089` §3).
///
/// Bumped by any change to a curve's arithmetic, operation order or constants
/// (including a curve's default white point), and the `f32` encoders'
/// quantiser (`SPEC-128`, `DEC-105`), so a caller storing tone-mapped or
/// encoded output can tell two versions apart. The committed determinism hashes
/// (`tests/determinism.rs`) are recorded at this version.
pub const TONE_MAP_VERSION: &str = "1";

/// The smallest accepted [`ToneMapOptions::exposure`] and
/// [`ToneMapOptions::white_point`]: `2^-24`, inclusive (`DEC-089` §4).
///
/// At this white point `w * w` is `2^-48`, a normal `f64`, so the curve never
/// divides by a subnormal or zero.
pub const TONE_MAP_PARAM_MIN: f64 = 1.0 / 16_777_216.0;

/// The largest accepted [`ToneMapOptions::exposure`] and
/// [`ToneMapOptions::white_point`]: `2^24`, inclusive (`DEC-089` §4).
///
/// `f32::MAX * 2^24` and `(2^24)^2` are finite in `f64`, so no intermediate of
/// the curve is infinite or NaN.
pub const TONE_MAP_PARAM_MAX: f64 = 16_777_216.0;

/// The curve [`tone_map_f32_into`] applies (`DEC-089`). `#[non_exhaustive]`:
/// a later curve is additive.
///
/// Named `ToneMapCurve`, not `ToneCurve`, because `DEC-025` already calls the
/// sRGB OETF this module's encoders apply "the tone curve".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum ToneMapCurve {
    /// Reinhard et al.'s extended operator: "Photographic Tone Reproduction
    /// for Digital Images", University of Utah UUCS-02-01 (SIGGRAPH 2002),
    /// §3.1, Eq. 4, `Ld = L·(1 + L/L_white²) / (1 + L)`, with `L_white` the
    /// [`ToneMapOptions::white_point`] (default 4.0, two stops above diffuse
    /// white).
    ///
    /// Applied to each sample independently, every channel alike. Eq. 4 is
    /// stated for luminance, so per-channel mapping is a recorded deviation
    /// (`DEC-089` §6): bright saturated colours desaturate toward white.
    ///
    /// With `e` the exposure and `w` the white point, per sample `x`, in this
    /// order, in `f64` with one final cast to `f32`:
    ///
    /// ```text
    /// if x <= 0.0 -> +0.0
    /// l = f64::from(x) * e
    /// if l >= w   -> 1.0
    /// y = (l * (1.0 + l / (w * w))) / (1.0 + l)
    /// out = y as f32
    /// ```
    ///
    /// The output is in `[0, 1]` and non-decreasing in `x`. With `w = 1.0`
    /// the curve is the identity on `[0, 1]`, bit for bit, and clips above.
    /// A GPU `f32` port matches within a tolerance it chooses, not bit for
    /// bit, and that tolerance must be at least 3 ulps: the same formula in
    /// `f32` differs by up to 3 ulps, measured over every non-negative finite
    /// `f32` (8,325,378 inputs differ at the defaults, about 6.8M at white
    /// point 11.2, about 8.3M at exposure 2; `SPEC-101/FU-1`).
    #[default]
    ExtendedReinhard,
    /// John Hable's Uncharted 2 filmic operator, from
    /// "Filmic Tonemapping Operators", filmicworlds.com, 5 May 2010
    /// (`SPEC-127`, `DEC-107`):
    ///
    /// ```text
    /// h(x) = ((x*(A*x + C*B) + D*E) / (x*(A*x + B) + D*F)) - E/F
    /// ```
    ///
    /// with the post's constants `A = 0.15` (shoulder strength),
    /// `B = 0.50` (linear strength), `C = 0.10` (linear angle),
    /// `D = 0.20` (toe strength), `E = 0.02` (toe numerator),
    /// `F = 0.30` (toe denominator) and linear white `W = 11.2`, normalised by
    /// its value at the white point, so the white point maps to 1.0. `W` is
    /// the shared [`ToneMapOptions::white_point`], default 11.2. These
    /// constants are the default [`ToneMapOptions::hable`]; any other
    /// accepted set is evaluated in the general form [`tone_map_f32_into`]
    /// documents (`SPEC-130`, `DEC-108`).
    ///
    /// The literal form subtracts `E/F` from a quotient that tends to `E/F`
    /// as `x` goes to 0, so it cancels near zero: at `1e-30` it gives 0,
    /// where the curve gives about `3.8e-31`. Over a common
    /// denominator the `D*E*F` and `E*D*F` terms cancel exactly, and with the
    /// constants above, multiplied through by 1000, every coefficient is an
    /// integer. This library evaluates that algebraically equal form:
    ///
    /// ```text
    /// h(t) = (t * (42.0 * t + 5.0)) / (t * (45.0 * t + 150.0) + 18.0)
    /// ```
    ///
    /// With `e` the exposure and `w` the white point, per sample `x`, in this
    /// order, in `f64` with one final cast to `f32`:
    ///
    /// ```text
    /// if x <= 0.0 -> +0.0
    /// l = f64::from(x) * e
    /// if l >= w   -> 1.0
    /// out = (h(l) / h(w)) as f32
    /// ```
    ///
    /// The post's shader around the operator is not part of the curve: its
    /// `ExposureBias = 2.0` (use [`ToneMapOptions::exposure`]), its `16.0`
    /// scale of the input, and its `pow(color, 1/2.2)` display gamma (encode
    /// with [`encode_srgb16_from_f32_into`] or [`encode_srgb8_from_f32_into`]
    /// instead). Applied per channel, as extended Reinhard is (`DEC-089` §6).
    /// The output is in `[0, 1]` and non-decreasing in `x`. A GPU `f32` port
    /// matches within a tolerance it chooses, not bit for bit.
    Hable,
}

impl ToneMapCurve {
    /// The white point used when [`ToneMapOptions::white_point`] is `None`:
    /// 4.0 for [`ToneMapCurve::ExtendedReinhard`] (`DEC-089` §4) and 11.2 for
    /// [`ToneMapCurve::Hable`] (`DEC-107` §1).
    #[must_use]
    pub const fn default_white_point(self) -> f64 {
        match self {
            ToneMapCurve::ExtendedReinhard => 4.0,
            ToneMapCurve::Hable => 11.2,
        }
    }
}

/// The six constants of [`ToneMapCurve::Hable`] (`SPEC-130`, `DEC-108`),
/// with the names Hable's 2010 post gives them.
///
/// `#[non_exhaustive]` (`DEC-058`): build one from [`Default`] and set the
/// fields. The default is the post's set, and [`ToneMapOptions::default`]
/// carries it.
///
/// | Field | Post's name | Default | Accepted |
/// |---|---|---|---|
/// | `a` | A, shoulder strength | `0.15` | finite, `2^-24..=2^24` |
/// | `b` | B, linear strength | `0.50` | finite, `2^-24..=2^24` |
/// | `c` | C, linear angle | `0.10` | finite, `2^-24..=1` |
/// | `d` | D, toe strength | `0.20` | finite, `2^-24..=2^24` |
/// | `e` | E, toe numerator | `0.02` | finite, `0..=2^24` (`-0.0` acts as `0.0`) |
/// | `f` | F, toe denominator | `0.30` | finite, `2^-24..=2^24` |
///
/// and jointly `E < F·C`, with `F·C` the `f64` product. The white point `W`
/// is not here: it is the shared [`ToneMapOptions::white_point`].
///
/// # Why these ranges
///
/// Over a common denominator the operator is `N(t) / (F·G(t))` with
/// `N(t) = t(p·t + q)`, `G(t) = t(A·t + B) + D·F`, `p = (F − E)·A` and
/// `q = (F·C − E)·B`. With A, B, D and F positive, `G > 0` for `t ≥ 0`, and
/// the derivative has the sign of `(pB − qA)·t² + 2pDF·t + qDF`. `E < F·C`
/// makes the constant term positive, and `C ≤ 1` makes the leading
/// coefficient `ABF(1 − C)` non-negative (and `p` positive), so every
/// coefficient is non-negative and the curve is strictly increasing from 0 on
/// all of `t ≥ 0`, at every exposure and white point. The magnitude bounds
/// keep every intermediate a normal finite `f64`. A set outside these ranges
/// is refused with [`Error::InvalidHableConstant`], checked in the order A, B,
/// C, D, E, F and then `E < F·C` (which names `'E'`), and only when the curve
/// is [`ToneMapCurve::Hable`].
///
/// # Which arithmetic
///
/// At exactly the defaults (all six fields equal) the curve is `DEC-107`'s
/// integer form, unchanged, so Hable's default output is the one `SPEC-127`
/// ships. Every other set takes the general form [`tone_map_f32_into`]
/// documents, with `F·C` computed exactly. The two forms are each within 1
/// `f32` ulp of the exact operator but are not bit-identical: a set one `f64`
/// ulp away from the defaults takes the general form and may differ from the
/// default output by 1 ulp on some inputs.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct HableConstants {
    /// A, shoulder strength. Default `0.15`; finite, in
    /// [`TONE_MAP_PARAM_MIN`]`..=`[`TONE_MAP_PARAM_MAX`].
    pub a: f64,
    /// B, linear strength. Default `0.50`; finite, in
    /// [`TONE_MAP_PARAM_MIN`]`..=`[`TONE_MAP_PARAM_MAX`].
    pub b: f64,
    /// C, linear angle. Default `0.10`; finite, in
    /// [`TONE_MAP_PARAM_MIN`]`..=1.0`.
    pub c: f64,
    /// D, toe strength. Default `0.20`; finite, in
    /// [`TONE_MAP_PARAM_MIN`]`..=`[`TONE_MAP_PARAM_MAX`].
    pub d: f64,
    /// E, toe numerator. Default `0.02`; finite, in
    /// `0.0..=`[`TONE_MAP_PARAM_MAX`], and below `F·C`.
    pub e: f64,
    /// F, toe denominator. Default `0.30`; finite, in
    /// [`TONE_MAP_PARAM_MIN`]`..=`[`TONE_MAP_PARAM_MAX`].
    pub f: f64,
}

impl Default for HableConstants {
    fn default() -> Self {
        HableConstants {
            a: 0.15,
            b: 0.50,
            c: 0.10,
            d: 0.20,
            e: 0.02,
            f: 0.30,
        }
    }
}

/// The options of [`tone_map_f32_into`] (`DEC-089` §1, §4).
///
/// `#[non_exhaustive]` (`DEC-058`): build one from [`Default`] and set the
/// fields. The default is extended Reinhard, exposure 1.0, the curve's own
/// white point and Hable's published constants.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct ToneMapOptions {
    /// The curve. Default [`ToneMapCurve::ExtendedReinhard`].
    pub curve: ToneMapCurve,
    /// A linear multiplier applied to each sample before the curve (the
    /// paper's `a / L̄w` of Eq. 2, supplied by the caller; there is no
    /// auto-exposure). Must be finite and in
    /// [`TONE_MAP_PARAM_MIN`]`..=`[`TONE_MAP_PARAM_MAX`]. Default 1.0.
    pub exposure: f64,
    /// The exposed input level that maps to 1.0, for every curve (`L_white`
    /// of Eq. 4 for extended Reinhard). `Some(w)` must be in
    /// [`TONE_MAP_PARAM_MIN`]`..=`[`TONE_MAP_PARAM_MAX`]. Default `None`: the
    /// curve's own [`ToneMapCurve::default_white_point`], so switching the
    /// curve switches the default.
    pub white_point: Option<f64>,
    /// Hable's constants A to F (`SPEC-130`, `DEC-108`). Read, and checked,
    /// only by [`ToneMapCurve::Hable`]; extended Reinhard ignores them.
    /// Default [`HableConstants::default`], the 2010 post's set.
    pub hable: HableConstants,
}

impl Default for ToneMapOptions {
    fn default() -> Self {
        ToneMapOptions {
            curve: ToneMapCurve::ExtendedReinhard,
            exposure: 1.0,
            white_point: None,
            hable: HableConstants::default(),
        }
    }
}

/// Whether `value` is an accepted exposure or white point: finite and in the
/// closed range `[TONE_MAP_PARAM_MIN, TONE_MAP_PARAM_MAX]`.
fn tone_map_param_in_range(value: f64) -> bool {
    value.is_finite() && (TONE_MAP_PARAM_MIN..=TONE_MAP_PARAM_MAX).contains(&value)
}

/// Extended Reinhard for one sample, in `DEC-089` §3's exact operation order.
/// The committed determinism hashes pin this order: do not rearrange it.
fn extended_reinhard(x: f32, e: f64, w: f64) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    let l = f64::from(x) * e;
    if l >= w {
        return 1.0;
    }
    let y = (l * (1.0 + l / (w * w))) / (1.0 + l);
    y as f32
}

/// Hable's operator in `DEC-107` §3's cancellation-free form,
/// `h(t) = (t * (42.0 * t + 5.0)) / (t * (45.0 * t + 150.0) + 18.0)`. The
/// committed determinism hashes pin this operation order: do not rearrange it,
/// and do not "simplify" it back to the post's literal form, which cancels
/// near zero.
fn hable_h(t: f64) -> f64 {
    (t * (42.0 * t + 5.0)) / (t * (45.0 * t + 150.0) + 18.0)
}

/// Veltkamp's split of `a` into a high half of at most 26 significant bits
/// and the exact remainder, by `2^27 + 1` (`DEC-108` §4).
fn split(a: f64) -> (f64, f64) {
    let c = 134_217_729.0 * a;
    let hi = c - (c - a);
    (hi, a - hi)
}

/// Dekker's exact product (1971), in basic operations only (`DEC-108` §4):
/// `(a * b, lo)` with `a * b + lo` equal to the real product exactly, for
/// every accepted `F` and `C`. Do not replace it with `mul_add`, and do not
/// rearrange it: the tuned determinism hashes pin this operation order.
fn two_product(a: f64, b: f64) -> (f64, f64) {
    let (ah, al) = split(a);
    let (bh, bl) = split(b);
    let p = a * b;
    (p, ((ah * bh - p) + ah * bl + al * bh) + al * bl)
}

/// Whether `value` is finite and in the closed range `[lo, hi]`.
fn in_closed_range(value: f64, lo: f64, hi: f64) -> bool {
    value.is_finite() && (lo..=hi).contains(&value)
}

/// `DEC-108` §2's checks, in its order: A, B, C, D, E, F against their own
/// ranges, then the joint `E < F·C` with the `f64` product. The first failure
/// is returned.
fn check_hable_constants(k: &HableConstants) -> Result<(), Error> {
    for (constant, value, lo, hi) in [
        ('A', k.a, TONE_MAP_PARAM_MIN, TONE_MAP_PARAM_MAX),
        ('B', k.b, TONE_MAP_PARAM_MIN, TONE_MAP_PARAM_MAX),
        ('C', k.c, TONE_MAP_PARAM_MIN, 1.0),
        ('D', k.d, TONE_MAP_PARAM_MIN, TONE_MAP_PARAM_MAX),
        ('E', k.e, 0.0, TONE_MAP_PARAM_MAX),
        ('F', k.f, TONE_MAP_PARAM_MIN, TONE_MAP_PARAM_MAX),
    ] {
        if !in_closed_range(value, lo, hi) {
            return Err(Error::InvalidHableConstant { constant, value });
        }
    }
    // Every field is finite here, so `>=` is the exact negation of `<`.
    if k.e >= k.f * k.c {
        return Err(Error::InvalidHableConstant {
            constant: 'E',
            value: k.e,
        });
    }
    Ok(())
}

/// The general form's once-per-call coefficients (`DEC-108` §4), for a
/// constant set other than the defaults.
struct HableGeneral {
    p: f64,
    q: f64,
    a: f64,
    b: f64,
    df: f64,
}

impl HableGeneral {
    /// `p = (F - E) * A`, `q = ((fch - E) + fcl) * B` with
    /// `(fch, fcl) = two_product(F, C)`, and `df = D * F`, in that order.
    fn new(k: &HableConstants) -> Self {
        let p = (k.f - k.e) * k.a;
        let (fch, fcl) = two_product(k.f, k.c);
        let q = ((fch - k.e) + fcl) * k.b;
        let df = k.d * k.f;
        HableGeneral {
            p,
            q,
            a: k.a,
            b: k.b,
            df,
        }
    }

    /// `g(t) = (t * (p * t + q)) / (t * (A * t + B) + df)`: `F` times the
    /// operator. The committed tuned hashes pin this operation order: do not
    /// rearrange it, and do not contract it to `mul_add`, which moves outputs.
    fn g(&self, t: f64) -> f64 {
        (t * (self.p * t + self.q)) / (t * (self.a * t + self.b) + self.df)
    }
}

/// Hable at a tuned constant set for one sample, in `DEC-107` §3's order with
/// the general form's `g`. `gw` is `general.g(w)`, computed once per call.
fn hable_tuned(x: f32, e: f64, w: f64, general: &HableGeneral, gw: f64) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    let l = f64::from(x) * e;
    if l >= w {
        return 1.0;
    }
    (general.g(l) / gw) as f32
}

/// Hable for one sample, in `DEC-107` §3's exact order. `hw` is `hable_h(w)`,
/// computed once per call.
fn hable(x: f32, e: f64, w: f64, hw: f64) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    let l = f64::from(x) * e;
    if l >= w {
        return 1.0;
    }
    (hable_h(l) / hw) as f32
}

/// Tone map scene-linear `f32` into display-linear `f32` in `[0, 1]`
/// (`SPEC-101`, `DEC-089`).
///
/// Every finite sample, of any sign and magnitude, is mapped through
/// `options.curve`. The output is display-linear, not yet encoded: an sRGB
/// encode follows for display.
///
/// # The curve, exactly
///
/// With `e = options.exposure` and
/// `w = options.white_point.unwrap_or(options.curve.default_white_point())`,
/// extended Reinhard (Reinhard et al. 2002, Eq. 4) maps each sample `x` in
/// this operation order, in `f64` basic operations (no fused multiply-add, no
/// transcendental), with one final cast to `f32`:
///
/// ```text
/// if x <= 0.0 -> +0.0
/// l = f64::from(x) * e
/// if l >= w   -> 1.0
/// y = (l * (1.0 + l / (w * w))) / (1.0 + l)
/// out = y as f32
/// ```
///
/// The constants are `1.0`, the default `e = 1.0` and the default `w = 4.0`.
/// No clamp follows the formula: below `w`, `y` stays below 1.0 in `f64`,
/// but the cast can round it to exactly 1.0 just below `w` (at the defaults,
/// the largest `f32` below 4.0 gives 1.0). So the output never exceeds 1.0
/// and reaches it at or just below `w`. A GPU `f32` port matches within a
/// tolerance it must choose, not bit for bit.
///
/// [`ToneMapCurve::Hable`] (Hable 2010, `DEC-107`) maps each sample `x` in
/// this operation order, also in `f64` basic operations with one final cast,
/// with the default `w = 11.2`:
///
/// ```text
/// h(t) = (t * (42.0 * t + 5.0)) / (t * (45.0 * t + 150.0) + 18.0)
///
/// if x <= 0.0 -> +0.0
/// l = f64::from(x) * e
/// if l >= w   -> 1.0
/// out = (h(l) / h(w)) as f32
/// ```
///
/// `h` is the post's operator over a common denominator, free of the literal
/// form's cancellation near zero; `h(w)` is computed once per call. That is
/// the rule at the default [`ToneMapOptions::hable`]. At any other
/// [`HableConstants`] (`SPEC-130`, `DEC-108`), with `A` to `F` its fields,
/// once per call, in `f64` basic operations in this order:
///
/// ```text
/// split(a)          = (hi, a - hi)   with c = 134217729.0 * a and hi = c - (c - a)
/// two_product(a, b) = (a * b, ((ah * bh - a * b) + ah * bl + al * bh) + al * bl)
///                     with (ah, al) = split(a), (bh, bl) = split(b)
///
/// p          = (F - E) * A
/// (fch, fcl) = two_product(F, C)
/// q          = ((fch - E) + fcl) * B
/// df         = D * F
/// g(t)       = (t * (p * t + q)) / (t * (A * t + B) + df)
/// ```
///
/// and per sample the same steps with `g` for `h`:
/// `out = (g(l) / g(w)) as f32`. `g` is `F` times the operator, which cancels
/// in the ratio; `two_product(F, C)` is Dekker's exact product, so
/// `F·C − E` does not cancel when `E` is close to `F·C`. Unlike the integer
/// form, this form is not blind to fused multiply-add: contracting it moves
/// outputs, so none is used. There is no built-in exposure bias.
///
/// Below `w` the exact curve is below 1.0, since the operator is strictly
/// increasing at every accepted set, but the `f64` ratio and the cast can
/// round it to exactly 1.0 there. At the defaults that happens only just
/// below `w` (`11.2f32`, which is below the `f64` 11.2, gives 1.0). At an
/// accepted set whose shoulder flattens well before `w` it happens on many
/// inputs below `w`, and those 1.0s are the correctly rounded curve. No
/// output above 1.0 was found over every non-negative finite `f32` at the
/// constant sets the design and the verify measured.
///
/// - `white_point = Some(1.0)` is the identity on `[0, 1]`, bit for bit, and
///   clips everything above 1.0 to 1.0.
/// - Negatives and `-0.0` map to `+0.0`. That clamp is the only gamut
///   handling; NaN and ±inf are refused, never mapped.
///
/// # Scale convention
///
/// The curve treats 1.0 as SDR (diffuse) white, the scRGB convention.
/// irradiance's own [`crate::color::srgb_linear_plane_f32_into`] puts 1.0 at
/// the sensor's white level, the clip point, and a RAW capture's diffuse white
/// usually sits below that, so a caller of that plane places diffuse white
/// with `exposure`.
///
/// # Every sample, independently
///
/// Every sample is mapped, so an interleaved alpha channel would be tone
/// mapped too: pass colour channels only. Output depends on each sample
/// alone, so mapping the input in any slices (row bands, say) gives output
/// bit-identical to mapping it whole. A refusal's index is relative to the
/// slice passed.
///
/// # Errors
///
/// Checked in this order; on any refusal `dst` is not written:
///
/// 1. [`Error::InvalidToneMapExposure`] if `options.exposure` is NaN,
///    infinite or outside [`TONE_MAP_PARAM_MIN`]`..=`[`TONE_MAP_PARAM_MAX`].
/// 2. [`Error::InvalidToneMapWhitePoint`] if `options.white_point` is
///    `Some(w)` with `w` out of that range. `None` is never refused.
/// 3. [`Error::InvalidHableConstant`], only when `options.curve` is
///    [`ToneMapCurve::Hable`], naming the first of `options.hable`'s
///    constants outside its range ([`HableConstants`]), in the order A to F,
///    or `'E'` if `E < F·C` fails.
/// 4. [`Error::OutputBufferWrongLength`] if `dst.len() != src.len()`.
/// 5. [`Error::NonFiniteToneMapInput`] naming the lowest index of `src`
///    holding NaN or ±inf. The input is scanned in full before the first
///    write.
pub fn tone_map_f32_into(
    src: &[f32],
    dst: &mut [f32],
    options: &ToneMapOptions,
) -> Result<(), Error> {
    let e = options.exposure;
    if !tone_map_param_in_range(e) {
        return Err(Error::InvalidToneMapExposure { exposure: e });
    }
    let w = match options.white_point {
        Some(w) if !tone_map_param_in_range(w) => {
            return Err(Error::InvalidToneMapWhitePoint { white_point: w });
        }
        Some(w) => w,
        None => options.curve.default_white_point(),
    };
    if options.curve == ToneMapCurve::Hable {
        check_hable_constants(&options.hable)?;
    }
    require_matching_length(src.len(), dst.len())?;
    if let Some(index) = src.iter().position(|v| !v.is_finite()) {
        return Err(Error::NonFiniteToneMapInput { index });
    }
    match options.curve {
        ToneMapCurve::ExtendedReinhard => {
            for (out, &x) in dst.iter_mut().zip(src.iter()) {
                *out = extended_reinhard(x, e, w);
            }
        }
        // DEC-108 §5: exactly the defaults keep DEC-107's integer form, so
        // Hable's default output does not move; every other set takes the
        // general form.
        ToneMapCurve::Hable if options.hable == HableConstants::default() => {
            let hw = hable_h(w);
            for (out, &x) in dst.iter_mut().zip(src.iter()) {
                *out = hable(x, e, w, hw);
            }
        }
        ToneMapCurve::Hable => {
            let general = HableGeneral::new(&options.hable);
            let gw = general.g(w);
            for (out, &x) in dst.iter_mut().zip(src.iter()) {
                *out = hable_tuned(x, e, w, &general, gw);
            }
        }
    }
    Ok(())
}

/// Quantise one display-linear `f32` to `u16` full scale (`SPEC-128`,
/// `DEC-105`), in this order:
///
/// ```text
/// if x <= 0.0 -> q = 0
/// if x >= 1.0 -> q = 65535
/// q = (f64::from(x) * 65535.0 + 0.5) as u16
/// ```
///
/// The product is exact in `f64` (at most 24 + 16 significant bits), so the
/// `+ 0.5` is the only rounding; the design probe found the rule equal to an
/// integer round-half-up oracle on every `f32` in `[0, 1]`. The two clamps are
/// what the saturating `as` cast would do anyway; they are written out so the
/// rule reads as documented. NaN never reaches here: the callers refuse it.
/// The hashes pin this order: do not rearrange it.
fn quantise_unit_f32(x: f32) -> u16 {
    if x <= 0.0 {
        return 0;
    }
    if x >= 1.0 {
        return 65535;
    }
    (f64::from(x) * 65535.0 + 0.5) as u16
}

/// The shared body of the two `f32` encoders: the length check, then the
/// non-finite scan over the whole input, then, only if both pass, one
/// quantise and one table lookup per sample.
fn encode_from_f32_into<T: Copy + Default>(
    src: &[f32],
    dst: &mut [T],
    table: &[T],
) -> Result<(), Error> {
    require_matching_length(src.len(), dst.len())?;
    if let Some(index) = src.iter().position(|v| !v.is_finite()) {
        return Err(Error::NonFiniteSrgbEncodeInput { index });
    }
    for (out, &x) in dst.iter_mut().zip(src.iter()) {
        // `q` is a `u16`, so it is in bounds for a `[_; 65536]` table; the
        // `.get()` keeps the path total without `indexing_slicing`, and the
        // default fallback is unreachable, as in `encode_srgb16_into`.
        *out = table
            .get(usize::from(quantise_unit_f32(x)))
            .copied()
            .unwrap_or_default();
    }
    Ok(())
}

/// Display-referred 16-bit sRGB `u16` from display-linear `f32` in `[0, 1]`
/// (`SPEC-128`, `DEC-105`), such as [`tone_map_f32_into`]'s output.
///
/// # The rule, exactly
///
/// Each sample `x` is quantised to `u16` full scale (`DEC-018`) in this
/// order, in `f64` basic operations (no fused multiply-add, no
/// transcendental):
///
/// ```text
/// if x <= 0.0 -> q = 0
/// if x >= 1.0 -> q = 65535
/// q = (f64::from(x) * 65535.0 + 0.5) as u16
/// ```
///
/// and then looked up in the committed `SRGB_ENCODE_16` table (`DEC-025`).
/// So the output equals [`encode_srgb16_into`] applied to `q`, bit for bit,
/// and for every code `v`, encoding [`to_linear_f32_into`]'s output for `v`
/// gives the same bits as [`encode_srgb16_into`] on `v`.
///
/// # Out of range
///
/// Negatives and `-0.0` encode as `q = 0`. Finite values at or above 1.0
/// clip to `q = 65535`: this encoder does no highlight roll-off. A caller who
/// wants highlights rolled off, rather than clipped, calls
/// [`tone_map_f32_into`] first. NaN and ±inf are refused, never encoded.
///
/// # Every sample, independently
///
/// Output depends on each sample alone, so encoding the input in any slices
/// (row bands, say) gives output bit-identical to encoding it whole. A
/// refusal's index is relative to the slice passed.
///
/// # Errors
///
/// Checked in this order; on any refusal `dst` is not written:
///
/// 1. [`Error::OutputBufferWrongLength`] if `dst.len() != src.len()`.
/// 2. [`Error::NonFiniteSrgbEncodeInput`] naming the lowest index of `src`
///    holding NaN or ±inf. The input is scanned in full before the first
///    write.
pub fn encode_srgb16_from_f32_into(src: &[f32], dst: &mut [u16]) -> Result<(), Error> {
    encode_from_f32_into(src, dst, &SRGB_ENCODE_16)
}

/// Display-referred 8-bit sRGB `u8` from display-linear `f32` in `[0, 1]`
/// (`SPEC-128`, `DEC-105`), such as [`tone_map_f32_into`]'s output.
///
/// # The rule, exactly
///
/// Each sample `x` is quantised to the same 16-bit `q` as
/// [`encode_srgb16_from_f32_into`], not to 8 bits directly, in this order, in
/// `f64` basic operations (no fused multiply-add, no transcendental):
///
/// ```text
/// if x <= 0.0 -> q = 0
/// if x >= 1.0 -> q = 65535
/// q = (f64::from(x) * 65535.0 + 0.5) as u16
/// ```
///
/// and then looked up in the committed `SRGB_ENCODE_8` table (`DEC-025`).
/// So the output equals [`encode_srgb8_into`] applied to `q`, bit for bit,
/// and for every code `v`, encoding [`to_linear_f32_into`]'s output for `v`
/// gives the same bits as [`encode_srgb8_into`] on `v`.
///
/// # Out of range
///
/// Negatives and `-0.0` encode as `q = 0`. Finite values at or above 1.0
/// clip to `q = 65535` (255 out): this encoder does no highlight roll-off. A
/// caller who wants highlights rolled off, rather than clipped, calls
/// [`tone_map_f32_into`] first. NaN and ±inf are refused, never encoded.
///
/// # Every sample, independently
///
/// Output depends on each sample alone, so encoding the input in any slices
/// (row bands, say) gives output bit-identical to encoding it whole. A
/// refusal's index is relative to the slice passed.
///
/// # Errors
///
/// Checked in this order; on any refusal `dst` is not written:
///
/// 1. [`Error::OutputBufferWrongLength`] if `dst.len() != src.len()`.
/// 2. [`Error::NonFiniteSrgbEncodeInput`] naming the lowest index of `src`
///    holding NaN or ±inf. The input is scanned in full before the first
///    write.
pub fn encode_srgb8_from_f32_into(src: &[f32], dst: &mut [u8]) -> Result<(), Error> {
    encode_from_f32_into(src, dst, &SRGB_ENCODE_8)
}

#[cfg(test)]
#[allow(
    // Test code is not a parse/decode path exercised on untrusted input
    // (AGENTS.md §11); the same five lints are allowed here as in the other
    // modules' test blocks and in src/bin/irr.rs.
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::{
        encode_srgb16_into, encode_srgb8_into, hable_h, quantise_unit_f32, to_linear_f32_into,
        two_product, HableConstants, ToneMapCurve, ToneMapOptions, TONE_MAP_PARAM_MAX,
        TONE_MAP_PARAM_MIN, TONE_MAP_VERSION,
    };
    use crate::tone_table::{SRGB_ENCODE_16, SRGB_ENCODE_8};
    use crate::Error;

    // AC4 — the tables are `const`, not `static`. These compile-time
    // assertions fail to compile if either table is downgraded to a `static`
    // (a `static` cannot be read in a `const` context) or resized, so
    // "table-driven const data" is proven at build time, not vacuously.
    const _: () = assert!(SRGB_ENCODE_16.len() == 65536);
    const _: () = assert!(SRGB_ENCODE_8.len() == 65536);
    const _: () = assert!(SRGB_ENCODE_16[0] == 0);
    const _: () = assert!(SRGB_ENCODE_16[65535] == 65535);
    const _: () = assert!(SRGB_ENCODE_8[0] == 0);
    const _: () = assert!(SRGB_ENCODE_8[65535] == 255);

    #[test]
    fn to_linear_f32_maps_endpoints_and_is_pure_rescale() {
        // AC1: 0 -> 0.0, 65535 -> 1.0, and v -> v/65535.0 exactly for a sweep.
        let linear: Vec<u16> = (0..=65535u32).step_by(257).map(|v| v as u16).collect();
        let mut dst = vec![0.0f32; linear.len()];
        to_linear_f32_into(&linear, &mut dst).unwrap();
        for (&v, &out) in linear.iter().zip(dst.iter()) {
            assert_eq!(out, f32::from(v) / 65535.0, "v {v} must rescale exactly");
        }
        // Endpoints, pinned.
        let mut ends = [0.0f32; 2];
        to_linear_f32_into(&[0, 65535], &mut ends).unwrap();
        assert_eq!(ends, [0.0, 1.0]);
    }

    #[test]
    fn encoders_reject_a_wrong_length_destination() {
        // AC1/AC2/AC3: a length mismatch is the typed error, never a panic.
        let linear = [0u16; 4];

        let mut f32_dst = [0.0f32; 3];
        match to_linear_f32_into(&linear, &mut f32_dst) {
            Err(Error::OutputBufferWrongLength { expected, actual }) => {
                assert_eq!((expected, actual), (4, 3));
            }
            other => panic!("expected OutputBufferWrongLength, got {other:?}"),
        }

        let mut u16_dst = [0u16; 5];
        match encode_srgb16_into(&linear, &mut u16_dst) {
            Err(Error::OutputBufferWrongLength { expected, actual }) => {
                assert_eq!((expected, actual), (4, 5));
            }
            other => panic!("expected OutputBufferWrongLength, got {other:?}"),
        }

        let mut u8_dst = [0u8; 0];
        match encode_srgb8_into(&linear, &mut u8_dst) {
            Err(Error::OutputBufferWrongLength { expected, actual }) => {
                assert_eq!((expected, actual), (4, 0));
            }
            other => panic!("expected OutputBufferWrongLength, got {other:?}"),
        }
    }

    #[test]
    fn encoders_write_every_element_on_a_correct_length_buffer() {
        // AC1/AC2/AC3: a correct-length buffer is fully written — no element
        // left at the sentinel. The input mixes low, mid and high samples.
        let linear = [0u16, 1, 205, 30_000, 65_534, 65_535];

        let mut f32_dst = vec![f32::NAN; linear.len()];
        to_linear_f32_into(&linear, &mut f32_dst).unwrap();
        assert!(f32_dst.iter().all(|v| !v.is_nan()), "every f32 written");

        let mut u16_dst = vec![u16::MAX; linear.len()];
        encode_srgb16_into(&linear, &mut u16_dst).unwrap();
        // The first sample (0) encodes to 0, so the sentinel was overwritten.
        assert_eq!(u16_dst[0], 0);
        assert_eq!(u16_dst[linear.len() - 1], 65535);

        let mut u8_dst = vec![u8::MAX; linear.len()];
        encode_srgb8_into(&linear, &mut u8_dst).unwrap();
        assert_eq!(u8_dst[0], 0);
        assert_eq!(u8_dst[linear.len() - 1], 255);
    }

    #[test]
    fn srgb8_matches_srgb16_downscaled_at_anchors() {
        // AC3: the 8-bit table is the 8-bit rounding of the same curve the
        // 16-bit table encodes. At the shared anchors they agree exactly.
        let linear = [0u16, 65535];
        let mut u16_dst = [0u16; 2];
        let mut u8_dst = [0u8; 2];
        encode_srgb16_into(&linear, &mut u16_dst).unwrap();
        encode_srgb8_into(&linear, &mut u8_dst).unwrap();
        assert_eq!((u16_dst[0], u8_dst[0]), (0, 0));
        assert_eq!((u16_dst[1], u8_dst[1]), (65535, 255));
    }

    /// Every call the source scan bans on the shipped path (`SPEC-019` AC4,
    /// widened by `SPEC-101` and `SPEC-127`), as bare names: the
    /// transcendentals, so the `u16` encoders stay table-driven and the `f32`
    /// tone map stays basic-operations `f64` (`DEC-089` §3, `DEC-107`), and
    /// `mul_add`, so no fused multiply-add enters. The inverse and paired
    /// trigonometric names (`sin_cos` to `atanh`) were added at `SPEC-127`'s
    /// ship (its verify's FU-2).
    const BANNED_CALLS: [&str; 28] = [
        "powf", "powi", "exp", "exp2", "ln", "log", "sqrt", "cbrt", "log2", "log10", "ln_1p",
        "exp_m1", "tanh", "sinh", "cosh", "sin", "cos", "tan", "sin_cos", "asin", "acos", "atan",
        "atan2", "asinh", "acosh", "atanh", "hypot", "mul_add",
    ];

    /// The banned names `code` calls, in `BANNED_CALLS` order (`SPEC-127`
    /// AC11). A name is found in the method-call form `.name(`, or as a path,
    /// `::name` followed by a character that is not ASCII alphanumeric or `_`
    /// (or by the end of the text): that covers `f64::name(..)` and a function
    /// path such as `map(f64::name)`, but not `::name_table` or `::names`.
    fn banned_calls_in(code: &str) -> Vec<&'static str> {
        BANNED_CALLS
            .iter()
            .copied()
            .filter(|name| code.contains(&format!(".{name}(")) || has_path_call(code, name))
            .collect()
    }

    /// Whether `code` holds `::name` not followed by an identifier character.
    fn has_path_call(code: &str, name: &str) -> bool {
        let path = format!("::{name}");
        code.match_indices(&path).any(|(at, _)| {
            code[at + path.len()..]
                .chars()
                .next()
                .is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_'))
        })
    }

    #[test]
    fn no_transcendental_on_the_encode_path() {
        // AC4 (the source-scan half): neither src/tone.rs nor src/tone_table.rs
        // calls a transcendental (or `mul_add`, SPEC-101) on the shipped path.
        // Comments are stripped first (this module's docs mention `powf` in
        // prose), and the scan asserts it actually read real code — not a
        // vacuous zero-match pass (AGENTS.md §16 rule 2).
        let manifest = env!("CARGO_MANIFEST_DIR");
        for rel in ["src/tone.rs", "src/tone_table.rs"] {
            let text = std::fs::read_to_string(format!("{manifest}/{rel}")).unwrap();
            // Scan the shipped path only — not this test module, whose own
            // token list above literally contains `.powf(` (that match would
            // be the test catching itself, not the library).
            let shipped = text.split("#[cfg(test)]").next().unwrap_or(&text);
            let code: String = shipped
                .lines()
                .map(|line| match line.find("//") {
                    Some(at) => &line[..at],
                    None => line,
                })
                .collect::<Vec<_>>()
                .join("\n");
            assert!(
                !text.is_empty() && code.contains("["),
                "scanned no real code in {rel}"
            );
            let found = banned_calls_in(&code);
            assert!(
                found.is_empty(),
                "{rel} calls {found:?} on the shipped path — the table carries the sRGB curve \
                 and the tone map is basic-operations f64 (DEC-025, DEC-089)"
            );
        }
    }

    #[test]
    fn the_source_scan_catches_every_banned_call() {
        // SPEC-101's red run, widened by SPEC-127 (SPEC-101/FU-3, AC11): each
        // name is caught in the method form, the path-call form and as a
        // function path, and each form alone reports exactly that name.
        let forms = |name: &str| {
            [
                format!("let v = sample.{name}(2.0);"),
                format!("let v = f64::{name}(sample);"),
                format!("let v = xs.iter().copied().map(f64::{name});"),
            ]
        };
        let planted: String = BANNED_CALLS
            .iter()
            .flat_map(|name| forms(name))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(banned_calls_in(&planted), BANNED_CALLS.to_vec());
        for name in BANNED_CALLS {
            for form in forms(name) {
                assert_eq!(banned_calls_in(&form), vec![name], "{form}");
            }
        }
        // The names that contain another name report only themselves.
        for (code, name) in [
            ("f64::tanh(", "tanh"),
            ("f64::log2(", "log2"),
            ("f64::log10(", "log10"),
            ("f64::atan2(", "atan2"),
            ("f64::exp2(", "exp2"),
            ("f64::exp_m1(", "exp_m1"),
            ("f64::ln_1p(", "ln_1p"),
            ("f64::sinh(", "sinh"),
            ("f64::asinh(", "asinh"),
            ("f64::acosh(", "acosh"),
            ("f64::atanh(", "atanh"),
            ("f64::sin_cos(", "sin_cos"),
            ("a.asin()", "asin"),
            ("a.acos()", "acos"),
        ] {
            assert_eq!(banned_calls_in(code), vec![name], "{code}");
        }
        for clean in [
            "let v = a * b + c / d;",
            "crate::cosine_table",
            "x.tangent(1)",
            "f64::consts::LN_2",
            "self::sinh_table",
        ] {
            assert!(banned_calls_in(clean).is_empty(), "{clean}");
        }
    }

    #[test]
    fn hable_h_is_the_posts_operator() {
        // SPEC-127, DEC-107 §3: the integer form is the post's operator, not a
        // rescaling of it. A..F are the post's decimals.
        const A: f64 = 0.15;
        const B: f64 = 0.50;
        const C: f64 = 0.10;
        const D: f64 = 0.20;
        const E: f64 = 0.02;
        const F: f64 = 0.30;
        let literal = |t: f64| ((t * (A * t + C * B) + D * E) / (t * (A * t + B) + D * F)) - E / F;
        for t in [0.5, 1.0, 2.0, 4.0, 11.2, 100.0] {
            let (got, want) = (hable_h(t), literal(t));
            assert!(
                ((got - want) / want).abs() < 1e-12,
                "h({t}) = {got:e}, the post gives {want:e}"
            );
        }
        assert_eq!(hable_h(0.0).to_bits(), 0.0f64.to_bits());
        // The integer coefficients tie back to the constants.
        for (value, want) in [
            ((F - E) * A * 1000.0, 42.0),
            ((F * C - E) * B * 1000.0, 5.0),
            (F * A * 1000.0, 45.0),
            (F * B * 1000.0, 150.0),
            (F * D * F * 1000.0, 18.0),
        ] {
            assert!((value - want).abs() < 1e-9, "{value} is not {want}");
        }
    }

    #[test]
    fn hable_default_white_point_is_11_2() {
        // SPEC-127 AC7, DEC-107 §1.
        assert_eq!(
            ToneMapCurve::Hable.default_white_point().to_bits(),
            11.2f64.to_bits()
        );
        assert_eq!(
            ToneMapOptions::default().curve,
            ToneMapCurve::ExtendedReinhard
        );
    }

    #[test]
    fn tone_map_defaults_are_extended_reinhard_exposure_1_white_none() {
        // SPEC-101 AC12 and DEC-089 §4: the documented defaults.
        let d = ToneMapOptions::default();
        assert_eq!(d.curve, ToneMapCurve::ExtendedReinhard);
        assert_eq!(d.exposure.to_bits(), 1.0f64.to_bits());
        assert_eq!(d.white_point, None);
        // SPEC-130 AC1: the Hable constants default to the post's.
        assert_eq!(d.hable, HableConstants::default());
        assert_eq!(ToneMapCurve::default(), ToneMapCurve::ExtendedReinhard);
        assert_eq!(
            ToneMapCurve::ExtendedReinhard
                .default_white_point()
                .to_bits(),
            4.0f64.to_bits()
        );
        assert_eq!(TONE_MAP_VERSION, "1");
    }

    #[test]
    fn hable_constants_default_is_the_posts() {
        // SPEC-130 AC1, DEC-108 §1: the 2010 post's values, by bits.
        let k = HableConstants::default();
        for (got, want) in [
            (k.a, 0.15f64),
            (k.b, 0.50),
            (k.c, 0.10),
            (k.d, 0.20),
            (k.e, 0.02),
            (k.f, 0.30),
        ] {
            assert_eq!(got.to_bits(), want.to_bits(), "{got} is not {want}");
        }
        assert_eq!(ToneMapOptions::default().hable, k);
    }

    /// `2^k` built from its bits, for `k` in the normal exponent range.
    fn pow2(k: i64) -> f64 {
        let biased = u64::try_from(1023 + k).unwrap();
        assert!((1..2047).contains(&biased), "2^{k} is not a normal f64");
        f64::from_bits(biased << 52)
    }

    /// A normal, positive `f64` as `(m, e)` with `v = m * 2^e` and `m` its
    /// 53-bit integer mantissa, read from the bits.
    fn mantissa_exponent(v: f64) -> (i128, i64) {
        assert!(v.is_normal() && v > 0.0, "{v:e} is not a positive normal");
        let bits = v.to_bits();
        let field = i64::try_from(bits >> 52).unwrap();
        let m = i128::from(bits & ((1u64 << 52) - 1)) | (1i128 << 52);
        (m, field - 1075)
    }

    #[test]
    fn two_product_is_exact() {
        // SPEC-130 AC7, DEC-108 §4: Dekker's product returns a * b and its
        // exact rounding error.
        let (hi, lo) = two_product(0.3, 0.1);
        assert_eq!(hi.to_bits(), 0.03f64.to_bits());
        assert_eq!(lo.to_bits(), 0x3c3e_b851_eb85_1eb8);
        assert_eq!(lo, 1.665_334_536_937_734_7e-18);
        let one_up = 1.0 + pow2(-52);
        let (hi, lo) = two_product(one_up, one_up);
        assert_eq!(hi.to_bits(), (1.0 + pow2(-51)).to_bits());
        assert_eq!(lo.to_bits(), pow2(-104).to_bits());
        let (hi, lo) = two_product(pow2(27) + 1.0, pow2(27) - 1.0);
        assert_eq!(hi.to_bits(), pow2(54).to_bits());
        assert_eq!(lo.to_bits(), (-1.0f64).to_bits());
        let (hi, lo) = two_product(pow2(24), 1.0);
        assert_eq!(hi.to_bits(), pow2(24).to_bits());
        assert_eq!(lo.to_bits(), 0.0f64.to_bits());

        // The grid: 64 values from 2^-24 by a factor 1.69, every pair. The
        // residual R = m_a * m_b - m_h * 2^(eh - ea - eb) is exact in i128,
        // and lo must be R * 2^(ea + eb).
        let mut grid = Vec::with_capacity(64);
        let mut v = TONE_MAP_PARAM_MIN;
        for _ in 0..64 {
            grid.push(v);
            v *= 1.69;
        }
        assert!(grid.iter().all(|&v| v <= TONE_MAP_PARAM_MAX));
        let mut pairs = 0usize;
        let mut inexact = 0usize;
        for &a in &grid {
            for &b in &grid {
                pairs += 1;
                let (hi, lo) = two_product(a, b);
                assert_eq!(hi.to_bits(), (a * b).to_bits(), "{a:e} * {b:e}");
                let (ma, ea) = mantissa_exponent(a);
                let (mb, eb) = mantissa_exponent(b);
                let (mh, eh) = mantissa_exponent(hi);
                let shift = u32::try_from(eh - ea - eb).unwrap();
                let r = ma * mb - (mh << shift);
                let want = (r as f64) * pow2(ea + eb);
                assert!(
                    lo == want,
                    "two_product({a:e}, {b:e}) = ({hi:e}, {lo:e}); the residual is {want:e}"
                );
                if r != 0 {
                    inexact += 1;
                }
            }
        }
        assert_eq!(pairs, 4096);
        // The grid has teeth: most products are inexact, so lo is not 0.
        assert!(inexact > 2048, "only {inexact} inexact products");
    }

    #[test]
    fn tone_map_param_bounds_are_2_pow_minus_24_and_2_pow_24() {
        // SPEC-101, DEC-089 §4: the closed range [2^-24, 2^24], by bits. An
        // f64 power of two 2^k has biased exponent 1023 + k and a zero
        // mantissa.
        assert_eq!(TONE_MAP_PARAM_MIN.to_bits(), (1023u64 - 24) << 52);
        assert_eq!(TONE_MAP_PARAM_MAX.to_bits(), (1023u64 + 24) << 52);
        // Tied to the computation: at the smallest white point, w*w is
        // 2^-48, a normal f64, so rule 2's l / (w * w) never divides by a
        // subnormal or zero.
        let ww = TONE_MAP_PARAM_MIN * TONE_MAP_PARAM_MIN;
        assert!(ww.is_normal());
        assert_eq!(ww.to_bits(), (1023u64 - 48) << 52);
        // The largest exposure on the largest finite input stays finite.
        assert!((f64::from(f32::MAX) * TONE_MAP_PARAM_MAX).is_finite());
    }

    /// `DEC-105`'s quantiser as integer arithmetic on the bits, written from
    /// the decision's text, not from `quantise_unit_f32`: `x <= 0 -> 0`,
    /// `x >= 1 -> 65535`, otherwise `x * 65535` rounded half up, with `x`
    /// read exactly as `M * 2^E` from its sign, exponent and mantissa fields.
    fn integer_oracle(x: f32) -> u16 {
        if x <= 0.0 {
            return 0;
        }
        if x >= 1.0 {
            return 65535;
        }
        let bits = x.to_bits();
        let field = (bits >> 23) & 0xff;
        let mantissa = u128::from(bits & 0x7f_ffff);
        // x = m * 2^-shift exactly: a normal has the implicit bit and the
        // exponent field e gives 2^(e - 150); a subnormal is m * 2^-149.
        let (m, shift) = if field == 0 {
            (mantissa, 149u32)
        } else {
            (mantissa | (1 << 23), 150 - field)
        };
        let p = m * 65535;
        // p < 2^40, so for shift > 41 the half-up sum stays below 2^shift and
        // the result is 0 (this also keeps the shift inside u128).
        if shift > 41 {
            return 0;
        }
        u16::try_from((p + (1u128 << (shift - 1))) >> shift).unwrap()
    }

    /// `SPEC-128` AC4's boundary sweep: for every `k` in `0..65535`, the
    /// `f32` nearest the boundary between `q = k` and `q = k + 1` and the bit
    /// patterns one below and one above it.
    fn boundary_sweep() -> Vec<f32> {
        let mut out = Vec::with_capacity(3 * 65535);
        for k in 0..65535u32 {
            let c = ((f64::from(k) + 0.5) / 65535.0) as f32;
            let b = c.to_bits();
            out.extend([b - 1, b, b + 1].map(f32::from_bits));
        }
        out
    }

    /// AC4's strided sweep of `[0, 1]`: every 4,099th bit pattern of
    /// `0..=0x3f80_0000`.
    fn strided_unit_sweep() -> Vec<f32> {
        (0u32..=0x3f80_0000)
            .step_by(4099)
            .map(f32::from_bits)
            .collect()
    }

    #[test]
    fn quantise_unit_f32_pins_the_anchors() {
        // SPEC-128 AC1.
        let below_one = f32::from_bits(1.0f32.to_bits() - 1);
        for (x, want) in [
            (0.0f32, 0u16),
            (1.0, 65535),
            (0.5, 32768),
            (f32::from_bits(0x3700_0080), 0),
            (f32::from_bits(0x3700_0081), 1),
            (below_one, 65535),
            (0.75, 49151),
        ] {
            assert_eq!(
                quantise_unit_f32(x),
                want,
                "x = {x:e} ({:#010x})",
                x.to_bits()
            );
        }
    }

    #[test]
    fn quantise_unit_f32_matches_the_integer_oracle_on_the_boundary_sweep() {
        // SPEC-128 AC4: exact, zero tolerance.
        let boundary = boundary_sweep();
        assert_eq!(boundary.len(), 196_605, "the boundary sweep's size");
        // The sweep really straddles every boundary: among each k's three
        // points the oracle gives both k and k + 1.
        for (k, three) in boundary.chunks(3).enumerate() {
            let qs: Vec<u16> = three.iter().map(|&x| integer_oracle(x)).collect();
            let k = u16::try_from(k).unwrap();
            assert!(
                qs.contains(&k) && qs.contains(&(k + 1)),
                "k = {k}: the three points give {qs:?}"
            );
        }
        let strided = strided_unit_sweep();
        assert!(strided.len() > 250_000, "the strided sweep's size");
        for x in boundary.into_iter().chain(strided) {
            assert_eq!(
                quantise_unit_f32(x),
                integer_oracle(x),
                "x = {x:e} ({:#010x})",
                x.to_bits()
            );
        }
    }
}
