//! Level normalization and geometry — `SPEC-014`.
//!
//! `src/plane.rs` produces a **correct, uncropped, un-normalised** `u16`
//! plane and `tests/plane_oracle.rs` (`SPEC-013`) asserts it bit-for-bit
//! against `dnglab --raw-checksum`. This module turns that plane into the
//! image a consumer would actually display: `OpcodeList1`'s
//! `FixBadPixelsConstant` defect correction applied to the raw plane FIRST
//! (`SPEC-017`), then black subtracted, white normalized, `OpcodeList2`'s
//! `GainMap`s applied (`SPEC-059`), `OpcodeList3`'s
//! `WarpRectilinear` geometric correction applied over the `ActiveArea`
//! window (`SPEC-018`), then `DefaultCrop` → `Orientation` extracts the
//! final displayed rectangle. See [`develop_into`]'s own doc for why the
//! warp runs BEFORE the crop, not after (a correction from `SPEC-018`'s own
//! design-time assumption), and for why `FixBadPixelsConstant` runs before
//! normalization at all (DNG 1.7.0.0 Chapter 7's own pipeline: opcodes act
//! on the raw plane's own value range, not the normalized `[0, 65535]`
//! output range).
//!
//! # No oracle covers this — `DEC-004`
//!
//! `dnglab --raw-checksum` attaches **before** all of this (it hashes the
//! uncropped, un-normalised plane) and `DEC-004` found that no comparison
//! oracle ever will: the plane checksum is structurally blind to a levels
//! error (no black subtraction), and the develop oracle (SSIMULACRA2 against
//! `dnglab --srgb`) misses a black-level error up to **+256 — 50% of the true
//! black level**, because a levels error is nearly an affine tone change and
//! perceptual metrics forgive those. `tests/develop.rs`'s analytic assertions
//! against tag values read from the file are therefore the only check this
//! arithmetic has until `SPEC-015` lands the independent analytic oracle.
//!
//! # Provenance
//!
//! DNG 1.7 §Chapter 4 (`BlackLevel`, `WhiteLevel`, `ActiveArea`,
//! `DefaultCropOrigin`/`Size`) for the levels and crop arithmetic — a direct
//! transcription of the spec's own affine mapping and three-stage crop,
//! provenance class one (published specification). `Orientation`'s
//! eight-value semantics (TIFF 6.0 tag 274, extended by the Exif
//! specification to the eight row/column combinations used here) are
//! cross-checked against `exiftool`'s own labels already recorded in this
//! repo (`docs/measured-q2m-dng.md`: value 6 = "Rotate 90 CW") rather than
//! transcribed from a page number this repo cannot re-verify. `DEC-019`
//! records why `DefaultCropOrigin` is applied relative to `ActiveArea` rather
//! than the raw plane, with the `dnglab`/`exiftool` evidence that settles it.
//! Nothing here was read from `dnglab`/`rawler` (LGPL-2.1) — both are run as
//! tools only (`provenance-recorded-per-algorithm`). See the row in
//! `docs/provenance-ledger.md`.
//!
//! # Output representation — `DEC-018`
//!
//! The developed image is `u16`, full-scale at [`u16::MAX`] — not `f32` in
//! `[0, 1]`. `DEC-018` also records this module's chosen handling of samples
//! outside `[BlackLevel, WhiteLevel]` (`AC2`): **clamp**, not saturate-as-error.
//!
//! # Allocation
//!
//! [`develop_into`] takes both the source plane and the destination image as
//! caller-owned buffers — the same shape `DEC-016` chose for
//! [`crate::plane::unpack_into`]. It is **not in-place**: the destination is
//! smaller than the source (crop) and may have swapped dimensions
//! (orientation 5-8), so a second buffer is unavoidable regardless of the
//! warp stage below.
//!
//! **Working memory — `SPEC-065`, `DEC-060`** (replacing the `SPEC-017` /
//! `SPEC-018` allocation notes). Two opcodes need scratch beyond `src` and
//! `dst`. `OpcodeList1`'s `FixBadPixelsConstant` mutates the raw plane, but
//! `src` is a shared `&[u16]`, so the develop fixes a full-plane copy (P =
//! `width * height` samples: a bad pixel's 3x3 neighbourhood may reach the
//! padding outside `ActiveArea`). `OpcodeList3`'s non-identity
//! `WarpRectilinear` reads the normalized `ActiveArea` and is evaluated at
//! each framed pixel straight into `dst`, with no second `ActiveArea` buffer
//! and no separate framing pass (`SPEC-120`, `DEC-101`). With the fix, the
//! `ActiveArea` is normalized in place in the fixed plane copy and the warp
//! reads it there, so the scratch is **P**; with a warp alone it is the
//! normalized `ActiveArea`, **A** samples (it was P + A and 2A before
//! `SPEC-120`).
//!
//! [`scratch_len`] reports that need for a sensor and options (0 when neither
//! opcode applies). [`develop_with_scratch_into`] takes it as one caller-owned
//! slice and **performs no heap allocation at all**, error paths included.
//! [`develop_into`] and [`develop_with_into`] run the same code with **one**
//! internal allocation of exactly that length, and none when it is 0. On a
//! Q2M frame that is one allocation of 94,887,936 bytes, where it was
//! 189,415,424 before `SPEC-120` and six allocations totalling 283,943,504
//! bytes before `SPEC-065`; output is unchanged.
//!
//! **The developed mix's scratch — `SPEC-093`, `DEC-084` item 6, `SPEC-112`,
//! `DEC-095`.** The mixer runs its rows through the banded demosaic traversal
//! as one band, its four-row green ring and ring cache in the caller's
//! scratch: `T = w·(min(h, 4) + 8)` samples for a `w × h` plane (about 230 KB
//! at 9,600 columns; `SPEC-111`, `DEC-094` item 4). With the
//! chromatic-aberration step it adds the step's delay ring `R` and its
//! column table `C = 4·aw` for an `ActiveArea` `aw` wide. With no
//! non-identity warp each framed pixel goes straight to `dst`, so the scratch
//! is `T + R + C`, with no full-frame intermediate. With one, the band mixes
//! the `ActiveArea` into an `A`-sample buffer and the warp is evaluated at each
//! framed pixel from it, straight into its oriented slot of `dst`, so the
//! scratch is `A + T + R + C`, about the mono develop's own `A`.
//! [`develop_with_scratch_into`] allocates nothing under the mix either;
//! [`develop_with_into`] makes its one allocation of exactly [`scratch_len`]
//! samples, never 0 under the mix.
//!
//! **Threads — `SPEC-121`, `DEC-102`.** [`develop_with_into_threaded`] and
//! [`develop_with_scratch_into_threaded`] run the same develop over the
//! caller's thread count on scoped threads (no pool), by bands of rows, with
//! output bit-identical to [`develop_with_into`]'s for every count. The
//! bad-pixel fix stays one pass on the calling thread; the normalise, the
//! unwarped gather, the framed warp and the mix's strip pass are banded, the
//! normalise (or the mix's strips) finished before the warp's bands start.
//! The mono develop's scratch is [`scratch_len`]'s at every count; the mix's
//! grows by one `T + R + C` band region per band, `A1 + B·(T + R + C)`, which
//! [`scratch_len_threaded`] reports. From two threads both forms allocate
//! band bookkeeping, never a buffer of samples.
//!
//! # Options — `SPEC-063`, `DEC-058`
//!
//! [`develop_with_into`] / [`output_dimensions_with`] take a
//! [`DevelopOptions`]: [`Framing::FullActiveArea`] keeps the whole
//! `ActiveArea` instead of extracting `DefaultCrop`, and `apply_orientation:
//! false` leaves the pixels in stored order. [`develop_into`] /
//! [`output_dimensions`] are exactly the `_with` forms called with
//! [`DevelopOptions::default()`], so their output is unchanged. Options
//! rewrite the geometry *after* it is resolved and validated: a malformed
//! tag an option makes unused is still refused (`DEC-058` §3).
//! [`DevelopOptions::warp_alpha`] (`SPEC-064`, `DEC-059`) applies
//! `OpcodeList3`'s `WarpRectilinear` partially: the warp is replaced by
//! [`crate::opcode::WarpRect::lerp`]`(warp_alpha)`, so `1.0` (the default) is
//! the full correction and `0.0` none at all. `FullActiveArea` with a warp
//! is accepted when the lerped warp provably samples only inside the image
//! (its radial scale stays in `[0, 1]` and its optical centre is inside the
//! image), and otherwise refused, typed, before any write
//! ([`Error::UnsupportedWarpedFullActiveArea`], `DEC-059` §3, amending
//! `DEC-058` §4). [`DevelopOptions::warp_kernel`] (`SPEC-129`, `DEC-106`)
//! chooses how that warp resamples: [`WarpKernel::Bilinear`], the default, or
//! the sharper [`WarpKernel::CatmullRom`]; without a warp to apply it has no
//! effect. The colour develop ([`crate::color::develop_color_into`])
//! takes no options. No option changes any existing (input, options) output,
//! so `DEVELOP_VERSION` is unchanged (`DEC-058` §5, `DEC-059` Consequences).
//!
//! **The developed mix — `SPEC-093`, `DEC-084`.** [`DevelopOptions::mono_mix`]
//! develops a **colour** Bayer DNG to a monochrome image on this path: the
//! mono develop's geometry (the `WarpRectilinear` lerped to `warp_alpha`, the
//! framing, the orientation) run over [`crate::color::mono_mix_plane_into`]'s
//! mixed plane, read as already normalised (black
//! [`crate::color::MONO_MIX_BLACK`], white [`crate::color::MONO_MIX_WHITE`]).
//! So the mix replaces stage 2 (levels and `GainMap`s, the colour path's) and
//! nothing after it changes: a consumer that warps, crops and rotates the
//! mixed plane as it does a mono sensor plane sees exactly the pixels this
//! writes. The opcodes are [`crate::opcode::DevelopPath::MonoMix`]'s: every
//! `GainMap` (inside the mix), the first `WarpRectilinear`, nothing from
//! `OpcodeList1`.
//!
//! **CFA planes develop here too — `SPEC-066`, `DEC-061`.** Nothing on this
//! path reads `PhotometricInterpretation` or the CFA tags, so a CFA-declared
//! plane (a converted, CFA-removed camera) develops as monochrome; choosing
//! demosaic or mono is the caller's decision. What such a plane needs is its
//! per-position black: [`DevelopOptions::black_levels`] chooses between the
//! first `BlackLevel` value for every photosite ([`BlackLevels::FirstValue`],
//! the default) and `BlackLevel` indexed by `BlackLevelRepeatDim` from the
//! `ActiveArea` origin ([`BlackLevels::PerPosition`]).

use crate::ifd::{ActiveArea, Rational, Sensor};
use crate::warp::WarpKernel;
use crate::Error;

/// Resolved geometry, defaults applied, every rectangle validated to fit.
///
/// `pub(crate)` so the colour path ([`crate::color::develop_color_into`],
/// `SPEC-050`, `DEC-043`) crops and orients to exactly this geometry rather than
/// re-deriving it.
pub(crate) struct Geometry {
    /// `ActiveArea`'s origin, in raw-plane coordinates (`(0, 0)` when the tag
    /// is absent — `SPEC-014` `AC3`'s `L1000622.DNG` case).
    pub(crate) active_left: u32,
    pub(crate) active_top: u32,
    /// `ActiveArea`'s own size — `SPEC-018`: this is the coordinate space
    /// `WarpRectilinear` operates in (see [`develop_into`]'s module doc,
    /// "Pipeline order"), distinct from `crop_width`/`crop_height` below.
    pub(crate) active_width: u32,
    pub(crate) active_height: u32,
    /// `DefaultCropOrigin`, relative to `ActiveArea`'s origin (`AC4`;
    /// `DEC-019`). `(0, 0)` when the tag is absent.
    pub(crate) crop_origin_x: u32,
    pub(crate) crop_origin_y: u32,
    /// `DefaultCropSize`. Defaults to the full active area when the tag is
    /// absent (the DNG specification's own stated default) — untested by any
    /// corpus file, since every decodable file carries an explicit size; only
    /// `hostile_geometry_does_not_panic`'s hand-built fixture reaches it.
    pub(crate) crop_width: u32,
    pub(crate) crop_height: u32,
    /// `Orientation`, defaulted to 1 (normal) when absent, validated to
    /// `1..=8`.
    pub(crate) orientation: u32,
}

/// Resolve `ActiveArea` → `DefaultCrop` → `Orientation`, applying DNG's
/// stated defaults for each absent tag and rejecting every hostile shape
/// `AC6` names: an inverted or out-of-plane `ActiveArea`, a crop that does
/// not fit inside it (including zero-sized), and an `Orientation` outside
/// `1..=8`.
pub(crate) fn resolve_geometry(sensor: &Sensor) -> Result<Geometry, Error> {
    let (active_top, active_left, active_bottom, active_right) = match sensor.active_area {
        Some(a) => (a.top, a.left, a.bottom, a.right),
        // Absent means "the whole raw plane is active" — DNG's own default,
        // and `L1000622.DNG`'s actual shape (`AC3`).
        None => (0, 0, sensor.height, sensor.width),
    };
    let invalid_active_area = || Error::InvalidActiveArea {
        top: active_top,
        left: active_left,
        bottom: active_bottom,
        right: active_right,
        plane_width: sensor.width,
        plane_height: sensor.height,
    };
    if active_right <= active_left
        || active_bottom <= active_top
        || active_right > sensor.width
        || active_bottom > sensor.height
    {
        return Err(invalid_active_area());
    }
    let active_width = active_right
        .checked_sub(active_left)
        .ok_or_else(invalid_active_area)?;
    let active_height = active_bottom
        .checked_sub(active_top)
        .ok_or_else(invalid_active_area)?;

    let (crop_origin_x, crop_origin_y) = match sensor.default_crop_origin {
        Some(o) => (o.x, o.y),
        None => (0, 0),
    };
    let (crop_width, crop_height) = match sensor.default_crop_size {
        Some(s) => (s.width, s.height),
        None => (active_width, active_height),
    };
    let invalid_crop = || Error::InvalidDefaultCrop {
        origin_x: crop_origin_x,
        origin_y: crop_origin_y,
        crop_width,
        crop_height,
        active_width,
        active_height,
    };
    if crop_width == 0 || crop_height == 0 {
        return Err(invalid_crop());
    }
    let crop_right = crop_origin_x
        .checked_add(crop_width)
        .ok_or_else(invalid_crop)?;
    let crop_bottom = crop_origin_y
        .checked_add(crop_height)
        .ok_or_else(invalid_crop)?;
    if crop_right > active_width || crop_bottom > active_height {
        return Err(invalid_crop());
    }

    let orientation = sensor.orientation.unwrap_or(1);
    if !(1..=8).contains(&orientation) {
        return Err(Error::UnsupportedOrientation { orientation });
    }

    Ok(Geometry {
        active_left,
        active_top,
        active_width,
        active_height,
        crop_origin_x,
        crop_origin_y,
        crop_width,
        crop_height,
        orientation,
    })
}

/// The developed image's dimensions: `(crop_width, crop_height)`, swapped for
/// an `Orientation` that rotates 90° (5-8) — `AC5`.
pub(crate) fn oriented_dimensions(orientation: u32, width: u32, height: u32) -> (u32, u32) {
    match orientation {
        1..=4 => (width, height),
        // 5-8 (validated to 1..=8 by `resolve_geometry`'s caller).
        _ => (height, width),
    }
}

/// Options for the monochrome develop — [`develop_with_into`] and
/// [`output_dimensions_with`] (`SPEC-063`, `DEC-058`).
///
/// [`DevelopOptions::default()`] is exactly [`develop_into`]: every field's
/// default reproduces the output from before the field existed, and always
/// will (`DEC-058` §2).
///
/// `#[non_exhaustive]`, so outside this crate options are built from
/// [`Default`] and then assigned field by field; a later field is an addition,
/// not a break:
///
/// ```
/// use irradiance::develop::{DevelopOptions, Framing};
///
/// let mut options = DevelopOptions::default();
/// options.framing = Framing::FullActiveArea;
/// options.apply_orientation = false;
/// ```
///
/// The colour develop ([`crate::color::develop_color_into`] and its variants)
/// takes no options; [`DevelopOptions::mono_mix`] develops a colour file to a
/// mono image on this path.
///
/// An option overrides what a tag is *used for*, never whether it is
/// validated: a `DefaultCrop` that does not fit is still
/// [`Error::InvalidDefaultCrop`] under [`Framing::FullActiveArea`], and an
/// `Orientation` outside `1..=8` is still [`Error::UnsupportedOrientation`]
/// with `apply_orientation: false` (`DEC-058` §3).
///
/// A caller caching developed pixels keys on `(DEVELOP_VERSION, options)`;
/// [`crate::DEVELOP_VERSION`] identifies the output for every options value,
/// not only the default (`DEC-058` §5). With [`DevelopOptions::mono_mix`] set
/// the key also takes [`crate::color::MONO_MIX_VERSION`] (`DEC-084` item 8).
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct DevelopOptions {
    /// Which rectangle of the active area becomes the output. Default
    /// [`Framing::StandardCrop`]. [`Framing::FullActiveArea`] together with a
    /// `WarpRectilinear` is refused with
    /// [`Error::UnsupportedWarpedFullActiveArea`] unless the warp, lerped to
    /// [`DevelopOptions::warp_alpha`], provably samples only inside the image
    /// (`DEC-059` §3).
    pub framing: Framing,
    /// Whether `Orientation` is applied to the output. Default `true`. With
    /// `false` the output is in stored (sensor) order, at the unswapped
    /// framed size, as if `Orientation` were 1 — for a caller that rotates
    /// on its own (for example on a GPU).
    pub apply_orientation: bool,
    /// How much of `OpcodeList3`'s `WarpRectilinear` lens correction to apply
    /// (`SPEC-064`, `DEC-059`). Default `1.0`, the full correction. The warp
    /// applied is [`crate::opcode::WarpRect::lerp`]`(warp_alpha)`, whose
    /// backward radial scale is `(1 − α) + α·f(r)`: every pixel moves `α`
    /// times as far as under the full warp. `0.0` disables the warp
    /// entirely, its tangential terms included (a non-zero tangential term
    /// is then not refused, because nothing is applied).
    ///
    /// **Domain:** a finite value in `[0, 1]`; `-0.0` is accepted. Anything
    /// else is [`Error::InvalidWarpAlpha`], checked first by
    /// [`develop_with_into`] and [`output_dimensions_with`], under every
    /// framing, whether or not the file carries a warp.
    ///
    /// **Under [`Framing::FullActiveArea`]** the lerped warp, unless it is the
    /// identity, must satisfy `DEC-059` §3's bounds rule: every coefficient
    /// finite, the optical centre inside the image, and the radial scale in
    /// `[0, 1]` for every `r² ∈ [0, 1]` (exact cubic extrema, no sampling).
    /// Then no sample is clamped to the edge. Otherwise the develop is
    /// refused with [`Error::UnsupportedWarpedFullActiveArea`] before any
    /// write. [`Framing::StandardCrop`] has no such check, at any α
    /// (`DEC-059` §4).
    pub warp_alpha: f64,
    /// Which `BlackLevel` value each photosite's black comes from
    /// (`SPEC-066`, `DEC-061`). Default [`BlackLevels::FirstValue`], the first
    /// value for every photosite, exactly [`develop_into`].
    ///
    /// **This is the "CFA as mono" option.** A CFA-declared plane (a camera
    /// with its colour filter array removed still declares `CFAPattern`)
    /// already develops on this path; what it lacks is its per-position
    /// black. [`BlackLevels::PerPosition`] applies DNG's rule: with
    /// `BlackLevelRepeatDim` `[R, C]` (`[1, 1]` when absent or malformed),
    /// the photosite at raw `(x, y)` takes `BlackLevel[((y − top) mod R) × C +
    /// ((x − left) mod C)]`, phased from the `ActiveArea` origin `(left,
    /// top)` (not the `DefaultCrop` origin, not the plane origin). The black
    /// is taken on raw samples, before `WarpRectilinear`.
    ///
    /// White stays per sample: DNG gives a one-sample plane one `WhiteLevel`,
    /// resolved as today, so there is no per-position white.
    ///
    /// **The scale is `W − B`** (`DEC-070`, DNG 1.7.1 Chapter 5,
    /// "Rescaling"): with `B` the largest value in the pattern, a photosite
    /// with black `b` develops to `⌊clamp(v − b, 0, W − B) · 65535 / (W − B)
    /// + ½⌋`. A photosite whose black is below `B` therefore clips at full
    /// scale slightly before raw white. A pattern whose values are all equal
    /// develops exactly as under [`BlackLevels::FirstValue`].
    ///
    /// The pattern is validated only when it is used. Under `PerPosition`, a
    /// `BlackLevel` count other than `R × C` (or `R` or `C` zero, or `R × C`
    /// overflowing) is [`Error::InvalidBlackLevelPattern`], and any value not
    /// below the white level is [`Error::InvalidLevels`], both reported where
    /// [`Error::InvalidLevels`] always was (after the geometry, before the
    /// `dst` length). A sensor with an absent or unreadable `BlackLevel`, or
    /// a 1×1 pattern, develops identically under both values.
    pub black_levels: BlackLevels,
    /// **The developed mix** (`SPEC-093`, `DEC-084`). Default `None`: the mono
    /// develop, exactly [`develop_into`]. With `Some(weights)` a **colour**
    /// Bayer DNG develops to a monochrome image that equals, bit for bit, the
    /// mono develop of [`crate::color::mono_mix_plane_into`]`(sensor, src,
    /// &weights)`'s mixed plane read at black [`crate::color::MONO_MIX_BLACK`]
    /// and white [`crate::color::MONO_MIX_WHITE`], with no further level,
    /// `GainMap` or `FixBadPixelsConstant` step: then one warp `W`, lerped to
    /// [`DevelopOptions::warp_alpha`], over the `ActiveArea`, then the framing
    /// and the orientation, all exactly as for the mono develop (`DEC-059` §3's
    /// bounds rule under [`Framing::FullActiveArea`] included, read on `W`).
    /// `W` is [`crate::opcode::sensor_geometry_warp`]`(sensor)`'s `consumer()`:
    /// green's set for a per-plane warp (`N = 3`), the one set for `N = 1`.
    /// The mixed plane is already corrected for lateral chromatic aberration
    /// (`SPEC-099`, `DEC-087`), so `warp_alpha` dials back lens distortion only
    /// (`SPEC-100`, `DEC-088` item 3): this is the viewport's geometry.
    ///
    /// `weights` are linear-sRGB `[R, G, B]` as [`crate::color::mono_mix_row`]
    /// takes them (`DEC-083` §1): non-negative rationals with positive
    /// denominators, summing to exactly one, else
    /// [`Error::InvalidMixWeights`].
    ///
    /// - **Opcodes** ([`crate::opcode::DevelopPath::MonoMix`], `DEC-084`
    ///   item 3 as amended by `DEC-086`): `OpcodeList1`'s first
    ///   `FixBadPixelsConstant`, whatever its flags, and every `OpcodeList2`
    ///   `GainMap` are applied inside the mix, as the colour develop applies
    ///   them (the fix on the raw CFA from the four nearest photosites of the
    ///   same colour; a malformed first **mandatory** one is
    ///   [`Error::MalformedOpcodeParams`], an optional one whose block cannot be
    ///   read is skipped, `SPEC-126`, `DEC-104`); the first `WarpRectilinear` in
    ///   `OpcodeList3` whatever its flags, as `W` above, with `N` 1 or 3
    ///   (`DEC-088` item 3; [`Error::MalformedOpcodeParams`] `{ id: 1, .. }`
    ///   otherwise for a mandatory one; an optional one whose block cannot be
    ///   read is skipped).
    /// - **[`DevelopOptions::black_levels`] is not read**: the mix's levels
    ///   are the colour path's, which already index `BlackLevelRepeatDim`.
    /// - **Errors**, in order: [`Error::InvalidWarpAlpha`],
    ///   [`Error::InvalidMixWeights`], required processing, the `src` length,
    ///   the geometry, the colour levels, the `GainMap`s and then
    ///   `OpcodeList1`, the `dst` length,
    ///   `OpcodeList3` (parse, and the bounds rule under `FullActiveArea`), the
    ///   CFA ([`Error::NotAColorFilterArray`] for a mono file), the per-plane
    ///   warp (when red's or blue's set differs from green's:
    ///   [`Error::UnsupportedWarpTangentialTerms`] for the first set with a
    ///   tangential term, then [`Error::UnsupportedWarpFold`]), the colour
    ///   calibration, [`Error::MixRowOutOfRange`], then the scratch length.
    ///   `W`'s own tangential terms are refused by the applier, as on the mono
    ///   develop.
    ///   Nothing is written to `dst` or the scratch before every check passes.
    /// - **Sizing:** [`output_dimensions_with`] is unchanged by the mix (it
    ///   checks the weights); [`scratch_len`] is the band scratch (module
    ///   docs, "Allocation"), plus the chromatic-aberration ring and column
    ///   table when red and blue are resampled.
    /// - **Versions:** the output is fixed by ([`crate::DEVELOP_VERSION`],
    ///   [`crate::color::MONO_MIX_VERSION`], options, weights included).
    pub mono_mix: Option<[Rational; 3]>,
    /// The resampling kernel of the lens-correction warp (`SPEC-129`,
    /// `DEC-106`). Default [`WarpKernel::Bilinear`], exactly
    /// [`develop_into`]. [`WarpKernel::CatmullRom`] is sharper: it keeps more
    /// fine detail and more noise, can overshoot at a hard edge (clamped to
    /// `[0, 65535]`), and takes longer.
    ///
    /// It applies to the mono develop and to the developed mix
    /// ([`DevelopOptions::mono_mix`]), at every framing, orientation,
    /// [`DevelopOptions::warp_alpha`] and thread count. It changes neither the
    /// scratch length nor any error.
    ///
    /// **It has no effect** when no warp is applied: a file without a
    /// `WarpRectilinear`, an identity one, or `warp_alpha` 0. The mix's
    /// lateral chromatic-aberration step stays bilinear under either kernel
    /// (`DEC-106` item 5), and the colour develop
    /// ([`crate::color::develop_color_into`]) takes no options, so it ignores
    /// this one.
    pub warp_kernel: WarpKernel,
}

impl Default for DevelopOptions {
    /// [`Framing::StandardCrop`], `apply_orientation: true`,
    /// `warp_alpha: 1.0`, [`BlackLevels::FirstValue`], `mono_mix: None` and
    /// [`WarpKernel::Bilinear`]: exactly [`develop_into`].
    fn default() -> DevelopOptions {
        DevelopOptions {
            framing: Framing::StandardCrop,
            apply_orientation: true,
            warp_alpha: 1.0,
            black_levels: BlackLevels::FirstValue,
            mono_mix: None,
            warp_kernel: WarpKernel::Bilinear,
        }
    }
}

/// Which `BlackLevel` value each photosite's black comes from
/// ([`DevelopOptions::black_levels`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum BlackLevels {
    /// The first `BlackLevel` value for every photosite: [`develop_into`]'s
    /// behaviour. The default.
    #[default]
    FirstValue,
    /// `BlackLevel` indexed by `BlackLevelRepeatDim`, the pattern's origin at
    /// the `ActiveArea` top-left (DNG 1.7). For a converted (CFA-removed)
    /// camera developed as monochrome, and for any plane with a black
    /// pattern. Every photosite scales by white minus the pattern's maximum
    /// black, as the DNG specification's Rescaling step defines (`DEC-070`).
    PerPosition,
}

/// Which rectangle of the active area [`develop_with_into`] outputs
/// ([`DevelopOptions::framing`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum Framing {
    /// `DefaultCropOrigin`/`DefaultCropSize` within `ActiveArea` — the
    /// image a consumer would display, and [`develop_into`]'s output. The
    /// default.
    #[default]
    StandardCrop,
    /// The whole `ActiveArea` (the whole raw plane when the tag is absent):
    /// every sample the file declares active, including the border
    /// `DefaultCrop` trims. `DefaultCrop` is still validated, only not
    /// applied.
    ///
    /// **Not every one of them is image.** The rectangle is the file's own
    /// claim, and nothing here checks it. In most Leica Q2 Monochrom files
    /// examined (311 of 342) the last rows of the `ActiveArea`, up to 18 of
    /// its 5632 and all outside `DefaultCrop`, hold values that are not image
    /// data, and they are returned like any other sample. A lens correction
    /// moves the output away from them: in the one frame measured, with
    /// [`WarpKernel::Bilinear`], they reached the output at
    /// [`DevelopOptions::warp_alpha`] 0.30 and below and not at 0.35 and
    /// above. [`Framing::StandardCrop`] never outputs those rows.
    ///
    /// Refused with
    /// [`Error::UnsupportedWarpedFullActiveArea`] when `OpcodeList3` carries
    /// a `WarpRectilinear` that, lerped to [`DevelopOptions::warp_alpha`], is
    /// not the identity and could sample outside the image, where its
    /// clamped edge samples would be visible (`DEC-059` §3, `DEC-024`).
    FullActiveArea,
}

/// Rewrite the resolved, already-validated geometry for `options`
/// (`DEC-058` §3). Validation is [`resolve_geometry`]'s job and has already
/// run; this only changes what the passes downstream read, so none of them
/// grows an option-specific branch.
fn apply_options(mut geometry: Geometry, options: &DevelopOptions) -> Geometry {
    match options.framing {
        Framing::StandardCrop => {}
        Framing::FullActiveArea => {
            geometry.crop_origin_x = 0;
            geometry.crop_origin_y = 0;
            geometry.crop_width = geometry.active_width;
            geometry.crop_height = geometry.active_height;
        }
    }
    if !options.apply_orientation {
        geometry.orientation = 1;
    }
    geometry
}

/// The developed image's dimensions the caller must size `dst` to, without
/// running the transform itself — mirrors how a caller of
/// [`crate::plane::unpack_into`] computes `sensor.width * sensor.height`
/// itself before allocating.
///
/// Exactly [`output_dimensions_with`] with [`DevelopOptions::default()`].
///
/// # Errors
///
/// Whatever [`develop_into`] would reject about `sensor`'s geometry — see its
/// docs. Never fails on `src`/`dst`, because neither is examined here.
pub fn output_dimensions(sensor: &Sensor) -> Result<(u32, u32), Error> {
    output_dimensions_with(sensor, &DevelopOptions::default())
}

/// The dimensions [`develop_with_into`] writes for `options`: the framed
/// size (the `DefaultCrop` size, or the `ActiveArea` size under
/// [`Framing::FullActiveArea`]), swapped for an `Orientation` of 5-8 only
/// when `options.apply_orientation` is set.
///
/// Does not read the opcode lists, so it returns the active size even for a
/// sensor [`develop_with_into`] will refuse with
/// [`Error::UnsupportedWarpedFullActiveArea`].
///
/// # Errors
///
/// [`Error::InvalidWarpAlpha`] first, for a
/// [`DevelopOptions::warp_alpha`] outside `[0, 1]`; then, with
/// [`DevelopOptions::mono_mix`] set, [`Error::InvalidMixWeights`] (the
/// dimensions are the same with and without the mix, and the CFA, levels and
/// calibration are not read). Then whatever
/// [`develop_with_into`] would reject about `sensor`'s geometry, under every
/// options value (`DEC-058` §3): [`Error::InvalidActiveArea`],
/// [`Error::InvalidDefaultCrop`], [`Error::UnsupportedOrientation`].
pub fn output_dimensions_with(
    sensor: &Sensor,
    options: &DevelopOptions,
) -> Result<(u32, u32), Error> {
    validate_warp_alpha(options)?;
    validate_mix_weights(options)?;
    let geometry = apply_options(resolve_geometry(sensor)?, options);
    Ok(oriented_dimensions(
        geometry.orientation,
        geometry.crop_width,
        geometry.crop_height,
    ))
}

/// `DEC-059` §2, step 0 of [`develop_with_into`]: `warp_alpha` must be a
/// finite value in `[0, 1]`. `RangeInclusive::contains` is false for NaN and
/// for either infinity, and true for `-0.0`.
fn validate_warp_alpha(options: &DevelopOptions) -> Result<(), Error> {
    if (0.0..=1.0).contains(&options.warp_alpha) {
        Ok(())
    } else {
        Err(Error::InvalidWarpAlpha {
            warp_alpha: options.warp_alpha,
        })
    }
}

/// `SPEC-093` rank 1 (`DEC-084` item 7): with [`DevelopOptions::mono_mix`]
/// set, its weights must satisfy `DEC-083` §1 ([`Error::InvalidMixWeights`]);
/// returns them as `f64`, or `None` without the mix.
fn validate_mix_weights(options: &DevelopOptions) -> Result<Option<[f64; 3]>, Error> {
    options
        .mono_mix
        .as_ref()
        .map(crate::color::developed_mix_weights)
        .transpose()
}

/// `OpcodeList3`'s first `WarpRectilinear` lerped to `alpha`
/// ([`crate::opcode::WarpRect::lerp`]), or `None` when the list is absent,
/// carries none, or the lerped warp is the identity (which this path skips —
/// so `alpha = 0` skips every warp).
fn non_identity_warp(
    sensor: &Sensor,
    alpha: f64,
) -> Result<Option<crate::opcode::WarpRect>, Error> {
    let warp = match &sensor.opcode_list_3 {
        Some(bytes) => crate::opcode::parse_warp_rectilinear(bytes)?,
        None => None,
    };
    Ok(warp
        .map(|w| w.lerp(alpha))
        .filter(|w| !crate::warp::is_identity(w)))
}

/// The warp a develop applies: [`non_identity_warp`] (`K1`) for the mono
/// develop; under the developed mix `W`, the first `WarpRectilinear`'s
/// consumer warp ([`crate::opcode::sensor_geometry_warp`]: green's set for
/// `N = 3` on a colour file, the one set for `N = 1`), whatever its flags,
/// lerped to `alpha` and dropped when the identity (`SPEC-100`, `DEC-088` item
/// 3). The mix's plane is CA-corrected, so `W` is the one warp left: an `N`
/// other than 1 or 3 is [`Error::MalformedOpcodeParams`] `{ id: 1, .. }` for a
/// mandatory warp (an optional one whose block cannot be read is skipped,
/// `SPEC-126`, `DEC-104`).
/// [`scratch_len`] and [`develop_core`] both ask this, so their scratch sizes
/// agree.
fn develop_warp(
    sensor: &Sensor,
    alpha: f64,
    mix: bool,
) -> Result<Option<crate::opcode::WarpRect>, Error> {
    if !mix {
        return non_identity_warp(sensor, alpha);
    }
    Ok(crate::opcode::sensor_geometry_warp(sensor)?
        .map(|warp| warp.consumer().lerp(alpha))
        .filter(|w| !crate::warp::is_identity(w)))
}

/// Map a destination (post-orientation) pixel to its position within the
/// **crop rectangle** — `(0..crop_width, 0..crop_height)`, before the
/// active-area and crop-origin offsets are added back in.
///
/// The eight cases are TIFF/Exif `Orientation`'s own semantics: which edge of
/// the correctly-oriented image the stored data's row 0 and column 0
/// correspond to. Derived by hand from that table (module doc, "Provenance")
/// and verified against a worked 2x3 example in this module's tests for all
/// eight values; `SPEC-014` `AC5` exercises 1 and 6 against real corpus
/// frames, the only two orientations any held file carries.
fn crop_source_coords(
    orientation: u32,
    out_x: u32,
    out_y: u32,
    crop_width: u32,
    crop_height: u32,
) -> (u32, u32) {
    let flip_x = |v: u32| crop_width.saturating_sub(1).saturating_sub(v);
    let flip_y = |v: u32| crop_height.saturating_sub(1).saturating_sub(v);
    match orientation {
        1 => (out_x, out_y),
        2 => (flip_x(out_x), out_y),
        3 => (flip_x(out_x), flip_y(out_y)),
        4 => (out_x, flip_y(out_y)),
        5 => (out_y, out_x),
        6 => (out_y, flip_y(out_x)),
        7 => (flip_x(out_y), flip_y(out_x)),
        8 => (flip_x(out_y), out_x),
        // Unreachable: `orientation` is validated to `1..=8` before this is
        // ever called. A total match rather than a partial one, so this
        // function has no panicking path at all (`no-panics-on-untrusted-input`).
        _ => (0, 0),
    }
}

/// The inverse of [`crop_source_coords`]: map a pixel's position **within the
/// crop rectangle** — `(0..crop_width, 0..crop_height)` — to its destination
/// (post-orientation) position. Orientations 1-4 keep a `crop_width ×
/// crop_height` output; 5-8 transpose it to `crop_height × crop_width`.
///
/// The mono path gathers (output → source, [`crop_source_coords`]); the colour
/// path (`SPEC-050`, `DEC-043`) scatters each developed pixel straight into its
/// output slot as the fused kernel emits it, so it needs the source → output
/// direction. Derived by solving each of [`crop_source_coords`]'s eight cases
/// for `(out_x, out_y)`: the mirrors (2, 3, 4) and the transpose (5) and its
/// 180° companion (7) are their own inverses; the two 90° rotations (6, 8) swap
/// roles with each other. Pinned by
/// `output_coords_from_crop_is_the_inverse_of_crop_source_coords`, a round trip
/// over every crop pixel of several shapes for all eight orientations.
pub(crate) fn output_coords_from_crop(
    orientation: u32,
    crop_x: u32,
    crop_y: u32,
    crop_width: u32,
    crop_height: u32,
) -> (u32, u32) {
    let flip_x = |v: u32| crop_width.saturating_sub(1).saturating_sub(v);
    let flip_y = |v: u32| crop_height.saturating_sub(1).saturating_sub(v);
    match orientation {
        1 => (crop_x, crop_y),
        2 => (flip_x(crop_x), crop_y),
        3 => (flip_x(crop_x), flip_y(crop_y)),
        4 => (crop_x, flip_y(crop_y)),
        5 => (crop_y, crop_x),
        6 => (flip_y(crop_y), crop_x),
        7 => (flip_y(crop_y), flip_x(crop_x)),
        8 => (crop_y, flip_x(crop_x)),
        // Unreachable: `orientation` is validated to `1..=8` before this is
        // ever called; a total match keeps this function panic-free.
        _ => (0, 0),
    }
}

/// `BlackLevel`/`WhiteLevel`, defaults applied, validated to a non-empty
/// range.
///
/// `WhiteLevel`'s DNG default when absent is `2^BitsPerSample - 1` — the
/// widest range the sample width can represent. Untested by any corpus file
/// (every decodable file carries an explicit `WhiteLevel`); only a hand-built
/// fixture reaches it.
fn resolve_levels(sensor: &Sensor) -> Result<(u32, u32), Error> {
    let black = sensor.black_level.unwrap_or(0);
    let white = resolve_white(sensor);
    if black >= white {
        return Err(Error::InvalidLevels {
            black_level: black,
            white_level: white,
        });
    }
    Ok((black, white))
}

/// Each photosite's black, resolved for one develop (`SPEC-066`,
/// `DEC-061` §3). `Copy` and borrowed from `sensor.black_levels`, so
/// resolving it allocates nothing.
#[derive(Clone, Copy)]
enum Blacks<'a> {
    /// One black for every photosite: [`BlackLevels::FirstValue`], and any
    /// `PerPosition` pattern whose values are all equal (or absent).
    Uniform(u32),
    /// `values[row × cols + col]`, with `row = (raw_y − top) mod rows` and
    /// `col = (raw_x − left) mod cols`. `values.len() == rows × cols`, both
    /// at least 1, checked by [`resolve_levels_with`].
    ///
    /// `range` is `W − B`, white minus the pattern's maximum black, resolved
    /// once (`DEC-070` §1): every photosite scales by it, whatever its own
    /// black ([`normalize_range`]).
    Pattern {
        values: &'a [u32],
        rows: u32,
        cols: u32,
        left: u32,
        top: u32,
        range: u32,
    },
}

impl Blacks<'_> {
    /// The black of the photosite at raw `(raw_x, raw_y)`. Total: the
    /// passes read only inside `ActiveArea`, so `raw ≥ origin` and the index
    /// is in range; the fallbacks are never reached.
    fn at(&self, raw_x: u32, raw_y: u32) -> u32 {
        match *self {
            Blacks::Uniform(black) => black,
            Blacks::Pattern {
                values,
                rows,
                cols,
                left,
                top,
                range: _,
            } => {
                let row = raw_y.checked_sub(top).and_then(|v| v.checked_rem(rows));
                let col = raw_x.checked_sub(left).and_then(|v| v.checked_rem(cols));
                row.zip(col)
                    .and_then(|(row, col)| row.checked_mul(cols)?.checked_add(col))
                    .and_then(|i| usize::try_from(i).ok())
                    .and_then(|i| values.get(i).copied())
                    .unwrap_or(0)
            }
        }
    }
}

/// [`resolve_levels`] for `options.black_levels` (`DEC-061` §3).
/// [`BlackLevels::FirstValue`] is [`resolve_levels`] exactly.
///
/// Under [`BlackLevels::PerPosition`] the pattern's maximum black `B` is
/// taken once (`DEC-070` §1). `W ≤ B` is [`Error::InvalidLevels`], reporting
/// `B` (`DEC-070` §3), and every photosite scales by `W − B`.
fn resolve_levels_with<'a>(
    sensor: &'a Sensor,
    options: &DevelopOptions,
) -> Result<(Blacks<'a>, u32), Error> {
    let values = sensor.black_levels.as_slice();
    if options.black_levels == BlackLevels::FirstValue || values.is_empty() {
        let (black, white) = resolve_levels(sensor)?;
        return Ok((Blacks::Uniform(black), white));
    }
    let white = resolve_white(sensor);
    let [rows, cols] = black_pattern_dims(sensor)?;
    // `values` is non-empty here, so the fallback is never taken.
    let max_black = values.iter().copied().max().unwrap_or(0);
    if max_black >= white {
        return Err(Error::InvalidLevels {
            black_level: max_black,
            white_level: white,
        });
    }
    // All equal (a 1×1 pattern included): today's scalar loop, no per-pixel
    // index at all.
    if let Some(&first) = values.first() {
        if values.iter().all(|&v| v == first) {
            return Ok((Blacks::Uniform(first), white));
        }
    }
    let (left, top) = sensor
        .active_area
        .map_or((0, 0), |area| (area.left, area.top));
    Ok((
        Blacks::Pattern {
            values,
            rows,
            cols,
            left,
            top,
            range: white.saturating_sub(max_black),
        },
        white,
    ))
}

/// `BlackLevelRepeatDim` as `[rows, cols]`, checked against `BlackLevel`'s
/// count (`DEC-061` §3), for a non-empty `sensor.black_levels`. The DNG default
/// `[1, 1]` stands in for an absent or malformed repeat dim. Anything but
/// `rows, cols ≥ 1` with `rows × cols == black_levels.len()` (checked
/// arithmetic) is [`Error::InvalidBlackLevelPattern`].
///
/// Shared by the mono `PerPosition` resolve ([`resolve_levels_with`]) and the
/// colour normalizer (`SPEC-075`, `DEC-068` §2), so both paths refuse the same
/// patterns. Callers handle an empty `black_levels` first.
pub(crate) fn black_pattern_dims(sensor: &Sensor) -> Result<[u32; 2], Error> {
    let count = sensor.black_levels.len();
    let [rows, cols] = sensor.black_level_repeat_dim.unwrap_or([1, 1]);
    let fits = rows >= 1
        && cols >= 1
        && rows.checked_mul(cols).and_then(|n| usize::try_from(n).ok()) == Some(count);
    if !fits {
        return Err(Error::InvalidBlackLevelPattern {
            repeat_rows: rows,
            repeat_cols: cols,
            count,
        });
    }
    Ok([rows, cols])
}

/// `WhiteLevel`, or its DNG default `2^BitsPerSample - 1` when absent
/// ([`resolve_levels`]). Per sample, never per position (`DEC-061` §3).
fn resolve_white(sensor: &Sensor) -> u32 {
    sensor
        .white_level
        .unwrap_or_else(|| max_value_for_bits(sensor.bits_per_sample).unwrap_or(u32::MAX))
}

/// `2^bits - 1`, without the panicking `pow`/shift operators
/// `clippy::arithmetic_side_effects` denies at the crate root. `None` if
/// `bits` is large enough that `2^bits` does not fit `u32` — a malformed
/// `BitsPerSample` this function declines to guess about rather than wrap.
fn max_value_for_bits(bits: u32) -> Option<u32> {
    2u32.checked_pow(bits)?.checked_sub(1)
}

/// Map one raw sample through `[BlackLevel, WhiteLevel] -> [0, u16::MAX]`.
///
/// **`AC2`'s chosen behaviour (`DEC-018`): clamp.** A sample outside the
/// range is clamped to `[black, white]` before scaling, so it maps to exactly
/// 0 or exactly `u16::MAX` rather than wrapping or producing a value outside
/// the normalized range. Both measured real files have samples below
/// `BlackLevel` (`AC2` is live on the first file, not hypothetical) and both
/// reach `WhiteLevel` exactly.
///
/// Integer arithmetic throughout (`DEC-002`'s determinism concern applies to
/// this affine map just as much as a tone curve — no `powf`, no per-target
/// rounding differences). `white > black` is guaranteed by
/// [`resolve_levels`]'s own check before this is ever called.
fn normalize(sample: u16, black: u32, white: u32) -> u16 {
    let clamped = u32::from(sample).clamp(black, white);
    let numerator = u64::from(clamped.saturating_sub(black)).saturating_mul(u64::from(u16::MAX));
    let denominator = u64::from(white.saturating_sub(black));
    // Round to nearest rather than truncate, so the interior isn't biased
    // low. `denominator` is never 0 here (`resolve_levels`), but the
    // fallback keeps this function total rather than trusting the caller.
    let half = denominator.checked_div(2).unwrap_or(0);
    let scaled = numerator
        .checked_add(half)
        .and_then(|v| v.checked_div(denominator))
        .unwrap_or(0);
    u16::try_from(scaled).unwrap_or(u16::MAX)
}

/// Map one raw sample whose black is `black` onto `[0, u16::MAX]` by the
/// plane's range `W − B` (`DEC-070` §1): `⌊clamp(v − b, 0, W − B) · 65535 /
/// (W − B) + ½⌋`, the same integer affine map as [`normalize`] with only the
/// denominator changed. The clip at `W − B` is the DNG specification's
/// "rescaled values above 1.0 should be clipped": a photosite whose black is
/// below `B` reaches full scale slightly before raw white.
///
/// With `range == W − b` this is [`normalize`] exactly. A zero `range` maps
/// everything to 0 rather than dividing by zero; the callers' levels checks
/// refuse it first.
pub(crate) fn normalize_range(sample: u16, black: u32, range: u32) -> u16 {
    let shifted = u32::from(sample).saturating_sub(black).min(range);
    let numerator = u64::from(shifted).saturating_mul(u64::from(u16::MAX));
    let denominator = u64::from(range);
    let half = denominator.checked_div(2).unwrap_or(0);
    let scaled = numerator
        .checked_add(half)
        .and_then(|v| v.checked_div(denominator))
        .unwrap_or(0);
    u16::try_from(scaled).unwrap_or(u16::MAX)
}

/// The eight 3x3-neighbour offsets, excluding the centre — `SPEC-017`'s
/// `## Notes for the Implementer`, rule 1.
const NEIGHBOR_OFFSETS: [(i8, i8); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

/// Apply `delta` (`-1`, `0`, or `1`) to `v`, returning `None` if the result
/// would be negative or `>= bound` — the plane-extent exclusion rule
/// (`SPEC-017` Notes rule 1), expressed with `checked_add`/`checked_sub`
/// rather than a signed cast so this stays inside
/// `clippy::arithmetic_side_effects`'s allowed operations.
fn offset_coord(v: u32, delta: i8, bound: u32) -> Option<u32> {
    let candidate = match delta {
        -1 => v.checked_sub(1)?,
        0 => v,
        1 => v.checked_add(1)?,
        _ => return None,
    };
    (candidate < bound).then_some(candidate)
}

/// Row-major index into a `width`-wide plane, bounds-checked against
/// `usize`/`u64` overflow the same way every other index computation in this
/// module is (`crop_orient_normalize_into`, etc.).
fn plane_index(width: u32, x: u32, y: u32) -> Option<usize> {
    u64::from(y)
        .checked_mul(u64::from(width))
        .and_then(|v| v.checked_add(u64::from(x)))
        .and_then(|v| usize::try_from(v).ok())
}

/// The lower-of-two-middles median of a non-empty, ALREADY-SORTED slice
/// (`SPEC-017` Notes rule 3's deterministic tie-break: odd count -> the
/// middle; even count -> the lower of the two middles). `None` only if
/// `sorted` is empty — callers only reach this with `>= 1` element.
fn lower_median(sorted: &[u16]) -> Option<u16> {
    let len = sorted.len();
    let half = len.checked_div(2)?;
    let is_odd = len.checked_rem(2) == Some(1);
    let index = if is_odd { half } else { half.checked_sub(1)? };
    sorted.get(index).copied()
}

/// `OpcodeList1`'s `FixBadPixelsConstant` (`SPEC-017`, DNG 1.7.0.0 Chapter 7
/// p.95, `src/opcode.rs`'s own module doc for the chapter correction):
/// replace every raw-plane sample equal to `constant`, within
/// `active_area`, with the median of its 3x3 valid neighbours. Mutates
/// `plane` in place — DNG's own semantics for this opcode, not a
/// `develop_into`-specific choice (module docs, "Allocation"). Allocates
/// nothing (`SPEC-065`).
///
/// Candidate pixels are restricted to `active_area` (`## Notes`: the
/// padding columns outside it are not a real image region, matching
/// `dnglab`'s own boundary). Each candidate's NEIGHBOURHOOD is drawn from
/// the full `width x height` plane extent, not clipped to `active_area` — a
/// bad pixel at the active-area edge may still borrow a genuine sensor
/// reading from the padding (Notes rule 1 names the PLANE extent, not
/// `active_area`, as the neighbour boundary).
///
/// # Rules (pre-registered, `SPEC-017`'s `## Notes for the Implementer`)
///
/// 1. Neighbours outside the plane extent (`0..width`, `0..height`) are
///    excluded.
/// 2. Neighbours whose value equals `constant` are excluded (they are
///    themselves bad).
/// 3. With `>= 1` valid neighbour, replace with `lower_median` of the
///    valid ones.
/// 4. With `0` valid neighbours, the pixel is left AT `constant` and is
///    **not** counted in the returned total — `AC5`'s `count > 0` refers to
///    rules 1-3 only. A pixel left this way is still `constant` after this
///    function returns, so a caller can recover that sub-count by
///    rescanning `active_area` for remaining `constant` values (this
///    build's `## Notes`-required separate reporting, kept out of the
///    `AC4`-pinned `Result<usize, Error>` signature rather than widened
///    into a tuple).
///
/// # Required processing — the caller validates
///
/// This is the **applier** of `OpcodeList1`'s `FixBadPixelsConstant`, not a
/// develop entry: it takes no [`crate::ifd::Sensor`], so it cannot see the
/// file's other opcodes or whether a list was unreadable (`SPEC-056`,
/// `DEC-053`). A caller composing its own pipeline from this function owns
/// that question and should ask it first with
/// [`crate::opcode::check_required_processing`] (`DevelopPath::Mono` if it
/// also applies `OpcodeList3`'s `WarpRectilinear`, as [`develop_into`] does).
///
/// # Errors
///
/// [`Error::FixBadPixelsPlaneWrongLength`] if `plane` does not hold exactly
/// `width * height` samples.
pub fn apply_fix_bad_pixels_constant(
    plane: &mut [u16],
    width: u32,
    height: u32,
    active_area: ActiveArea,
    constant: u32,
) -> Result<usize, Error> {
    let expected = u64::from(width).checked_mul(u64::from(height)).ok_or(
        Error::FixBadPixelsPlaneWrongLength {
            expected: u64::MAX,
            actual: plane.len(),
        },
    )?;
    let expected_len =
        usize::try_from(expected).map_err(|_| Error::FixBadPixelsPlaneWrongLength {
            expected,
            actual: plane.len(),
        })?;
    if plane.len() != expected_len {
        return Err(Error::FixBadPixelsPlaneWrongLength {
            expected,
            actual: plane.len(),
        });
    }

    let top = active_area.top.min(height);
    let left = active_area.left.min(width);
    let bottom = active_area.bottom.min(height);
    let right = active_area.right.min(width);
    if bottom <= top || right <= left {
        return Ok(0);
    }

    let mut replaced = 0usize;
    // At most eight neighbours, so a fixed array and a fill count: this pass
    // allocates nothing (`SPEC-065`, `DEC-060` §2).
    let mut neighbours = [0u16; NEIGHBOR_OFFSETS.len()];
    for y in top..bottom {
        for x in left..right {
            let Some(index) = plane_index(width, x, y) else {
                continue;
            };
            let Some(&value) = plane.get(index) else {
                continue;
            };
            if u32::from(value) != constant {
                continue;
            }

            let mut filled = 0usize;
            for (dx, dy) in NEIGHBOR_OFFSETS {
                let Some(nx) = offset_coord(x, dx, width) else {
                    continue;
                };
                let Some(ny) = offset_coord(y, dy, height) else {
                    continue;
                };
                let Some(nidx) = plane_index(width, nx, ny) else {
                    continue;
                };
                let Some(&nv) = plane.get(nidx) else {
                    continue;
                };
                if u32::from(nv) != constant {
                    if let Some(slot) = neighbours.get_mut(filled) {
                        *slot = nv;
                        filled = filled.saturating_add(1);
                    }
                }
            }

            if filled == 0 {
                continue; // rule 4: left at constant, not counted here
            }
            let Some(valid) = neighbours.get_mut(..filled) else {
                continue;
            };
            valid.sort_unstable();
            let Some(median) = lower_median(valid) else {
                continue;
            };
            if let Some(slot) = plane.get_mut(index) {
                *slot = median;
            }
            replaced = replaced.saturating_add(1);
        }
    }

    Ok(replaced)
}

/// Apply every `GainMap` in `opcode_list_2` to an `ActiveArea`-sized,
/// level-normalised stage-2 image, in place (`SPEC-059`, `DEC-069` §4), and
/// return how many `GainMap`s the list held.
///
/// `stage2` is `height` rows of `width` samples, row-major, already black-
/// subtracted and white-scaled to `[0, 65535]`: exactly the image the develop
/// paths apply the maps to, at the DNG stage-2 position (after levels, before
/// `WarpRectilinear`, demosaic, `DefaultCrop` and `Orientation`). Coordinates
/// are relative to the image's own top-left (the `ActiveArea` origin).
///
/// # The rule (`DEC-069` §2)
///
/// For each `GainMap`, in list order:
///
/// - **Area.** `Top ≥ Bottom` or `Left ≥ Right` is the whole image; otherwise
///   the area is intersected with the image, and an area wholly outside it
///   touches nothing.
/// - **Pitch.** Only samples with `(r − Top) mod RowPitch = 0` and
///   `(c − Left) mod ColPitch = 0` are touched (`Top`/`Left` before the
///   intersection; `0` for the whole-image case).
/// - **Plane.** Only `Plane = 0` applies (this image has one plane), with map
///   plane `min(Plane, MapPlanes − 1)`.
/// - **Gain**, bilinear at the pixel centre in `f64`:
///   `fr = ((r + 0.5) / H − MapOriginV) / MapSpacingV` (and `fc` likewise),
///   each index clamped at the grid edge, rows interpolated first.
/// - **Apply.** `v' = ⌊clamp(v / 65535 · g, 0, 1) · 65535 + 0.5⌋`, so each
///   map clips at white and rounds back to `u16` before the next one.
///
/// Optional `GainMap`s apply too, and every `GainMap` counts in the returned
/// total, including one that touches no sample. Other opcodes in the list are
/// ignored.
///
/// # Required processing — the caller validates
///
/// A stage primitive like [`apply_fix_bad_pixels_constant`] (`DEC-053`): it
/// takes no [`crate::ifd::Sensor`], so it does not run
/// [`crate::opcode::check_required_processing`]. A caller composing its own
/// pipeline asks that first.
///
/// Allocates nothing. Nothing is written unless every check passes.
///
/// # Errors
///
/// - [`Error::GainMapImageWrongLength`] if `stage2` does not hold exactly
///   `width * height` samples.
/// - [`Error::Truncated`] for broken list framing.
/// - [`Error::MalformedOpcodeParams`] `{ id: 9, .. }` for any malformed
///   `GainMap` (`DEC-069` §3: a block whose length disagrees with its grid, a
///   zero pitch, point count, `Planes` or `MapPlanes`, a spacing that is not
///   finite and positive, a non-finite origin or gain).
/// - [`Error::TooManyGainMaps`] for more than 16 `GainMap`s.
pub fn apply_gain_maps(
    stage2: &mut [u16],
    width: u32,
    height: u32,
    opcode_list_2: &[u8],
) -> Result<usize, Error> {
    let expected =
        u64::from(width)
            .checked_mul(u64::from(height))
            .ok_or(Error::GainMapImageWrongLength {
                expected: u64::MAX,
                actual: stage2.len(),
            })?;
    if u64::try_from(stage2.len()).ok() != Some(expected) {
        return Err(Error::GainMapImageWrongLength {
            expected,
            actual: stage2.len(),
        });
    }
    let gains = crate::opcode::GainMaps::from_list(opcode_list_2, width, height)?;
    if gains.is_empty() {
        return Ok(0);
    }
    // `width > 0` here: an empty image has nothing to visit, and `chunks_exact`
    // needs a non-zero size.
    let row_len = usize::try_from(width).unwrap_or(usize::MAX).max(1);
    for (r, row) in (0u32..).zip(stage2.chunks_exact_mut(row_len)) {
        for (c, v) in (0u32..).zip(row.iter_mut()) {
            *v = gains.apply(r, c, *v);
        }
    }
    Ok(gains.len())
}

/// `sensor.opcode_list_2`'s `GainMap`s for an `active_width ×
/// active_height` stage 2 (`SPEC-059`), shared by both develop paths; none
/// when the list is absent.
pub(crate) fn resolve_gain_maps(
    sensor: &Sensor,
    active_width: u32,
    active_height: u32,
) -> Result<crate::opcode::GainMaps<'_>, Error> {
    match &sensor.opcode_list_2 {
        Some(bytes) => crate::opcode::GainMaps::from_list(bytes, active_width, active_height),
        None => Ok(crate::opcode::GainMaps::none(active_width, active_height)),
    }
}

/// The output tile edge for the transposed gathers (`DEC-062` §2): 64×64 `u16`
/// is 8 KiB of output per tile with 64 source rows in flight, comfortably L1
/// on small cores. Measured within 5% of 128 on the M4 Pro; not tuned per
/// machine.
const ORIENT_TILE: u32 = 64;

/// Visit every output pixel `(out_x, out_y)` of an `out_width × out_height`
/// image exactly once, in the order both mono gathers walk it (`DEC-062` §1).
///
/// Orientations 5–8 read the source down a column for each output row, so a
/// row-major walk touches a new cache line per pixel. They walk the output in
/// [`ORIENT_TILE`]-square tiles instead: tile rows top to bottom, tiles left to
/// right, pixels row-major within a tile, edge tiles clipped. Orientations 1–4
/// already read along a source row; for them the tile is the whole output,
/// which is exactly the plain row-major walk. Only the order changes, never a
/// pixel's value, so the output is byte-identical either way.
/// It walks output rows `rows` only (`SPEC-108`, `DEC-092`, `DEC-102` rule
/// 3.4): the same tiles, starting at `rows.start` and clipped to `rows.end`,
/// so one band of a threaded gather keeps the transposed walk's cache
/// behaviour. Over `0..out_height` it is the whole output.
#[inline]
fn for_each_out_pixel(
    orientation: u32,
    out_width: u32,
    rows: core::ops::Range<u32>,
    mut visit: impl FnMut(u32, u32),
) {
    let out_height = rows.end;
    let (tile_w, tile_h) = if (5..=8).contains(&orientation) {
        (ORIENT_TILE, ORIENT_TILE)
    } else {
        (out_width, out_height)
    };
    // `step_by` needs a non-zero step; a zero-sized output cannot reach here
    // (`resolve_geometry`), but `max(1)` keeps this total.
    let step_x = usize::try_from(tile_w.max(1)).unwrap_or(usize::MAX);
    let step_y = usize::try_from(tile_h.max(1)).unwrap_or(usize::MAX);
    for tile_y in rows.step_by(step_y) {
        let end_y = tile_y.saturating_add(tile_h).min(out_height);
        for tile_x in (0..out_width).step_by(step_x) {
            let end_x = tile_x.saturating_add(tile_w).min(out_width);
            for out_y in tile_y..end_y {
                for out_x in tile_x..end_x {
                    visit(out_x, out_y);
                }
            }
        }
    }
}

/// A `u32` dimension as a `usize` (saturating on a 16-bit target).
fn to_usize(v: u32) -> usize {
    usize::try_from(v).unwrap_or(usize::MAX)
}

/// A band edge as a `u32` row: band edges never exceed the `u32` dimension
/// they split, so the saturation is never reached.
fn to_u32(v: usize) -> u32 {
    u32::try_from(v).unwrap_or(u32::MAX)
}

/// The crop+orient+normalize pass — the fast, no-warp path: reads directly
/// from the raw plane and writes the final oriented+cropped+normalized
/// image straight into `dst` in one pass. Used when `OpcodeList3` is absent
/// or identity (`develop_into`'s only path before `SPEC-018`, and still the
/// zero-extra-allocation path after it). Assumes `src`/`dst` are already
/// length-checked by the caller.
fn crop_orient_normalize_for(
    sensor: &Sensor,
    geometry: &Geometry,
    levels: &StageTwo<'_>,
    src: &[u16],
    dst: &mut [u16],
    threads: usize,
) -> Result<(), Error> {
    // Branch once, outside the loops: `Uniform` with no `GainMap`
    // monomorphises to today's loop with a constant black (`SPEC-066` §4,
    // `SPEC-059`).
    let white = levels.white;
    let gains = &levels.gains;
    let (left, top) = (geometry.active_left, geometry.active_top);
    match (levels.blacks, gains.is_empty()) {
        (Blacks::Uniform(black), true) => {
            let level = |s, _, _| normalize(s, black, white);
            crop_orient_normalize_bands(sensor, geometry, level, src, dst, threads)
        }
        (pattern @ Blacks::Pattern { range, .. }, true) => {
            let level = |s, x, y| normalize_range(s, pattern.at(x, y), range);
            crop_orient_normalize_bands(sensor, geometry, level, src, dst, threads)
        }
        (Blacks::Uniform(black), false) => {
            let level = |s, x, y| gained(gains, (left, top), x, y, normalize(s, black, white));
            crop_orient_normalize_bands(sensor, geometry, level, src, dst, threads)
        }
        (pattern @ Blacks::Pattern { range, .. }, false) => {
            let level = |s, x, y| {
                let v = normalize_range(s, pattern.at(x, y), range);
                gained(gains, (left, top), x, y, v)
            };
            crop_orient_normalize_bands(sensor, geometry, level, src, dst, threads)
        }
    }
}

/// Stage 2 for one develop: each photosite's black, the white, and
/// `OpcodeList2`'s `GainMap`s (`SPEC-059`, `DEC-069` §1), resolved once by
/// [`develop_core`].
struct StageTwo<'a> {
    blacks: Blacks<'a>,
    white: u32,
    gains: crate::opcode::GainMaps<'a>,
}

/// `v` with `gains` applied at raw photosite `(raw_x, raw_y)`: stage-2
/// coordinates are relative to the `ActiveArea` origin `(left, top)`
/// (`DEC-069` §1). The passes read only inside `ActiveArea`, so the
/// subtraction never underflows; the fallback leaves `v` unchanged.
#[inline]
fn gained(
    gains: &crate::opcode::GainMaps<'_>,
    (left, top): (u32, u32),
    raw_x: u32,
    raw_y: u32,
    v: u16,
) -> u16 {
    match (raw_y.checked_sub(top), raw_x.checked_sub(left)) {
        (Some(r), Some(c)) => gains.apply(r, c, v),
        _ => v,
    }
}

/// [`crop_orient_normalize_into`] over the whole output: on the calling
/// thread at `threads <= 1`, else over `threads` bands of output rows, each a
/// contiguous slice of `dst` (`DEC-102` rule 3.4). Every pixel is the same
/// operations on the same operands in either form, so the bytes do not
/// depend on `threads`.
fn crop_orient_normalize_bands<L>(
    sensor: &Sensor,
    geometry: &Geometry,
    level: L,
    src: &[u16],
    dst: &mut [u16],
    threads: usize,
) -> Result<(), Error>
where
    L: Fn(u16, u32, u32) -> u16 + Sync,
{
    let (out_width, out_height) = oriented_dimensions(
        geometry.orientation,
        geometry.crop_width,
        geometry.crop_height,
    );
    if threads <= 1 {
        crop_orient_normalize_into(sensor, geometry, level, src, dst, 0..out_height);
        return Ok(());
    }
    crate::demosaic::run_row_bands(
        dst,
        to_usize(out_width),
        to_usize(out_height),
        threads,
        |oy0, oy1, band| {
            let rows = to_u32(oy0)..to_u32(oy1);
            crop_orient_normalize_into(sensor, geometry, &level, src, band, rows);
            Ok(())
        },
    )
}

/// The loop [`crop_orient_normalize_for`] runs; `level(sample, raw_x, raw_y)`
/// is the photosite's stage-2 value (levels, then any `GainMap`), read on the
/// raw plane's own coordinates. It writes output rows `rows` into `dst`,
/// whose first sample is row `rows.start`'s first: the band's offset is taken
/// off the output row, once per row, so the one-band walk is the
/// single-thread loop (`DEC-102` rule 3.4).
///
/// It visits the output through [`for_each_out_pixel`]: in 64×64 tiles for
/// Orientations 5–8, whose source reads run down a column, so each tile's 64
/// source rows stay in cache; row by row for 1–4 (`DEC-062`). Only the order
/// changes, never a pixel's value.
fn crop_orient_normalize_into(
    sensor: &Sensor,
    geometry: &Geometry,
    level: impl Fn(u16, u32, u32) -> u16,
    src: &[u16],
    dst: &mut [u16],
    rows: core::ops::Range<u32>,
) {
    let (out_width, _) = oriented_dimensions(
        geometry.orientation,
        geometry.crop_width,
        geometry.crop_height,
    );
    let first_row = rows.start;
    for_each_out_pixel(geometry.orientation, out_width, rows, |out_x, out_y| {
        let (crop_x, crop_y) = crop_source_coords(
            geometry.orientation,
            out_x,
            out_y,
            geometry.crop_width,
            geometry.crop_height,
        );
        // Structurally in-bounds: `resolve_geometry` already proved
        // `active_left + crop_origin_x + crop_width <= sensor.width`
        // (and the `y` equivalent), and `crop_x < crop_width`,
        // `crop_y < crop_height` by this loop's own ranges. The
        // `unwrap_or`/`get().copied().unwrap_or(0)` fallbacks below are
        // never actually reached — kept so this function has no
        // panicking path at all, the same shape as `plane::pow2`.
        let raw_x = geometry
            .active_left
            .checked_add(geometry.crop_origin_x)
            .and_then(|v| v.checked_add(crop_x))
            .unwrap_or(u32::MAX);
        let raw_y = geometry
            .active_top
            .checked_add(geometry.crop_origin_y)
            .and_then(|v| v.checked_add(crop_y))
            .unwrap_or(u32::MAX);
        let src_index = u64::from(raw_y)
            .checked_mul(u64::from(sensor.width))
            .and_then(|v| v.checked_add(u64::from(raw_x)))
            .and_then(|v| usize::try_from(v).ok())
            .unwrap_or(usize::MAX);
        let sample = src.get(src_index).copied().unwrap_or(0);

        let out_index = u64::from(out_y.wrapping_sub(first_row))
            .checked_mul(u64::from(out_width))
            .and_then(|v| v.checked_add(u64::from(out_x)))
            .and_then(|v| usize::try_from(v).ok())
            .unwrap_or(usize::MAX);
        if let Some(slot) = dst.get_mut(out_index) {
            *slot = level(sample, raw_x, raw_y);
        }
    });
}

/// The warp path's first stage: normalize the `ActiveArea` window (and ONLY
/// that window — no `DefaultCrop`, no `Orientation` yet) into `dst_active`,
/// `active_width * active_height` samples. This is the coordinate space
/// `WarpRectilinear` operates in (`develop_into`'s module doc, "Pipeline
/// order") — DNG 1.7 Chapter 4: `DefaultCropOrigin`/`Size` describe the
/// "final image area", extracted from an already-fully-processed
/// (opcode-lists included) `ActiveArea`-sized image, not the other way
/// round. Assumes `src`/`dst_active` are already length-checked by the
/// caller.
fn normalize_active_area_for(
    sensor: &Sensor,
    geometry: &Geometry,
    levels: &StageTwo<'_>,
    src: &[u16],
    dst_active: &mut [u16],
    threads: usize,
) -> Result<(), Error> {
    let white = levels.white;
    let gains = &levels.gains;
    let (left, top) = (geometry.active_left, geometry.active_top);
    match (levels.blacks, gains.is_empty()) {
        (Blacks::Uniform(black), true) => {
            let level = |s, _, _| normalize(s, black, white);
            normalize_active_area_bands(sensor, geometry, level, src, dst_active, threads)
        }
        (pattern @ Blacks::Pattern { range, .. }, true) => {
            let level = |s, x, y| normalize_range(s, pattern.at(x, y), range);
            normalize_active_area_bands(sensor, geometry, level, src, dst_active, threads)
        }
        (Blacks::Uniform(black), false) => {
            let level = |s, x, y| gained(gains, (left, top), x, y, normalize(s, black, white));
            normalize_active_area_bands(sensor, geometry, level, src, dst_active, threads)
        }
        (pattern @ Blacks::Pattern { range, .. }, false) => {
            let level = |s, x, y| {
                let v = normalize_range(s, pattern.at(x, y), range);
                gained(gains, (left, top), x, y, v)
            };
            normalize_active_area_bands(sensor, geometry, level, src, dst_active, threads)
        }
    }
}

/// [`normalize_active_area_rows`] over every `ActiveArea` row: on the calling
/// thread at `threads <= 1`, else over bands of `ActiveArea` rows, each a
/// contiguous run of `dst_active` (`DEC-102` rule 3.2). The bands are joined
/// before this returns, so the warp that follows reads a finished plane.
fn normalize_active_area_bands<L>(
    sensor: &Sensor,
    geometry: &Geometry,
    level: L,
    src: &[u16],
    dst_active: &mut [u16],
    threads: usize,
) -> Result<(), Error>
where
    L: Fn(u16, u32, u32) -> u16 + Sync,
{
    if threads <= 1 {
        normalize_active_area_rows(
            sensor,
            geometry,
            &level,
            src,
            dst_active,
            0..geometry.active_height,
        );
        return Ok(());
    }
    let aw = to_usize(geometry.active_width);
    crate::demosaic::run_row_bands(
        dst_active,
        aw,
        to_usize(geometry.active_height),
        threads,
        |a0, a1, band| {
            let rows = to_u32(a0)..to_u32(a1);
            normalize_active_area_rows(sensor, geometry, &level, src, band, rows);
            Ok(())
        },
    )
}

#[cfg(test)]
fn normalize_active_area_into(
    sensor: &Sensor,
    geometry: &Geometry,
    level: impl Fn(u16, u32, u32) -> u16,
    src: &[u16],
    dst_active: &mut [u16],
) {
    normalize_active_area_rows(
        sensor,
        geometry,
        &level,
        src,
        dst_active,
        0..geometry.active_height,
    );
}

/// The loop [`normalize_active_area_for`] runs, over `ActiveArea` rows `rows`
/// into `dst_active`, whose first sample is row `rows.start`'s first (the
/// offset is taken once per row). The black is taken here, on raw
/// coordinates, BEFORE the warp resamples: black subtraction is per
/// photosite and does not commute with interpolation (`DEC-061` §4). So is
/// the `GainMap`, at stage 2 (`DEC-069` §1).
fn normalize_active_area_rows(
    sensor: &Sensor,
    geometry: &Geometry,
    level: &impl Fn(u16, u32, u32) -> u16,
    src: &[u16],
    dst_active: &mut [u16],
    rows: core::ops::Range<u32>,
) {
    let first = rows.start;
    for ay in rows {
        for ax in 0..geometry.active_width {
            // In-bounds by `resolve_geometry`'s own check
            // (`active_right <= sensor.width`, `active_bottom <=
            // sensor.height`); the fallbacks keep this function total.
            let raw_x = geometry.active_left.saturating_add(ax);
            let raw_y = geometry.active_top.saturating_add(ay);
            let src_index = u64::from(raw_y)
                .checked_mul(u64::from(sensor.width))
                .and_then(|v| v.checked_add(u64::from(raw_x)))
                .and_then(|v| usize::try_from(v).ok())
                .unwrap_or(usize::MAX);
            let sample = src.get(src_index).copied().unwrap_or(0);

            let active_index = u64::from(ay.wrapping_sub(first))
                .checked_mul(u64::from(geometry.active_width))
                .and_then(|v| v.checked_add(u64::from(ax)))
                .and_then(|v| usize::try_from(v).ok())
                .unwrap_or(usize::MAX);
            if let Some(slot) = dst_active.get_mut(active_index) {
                *slot = level(sample, raw_x, raw_y);
            }
        }
    }
}

/// [`normalize_active_area_for`] in place (`SPEC-120`, `DEC-101` item 3):
/// `plane` is the fixed copy of the raw plane (`sensor.width ×
/// sensor.height`), and each `ActiveArea` sample is normalized where it lies,
/// by the same `level` closures on the same `(sample, raw_x, raw_y)`. Samples
/// outside the `ActiveArea` stay raw; the framed warp never reads them.
fn normalize_active_area_in_place_for(
    sensor: &Sensor,
    geometry: &Geometry,
    levels: &StageTwo<'_>,
    plane: &mut [u16],
    threads: usize,
) -> Result<(), Error> {
    let white = levels.white;
    let gains = &levels.gains;
    let (left, top) = (geometry.active_left, geometry.active_top);
    match (levels.blacks, gains.is_empty()) {
        (Blacks::Uniform(black), true) => {
            let level = |s, _, _| normalize(s, black, white);
            normalize_active_area_in_place_bands(sensor, geometry, level, plane, threads)
        }
        (pattern @ Blacks::Pattern { range, .. }, true) => {
            let level = |s, x, y| normalize_range(s, pattern.at(x, y), range);
            normalize_active_area_in_place_bands(sensor, geometry, level, plane, threads)
        }
        (Blacks::Uniform(black), false) => {
            let level = |s, x, y| gained(gains, (left, top), x, y, normalize(s, black, white));
            normalize_active_area_in_place_bands(sensor, geometry, level, plane, threads)
        }
        (pattern @ Blacks::Pattern { range, .. }, false) => {
            let level = |s, x, y| {
                let v = normalize_range(s, pattern.at(x, y), range);
                gained(gains, (left, top), x, y, v)
            };
            normalize_active_area_in_place_bands(sensor, geometry, level, plane, threads)
        }
    }
}

/// [`normalize_active_area_in_place_rows`] over every `ActiveArea` row: on the
/// calling thread at `threads <= 1`, else over bands of `ActiveArea` rows,
/// each a disjoint run of whole plane rows (`DEC-102` rule 3.2), joined
/// before this returns.
fn normalize_active_area_in_place_bands<L>(
    sensor: &Sensor,
    geometry: &Geometry,
    level: L,
    plane: &mut [u16],
    threads: usize,
) -> Result<(), Error>
where
    L: Fn(u16, u32, u32) -> u16 + Sync,
{
    if threads <= 1 {
        normalize_active_area_in_place_rows(
            sensor,
            geometry,
            &level,
            plane,
            0..geometry.active_height,
            0,
        );
        return Ok(());
    }
    // Bands of `ActiveArea` rows, each a disjoint run of whole plane rows;
    // a band's first sample is plane index `(top + a0)·W`.
    let w = to_usize(sensor.width);
    let top = to_usize(geometry.active_top);
    let start = top.saturating_mul(w);
    let rows = to_usize(geometry.active_height);
    // In the plane by `resolve_geometry`'s own check (`active_bottom <=
    // sensor.height`), so the empty fallback never runs.
    let Some(area_rows) = plane.get_mut(start..start.saturating_add(rows.saturating_mul(w))) else {
        return Ok(());
    };
    crate::demosaic::run_row_bands(area_rows, w, rows, threads, |a0, a1, band| {
        let range = to_u32(a0)..to_u32(a1);
        let first = top.saturating_add(a0).saturating_mul(w);
        normalize_active_area_in_place_rows(sensor, geometry, &level, band, range, first);
        Ok(())
    })
}

#[cfg(test)]
fn normalize_active_area_in_place(
    sensor: &Sensor,
    geometry: &Geometry,
    level: impl Fn(u16, u32, u32) -> u16,
    plane: &mut [u16],
) {
    normalize_active_area_in_place_rows(
        sensor,
        geometry,
        &level,
        plane,
        0..geometry.active_height,
        0,
    );
}

/// The loop [`normalize_active_area_in_place_for`] runs, row by row, over
/// `ActiveArea` rows `rows` of a plane slice whose first sample is plane index
/// `first`: each sample is read and written at its own raw index, so the
/// plane it leaves does not depend on the order (or banding) of the rows. The
/// black and the `GainMap` are taken on raw coordinates before the warp, as
/// in [`normalize_active_area_rows`] (`DEC-061` §4, `DEC-069` §1).
fn normalize_active_area_in_place_rows(
    sensor: &Sensor,
    geometry: &Geometry,
    level: &impl Fn(u16, u32, u32) -> u16,
    plane: &mut [u16],
    rows: core::ops::Range<u32>,
    first: usize,
) {
    let width = usize::try_from(geometry.active_width).unwrap_or(usize::MAX);
    for ay in rows {
        // In-bounds by `resolve_geometry`'s own check (`active_right <=
        // sensor.width`, `active_bottom <= sensor.height`); a row that is
        // not is skipped, which keeps this function total.
        let raw_y = geometry.active_top.saturating_add(ay);
        let start = u64::from(raw_y)
            .checked_mul(u64::from(sensor.width))
            .and_then(|v| v.checked_add(u64::from(geometry.active_left)))
            .and_then(|v| usize::try_from(v).ok())
            .and_then(|v| v.checked_sub(first));
        let row = start
            .and_then(|start| Some(start..start.checked_add(width)?))
            .and_then(|range| plane.get_mut(range));
        let Some(row) = row else { continue };
        for (ax, slot) in (0..geometry.active_width).zip(row.iter_mut()) {
            let raw_x = geometry.active_left.saturating_add(ax);
            *slot = level(*slot, raw_x, raw_y);
        }
    }
}

/// `DefaultCrop` extraction + `Orientation` from a compacted
/// `ActiveArea`-sized buffer (stride `active_width`) into `dst`,
/// `out_width * out_height` samples. The warp path's last stage until
/// `SPEC-120` fused it into `warp_framed_into` (`DEC-101` item 1); kept as
/// the framed warp's test oracle (the warp, then this gather). Assumes
/// `active_src`/`dst` are already length-checked by the caller.
#[cfg(test)]
fn crop_and_orient_from_active_into(
    geometry: &Geometry,
    out_width: u32,
    out_height: u32,
    active_src: &[u16],
    dst: &mut [u16],
) {
    for_each_out_pixel(
        geometry.orientation,
        out_width,
        0..out_height,
        |out_x, out_y| {
            let (crop_x, crop_y) = crop_source_coords(
                geometry.orientation,
                out_x,
                out_y,
                geometry.crop_width,
                geometry.crop_height,
            );
            // In-bounds by `resolve_geometry`'s own check (`crop_origin +
            // crop_size <= active_width/height`); the fallbacks keep this
            // function total.
            let active_x = geometry.crop_origin_x.saturating_add(crop_x);
            let active_y = geometry.crop_origin_y.saturating_add(crop_y);
            let active_index = u64::from(active_y)
                .checked_mul(u64::from(geometry.active_width))
                .and_then(|v| v.checked_add(u64::from(active_x)))
                .and_then(|v| usize::try_from(v).ok())
                .unwrap_or(usize::MAX);
            let sample = active_src.get(active_index).copied().unwrap_or(0);

            let out_index = u64::from(out_y)
                .checked_mul(u64::from(out_width))
                .and_then(|v| v.checked_add(u64::from(out_x)))
                .and_then(|v| usize::try_from(v).ok())
                .unwrap_or(usize::MAX);
            if let Some(slot) = dst.get_mut(out_index) {
                *slot = sample;
            }
        },
    );
}

/// Develop the sensor plane [`crate::plane::unpack_into`] produced into the
/// image a consumer would display: `OpcodeList1`'s `FixBadPixelsConstant`
/// defect correction applied to the raw plane FIRST (`SPEC-017`), levels
/// normalized, `OpcodeList3`'s `WarpRectilinear` geometric correction
/// applied (`SPEC-018`), then the three-stage crop applied and oriented.
///
/// ⚠ **`FixBadPixelsConstant` runs before normalization, not after.** DNG
/// 1.7.0.0 Chapter 7: `OpcodeList1` opcodes act on the raw plane in its own
/// value range (`Constant` is a raw sample value, e.g. `0` on every Q2M
/// frame — nowhere near the normalized `[0, 65535]` range `WhiteLevel`
/// would otherwise scale it into). `docs/measured-q2m-dng.md` line 44 states
/// the same order. See [`apply_fix_bad_pixels_constant`]'s own doc for the
/// replacement rules, and this module's own doc ("Allocation") for the
/// working memory a real `OpcodeList1` and `OpcodeList3` need.
///
/// ⚠ **Pipeline order, corrected from `SPEC-018`'s own design-time
/// assumption.** `SPEC-018`'s own design pass stated "OpcodeList3
/// runs after cropping and orientation" — this build's design-time probe
/// against DNG 1.7.0.0's own tag descriptions found that wrong:
/// `DefaultCropOrigin`/`Size` (§Chapter 4) describe "the origin/size of the
/// FINAL image area... relative to the top-left corner of the `ActiveArea`
/// rectangle", and `OpcodeList3`'s own tag description says it runs "just
/// after \[the raw image\] has been demosaiced" — i.e. on the full
/// `ActiveArea`-sized image, with `DefaultCrop` extracting the smaller
/// "final" display rectangle LAST. The warp therefore runs on the
/// `ActiveArea` window, BEFORE `DefaultCrop` extraction and `Orientation`,
/// not after. (No comparison oracle can confirm this choice either way —
/// see `## No warp-correctness oracle exists` below — so this is verified
/// against the specification text, not a tool.) The display encode
/// (`SPEC-019`'s [`crate::tone`] layer) is not part of this function: it
/// runs on this function's scene-linear output, which is the final image.
///
/// `src` must hold exactly `sensor.width * sensor.height` samples (the
/// uncropped, un-normalised plane) and `dst` must hold exactly
/// [`output_dimensions`]`(sensor)`'s product — the caller computes both, the
/// same caller-owned-buffer shape `DEC-016` chose for `unpack_into`.
///
/// # No warp-correctness oracle exists — read before trusting a score
///
/// `SPEC-020`'s oracle (SSIMULACRA2 against `dnglab analyze --srgb`) CANNOT
/// validate this function's warp stage: `dnglab`/`rawler` do not implement
/// DNG `OpcodeList` processing at all (verified by inspecting the
/// `dnglab/dnglab` source: `OpcodeList1`/`2`/`3` appear only as tag ID
/// constants and `IFD::copy_tag` pass-through calls in
/// `rawler/src/decoders/dng.rs`; `WarpRectilinear` and
/// `FixBadPixelsConstant` appear nowhere in the repository). `--srgb`'s
/// reference render is therefore UNCORRECTED, so a MORE geometrically
/// correct warp scores WORSE against it, not better — this is not a kernel
/// or implementation defect, see the kernel-choice decision, `DEC-024`
/// Finding 2, and the handback's `AC8`/`AC9` finding. Correctness here rests
/// on `tests/warp.rs`'s analytic checks (`AC4`, `AC10`) instead — an exact,
/// independently-derived transcription of DNG 1.7.0.0 §6.4.1, verified
/// against `SPIKE-001`'s measured ~504 px figure on real per-frame
/// coefficients.
///
/// # Allocation — `SPEC-065`, `DEC-060`
///
/// At most **one** internal allocation, of exactly
/// [`scratch_len`]`(sensor, &DevelopOptions::default())` samples, and none
/// when that is 0 (no `FixBadPixelsConstant` and no non-identity
/// `WarpRectilinear`). It holds the fixed copy of the raw plane (P samples),
/// or with a warp alone the normalized `ActiveArea` (A samples), so P at
/// most (module docs, "Allocation"; `SPEC-120`, `DEC-101`). On a Q2M frame:
/// one allocation of 94,887,936 bytes, where it was 189,415,424 before
/// `SPEC-120` and six totalling 283,943,504 before `SPEC-065`. A caller
/// that wants to own that memory uses [`develop_with_scratch_into`], which
/// allocates nothing.
///
/// # Errors
///
/// - [`Error::UnsupportedRequiredOpcode`] (checked first, `SPEC-054`) if any
///   opcode list carries a mandatory opcode this path does not apply — anything
///   but a `GainMap` in `OpcodeList2`, or anything beyond the first
///   `FixBadPixelsConstant` in `OpcodeList1` and the first `WarpRectilinear` in
///   `OpcodeList3`; or [`Error::UnsupportedMandatoryOpcode`] for an
///   unrecognized mandatory ID in any list.
/// - [`Error::MalformedOpcodeParams`] `{ id: 9, .. }` or
///   [`Error::TooManyGainMaps`] for `OpcodeList2`'s `GainMap`s (`SPEC-059`,
///   `DEC-069` §3), after the levels and before the `dst` length. Every
///   `GainMap` in `OpcodeList2` is applied at stage 2 (see
///   [`apply_gain_maps`] for the rule): after levels, before
///   `WarpRectilinear`, `DefaultCrop` and `Orientation`.
/// - [`Error::SourcePlaneWrongLength`] / [`Error::DevelopBufferWrongLength`]
///   if `src`/`dst` do not hold exactly the length required.
/// - [`Error::InvalidActiveArea`] if `ActiveArea` is empty, inverted, or
///   extends past the raw plane.
/// - [`Error::InvalidDefaultCrop`] if `DefaultCropSize` is zero in either
///   dimension, or `DefaultCropOrigin + DefaultCropSize` does not fit inside
///   `ActiveArea`.
/// - [`Error::UnsupportedOrientation`] if `Orientation` is present and
///   outside `1..=8`.
/// - [`Error::InvalidLevels`] if `BlackLevel >= WhiteLevel`.
/// - Whatever [`crate::opcode::parse_fix_bad_pixels_constant`] or
///   [`apply_fix_bad_pixels_constant`] return, if `OpcodeList1` is present
///   — including [`Error::UnsupportedMandatoryOpcode`] if the list carries a
///   DIFFERENT, unrecognized mandatory opcode (`AC6`).
/// - Whatever [`crate::opcode::parse_warp_rectilinear`] or
///   [`crate::warp::apply_warp_into`] return, if `OpcodeList3` is present.
///
/// # Options
///
/// Exactly [`develop_with_into`] with [`DevelopOptions::default()`]
/// (`DEC-058` §2): it delegates, so the two cannot drift. Use
/// [`develop_with_into`] for the uncropped active area or unrotated output.
pub fn develop_into(sensor: &Sensor, src: &[u16], dst: &mut [u16]) -> Result<(), Error> {
    develop_with_into(sensor, src, dst, &DevelopOptions::default())
}

/// [`develop_into`] with [`DevelopOptions`] (`SPEC-063`, `DEC-058`): the same
/// pipeline — `FixBadPixelsConstant`, levels, `WarpRectilinear` over the
/// `ActiveArea`, then framing and orientation — with the framing and the
/// orientation step chosen by `options`. See [`develop_into`] for the
/// pipeline order, the allocation notes and every error it shares. It makes
/// one allocation of exactly [`scratch_len`]`(sensor, options)` samples (none
/// when that is 0); [`develop_with_scratch_into`] is the same develop into
/// caller-owned scratch, with none.
///
/// `dst` must hold exactly [`output_dimensions_with`]`(sensor, options)`'s
/// product. With [`DevelopOptions::mono_mix`] it develops a colour Bayer file
/// to the developed mix (see the field); the colour develop takes no options.
///
/// # Errors
///
/// Every error [`develop_into`] documents, under every options value — an
/// option never skips a tag's validation (`DEC-058` §3) — plus:
///
/// - [`Error::InvalidWarpAlpha`] for a [`DevelopOptions::warp_alpha`] that is
///   not a finite value in `[0, 1]` (`DEC-059` §2). It is checked **first**,
///   before the required-processing check and before any buffer or tag.
/// - [`Error::UnsupportedWarpedFullActiveArea`] for
///   [`Framing::FullActiveArea`] when `OpcodeList3`'s `WarpRectilinear`,
///   lerped to `warp_alpha`, is not the identity and fails `DEC-059` §3's
///   bounds rule (a coefficient not finite, the optical centre outside the
///   image, or the radial scale leaving `[0, 1]`). It is checked after the
///   buffer lengths and before `OpcodeList1` is parsed, so it comes before
///   the `FixBadPixelsConstant` plane copy and before any write to `dst`. A
///   consequence: under `FullActiveArea` a malformed `OpcodeList3` is
///   reported before a malformed `OpcodeList1`; under
///   [`Framing::StandardCrop`] the order is [`develop_into`]'s. The bounds
///   rule reads the radial scale only: a warp with non-zero tangential terms
///   whose radial scale passes reaches
///   [`Error::UnsupportedWarpTangentialTerms`] from the applier, at any
///   `warp_alpha > 0`.
pub fn develop_with_into(
    sensor: &Sensor,
    src: &[u16],
    dst: &mut [u16],
    options: &DevelopOptions,
) -> Result<(), Error> {
    develop_core(sensor, src, dst, Scratch::Allocate, options, 1)
}

/// [`develop_with_into`] over `threads` threads (`SPEC-121`, `DEC-102`):
/// the same develop (the mono develop, the developed mix, every
/// [`DevelopOptions`]), with output **bit-identical** to
/// [`develop_with_into`]'s for every `threads`.
///
/// - **Threads.** `threads` is the caller's; there is no default and no pool.
///   `0` and `1` are the single-thread develop: the same code, the same one
///   allocation, nothing spawned. From `2` the passes run over bands of rows
///   on `std::thread::scope` threads the call spawns and joins before it
///   returns, the calling thread draining the same queue; a thread the OS
///   refuses to spawn leaves its bands to the others, with the same output.
///   No state is kept between calls.
/// - **Bit-identity.** Every check runs on the calling thread before any
///   thread is spawned or any sample written; the bands then partition the
///   writes into disjoint slices, each sample computed by the same operations
///   on the same operands as the single-thread develop, nothing reduced
///   across bands. `OpcodeList1`'s `FixBadPixelsConstant` stays one pass on the
///   calling thread (its result depends on its raster order), and the
///   normalise finishes before any band of the warp starts.
/// - **Allocations.** One allocation of exactly [`scratch_len_threaded`]
///   samples (none when it is 0), plus, from `2` threads, the band
///   bookkeeping: the band queue, the per-band row segments of a transposed
///   unwarped mix and what `std::thread` allocates to spawn. It grows with
///   `threads` and the output's height, never with its area.
/// - **Choosing `threads`.** Pass about the available core count
///   (`std::thread::available_parallelism`), not more (`SPEC-122`, `SPEC-121`
///   FU-1). Under the developed mix the scratch holds one band region per
///   band and the call spawns one thread for every band but one (the
///   calling thread runs a band too), both growing with `threads` up to the
///   strip pass's rows: on a 60 MP Leica Q3 about 122 MB
///   of scratch at one thread, 884 MB at 1,000 and 4.96 GB at `usize::MAX`.
///   Threads beyond the cores add that memory and their spawn cost and no
///   speed. The mono develop's scratch does not grow with `threads`. The
///   count is not capped for you.
///
/// # Errors
///
/// Exactly [`develop_with_into`]'s, in the same order, at every `threads`,
/// with `dst` untouched.
pub fn develop_with_into_threaded(
    sensor: &Sensor,
    src: &[u16],
    dst: &mut [u16],
    options: &DevelopOptions,
    threads: usize,
) -> Result<(), Error> {
    develop_core(sensor, src, dst, Scratch::Allocate, options, threads)
}

/// [`develop_with_into_threaded`] into caller-owned scratch of **exactly**
/// [`scratch_len_threaded`]`(sensor, options, threads)` samples (`SPEC-121`,
/// `DEC-102`), as [`develop_with_scratch_into`] is [`develop_with_into`]'s.
///
/// - **Output** is [`develop_with_into`]'s for every `threads`; the scratch's
///   contents on entry never matter.
/// - **Allocations.** None at `threads <= 1` (`DEC-060` §2). From `2`
///   threads no buffer of samples, only the band bookkeeping
///   [`develop_with_into_threaded`] lists (`DEC-102` rule 5).
/// - **Choosing `threads`.** About the available core count, as
///   [`develop_with_into_threaded`] says: under the developed mix the
///   scratch [`scratch_len_threaded`] asks for, and the threads spawned, grow
///   with `threads` up to the strip pass's rows.
///
/// # Errors
///
/// Exactly [`develop_with_into`]'s, in the same order, plus
/// [`Error::DevelopScratchWrongLength`] when `scratch.len()` is not exactly
/// [`scratch_len_threaded`] for this `threads`, checked after both opcode lists
/// are parsed and before anything is written to `dst` or `scratch`. Under the
/// developed mix a single-thread length passed with `threads >= 2` is refused,
/// not run on fewer bands.
pub fn develop_with_scratch_into_threaded(
    sensor: &Sensor,
    src: &[u16],
    dst: &mut [u16],
    scratch: &mut [u16],
    options: &DevelopOptions,
    threads: usize,
) -> Result<(), Error> {
    develop_core(sensor, src, dst, Scratch::Caller(scratch), options, threads)
}

/// How many `u16` samples of scratch [`develop_with_scratch_into_threaded`]
/// needs for this sensor, these options and `threads` (`SPEC-121`, `DEC-102`
/// rule 4).
///
/// - The mono develop: [`scratch_len`] at every `threads` (no pass needs a
///   band's own memory).
/// - The developed mix: `A1` (the `ActiveArea`, `A` samples, with a
///   non-identity warp; else 0) plus `B` band regions, each the single-thread
///   band's `T + R + C` ([`scratch_len`]'s), with `B = max(1, min(threads,
///   rows))`, `rows` the strip pass's rows (the `ActiveArea`'s height with a
///   warp, the crop's without, under the options' framing).
///
/// So at `threads` `0` and `1` it is [`scratch_len`]. Under the developed
/// mix it grows by one band region per thread up to the strip pass's rows
/// (a 60 MP Leica Q3: about 122 MB at one thread, 884 MB at 1,000, 4.96 GB at
/// `usize::MAX`), so pass about the available core count (`SPEC-122`,
/// `SPEC-121` FU-1). Ask for it rather than computing it: like
/// [`scratch_len`], a later version may need a different amount without the
/// output changing.
///
/// # Errors
///
/// Exactly [`scratch_len`]'s, in the same order, at every `threads`; an
/// overflowing length is [`Error::DevelopScratchWrongLength`]
/// `{ expected: u64::MAX, actual: 0 }`.
pub fn scratch_len_threaded(
    sensor: &Sensor,
    options: &DevelopOptions,
    threads: usize,
) -> Result<usize, Error> {
    scratch_len_for(sensor, options, threads)
}

/// The developed mix's band count for `threads`: one band per thread, at most
/// one per row of the strip pass, at least one.
fn mix_bands(geometry: &Geometry, warp: bool, threads: usize) -> usize {
    crate::demosaic::band_count(crate::color::mix_pass_rows(geometry, warp), threads)
}

/// How many `u16` samples of scratch [`develop_with_scratch_into`] needs for
/// this sensor and these options (`SPEC-065`, `DEC-060`).
///
/// `0` when the develop needs no scratch (no `FixBadPixelsConstant` in
/// `OpcodeList1` and no non-identity `WarpRectilinear` in `OpcodeList3` at
/// [`DevelopOptions::warp_alpha`]); the caller may then pass an empty slice.
/// Otherwise room for a fixed copy of the raw plane (`P` samples, with
/// `FixBadPixelsConstant`, warp or not), or for the normalized `ActiveArea`
/// the warp reads (`A` samples, with a warp alone; `SPEC-120`, `DEC-101`
/// item 4). The threaded scratch form takes [`scratch_len_threaded`]
/// instead, which equals this at one thread (`SPEC-121`).
///
/// It depends only on `(sensor, options)`, but **ask for it rather than
/// hard-coding it**: a later irradiance version may need a different amount
/// for the same file without the output changing (and without a
/// [`crate::DEVELOP_VERSION`] bump).
///
/// It answers "how much scratch", not "will this develop succeed": it reads
/// the geometry and the two opcode lists, but does not run the
/// required-processing check, the levels check or the
/// [`Framing::FullActiveArea`] bounds check. [`develop_with_scratch_into`]
/// still runs all of them.
///
/// # Errors
///
/// - [`Error::InvalidWarpAlpha`] for an out-of-domain
///   [`DevelopOptions::warp_alpha`].
/// - [`Error::InvalidMixWeights`] for ill-formed [`DevelopOptions::mono_mix`]
///   weights. With the mix set, `OpcodeList1` is not parsed, and the length
///   is the band scratch (module docs, "Allocation"; `SPEC-093`, `SPEC-112`),
///   plus the chromatic-aberration ring and column table when red and blue
///   are resampled (`SPEC-100`, `DEC-088` item 4; `DEC-095` item 4). It does
///   not read the levels, the CFA pattern or the
///   calibration, so a mix on a mono file sizes fine and the develop refuses
///   it; to size the ring it reads the warp's sets
///   ([`Error::MalformedOpcodeParams`] `{ id: 1, .. }` for a mandatory warp
///   with an `N` other than 1 or 3; an optional warp whose block cannot be read
///   is skipped, `SPEC-126`) and, for `N = 3` on a CFA sensor, `CFAPlaneColor`
///   ([`Error::UnsupportedCfaPlaneColor`]) and green's fold
///   ([`Error::UnsupportedWarpFold`]).
/// - [`Error::InvalidActiveArea`], [`Error::InvalidDefaultCrop`] or
///   [`Error::UnsupportedOrientation`] from the geometry, as
///   [`output_dimensions_with`] reports them.
/// - Whatever [`crate::opcode::parse_fix_bad_pixels_constant`] or
///   [`crate::opcode::parse_warp_rectilinear`] return for a present list.
/// - [`Error::DevelopScratchWrongLength`] `{ expected: u64::MAX, actual: 0 }`
///   when the length overflows `u64`, and `{ expected: <the length>, actual: 0 }`
///   when it fits `u64` but no `u16` buffer can hold it (more than
///   `isize::MAX / 2` samples: 2^62 on a 64-bit target, 2^30 on a 32-bit one),
///   so the same refusal comes from [`develop_with_into`] before it allocates
///   rather than a capacity-overflow panic (a hostile header whose plane is
///   near `u32::MAX` squared samples; no real plane is).
pub fn scratch_len(sensor: &Sensor, options: &DevelopOptions) -> Result<usize, Error> {
    scratch_len_for(sensor, options, 1)
}

/// [`scratch_len`] and [`scratch_len_threaded`]: the one body, the developed
/// mix's band count taken from `threads` (1 for [`scratch_len`]).
fn scratch_len_for(
    sensor: &Sensor,
    options: &DevelopOptions,
    threads: usize,
) -> Result<usize, Error> {
    validate_warp_alpha(options)?;
    let mix = validate_mix_weights(options)?;
    let geometry = apply_options(resolve_geometry(sensor)?, options);
    if mix.is_some() {
        // The developed mix (`DEC-084` item 6, `DEC-088` item 4): `OpcodeList3`
        // only, never `OpcodeList1` (its fix reads `src` in place and needs no
        // scratch, `DEC-086` item 7): `W`, then the CA halo.
        let warp = develop_warp(sensor, options.warp_alpha, true)?.is_some();
        let halo = crate::color::mix_ca_halo(sensor)?;
        let bands = mix_bands(&geometry, warp, threads);
        return mix_needed_scratch(sensor, &geometry, warp, halo, 0, bands);
    }
    let fix_bad_pixels = match &sensor.opcode_list_1 {
        Some(bytes) => crate::opcode::parse_fix_bad_pixels_constant(bytes)?.is_some(),
        None => false,
    };
    let warp = non_identity_warp(sensor, options.warp_alpha)?.is_some();
    needed_scratch(sensor, &geometry, fix_bad_pixels, warp, 0)
}

/// [`develop_with_into`] into caller-owned scratch, **with no heap
/// allocation at all** (`SPEC-065`, `DEC-060`).
///
/// `scratch` must hold **exactly** [`scratch_len`]`(sensor, options)`
/// samples — the same exact-length rule as `src` and `dst`. A caller reusing
/// one large buffer across frames passes `&mut buf[..len]`. When
/// [`scratch_len`] is `0`, pass an empty slice.
///
/// - **No allocation**, on success and on every error path. The opcode
///   lookups it runs allocate nothing either.
/// - **Scratch contents are unspecified** on entry and on return. Every
///   sample is written before it is read, so the output never depends on
///   what the caller left there; do not read meaning into it afterwards.
/// - **Output is identical** to [`develop_with_into`]`(sensor, src, dst,
///   options)` for every input and options value: the two run the same code,
///   which `develop_with_into` feeds with one allocation of exactly
///   [`scratch_len`] samples.
/// - **The developed mix** too, like [`develop_with_into`], with the strip
///   scratch [`scratch_len`] reports (`SPEC-093`).
///
/// # Errors
///
/// Every error [`develop_with_into`] returns, in the same order, plus
/// [`Error::DevelopScratchWrongLength`] when `scratch.len()` is not exactly
/// [`scratch_len`]. That check runs after both opcode lists are parsed (so a
/// malformed list is reported first) and before anything is written to `dst`
/// or `scratch`.
pub fn develop_with_scratch_into(
    sensor: &Sensor,
    src: &[u16],
    dst: &mut [u16],
    scratch: &mut [u16],
    options: &DevelopOptions,
) -> Result<(), Error> {
    develop_core(sensor, src, dst, Scratch::Caller(scratch), options, 1)
}

/// Where [`develop_core`] gets its scratch: the caller's slice
/// ([`develop_with_scratch_into`]) or one allocation of exactly the needed
/// length ([`develop_with_into`]).
enum Scratch<'a> {
    Caller(&'a mut [u16]),
    Allocate,
}

/// The most `u16` samples one scratch buffer can hold: `Vec<u16>` (and a
/// slice) must fit `isize::MAX` bytes, which is `isize::MAX / 2` samples. On a
/// 32-bit target (wasm32) that is 2^30 - 1, well below `usize::MAX`.
const MAX_SCRATCH_SAMPLES: usize = isize::MAX as usize / core::mem::size_of::<u16>();

/// A scratch length in samples as a `usize`, or
/// [`Error::DevelopScratchWrongLength`] carrying `actual` when no `u16` buffer
/// of that length can exist. `usize::try_from` alone is not enough: on a
/// 64-bit target a length of 2^62 fits `usize` and `vec![0u16; n]` then panics
/// with a capacity overflow, so [`scratch_len`], the caller-scratch check and
/// the allocating develop all refuse here, before any allocation
/// (`PATCH-010`).
fn scratch_samples(expected: u64, actual: usize) -> Result<usize, Error> {
    usize::try_from(expected)
        .ok()
        .filter(|&n| n <= MAX_SCRATCH_SAMPLES)
        .ok_or(Error::DevelopScratchWrongLength { expected, actual })
}

/// `DEC-060` §3's scratch length for a plane of `plane` samples and an active
/// area of `active`, or `None` on overflow. The layout it pays for is in
/// [`run_passes`].
fn layout_len(plane: u64, active: u64, fix_bad_pixels: bool, warp: bool) -> Option<u64> {
    match (fix_bad_pixels, warp) {
        (false, false) => Some(0),
        (true, false) => Some(plane),
        // `SPEC-120`, `DEC-101` item 4: the normalized `ActiveArea`, which
        // the framed warp reads straight into `dst`.
        (false, true) => Some(active),
        // The plane copy, normalized in place and warped from at stride `W`.
        (true, true) => Some(plane),
    }
}

/// [`layout_len`] for this sensor and resolved geometry, as a `usize`, or
/// [`Error::DevelopScratchWrongLength`] carrying `actual` when it cannot be
/// represented.
fn needed_scratch(
    sensor: &Sensor,
    geometry: &Geometry,
    fix_bad_pixels: bool,
    warp: bool,
    actual: usize,
) -> Result<usize, Error> {
    let plane = u64::from(sensor.width).checked_mul(u64::from(sensor.height));
    let active = u64::from(geometry.active_width).checked_mul(u64::from(geometry.active_height));
    let expected = plane
        .zip(active)
        .and_then(|(plane, active)| layout_len(plane, active, fix_bad_pixels, warp))
        .ok_or(Error::DevelopScratchWrongLength {
            expected: u64::MAX,
            actual,
        })?;
    scratch_samples(expected, actual)
}

/// The developed mix's band work `T` (`SPEC-111`, `DEC-094` item 4: the same
/// for every halo), CA ring `R` (`SPEC-100`, `DEC-088` item 4) and CA column
/// table `C = 4·aw` (`SPEC-112`, `DEC-095` item 4; `aw` the `ActiveArea`'s
/// width) for a CA halo `halo` (`None`: the step does not run, `R = C = 0`), or
/// `None` on overflow.
fn mix_strip_and_ring(
    sensor: &Sensor,
    active_width: u32,
    halo: Option<usize>,
) -> Option<(u64, u64, u64)> {
    let strips = crate::demosaic::mix_strip_work_len(sensor.width, sensor.height)?;
    let (ring, columns) = match halo {
        Some(halo) => (
            u64::try_from(halo)
                .ok()?
                .checked_mul(2)?
                .checked_add(2)?
                .checked_mul(u64::from(sensor.width))?
                .checked_mul(3)?,
            u64::from(active_width)
                .checked_mul(u64::try_from(crate::warp::CA_COLUMN_WORDS).ok()?)?,
        ),
        None => (0, 0),
    };
    Some((strips, ring, columns))
}

/// The developed mix's scratch (`SPEC-093` Design §7, `DEC-084` item 6 as
/// amended by `DEC-088` item 4, `DEC-094` item 4 and `DEC-095`), as a `usize`:
/// `T + R + C` (the band working memory `T = w·(min(h, 4) + 8)`,
/// [`crate::demosaic::mix_strip_work_len`], the CA ring and the CA column
/// table) without a non-identity warp, and `A + T + R + C` with one (`A1`, then
/// the band's regions after it; the warp writes straight into `dst`). With no
/// CA step (`halo` `None`) `R = C = 0`. [`Error::DevelopScratchWrongLength`]
/// carrying `actual` on overflow.
fn mix_needed_scratch(
    sensor: &Sensor,
    geometry: &Geometry,
    warp: bool,
    halo: Option<usize>,
    actual: usize,
    bands: usize,
) -> Result<usize, Error> {
    let band = mix_strip_and_ring(sensor, geometry.active_width, halo)
        .and_then(|(t, r, c)| t.checked_add(r)?.checked_add(c))
        .and_then(|b| b.checked_mul(u64::try_from(bands).ok()?));
    let active = u64::from(geometry.active_width).checked_mul(u64::from(geometry.active_height));
    let expected = band
        .zip(active)
        .and_then(|(band, active)| {
            if warp {
                active.checked_add(band)
            } else {
                Some(band)
            }
        })
        .ok_or(Error::DevelopScratchWrongLength {
            expected: u64::MAX,
            actual,
        })?;
    scratch_samples(expected, actual)
}

/// Stage 2 as the passes read it: the mono develop's levels and `GainMap`s, or
/// the developed mix's (`SPEC-093`): the colour path's levels and `GainMap`s
/// inside the mixer, and the mixer's row.
// The mix variant holds the CA step's two 4097-entry tables inline (about
// 64 KB, on the stack once per develop). Boxing them would be a heap
// allocation, which `develop_with_scratch_into` must never make (`DEC-060` §2,
// `DEC-088` item 3), so the size difference is deliberate.
#[allow(clippy::large_enum_variant)]
enum Stage<'a> {
    Mono(StageTwo<'a>),
    Mix {
        stage: crate::color::MixStageTwo<'a>,
        row: [i32; 3],
        /// SPEC-099's CA step (`SPEC-100`, `DEC-088` item 3), `None` when it
        /// does not run; resolved once, before any write.
        shift: Option<crate::warp::ChromaticShift>,
    },
}

/// [`Stage`] before the developed mix's row is built (ranks 9 to 11 come after
/// `OpcodeList3`): its stage 2 and its weights.
enum PendingStage<'a> {
    Mono(StageTwo<'a>),
    Mix(crate::color::MixStageTwo<'a>, [f64; 3]),
}

/// Everything the passes read, resolved and validated by [`develop_core`].
struct Plan<'a> {
    geometry: Geometry,
    /// Each photosite's black (`SPEC-066`), the white and `OpcodeList2`'s
    /// `GainMap`s (`SPEC-059`); or the developed mix's (`SPEC-093`).
    levels: Stage<'a>,
    out_width: u32,
    /// `OpcodeList1`'s first `FixBadPixelsConstant` constant.
    fix_bad_pixels: Option<u32>,
    /// `OpcodeList3`'s first `WarpRectilinear`, lerped, non-identity.
    warp: Option<crate::opcode::WarpRect>,
    /// [`DevelopOptions::warp_kernel`], read only with a warp (`SPEC-129`).
    warp_kernel: WarpKernel,
}

/// The one develop both public entries run (`DEC-060` §4). Validation order,
/// unchanged from before `SPEC-065` except for the new step 9:
///
/// 0. `warp_alpha`; 1. required processing; 2. `src` length;
/// 3. geometry, then options; 4. levels, then `OpcodeList2`'s `GainMap`s
///    (`SPEC-059`); 5. `dst` length;
/// 6. under `FullActiveArea`, `OpcodeList3` and the bounds rule;
/// 7. `OpcodeList1`; 8. under `StandardCrop`, `OpcodeList3`;
/// 9. the scratch length (refused, or allocated); 10. the passes.
///
/// With [`DevelopOptions::mono_mix`] (`SPEC-093`, `DEC-084` item 7) the same
/// body adds the mix's checks at their ranks: the weights after `warp_alpha`;
/// required processing on [`crate::opcode::DevelopPath::MonoMix`]; the colour
/// levels, the `GainMap`s and then `OpcodeList1`'s first
/// `FixBadPixelsConstant` in step 4's place (`DEC-086` item 7; no step 7);
/// then, after `OpcodeList3` (`W`, `DEC-088` item 3), the CFA, the per-plane
/// warp (`DEC-088` item 5), the colour calibration and the mixer's row, before
/// the scratch length. The passes are the strip mix (the bad-pixel fix at its
/// raw reads, the CA ring inside each strip), then the mono warp and gather.
///
/// Nothing is written to `dst` or the scratch before step 10.
fn develop_core(
    sensor: &Sensor,
    src: &[u16],
    dst: &mut [u16],
    scratch: Scratch<'_>,
    options: &DevelopOptions,
    threads: usize,
) -> Result<(), Error> {
    // Step 0 (`DEC-059` §2): `warp_alpha` is a pure argument check, so it is
    // reported before anything about the file, under every framing.
    validate_warp_alpha(options)?;
    // `SPEC-093` rank 1: the mix's weights are an argument check too.
    let mix = validate_mix_weights(options)?;

    // Required-processing validation next, before any allocation or decode
    // (`SPEC-054`, `DEC-049`): a mandatory opcode this path will not apply is a
    // typed error, never a silently-uncorrected image.
    let path = match mix {
        Some(_) => crate::opcode::DevelopPath::MonoMix,
        None => crate::opcode::DevelopPath::Mono,
    };
    crate::opcode::check_required_processing(sensor, path)?;

    let expected_src = u64::from(sensor.width)
        .checked_mul(u64::from(sensor.height))
        .ok_or(Error::SourcePlaneWrongLength {
            expected: u64::MAX,
            actual: src.len(),
        })?;
    let expected_src_len =
        usize::try_from(expected_src).map_err(|_| Error::SourcePlaneWrongLength {
            expected: expected_src,
            actual: src.len(),
        })?;
    if src.len() != expected_src_len {
        return Err(Error::SourcePlaneWrongLength {
            expected: expected_src,
            actual: src.len(),
        });
    }

    // Validate first (unchanged), then let the options rewrite what the
    // passes below read (`DEC-058` §3).
    let geometry = apply_options(resolve_geometry(sensor)?, options);
    let stage = match mix {
        None => {
            // Step 4: levels, under `options.black_levels` (`DEC-061` §4: the
            // pattern check sits exactly where the levels check always was).
            let (blacks, white) = resolve_levels_with(sensor, options)?;
            // Step 4b (`SPEC-059`, `DEC-069` §3): `OpcodeList2`'s `GainMap`s,
            // parsed and validated before any write or scratch use.
            let gains = resolve_gain_maps(sensor, geometry.active_width, geometry.active_height)?;
            PendingStage::Mono(StageTwo {
                blacks,
                white,
                gains,
            })
        }
        // `SPEC-093` rank 5: the colour path's levels, then the `GainMap`s;
        // `options.black_levels` is not read.
        Some(weights) => PendingStage::Mix(crate::color::resolve_mix_stage_two(sensor)?, weights),
    };
    let (out_width, out_height) = oriented_dimensions(
        geometry.orientation,
        geometry.crop_width,
        geometry.crop_height,
    );

    let expected_dst = u64::from(out_width)
        .checked_mul(u64::from(out_height))
        .ok_or(Error::DevelopBufferWrongLength {
            expected: u64::MAX,
            actual: dst.len(),
        })?;
    let expected_dst_len =
        usize::try_from(expected_dst).map_err(|_| Error::DevelopBufferWrongLength {
            expected: expected_dst,
            actual: dst.len(),
        })?;
    if dst.len() != expected_dst_len {
        return Err(Error::DevelopBufferWrongLength {
            expected: expected_dst,
            actual: dst.len(),
        });
    }

    // `DEC-059` §3 (amending `DEC-058` §4): under `FullActiveArea` the
    // lerped warp is parsed here and must provably sample only inside the
    // image, or it is refused — before `OpcodeList1` is parsed and before any
    // write. Only under `FullActiveArea`, so the parse order (and error
    // precedence) under `StandardCrop` is exactly the pre-`SPEC-064` one.
    // `Some(warp)` carries the result down so the list is not parsed twice.
    let early_warp = if options.framing == Framing::FullActiveArea {
        let warp = develop_warp(sensor, options.warp_alpha, mix.is_some())?;
        if let Some(w) = &warp {
            let (scale_min, scale_max) = crate::warp::scale_bounds(w);
            if !crate::warp::full_active_area_admits(w, (scale_min, scale_max)) {
                return Err(Error::UnsupportedWarpedFullActiveArea {
                    active_width: geometry.active_width,
                    active_height: geometry.active_height,
                    warp_alpha: options.warp_alpha,
                    scale_min,
                    scale_max,
                });
            }
        }
        Some(warp)
    } else {
        None
    };

    // `OpcodeList1`'s `FixBadPixelsConstant` (`SPEC-017`). It is APPLIED
    // first, on the raw plane, before levels normalize (module docs,
    // "Pipeline order"); here it is only parsed. The lookup propagates
    // `Error::UnsupportedMandatoryOpcode` for any DIFFERENT unrecognized
    // mandatory opcode in the same list (`AC6`).
    //
    // The developed mix does not take this mono lookup: its first
    // `FixBadPixelsConstant` was resolved with its stage 2 (rank 5, inside
    // `resolve_mix_stage_two`) and is applied on the raw CFA inside the mix,
    // from same-colour neighbours (`DEC-086` items 1 and 7), never by the mono
    // applier's 3×3 median.
    let fix_bad_pixels = match (&sensor.opcode_list_1, &stage) {
        (Some(bytes), PendingStage::Mono(_)) => {
            crate::opcode::parse_fix_bad_pixels_constant(bytes)?
        }
        _ => None,
    };

    let warp = match early_warp {
        Some(warp) => warp,
        None => develop_warp(sensor, options.warp_alpha, mix.is_some())?,
    };

    // `SPEC-093` ranks 9 to 11: the CFA, the colour calibration, the row.
    let levels = match stage {
        PendingStage::Mono(stage) => Stage::Mono(stage),
        PendingStage::Mix(stage, weights) => {
            let (row, shift) = crate::color::developed_mix_row(sensor, weights)?;
            Stage::Mix { stage, row, shift }
        }
    };

    let plan = Plan {
        geometry,
        levels,
        out_width,
        fix_bad_pixels,
        warp,
        warp_kernel: options.warp_kernel,
    };

    // Step 9 (`DEC-060` §2): after both lists are parsed, before any write.
    match scratch {
        Scratch::Caller(scratch) => {
            let needed = plan_scratch(sensor, &plan, scratch.len(), threads)?;
            if scratch.len() != needed {
                return Err(Error::DevelopScratchWrongLength {
                    expected: u64::try_from(needed).unwrap_or(u64::MAX),
                    actual: scratch.len(),
                });
            }
            // Step 9b (`PATCH-010`): the radial warp's own refusals, still
            // before any write or worker.
            let radial = prepare_radial(&plan)?;
            run_passes(sensor, &plan, radial, src, dst, scratch, threads)
        }
        Scratch::Allocate => {
            let needed = plan_scratch(sensor, &plan, 0, threads)?;
            // Step 9b: before the allocation, so a refused warp costs none.
            let radial = prepare_radial(&plan)?;
            // The one allocation `develop_with_into` makes (none when
            // `needed` is 0: an empty `vec!` does not allocate).
            let mut owned = vec![0u16; needed];
            run_passes(sensor, &plan, radial, src, dst, &mut owned, threads)
        }
    }
}

/// The framed warp's [`crate::warp::radial_plan`] over the `ActiveArea`, or
/// `None` without a warp (`PATCH-010`). Its refusals
/// ([`Error::NonFiniteWarpCoefficients`],
/// [`Error::UnsupportedWarpTangentialTerms`]) used to surface from
/// `warp_framed_into`, after the normalization or strip workers had written
/// the scratch; planned here they come before the first pass, and the passes
/// reuse the plan. The plan carries the develop's kernel down to
/// [`warp_framed_planned`] (`SPEC-129`).
fn prepare_radial(plan: &Plan<'_>) -> Result<Option<crate::warp::RadialPlan>, Error> {
    plan.warp
        .as_ref()
        .map(|warp| {
            crate::warp::radial_plan(
                warp,
                plan.geometry.active_width,
                plan.geometry.active_height,
            )
            .map(|radial| radial.with_kernel(plan.warp_kernel))
        })
        .transpose()
}

/// The scratch `plan` needs: [`needed_scratch`], or the developed mix's
/// [`mix_needed_scratch`].
fn plan_scratch(
    sensor: &Sensor,
    plan: &Plan<'_>,
    actual: usize,
    threads: usize,
) -> Result<usize, Error> {
    match &plan.levels {
        Stage::Mono(_) => needed_scratch(
            sensor,
            &plan.geometry,
            plan.fix_bad_pixels.is_some(),
            plan.warp.is_some(),
            actual,
        ),
        Stage::Mix { shift, .. } => mix_needed_scratch(
            sensor,
            &plan.geometry,
            plan.warp.is_some(),
            shift.as_ref().map(crate::warp::ChromaticShift::halo),
            actual,
            mix_bands(&plan.geometry, plan.warp.is_some(), threads),
        ),
    }
}

/// `scratch.split_at_mut(at)`, panic-free. The caller has already checked
/// `scratch`'s length against [`layout_len`], so the `Err` is unreachable;
/// it reports the length it needed rather than panicking.
fn split_scratch(scratch: &mut [u16], at: usize) -> Result<(&mut [u16], &mut [u16]), Error> {
    let actual = scratch.len();
    scratch
        .split_at_mut_checked(at)
        .ok_or(Error::DevelopScratchWrongLength {
            expected: u64::try_from(at).unwrap_or(u64::MAX),
            actual,
        })
}

/// Copy the raw plane into `plane` and apply `OpcodeList1`'s
/// `FixBadPixelsConstant` to the copy (`SPEC-017`): `src` is the caller's
/// shared `&[u16]` and is never modified.
fn copy_and_fix_bad_pixels(
    sensor: &Sensor,
    geometry: &Geometry,
    constant: u32,
    src: &[u16],
    plane: &mut [u16],
) -> Result<(), Error> {
    // Equal lengths (P) by construction; `zip` keeps the copy panic-free.
    for (to, from) in plane.iter_mut().zip(src) {
        *to = *from;
    }
    let fix_active_area = ActiveArea {
        top: geometry.active_top,
        left: geometry.active_left,
        bottom: geometry
            .active_top
            .checked_add(geometry.active_height)
            .unwrap_or(sensor.height),
        right: geometry
            .active_left
            .checked_add(geometry.active_width)
            .unwrap_or(sensor.width),
    };
    apply_fix_bad_pixels_constant(
        plane,
        sensor.width,
        sensor.height,
        fix_active_area,
        constant,
    )?;
    Ok(())
}

/// Step 10: the passes, by case, over `scratch` laid out as `DEC-060` §3
/// records, as `DEC-101` item 4 amends it (P = the raw plane, A = the active
/// area, `A <= P`):
///
/// | fix | warp | scratch | plane copy | normalized |
/// |---|---|---|---|---|
/// | no | no | 0 | | |
/// | yes | no | P | `[0, P)` | |
/// | no | yes | A | | `[0, A)` |
/// | yes | yes | P | `[0, P)` | in place, its `ActiveArea` |
///
/// With a warp, `warp_framed_into` evaluates it at each framed pixel
/// straight into `dst` (`DEC-101` item 1): from `[0, A)` at stride `aw`, or,
/// with the fix, from the plane copy at stride `W`, its `ActiveArea`
/// normalized where it lies (items 2 and 3). Every scratch sample the passes
/// read is written first: the plane copy whole, then its `ActiveArea` in
/// place; or `[0, A)` whole.
fn run_passes(
    sensor: &Sensor,
    plan: &Plan<'_>,
    radial: Option<crate::warp::RadialPlan>,
    src: &[u16],
    dst: &mut [u16],
    scratch: &mut [u16],
    threads: usize,
) -> Result<(), Error> {
    let geometry = &plan.geometry;
    let levels = match &plan.levels {
        Stage::Mono(levels) => levels,
        Stage::Mix { stage, row, shift } => {
            return run_mix_passes(
                sensor,
                plan,
                stage,
                row,
                shift.as_ref(),
                radial,
                src,
                dst,
                scratch,
                threads,
            );
        }
    };
    let active_len = u64::from(geometry.active_width)
        .checked_mul(u64::from(geometry.active_height))
        .and_then(|v| usize::try_from(v).ok())
        .ok_or(Error::DevelopBufferWrongLength {
            expected: u64::MAX,
            actual: dst.len(),
        })?;

    match (plan.fix_bad_pixels, &plan.warp) {
        (None, None) => {
            crop_orient_normalize_for(sensor, geometry, levels, src, dst, threads)?;
        }
        (Some(constant), None) => {
            copy_and_fix_bad_pixels(sensor, geometry, constant, src, scratch)?;
            crop_orient_normalize_for(sensor, geometry, levels, scratch, dst, threads)?;
        }
        (None, Some(_)) => {
            let (normalized, _) = split_scratch(scratch, active_len)?;
            normalize_active_area_for(sensor, geometry, levels, src, normalized, threads)?;
            let stride = to_usize(geometry.active_width);
            // `normalized` is finished (its bands joined) before the warp's
            // bands start: the warp's taps reach any `ActiveArea` row
            // (`DEC-102` rule 3.2).
            warp_framed_planned(
                radial,
                geometry,
                plan.out_width,
                normalized,
                stride,
                dst,
                threads,
            )?;
        }
        (Some(constant), Some(_)) => {
            let (plane, _) = split_scratch(scratch, src.len())?;
            copy_and_fix_bad_pixels(sensor, geometry, constant, src, plane)?;
            normalize_active_area_in_place_for(sensor, geometry, levels, plane, threads)?;
            // The view starts at the `ActiveArea`'s top-left sample; its rows
            // are the plane's, `W` apart. In the plane by `resolve_geometry`'s
            // own check, so the empty fallback (every tap reads 0) never runs.
            let stride = usize::try_from(sensor.width).unwrap_or(usize::MAX);
            let origin = usize::try_from(geometry.active_top)
                .unwrap_or(usize::MAX)
                .saturating_mul(stride)
                .saturating_add(usize::try_from(geometry.active_left).unwrap_or(usize::MAX));
            let active = plane.get(origin..).unwrap_or(&[]);
            warp_framed_planned(
                radial,
                geometry,
                plan.out_width,
                active,
                stride,
                dst,
                threads,
            )?;
        }
    }

    Ok(())
}

/// The band work, the CA ring and the CA column table, in that order.
type BandRegions<'a> = (&'a mut [u16], &'a mut [u16], &'a mut [u16]);

/// The band work (`strips` samples), then the CA ring (`ring`), then the CA
/// column table (`columns`), at the start of `region` (`DEC-088` item 4,
/// `DEC-095` item 4).
fn strips_and_ring(
    region: &mut [u16],
    strips: usize,
    ring: usize,
    columns: usize,
) -> Result<BandRegions<'_>, Error> {
    let (work, rest) = split_scratch(region, strips)?;
    let (ring, rest) = split_scratch(rest, ring)?;
    let (columns, _) = split_scratch(rest, columns)?;
    Ok((work, ring, columns))
}

/// The developed mix's passes (`SPEC-093` Design §5, `DEC-084` item 5 as
/// `DEC-095` amends it), over `scratch` laid out as Design §7 records, with
/// `SPEC-100`'s CA ring and `SPEC-112`'s CA column table (`DEC-088` item 4,
/// `DEC-095` item 4; `T` the band working memory, `DEC-094` item 4; `R` the
/// ring for the step's halo and `C` the table, both 0 without it; `A` the
/// active area):
///
/// | warp | scratch | `A1` | band | ring | columns |
/// |---|---|---|---|---|---|
/// | no | `T + R + C` | | `[0, T)` | `[T, T + R)` | `[T + R, T + R + C)` |
/// | yes | `A + T + R + C` | `[0, A)` | `[A, A + T)` | `[A + T, A + T + R)` | `[A + T + R, A + T + R + C)` |
///
/// Without a non-identity warp the band mixes the framed rows straight into
/// `dst`. With one it mixes the `ActiveArea` into `A1`, and then
/// `warp_framed_into` evaluates the warp at each framed pixel from `A1`,
/// straight into its oriented slot of `dst` (`DEC-095` item 2).
#[allow(clippy::too_many_arguments)]
fn run_mix_passes(
    sensor: &Sensor,
    plan: &Plan<'_>,
    stage: &crate::color::MixStageTwo<'_>,
    row: &[i32; 3],
    shift: Option<&crate::warp::ChromaticShift>,
    radial: Option<crate::warp::RadialPlan>,
    src: &[u16],
    dst: &mut [u16],
    scratch: &mut [u16],
    threads: usize,
) -> Result<(), Error> {
    let geometry = &plan.geometry;
    let (strips_len, ring_len, columns_len) =
        mix_strip_and_ring(sensor, geometry.active_width, shift.map(|s| s.halo()))
            .and_then(|(t, r, c)| {
                Some((
                    usize::try_from(t).ok()?,
                    usize::try_from(r).ok()?,
                    usize::try_from(c).ok()?,
                ))
            })
            .ok_or(Error::DevelopScratchWrongLength {
                expected: u64::MAX,
                actual: scratch.len(),
            })?;
    // The strip pass into `out` (`dst`, or `A1` with a warp): one band on the
    // calling thread at `threads <= 1`, exactly as before `SPEC-121`; else
    // `B` bands, each on its own `T + R + C` region of `rest` (`DEC-102`
    // rules 3.5 and 4).
    let strip_pass = |target, out: &mut [u16], rest: &mut [u16]| -> Result<(), Error> {
        if threads <= 1 {
            let (work, ring, columns) = strips_and_ring(rest, strips_len, ring_len, columns_len)?;
            crate::color::developed_mix_strips(
                sensor,
                src,
                stage,
                row,
                geometry,
                target,
                out,
                work,
                shift.map(|shift| crate::color::MixCa {
                    shift,
                    ring,
                    columns,
                }),
            )
        } else {
            crate::color::developed_mix_bands(
                sensor,
                src,
                stage,
                row,
                geometry,
                target,
                out,
                rest,
                (strips_len, ring_len, columns_len),
                shift,
                threads,
            )
        }
    };
    match &plan.warp {
        None => strip_pass(crate::color::MixTarget::Framed, dst, scratch),
        Some(_) => {
            let active_len = u64::from(geometry.active_width)
                .checked_mul(u64::from(geometry.active_height))
                .and_then(|v| usize::try_from(v).ok())
                .ok_or(Error::DevelopBufferWrongLength {
                    expected: u64::MAX,
                    actual: dst.len(),
                })?;
            let (active, rest) = split_scratch(scratch, active_len)?;
            // The strip bands are joined before the warp's start: the warp's
            // taps reach any `A1` row (`DEC-102` rule 3.6).
            strip_pass(crate::color::MixTarget::Active, active, rest)?;
            let stride = to_usize(geometry.active_width);
            warp_framed_planned(
                radial,
                geometry,
                plan.out_width,
                active,
                stride,
                dst,
                threads,
            )
        }
    }
}

/// The framed warp (`SPEC-112`, `DEC-095` item 2; the mono develop's too
/// since `SPEC-120`, `DEC-101` items 1 and 2): `warp` over the whole
/// `ActiveArea` (`active_width × active_height`, its geometry and optical
/// centre as [`crate::warp::apply_warp_into`] takes them), evaluated only at
/// the crop rectangle's pixels (`ActiveArea` coordinates
/// `crop_origin + (x, y)`), each written straight to its oriented output slot
/// of `dst` (`out_width × out_height`) by [`output_coords_from_crop`]'s map
/// as an affine index walk, as `color::CropScatter` builds it (`DEC-043`).
///
/// `active` starts at the `ActiveArea`'s top-left sample and row `y` of the
/// `ActiveArea` is `active[y·stride ..]`: `stride` is `active_width` for a
/// compacted `ActiveArea` buffer (the developed mix, and the mono develop
/// without the fix), the raw plane's width for the fixed plane copy
/// normalized in place. The taps are clamped into the `ActiveArea`, so no
/// sample outside it is read.
///
/// A pixel's warped value does not depend on which other pixels are evaluated
/// or in what order, so `dst` is [`crate::warp::apply_warp_into`] into a
/// second `ActiveArea` buffer followed by `crop_and_orient_from_active_into`,
/// with the same refusals in the same order ([`crate::warp::radial_plan`]),
/// none of them after a write to `dst`. An identity warp (never reached from
/// [`develop_with_into`], which drops it) copies each crop pixel from the same
/// strided view.
#[cfg(test)]
fn warp_framed_into(
    warp: &crate::opcode::WarpRect,
    geometry: &Geometry,
    out_width: u32,
    active: &[u16],
    stride: usize,
    dst: &mut [u16],
    threads: usize,
) -> Result<(), Error> {
    // Planned once, on the calling thread, before any band (`DEC-102` rule
    // 3.3): every refusal it makes comes before a write to `dst`.
    let plan = crate::warp::radial_plan(warp, geometry.active_width, geometry.active_height)?;
    warp_framed_planned(
        Some(plan),
        geometry,
        out_width,
        active,
        stride,
        dst,
        threads,
    )
}

/// `warp_framed_into` with the plan already made: the develop plans it in
/// [`prepare_radial`], before the first pass, and hands it down (`PATCH-010`).
/// `None` is "no warp": nothing to evaluate, `dst` untouched; the passes only
/// reach this with the plan of the warp they hold.
///
/// The plan's kernel (`SPEC-129`, `DEC-106` item 4) is chosen here, once per
/// call: each kernel has its own [`framed_bands`] loop, so neither pays for a
/// branch per pixel.
fn warp_framed_planned(
    plan: Option<crate::warp::RadialPlan>,
    geometry: &Geometry,
    out_width: u32,
    active: &[u16],
    stride: usize,
    dst: &mut [u16],
    threads: usize,
) -> Result<(), Error> {
    let Some(plan) = plan else {
        // Every caller holds a warp, so `prepare_radial` returned `Some`. A
        // caller that breaks that would skip the warp silently in release;
        // make it loud in debug and test builds.
        debug_assert!(false, "warp_framed_planned called without a radial plan");
        return Ok(());
    };
    match plan {
        crate::warp::RadialPlan::Map(map) => {
            let map = map.with_stride(stride);
            match map.kernel() {
                WarpKernel::Bilinear => framed_bands(
                    geometry,
                    out_width,
                    dst,
                    threads,
                    |active_y| map.row(active_y),
                    |row, active_x| map.sample(active, row, active_x),
                ),
                WarpKernel::CatmullRom => framed_bands(
                    geometry,
                    out_width,
                    dst,
                    threads,
                    |active_y| map.row(active_y),
                    |row, active_x| map.sample_catmull_rom(active, row, active_x),
                ),
            }
        }
        crate::warp::RadialPlan::Identity => framed_bands(
            geometry,
            out_width,
            dst,
            threads,
            |active_y| to_usize(active_y).wrapping_mul(stride),
            |row_start, active_x| {
                active
                    .get(row_start.wrapping_add(to_usize(active_x)))
                    .copied()
                    .unwrap_or(0)
            },
        ),
        // No `ActiveArea` pixel, so no crop pixel either.
        crate::warp::RadialPlan::Empty => Ok(()),
    }
}

/// The crop columns and rows whose pixels land in output rows `oy0..oy1`
/// (`DEC-102` rule 3.3, [`output_coords_from_crop`]'s map): under
/// orientations 1 to 4 an output row is a crop row (3 and 4 flipped: crop
/// rows `ch − oy1 .. ch − oy0`), so the band walks whole crop rows; under 5
/// to 8 it is a crop column (5 and 6: columns `oy0 .. oy1`; 7 and 8: `cw −
/// oy1 .. cw − oy0`), so the band walks every crop row over those columns.
fn crop_ranges_of_out_rows(
    geometry: &Geometry,
    oy0: u32,
    oy1: u32,
) -> (core::ops::Range<u32>, core::ops::Range<u32>) {
    let (cw, ch) = (geometry.crop_width, geometry.crop_height);
    match geometry.orientation {
        3 | 4 => (0..cw, ch.saturating_sub(oy1)..ch.saturating_sub(oy0)),
        5 | 6 => (oy0..oy1, 0..ch),
        7 | 8 => (cw.saturating_sub(oy1)..cw.saturating_sub(oy0), 0..ch),
        // 1, 2, and anything `resolve_geometry` already maps to them.
        _ => (0..cw, oy0..oy1),
    }
}

/// [`framed_walk`] over the whole crop: on the calling thread at
/// `threads <= 1`, else over bands of output rows, each a contiguous slice of
/// `dst` walking the crop pixels [`crop_ranges_of_out_rows`] gives it, its
/// affine index less the band's first output index.
fn framed_bands<R: Copy>(
    geometry: &Geometry,
    out_width: u32,
    dst: &mut [u16],
    threads: usize,
    row_of: impl Fn(u32) -> R + Sync,
    value: impl Fn(R, u32) -> u16 + Sync,
) -> Result<(), Error> {
    let whole = (0..geometry.crop_width, 0..geometry.crop_height);
    if threads <= 1 {
        framed_walk(geometry, out_width, dst, whole, 0, &row_of, &value);
        return Ok(());
    }
    let (_, out_height) = oriented_dimensions(
        geometry.orientation,
        geometry.crop_width,
        geometry.crop_height,
    );
    let ow = to_usize(out_width);
    crate::demosaic::run_row_bands(dst, ow, to_usize(out_height), threads, |oy0, oy1, band| {
        let ranges = crop_ranges_of_out_rows(geometry, to_u32(oy0), to_u32(oy1));
        // A band's first index is below `dst.len()`, so it fits.
        let first = i64::try_from(oy0.saturating_mul(ow)).unwrap_or(i64::MAX);
        framed_walk(geometry, out_width, band, ranges, first, &row_of, &value);
        Ok(())
    })
}

/// `warp_framed_into`'s walk over crop columns `xs` and rows `ys`: for each
/// crop row, `row_of` its `ActiveArea` row once, then `value(row, active_x)`
/// for each crop pixel, written to its oriented slot of `dst` by an affine
/// index walk; `dst`'s first sample is output index `first`. Rows carry no
/// state between them, so a band of crop rows or columns is the same walk
/// (`SPEC-120`, `DEC-102` rule 3.3).
fn framed_walk<R: Copy>(
    geometry: &Geometry,
    out_width: u32,
    dst: &mut [u16],
    (xs, ys): (core::ops::Range<u32>, core::ops::Range<u32>),
    first: i64,
    row_of: &impl Fn(u32) -> R,
    value: &impl Fn(R, u32) -> u16,
) {
    let (crop_width, crop_height) = (geometry.crop_width, geometry.crop_height);
    let orientation = geometry.orientation;
    let index_of = |crop_x: u32, crop_y: u32| -> i64 {
        let (out_x, out_y) =
            output_coords_from_crop(orientation, crop_x, crop_y, crop_width, crop_height);
        i64::from(out_y)
            .wrapping_mul(i64::from(out_width))
            .wrapping_add(i64::from(out_x))
    };
    let origin = index_of(0, 0);
    let base = origin.wrapping_sub(first);
    // A one-pixel-wide (or -tall) crop never moves along that axis.
    let step_x = if crop_width > 1 {
        index_of(1, 0).wrapping_sub(origin)
    } else {
        0
    };
    let step_y = if crop_height > 1 {
        index_of(0, 1).wrapping_sub(origin)
    } else {
        0
    };
    for crop_y in ys {
        // In the `ActiveArea` by `resolve_geometry`'s own check (`crop_origin
        // + crop_size <= active_width/height`).
        let row = row_of(geometry.crop_origin_y.saturating_add(crop_y));
        let mut index = base
            .wrapping_add(i64::from(crop_y).wrapping_mul(step_y))
            .wrapping_add(i64::from(xs.start).wrapping_mul(step_x));
        for crop_x in xs.clone() {
            let sample = value(row, geometry.crop_origin_x.saturating_add(crop_x));
            if let Some(slot) = usize::try_from(index).ok().and_then(|i| dst.get_mut(i)) {
                *slot = sample;
            }
            index = index.wrapping_add(step_x);
        }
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
    use crate::ifd::{ActiveArea, Compression, DefaultCropOrigin, DefaultCropSize};

    /// A minimal, otherwise-valid `Sensor` a test can override one field of.
    fn base_sensor() -> Sensor {
        Sensor {
            ifd_index: 0,
            width: 4,
            height: 3,
            bits_per_sample: 14,
            samples_per_pixel: 1,
            photometric: 34892,
            compression: Compression::Uncompressed,
            rows_per_strip: None,
            strip_offsets: vec![],
            strip_byte_counts: vec![],
            tile_width: None,
            tile_length: None,
            tile_offsets: vec![],
            tile_byte_counts: vec![],
            black_level: Some(0),
            white_level: Some(16383),
            black_level_repeat_dim: None,
            active_area: None,
            masked_areas: vec![],
            default_crop_origin: None,
            default_crop_size: None,
            orientation: None,
            opcode_lists: [false, false, false],
            opcode_list_1: None,
            opcode_list_2: None,
            opcode_list_3: None,
            color_filter: None,
            // SPEC-026 colour metadata — additive, not read by this fixture.
            color_matrix_1: None,
            color_matrix_2: None,
            forward_matrix_1: None,
            forward_matrix_2: None,
            as_shot_neutral: None,
            calibration_illuminant_1: None,
            calibration_illuminant_2: None,
            camera_calibration_1: None,
            camera_calibration_2: None,
            analog_balance: None,
            camera_calibration_signature: None,
            profile_calibration_signature: None,
            black_levels: vec![],
            black_levels_exact: vec![],
            white_levels: vec![],
            dng_version: None,
            dng_backward_version: None,
            sample_format: None,
            linearization_table: None,
            black_level_delta_h: None,
            black_level_delta_v: None,
            sub_tile_block_size: None,
            row_interleave_factor: None,
            column_interleave_factor: None,
            baseline_exposure: None,
            baseline_exposure_offset: None,
            noise_profile: None,
            malformed_tags: vec![],
        }
    }

    #[test]
    fn normalize_maps_the_endpoints_and_an_interior_point() {
        assert_eq!(normalize(512, 512, 16383), 0);
        assert_eq!(normalize(16383, 512, 16383), u16::MAX);
        // Interior: exactly the midpoint. Pinned to its exact value, not a
        // band — but the midpoint is precisely where round-to-nearest and
        // truncation AGREE (both give 32765), so this alone cannot pin the
        // rounding rule. See `normalize_rounds_to_nearest_rather_than_truncating`.
        let mid = 512u32.checked_add(16383).unwrap() / 2;
        let got = normalize(u16::try_from(mid).unwrap(), 512, 16383);
        assert_eq!(got, 32765, "got {got}");
    }

    /// `FU-4` — the doc comment on [`normalize`] claims round-to-nearest, but
    /// nothing asserted it: the interior point pinned above is the midpoint,
    /// the one sample where round-to-nearest and truncation give the same
    /// answer. Measured over Q2M's own levels (`black 512`, `white 16383`):
    /// the two rules disagree on 7,935 of 15,872 in-range samples — 50.0% —
    /// and `516` is the first one. This test fails if someone "simplifies"
    /// away the `+ half` in [`normalize`], because truncation gives `16`
    /// where round-to-nearest gives `17`.
    #[test]
    fn normalize_rounds_to_nearest_rather_than_truncating() {
        let truncated = (u32::from(516u16) - 512) * u32::from(u16::MAX) / (16383 - 512);
        assert_eq!(truncated, 16, "truncation would give 16 at this sample");
        assert_eq!(
            normalize(516, 512, 16383),
            17,
            "normalize must round to nearest (17), not truncate (16)"
        );
    }

    #[test]
    fn normalize_clamps_below_black_and_above_white() {
        assert_eq!(normalize(0, 512, 16383), 0, "below BlackLevel clamps to 0");
        assert_eq!(
            normalize(u16::MAX, 512, 16383),
            u16::MAX,
            "above WhiteLevel clamps to u16::MAX"
        );
    }

    #[test]
    fn resolve_levels_rejects_black_at_or_above_white() {
        let mut sensor = base_sensor();
        sensor.black_level = Some(16383);
        sensor.white_level = Some(16383);
        let err = resolve_levels(&sensor).expect_err("black == white has no range to map onto");
        assert!(matches!(err, Error::InvalidLevels { .. }), "{err:?}");
    }

    #[test]
    fn absent_white_level_defaults_to_the_bit_depth_maximum() {
        let mut sensor = base_sensor();
        sensor.bits_per_sample = 12;
        sensor.white_level = None;
        let (_, white) = resolve_levels(&sensor).expect("12-bit default is 4095");
        assert_eq!(white, 4095);
    }

    #[test]
    fn absent_active_area_is_the_whole_raw_plane() {
        let mut sensor = base_sensor(); // 4x3, no ActiveArea
        let geometry = resolve_geometry(&sensor).expect("no ActiveArea is legal");
        assert_eq!((geometry.active_left, geometry.active_top), (0, 0));

        // A crop the size of the WHOLE raw plane must fit exactly — it would
        // not, if the active area had defaulted to anything smaller.
        sensor.default_crop_size = Some(DefaultCropSize {
            width: 4,
            height: 3,
        });
        assert_eq!(output_dimensions(&sensor).expect("fits"), (4, 3));
    }

    #[test]
    fn crop_origin_is_relative_to_active_area_not_the_raw_plane() {
        // AC4. A hand-built Sensor with a NON-ZERO ActiveArea origin — the
        // one shape no decodable corpus file carries (SPEC-014's "blind
        // spot": K3III.DNG is the only real file with a non-zero origin, and
        // it is JPEG-compressed, undecodable). "Relative to ActiveArea" and
        // "relative to the raw plane" give IDENTICAL output whenever the
        // origin is (0, 0) — this fixture is the only thing that can tell
        // them apart (DEC-019).
        let mut sensor = base_sensor();
        sensor.width = 10;
        sensor.height = 10;
        sensor.active_area = Some(ActiveArea {
            top: 3,
            left: 2,
            bottom: 9,
            right: 8,
        }); // 6x6 active area, origin (2, 3)
        sensor.default_crop_origin = Some(DefaultCropOrigin { x: 1, y: 1 });
        sensor.default_crop_size = Some(DefaultCropSize {
            width: 2,
            height: 2,
        });

        // Raw plane, row-major, 10x10: sample value == row*10 + col, so the
        // sample AT a coordinate names its own source position.
        let src: Vec<u16> = (0..100u32).map(|v| u16::try_from(v).unwrap()).collect();
        let mut dst = [0u16; 4]; // 2x2 crop
        develop_into(&sensor, &src, &mut dst).expect("fits");

        // If the crop origin were relative to the RAW PLANE (the wrong
        // reading), the top-left output sample would come from (1, 1) = 11,
        // normalized. Relative to ActiveArea (correct — DEC-019), it comes
        // from active_left + crop_origin_x = 2 + 1 = 3, active_top +
        // crop_origin_y = 3 + 1 = 4, i.e. raw sample (row 4, col 3) = 43.
        let expected_top_left_raw_sample = 43u16;
        let expected = normalize(expected_top_left_raw_sample, 0, 16383);
        assert_eq!(
            dst[0], expected,
            "DefaultCropOrigin must be applied relative to ActiveArea, not the raw plane"
        );

        let wrong_reading_sample = 11u16; // what "relative to the raw plane" would read
        assert_ne!(
            dst[0],
            normalize(wrong_reading_sample, 0, 16383),
            "this fixture must be able to observe the wrong reading, or it proves nothing"
        );
    }

    #[test]
    fn the_three_stage_crop_produces_the_documented_dimensions() {
        // Q2M's own measured shape (SPEC-014 Implementation Context):
        // 8424x5632 -> ActiveArea 8392x5632 -> DefaultCrop 8368x5584.
        let mut sensor = base_sensor();
        sensor.width = 8424;
        sensor.height = 5632;
        sensor.active_area = Some(ActiveArea {
            top: 0,
            left: 0,
            bottom: 5632,
            right: 8392,
        });
        sensor.default_crop_origin = Some(DefaultCropOrigin { x: 12, y: 24 });
        sensor.default_crop_size = Some(DefaultCropSize {
            width: 8368,
            height: 5584,
        });
        let dims = output_dimensions(&sensor).expect("fits");
        assert_eq!(dims, (8368, 5584));
    }

    #[test]
    fn orientation_six_swaps_the_output_dimensions() {
        let mut sensor = base_sensor();
        sensor.width = 8;
        sensor.height = 6;
        sensor.default_crop_size = Some(DefaultCropSize {
            width: 8,
            height: 6,
        });
        sensor.orientation = Some(6);
        assert_eq!(output_dimensions(&sensor).expect("fits"), (6, 8));

        sensor.orientation = Some(1);
        assert_eq!(output_dimensions(&sensor).expect("fits"), (8, 6));
    }

    /// `SPEC-067` `AC3`: the order `for_each_out_pixel` visits a 130×67 output
    /// in. 5–8 walk 64×64 tiles (the first 64 visits are row 0, columns 0–63,
    /// and visit 65 is row 1, column 0); 1–4 walk whole rows. Either way every
    /// pixel is visited exactly once. Byte identity cannot see the order, so
    /// this is the only test that does.
    #[test]
    fn orientation_traversal_is_tiled_only_for_5_to_8() {
        const W: u32 = 130;
        const H: u32 = 67;
        for orientation in 1..=8u32 {
            let mut order: Vec<(u32, u32)> = Vec::new();
            for_each_out_pixel(orientation, W, 0..H, |x, y| order.push((x, y)));

            let mut seen = vec![0u8; (W * H) as usize];
            for &(x, y) in &order {
                assert!(x < W && y < H, "O{orientation}: ({x}, {y}) outside");
                seen[(y * W + x) as usize] += 1;
            }
            assert!(
                seen.iter().all(|&n| n == 1),
                "O{orientation}: not every pixel visited exactly once"
            );

            if orientation >= 5 {
                let first: Vec<(u32, u32)> = (0..64).map(|x| (x, 0)).collect();
                assert_eq!(order[..64], first[..], "O{orientation}: first tile row");
                assert_eq!(order[64], (0, 1), "O{orientation}: visit 65");
                // The whole order is the tile walk DEC-062 §1 names: tile
                // rows, tiles left to right, row-major inside a tile.
                let mut want = Vec::new();
                for ty in (0..H).step_by(64) {
                    for tx in (0..W).step_by(64) {
                        for y in ty..(ty + 64).min(H) {
                            for x in tx..(tx + 64).min(W) {
                                want.push((x, y));
                            }
                        }
                    }
                }
                assert_eq!(order, want, "O{orientation}: tile walk");
            } else {
                let row_major: Vec<(u32, u32)> =
                    (0..H).flat_map(|y| (0..W).map(move |x| (x, y))).collect();
                assert_eq!(order, row_major, "O{orientation}: row-major walk");
            }
        }
    }

    /// `AC3`'s other half: both mono gathers walk through
    /// `for_each_out_pixel`, so the order the test above pins is the order
    /// both of them use. A function that went back to its own row loop would
    /// keep byte identity and pass every other test.
    #[test]
    fn both_gathers_walk_through_the_traversal_helper() {
        let src = include_str!("develop.rs");
        for name in [
            concat!("fn crop_orient", "_normalize_into("),
            concat!("fn crop_and_orient", "_from_active_into("),
        ] {
            let start = src.find(name).expect("function exists");
            let rest = &src[start + name.len()..];
            let body = &rest[..rest.find("\nfn ").unwrap_or(rest.len())];
            assert_eq!(
                body.matches(concat!("for_each", "_out_pixel(")).count(),
                1,
                "{name}: must walk through the traversal helper once"
            );
            assert!(
                !body.contains(concat!("for out", "_y in")),
                "{name}: has its own row loop"
            );
            // `SPEC-076` `H5`: the same checks on the code alone, with `//`
            // comment lines dropped, so a call left behind in a comment does
            // not count; and the call must walk the sensor's own orientation,
            // since a constant one keeps every pixel and only changes the
            // order the tile test above pins.
            // Each line is cut at its first `//`, so a trailing comment
            // after code is dropped too, not only a whole comment line
            // (`SPEC-076` verify: a call replaced by another walk with the
            // old call text left in a trailing comment passed otherwise).
            // Neither gather has a `//` inside a string literal.
            let code: String = body
                .lines()
                .map(|line| line.split("//").next().unwrap_or(""))
                .collect::<Vec<_>>()
                .join("\n");
            let call = concat!("for_each", "_out_pixel(");
            assert_eq!(
                code.matches(call).count(),
                1,
                "{name}: must call the traversal helper once, outside a comment"
            );
            assert!(
                !code.contains(concat!("for out", "_y in")),
                "{name}: has its own row loop"
            );
            let args = &code[code.find(call).expect("one call") + call.len()..];
            let first_arg = args.split(',').next().expect("an argument").trim();
            assert_eq!(
                first_arg, "geometry.orientation",
                "{name}: the traversal helper's first argument"
            );
        }
    }

    #[test]
    fn crop_source_coords_matches_the_worked_example_for_all_eight_orientations() {
        // A 2-wide x 3-tall crop (crop_width=2, crop_height=3). Three
        // destination points per orientation — the top-left corner (A), and
        // the two OTHER destination corners (B, C) — pin each of the eight
        // reflection/rotation transforms exactly; two corners alone cannot
        // distinguish a rotation from its mirror. Hand-derived from the
        // module docs' "Row 0 / Column 0" formulas, independently of the
        // implementation.
        //
        // For orientations 1-4 the destination is 2x3 (no swap): A=(0,0),
        // B=(1,0), C=(0,2). For 5-8 the destination is 3x2 (swapped):
        // A=(0,0), B=(2,0), C=(0,1).
        type Case = (u32, (u32, u32), (u32, u32), (u32, u32));
        let cases: [Case; 8] = [
            (1, (0, 0), (1, 0), (0, 2)),
            (2, (1, 0), (0, 0), (1, 2)),
            (3, (1, 2), (0, 2), (1, 0)),
            (4, (0, 2), (1, 2), (0, 0)),
            (5, (0, 0), (0, 2), (1, 0)),
            (6, (0, 2), (0, 0), (1, 2)),
            (7, (1, 2), (1, 0), (0, 2)),
            (8, (1, 0), (1, 2), (0, 0)),
        ];
        for (orientation, expect_a, expect_b, expect_c) in cases {
            let (dest_b, dest_c) = if (1..=4).contains(&orientation) {
                ((1, 0), (0, 2))
            } else {
                ((2, 0), (0, 1))
            };
            assert_eq!(
                crop_source_coords(orientation, 0, 0, 2, 3),
                expect_a,
                "orientation {orientation}, dest (0,0)"
            );
            assert_eq!(
                crop_source_coords(orientation, dest_b.0, dest_b.1, 2, 3),
                expect_b,
                "orientation {orientation}, dest {dest_b:?}"
            );
            assert_eq!(
                crop_source_coords(orientation, dest_c.0, dest_c.1, 2, 3),
                expect_c,
                "orientation {orientation}, dest {dest_c:?}"
            );
        }
    }

    #[test]
    fn output_coords_from_crop_is_the_inverse_of_crop_source_coords() {
        // SPEC-050 (DEC-043): the colour sink scatters crop→output, so its map
        // must be the exact inverse of the mono gather's output→crop map. Over
        // every crop pixel of several crop shapes (square, wide, tall, 1-wide,
        // 1-tall) and all eight orientations: the round trip is the identity,
        // the output coordinate lands inside the (transposed for 5-8) output
        // rectangle, and no two crop pixels share an output slot.
        for (crop_w, crop_h) in [(4, 4), (5, 3), (2, 7), (1, 6), (6, 1), (1, 1)] {
            for orientation in 1..=8 {
                let (out_w, out_h) = oriented_dimensions(orientation, crop_w, crop_h);
                let mut seen = vec![false; (out_w * out_h) as usize];
                for crop_y in 0..crop_h {
                    for crop_x in 0..crop_w {
                        let (out_x, out_y) =
                            output_coords_from_crop(orientation, crop_x, crop_y, crop_w, crop_h);
                        assert!(
                            out_x < out_w && out_y < out_h,
                            "orientation {orientation}, crop {crop_w}x{crop_h}: \
                             ({crop_x},{crop_y}) -> ({out_x},{out_y}) outside {out_w}x{out_h}"
                        );
                        assert_eq!(
                            crop_source_coords(orientation, out_x, out_y, crop_w, crop_h),
                            (crop_x, crop_y),
                            "orientation {orientation}, crop {crop_w}x{crop_h}: round trip"
                        );
                        let slot = (out_y * out_w + out_x) as usize;
                        assert!(!seen[slot], "orientation {orientation}: slot reused");
                        seen[slot] = true;
                    }
                }
                assert!(
                    seen.iter().all(|&s| s),
                    "orientation {orientation}: slot missed"
                );
            }
        }
    }

    #[test]
    fn hostile_active_area_is_rejected_not_panicked() {
        // Inverted rectangle.
        let mut sensor = base_sensor();
        sensor.active_area = Some(ActiveArea {
            top: 5,
            left: 0,
            bottom: 2,
            right: 4,
        });
        assert!(matches!(
            resolve_geometry(&sensor),
            Err(Error::InvalidActiveArea { .. })
        ));

        // Extends past the raw plane.
        let mut sensor = base_sensor();
        sensor.active_area = Some(ActiveArea {
            top: 0,
            left: 0,
            bottom: 100,
            right: 100,
        });
        assert!(matches!(
            resolve_geometry(&sensor),
            Err(Error::InvalidActiveArea { .. })
        ));
    }

    #[test]
    fn hostile_crop_is_rejected_not_panicked() {
        // DefaultCropSize larger than ActiveArea.
        let mut sensor = base_sensor();
        sensor.default_crop_size = Some(DefaultCropSize {
            width: 100,
            height: 100,
        });
        assert!(matches!(
            resolve_geometry(&sensor),
            Err(Error::InvalidDefaultCrop { .. })
        ));

        // Crop origin outside the plane (fits no crop at all once added).
        let mut sensor = base_sensor();
        sensor.default_crop_origin = Some(DefaultCropOrigin { x: 3, y: 2 });
        sensor.default_crop_size = Some(DefaultCropSize {
            width: 4,
            height: 3,
        });
        assert!(matches!(
            resolve_geometry(&sensor),
            Err(Error::InvalidDefaultCrop { .. })
        ));

        // Zero dimensions.
        let mut sensor = base_sensor();
        sensor.default_crop_size = Some(DefaultCropSize {
            width: 0,
            height: 1,
        });
        assert!(matches!(
            resolve_geometry(&sensor),
            Err(Error::InvalidDefaultCrop { .. })
        ));
    }

    #[test]
    fn hostile_orientation_is_rejected_not_panicked() {
        let mut sensor = base_sensor();
        sensor.orientation = Some(0);
        assert!(matches!(
            resolve_geometry(&sensor),
            Err(Error::UnsupportedOrientation { orientation: 0 })
        ));

        sensor.orientation = Some(9);
        assert!(matches!(
            resolve_geometry(&sensor),
            Err(Error::UnsupportedOrientation { orientation: 9 })
        ));
    }

    #[test]
    fn wrong_length_buffers_are_rejected_not_panicked() {
        let sensor = base_sensor(); // 4x3 = 12 samples
        let src = vec![0u16; 11]; // one short
        let mut dst = [0u16; 12];
        assert!(matches!(
            develop_into(&sensor, &src, &mut dst),
            Err(Error::SourcePlaneWrongLength { .. })
        ));

        let src = vec![0u16; 12];
        let mut dst = [0u16; 11]; // one short
        assert!(matches!(
            develop_into(&sensor, &src, &mut dst),
            Err(Error::DevelopBufferWrongLength { .. })
        ));
    }

    /// One optional non-identity radial `WarpRectilinear` (`OpcodeList3`),
    /// built byte by byte (DNG 1.7.0.0 §6.4.1: `N`, `kr0..3`, `kt0..1`, the
    /// optical centre; big-endian).
    fn optional_radial_warp() -> Vec<u8> {
        let mut params = 1u32.to_be_bytes().to_vec();
        for v in [1.0f64, -0.08, 0.0, 0.0, 0.0, 0.0, 0.5, 0.5] {
            params.extend_from_slice(&v.to_be_bytes());
        }
        let mut list = 1u32.to_be_bytes().to_vec();
        for v in [1u32, 0x0104_0000, 1, params.len() as u32] {
            list.extend_from_slice(&v.to_be_bytes());
        }
        list.extend_from_slice(&params);
        list
    }

    /// `SPEC-093` AC9 (d), `FU-5`, moved by `SPEC-111` AC6 (`DEC-094` item 4)
    /// and `SPEC-112` AC6 (`DEC-095`): `scratch_len` with the mix is the band
    /// formula, `T = w·(min(h, 4) + RING)` without a warp and `A + T` with one
    /// (no CA step here, so `R = C = 0`), as literals, and the constants it
    /// reads are the green ring's rows and the traversal's ring.
    #[test]
    fn ac9_scratch_len_under_the_mix_is_the_strip_formula() {
        // The green ring's rows and the ring, each named.
        assert_eq!(crate::demosaic::GREEN_RING_ROWS, 4);
        assert_eq!(crate::demosaic::RING, 8);

        let rational = |num, den| Rational { num, den };
        let mut options = DevelopOptions {
            mono_mix: Some([
                rational(2126, 10000),
                rational(7152, 10000),
                rational(722, 10000),
            ]),
            ..DevelopOptions::default()
        };

        // Fixture (iii): 20 x 1100, ActiveArea 18 x 1096, no warp:
        // 20·(4 + 8) = 240 (10,540 before SPEC-111).
        let mut tall = base_sensor();
        tall.width = 20;
        tall.height = 1100;
        tall.active_area = Some(ActiveArea {
            top: 3,
            left: 1,
            bottom: 1099,
            right: 19,
        });
        tall.default_crop_origin = Some(DefaultCropOrigin { x: 1, y: 5 });
        tall.default_crop_size = Some(DefaultCropSize {
            width: 16,
            height: 1090,
        });
        assert_eq!(scratch_len(&tall, &options).unwrap(), 240);

        // An 8 x 8 plane with a warp: 64 + 8·(4 + 8) = 160 (64 + max(64, 96),
        // also 160, before SPEC-112; 192 before SPEC-111).
        let mut small = base_sensor();
        small.width = 8;
        small.height = 8;
        small.opcode_lists[2] = true;
        small.opcode_list_3 = Some(optional_radial_warp());
        assert_eq!(scratch_len(&small, &options).unwrap(), 160);

        // Fixture (iv): (iii) with the warp, active 18·1096 = 19,728:
        // 19,728 + 240 = 19,968 (19,728 + max(19,728, 240) = 39,456 before
        // SPEC-112).
        let mut tall_warped = tall.clone();
        tall_warped.opcode_lists[2] = true;
        tall_warped.opcode_list_3 = Some(optional_radial_warp());
        assert_eq!(scratch_len(&tall_warped, &options).unwrap(), 19_968);
        // At warp_alpha 0 the warp is the identity, so it is T again.
        options.warp_alpha = 0.0;
        assert_eq!(scratch_len(&tall_warped, &options).unwrap(), 240);

        // A 20 x 3 plane, no warp: the ring holds min(h, 4) = 3 rows, so
        // 20·(3 + 8) = 220 (`DEC-094` item 3).
        let mut short = base_sensor();
        short.width = 20;
        short.height = 3;
        options.warp_alpha = 1.0;
        assert_eq!(scratch_len(&short, &options).unwrap(), 220);
    }

    /// `SPEC-112` AC6 (`DEC-095`), replacing `SPEC-111`'s
    /// `scratch_len_never_grows`: the developed mix's scratch is `T + R + C`
    /// without a warp and `A + T + R + C` with one (`T = w·(min(h, 4) + 8)`,
    /// `R = 3·(2H + 2)·w`, `C = 4·aw`, both 0 without the CA step); it is at
    /// most `SPEC-111`'s formula (`A + max(A, T + R)` or `T + R`, kept here as
    /// the reference) plus `C`, and strictly below it whenever a warp applies
    /// and `A > T + R + C`. Over widths 1 to 9 and 4,000, heights 1 to 9 and
    /// 600 to 1,200, with and without a warp, and no CA step or a halo `H` of
    /// 0 to 3.
    #[test]
    fn scratch_len_after_the_fused_warp() {
        let spec_111 = |w: u64, h: u64, warp: bool, halo: Option<u64>| -> u64 {
            let t = w * (core::cmp::min(h, 4) + 8);
            let r = halo.map_or(0, |hh| 3 * (2 * hh + 2) * w);
            let a = w * h;
            if warp {
                a + core::cmp::max(a, t + r)
            } else {
                t + r
            }
        };
        let widths = (1u32..=9).chain([4000]);
        let heights: Vec<u32> = (1u32..=9).chain(600..=1200).collect();
        let halos = [None, Some(0usize), Some(1), Some(2), Some(3)];
        let mut below = 0usize;
        for w in widths {
            for &h in &heights {
                let mut sensor = base_sensor();
                sensor.width = w;
                sensor.height = h;
                sensor.active_area = None;
                sensor.default_crop_origin = None;
                sensor.default_crop_size = None;
                let geometry = resolve_geometry(&sensor).unwrap();
                let (wu, hu) = (u64::from(w), u64::from(h));
                for warp in [false, true] {
                    for halo in halos {
                        let new = mix_needed_scratch(&sensor, &geometry, warp, halo, 0, 1).unwrap();
                        let new = u64::try_from(new).unwrap();
                        let hh = halo.map(|v| v as u64);
                        let (t, a) = (wu * (core::cmp::min(hu, 4) + 8), wu * hu);
                        let r = hh.map_or(0, |hh| 3 * (2 * hh + 2) * wu);
                        let c = hh.map_or(0, |_| 4 * wu);
                        let formula = if warp { a + t + r + c } else { t + r + c };
                        let case = format!("{w} x {h} warp {warp} halo {halo:?}");
                        assert_eq!(new, formula, "{case}");
                        let reference = spec_111(wu, hu, warp, hh);
                        assert!(new <= reference + c, "{case}");
                        if warp && a > t + r + c {
                            assert!(new < reference, "{case}");
                            below += 1;
                        }
                    }
                }
            }
        }
        assert!(below > 1000, "{below} warped cases below SPEC-111's");
    }

    // ── PATCH-010 finding 1: a scratch length `vec![0u16; n]` can allocate ──

    /// The most `u16` samples a `Vec` can hold: its byte size must fit
    /// `isize::MAX`. Written from the std rule, not from the crate's own
    /// constant, so the tests below do not just echo the code under test.
    fn std_max_u16_samples() -> u64 {
        (isize::MAX as u64) / 2
    }

    /// Sensor and geometry with a plane (and an active area) of exactly
    /// `w * h` samples, no crop or active-area tags.
    fn huge_plane(w: u32, h: u32) -> (Sensor, Geometry) {
        let mut sensor = base_sensor();
        sensor.width = w;
        sensor.height = h;
        let geometry = resolve_geometry(&sensor).unwrap();
        (sensor, geometry)
    }

    /// Nothing here allocates: the sizing functions only do arithmetic, so the
    /// largest representable array and the first unrepresentable length are
    /// both asked about without making either.
    #[test]
    fn mono_scratch_len_refuses_what_vec_cannot_allocate() {
        // 2^62 - 1 = (2^31 - 1)(2^31 + 1) is isize::MAX / 2 on a 64-bit
        // target, the largest u16 array; 2^62 = 2^31 * 2^31 is one past it.
        let max = std_max_u16_samples();
        if usize::BITS == 64 {
            let (sensor, geometry) = huge_plane((1 << 31) - 1, (1 << 31) + 1);
            assert_eq!(
                needed_scratch(&sensor, &geometry, true, false, 0).unwrap() as u64,
                max
            );
            let (sensor, geometry) = huge_plane(1 << 31, 1 << 31);
            assert!(matches!(
                needed_scratch(&sensor, &geometry, true, false, 7),
                Err(Error::DevelopScratchWrongLength {
                    expected,
                    actual: 7
                }) if expected == max + 1
            ));
        }
    }

    #[test]
    fn mix_scratch_len_refuses_what_vec_cannot_allocate() {
        // One band of a 1 x 1 sensor needs T = 1 * (min(1, 4) + 8) = 9
        // samples and no ring (no halo), so `bands` scales the length: the
        // largest array is `max / 9` bands, one more is 9 samples past it.
        let (sensor, geometry) = huge_plane(1, 1);
        let max = std_max_u16_samples();
        let fits = usize::try_from(max / 9).unwrap();
        let ok = mix_needed_scratch(&sensor, &geometry, false, None, 0, fits).unwrap();
        assert_eq!(ok as u64, fits as u64 * 9);
        assert!(ok as u64 <= max);
        assert!(matches!(
            mix_needed_scratch(&sensor, &geometry, false, None, 0, fits + 1),
            Err(Error::DevelopScratchWrongLength { expected, actual: 0 }) if expected > max
        ));
    }

    /// The sizing API and the allocating develop agree because both go through
    /// the one conversion; pin it at its edge on every pointer width, from the
    /// width's own `isize::MAX`.
    #[test]
    fn scratch_samples_edge_is_the_vec_capacity_limit() {
        let max = std_max_u16_samples();
        assert_eq!(scratch_samples(max, 0).unwrap() as u64, max);
        assert!(matches!(
            scratch_samples(max + 1, 3),
            Err(Error::DevelopScratchWrongLength { expected, actual: 3 }) if expected == max + 1
        ));
        assert!(scratch_samples(0, 0).is_ok());
        assert!(scratch_samples(u64::MAX, 0).is_err());
    }

    /// Compile-checked only off a 32-bit host: the literal edge for wasm32
    /// (`isize::MAX` = 2^31 - 1, so 2^30 - 1 samples). It runs when the test
    /// binary runs on a 32-bit target.
    #[cfg(target_pointer_width = "32")]
    #[test]
    fn scratch_samples_edge_on_32_bit() {
        assert_eq!(scratch_samples((1 << 30) - 1, 0).unwrap(), (1 << 30) - 1);
        assert!(scratch_samples(1 << 30, 0).is_err());
    }

    // ── PATCH-010 finding 2: the radial warp is planned before any pass ─────

    /// An `OpcodeList3` holding one mandatory radial `WarpRectilinear` with the
    /// tangential terms `kt` (which the applied warp refuses when non-zero).
    fn mandatory_warp_with_kt(kt: [f64; 2]) -> Vec<u8> {
        let mut params = 1u32.to_be_bytes().to_vec();
        for v in [1.0f64, -0.08, 0.0, 0.0, kt[0], kt[1], 0.5, 0.5] {
            params.extend_from_slice(&v.to_be_bytes());
        }
        let mut list = 1u32.to_be_bytes().to_vec();
        // Flags 0: mandatory.
        for v in [1u32, 0x0104_0000, 0, params.len() as u32] {
            list.extend_from_slice(&v.to_be_bytes());
        }
        list.extend_from_slice(&params);
        list
    }

    /// Under the mono `StandardCrop` the tangential refusal used to come from
    /// the warp pass, after the normalization workers had written the scratch.
    /// An unchanged `dst` cannot tell the two apart; a sentinel-filled scratch
    /// can: refused before the first pass, no sample of it is touched.
    #[test]
    fn mono_radial_refusal_precedes_the_first_pass() {
        const SENTINEL: u16 = 0xBEEF;
        let mut sensor = base_sensor();
        sensor.opcode_lists = [false, false, true];
        sensor.opcode_list_3 = Some(mandatory_warp_with_kt([0.01, 0.0]));
        let options = DevelopOptions::default();
        let len = scratch_len(&sensor, &options).unwrap();
        assert_eq!(len, 12, "the normalized ActiveArea");
        let src = vec![1000u16; 12];
        for threads in [1usize, 2, 3] {
            let mut dst = vec![7u16; 12];
            let mut scratch = vec![SENTINEL; len];
            let result = develop_with_scratch_into_threaded(
                &sensor,
                &src,
                &mut dst,
                &mut scratch,
                &options,
                threads,
            );
            assert!(
                matches!(result, Err(Error::UnsupportedWarpTangentialTerms { .. })),
                "threads {threads}: {result:?}"
            );
            assert_eq!(dst, vec![7u16; 12], "threads {threads}: dst untouched");
            assert_eq!(
                scratch,
                vec![SENTINEL; len],
                "threads {threads}: a pass wrote the scratch before the refusal"
            );
        }
        // Control: the same file with a radial-only warp develops, and does
        // write the scratch, so the sentinel check can fail.
        sensor.opcode_list_3 = Some(mandatory_warp_with_kt([0.0, 0.0]));
        let mut dst = vec![7u16; 12];
        let mut scratch = vec![SENTINEL; len];
        develop_with_scratch_into(&sensor, &src, &mut dst, &mut scratch, &options).unwrap();
        assert_ne!(scratch, vec![SENTINEL; len]);
    }

    /// Error precedence is kept: a wrong-length caller scratch is still
    /// reported ahead of the warp's refusal.
    #[test]
    fn scratch_length_error_still_precedes_the_radial_refusal() {
        let mut sensor = base_sensor();
        sensor.opcode_lists = [false, false, true];
        sensor.opcode_list_3 = Some(mandatory_warp_with_kt([0.01, 0.0]));
        let src = vec![1000u16; 12];
        let mut dst = vec![7u16; 12];
        let mut scratch = vec![0u16; 5];
        assert!(matches!(
            develop_with_scratch_into(
                &sensor,
                &src,
                &mut dst,
                &mut scratch,
                &DevelopOptions::default()
            ),
            Err(Error::DevelopScratchWrongLength { .. })
        ));
    }

    // ── SPEC-112 AC3 (DEC-095 item 2): the framed warp ──────────────────────

    /// Today's (`main` `cdb8192`) warp branch of the developed mix, kept as the
    /// oracle: `apply_warp_into` into a second `ActiveArea` buffer, then the
    /// gather.
    fn warp_then_gather(
        warp: &crate::opcode::WarpRect,
        geometry: &Geometry,
        out: (u32, u32),
        active: &[u16],
        dst: &mut [u16],
    ) {
        warp_then_gather_with(warp, WarpKernel::Bilinear, geometry, out, active, dst);
    }

    /// `warp_then_gather` under `kernel` (`SPEC-129`).
    fn warp_then_gather_with(
        warp: &crate::opcode::WarpRect,
        kernel: WarpKernel,
        geometry: &Geometry,
        out: (u32, u32),
        active: &[u16],
        dst: &mut [u16],
    ) {
        let mut warped = vec![0u16; active.len()];
        crate::warp::apply_warp_with_into(
            warp,
            kernel,
            geometry.active_width,
            geometry.active_height,
            active,
            &mut warped,
        )
        .unwrap();
        crop_and_orient_from_active_into(geometry, out.0, out.1, &warped, dst);
    }

    /// SPEC-112 AC3: for each orientation, `apply_orientation` off, a
    /// `StandardCrop` with odd origins and the crop one less than the area in
    /// each axis, `FullActiveArea`, and three warps (one off-centre), the
    /// one-pass write equals the warp then the gather, and writes every `dst`
    /// sample.
    #[test]
    fn framed_warp_equals_the_warp_then_the_gather() {
        const SENTINEL: u16 = 0xBEEF;
        let warps = [
            crate::opcode::WarpRect {
                kr: [0.999251106, -0.0613765129, -0.0939155414, 0.0558820092],
                kt: [0.0, 0.0],
                cx: 0.5,
                cy: 0.5,
                planes: 1,
            },
            crate::opcode::WarpRect {
                kr: [1.0, -0.35, 0.12, -0.04],
                kt: [0.0, 0.0],
                cx: 0.37,
                cy: 0.61,
                planes: 1,
            },
            crate::opcode::WarpRect {
                kr: [0.97, 0.21, 0.08, 0.03],
                kt: [0.0, 0.0],
                cx: 0.5,
                cy: 0.5,
                planes: 1,
            },
        ];
        let (aw, ah) = (23u32, 17u32);
        let active: Vec<u16> = (0..aw * ah)
            .map(|i| u16::try_from((i * 7919 + 1234) % 60000 + 17).unwrap())
            .collect();
        let crops = [
            ("odd-origin", 3u32, 5u32, 15u32, 9u32),
            ("one-less-x", 1, 0, aw - 1, ah),
            ("one-less-y", 0, 1, aw, ah - 1),
            ("full", 0, 0, aw, ah),
        ];
        let mut cases = 0;
        let kernels = [WarpKernel::Bilinear, WarpKernel::CatmullRom];
        for (warp, kernel) in warps.iter().flat_map(|w| kernels.map(|k| (w, k))) {
            for (name, ox, oy, cw, ch) in crops {
                for orientation in 1..=8u32 {
                    let geometry = || Geometry {
                        active_left: 2,
                        active_top: 1,
                        active_width: aw,
                        active_height: ah,
                        crop_origin_x: ox,
                        crop_origin_y: oy,
                        crop_width: cw,
                        crop_height: ch,
                        orientation,
                    };
                    for full in [false, true] {
                        for apply_orientation in [true, false] {
                            let options = DevelopOptions {
                                framing: if full {
                                    Framing::FullActiveArea
                                } else {
                                    Framing::StandardCrop
                                },
                                apply_orientation,
                                ..DevelopOptions::default()
                            };
                            let g = apply_options(geometry(), &options);
                            let out =
                                oriented_dimensions(g.orientation, g.crop_width, g.crop_height);
                            let n = (out.0 * out.1) as usize;
                            let mut got = vec![SENTINEL; n];
                            let mut want = vec![0u16; n];
                            let plan =
                                crate::warp::radial_plan(warp, g.active_width, g.active_height)
                                    .unwrap()
                                    .with_kernel(kernel);
                            warp_framed_planned(
                                Some(plan),
                                &g,
                                out.0,
                                &active,
                                g.active_width as usize,
                                &mut got,
                                1,
                            )
                            .unwrap();
                            warp_then_gather_with(warp, kernel, &g, out, &active, &mut want);
                            let case = format!(
                                "{name} {kernel:?} o{orientation} full {full} orient {apply_orientation} {warp:?}"
                            );
                            assert_eq!(got, want, "{case}");
                            assert!(!want.contains(&SENTINEL), "{case}: oracle hit the sentinel");
                            cases += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(cases, 3 * 2 * 4 * 8 * 4);
    }

    /// SPEC-120 AC3 (`DEC-101` item 2): the framed warp reads its `ActiveArea`
    /// from a plane-shaped buffer in place, at row stride `W` from the
    /// `ActiveArea`'s top-left, which is how the mono develop with
    /// `FixBadPixelsConstant` reads its fixed and normalised plane copy. For
    /// planes with the `ActiveArea` inset on every side (so a stride of `aw`,
    /// a missing row offset or a missing column offset reads the border, which
    /// holds values no `ActiveArea` sample has), every orientation, both
    /// framings, orientation applied or not, crops at odd origins and one less
    /// than the area, four warps (the identity among them), the write equals
    /// the warp then the gather over the compacted `ActiveArea`, and writes
    /// every `dst` sample. With the stride equal to `aw` and no border it is
    /// today's call.
    #[test]
    fn framed_warp_reads_the_active_area_in_place_at_the_plane_stride() {
        const SENTINEL: u16 = 0xBEEF;
        const BORDER: u16 = 0xFFF1;
        let w = |kr: [f64; 4], cx: f64, cy: f64| crate::opcode::WarpRect {
            kr,
            kt: [0.0, 0.0],
            cx,
            cy,
            planes: 1,
        };
        let warps = [
            w(
                [0.999251106, -0.0613765129, -0.0939155414, 0.0558820092],
                0.5,
                0.5,
            ),
            w([1.0, -0.35, 0.12, -0.04], 0.37, 0.61),
            w([0.97, 0.21, 0.08, 0.03], 0.5, 0.5),
            w([1.0, 0.0, 0.0, 0.0], 0.5, 0.5),
        ];
        // (plane width, plane height, left, top, aw, ah)
        let planes = [
            (31u32, 22u32, 3u32, 2u32, 23u32, 17u32),
            (9, 8, 4, 3, 1, 4),
            (9, 8, 2, 5, 6, 1),
            (5, 5, 2, 2, 1, 1),
            (23, 17, 0, 0, 23, 17),
        ];
        let mut cases = 0;
        for (pw, ph, left, top, aw, ah) in planes {
            let value = |x: u32, y: u32| -> u16 {
                u16::try_from(((y * aw + x) * 7919 + 1234) % 60000 + 17).unwrap()
            };
            let active: Vec<u16> = (0..ah)
                .flat_map(|y| (0..aw).map(move |x| (x, y)))
                .map(|(x, y)| value(x, y))
                .collect();
            let mut plane = vec![BORDER; (pw * ph) as usize];
            for y in 0..ah {
                for x in 0..aw {
                    plane[((top + y) * pw + left + x) as usize] = value(x, y);
                }
            }
            let origin = (top * pw + left) as usize;
            let crops = [
                (
                    1u32.min(aw - 1),
                    1u32.min(ah - 1),
                    aw - 1u32.min(aw - 1),
                    ah - 1u32.min(ah - 1),
                ),
                (0, 0, aw, ah),
            ];
            for warp in &warps {
                for (ox, oy, cw, ch) in crops {
                    for orientation in 1..=8u32 {
                        for full in [false, true] {
                            for apply_orientation in [true, false] {
                                let options = DevelopOptions {
                                    framing: if full {
                                        Framing::FullActiveArea
                                    } else {
                                        Framing::StandardCrop
                                    },
                                    apply_orientation,
                                    ..DevelopOptions::default()
                                };
                                let geometry = Geometry {
                                    active_left: left,
                                    active_top: top,
                                    active_width: aw,
                                    active_height: ah,
                                    crop_origin_x: ox,
                                    crop_origin_y: oy,
                                    crop_width: cw.max(1),
                                    crop_height: ch.max(1),
                                    orientation,
                                };
                                let g = apply_options(geometry, &options);
                                let out =
                                    oriented_dimensions(g.orientation, g.crop_width, g.crop_height);
                                let n = (out.0 * out.1) as usize;
                                let mut want = vec![0u16; n];
                                warp_then_gather(warp, &g, out, &active, &mut want);
                                let mut got = vec![SENTINEL; n];
                                warp_framed_into(
                                    warp,
                                    &g,
                                    out.0,
                                    &plane[origin..],
                                    pw as usize,
                                    &mut got,
                                    1,
                                )
                                .unwrap();
                                let case = format!(
                                    "{pw}x{ph} at ({left}, {top}) {aw}x{ah} crop ({ox}, {oy}) \
                                     o{orientation} full {full} orient {apply_orientation} {warp:?}"
                                );
                                assert_eq!(got, want, "{case}");
                                assert!(
                                    !want.contains(&SENTINEL),
                                    "{case}: oracle hit the sentinel"
                                );
                                assert!(!got.contains(&BORDER), "{case}: read the border");
                                cases += 1;
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(cases, 5 * 4 * 2 * 8 * 4);
    }

    /// SPEC-120 verify V-1 (`DEC-101` item 3): the in-place normalise leaves
    /// each `ActiveArea` sample equal to [`normalize_active_area_into`]'s
    /// compacted value and every other sample raw, with a level that depends
    /// on the sample and both raw coordinates (so a row, column or coordinate
    /// slip shows), on inset, one-column, one-row, one-pixel and borderless
    /// areas. Run one `ActiveArea` row at a time in reverse order it leaves
    /// the same plane (the row tiling the threaded develop will use), and on
    /// an `ActiveArea` that runs past the plane (which `resolve_geometry`
    /// refuses before the passes) it skips the rows outside without a panic.
    #[test]
    fn verify_in_place_normalise_equals_the_compacted_one_by_any_row_tiling() {
        let level = |s: u16, x: u32, y: u32| {
            s.wrapping_mul(3)
                .wrapping_add(u16::try_from((x * 131 + y * 17) % 65_536).unwrap())
        };
        // (plane width, plane height, left, top, aw, ah)
        let planes = [
            (31u32, 22u32, 3u32, 2u32, 23u32, 17u32),
            (9, 8, 4, 3, 1, 4),
            (9, 8, 2, 5, 6, 1),
            (5, 5, 2, 2, 1, 1),
            (23, 17, 0, 0, 23, 17),
            (6, 4, 0, 3, 6, 1),
        ];
        for (pw, ph, left, top, aw, ah) in planes {
            let mut sensor = base_sensor();
            sensor.width = pw;
            sensor.height = ph;
            let area = |top: u32, ah: u32| Geometry {
                active_left: left,
                active_top: top,
                active_width: aw,
                active_height: ah,
                crop_origin_x: 0,
                crop_origin_y: 0,
                crop_width: aw,
                crop_height: ah,
                orientation: 1,
            };
            let src: Vec<u16> = (0..pw * ph)
                .map(|i| u16::try_from((i * 7919 + 11) % 60_000).unwrap())
                .collect();
            let mut want = vec![0u16; (aw * ah) as usize];
            normalize_active_area_into(&sensor, &area(top, ah), level, &src, &mut want);
            let mut whole = src.clone();
            normalize_active_area_in_place(&sensor, &area(top, ah), level, &mut whole);
            for y in 0..ph {
                for x in 0..pw {
                    let inside = (left..left + aw).contains(&x) && (top..top + ah).contains(&y);
                    let expected = if inside {
                        want[((y - top) * aw + x - left) as usize]
                    } else {
                        src[(y * pw + x) as usize]
                    };
                    assert_eq!(
                        whole[(y * pw + x) as usize],
                        expected,
                        "{pw}x{ph} area ({left}, {top}) {aw}x{ah} at ({x}, {y})"
                    );
                }
            }
            let mut banded = src.clone();
            for y in (0..ah).rev() {
                normalize_active_area_in_place(&sensor, &area(top + y, 1), level, &mut banded);
            }
            assert_eq!(banded, whole, "{pw}x{ph} area ({left}, {top}): row tiling");
        }

        // Past the plane: the last two rows and a hostile origin are skipped.
        let mut sensor = base_sensor();
        sensor.width = 5;
        sensor.height = 4;
        let src: Vec<u16> = (0..20).map(|i| 1000 + i).collect();
        for (top, ah) in [(2u32, 4u32), (u32::MAX, 3)] {
            let geometry = Geometry {
                active_left: 1,
                active_top: top,
                active_width: 4,
                active_height: ah,
                crop_origin_x: 0,
                crop_origin_y: 0,
                crop_width: 4,
                crop_height: ah,
                orientation: 1,
            };
            let mut plane = src.clone();
            normalize_active_area_in_place(&sensor, &geometry, level, &mut plane);
            for (i, (&got, &raw)) in plane.iter().zip(&src).enumerate() {
                let (x, y) = (i as u32 % 5, i as u32 / 5);
                let inside = x >= 1 && top != u32::MAX && y >= top;
                let expected = if inside { level(raw, x, y) } else { raw };
                assert_eq!(got, expected, "top {top} at ({x}, {y})");
            }
        }
    }

    /// SPEC-120 verify V-2 (`DEC-101` item 2): the framed warp never panics
    /// on a view shorter than its geometry and stride imply, or on a stride
    /// whose row offsets overflow (`run_passes` passes neither: the geometry
    /// checks keep the view whole, and its fallback is `&[]`). Each read
    /// falls back to 0 and every `dst` sample is still written, under a
    /// radial warp and the identity, both strided arms.
    #[test]
    fn verify_framed_warp_on_a_short_view_or_a_hostile_stride_writes_without_a_panic() {
        const SENTINEL: u16 = 0xBEEF;
        let geometry = Geometry {
            active_left: 2,
            active_top: 1,
            active_width: 4,
            active_height: 3,
            crop_origin_x: 1,
            crop_origin_y: 1,
            crop_width: 3,
            crop_height: 2,
            orientation: 6,
        };
        let out = oriented_dimensions(6, 3, 2);
        let warp = |kr: [f64; 4]| crate::opcode::WarpRect {
            kr,
            kt: [0.0, 0.0],
            cx: 0.5,
            cy: 0.5,
            planes: 1,
        };
        let full = [900u16; 12];
        for warp in [warp([0.97, 0.21, 0.08, 0.03]), warp([1.0, 0.0, 0.0, 0.0])] {
            for (view, stride) in [
                (&full[..0], 4usize),
                (&full[..1], 4),
                (&full[..7], 4),
                (&full[..], usize::MAX),
                (&full[..], usize::MAX / 2 + 1),
                (&full[..], 0),
            ] {
                let mut dst = vec![SENTINEL; (out.0 * out.1) as usize];
                warp_framed_into(&warp, &geometry, out.0, view, stride, &mut dst, 1).unwrap();
                assert!(
                    dst.iter().all(|&v| v != SENTINEL),
                    "{warp:?} view {} stride {stride}: every slot written",
                    view.len()
                );
                assert!(
                    dst.iter().all(|&v| v <= 900),
                    "{warp:?} view {} stride {stride}: only view samples or 0",
                    view.len()
                );
            }
        }
    }

    /// SPEC-112 AC3: the framed warp keeps `apply_warp_into`'s refusals and
    /// their order, before any write to `dst`.
    #[test]
    fn framed_warp_refuses_as_the_warp_does() {
        let geometry = Geometry {
            active_left: 0,
            active_top: 0,
            active_width: 4,
            active_height: 3,
            crop_origin_x: 0,
            crop_origin_y: 0,
            crop_width: 4,
            crop_height: 3,
            orientation: 1,
        };
        let active = vec![100u16; 12];
        let mut bad = crate::opcode::WarpRect {
            kr: [0.98, -0.02, 0.0, 0.0],
            kt: [0.01, 0.0],
            cx: 0.5,
            cy: 0.5,
            planes: 1,
        };
        let mut dst = vec![7u16; 12];
        assert!(matches!(
            warp_framed_into(&bad, &geometry, 4, &active, 4, &mut dst, 1),
            Err(Error::UnsupportedWarpTangentialTerms { .. })
        ));
        bad.cx = f64::NAN;
        assert!(matches!(
            warp_framed_into(&bad, &geometry, 4, &active, 4, &mut dst, 1),
            Err(Error::NonFiniteWarpCoefficients)
        ));
        assert_eq!(dst, vec![7u16; 12], "nothing written on refusal");
    }

    /// SPEC-112 verify: AC3 on tiny and odd `ActiveArea`s (1 to 4 by 1 to 4,
    /// 1 × 7, 7 × 1, 5 × 2), every crop rectangle inside each (every origin
    /// and size, so 1-wide and 1-tall crops and the rim rows and columns), all
    /// eight orientations, and warps that include the identity, an optical
    /// centre outside the plane, a negative scale and extreme magnitudes
    /// (`closed-form-numeric-needs-extreme-magnitude-fixtures`: coefficients
    /// whose source coordinates overflow to infinity or NaN). The one-pass
    /// write equals the warp then the gather and writes every `dst` sample.
    #[test]
    fn verify_framed_warp_on_tiny_areas_every_crop_and_extreme_warps() {
        const SENTINEL: u16 = 0xBEEF;
        let w = |kr: [f64; 4], cx: f64, cy: f64| crate::opcode::WarpRect {
            kr,
            kt: [0.0, 0.0],
            cx,
            cy,
            planes: 1,
        };
        let warps = [
            w([1.0, 0.0, 0.0, 0.0], 0.5, 0.5),
            w(
                [0.999251106, -0.0613765129, -0.0939155414, 0.0558820092],
                0.5,
                0.5,
            ),
            w([1.0, -0.35, 0.12, -0.04], 0.37, 0.61),
            w([0.97, 0.21, 0.08, 0.03], 2.5, -1.0),
            w([-3.0, 0.0, 0.0, 0.0], 0.5, 0.5),
            w([1e-300, 0.0, 0.0, 0.0], 0.37, 0.37),
            w([1e6, -1e8, 1e10, -1e12], 0.5, 0.5),
            w([1e300, 1e300, -1e300, 1e300], 0.37, 0.61),
            w([1e300, 1e300, -1e300, 1e300], 2.5, -1.0),
            w([f64::MAX, f64::MIN, 0.0, f64::MAX], 0.0, 1.0),
        ];
        let areas = (1u32..=4)
            .flat_map(|aw| (1u32..=4).map(move |ah| (aw, ah)))
            .chain([(1, 7), (7, 1), (5, 2)]);
        let mut cases = 0usize;
        for (aw, ah) in areas {
            let active: Vec<u16> = (0..aw * ah)
                .map(|i| u16::try_from((i * 7919 + 1234) % 60000 + 17).unwrap())
                .collect();
            for warp in &warps {
                for ox in 0..aw {
                    for cw in 1..=aw - ox {
                        for oy in 0..ah {
                            for ch in 1..=ah - oy {
                                for orientation in 1..=8u32 {
                                    let g = Geometry {
                                        active_left: 1,
                                        active_top: 2,
                                        active_width: aw,
                                        active_height: ah,
                                        crop_origin_x: ox,
                                        crop_origin_y: oy,
                                        crop_width: cw,
                                        crop_height: ch,
                                        orientation,
                                    };
                                    let out = oriented_dimensions(orientation, cw, ch);
                                    let n = (out.0 * out.1) as usize;
                                    let mut got = vec![SENTINEL; n];
                                    let mut want = vec![0u16; n];
                                    warp_framed_into(
                                        warp,
                                        &g,
                                        out.0,
                                        &active,
                                        g.active_width as usize,
                                        &mut got,
                                        1,
                                    )
                                    .unwrap();
                                    warp_then_gather(warp, &g, out, &active, &mut want);
                                    assert_eq!(
                                        got, want,
                                        "{aw}x{ah} crop ({ox}, {oy}) {cw}x{ch} o{orientation} {warp:?}"
                                    );
                                    cases += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
        assert!(cases > 10_000, "{cases} cases");
    }
}
