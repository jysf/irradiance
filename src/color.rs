//! Colour transform — camera-space linear RGB to display-referred sRGB.
//!
//! STAGE-007's [`crate::demosaic::demosaic_into`] produces **camera-space**
//! linear RGB: the channels are the sensor's native primaries, scaled by the
//! camera's own white, with no display encoding — so a demosaiced image reads
//! greenish and flat. This module (STAGE-008, `SPEC-033`) turns it into a
//! **display-referred sRGB** image, the first recognisable colour picture.
//!
//! # The transform — one 3×3 matrix built once (`DEC-033`)
//!
//! Three linear stages fold into a single 3×3 matrix `M`, built once per image
//! and applied per pixel:
//!
//! 1. **White balance** from `AsShotNeutral` (`asn`): a neutral subject reads
//!    `asn` in camera space, so `D = diag(1/asn_R, 1/asn_G, 1/asn_B)` maps
//!    neutral to `(1, 1, 1)`.
//! 2. **camera → XYZ(D50)**: `ForwardMatrix1` (`FM1`) already maps white-balanced
//!    camera values to XYZ(D50), so `cam2xyz = FM1 · D`. When no `ForwardMatrix`
//!    is present (the Nikon D300S), `ColorMatrix1` (`CM1`) maps XYZ→camera, so
//!    `cam2xyz = CA(W→D50) · inv(CM1)` with scene white `W = inv(CM1)·asn`,
//!    Bradford-adapted to D50 (DNG spec ch. 6). **No `D`** on this path: `inv(CM)`
//!    expects raw camera values, and `D` already counted white balance (the
//!    original `inv(CM1)·D` tinted grey magenta; fixed in `DEVELOP_VERSION` 2).
//! 3. **XYZ(D50) → linear sRGB**: the committed constant `C = S · B`, where
//!    `BRADFORD_D50_TO_D65` (`B`) is the Bradford chromatic adaptation and
//!    `SRGB_FROM_XYZ_D65` (`S`) is IEC 61966-2-1's linear-sRGB-from-XYZ(D65).
//!
//! `M = C · cam2xyz` (`= C · FM1 · D`, or `C · CA · inv(CM1)`).
//!
//! # Scene-adaptive interpolation (`SPEC-034`, `DEC-034`)
//!
//! A DNG is calibrated at **two** illuminants — `ColorMatrix1/2` (and often
//! `ForwardMatrix1/2`) at `CalibrationIlluminant1/2` — and the colour-correct
//! matrix for a shot is the one **interpolated** between them at the scene's own
//! colour temperature. When both calibrations are present (and both illuminant
//! codes are known), this module finds the scene interpolation weight
//! `g ∈ [0, 1]` from `AsShotNeutral` by the DNG reciprocal-temperature
//! `NeutralToXY` method, run **to convergence** (`DEC-076` §5, which replaced
//! `DEC-034`'s fixed 3 passes): from the D50 chromaticity, each pass derives the
//! CCT of the current `xy` by **McCamy's cubic** (a polynomial, so the whole
//! weight stays `+ − × ÷` only), the mired weight `g` between the two
//! `CalibrationIlluminant` CCTs, and the next `xy` from the camera neutral
//! mapped through `inv(X(g))`, `X(g) = (1−g)·X1 + g·X2` (below). It stops when
//! `|Δx| + |Δy| < 1e-7`, or after 30 passes at the midpoint of the last two. The
//! matrices are then lerped at the final `g` (`FM(g)` when both forward matrices
//! are present, else `inv(X(g))`) and `cam2xyz` built from them exactly as the
//! single-illuminant path does. The weight is computed **once per image**, off
//! the per-pixel path. See `scene_weight`.
//!
//! # Camera calibration (`SPEC-085`, `DEC-076`)
//!
//! The DNG camera model is `XYZtoCamera = AB · CC · CM`: `AnalogBalance` (`AB`,
//! a diagonal; absent is the identity) and `CameraCalibration1/2` (`CC_i`) sit
//! in front of each `ColorMatrix`. `AB` always applies. `CC_1/2` apply only
//! when `CameraCalibrationSignature` equals `ProfileCalibrationSignature`, an
//! absent signature counting as empty; otherwise they are the identity.
//!
//! - **ColorMatrix path:** fold per illuminant, `X_i = AB · CC_i · CM_i`, and
//!   lerp the **products** (Adobe's DNG SDK form); `X(g)` takes `CM`'s place.
//! - **ForwardMatrix path:** `K(g) = AB · lerp(CC_1, CC_2, g)`, the reference
//!   neutral `R = inv(K(g)) · AsShotNeutral`, and
//!   `cam2xyz = FM(g) · diag(1/R) · inv(K(g))`. For a diagonal `K` this equals
//!   `FM(g) · D` in real arithmetic, so there the calibration acts only through
//!   `g`.
//! - **Identity:** when `AB · CC_i` is exactly the identity the fold is skipped
//!   and the ForwardMatrix path keeps `D` from the rationals, so a file without
//!   a calibration (or with an identity one) takes the same arithmetic as
//!   before, to the bit.
//!
//! Only what is used is checked (`DEC-076` §3): `CC_1` whenever the rule
//! applies it, `CC_2` only when the dual-illuminant path also runs. See
//! `resolve_calibration`.
//!
//! When the interpolation preconditions are not met — no `ColorMatrix2`, a
//! missing or unknown `CalibrationIlluminant`, `T1 == T2`, or a degenerate step
//! in the iteration — the build falls back to the **single-illuminant** path
//! (`ForwardMatrix1`, else `inv(ColorMatrix1)`), which is **byte-identical** to
//! `SPEC-033`. So a single-calibration sensor is unchanged (the regression
//! guard), and only dual-calibration files shift — toward the scene illuminant.
//! Public signatures are unchanged; this is an internal accuracy refinement.
//!
//! # Arithmetic — committed-constant `f64`, basic ops only (`DEC-033`)
//!
//! The build and per-pixel apply are `f64` using only `+ − × ÷`. These are
//! IEEE-754 correctly-rounded and byte-identical on macOS and Linux (no FMA, no
//! transcendental) — the same basis [`crate::tone::to_linear_f32_into`] already
//! relies on, and [`crate::warp`]'s radial polynomial. This is **not** the
//! exact-rational discipline of `DEC-030` (the colour-**metadata** oracle, which
//! stays exact): the sRGB primaries and the Bradford CAT are irrational, so —
//! exactly as `DEC-025` runs the OETF's transcendental once into a committed
//! table — the irrational colour constant `C` is built from the **committed**
//! `S`/`B` arrays, and determinism comes from committed data + IEEE basic ops.
//!
//! The sRGB **OETF** is not applied here: this module produces **linear**-sRGB,
//! and [`crate::tone::encode_srgb16_into`] (the committed `DEC-025` table) does
//! the display encode. `color` outputs linear; `tone` encodes.
//!
//! # Scale-free apply (`DEC-018`)
//!
//! Inputs and outputs are interleaved `u16` where full-scale `65535` means
//! `1.0` (`DEC-018`), so the `/65535` on input and `×65535` on output cancel and
//! the apply is scale-free: `out_i = Σ_j M[i][j]·cam_j` directly, with `cam_j`
//! the `u16` value. Each result is clamped to `[0, 65535]` **before** the
//! round-half-up quantize, so a saturated highlight or a negative off-gamut mix
//! is pinned to the window and the rounding can never leave `u16` range (the
//! clamp is load-bearing, `DEC-018`).
//!
//! # Caller-owned buffers (`DEC-016`)
//!
//! Like [`crate::plane::unpack_into`], [`crate::develop::develop_into`] and
//! [`crate::demosaic::demosaic_into`], the public functions here write a
//! caller-owned `dst`. [`develop_color_into`] and [`develop_color_f32_into`]
//! allocate no `width·height` scratch (`SPEC-049`'s fuse, `DEC-042`; the green
//! on a four-row ring since `SPEC-111`, `DEC-094`): the mosaic is
//! level-normalised once into a small rolling row cache (not a full scratch
//! plane) and the colour matrix is applied straight
//! into `dst`, so neither a normalized mosaic nor a camera-RGB intermediate is
//! allocated. The public `src`/`dst` stay caller-owned.
//!
//! # Float entry point (`SPEC-049`, `DEC-042`)
//!
//! [`develop_color_f32_into`] shares that fused pipeline but writes scene-linear
//! `f32` directly, equal to `to_linear_f32_into(develop_color_into(..))` to the
//! bit (quantise to `u16`, then `/65535.0`), so a float consumer never holds the
//! `u16` result and its `f32` copy at once.
//!
//! # Sensor-geometry plane (`SPEC-091`, `DEC-079`)
//!
//! [`srgb_linear_plane_into`] and [`srgb_linear_plane_f32_into`] run the same
//! fused pipeline but through an identity sink: every pixel of the
//! `width·height` plane is written, masked border included, with no crop,
//! orientation or warp. `DEC-079` defines the mixer's weights on this plane's
//! space (linear sRGB). The `u16` form is the existing colour pixel (clamped);
//! the `f32` form is the matrix's `f64` sum `/ 65535` cast once, **unclamped**,
//! because the clamp corrupts a mix on up to 5% of pixels (`DEC-079` fact 2).
//! The row-range forms [`srgb_linear_plane_rows_into`] and
//! [`srgb_linear_plane_rows_f32_into`] develop a band with a halo
//! (`develop_rows_banded`, `DEC-044`) and equal the whole plane bit for bit.
//!
//! # Mono mix (`SPEC-092`, `DEC-079`, `DEC-083`)
//!
//! [`mono_mix_plane_into`] and its row-range form [`mono_mix_plane_rows_into`]
//! mix a colour Bayer mosaic to a monochrome `u16` plane at the same sensor
//! geometry, through the same fused traversal and identity sink (one sample
//! per pixel instead of three). The caller's weights are linear-sRGB
//! (`DEC-079`) and fold into the camera matrix as `v = wᵀ·M`, quantised once to
//! the fixed-point row [`mono_mix_row`] returns (`i32`, 24 fraction bits). Each
//! pixel is exact `i64` arithmetic on its camera triple: the plain folded mix,
//! except that above [`MONO_MIX_FADE_START`] the negative-weight terms fade out
//! as the brightest camera channel approaches white, so a highlight never
//! darkens as it brightens through clipping. The plane's levels are the
//! constants [`MONO_MIX_BLACK`] and [`MONO_MIX_WHITE`], and [`MONO_MIX_VERSION`]
//! names the mixer's arithmetic. [`FilterPreset`] names five frozen weight
//! sets (`SPEC-123`, `DEC-103`), each an approximation of a black-and-white
//! filter look, that every mixer entry and the developed mix accept.
//!
//! # Panic policy (`no-panics-on-untrusted-input`)
//!
//! A zero-denominator required rational, an absent or ill-shaped
//! `AsShotNeutral`/`ForwardMatrix`/`ColorMatrix`, a singular `ColorMatrix`, an
//! ill-shaped applied `CameraCalibration` or `AnalogBalance`, a singular
//! calibration or a non-positive reference neutral (`DEC-076` §3), and
//! an off-gamut or saturated mix are typed errors ([`Error::MissingColorCalibration`])
//! or clamped values — never a panic and never a NaN written to `dst`. Wrong
//! buffer lengths are [`Error::ColorSourceWrongLength`] / [`Error::RgbBufferWrongLength`]
//! / [`Error::MonoBufferWrongLength`]; the mixer's weights and row are
//! [`Error::InvalidMixWeights`] / [`Error::MixRowOutOfRange`].
//!
//! # Provenance
//!
//! The DNG colour model (`ForwardMatrix`/`ColorMatrix`/`AsShotNeutral`,
//! camera→XYZ) is the Adobe DNG Specification; the sRGB primaries are
//! IEC 61966-2-1; `B` is the Bradford chromatic-adaptation transform
//! (`D50 → D65`). All three are public standards — provenance **class 1**, no
//! implementation read. The calibration (`SPEC-085`) is the specification's
//! Chapter 6 model (class 1); the signature rule's absent-as-empty, the lerp of
//! the folded products and the convergent `NeutralToXY` loop were settled by
//! reading Adobe DNG SDK 1.7.1's `dng_color_spec.cpp` (class 4, no code copied).
//! See `docs/provenance-ledger.md`.

use crate::demosaic::{
    band_count, band_edge, band_ring_work_len, check_supported_bayer, develop_color_fused,
    develop_rows_banded, develop_rows_banded_in, is_supported_bayer, run_bands, run_row_bands,
};
use crate::develop::{
    black_pattern_dims, normalize_range, oriented_dimensions, output_coords_from_crop,
    resolve_geometry, Geometry,
};
use crate::ifd::{active_area_origin, Rational, Sensor};
use crate::opcode::GainMaps;
use crate::warp::{CaColumn, CaSamples, ChromaticShift};
use crate::Error;

/// Bind `$n` to the resolved stage-2 normaliser for `$levels`, `$gains` and
/// the bad-pixel fix `$fix` and evaluate `$body` with it (`SPEC-059`,
/// `SPEC-098`). The match on the shapes runs once, outside every loop, and
/// each arm is its own monomorphisation: with no `GainMap` the normaliser is
/// exactly the [`slot_normalizer`] or [`pattern_normalizer`] closure, so a
/// file without one gains nothing in the hot loop.
macro_rules! with_normalizer {
    ($sensor:expr, $src:expr, $levels:expr, $gains:expr, $fix:expr, |$n:ident| $body:expr) => {
        match ($levels, $gains.is_empty()) {
            (ColourLevels::Slots(levels), true) => {
                let $n = slot_normalizer($sensor, $src, levels, $fix);
                $body
            }
            (ColourLevels::Pattern(pattern, range), true) => {
                let $n = pattern_normalizer($sensor, $src, pattern, range, $fix);
                $body
            }
            (ColourLevels::Slots(levels), false) => {
                let inner = slot_normalizer($sensor, $src, levels, $fix);
                let $n = gained_normalizer($sensor, inner, &$gains);
                $body
            }
            (ColourLevels::Pattern(pattern, range), false) => {
                let inner = pattern_normalizer($sensor, $src, pattern, range, $fix);
                let $n = gained_normalizer($sensor, inner, &$gains);
                $body
            }
        }
    };
}

/// Linear sRGB ← CIE XYZ (D65), the IEC 61966-2-1 primaries (sRGB colour space
/// definition). The inverse of the published XYZ-from-sRGB matrix; its rows map
/// the D65 white point to `(1, 1, 1)`. A committed `f64` constant (`DEC-033`):
/// the sRGB primaries are irrational, so this is transcribed from the standard
/// once and reproduced exactly, as `DEC-025` does for the OETF table.
const SRGB_FROM_XYZ_D65: [[f64; 3]; 3] = [
    [3.2404542, -1.5371385, -0.4985314],
    [-0.9692660, 1.8760108, 0.0415560],
    [0.0556434, -0.2040259, 1.0572252],
];

/// Bradford chromatic adaptation, CIE XYZ (D50) → CIE XYZ (D65). Maps the D50
/// white point `[0.96422, 1.0, 0.82521]` to the D65 white point
/// `[0.95047, 1.0, 1.08883]`. A committed `f64` constant (`DEC-033`): the
/// Bradford cone-response matrix is irrational, transcribed from the standard
/// once. Folded with [`SRGB_FROM_XYZ_D65`] into the one XYZ(D50)→linear-sRGB
/// constant `C = S · B` built in [`build_camera_to_srgb_linear`].
const BRADFORD_D50_TO_D65: [[f64; 3]; 3] = [
    [0.9555766, -0.0230393, 0.0631636],
    [-0.0282895, 1.0099416, 0.0210077],
    [0.0122982, -0.0204830, 1.3299098],
];

/// Correlated colour temperature (kelvin) of each EXIF `LightSource` /
/// DNG `CalibrationIlluminant` code `SPEC-034` recognises (`DEC-034`). A
/// `CalibrationIlluminant` code not in this table is treated as **unknown** and
/// takes the single-illuminant fallback, rather than guessing a temperature.
/// Only the standard illuminants with a crisp, published CCT are listed; the
/// fuzzy daylight/fluorescent codes are deliberately omitted (their nominal CCTs
/// are ranges, not points).
///
/// Sources: EXIF 2.3 `LightSource` tag code assignments (also Adobe DNG
/// Specification §Chapter 5, `CalibrationIlluminant`); the CCTs are the CIE
/// standard-illuminant values — Illuminant A = 2856 K, B = 4874 K, C = 6774 K,
/// and the CIE D-series `Dxx` names the correlated temperature directly
/// (D50 = 5003 K, D55 = 5503 K, D65 = 6504 K, D75 = 7504 K, each the
/// International-Temperature-Scale-corrected value `≈ xx00 × 1.4388/1.4380`).
/// Code 1 (Daylight) takes the nominal 5500 K; codes 3 (Tungsten) and 17
/// (Standard light A) are incandescent ≈ Illuminant A = 2856 K; code 24
/// (ISO studio tungsten) is the ISO 3200 K studio standard.
const ILLUMINANT_CCT: &[(u32, f64)] = &[
    (1, 5500.0),  // Daylight (EXIF nominal)
    (3, 2856.0),  // Tungsten (incandescent) ≈ CIE Illuminant A
    (17, 2856.0), // Standard light A (CIE Illuminant A)
    (18, 4874.0), // Standard light B (CIE Illuminant B)
    (19, 6774.0), // Standard light C (CIE Illuminant C)
    (20, 5503.0), // D55 (CIE D55)
    (21, 6504.0), // D65 (CIE D65)
    (22, 7504.0), // D75 (CIE D75)
    (23, 5003.0), // D50 (CIE D50)
    (24, 3200.0), // ISO studio tungsten
];

/// McCamy's 1992 cubic CCT-from-chromaticity: `n = (x − x0) / (y0 − y)`;
/// `T = c3·n³ + c2·n² + c1·n + c0`. A **polynomial** (`n³ = n·n·n`, no `powf`),
/// so [`mccamy_cct`] stays `+ − × ÷` only and cross-platform (`DEC-033`/`DEC-034`).
/// The epicentre `(0.3320, 0.1858)` and the four coefficients are the published
/// constants of McCamy, *Color Research & Application* 17(2), 1992 (a class-2
/// paper; see `docs/provenance-ledger.md`).
const MCCAMY_EPICENTRE_X: f64 = 0.3320;
const MCCAMY_EPICENTRE_Y: f64 = 0.1858;
const MCCAMY_C3: f64 = 449.0;
const MCCAMY_C2: f64 = 3525.0;
const MCCAMY_C1: f64 = 6823.3;
const MCCAMY_C0: f64 = 5520.33;

/// Transform interleaved **camera-space linear RGB** (`width·height·3` `u16`
/// samples) into interleaved **linear-sRGB** `u16`, by white balance + colour
/// matrix (`SPEC-033`). The 3×3 matrix `M` is built once from `sensor`'s colour
/// metadata (`build_camera_to_srgb_linear`) and applied per pixel; the sRGB
/// OETF is **not** applied (this is linear-sRGB, which [`crate::tone`] encodes).
///
/// Both buffers are caller-owned and this function allocates nothing
/// (`DEC-016`). The apply is scale-free (`65535 ≡ 1.0`, `DEC-018`): each output
/// channel is `Σ_j M[i][j]·cam_j`, clamped to `[0, 65535]` before the
/// round-half-up quantize.
///
/// # Errors
///
/// - Whatever [`crate::opcode::check_required_processing`] returns for
///   [`crate::opcode::DevelopPath::ColourTransform`], checked first: a
///   malformed colour calibration tag ([`Error::MalformedTag`], `DEC-078`), or
///   a mandatory opcode in any list other than an `OpcodeList2` `GainMap`
///   (`SPEC-059`; this
///   primitive takes camera RGB already past stage 2, so a composer applies
///   the maps first with [`crate::develop::apply_gain_maps`])
///   ([`Error::UnsupportedRequiredOpcode`] /
///   [`Error::UnsupportedMandatoryOpcode`]) or a present-but-unreadable list
///   ([`Error::UnreadableOpcodeList`]) refuses (`SPEC-056`, `DEC-053`).
/// - [`Error::ColorSourceWrongLength`] if `camera_rgb.len() != width·height·3`.
/// - [`Error::RgbBufferWrongLength`] if `dst.len() != width·height·3`.
/// - [`Error::MissingColorCalibration`] if `sensor` carries no usable
///   `ForwardMatrix1`/`ColorMatrix1`, no `AsShotNeutral`, a zero-denominator
///   required rational, a non-invertible `ColorMatrix`, or an applied
///   `CameraCalibration` / `AnalogBalance` that is ill-shaped, singular, or
///   gives a non-positive reference neutral (`DEC-076` §3).
///
/// Never panics: lengths are checked before any write, every matrix entry is a
/// guarded division, and the quantize clamps before rounding.
pub fn to_srgb_linear_into(
    sensor: &Sensor,
    camera_rgb: &[u16],
    dst: &mut [u16],
) -> Result<(), Error> {
    // Camera-referred pixels on the colour path, which applies only
    // `OpcodeList2`'s `GainMap`s (`SPEC-059`): refuse first, as every colour
    // develop does (`SPEC-056`, `DEC-053`). This primitive reads only the
    // colour tags, so it asks as the transform (`DEC-078` §2).
    crate::opcode::check_required_processing(sensor, crate::opcode::DevelopPath::ColourTransform)?;
    let rgb_len = interleaved_rgb_len(sensor)?;
    let expected = usize::try_from(rgb_len).unwrap_or(usize::MAX);
    if camera_rgb.len() != expected {
        return Err(Error::ColorSourceWrongLength {
            expected: rgb_len,
            actual: camera_rgb.len(),
        });
    }
    if dst.len() != expected {
        return Err(Error::RgbBufferWrongLength {
            expected: rgb_len,
            actual: dst.len(),
        });
    }

    let matrix = build_camera_to_srgb_linear(sensor)?;
    apply_matrix_into(&matrix, camera_rgb, dst);
    Ok(())
}

/// Develop a raw **Bayer mosaic** (`width·height` `u16` samples) all the way to
/// interleaved **linear-sRGB** `u16`, cropped and oriented to the same geometry
/// as [`crate::develop::develop_into`] (`out_w·out_h·3`, where `(out_w, out_h)`
/// is [`crate::develop::output_dimensions`]`(sensor)`): per-channel
/// level-normalize → demosaic → colour matrix, fused into two memory-lean passes
/// (`SPEC-033`; the `SPEC-049` fuse, `DEC-042`; the `SPEC-050` crop, `DEC-043`).
///
/// **Geometry (`SPEC-050`, `DEC-043`).** The output is `ActiveArea` →
/// `DefaultCrop` (relative to the ActiveArea, `DEC-019`) → `Orientation`, the
/// masked border outside the `ActiveArea` and the margin outside the
/// `DefaultCrop` dropped, dimensions swapped for a 90° orientation (5-8) —
/// exactly the mono path's frame, so size `dst` from the public
/// [`crate::develop::output_dimensions`] as `develop_into`'s callers do. The
/// crop happens **at the sink**: the fused kernel still develops every plane
/// pixel with the same neighbours (so a kept pixel's colour is byte-identical to
/// the whole-plane develop at its source — the crop moves the frame, not the
/// colours, and the `SPEC-047` ActiveArea-origin phase still holds), and each
/// pixel is scattered straight into its output slot or dropped. No intermediate
/// RGB buffer exists. (Before `SPEC-050` the output was the whole
/// `width·height·3` plane, border included — a contract change, `DEVELOP_VERSION`
/// 4.) **Opcodes:** every `OpcodeList2` `GainMap`, optional or mandatory, at
/// stage 2 inside the normaliser, in `ActiveArea` coordinates (`SPEC-059`,
/// `DEC-069`); `OpcodeList1`'s first `FixBadPixelsConstant` (below); and a
/// **mandatory** first `WarpRectilinear` in `OpcodeList3` (below). Per
/// `SPEC-054` / `DEC-049`, a file whose opcode lists carry any other
/// **mandatory** opcode is refused with a typed error before anything is
/// allocated; optional opcodes are skipped, as the DNG spec permits, an
/// optional first `WarpRectilinear` included.
///
/// **A mandatory first `WarpRectilinear`** (`SPEC-100`, `DEC-088` item 2) is
/// applied in DNG's stage order, on the camera triple before the colour
/// matrix: when it has three sets and red's or blue's differs from green's,
/// red and blue are first resampled to green's geometry
/// ([`srgb_linear_plane_into`]'s chromatic-aberration step), and then one warp
/// `W` (green's set, [`crate::opcode::sensor_geometry_warp`]'s `consumer()`;
/// the one set for `N = 1`) is applied to each camera plane over the
/// `ActiveArea` exactly as [`crate::warp::apply_warp_into`] applies it, then
/// the matrix, the `DefaultCrop` and the orientation. So the output equals the
/// crop and orientation of `to_srgb_linear_into(warp_planes(ca(demosaic_into(
/// n))))`. It takes no options: `warp_alpha` is 1 and the framing is the
/// `DefaultCrop`. That path holds no `ActiveArea`-sized camera buffer and no
/// green plane (`SPEC-109`, `DEC-093`): it bands the crop rows, and each band
/// streams the camera rows its gather reads through a ring of its own and a
/// four-row green ring, so this entry runs one band and its threaded forms
/// several, every orientation included, with the same bytes.
///
/// The per-channel level-normalize happens on the **mosaic, before demosaic**:
/// black-subtract is per CFA colour and does not commute with interpolation, so
/// each photosite is normalized by the `black_levels`/`white_levels` entry for
/// its 2×2 position (scalar `black_level`/`white_level` fallback, then
/// `0`/`2^bits-1`), clamped per `DEC-018`. Rather than materialise a normalized
/// mosaic and a `camera_rgb` intermediate, the fused path (`DEC-042`) sweeps one
/// output row at a time: it level-normalises each sample **once** into a small
/// rolling cache of recent rows, writes the finalised green into a four-row
/// green ring (`SPEC-111`, `DEC-094`), then interpolates red/blue, assembles the
/// camera-RGB triple in registers, and applies the colour matrix
/// (`build_camera_to_srgb_linear`) straight into `dst`. The `u16` output is
/// **byte-identical** to the pre-fuse `normalize → demosaic_into → matrix`
/// composition (the colour goldens and `tests/color_oracle.rs`'s byte-equivalence
/// test are the gate).
///
/// The public `src`/`dst` are caller-owned (`DEC-016`); there is no
/// `width·height` scratch (the green plane, `~47 MB` at 23 MP, went with
/// `SPEC-111`, `DEC-094`; with a mandatory warp, the bands' rings, `SPEC-109`):
/// the rolling normalised-row cache and the four-row green ring are a few rows,
/// negligible.
///
/// `OpcodeList1`'s first `FixBadPixelsConstant`, whatever its flags, is applied
/// on the raw mosaic as each sample is read, before the levels (`SPEC-098`,
/// `DEC-086`): a photosite equal to its `Constant` inside the `ActiveArea` takes
/// the mean, rounded half up, of its four nearest photosites of the same
/// `CFAPattern` colour (green from its diagonals, red and blue from two away on
/// the axes) whose own raw value is not `Constant`, or keeps its value when
/// none is. `BayerPhase` is not used. It allocates nothing.
///
/// # Errors
///
/// - [`Error::UnsupportedRequiredOpcode`] (checked first, `SPEC-054`) if any
///   opcode list carries a mandatory recognized opcode other than
///   `OpcodeList1`'s first `FixBadPixelsConstant` and the `OpcodeList2`
///   `GainMap`s and `OpcodeList3`'s first `WarpRectilinear` — the opcodes
///   this path applies (`SPEC-059`, `SPEC-098`, `SPEC-100`), so a second
///   mandatory `WarpRectilinear` is `{ list: 3, id: 1 }` —
///   or [`Error::UnsupportedMandatoryOpcode`] for a mandatory
///   unrecognized one; [`Error::Truncated`] for a broken opcode list.
/// - [`Error::ColorSourceWrongLength`] if `src.len() != width·height`.
/// - [`Error::InvalidActiveArea`] / [`Error::InvalidDefaultCrop`] /
///   [`Error::UnsupportedOrientation`] for a geometry
///   [`crate::develop::develop_into`] would also reject.
/// - [`Error::RgbBufferWrongLength`] if `dst.len() != out_w·out_h·3`.
/// - [`Error::InvalidBlackLevelPattern`] if `BlackLevel` has a count other than
///   `BlackLevelRepeatDim`'s rows × columns (`DEC-068` §2), before any write.
/// - [`Error::InvalidLevels`] if the colour white `W` (the first `WhiteLevel`
///   value) is at or below `B`, the maximum black the pattern applies
///   (`DEC-070` §3), reporting `B` and `W`, before any write.
/// - [`Error::MalformedOpcodeParams`] `{ id: 9, .. }` or [`Error::TooManyGainMaps`]
///   for `OpcodeList2`'s `GainMap`s (`SPEC-059`, `DEC-069` §3), before any write.
/// - [`Error::MalformedOpcodeParams`] `{ id: 4, .. }` for a malformed first
///   **mandatory** `FixBadPixelsConstant` in `OpcodeList1` (`DEC-086` item 7),
///   before any write; an optional one whose block cannot be read is skipped
///   (`SPEC-126`, `DEC-104`).
/// - [`Error::NotAColorFilterArray`] / [`Error::UnsupportedCfaPattern`] /
///   [`Error::UnsupportedCfaLayout`] / [`Error::UnsupportedCfaPlaneColor`] for a
///   non-CFA plane or an unsupported mosaic, or [`Error::MissingColorCalibration`]
///   if the colour matrix cannot be built, an unusable applied
///   `CameraCalibration` / `AnalogBalance` included (`DEC-076` §3) — in that
///   order (CFA before matrix).
/// - With a mandatory first `WarpRectilinear`, between the CFA and the
///   matrix (`DEC-088` item 5): [`Error::MalformedOpcodeParams`]
///   `{ id: 1, .. }` for an `N` other than 1 or 3; when red's or blue's set
///   differs from green's, [`Error::UnsupportedWarpTangentialTerms`] for the
///   first set with a non-zero tangential term, then
///   [`Error::UnsupportedWarpFold`]; then
///   [`Error::UnsupportedWarpTangentialTerms`] for `W`'s own. Nothing is
///   written unless every check passes.
///
/// Never panics.
pub fn develop_color_into(sensor: &Sensor, src: &[u16], dst: &mut [u16]) -> Result<(), Error> {
    develop_color_into_with_threads(sensor, src, dst, 1).map(|_| ())
}

/// [`develop_color_into`]'s body with a thread count for the warped body
/// (`SPEC-108`, `DEC-092`), so the threaded entry runs the very same checks in
/// the very same order on the calling thread. `threads` reaches only
/// [`develop_color_warped`]; the unwarped body ignores it. Returns the warped
/// body's report ([`WarpedBands`], `SPEC-109` AC1), `None` on any other path.
fn develop_color_into_with_threads(
    sensor: &Sensor,
    src: &[u16],
    dst: &mut [u16],
    threads: usize,
) -> Result<Option<WarpedBands>, Error> {
    check_colour_required_processing(sensor)?;
    let output = check_color_buffers(sensor, src.len(), dst.len())?;
    // The black pattern and the `GainMap`s resolve before any allocation or
    // write (`DEC-068` §2, `DEC-069` §3), and the match on their shapes runs
    // once, here, not per pixel.
    let levels = resolve_colour_levels(sensor)?;
    let gains = resolve_colour_gain_maps(sensor)?;
    let fix = resolve_colour_bad_pixels(sensor)?;
    // A mandatory first `WarpRectilinear` (`SPEC-100`, `DEC-088` item 2): its
    // checks after the CFA and before the calibration, then the warped body.
    // Without one the body is the one it was.
    if let Some(warp) = resolve_colour_warp(sensor)? {
        let coefficients = build_camera_to_srgb_linear(sensor)?;
        return with_normalizer!(sensor, src, levels, gains, fix, |normalize| {
            develop_color_warped(
                sensor,
                &normalize,
                &warp,
                &coefficients,
                dst,
                store_u16,
                threads,
            )
        });
    }
    with_normalizer!(sensor, src, levels, gains, fix, |normalize| {
        develop_color_with(
            sensor,
            output,
            &normalize,
            dst,
            || build_camera_to_srgb_linear(sensor),
            store_u16,
        )
    })
    .map(|()| None)
}

/// Develop a raw **Bayer mosaic** (`width·height` `u16` samples) to interleaved
/// **scene-linear sRGB** `f32` at [`develop_color_into`]'s cropped, oriented
/// geometry (`out_w·out_h·3`, [`crate::develop::output_dimensions`]; `SPEC-050`),
/// sharing [`develop_color_into`]'s fused pipeline but writing `f32` directly so a float consumer (the Python
/// bindings, ML dataloaders) never holds the `u16` result and its `f32` copy at
/// once (`SPEC-049`, `DEC-042`).
///
/// The value written is **exactly** `to_linear_f32_into(develop_color_into(..))`:
/// each channel is quantised to `u16` first — the identical clamp-and-round
/// `quantize` (`DEC-018`) the integer path uses — and then divided by
/// `65535.0`, matching [`crate::tone::to_linear_f32_into`] to the bit. The raw
/// `f64` matrix result is **not** divided directly; that would skip the
/// clamp-and-round and differ. As in [`crate::tone::to_linear_f32_into`] this is
/// scene-linear, not display-encoded (the sRGB OETF is [`crate::tone`]'s).
///
/// The crop + orient scatter is a pure rearrangement with no arithmetic, so it
/// commutes with the quantise-then-divide: each kept pixel is quantised, then
/// divided, then written to its output slot.
///
/// The only internal scratch is a few rows: the row cache and the four-row
/// green ring (`SPEC-111`, `DEC-094`; with a mandatory warp, the bands'
/// camera-row and green rings, `SPEC-109`); `src`/`dst` are caller-owned
/// (`DEC-016`).
///
/// # Errors
///
/// - [`Error::UnsupportedRequiredOpcode`] / [`Error::UnsupportedMandatoryOpcode`]
///   / [`Error::Truncated`] first, exactly as [`develop_color_into`] (`SPEC-054`).
/// - [`Error::ColorSourceWrongLength`] if `src.len() != width·height`.
/// - [`Error::InvalidActiveArea`] / [`Error::InvalidDefaultCrop`] /
///   [`Error::UnsupportedOrientation`] for a geometry
///   [`crate::develop::develop_into`] would also reject.
/// - [`Error::RgbBufferWrongLength`] if `dst.len() != out_w·out_h·3`.
/// - [`Error::InvalidBlackLevelPattern`] if `BlackLevel` has a count other than
///   `BlackLevelRepeatDim`'s rows × columns (`DEC-068` §2), before any write.
/// - [`Error::InvalidLevels`] if the colour white `W` (the first `WhiteLevel`
///   value) is at or below `B`, the maximum black the pattern applies
///   (`DEC-070` §3), reporting `B` and `W`, before any write.
/// - [`Error::MalformedOpcodeParams`] `{ id: 9, .. }` or [`Error::TooManyGainMaps`]
///   for `OpcodeList2`'s `GainMap`s (`SPEC-059`, `DEC-069` §3), before any write.
/// - [`Error::MalformedOpcodeParams`] `{ id: 4, .. }` for a malformed first
///   **mandatory** `FixBadPixelsConstant` in `OpcodeList1` (`DEC-086` item 7),
///   before any write; an optional one whose block cannot be read is skipped
///   (`SPEC-126`, `DEC-104`).
/// - [`Error::NotAColorFilterArray`] / [`Error::UnsupportedCfaPattern`] /
///   [`Error::UnsupportedCfaLayout`] / [`Error::UnsupportedCfaPlaneColor`] /
///   [`Error::MissingColorCalibration`] (an unusable applied `CameraCalibration`
///   / `AnalogBalance` included, `DEC-076` §3), in that order (CFA before matrix),
///   with [`develop_color_into`]'s per-plane warp refusals between the two.
///
/// A mandatory first `WarpRectilinear` is applied exactly as by
/// [`develop_color_into`] (`SPEC-100`, `DEC-088` item 2), so the output stays
/// exactly its `to_linear_f32_into`.
///
/// Never panics.
pub fn develop_color_f32_into(sensor: &Sensor, src: &[u16], dst: &mut [f32]) -> Result<(), Error> {
    develop_color_f32_into_with_threads(sensor, src, dst, 1).map(|_| ())
}

/// [`develop_color_f32_into`]'s body with a thread count for the warped body,
/// as [`develop_color_into_with_threads`] (`SPEC-108`, `DEC-092`).
fn develop_color_f32_into_with_threads(
    sensor: &Sensor,
    src: &[u16],
    dst: &mut [f32],
    threads: usize,
) -> Result<Option<WarpedBands>, Error> {
    check_colour_required_processing(sensor)?;
    let output = check_color_buffers(sensor, src.len(), dst.len())?;
    // As in `develop_color_into`: resolve the black pattern and the
    // `GainMap`s once, before any write (`DEC-068` §2, `DEC-069` §3).
    let levels = resolve_colour_levels(sensor)?;
    let gains = resolve_colour_gain_maps(sensor)?;
    let fix = resolve_colour_bad_pixels(sensor)?;
    // As in `develop_color_into` (`SPEC-100`, `DEC-088` item 2).
    if let Some(warp) = resolve_colour_warp(sensor)? {
        let coefficients = build_camera_to_srgb_linear(sensor)?;
        return with_normalizer!(sensor, src, levels, gains, fix, |normalize| {
            develop_color_warped(
                sensor,
                &normalize,
                &warp,
                &coefficients,
                dst,
                store_f32_quantised,
                threads,
            )
        });
    }
    with_normalizer!(sensor, src, levels, gains, fix, |normalize| {
        develop_color_with(
            sensor,
            output,
            &normalize,
            dst,
            || build_camera_to_srgb_linear(sensor),
            store_f32_quantised,
        )
    })
    .map(|()| None)
}

/// The colour develop's body for one resolved normalizer, shared by every
/// single-thread colour entry (`SPEC-049`'s fuse, `DEC-042`): the one fused
/// traversal (its green on the four-row ring, `SPEC-111`, `DEC-094`), and a sink that maps each developed
/// plane pixel to its `dst` sample group of `C` samples (`slots`: the `SPEC-050`
/// crop/orient scatter, or the `SPEC-091` identity) and writes it with `store`
/// (each entry's own arithmetic on the camera triple; `C` is 3 for an RGB
/// entry and 1 for the `SPEC-092` mono mix). `build` makes what `store` reads
/// (the colour matrix, or the mixer's fixed-point row) inside the traversal's
/// `setup`, after its CFA check, so the error order is the fused path's and
/// nothing is written unless it succeeds.
fn develop_color_with<T, P, K, B, S, N, const C: usize>(
    sensor: &Sensor,
    slots: P,
    normalize: &N,
    dst: &mut [T],
    build: B,
    store: S,
) -> Result<(), Error>
where
    P: PixelSlot,
    B: FnOnce() -> Result<K, Error>,
    S: Fn(&mut [T; C], &K, [u16; 3]),
    N: Fn(u32, u32) -> u16,
{
    // No `width·height` scratch: the traversal's only work is its row cache
    // and the four-row green ring (`SPEC-111`, `DEC-094` item 1).
    let (dst_groups, _remainder) = dst.as_chunks_mut::<C>();

    develop_color_fused(sensor, normalize, || {
        let coefficients = build()?;
        let mut slots = slots;
        Ok(move |pixel: usize, r: u16, g: u16, b: u16| {
            // Crop + orient at the sink (`DEC-043`): a pixel outside the
            // DefaultCrop rectangle (the masked border included) is dropped
            // before the matrix is even applied. The identity keeps every pixel.
            let Some(slot) = slots.slot_of(pixel) else {
                return;
            };
            if let Some(out) = dst_groups.get_mut(slot) {
                store(out, &coefficients, [r, g, b]);
            }
        })
    })
}

/// The `u16` colour pixel (`develop_color_into`, `DEC-018`): each channel is
/// `Σ_j M[i][j]·cam_j` in `f64`, in this order, clamped and rounded half up by
/// [`quantize`]. Every `u16` colour entry writes exactly this.
fn store_u16(out: &mut [u16; 3], m: &[[f64; 3]; 3], rgb: [u16; 3]) {
    let [[m00, m01, m02], [m10, m11, m12], [m20, m21, m22]] = *m;
    let [r, g, b] = rgb;
    let rf = f64::from(r);
    let gf = f64::from(g);
    let bf = f64::from(b);
    *out = [
        quantize(m00 * rf + m01 * gf + m02 * bf),
        quantize(m10 * rf + m11 * gf + m12 * bf),
        quantize(m20 * rf + m21 * gf + m22 * bf),
    ];
}

/// The cropped `f32` colour pixel (`develop_color_f32_into`): the [`store_u16`]
/// value, quantised first, then divided by `65535.0` — the bit-exact definition
/// of `to_linear_f32_into(quantize(..))`.
fn store_f32_quantised(out: &mut [f32; 3], m: &[[f64; 3]; 3], rgb: [u16; 3]) {
    let mut quantised = [0u16; 3];
    store_u16(&mut quantised, m, rgb);
    *out = quantised.map(|v| f32::from(v) / 65535.0);
}

/// The sensor-geometry `f32` pixel (`SPEC-091`, `DEC-079`): the same `f64` sum
/// as [`store_u16`], in the same order, divided by `65535.0` and cast to `f32`
/// once, **unclamped and unquantised**. `1.0` is white; a negative channel is an
/// out-of-gamut colour and one above `1.0` a white-balance over, both of which
/// [`quantize`] would pin. Basic `f64` operations only (no `mul_add`), and the
/// one cast is IEEE round-to-nearest-even, so the value is the same on every
/// conforming platform (`DEC-033`; measured by `tests/determinism.rs`).
fn store_f32_unclamped(out: &mut [f32; 3], m: &[[f64; 3]; 3], rgb: [u16; 3]) {
    let [[m00, m01, m02], [m10, m11, m12], [m20, m21, m22]] = *m;
    let [r, g, b] = rgb;
    let rf = f64::from(r);
    let gf = f64::from(g);
    let bf = f64::from(b);
    *out = [
        ((m00 * rf + m01 * gf + m02 * bf) / 65535.0) as f32,
        ((m10 * rf + m11 * gf + m12 * bf) / 65535.0) as f32,
        ((m20 * rf + m21 * gf + m22 * bf) / 65535.0) as f32,
    ];
}

/// Where the fused traversal's plane pixel `pixel = y·width + x` lands in a
/// colour entry's `dst` (as a sample-group index: an RGB triple, or one mono
/// sample), or `None` to drop it.
trait PixelSlot {
    fn slot_of(&mut self, pixel: usize) -> Option<usize>;
}

/// The sensor-geometry sink (`SPEC-091`): plane pixel `p` is sample group `p`
/// (an RGB triple, or a `SPEC-092` mono sample), so every pixel of the
/// `width·height` plane is written, masked border included.
struct WholePlane;

impl PixelSlot for WholePlane {
    fn slot_of(&mut self, pixel: usize) -> Option<usize> {
        Some(pixel)
    }
}

/// The white-balanced **linear-sRGB plane at sensor geometry** (`SPEC-091`,
/// `DEC-079`), as `u16`: interleaved RGB at `width·height·3`, pixel `(x, y)` at
/// index `3·(y·width + x)`, **every** pixel of the plane written, the masked
/// border outside the `ActiveArea` included. No crop, no orientation, no warp.
///
/// **The plane is CA-corrected; the consumer applies
/// [`crate::opcode::sensor_geometry_warp`]`(..).consumer()`.** These entries ask
/// with [`crate::opcode::DevelopPath::SensorGeometry`] (`SPEC-098`, `DEC-086`
/// item 5, amended by `SPEC-099`, `DEC-087`): the first `WarpRectilinear` in
/// `OpcodeList3`, mandatory or not, is accepted and its lens-distortion warp is
/// left to the consumer, which warps on its GPU. When it has three coefficient
/// sets and red's or blue's differs from green's, red and blue are first
/// resampled to green's geometry on the demosaiced camera triple, before the
/// matrix (lateral chromatic aberration, `DEC-087` item 3: the ratio of each
/// plane's radial scale to green's, from a 4096-interval table, bilinear inside
/// the `ActiveArea`, held at the rim beyond green's image); only green's set is
/// then left, and that is what `consumer()` names. With `N = 1`, identical sets
/// or no warp, the plane is exactly the unwarped one. On a colour file
/// [`crate::opcode::parse_warp_rectilinear`] returns `K1`, red's set: use
/// `consumer()` instead.
///
/// The pipeline is [`develop_color_into`]'s, the same fused traversal:
/// `OpcodeList1`'s first `FixBadPixelsConstant` on the raw mosaic (`DEC-086`),
/// levels, `OpcodeList2` `GainMap`s (`DEC-069`), Hamilton-Adams demosaic and the
/// camera-to-linear-sRGB matrix `M` (`DEC-033`). Only the sink differs: the
/// identity instead of the crop. So each pixel is exactly the value
/// [`develop_color_into`] writes for it when it lies in the crop rectangle, and
/// the value the traversal computes (and drops) there when it does not. Like
/// that pixel it is clamped to `[0, 65535]` and rounded half up (`DEC-018`): an
/// out-of-gamut colour pins to `0` and a white-balance over to `65535`. For the
/// unclamped values see [`srgb_linear_plane_f32_into`].
///
/// `src` is the unpacked raw mosaic (`width·height`); both buffers are
/// caller-owned (`DEC-016`), and the internal scratch is a few rows: the row
/// cache and the four-row green ring (`SPEC-111`, `DEC-094`; plus, when red
/// and blue are resampled, a ring of `2H + 2`
/// camera-RGB rows, `H` the step's halo: three rows on the held Leica files).
/// For a plane too large to hold at once, develop it in row strips with
/// [`srgb_linear_plane_rows_into`].
///
/// # Errors
///
/// [`develop_color_into`]'s, in its order, except that `dst` is sized to the
/// plane and required processing asks with
/// [`crate::opcode::DevelopPath::SensorGeometry`] (so the first
/// `WarpRectilinear` is accepted): required processing and malformed tags,
/// [`Error::ColorSourceWrongLength`], the geometry
/// ([`Error::InvalidActiveArea`] / [`Error::InvalidDefaultCrop`] /
/// [`Error::UnsupportedOrientation`]: the plane exists exactly when the
/// developed image does), [`Error::RgbBufferWrongLength`] if
/// `dst.len() != width·height·3`, then the levels, the `GainMap`s,
/// `OpcodeList1`'s `FixBadPixelsConstant` ([`Error::MalformedOpcodeParams`]
/// `{ id: 4, .. }` for a mandatory one; an optional one whose block cannot be
/// read is skipped, `SPEC-126`), the CFA, the per-plane warp (`DEC-087` item 5:
/// [`Error::MalformedOpcodeParams`] `{ id: 1, .. }` for a mandatory warp with an
/// `N` other than 1 or 3, an optional one being skipped; when red's or blue's set differs from green's,
/// [`Error::UnsupportedWarpTangentialTerms`] for the first set with a non-zero
/// tangential term, then [`Error::UnsupportedWarpFold`]) and the colour
/// calibration. Nothing is written unless every check passes.
///
/// Never panics.
pub fn srgb_linear_plane_into(sensor: &Sensor, src: &[u16], dst: &mut [u16]) -> Result<(), Error> {
    srgb_linear_plane(
        sensor,
        src,
        dst,
        PlaneSamples::Rgb,
        matrix_of(sensor),
        store_u16,
    )
}

/// The white-balanced linear-sRGB plane at sensor geometry (`SPEC-091`,
/// `DEC-079`) as **unclamped** `f32`: the layout, pipeline and refusals of
/// [`srgb_linear_plane_into`], but each channel is the matrix's `f64` sum divided
/// by `65535.0` and cast once, `((m_i0·r + m_i1·g + m_i2·b) / 65535.0) as f32`,
/// with no clamp and no quantise. `1.0` is white; a negative value is an
/// out-of-gamut colour and a value above `1.0` a white-balance over (`DEC-079`
/// fact 2), so a mix computed from this plane is not corrupted by the `u16`
/// plane's clamp.
///
/// This is **not** [`develop_color_f32_into`]'s rule, which quantises to `u16`
/// first and so clamps. Where the `u16` plane does not clamp the two agree to
/// within half a code. The arithmetic is `f64` basic operations with committed
/// constants and one IEEE cast (`DEC-033`), and `tests/determinism.rs` pins the
/// plane's bits on x86_64 and aarch64.
///
/// The plane is CA-corrected (red and blue resampled to green's geometry) and
/// the consumer applies [`crate::opcode::sensor_geometry_warp`]`(..).consumer()`,
/// as for [`srgb_linear_plane_into`] (`SPEC-099`, `DEC-087`).
///
/// # Errors
///
/// Exactly [`srgb_linear_plane_into`]'s, in its order.
///
/// Never panics.
pub fn srgb_linear_plane_f32_into(
    sensor: &Sensor,
    src: &[u16],
    dst: &mut [f32],
) -> Result<(), Error> {
    srgb_linear_plane(
        sensor,
        src,
        dst,
        PlaneSamples::Rgb,
        matrix_of(sensor),
        store_f32_unclamped,
    )
}

/// [`srgb_linear_plane_into`] for rows `rows` of the plane only (`SPEC-091`): a
/// band, so a caller can develop a plane too large to hold at once in strips.
/// `rows` is in whole-plane rows (`0..height`, masked rows included); `dst` is
/// `(rows.end − rows.start)·width·3`, plane row `y` at index
/// `3·((y − rows.start)·width + x)`.
///
/// Every value equals the same pixel of [`srgb_linear_plane_into`] **bit for
/// bit**, so strips of any heights that tile `0..height` give exactly the whole
/// plane. The band develops its rows plus a three-row halo each side through
/// the same fused traversal (`SPEC-051`'s `develop_rows_banded`, `DEC-044`), so
/// its internal scratch is proportional to the band, not the plane; `src` is
/// still the whole mosaic. When red and blue are resampled (`SPEC-099`), it
/// develops `H` more rows each side (the step's halo, three on the held Leica
/// files), since a row's resample reads rows `y − H..=y + H`, and every value
/// is still the whole plane's.
///
/// The plane is CA-corrected (red and blue resampled to green's geometry) and
/// the consumer applies [`crate::opcode::sensor_geometry_warp`]`(..).consumer()`,
/// as for [`srgb_linear_plane_into`] (`SPEC-099`, `DEC-087`).
///
/// # Errors
///
/// [`srgb_linear_plane_into`]'s, in its order, with [`Error::InvalidRowRange`]
/// (an empty or reversed range, or `rows.end > height`) after the geometry and
/// before [`Error::RgbBufferWrongLength`], whose `expected` is the band's
/// `(rows.end − rows.start)·width·3`. Nothing is written unless every check
/// passes.
///
/// Never panics.
pub fn srgb_linear_plane_rows_into(
    sensor: &Sensor,
    src: &[u16],
    rows: core::ops::Range<u32>,
    dst: &mut [u16],
) -> Result<(), Error> {
    srgb_linear_plane_rows(
        sensor,
        src,
        rows,
        dst,
        PlaneSamples::Rgb,
        matrix_of(sensor),
        store_u16,
    )
}

/// [`srgb_linear_plane_f32_into`] for rows `rows` of the plane only
/// (`SPEC-091`): the band layout, halo and refusals of
/// [`srgb_linear_plane_rows_into`], every value bit-identical to the same pixel
/// of [`srgb_linear_plane_f32_into`] (unclamped).
///
/// The plane is CA-corrected (red and blue resampled to green's geometry) and
/// the consumer applies [`crate::opcode::sensor_geometry_warp`]`(..).consumer()`,
/// as for [`srgb_linear_plane_into`] (`SPEC-099`, `DEC-087`).
///
/// # Errors
///
/// Exactly [`srgb_linear_plane_rows_into`]'s, in its order.
///
/// Never panics.
pub fn srgb_linear_plane_rows_f32_into(
    sensor: &Sensor,
    src: &[u16],
    rows: core::ops::Range<u32>,
    dst: &mut [f32],
) -> Result<(), Error> {
    srgb_linear_plane_rows(
        sensor,
        src,
        rows,
        dst,
        PlaneSamples::Rgb,
        matrix_of(sensor),
        store_f32_unclamped,
    )
}

// ─────────────────────────────────────────────────────────────────────────────
// The mono mixer (`SPEC-092`, `DEC-079`, `DEC-083`)
// ─────────────────────────────────────────────────────────────────────────────

/// The mono mixer's fixed-point row has 24 fraction bits (`DEC-083` §3): each
/// entry is `q_i = ⌊v_i·2^24 + 0.5⌋` as `i32`, `v = wᵀ·M` the folded row
/// (`DEC-079`). [`mono_mix_row`] returns it; changing this changes every row,
/// and so bumps [`MONO_MIX_VERSION`].
pub const MONO_MIX_ROW_FRACTION_BITS: u32 = 24;

/// The last camera level at which the mono mixer's fade of negative weights
/// does nothing (`DEC-083` §4, `DEC-079`): `T = 57343 = 65535 − 2^13`, so
/// `τ = T/65535 ≈ 0.875`.
///
/// - **The compared value** is, at each pixel, `m`, the largest of its three
///   camera channels as the demosaic emits them: after the black level is
///   subtracted and the sample scaled by `WhiteLevel − BlackLevel` to
///   `[0, 65535]` (`DEC-070`), after `OpcodeList2` `GainMap`s (`DEC-069`), and
///   before white balance and the matrix. All three channels count,
///   interpolated ones included.
/// - **Against what:** the fade starts above `MONO_MIX_FADE_START = 57343` and
///   is complete at `65535`, white after levels; in between, the
///   negative-weight terms are scaled by `(65535 − m)/8192`
///   ([`MONO_MIX_FADE_WIDTH_BITS`]). At `m ≤ 57343` the pixel is the plain
///   fold; at `m = 65535` only the positive-weight terms remain.
/// - **How it relates to the raw photosite:** a pixel's own CFA channel is its
///   photosite's normalised value exactly (Hamilton-Adams keeps the native
///   sample); the other two are interpolated from its neighbours and clamped
///   to `[0, 65535]`. So wherever the photosite is at or above `WhiteLevel`,
///   its own channel is `65535` and the fade is complete there, unless an
///   `OpcodeList2` `GainMap` gain below 1 at that photosite pulls it back under
///   white. The fade can also be complete where the raw photosite is not
///   clipped: where a neighbour-interpolated channel reaches `65535`, or a gain
///   above 1 lifts a photosite to white. A clip overlay read from the raw CFA
///   plane is therefore a subset of the pixels where the fade is complete, and
///   equals it on files without `GainMap`s apart from interpolated neighbours.
///
/// A fixed part of the mixer, not a parameter; changing it bumps
/// [`MONO_MIX_VERSION`].
pub const MONO_MIX_FADE_START: u16 = 57343;

/// The fade of negative weights spans `2^13 = 8192` camera codes, from above
/// [`MONO_MIX_FADE_START`] to white (`DEC-083` §4). A power of two, so the
/// per-pixel step needs no division: the scale of the negative terms is
/// `u/8192` with `u = min(65535 − m, 8192)`.
pub const MONO_MIX_FADE_WIDTH_BITS: u32 = 13;

/// The mixed mono plane's black level: `0`, for every file. The plane is
/// already level-normalised (`DEC-018` full scale), so a consumer's single
/// normalise step is `v / 65535`. A constant rather than a return value
/// because it cannot vary; it is part of the documented contract, so changing
/// it is an API change and also bumps [`MONO_MIX_VERSION`].
///
/// ```
/// use irradiance::color::{MONO_MIX_BLACK, MONO_MIX_WHITE};
/// assert_eq!((MONO_MIX_BLACK, MONO_MIX_WHITE), (0, 65535));
/// ```
pub const MONO_MIX_BLACK: u16 = 0;

/// The mixed mono plane's white level: `65535`, for every file (`DEC-018`
/// full scale). See [`MONO_MIX_BLACK`]: a constant, part of the documented
/// contract; changing it is an API change and bumps [`MONO_MIX_VERSION`].
pub const MONO_MIX_WHITE: u16 = 65535;

/// The mono **mixer epoch** (`SPEC-092` Design §12, `DEC-083` §6): bumped by
/// any change to the mixer's own arithmetic that can change a row or a mixed
/// pixel for the same `Sensor`, `src` and weights — the weight rule, the fold
/// or its order, the scale or rounding of the row, the fade threshold or
/// width, the kernel's rounding or clamp, or the plane's levels
/// ([`MONO_MIX_BLACK`], [`MONO_MIX_WHITE`]). Like [`crate::DEVELOP_VERSION`] it
/// tracks output identity, independently of the crate's semver.
///
/// It is **not** bumped for a change upstream of the mixer (levels,
/// `GainMap`s, demosaic, the camera matrix): those bump
/// [`crate::DEVELOP_VERSION`]. A mix is fixed by the pair
/// (`DEVELOP_VERSION`, `MONO_MIX_VERSION`), and a caller that stores mixed
/// output or a [`mono_mix_row`] (onyx's recipe) records both.
///
/// The developed mix ([`crate::develop::DevelopOptions::mono_mix`],
/// `SPEC-093`, `DEC-084` item 8) is this mixer's output run through the mono
/// develop's geometry, so it is fixed by the same pair and the options: a
/// change to the mixer's arithmetic bumps this, and a change to where the mix
/// sits in the develop bumps [`crate::DEVELOP_VERSION`].
///
/// `"1"`: SPEC-092 (`DEC-083`), the first mixer.
pub const MONO_MIX_VERSION: &str = "1";

/// `2^24`, the row's scale ([`MONO_MIX_ROW_FRACTION_BITS`]), as `f64`.
const MIX_ROW_SCALE: f64 = 16_777_216.0;

/// The fade width `2^13` ([`MONO_MIX_FADE_WIDTH_BITS`]), as `i64`.
const MIX_FADE_WIDTH: i64 = 8192;

/// The kernel's final shift: the row's 24 fraction bits plus the fade's 13.
const MIX_SHIFT: u32 = 37;

/// Half of `2^37`, the kernel's round-half-up bias.
const MIX_HALF: i64 = 1 << 36;

/// The **fixed-point mixer row** for `weights` (`SPEC-092`, `DEC-083`): the
/// three `i32`s, 24 fraction bits ([`MONO_MIX_ROW_FRACTION_BITS`]), that
/// [`mono_mix_plane_into`] and [`mono_mix_plane_rows_into`] apply to each
/// pixel's camera triple. Entry `i` weighs camera channel `i` (R, G, B).
///
/// `weights` are linear-sRGB `[R, G, B]` (`DEC-079`): each a non-negative
/// [`Rational`] with a positive denominator, the three summing to exactly one
/// (checked exactly). Each is converted to `f64` by one division, folded into
/// the camera → linear-sRGB matrix `M` (the colour develop's own) as
/// `v_i = (w_R·M[0][i] + w_G·M[1][i]) + w_B·M[2][i]` with basic `f64`
/// operations in that order (`DEC-033`), and quantised as
/// `q_i = ⌊v_i·2^24 + 0.5⌋`. So the row is the same on every conforming
/// platform; a caller can store and compare it (with [`MONO_MIX_VERSION`] and
/// [`crate::DEVELOP_VERSION`]).
///
/// No buffer, geometry, opcode or CFA check runs: the row exists whenever the
/// colour calibration does.
///
/// # Errors
///
/// - [`Error::InvalidMixWeights`] for an ill-formed weight or a sum other than
///   one.
/// - [`Error::MissingColorCalibration`] if the colour matrix cannot be built.
/// - [`Error::MixRowOutOfRange`] if an entry does not fit the `i32` row.
///
/// Never panics.
pub fn mono_mix_row(sensor: &Sensor, weights: &[Rational; 3]) -> Result<[i32; 3], Error> {
    let w = mix_weights(weights)?;
    let matrix = build_camera_to_srgb_linear(sensor)?;
    mix_row_of(w, &matrix)
}

/// Mix a colour Bayer mosaic to a **monochrome `u16` plane at sensor
/// geometry** (`SPEC-092`, `DEC-079`, `DEC-083`): `dst` is `width·height`
/// samples, pixel `(x, y)` at `y·width + x`, **every** pixel written, the masked
/// border included. No crop, orientation or warp. The plane's black is
/// [`MONO_MIX_BLACK`] (`0`) and its white [`MONO_MIX_WHITE`] (`65535`) for
/// every file.
///
/// **The plane is CA-corrected; the consumer applies
/// [`crate::opcode::sensor_geometry_warp`]`(..).consumer()`**, as for
/// [`srgb_linear_plane_into`] ([`crate::opcode::DevelopPath::SensorGeometry`],
/// `SPEC-098`, `SPEC-099`): the mixer reads the corrected camera triple.
///
/// The pipeline is [`srgb_linear_plane_into`]'s fused traversal
/// (`OpcodeList1`'s first `FixBadPixelsConstant` on the raw mosaic, levels,
/// `OpcodeList2` `GainMap`s, Hamilton-Adams demosaic); at each pixel, its
/// camera triple `x` is mixed with the row `q` of [`mono_mix_row`] in exact
/// `i64` arithmetic: `P = Σ_{q_i ≥ 0} q_i·x_i`, `N = Σ_{q_i < 0} q_i·x_i`,
/// `u = min(65535 − max(x), 8192)` and
/// `F = clamp(⌊(P·8192 + N·u + 2^36) / 2^37⌋, 0, 65535)`. Below
/// [`MONO_MIX_FADE_START`] that is the plain folded mix rounded half up; above
/// it the negative-weight terms fade out, so highlights stay monotone through
/// clipping (the fade of negative weights). A row with no negative entry is
/// the plain fold at every pixel, bit for bit.
///
/// `src` is the unpacked raw mosaic (`width·height`); both buffers are
/// caller-owned (`DEC-016`), and the internal scratch is a few rows: the row
/// cache and the four-row green ring (`SPEC-111`, `DEC-094`). For row strips
/// use [`mono_mix_plane_rows_into`].
///
/// # Errors
///
/// [`Error::InvalidMixWeights`] first (the argument alone decides it); then
/// [`srgb_linear_plane_into`]'s, in its order, with
/// [`Error::MonoBufferWrongLength`] (`dst.len() != width·height`) in place of
/// [`Error::RgbBufferWrongLength`]; then [`Error::MixRowOutOfRange`] last.
/// Nothing is written unless every check passes.
///
/// Never panics.
pub fn mono_mix_plane_into(
    sensor: &Sensor,
    src: &[u16],
    weights: &[Rational; 3],
    dst: &mut [u16],
) -> Result<(), Error> {
    let w = mix_weights(weights)?;
    srgb_linear_plane(
        sensor,
        src,
        dst,
        PlaneSamples::Mono,
        mix_row_build(sensor, w),
        store_mono,
    )
}

/// [`mono_mix_plane_into`] for rows `rows` of the plane only (`SPEC-092`): a
/// band, for a plane too large to hold at once. `rows` is in whole-plane rows
/// (`0..height`, masked rows included); `dst` is `(rows.end − rows.start)·width`,
/// plane row `y` at index `(y − rows.start)·width + x`.
///
/// Every value equals the same pixel of [`mono_mix_plane_into`] **bit for
/// bit**: the band develops its rows plus a three-row halo through the same
/// fused traversal (`develop_rows_banded`, `DEC-044`), and `H` more rows each
/// side when red and blue are resampled (`SPEC-099`), and mixes each pixel with
/// the same kernel and row.
///
/// The plane is CA-corrected (red and blue resampled to green's geometry) and
/// the consumer applies [`crate::opcode::sensor_geometry_warp`]`(..).consumer()`,
/// as for [`srgb_linear_plane_into`] (`SPEC-099`, `DEC-087`).
///
/// # Errors
///
/// [`mono_mix_plane_into`]'s, in its order, with [`Error::InvalidRowRange`]
/// (an empty or reversed range, or `rows.end > height`) after the geometry and
/// before [`Error::MonoBufferWrongLength`], whose `expected` is the band's
/// `(rows.end − rows.start)·width`. Nothing is written unless every check
/// passes.
///
/// Never panics.
pub fn mono_mix_plane_rows_into(
    sensor: &Sensor,
    src: &[u16],
    weights: &[Rational; 3],
    rows: core::ops::Range<u32>,
    dst: &mut [u16],
) -> Result<(), Error> {
    let w = mix_weights(weights)?;
    srgb_linear_plane_rows(
        sensor,
        src,
        rows,
        dst,
        PlaneSamples::Mono,
        mix_row_build(sensor, w),
        store_mono,
    )
}

/// A **filter preset** (`SPEC-123`, `DEC-103`): a named, frozen set of mixer
/// weights for [`mono_mix_row`], [`mono_mix_plane_into`],
/// [`mono_mix_plane_rows_into`] and [`crate::develop::DevelopOptions::mono_mix`].
///
/// **Each preset is an approximation, not a real filter's response.** Three
/// weights on the linear-sRGB primaries cannot reproduce a glass filter's
/// spectral cut, and a DNG carries no spectral sensitivity. The names are
/// generic looks in the spirit of the black-and-white filters a photographer
/// knows; the nominal wavelengths below are the inputs of `DEC-103`'s rule,
/// not a claim about any product.
///
/// **The rule** (`DEC-103`): each primary's weight is its ITU-R BT.709
/// luminance weight (`[0.2126, 0.7152, 0.0722]` on the IEC 61966-2-1 linear-sRGB
/// primaries) times the fraction of that primary's nominal band an ideal
/// filter passes, renormalised so the three sum to exactly one. The bands are
/// blue 400 to 500 nm, green 500 to 600 nm and red 600 to 700 nm.
///
/// | Preset | Ideal filter (nominal) | Passes R, G, B | Weights `[R, G, B]` |
/// |---|---|---|---|
/// | [`Yellow`](Self::Yellow) | long-pass, cut-on 495 nm | 1, 1, 1/20 | `21260/93141, 71520/93141, 361/93141` |
/// | [`Green`](Self::Green) | band-pass 480 to 580 nm (centre 530) | 0, 4/5, 1/5 | `0/14665, 14304/14665, 361/14665` |
/// | [`Orange`](Self::Orange) | long-pass, cut-on 550 nm | 1, 1/2, 0 | `1063/2851, 1788/2851, 0/2851` |
/// | [`Red`](Self::Red) | long-pass, cut-on 590 nm | 1, 1/10, 0 | `5315/7103, 1788/7103, 0/7103` |
/// | [`Ortho`](Self::Ortho) | band-pass 420 to 520 nm (centre 470) | 0, 1/5, 4/5 | `0/1255, 894/1255, 361/1255` |
///
/// **Frozen.** A published preset's weights never change. A correction is a
/// new variant, never an edit, so a caller that resolves a preset gets the same
/// weights in every later release. The enum is `#[non_exhaustive]` so a new
/// preset is an addition. A caller that stores a look should store the
/// resolved [`weights`](Self::weights), as onyx does, not the name.
///
/// ```
/// use irradiance::color::FilterPreset;
/// use irradiance::ifd::Rational;
///
/// let red = FilterPreset::Red.weights();
/// assert_eq!(red[0], Rational { num: 5315, den: 7103 });
/// assert_eq!(FilterPreset::Red.name(), "Red");
/// assert_eq!(FilterPreset::ALL.len(), 5);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FilterPreset {
    /// Yellow: in the spirit of a yellow long-pass filter, nominal cut-on
    /// 495 nm. Darkens blue (a blue sky) and keeps red and green near
    /// luminance. An approximation, not a real filter's response.
    Yellow,
    /// Green: in the spirit of a green band-pass filter, nominal centre
    /// 530 nm. Lightens green (foliage), darkens red to nothing and blue a
    /// little. An approximation, not a real filter's response.
    Green,
    /// Orange: in the spirit of an orange long-pass filter, nominal cut-on
    /// 550 nm. Removes blue and passes half of green's band, so green's weight
    /// (0.63) falls below luminance's and red's (0.37) rises above it. An
    /// approximation, not a real filter's response.
    Orange,
    /// Red: in the spirit of a red long-pass filter, nominal cut-on 590 nm.
    /// Removes blue and passes a tenth of green's band, so red's weight (0.75)
    /// dominates and green's (0.25) is about a third of luminance's. An
    /// approximation, not a real filter's response.
    Red,
    /// Ortho: in the spirit of a blue band-pass filter, nominal centre
    /// 470 nm, giving an orthochromatic (red-blind) look. Removes red and
    /// raises blue. An approximation, not a real filter's response.
    Ortho,
}

impl FilterPreset {
    /// Every preset, in a fixed order: Yellow, Green, Orange, Red, Ortho. A
    /// slice, so a later preset is appended without changing this item's type.
    pub const ALL: &'static [FilterPreset] = &[
        FilterPreset::Yellow,
        FilterPreset::Green,
        FilterPreset::Orange,
        FilterPreset::Red,
        FilterPreset::Ortho,
    ];

    /// The preset's linear-sRGB weights `[R, G, B]`, frozen (`DEC-103`): three
    /// non-negative [`Rational`]s over one common denominator, in lowest
    /// terms, summing to exactly one, so every mixer entry accepts them.
    #[must_use]
    pub const fn weights(self) -> [Rational; 3] {
        const fn w(r: i32, g: i32, b: i32, den: i32) -> [Rational; 3] {
            [
                Rational { num: r, den },
                Rational { num: g, den },
                Rational { num: b, den },
            ]
        }
        match self {
            FilterPreset::Yellow => w(21260, 71520, 361, 93141),
            FilterPreset::Green => w(0, 14304, 361, 14665),
            FilterPreset::Orange => w(1063, 1788, 0, 2851),
            FilterPreset::Red => w(5315, 1788, 0, 7103),
            FilterPreset::Ortho => w(0, 894, 361, 1255),
        }
    }

    /// The preset's name, as its variant is spelled: `"Yellow"`, `"Green"`,
    /// `"Orange"`, `"Red"` or `"Ortho"`. Frozen with the weights.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            FilterPreset::Yellow => "Yellow",
            FilterPreset::Green => "Green",
            FilterPreset::Orange => "Orange",
            FilterPreset::Red => "Red",
            FilterPreset::Ortho => "Ortho",
        }
    }
}

/// The mixer's `build` step: the colour matrix, then the row folded from it
/// (so `MixRowOutOfRange` follows `MissingColorCalibration`).
fn mix_row_build(sensor: &Sensor, w: [f64; 3]) -> impl FnOnce() -> Result<[i32; 3], Error> + '_ {
    move || {
        let matrix = build_camera_to_srgb_linear(sensor)?;
        mix_row_of(w, &matrix)
    }
}

/// The mono sink: one sample, the [`mono_mix_pixel`] of the camera triple.
fn store_mono(out: &mut [u16; 1], row: &[i32; 3], rgb: [u16; 3]) {
    *out = [mono_mix_pixel(row, rgb)];
}

/// Check the weights (`DEC-083` §1) and convert each by one `f64` division:
/// every denominator positive and every numerator non-negative, in channel
/// order, then `n0·d1·d2 + n1·d0·d2 + n2·d0·d1 == d0·d1·d2` exactly in `i128`.
fn mix_weights(weights: &[Rational; 3]) -> Result<[f64; 3], Error> {
    for (channel, w) in (0u8..).zip(weights) {
        if w.den <= 0 || w.num < 0 {
            return Err(Error::InvalidMixWeights {
                channel: Some(channel),
            });
        }
    }
    let [w0, w1, w2] = weights;
    let (n0, n1, n2) = (i128::from(w0.num), i128::from(w1.num), i128::from(w2.num));
    let (d0, d1, d2) = (i128::from(w0.den), i128::from(w1.den), i128::from(w2.den));
    // Each product of three `i32`s is below 2^93 and the sum below 2^95, so no
    // step overflows `i128`; the checked forms only satisfy the crate's lints.
    let product = |a: i128, b: i128, c: i128| a.checked_mul(b).and_then(|ab| ab.checked_mul(c));
    let sum = product(n0, d1, d2)
        .zip(product(n1, d0, d2))
        .and_then(|(a, b)| a.checked_add(b))
        .zip(product(n2, d0, d1))
        .and_then(|(ab, c)| ab.checked_add(c));
    if sum.is_none() || sum != product(d0, d1, d2) {
        return Err(Error::InvalidMixWeights { channel: None });
    }
    Ok([weight_to_f64(w0), weight_to_f64(w1), weight_to_f64(w2)])
}

/// One weight as `f64`: `num / den`, one correctly-rounded division
/// (`DEC-083` §1), so `3/10` is the `f64` nearest 0.3.
fn weight_to_f64(w: &Rational) -> f64 {
    f64::from(w.num) / f64::from(w.den)
}

/// The folded row `v = wᵀ·M` (`DEC-079`, `DEC-083` §2): for each camera channel
/// `i`, `(w_0·M[0][i] + w_1·M[1][i]) + w_2·M[2][i]`, basic `f64` operations in
/// that order, no `mul_add` (`DEC-033`). `M`'s rows are linear-sRGB channels
/// and its columns camera channels.
fn fold_mix_row(w: [f64; 3], m: &[[f64; 3]; 3]) -> [f64; 3] {
    let [w0, w1, w2] = w;
    let [m0, m1, m2] = m;
    let [[a0, a1, a2], [b0, b1, b2], [c0, c1, c2]] = [*m0, *m1, *m2];
    [
        (w0 * a0 + w1 * b0) + w2 * c0,
        (w0 * a1 + w1 * b1) + w2 * c1,
        (w0 * a2 + w1 * b2) + w2 * c2,
    ]
}

/// The fixed-point row of `w` on `m`: [`fold_mix_row`], each entry scaled by
/// `2^24` (exact) and quantised by [`quantize_row_entry`].
fn mix_row_of(w: [f64; 3], m: &[[f64; 3]; 3]) -> Result<[i32; 3], Error> {
    let [v0, v1, v2] = fold_mix_row(w, m);
    let q = |channel: u8, v: f64| {
        quantize_row_entry(v * MIX_ROW_SCALE).ok_or(Error::MixRowOutOfRange { channel })
    };
    Ok([q(0, v0)?, q(1, v1)?, q(2, v2)?])
}

/// `⌊t + 0.5⌋` as `i32` (round half up, `DEC-018`), or `None` when `t` is not
/// finite or `t + 0.5` lies outside `[−2^31, 2^31)` (`DEC-083` §3).
fn quantize_row_entry(t: f64) -> Option<i32> {
    if !t.is_finite() {
        return None;
    }
    let shifted = t + 0.5;
    if !(-2_147_483_648.0..2_147_483_648.0).contains(&shifted) {
        return None;
    }
    // In range and floored, so the cast is exact.
    Some(shifted.floor() as i32)
}

/// The mixer's per-pixel step (`DEC-083` §5), exact `i64` on the camera triple
/// `x`: `P = Σ_{q_i ≥ 0} q_i·x_i`, `N = Σ_{q_i < 0} q_i·x_i`, `m = max(x)`,
/// `u = min(65535 − m, 8192)`, `F = clamp((P·8192 + N·u + 2^36) >> 37, 0, 65535)`
/// (an arithmetic shift floors, so this rounds half up). The one kernel every
/// mono entry uses, whole plane and band alike.
///
/// No intermediate can overflow (`DEC-083` "Overflow": `|P|, |N| < 3·2^47`, so
/// every term is below `2^62`); the saturating forms satisfy the crate's lints
/// and never engage.
fn mono_mix_pixel(q: &[i32; 3], x: [u16; 3]) -> u16 {
    let mut positive: i64 = 0;
    let mut negative: i64 = 0;
    for (&qi, &xi) in q.iter().zip(&x) {
        let term = i64::from(qi).saturating_mul(i64::from(xi));
        if qi >= 0 {
            positive = positive.saturating_add(term);
        } else {
            negative = negative.saturating_add(term);
        }
    }
    let m = x.into_iter().max().unwrap_or(0);
    let u = i64::from(MONO_MIX_WHITE)
        .saturating_sub(i64::from(m))
        .min(MIX_FADE_WIDTH);
    let sum = positive
        .saturating_mul(MIX_FADE_WIDTH)
        .saturating_add(negative.saturating_mul(u))
        .saturating_add(MIX_HALF);
    // Clamped to `[0, 65535]` first, so the cast is exact; without the clamp
    // it would wrap (AC14 pins the extreme).
    (sum >> MIX_SHIFT).clamp(0, i64::from(MONO_MIX_WHITE)) as u16
}

// ─────────────────────────────────────────────────────────────────────────────
// The developed mix (`SPEC-093`, `DEC-084`): the mixer's steps for
// `crate::develop`'s `develop_core`, which owns the order and the geometry.
// ─────────────────────────────────────────────────────────────────────────────

/// The developed mix's weights check, `develop_core`'s rank 1 (`DEC-083` §1):
/// [`Error::InvalidMixWeights`], or the weights as `f64`.
pub(crate) fn developed_mix_weights(weights: &[Rational; 3]) -> Result<[f64; 3], Error> {
    mix_weights(weights)
}

/// The developed mix's stage 2, resolved once per develop (rank 5): the colour
/// path's levels (`DEC-068` §2, `DEC-070`, so `DevelopOptions::black_levels` is
/// not read), then `OpcodeList2`'s `GainMap`s, then `OpcodeList1`'s first
/// `FixBadPixelsConstant` (`DEC-086` items 1 and 7), exactly as
/// [`mono_mix_plane_into`] resolves them.
pub(crate) struct MixStageTwo<'a> {
    levels: ColourLevels<'a>,
    gains: GainMaps<'a>,
    fix: Option<CfaBadPixels>,
}

/// Rank 5: [`Error::InvalidLevels`] / [`Error::InvalidBlackLevelPattern`], then
/// the `GainMap` refusals, then `OpcodeList1`'s (a malformed first
/// mandatory `FixBadPixelsConstant`; an optional one is skipped, `SPEC-126`).
pub(crate) fn resolve_mix_stage_two(sensor: &Sensor) -> Result<MixStageTwo<'_>, Error> {
    let levels = resolve_colour_levels(sensor)?;
    let gains = resolve_colour_gain_maps(sensor)?;
    let fix = resolve_colour_bad_pixels(sensor)?;
    Ok(MixStageTwo { levels, gains, fix })
}

/// Ranks 9 to 11: the CFA ([`Error::NotAColorFilterArray`], then the
/// unsupported-CFA errors), the per-plane warp (`SPEC-100`, `DEC-088` item 5:
/// when red's or blue's set differs from green's, the first non-zero
/// tangential term, then the fold), the colour calibration
/// ([`Error::MissingColorCalibration`]) and the row
/// ([`Error::MixRowOutOfRange`]), in the fused path's order. Returns the row
/// and SPEC-099's CA step (`None` when it does not run), resolved once.
pub(crate) fn developed_mix_row(
    sensor: &Sensor,
    weights: [f64; 3],
) -> Result<([i32; 3], Option<ChromaticShift>), Error> {
    check_supported_bayer(sensor)?;
    let shift = resolve_chromatic_shift(sensor)?;
    Ok((mix_row_build(sensor, weights)()?, shift))
}

/// Where the strip pass writes each mixed pixel.
pub(crate) enum MixTarget {
    /// No non-identity warp: the framed rows only, each framed pixel straight to
    /// its output slot (`dst`) through the [`CropScatter`] of the options-applied
    /// geometry.
    Framed,
    /// A non-identity warp: the `ActiveArea` rows, each active pixel into the
    /// `ActiveArea`-sized buffer `A1` ([`ActiveWindow`]), which the framed warp
    /// then reads (`SPEC-112`, `DEC-095` item 2).
    Active,
}

/// The developed mix's strip pass (`DEC-084` item 5, as `DEC-095` item 3
/// amends it): the mixed value of every pixel of `target`'s rows, written to
/// `out` through `target`'s slot, in one band through the band traversal on
/// the caller's `work` (`T` samples, [`crate::demosaic::mix_strip_work_len`]).
/// Bands are output-invariant (the band's halo, `DEC-044`), so each value is
/// the whole plane's [`mono_mix_plane_into`] value at that pixel.
///
/// With SPEC-099's CA step (`ca`: the resolved step, its ring, `R` samples of
/// the caller's scratch, [`ca_ring_len`], and its column table, `C` samples,
/// [`ChromaticShift::write_column_words`]; `SPEC-100`, `DEC-088` item 3,
/// `DEC-095` item 4) the band `[start, end)` develops rows `start − H .. end + H`
/// (clamped to the plane), runs one [`CaDelay`] over them on the ring, reading
/// each column's geometry from the table it first writes, and mixes only its
/// own rows from the corrected triples: [`mono_mix_plane_rows_into`]'s value.
/// Allocates nothing. The threaded develop runs the same band body over `B`
/// bands ([`developed_mix_bands`], `DEC-102` rule 3.5).
// Nine arguments: the develop's resolved pieces, each borrowed separately so
// `develop_core` keeps owning its plan; bundling them would only rename them.
#[allow(clippy::too_many_arguments)]
pub(crate) fn developed_mix_strips(
    sensor: &Sensor,
    src: &[u16],
    stage: &MixStageTwo<'_>,
    row: &[i32; 3],
    geometry: &Geometry,
    target: MixTarget,
    out: &mut [u16],
    work: &mut [u16],
    ca: Option<MixCa<'_>>,
) -> Result<(), Error> {
    let to_usize = |v: u32| usize::try_from(v).unwrap_or(usize::MAX);
    match target {
        MixTarget::Framed => {
            let top = geometry.active_top.saturating_add(geometry.crop_origin_y);
            let rows = (
                to_usize(top),
                to_usize(top.saturating_add(geometry.crop_height)),
            );
            let slots = CropScatter::from_geometry(sensor.width, geometry);
            mix_strips(sensor, src, stage, row, rows, slots, out, work, ca)
        }
        MixTarget::Active => {
            let top = geometry.active_top;
            let rows = (
                to_usize(top),
                to_usize(top.saturating_add(geometry.active_height)),
            );
            let slots = ActiveWindow::new(sensor.width, geometry);
            mix_strips(sensor, src, stage, row, rows, slots, out, work, ca)
        }
    }
}

/// The plane rows the strip pass covers: the `ActiveArea`'s with a warp (into
/// `A1`), the crop's without one (`DEC-102` rule 4's `rows`).
pub(crate) fn mix_pass_rows(geometry: &Geometry, warp: bool) -> usize {
    let rows = if warp {
        geometry.active_height
    } else {
        geometry.crop_height
    };
    usize::try_from(rows).unwrap_or(usize::MAX)
}

/// One band of the threaded strip pass: its plane rows, where it writes, and
/// its own `T + R + C` region of the scratch.
type MixBand<'o> = ((usize, usize), BandSink<'o>, BandRegions<'o>);

/// One band's regions of the scratch: the band working memory (`T`), the CA
/// ring (`R`) and the CA column table (`C`).
type BandRegions<'a> = (&'a mut [u16], &'a mut [u16], &'a mut [u16]);

/// The developed mix's strip pass over `B = band_count(rows, threads)` bands
/// of the pass's plane rows on [`run_bands`] (`DEC-102` rules 3.5 and 4):
/// each band runs [`developed_mix_strips`]' band body on its own rows and its
/// own `T + R + C` region of `band_scratch` (`B` regions, in band order), so
/// every mixed value is the one-band pass's. With a warp (`Active`) a band of
/// `ActiveArea` rows owns a contiguous run of `A1` rows. Without one
/// (`Framed`), under orientations 1 to 4 a band is a band of output rows (crop
/// rows flipped for 3 and 4), a contiguous slice of `out`; under 5 to 8 a band
/// of crop rows writes one column segment of every output row, carved on the
/// calling thread as [`carve_ring_segments`] carves the colour develop's
/// (`DEC-093` item 3). Every slice is carved before any band runs; the band
/// bookkeeping (the regions, the payloads, the segment lists) is the only
/// allocation (`DEC-102` rule 5).
#[allow(clippy::too_many_arguments)]
pub(crate) fn developed_mix_bands(
    sensor: &Sensor,
    src: &[u16],
    stage: &MixStageTwo<'_>,
    row: &[i32; 3],
    geometry: &Geometry,
    target: MixTarget,
    out: &mut [u16],
    band_scratch: &mut [u16],
    (strips_len, ring_len, columns_len): (usize, usize, usize),
    shift: Option<&ChromaticShift>,
    threads: usize,
) -> Result<(), Error> {
    let to_usize = |v: u32| usize::try_from(v).unwrap_or(usize::MAX);
    let warp = matches!(target, MixTarget::Active);
    let n = mix_pass_rows(geometry, warp);
    let bands = band_count(n, threads);
    // Band `i`'s pass rows, relative to the pass's first row.
    let range = |i: usize| {
        (
            band_edge(n, bands, i),
            band_edge(n, bands, i.saturating_add(1)),
        )
    };
    // Unreachable: `develop_core` checked the scratch and `dst` lengths
    // against exactly these bands before calling.
    let scratch_short = |actual: usize| Error::DevelopScratchWrongLength {
        expected: u64::MAX,
        actual,
    };
    let out_short = |actual: usize| Error::DevelopBufferWrongLength {
        expected: u64::MAX,
        actual,
    };
    let per_band = strips_len
        .saturating_add(ring_len)
        .saturating_add(columns_len);
    let mut regions = Vec::with_capacity(bands);
    let mut rest = band_scratch;
    for _ in 0..bands {
        let remaining = rest.len();
        let (region, tail) = rest
            .split_at_mut_checked(per_band)
            .ok_or_else(|| scratch_short(remaining))?;
        let (work, region) = region.split_at_mut(strips_len.min(region.len()));
        let (ring, columns) = region.split_at_mut(ring_len.min(region.len()));
        regions.push((work, ring, columns));
        rest = tail;
    }

    let mut payloads: Vec<MixBand<'_>> = Vec::with_capacity(bands);
    match target {
        MixTarget::Active => {
            let top = to_usize(geometry.active_top);
            let aw = to_usize(geometry.active_width);
            let mut rest = out;
            for (i, region) in regions.into_iter().enumerate() {
                let (a0, a1) = range(i);
                let remaining = rest.len();
                let (piece, tail) = rest
                    .split_at_mut_checked(a1.saturating_sub(a0).saturating_mul(aw))
                    .ok_or_else(|| out_short(remaining))?;
                rest = tail;
                let sink = BandSink::Active(OffsetSink {
                    slots: ActiveWindow::new(sensor.width, geometry),
                    out: piece,
                    first: a0.saturating_mul(aw),
                });
                let rows = (top.saturating_add(a0), top.saturating_add(a1));
                payloads.push((rows, sink, region));
            }
        }
        MixTarget::Framed => {
            let crop_top = to_usize(geometry.active_top.saturating_add(geometry.crop_origin_y));
            let (out_width, out_height) = oriented_dimensions(
                geometry.orientation,
                geometry.crop_width,
                geometry.crop_height,
            );
            let out_w = to_usize(out_width);
            if (5..=8).contains(&geometry.orientation) {
                // Crop rows `c0..c1` are output columns `c0..c1` for 5 and 8,
                // `ch − c1 .. ch − c0` for 6 and 7: each output row is carved
                // into one column segment per band, in output-column order.
                let flipped = matches!(geometry.orientation, 6 | 7);
                let mut segments: Vec<Vec<&mut [u16]>> = (0..bands)
                    .map(|_| Vec::with_capacity(to_usize(out_height)))
                    .collect();
                let mut order: Vec<usize> = (0..bands).collect();
                if flipped {
                    order.reverse();
                }
                for out_row in out.chunks_mut(out_w.max(1)) {
                    let mut rest = out_row;
                    for &i in &order {
                        let (c0, c1) = range(i);
                        let remaining = rest.len();
                        let (piece, tail) = rest
                            .split_at_mut_checked(c1.saturating_sub(c0))
                            .ok_or_else(|| out_short(remaining))?;
                        segments
                            .get_mut(i)
                            .ok_or_else(|| out_short(remaining))?
                            .push(piece);
                        rest = tail;
                    }
                }
                for ((i, region), segments) in regions.into_iter().enumerate().zip(segments) {
                    let (c0, c1) = range(i);
                    let col0 = if flipped { n.saturating_sub(c1) } else { c0 };
                    let sink = BandSink::Segments(SegmentSink {
                        slots: CropScatter::from_geometry(sensor.width, geometry),
                        out_width: out_w,
                        segments,
                        col0,
                    });
                    let rows = (crop_top.saturating_add(c0), crop_top.saturating_add(c1));
                    payloads.push((rows, sink, region));
                }
            } else {
                // Output rows `o0..o1` are crop rows `o0..o1` for 1 and 2,
                // `ch − o1 .. ch − o0` for 3 and 4.
                let flipped = matches!(geometry.orientation, 3 | 4);
                let mut rest = out;
                for (i, region) in regions.into_iter().enumerate() {
                    let (o0, o1) = range(i);
                    let remaining = rest.len();
                    let (piece, tail) = rest
                        .split_at_mut_checked(o1.saturating_sub(o0).saturating_mul(out_w))
                        .ok_or_else(|| out_short(remaining))?;
                    rest = tail;
                    let (c0, c1) = if flipped {
                        (n.saturating_sub(o1), n.saturating_sub(o0))
                    } else {
                        (o0, o1)
                    };
                    let sink = BandSink::Framed(OffsetSink {
                        slots: CropScatter::from_geometry(sensor.width, geometry),
                        out: piece,
                        first: o0.saturating_mul(out_w),
                    });
                    let rows = (crop_top.saturating_add(c0), crop_top.saturating_add(c1));
                    payloads.push((rows, sink, region));
                }
            }
        }
    }

    let (levels, gains, fix) = (stage.levels, &stage.gains, stage.fix);
    with_normalizer!(sensor, src, levels, gains, fix, |normalize| {
        let normalize = &normalize;
        run_bands(
            payloads,
            |(rows, mut sink, (work, ring, columns))| match shift {
                None => mix_strips_with(sensor, normalize, row, rows, &mut sink, work),
                Some(shift) => mix_strips_shifted(
                    sensor,
                    normalize,
                    row,
                    rows,
                    &mut sink,
                    work,
                    MixCa {
                        shift,
                        ring,
                        columns,
                    },
                ),
            },
        )
        .map(|_| ())
    })
}

/// Where the strip pass writes each mixed value of plane pixel `pixel`.
trait MixSink {
    fn put(&mut self, pixel: usize, value: u16);
}

/// The one-band sink: the slot `slots` gives, in the whole of `out`. The
/// single-thread pass's write, unchanged by `SPEC-121`.
struct SlotSink<'o, P> {
    slots: P,
    out: &'o mut [u16],
}

impl<P: PixelSlot> MixSink for SlotSink<'_, P> {
    #[inline]
    fn put(&mut self, pixel: usize, value: u16) {
        let Some(slot) = self.slots.slot_of(pixel) else {
            return;
        };
        if let Some(sample) = self.out.get_mut(slot) {
            *sample = value;
        }
    }
}

/// A band's contiguous run of the output: `out`'s first sample is slot
/// `first`.
struct OffsetSink<'o, P> {
    slots: P,
    out: &'o mut [u16],
    first: usize,
}

impl<P: PixelSlot> MixSink for OffsetSink<'_, P> {
    #[inline]
    fn put(&mut self, pixel: usize, value: u16) {
        let Some(slot) = self.slots.slot_of(pixel) else {
            return;
        };
        if let Some(sample) = slot
            .checked_sub(self.first)
            .and_then(|i| self.out.get_mut(i))
        {
            *sample = value;
        }
    }
}

/// A band of crop rows under orientations 5 to 8: one column segment of every
/// output row, each starting at output column `col0`.
struct SegmentSink<'o> {
    slots: CropScatter,
    out_width: usize,
    segments: Vec<&'o mut [u16]>,
    col0: usize,
}

impl MixSink for SegmentSink<'_> {
    #[inline]
    fn put(&mut self, pixel: usize, value: u16) {
        let Some(slot) = self.slots.slot_of(pixel) else {
            return;
        };
        let (Some(out_y), Some(out_x)) = (
            slot.checked_div(self.out_width),
            slot.checked_rem(self.out_width),
        ) else {
            return;
        };
        if let Some(sample) = self
            .segments
            .get_mut(out_y)
            .and_then(|segment| segment.get_mut(out_x.checked_sub(self.col0)?))
        {
            *sample = value;
        }
    }
}

/// One band's sink.
enum BandSink<'o> {
    Active(OffsetSink<'o, ActiveWindow>),
    Framed(OffsetSink<'o, CropScatter>),
    Segments(SegmentSink<'o>),
}

impl MixSink for BandSink<'_> {
    #[inline]
    fn put(&mut self, pixel: usize, value: u16) {
        match self {
            BandSink::Active(sink) => sink.put(pixel, value),
            BandSink::Framed(sink) => sink.put(pixel, value),
            BandSink::Segments(sink) => sink.put(pixel, value),
        }
    }
}

/// The developed mix's CA step and the two regions of its scratch it uses
/// (`SPEC-100`, `SPEC-112`): the ring (`R` samples) and the column table (`C`
/// samples).
pub(crate) struct MixCa<'a> {
    pub(crate) shift: &'a ChromaticShift,
    pub(crate) ring: &'a mut [u16],
    pub(crate) columns: &'a mut [u16],
}

/// [`developed_mix_strips`] for one slot: bind the colour normalizer once, then
/// run the band.
#[allow(clippy::too_many_arguments)]
fn mix_strips<P: PixelSlot>(
    sensor: &Sensor,
    src: &[u16],
    stage: &MixStageTwo<'_>,
    row: &[i32; 3],
    rows: (usize, usize),
    slots: P,
    out: &mut [u16],
    work: &mut [u16],
    ca: Option<MixCa<'_>>,
) -> Result<(), Error> {
    let (levels, gains, fix) = (stage.levels, &stage.gains, stage.fix);
    let mut sink = SlotSink { slots, out };
    match ca {
        None => with_normalizer!(sensor, src, levels, gains, fix, |normalize| {
            mix_strips_with(sensor, &normalize, row, rows, &mut sink, work)
        }),
        Some(ca) => with_normalizer!(sensor, src, levels, gains, fix, |normalize| {
            mix_strips_shifted(sensor, &normalize, row, rows, &mut sink, work, ca)
        }),
    }
}

/// [`mix_strips_with`] with the CA step (`SPEC-100`, `DEC-088` item 3,
/// `DEC-095` items 3 and 4).
#[allow(clippy::too_many_arguments)]
fn mix_strips_shifted<S, N>(
    sensor: &Sensor,
    normalize: &N,
    row: &[i32; 3],
    (start, end): (usize, usize),
    sink: &mut S,
    work: &mut [u16],
    ca: MixCa<'_>,
) -> Result<(), Error>
where
    S: MixSink,
    N: Fn(u32, u32) -> u16,
{
    if start >= end {
        return Ok(());
    }
    let MixCa {
        shift,
        ring,
        columns,
    } = ca;
    let height = usize::try_from(sensor.height).unwrap_or(0);
    let halo = shift.halo();
    let developed = (
        start.saturating_sub(halo),
        core::cmp::min(end.saturating_add(halo), height),
    );
    shift.write_column_words(columns);
    let mut write = |pixel: usize, rgb: [u16; 3]| {
        sink.put(pixel, mono_mix_pixel(row, rgb));
    };
    let mut delay = CaDelay::new(
        shift,
        sensor.width,
        start..end,
        ring,
        CaColumns::Words(columns),
    );
    develop_rows_banded_in(sensor, developed, normalize, work, |pixel, r, g, b| {
        delay.push(pixel, [r, g, b], &mut write);
    })?;
    delay.flush(&mut write);
    Ok(())
}

/// The rows `start..end` as one band (`DEC-095` item 3), each mixed pixel
/// written through `sink`. Nothing is developed when the rows are empty.
fn mix_strips_with<S, N>(
    sensor: &Sensor,
    normalize: &N,
    row: &[i32; 3],
    (start, end): (usize, usize),
    sink: &mut S,
    work: &mut [u16],
) -> Result<(), Error>
where
    S: MixSink,
    N: Fn(u32, u32) -> u16,
{
    if start >= end {
        return Ok(());
    }
    develop_rows_banded_in(sensor, (start, end), normalize, work, |pixel, r, g, b| {
        sink.put(pixel, mono_mix_pixel(row, [r, g, b]));
    })
}

/// The warp branch's slot (`SPEC-093`): plane pixel `(x, y)` inside the
/// `ActiveArea` goes to `A1` index `(y − top)·active_width + (x − left)`; any
/// other pixel (the masked border) is dropped. The row is cached as
/// [`CropScatter`] caches it.
struct ActiveWindow {
    plane_width: usize,
    left: usize,
    top: usize,
    width: usize,
    height: usize,
    /// The cached row: plane indices `row_start..row_end`, and its first `A1`
    /// index (`None` when the row is outside the `ActiveArea`).
    row_start: usize,
    row_end: usize,
    row_base: Option<usize>,
    /// The cached row's `ActiveArea` row (`None` outside it).
    row_y: Option<usize>,
}

impl ActiveWindow {
    fn new(plane_width: u32, geometry: &Geometry) -> Self {
        let to_usize = |v: u32| usize::try_from(v).unwrap_or(usize::MAX);
        Self {
            plane_width: to_usize(plane_width),
            left: to_usize(geometry.active_left),
            top: to_usize(geometry.active_top),
            width: to_usize(geometry.active_width),
            height: to_usize(geometry.active_height),
            row_start: 0,
            row_end: 0,
            row_base: None,
            row_y: None,
        }
    }

    /// Plane pixel `pixel`'s `ActiveArea` position `(x, y)`, `None` in the
    /// masked border (`SPEC-109`, the ring sink's slot).
    fn position(&mut self, pixel: usize) -> Option<(usize, usize)> {
        if pixel < self.row_start || pixel >= self.row_end {
            self.enter_row(pixel);
        }
        let active_y = self.row_y?;
        let active_x = pixel
            .wrapping_sub(self.row_start)
            .checked_sub(self.left)
            .filter(|active_x| *active_x < self.width)?;
        Some((active_x, active_y))
    }

    fn enter_row(&mut self, pixel: usize) {
        let y = pixel.checked_div(self.plane_width).unwrap_or(0);
        self.row_start = y.saturating_mul(self.plane_width);
        self.row_end = self.row_start.saturating_add(self.plane_width);
        self.row_y = y
            .checked_sub(self.top)
            .filter(|active_y| *active_y < self.height);
        self.row_base = self
            .row_y
            .and_then(|active_y| active_y.checked_mul(self.width));
    }
}

impl PixelSlot for ActiveWindow {
    fn slot_of(&mut self, pixel: usize) -> Option<usize> {
        if pixel < self.row_start || pixel >= self.row_end {
            self.enter_row(pixel);
        }
        let row_base = self.row_base?;
        let active_x = pixel
            .wrapping_sub(self.row_start)
            .checked_sub(self.left)
            .filter(|active_x| *active_x < self.width)?;
        row_base.checked_add(active_x)
    }
}

/// The camera → linear-sRGB matrix build, as the `build` step of an RGB plane
/// entry: run inside the traversal's `setup` (whole plane) or after the CFA
/// check (band), so `MissingColorCalibration` keeps the fused path's place.
fn matrix_of(sensor: &Sensor) -> impl FnOnce() -> Result<[[f64; 3]; 3], Error> + '_ {
    move || build_camera_to_srgb_linear(sensor)
}

/// What one pixel of a sensor-geometry plane holds: an interleaved RGB triple
/// (`SPEC-091`) or one mono sample (`SPEC-092`). It sizes `dst` and names the
/// refusal for a `dst` of the wrong length.
#[derive(Clone, Copy)]
enum PlaneSamples {
    Rgb,
    Mono,
}

impl PlaneSamples {
    /// Samples per pixel.
    fn per_pixel(self) -> u64 {
        match self {
            PlaneSamples::Rgb => 3,
            PlaneSamples::Mono => 1,
        }
    }

    /// The typed refusal for a `dst` of `actual` samples where `expected`
    /// were required.
    fn wrong_length(self, expected: u64, actual: usize) -> Error {
        match self {
            PlaneSamples::Rgb => Error::RgbBufferWrongLength { expected, actual },
            PlaneSamples::Mono => Error::MonoBufferWrongLength { expected, actual },
        }
    }
}

/// The whole-plane entries' body: [`develop_color_into`]'s checks in its order,
/// then the one fused traversal through the identity sink. `build` runs inside
/// the traversal's `setup` (after the CFA check), and makes what `store` reads.
fn srgb_linear_plane<T, K, B, S, const C: usize>(
    sensor: &Sensor,
    src: &[u16],
    dst: &mut [T],
    samples: PlaneSamples,
    build: B,
    store: S,
) -> Result<(), Error>
where
    B: FnOnce() -> Result<K, Error>,
    S: Fn(&mut [T; C], &K, [u16; 3]),
{
    check_sensor_geometry_required_processing(sensor)?;
    check_plane_buffers(sensor, src.len(), None, dst.len(), samples)?;
    let levels = resolve_colour_levels(sensor)?;
    let gains = resolve_colour_gain_maps(sensor)?;
    let fix = resolve_colour_bad_pixels(sensor)?;
    // The per-plane warp (`SPEC-099`, `DEC-087`): after the CFA check, before
    // the colour calibration. Without a CA step the body is the one it was.
    let Some(shift) = resolve_chromatic_shift(sensor)? else {
        return with_normalizer!(sensor, src, levels, gains, fix, |normalize| {
            develop_color_with(sensor, WholePlane, &normalize, dst, build, store)
        });
    };
    let coefficients = build()?;
    with_normalizer!(sensor, src, levels, gains, fix, |normalize| {
        srgb_linear_plane_shifted(sensor, &normalize, &shift, &coefficients, dst, &store)
    })
}

/// The whole-plane body with the CA step (`SPEC-099`, `DEC-087` item 4): the
/// fused traversal emits each pixel's camera triple into a [`CaDelay`], which
/// hands each row to `store` once the rows its resample reads have arrived, and
/// is flushed after the traversal. Every check has passed before this runs.
fn srgb_linear_plane_shifted<T, K, S, N, const C: usize>(
    sensor: &Sensor,
    normalize: &N,
    shift: &ChromaticShift,
    coefficients: &K,
    dst: &mut [T],
    store: &S,
) -> Result<(), Error>
where
    S: Fn(&mut [T; C], &K, [u16; 3]),
    N: Fn(u32, u32) -> u16,
{
    let (groups, _remainder) = dst.as_chunks_mut::<C>();
    let height = usize::try_from(sensor.height).unwrap_or(0);
    let mut ring = vec![0u16; ca_ring_len(shift.halo(), sensor.width)];
    let columns = shift.column_table();
    let mut delay = CaDelay::new(
        shift,
        sensor.width,
        0..height,
        &mut ring,
        CaColumns::Table(&columns),
    );
    let mut out = |pixel: usize, rgb: [u16; 3]| {
        if let Some(group) = groups.get_mut(pixel) {
            store(group, coefficients, rgb);
        }
    };
    {
        let delay = &mut delay;
        let out = &mut out;
        develop_color_fused(sensor, normalize, move || {
            Ok(move |pixel: usize, r: u16, g: u16, b: u16| delay.push(pixel, [r, g, b], out))
        })?;
    }
    delay.flush(&mut out);
    Ok(())
}

/// The rows-form body with the CA step (`SPEC-099`, `DEC-087` item 4): the band
/// develops its rows plus `H` rows each side (clamped to the plane) through
/// [`develop_rows_banded`], whose pixels equal the whole plane's (`DEC-044`),
/// runs the same [`CaDelay`] over them and stores only its own rows. So every
/// value equals the whole plane's bit for bit.
fn srgb_linear_plane_rows_shifted<T, K, S, N, const C: usize>(
    sensor: &Sensor,
    rows: &core::ops::Range<u32>,
    normalize: &N,
    shift: &ChromaticShift,
    coefficients: &K,
    dst: &mut [T],
    store: &S,
) -> Result<(), Error>
where
    S: Fn(&mut [T; C], &K, [u16; 3]),
    N: Fn(u32, u32) -> u16,
{
    let to_usize = |v: u32| usize::try_from(v).unwrap_or(usize::MAX);
    let (start, end) = (to_usize(rows.start), to_usize(rows.end));
    let height = to_usize(sensor.height);
    let halo = shift.halo();
    let developed = (
        start.saturating_sub(halo),
        core::cmp::min(end.saturating_add(halo), height),
    );
    // The band's first pixel, as a whole-plane index: `dst` starts there.
    let first = start.saturating_mul(to_usize(sensor.width));
    let (groups, _remainder) = dst.as_chunks_mut::<C>();
    let mut ring = vec![0u16; ca_ring_len(halo, sensor.width)];
    let columns = shift.column_table();
    let mut delay = CaDelay::new(
        shift,
        sensor.width,
        start..end,
        &mut ring,
        CaColumns::Table(&columns),
    );
    let mut out = |pixel: usize, rgb: [u16; 3]| {
        if let Some(group) = pixel.checked_sub(first).and_then(|i| groups.get_mut(i)) {
            store(group, coefficients, rgb);
        }
    };
    develop_rows_banded(sensor, developed, normalize, |pixel, r, g, b| {
        delay.push(pixel, [r, g, b], &mut out);
    })?;
    delay.flush(&mut out);
    Ok(())
}

/// The sensor-geometry entries' CA step for `sensor` (`SPEC-099`, `DEC-087`
/// items 2 and 5), resolved once per call: `None` when the traversal is the
/// plain one (no `OpcodeList3`, no `WarpRectilinear`, `N = 1`, red's and blue's
/// sets equal to green's, or a one-pixel `ActiveArea`).
///
/// An optional first `WarpRectilinear` whose block cannot be read is skipped,
/// and the step does not run (`SPEC-126`, `DEC-104`).
///
/// Refuses in order, after the CFA check ([`check_supported_bayer`], the fused
/// path's own, run first so an unsupported CFA wins):
/// [`Error::MalformedOpcodeParams`] `{ id: 1, .. }` for a mandatory first warp
/// with `N` other than 1 or 3 (whether or not the sets differ); when the sets differ,
/// [`Error::UnsupportedWarpTangentialTerms`] for the first set in plane order
/// with a non-zero tangential term; then [`Error::UnsupportedWarpFold`].
fn resolve_chromatic_shift(sensor: &Sensor) -> Result<Option<ChromaticShift>, Error> {
    let Some(bytes) = sensor.opcode_list_3.as_deref() else {
        return Ok(None);
    };
    check_supported_bayer(sensor)?;
    let Some(planes) = crate::opcode::first_warp_planes_skipping(bytes)? else {
        return Ok(None);
    };
    let plane_color = sensor
        .color_filter
        .as_ref()
        .map(|cfa| cfa.plane_color.as_slice());
    let warp = crate::opcode::describe_warp_planes(&planes, plane_color)?;
    if !warp.is_per_plane() {
        return Ok(None);
    }
    if let Some(set) = warp.sets().iter().find(|set| set.warp.kt != [0.0, 0.0]) {
        return Err(Error::UnsupportedWarpTangentialTerms {
            kt0: set.warp.kt[0],
            kt1: set.warp.kt[1],
        });
    }
    chromatic_shift_of(sensor, &warp)
}

/// The CA step of a described warp that [`SensorGeometryWarp::is_per_plane`]
/// (`DEC-087` item 3): red's and blue's sets that differ from green's, over
/// the sensor's `ActiveArea`. `Ok(None)` when it is not per plane or there is
/// nothing to do (`m == 0`). Refuses only [`Error::UnsupportedWarpFold`]; the
/// tangential terms are the caller's check.
///
/// [`SensorGeometryWarp::is_per_plane`]: crate::opcode::SensorGeometryWarp::is_per_plane
fn chromatic_shift_of(
    sensor: &Sensor,
    warp: &crate::opcode::SensorGeometryWarp,
) -> Result<Option<ChromaticShift>, Error> {
    if !warp.is_per_plane() {
        return Ok(None);
    }
    let green = *warp.consumer();
    // A plane whose set equals green's is not resampled.
    let differing = |colour: u8| {
        warp.sets()
            .iter()
            .find(|set| set.color == Some(colour))
            .map(|set| set.warp)
            .filter(|set| !crate::opcode::same_coefficients(set, &green))
    };
    let (red, blue) = (differing(0), differing(2));
    let geometry = resolve_geometry(sensor)?;
    ChromaticShift::new(
        &green,
        red.as_ref(),
        blue.as_ref(),
        (
            geometry.active_left,
            geometry.active_top,
            geometry.active_width,
            geometry.active_height,
        ),
    )
}

/// The developed mix's CA halo for sizing (`SPEC-100`, `DEC-088` items 4 and
/// 5): `Some(H)` when the CA step runs, `None` when it does not. It reads what
/// `H` needs: the per-plane parse ([`crate::opcode::sensor_geometry_warp`]:
/// [`Error::MalformedOpcodeParams`] `{ id: 1, .. }` for a mandatory warp, an
/// optional one whose block cannot be read being skipped, and for `N = 3` on a
/// CFA sensor [`Error::UnsupportedCfaPlaneColor`]), then the fold
/// ([`Error::UnsupportedWarpFold`]). No levels, CFA pattern, tangential terms
/// or calibration; on a sensor with no CFA the step does not run.
pub(crate) fn mix_ca_halo(sensor: &Sensor) -> Result<Option<usize>, Error> {
    let Some(warp) = crate::opcode::sensor_geometry_warp(sensor)? else {
        return Ok(None);
    };
    Ok(chromatic_shift_of(sensor, &warp)?.map(|shift| shift.halo()))
}

/// The colour develop's per-plane warp (`SPEC-100`, `DEC-088` item 2),
/// resolved once per call: SPEC-099's CA step (`None` when it does not run)
/// and `W`, green's set (the one set for `N = 1`), applied at `warp_alpha = 1`.
struct ColourWarp {
    shift: Option<ChromaticShift>,
    warp: crate::opcode::WarpRect,
}

/// Whether the colour develop applies `sensor`'s warp (`DEC-088` item 2): its
/// first `WarpRectilinear` is mandatory. The threaded forms ask this to route
/// the sensor to the warped body's band driver (`SPEC-109`, `DEC-093`) through
/// the single-thread entry's own checks; a list they cannot read answers `false`,
/// and the unwarped banded path's own checks then refuse it exactly as the
/// single-thread entry does.
fn colour_warp_applies(sensor: &Sensor) -> bool {
    sensor.opcode_list_3.as_deref().is_some_and(|bytes| {
        matches!(
            crate::opcode::first_warp_is_mandatory(bytes),
            Ok(Some(true))
        )
    })
}

/// The colour develop's warp for `sensor` (`SPEC-100`, `DEC-088` items 2 and
/// 5): `None` without a mandatory first `WarpRectilinear` (an optional one is
/// skipped unread, so the develop is the one it was; a mandatory one is read by
/// `first_warp_planes_skipping`, which refuses a block it cannot read, `SPEC-126`).
/// With one, in order after
/// the CFA check ([`check_supported_bayer`], so an unsupported CFA wins):
/// [`Error::MalformedOpcodeParams`] `{ id: 1, .. }` for `N` other than 1 or 3
/// or a non-finite later set; when the sets differ,
/// [`Error::UnsupportedWarpTangentialTerms`] for the first set in plane order
/// with a non-zero tangential term, then [`Error::UnsupportedWarpFold`]; then
/// [`Error::UnsupportedWarpTangentialTerms`] for `W` itself (the applied warp
/// is radial only, `SPEC-018`).
fn resolve_colour_warp(sensor: &Sensor) -> Result<Option<ColourWarp>, Error> {
    let Some(bytes) = sensor.opcode_list_3.as_deref() else {
        return Ok(None);
    };
    if crate::opcode::first_warp_is_mandatory(bytes)? != Some(true) {
        return Ok(None);
    }
    check_supported_bayer(sensor)?;
    let Some(planes) = crate::opcode::first_warp_planes_skipping(bytes)? else {
        return Ok(None);
    };
    let plane_color = sensor
        .color_filter
        .as_ref()
        .map(|cfa| cfa.plane_color.as_slice());
    let described = crate::opcode::describe_warp_planes(&planes, plane_color)?;
    let shift = if described.is_per_plane() {
        if let Some(set) = described
            .sets()
            .iter()
            .find(|set| set.warp.kt != [0.0, 0.0])
        {
            return Err(Error::UnsupportedWarpTangentialTerms {
                kt0: set.warp.kt[0],
                kt1: set.warp.kt[1],
            });
        }
        chromatic_shift_of(sensor, &described)?
    } else {
        None
    };
    let warp = *described.consumer();
    if warp.kt != [0.0, 0.0] {
        return Err(Error::UnsupportedWarpTangentialTerms {
            kt0: warp.kt[0],
            kt1: warp.kt[1],
        });
    }
    Ok(Some(ColourWarp { shift, warp }))
}

/// The warped colour develop's body (`SPEC-100`, `DEC-088` item 2), for one
/// resolved normalizer; every check has passed. Each output pixel is the
/// matrix of the warped CA-corrected camera triple, DNG's stage order: its
/// `ActiveArea` position (crop origin plus the orientation's crop
/// coordinates), `W`'s source coordinate once and the bilinear sample of each
/// camera plane ([`crate::warp::RadialMap::sample3`], the arithmetic of
/// [`crate::warp::apply_warp_into`]; an identity `W` copies), and `store` (the
/// matrix, the entry's own quantisation). The map is built once per call over
/// the `ActiveArea`, before any band runs (`SPEC-114`, `DEC-095` item 1 as
/// amended), so the per-pixel work is the row geometry, the source and the
/// three kernels.
///
/// It holds no `ActiveArea`-sized camera buffer and no `w·h` green plane
/// (`SPEC-109`, `DEC-093`): the crop rows are split into bands
/// ([`plan_ring_bands`], every thread count and orientation, `threads <= 1`
/// one band), `dst` into each band's disjoint row segments
/// ([`carve_ring_segments`]), and each band runs [`stream_ring_band`] on
/// [`run_bands`]' queue: one band traversal with the four-row green ring,
/// through the CA delay when the step runs, into a ring of the camera rows its
/// gather reads, gathering each tile of crop rows once those rows have
/// arrived. Every camera row a band develops equals the whole plane's
/// (`DEC-044`, `DEC-087` item 4) and nothing is reduced across bands, so no
/// output depends on `threads`, the band edges, the tile height or the ring
/// heights (`DEC-092`'s argument). Returns the report: the band count, each
/// band's ring rows and the ring misses (zero whenever the bound is right).
#[allow(clippy::too_many_arguments)]
fn develop_color_warped<T, S, N>(
    sensor: &Sensor,
    normalize: &N,
    colour_warp: &ColourWarp,
    coefficients: &[[f64; 3]; 3],
    dst: &mut [T],
    store: S,
    threads: usize,
) -> Result<Option<WarpedBands>, Error>
where
    T: Send,
    S: Fn(&mut [T; 3], &[[f64; 3]; 3], [u16; 3]) + Sync,
    N: Fn(u32, u32) -> u16 + Sync,
{
    let geometry = resolve_geometry(sensor)?;
    let warp = &colour_warp.warp;
    // `resolve_colour_warp` refused a tangential `W` and the opcode parse a
    // non-finite one, so `radial_plan` cannot fail here; it runs before any
    // band all the same, so nothing reaches `dst` before an error.
    let map = match crate::warp::radial_plan(warp, geometry.active_width, geometry.active_height)? {
        crate::warp::RadialPlan::Map(map) => Some(map),
        // An identity `W` copies; an empty `ActiveArea` has no pixel to gather.
        crate::warp::RadialPlan::Identity | crate::warp::RadialPlan::Empty => None,
    };
    let plan = plan_ring_bands(&geometry, warp, threads);
    let ring_rows = plan.iter().map(|band| band.ring_rows).collect();
    let (groups, _remainder) = dst.as_chunks_mut::<3>();
    let segments = carve_ring_segments(&geometry, &plan, groups)?;
    let stream = RingStream {
        sensor,
        geometry: &geometry,
        normalize,
        shift: colour_warp.shift.as_ref(),
        map,
        coefficients,
        store: &store,
    };
    let payloads: Vec<_> = plan.iter().zip(segments).collect();
    let misses = run_bands(payloads, |(band, segments)| {
        stream_ring_band(&stream, band, segments)
    })?;
    Ok(Some(WarpedBands {
        bands: plan.len(),
        ring_rows,
        misses: misses.into_iter().fold(0u64, u64::saturating_add),
    }))
}

/// The warped colour develop's report (`SPEC-109` AC1, crate-private): the
/// bands it ran, each band's ring height in camera rows, and the ring reads
/// that fell outside a tile's rows (each read `0`, as an out-of-buffer read
/// did; zero whenever [`crate::warp::read_row_bounds`] holds).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WarpedBands {
    pub(crate) bands: usize,
    pub(crate) ring_rows: Vec<usize>,
    pub(crate) misses: u64,
}

/// The tile height `K` of the warped colour develop, in crop rows (`DEC-093`
/// item 2; the build's choice in `1..=64`, measured in the `SPEC-109`
/// handback). A band gathers a tile once the camera rows it reads have
/// arrived, so its ring holds about a tile more than one row's reach.
const RING_TILE_ROWS: usize = 16;

/// One tile of a band: crop rows `crop.0..crop.1`, and the camera rows its
/// ring must hold when it is gathered, `keep_lo..=need_hi` (`ActiveArea`
/// rows): the suffix minimum of the low bounds and the prefix maximum of the
/// high bounds over the band's tiles, so arrival and eviction are monotone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RingTile {
    pub(crate) crop: (usize, usize),
    pub(crate) keep_lo: usize,
    pub(crate) need_hi: usize,
}

/// One band of the warped colour develop (`DEC-093` item 2): crop rows
/// `crop.0..crop.1`, its develop window `window.0..=window.1` (`ActiveArea`
/// rows, its tiles' lowest `keep_lo` to highest `need_hi`), its ring height
/// `ring_rows` (the largest `need_hi − keep_lo + 1` of its tiles) and its tiles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RingBand {
    pub(crate) crop: (usize, usize),
    pub(crate) window: (usize, usize),
    pub(crate) ring_rows: usize,
    pub(crate) tiles: Vec<RingTile>,
}

/// Each crop row's `ActiveArea` read rows, inclusive (`DEC-093` item 1):
/// [`crate::warp::read_row_bounds`] over the crop's columns, or the row and
/// its neighbours for an identity `W` (which copies row `a`).
fn ring_row_bounds(geometry: &Geometry, warp: &crate::opcode::WarpRect) -> Vec<(usize, usize)> {
    let to_usize = |v: u32| usize::try_from(v).unwrap_or(usize::MAX);
    let (aw, ah) = (geometry.active_width, geometry.active_height);
    let cols = (
        geometry.crop_origin_x,
        geometry
            .crop_origin_x
            .saturating_add(geometry.crop_width.saturating_sub(1)),
    );
    let identity = crate::warp::is_identity(warp);
    let last = ah.saturating_sub(1);
    (0..geometry.crop_height)
        .map(|c| {
            let a = geometry.crop_origin_y.saturating_add(c);
            let (lo, hi) = if identity {
                (
                    a.saturating_sub(1),
                    core::cmp::min(a.saturating_add(1), last),
                )
            } else {
                crate::warp::read_row_bounds(warp, aw, ah, cols, a)
            };
            (to_usize(lo), to_usize(hi))
        })
        .collect()
}

/// The warped colour develop's band plan for `threads` (`DEC-093` item 2):
/// `band_count(crop_h, threads)` bands of crop rows at `band_edge`'s edges,
/// each with its tiles of [`RING_TILE_ROWS`], window and ring height. The
/// **hostile cap**: while there is more than one band and the rings' rows sum
/// past the `ActiveArea` height, halve the bands (`⌈n / 2⌉`) and re-plan, so
/// the rings together never hold more camera rows than a full buffer would.
/// One band always fits. Deterministic and, like every band choice,
/// output-invariant. Empty for a crop with no rows.
pub(crate) fn plan_ring_bands(
    geometry: &Geometry,
    warp: &crate::opcode::WarpRect,
    threads: usize,
) -> Vec<RingBand> {
    let to_usize = |v: u32| usize::try_from(v).unwrap_or(usize::MAX);
    let crop_h = to_usize(geometry.crop_height);
    if crop_h == 0 {
        return Vec::new();
    }
    let bounds = ring_row_bounds(geometry, warp);
    let active_h = to_usize(geometry.active_height);
    let mut n = band_count(crop_h, threads);
    loop {
        let plan: Vec<RingBand> = (0..n)
            .map(|i| {
                let c0 = band_edge(crop_h, n, i);
                let c1 = band_edge(crop_h, n, i.saturating_add(1));
                plan_ring_band(&bounds, (c0, c1))
            })
            .collect();
        let rows = plan
            .iter()
            .fold(0usize, |sum, band| sum.saturating_add(band.ring_rows));
        if n <= 1 || rows <= active_h {
            return plan;
        }
        n = n.div_ceil(2);
    }
}

/// One band's tiles, window and ring height over crop rows `c0..c1`.
fn plan_ring_band(bounds: &[(usize, usize)], (c0, c1): (usize, usize)) -> RingBand {
    let mut tiles: Vec<RingTile> = (c0..c1)
        .step_by(RING_TILE_ROWS)
        .map(|t0| {
            let t1 = core::cmp::min(t0.saturating_add(RING_TILE_ROWS), c1);
            let rows = bounds.get(t0..t1).unwrap_or(&[]);
            let lo = rows.iter().map(|b| b.0).min().unwrap_or(0);
            let hi = rows.iter().map(|b| b.1).max().unwrap_or(0);
            RingTile {
                crop: (t0, t1),
                keep_lo: lo,
                need_hi: hi,
            }
        })
        .collect();
    // Prefix maximum of the high bounds, suffix minimum of the low bounds.
    let mut need = 0usize;
    for tile in &mut tiles {
        need = need.max(tile.need_hi);
        tile.need_hi = need;
    }
    let mut keep = usize::MAX;
    for tile in tiles.iter_mut().rev() {
        keep = keep.min(tile.keep_lo);
        tile.keep_lo = keep;
    }
    let ring_rows = tiles
        .iter()
        .map(|t| t.need_hi.saturating_sub(t.keep_lo).saturating_add(1))
        .max()
        .unwrap_or(0);
    let window = (
        tiles.first().map_or(0, |t| t.keep_lo),
        tiles.last().map_or(0, |t| t.need_hi),
    );
    RingBand {
        crop: (c0, c1),
        window,
        ring_rows,
        tiles,
    }
}

/// One band's share of `dst` (`DEC-093` item 3): its output pixels as
/// disjoint row segments. Output pixel `(out_x, out_y)` is segment
/// `out_y − row0`, item `out_x − col0`.
struct RingSegments<'a, T> {
    rows: Vec<&'a mut [[T; 3]]>,
    row0: usize,
    col0: usize,
}

/// Carve `groups` (the whole output, `out_w·out_h` sample groups) into each
/// band's [`RingSegments`] (`DEC-093` item 3), on the calling thread, with
/// `split_at_mut_checked`. Orientations 1 to 4: a band's output rows, crop
/// rows `c0..c1` (or `ch − c1..ch − c0` for 3 and 4), each a whole row. 5 to
/// 8: one column segment of every output row, output columns `c0..c1` for 5
/// and 8 (`ch − c1..ch − c0` for 6 and 7), the inverse of
/// [`output_coords_from_crop`]. The bands' segments are disjoint and cover
/// `groups`.
fn carve_ring_segments<'a, T>(
    geometry: &Geometry,
    plan: &[RingBand],
    groups: &'a mut [[T; 3]],
) -> Result<Vec<RingSegments<'a, T>>, Error> {
    let to_usize = |v: u32| usize::try_from(v).unwrap_or(usize::MAX);
    let (out_width, _) = oriented_dimensions(
        geometry.orientation,
        geometry.crop_width,
        geometry.crop_height,
    );
    let out_w = to_usize(out_width);
    let crop_h = to_usize(geometry.crop_height);
    let short = |remaining: usize| Error::RgbBufferWrongLength {
        expected: u64::MAX,
        actual: remaining,
    };
    let flipped = matches!(geometry.orientation, 3 | 4 | 6 | 7);
    // The output-order position (rows for 1 to 4, columns for 5 to 8) of each
    // band, and the bands in that order.
    let start = |band: &RingBand| {
        if flipped {
            crop_h.saturating_sub(band.crop.1)
        } else {
            band.crop.0
        }
    };
    let mut order: Vec<usize> = (0..plan.len()).collect();
    if flipped {
        order.reverse();
    }
    let mut carved: Vec<RingSegments<'a, T>> = plan
        .iter()
        .map(|band| {
            let transposed = (5..=8).contains(&geometry.orientation);
            RingSegments {
                rows: Vec::new(),
                row0: if transposed { 0 } else { start(band) },
                col0: if transposed { start(band) } else { 0 },
            }
        })
        .collect();
    if (5..=8).contains(&geometry.orientation) {
        for row in groups.chunks_mut(out_w.max(1)) {
            let mut rest = row;
            for &i in &order {
                let (Some(band), Some(segments)) = (plan.get(i), carved.get_mut(i)) else {
                    return Err(short(0));
                };
                let len = band.crop.1.saturating_sub(band.crop.0);
                let remaining = rest.len();
                let (piece, tail) = rest
                    .split_at_mut_checked(len)
                    .ok_or_else(|| short(remaining))?;
                segments.rows.push(piece);
                rest = tail;
            }
        }
    } else {
        let mut rest = groups;
        for &i in &order {
            let (Some(band), Some(segments)) = (plan.get(i), carved.get_mut(i)) else {
                return Err(short(0));
            };
            let len = band
                .crop
                .1
                .saturating_sub(band.crop.0)
                .saturating_mul(out_w);
            let remaining = rest.len();
            let (piece, tail) = rest
                .split_at_mut_checked(len)
                .ok_or_else(|| short(remaining))?;
            segments.rows.extend(piece.chunks_mut(out_w.max(1)));
            rest = tail;
        }
    }
    Ok(carved)
}

/// What every band of one warped colour develop shares, read-only.
struct RingStream<'a, S, N> {
    sensor: &'a Sensor,
    geometry: &'a Geometry,
    normalize: &'a N,
    shift: Option<&'a ChromaticShift>,
    /// `W`'s hoisted geometry over the `ActiveArea`; `None` copies (an
    /// identity `W`, or an empty area).
    map: Option<crate::warp::RadialMap>,
    coefficients: &'a [[f64; 3]; 3],
    store: &'a S,
}

/// Stream one band (`DEC-093` item 4): allocate its camera ring
/// (`3·A_w·R_b` samples), the slot table of its window (each `ActiveArea` row
/// to its ring offset, no per-sample division), its band traversal's work
/// (`RING` rows and the four-row green ring) and, with the CA step, its
/// [`CaDelay`] ring; run one band traversal over its window (plus the CA halo
/// `H`, clamped to the plane) through the delay that keeps the window's rows,
/// writing each `ActiveArea` pixel into its ring slot; when a row completes,
/// gather every pending tile whose rows have all arrived; flush the delay and
/// gather any tile left. Returns the ring misses.
fn stream_ring_band<T, S, N>(
    stream: &RingStream<'_, S, N>,
    band: &RingBand,
    segments: RingSegments<'_, T>,
) -> Result<u64, Error>
where
    S: Fn(&mut [T; 3], &[[f64; 3]; 3], [u16; 3]),
    N: Fn(u32, u32) -> u16,
{
    let to_usize = |v: u32| usize::try_from(v).unwrap_or(usize::MAX);
    let sensor = stream.sensor;
    let geometry = stream.geometry;
    let active_width = to_usize(geometry.active_width);
    let row_len = active_width.saturating_mul(3);
    let ring_len = band
        .ring_rows
        .checked_mul(row_len)
        .ok_or(Error::RgbBufferWrongLength {
            expected: u64::MAX,
            actual: 0,
        })?;
    let (lo, hi) = band.window;
    let slots: Vec<usize> = (0..hi.saturating_sub(lo).saturating_add(1))
        .map(|i| {
            i.checked_rem(band.ring_rows)
                .unwrap_or(0)
                .saturating_mul(row_len)
        })
        .collect();
    let mut sink = RingSink {
        stream,
        band,
        ring: vec![0u16; ring_len],
        slots,
        segments,
        window: ActiveWindow::new(sensor.width, geometry),
        arrived: None,
        next_tile: 0,
        tile_rows: Vec::with_capacity(band.ring_rows),
        misses: core::cell::Cell::new(0),
    };
    let top = to_usize(geometry.active_top);
    let height = to_usize(sensor.height);
    let (s0, s1) = (
        top.saturating_add(lo),
        top.saturating_add(hi).saturating_add(1),
    );
    let mut work = vec![0u16; band_ring_work_len(to_usize(sensor.width))];
    let normalize = stream.normalize;
    match stream.shift {
        None => develop_rows_banded_in(sensor, (s0, s1), normalize, &mut work, |p, r, g, b| {
            sink.put(p, [r, g, b]);
        })?,
        Some(shift) => {
            let halo = shift.halo();
            let developed = (
                s0.saturating_sub(halo),
                core::cmp::min(s1.saturating_add(halo), height),
            );
            let mut ca_ring = vec![0u16; ca_ring_len(halo, sensor.width)];
            let mut delay = CaDelay::new(
                shift,
                sensor.width,
                s0..s1,
                &mut ca_ring,
                CaColumns::Computed,
            );
            let mut put = |pixel: usize, rgb: [u16; 3]| sink.put(pixel, rgb);
            develop_rows_banded_in(sensor, developed, normalize, &mut work, |p, r, g, b| {
                delay.push(p, [r, g, b], &mut put);
            })?;
            delay.flush(&mut put);
        }
    }
    // Every row of the window has arrived; only a degenerate plane leaves a
    // tile here.
    while sink.next_tile < band.tiles.len() {
        sink.gather_next();
    }
    Ok(sink.misses.get())
}

/// A band's ring sink and its gather state (`DEC-093` items 4 and 5).
struct RingSink<'a, 'b, T, S, N> {
    stream: &'a RingStream<'a, S, N>,
    band: &'a RingBand,
    ring: Vec<u16>,
    slots: Vec<usize>,
    segments: RingSegments<'b, T>,
    window: ActiveWindow,
    /// The last `ActiveArea` row whose every pixel is in the ring.
    arrived: Option<usize>,
    next_tile: usize,
    /// The ring offsets of the rows the tile being gathered may read.
    tile_rows: Vec<usize>,
    misses: core::cell::Cell<u64>,
}

impl<T, S, N> RingSink<'_, '_, T, S, N>
where
    S: Fn(&mut [T; 3], &[[f64; 3]; 3], [u16; 3]),
{
    /// Take plane pixel `pixel`'s camera triple into its ring slot; when it
    /// completes its `ActiveArea` row, gather every tile whose rows are in.
    fn put(&mut self, pixel: usize, rgb: [u16; 3]) {
        let Some((ax, ay)) = self.window.position(pixel) else {
            return;
        };
        let (lo, hi) = self.band.window;
        if ay < lo || ay > hi {
            return;
        }
        let at = ay
            .checked_sub(lo)
            .and_then(|i| self.slots.get(i))
            .and_then(|base| base.checked_add(ax.checked_mul(3)?));
        if let Some(cell) = at.and_then(|at| self.ring.get_mut(at..at.checked_add(3)?)) {
            cell.copy_from_slice(&rgb);
        }
        if ax.saturating_add(1) == self.window.width {
            self.arrived = Some(ay);
            while self
                .band
                .tiles
                .get(self.next_tile)
                .is_some_and(|tile| tile.need_hi <= ay)
            {
                self.gather_next();
            }
        }
    }

    /// Gather the next tile: each of its crop pixels from the ring, into its
    /// segment. A read of a row outside the tile's rows, or not in the ring
    /// now (not yet arrived, or evicted), is a miss: it reads `0`.
    fn gather_next(&mut self) {
        let Some(tile) = self.band.tiles.get(self.next_tile) else {
            return;
        };
        self.next_tile = self.next_tile.saturating_add(1);
        let stream = self.stream;
        let geometry = stream.geometry;
        let (lo, _) = self.band.window;
        // The rows the ring holds now that the tile may read, and each one's
        // ring offset, so a read is one subtraction and one checked index (the
        // check is the miss test).
        let (first, last) = match self.arrived {
            Some(arrived) => (
                tile.keep_lo.max(
                    arrived
                        .saturating_add(1)
                        .saturating_sub(self.band.ring_rows),
                ),
                tile.need_hi.min(arrived),
            ),
            None => (1, 0),
        };
        self.tile_rows.clear();
        for y in first..=last {
            if let Some(&base) = y.checked_sub(lo).and_then(|i| self.slots.get(i)) {
                self.tile_rows.push(base);
            }
        }
        let rows = self.tile_rows.as_slice();
        let ring = self.ring.as_slice();
        let misses = &self.misses;
        let read = |x: u32, y: u32, c: usize| -> u16 {
            let at = usize::try_from(y)
                .ok()
                .and_then(|y| y.checked_sub(first))
                .and_then(|i| rows.get(i))
                .and_then(|base| {
                    let x = usize::try_from(x).ok()?;
                    base.checked_add(x.checked_mul(3)?.checked_add(c)?)
                });
            match at.and_then(|i| ring.get(i)) {
                Some(&v) => v,
                None => {
                    misses.set(misses.get().saturating_add(1));
                    0
                }
            }
        };
        // `x`, `y` are `ActiveArea` coordinates. For orientations 5 to 8 an
        // output row walks a crop column, so `y` changes at every pixel: the
        // row geometry is evaluated per pixel, not cached per output row.
        let sample = |x: u32, y: u32| -> [u16; 3] {
            match &stream.map {
                Some(map) => map.sample3(map.row(y), x, read),
                None => [read(x, y, 0), read(x, y, 1), read(x, y, 2)],
            }
        };
        let segments = &mut self.segments;
        let (row0, col0) = (segments.row0, segments.col0);
        let (cw, ch) = (geometry.crop_width, geometry.crop_height);
        let orientation = geometry.orientation;
        let (ox0, oy0) = (geometry.crop_origin_x, geometry.crop_origin_y);
        let (Ok(t0), Ok(t1)) = (u32::try_from(tile.crop.0), u32::try_from(tile.crop.1)) else {
            return;
        };
        let to_index = |v: u32, base: usize| usize::try_from(v).ok()?.checked_sub(base);
        // One output row segment per outer step: a crop row for orientations
        // 1 to 4, a crop column for 5 to 8 (a column of the crop is an output
        // row there, written contiguously down the tile's rows). Each pixel's
        // output position is `output_coords_from_crop`'s, stepped along the
        // segment: `+1` or `−1` per inner step.
        let transposed = (5..=8).contains(&orientation);
        let (outer, inner) = if transposed {
            (0..cw, t0..t1)
        } else {
            (t0..t1, 0..cw)
        };
        let backwards = matches!(orientation, 2 | 3 | 6 | 7);
        for o in outer {
            let (first_x, first_y) = if transposed { (o, t0) } else { (0, o) };
            let (out_x, out_y) = output_coords_from_crop(orientation, first_x, first_y, cw, ch);
            let Some(row) = to_index(out_y, row0).and_then(|r| segments.rows.get_mut(r)) else {
                continue;
            };
            let Some(start) = to_index(out_x, col0) else {
                continue;
            };
            for (step, i) in inner.clone().zip(0usize..) {
                let (crop_x, crop_y) = if transposed { (o, step) } else { (step, o) };
                let triple = sample(ox0.saturating_add(crop_x), oy0.saturating_add(crop_y));
                let at = if backwards {
                    start.checked_sub(i)
                } else {
                    start.checked_add(i)
                };
                if let Some(group) = at.and_then(|at| row.get_mut(at)) {
                    (stream.store)(group, stream.coefficients, triple);
                }
            }
        }
    }
}

/// The sink-side delay ring of the CA step (`SPEC-099`, `DEC-087` item 4): the
/// last `2H + 2` emitted rows of camera triples, `width` wide. Row `y` is
/// finished (red and blue resampled inside the `ActiveArea`, everything else as
/// emitted) and handed to `out` once row `y + H` has arrived, or at
/// [`CaDelay::flush`]; only rows in `keep` are handed on. Pixels arrive in
/// row-major order, as both traversals emit them.
///
/// The ring is borrowed (`SPEC-100`, `DEC-088` item 3): [`ca_ring_len`]
/// samples, interleaved `u16` triples. The sensor-geometry entries allocate it
/// and lend it; the developed mix lends a slice of the caller's scratch to the
/// one delay of its band (`SPEC-112`). Every sample is written before it
/// is read, so its contents on entry do not matter.
///
/// The two sensor-geometry users also lend the per-column geometry
/// ([`ChromaticShift::column_table`], `SPEC-110`); the developed mix lends it
/// as words of its scratch ([`ChromaticShift::write_column_words`],
/// `SPEC-112`, `DEC-095` item 4); the warped colour band lends none and
/// computes the same values per pixel.
struct CaDelay<'a> {
    shift: &'a ChromaticShift,
    width: usize,
    ring_rows: usize,
    ring: &'a mut [u16],
    keep: core::ops::Range<usize>,
    /// The next row to finish; `None` before the first pixel.
    next: Option<usize>,
    /// Every row below this has fully arrived.
    arrived: usize,
    /// Where each `ActiveArea` column's geometry comes from.
    columns: CaColumns<'a>,
}

/// Where [`CaDelay`] gets an `ActiveArea` column's geometry: computed per
/// pixel ([`ChromaticShift::column`]), the sensor-geometry entries' table
/// ([`ChromaticShift::column_table`], `SPEC-110`) or the developed mix's words
/// ([`ChromaticShift::write_column_words`], `SPEC-112`). Each gives the same
/// [`CaColumn`] for a column.
#[derive(Clone, Copy)]
enum CaColumns<'a> {
    Computed,
    Table(&'a [CaColumn]),
    Words(&'a [u16]),
}

/// One [`CaColumns`] source, fixed for a row's pixel loop.
trait CaColumnSource {
    fn column(&self, shift: &ChromaticShift, ax: u32) -> CaColumn;
}

/// A lent table, or none, else [`ChromaticShift::column`]: the lookup the
/// tests' `ChromaticShift::resample` does too.
struct TableColumns<'a>(Option<&'a [CaColumn]>);

impl CaColumnSource for TableColumns<'_> {
    #[inline(always)]
    fn column(&self, shift: &ChromaticShift, ax: u32) -> CaColumn {
        usize::try_from(ax)
            .ok()
            .and_then(|i| self.0.and_then(|t| t.get(i)))
            .copied()
            .unwrap_or_else(|| shift.column(ax))
    }
}

/// The developed mix's words ([`ChromaticShift::column_from_words`]).
struct WordColumns<'a>(&'a [u16]);

impl CaColumnSource for WordColumns<'_> {
    #[inline(always)]
    fn column(&self, shift: &ChromaticShift, ax: u32) -> CaColumn {
        shift.column_from_words(self.0, ax)
    }
}

/// `R = 3·(2H + 2)·width`, the samples of [`CaDelay`]'s ring for `shift`
/// (`DEC-088` item 4), saturating (a hostile size fails the length check that
/// follows, never wraps).
pub(crate) fn ca_ring_len(halo: usize, width: u32) -> usize {
    let width = usize::try_from(width).unwrap_or(usize::MAX);
    halo.saturating_mul(2)
        .saturating_add(2)
        .saturating_mul(width)
        .saturating_mul(3)
}

impl<'a> CaDelay<'a> {
    fn new(
        shift: &'a ChromaticShift,
        width: u32,
        keep: core::ops::Range<usize>,
        ring: &'a mut [u16],
        columns: CaColumns<'a>,
    ) -> CaDelay<'a> {
        let width = usize::try_from(width).unwrap_or(0);
        let ring_rows = shift.halo().saturating_mul(2).saturating_add(2);
        CaDelay {
            shift,
            width,
            ring_rows,
            ring,
            keep,
            next: None,
            arrived: 0,
            columns,
        }
    }

    /// The ring index of plane pixel `(x, row)`'s first sample.
    fn slot(&self, row: usize, x: usize) -> Option<usize> {
        row.checked_rem(self.ring_rows)?
            .checked_mul(self.width)?
            .checked_add(x)?
            .checked_mul(3)
    }

    /// Take plane pixel `pixel`'s camera triple; finish every row that can be.
    fn push(&mut self, pixel: usize, rgb: [u16; 3], out: &mut impl FnMut(usize, [u16; 3])) {
        let (Some(row), Some(x)) = (pixel.checked_div(self.width), pixel.checked_rem(self.width))
        else {
            return;
        };
        if let Some(cell) = self
            .slot(row, x)
            .and_then(|i| self.ring.get_mut(i..i.checked_add(3)?))
        {
            cell.copy_from_slice(&rgb);
        }
        if self.next.is_none() {
            self.next = Some(row);
        }
        if x.saturating_add(1) == self.width {
            self.arrived = row.saturating_add(1);
            let halo = self.shift.halo();
            while let Some(next) = self.next {
                if next.saturating_add(halo) >= self.arrived {
                    break;
                }
                self.finish(next, out);
                self.next = Some(next.saturating_add(1));
            }
        }
    }

    /// Finish the rows still held after the traversal.
    fn flush(&mut self, out: &mut impl FnMut(usize, [u16; 3])) {
        while let Some(next) = self.next {
            if next >= self.arrived {
                break;
            }
            self.finish(next, out);
            self.next = Some(next.saturating_add(1));
        }
    }

    /// Finish row `row` (`DEC-087` items 3 and 4, `SPEC-110`): each pixel's
    /// triple from the ring, red and blue resampled inside the `ActiveArea`,
    /// handed to `out`. The row's geometry ([`ChromaticShift::row`]) is
    /// computed once here and each pixel goes through
    /// [`ChromaticShift::resample_column`] with its column from the
    /// [`CaColumnSource`] (the lent table, else computed, or the developed
    /// mix's words); ring rows are found by offset in the row's window
    /// ([`RingWindow`]), so the common path does no division.
    fn finish(&self, row: usize, out: &mut impl FnMut(usize, [u16; 3])) {
        if !self.keep.contains(&row) {
            return;
        }
        let Ok(y) = u32::try_from(row) else {
            return;
        };
        let window = RingWindow::new(row, self.shift.halo(), self.ring_rows);
        let stride = self.width.saturating_mul(3);
        let reader = RingRows {
            ring: self.ring,
            window,
            stride,
        };
        // The verify's index form (`SPEC-110`): when every row handle is
        // provably below 2^63 the tap index needs no saturating arithmetic
        // ([`RingTaps`]); otherwise today's saturating reader. Both read the
        // same sample at every tap.
        let fits = reader.handles_fit();
        match self.columns {
            CaColumns::Words(words) => {
                let columns = WordColumns(words);
                if fits {
                    self.finish_row(row, y, window, &RingTaps(reader), &columns, out);
                } else {
                    self.finish_row(row, y, window, &reader, &columns, out);
                }
            }
            CaColumns::Table(_) | CaColumns::Computed => {
                let columns = TableColumns(match self.columns {
                    CaColumns::Table(table) => Some(table),
                    _ => None,
                });
                if fits {
                    self.finish_row(row, y, window, &RingTaps(reader), &columns, out);
                } else {
                    self.finish_row(row, y, window, &reader, &columns, out);
                }
            }
        }
    }

    /// [`CaDelay::finish`]'s pixel loop over the ring through `reader`.
    #[inline(always)]
    fn finish_row<S: CaSamples, C: CaColumnSource>(
        &self,
        row: usize,
        y: u32,
        window: RingWindow,
        reader: &S,
        columns: &C,
        out: &mut impl FnMut(usize, [u16; 3]),
    ) {
        let own = window
            .ring_row(row)
            .saturating_mul(self.width.saturating_mul(3));
        let (cells, _) = self.ring.get(own..).unwrap_or_default().as_chunks::<3>();
        let ca = self.shift.row(y);
        let base = row.saturating_mul(self.width);
        for ((x, xu), &cell) in (0..self.width).zip(0u32..).zip(cells) {
            let mut rgb = cell;
            if ca.inside {
                if let Some(ax) = self.shift.active_column(xu) {
                    let column = columns.column(self.shift, ax);
                    rgb = self.shift.resample_column(reader, column, ca, rgb);
                }
            }
            out(base.saturating_add(x), rgb);
        }
    }
}

/// [`CaDelay`]'s ring as [`ChromaticShift::resample_column`] reads it: a plane row's
/// handle is the ring index of its first sample, by [`RingWindow`].
struct RingRows<'r> {
    ring: &'r [u16],
    window: RingWindow,
    stride: usize,
}

impl CaSamples for RingRows<'_> {
    #[inline(always)]
    fn row(&self, r: u32) -> usize {
        let r = usize::try_from(r).unwrap_or(usize::MAX);
        self.window.ring_row(r).saturating_mul(self.stride)
    }

    /// `0` past the ring, as the slot arithmetic gave before.
    #[inline(always)]
    fn sample(&self, row: usize, x: u32, c: usize) -> u16 {
        let x = usize::try_from(x).unwrap_or(usize::MAX);
        let i = row.saturating_add(x.saturating_mul(3)).saturating_add(c);
        self.ring.get(i).copied().unwrap_or(0)
    }
}

impl RingRows<'_> {
    /// Whether every handle [`RingRows::row`] can return is below `2^63`:
    /// `R > 0` makes every ring row `< R` ([`RingWindow::ring_row`]), so a
    /// handle is at most `(R − 1)·stride`, below `R·stride ≤ 2^63 − 1`. Any
    /// ring that exists passes (a slice holds at most `isize::MAX` bytes);
    /// the check keeps the claim local.
    fn handles_fit(&self) -> bool {
        self.window.rows > 0
            && self
                .window
                .rows
                .checked_mul(self.stride)
                .is_some_and(|n| n <= usize::MAX >> 1)
    }
}

/// [`RingRows`] whose handles fit ([`RingRows::handles_fit`]; it reads only
/// handles its own [`RingRows::row`] returned), reading a tap
/// without saturating arithmetic (`SPEC-110` verify): the same sample as
/// [`RingRows::sample`] at every input. The saturating chain cost the mixed
/// plane about a tenth of its time (Q3 `mix_plane` 2,090 against 1,820 ms).
struct RingTaps<'r>(RingRows<'r>);

impl CaSamples for RingTaps<'_> {
    #[inline(always)]
    fn row(&self, r: u32) -> usize {
        self.0.row(r)
    }

    /// `handle + 3·x + c` in `u64`, exact: the handle is below `2^63` and
    /// `3·x` below `2^34`, so the sum cannot wrap for `c ≤ 2` (the planes
    /// the resample reads; any other `c` takes [`RingRows::sample`]). A sum
    /// past `usize` (a 32-bit target) is past the ring and reads `0`, as the
    /// saturated index did.
    #[inline(always)]
    fn sample(&self, row: usize, x: u32, c: usize) -> u16 {
        if c > 2 {
            return self.0.sample(row, x, c);
        }
        let (Ok(row), Ok(c)) = (u64::try_from(row), u64::try_from(c)) else {
            return self.0.sample(row, x, c);
        };
        let i = row
            .wrapping_add(u64::from(x).wrapping_mul(3))
            .wrapping_add(c);
        usize::try_from(i)
            .ok()
            .and_then(|i| self.0.ring.get(i))
            .copied()
            .unwrap_or(0)
    }
}

/// The ring rows a finished row reads, found without division (`SPEC-110`,
/// `DEC-087` item 4): a row `y` reads plane rows `y − H ..= y + H`. With
/// `lo = y − H` (saturating) and `lo mod R` computed once per row, plane row
/// `r = lo + k` with `k ≤ 2H` is ring row `lo mod R + k`, less `R` if that
/// reaches `R`; any other row takes `r mod R` on a cold path. Either way the
/// ring row is `r mod R`, the slot the row was written to.
#[derive(Clone, Copy, Debug)]
struct RingWindow {
    lo: usize,
    lo_slot: usize,
    span: usize,
    rows: usize,
}

impl RingWindow {
    fn new(row: usize, halo: usize, rows: usize) -> RingWindow {
        let lo = row.saturating_sub(halo);
        // `2H < R` always (`R = 2H + 2`) unless the sizes saturated; then only
        // `lo` itself is taken by offset, so the window never names a row
        // other than `r mod R`.
        let span = halo.saturating_mul(2);
        RingWindow {
            lo,
            lo_slot: ring_row_cold(lo, rows),
            span: if span < rows { span } else { 0 },
            rows,
        }
    }

    /// `r mod R`, by offset in the window when `r` lies in it.
    #[inline(always)]
    fn ring_row(&self, r: usize) -> usize {
        let k = r.wrapping_sub(self.lo);
        if k <= self.span {
            if let Some(v) = self.lo_slot.checked_add(k) {
                return if v >= self.rows {
                    v.wrapping_sub(self.rows)
                } else {
                    v
                };
            }
        }
        ring_row_cold(r, self.rows)
    }
}

/// `r mod R` (`usize::MAX`, past any ring, for `R = 0`): the division the
/// window keeps off the common path.
#[cold]
#[inline(never)]
fn ring_row_cold(r: usize, rows: usize) -> usize {
    r.checked_rem(rows).unwrap_or(usize::MAX)
}

/// The band entries' body: the whole-plane checks with the row range, then the
/// CFA and `build` (the matrix, or the mixer's row) in the fused path's order
/// (`develop_rows_banded` builds nothing), all before any write, then the
/// halo'd band develop.
fn srgb_linear_plane_rows<T, K, B, S, const C: usize>(
    sensor: &Sensor,
    src: &[u16],
    rows: core::ops::Range<u32>,
    dst: &mut [T],
    samples: PlaneSamples,
    build: B,
    store: S,
) -> Result<(), Error>
where
    B: FnOnce() -> Result<K, Error>,
    S: Fn(&mut [T; C], &K, [u16; 3]),
{
    check_sensor_geometry_required_processing(sensor)?;
    check_plane_buffers(sensor, src.len(), Some(&rows), dst.len(), samples)?;
    let levels = resolve_colour_levels(sensor)?;
    let gains = resolve_colour_gain_maps(sensor)?;
    let fix = resolve_colour_bad_pixels(sensor)?;
    check_supported_bayer(sensor)?;
    // The per-plane warp (`SPEC-099`, `DEC-087`), between the CFA and `build`.
    let shift = resolve_chromatic_shift(sensor)?;
    let coefficients = build()?;
    let Some(shift) = shift else {
        return with_normalizer!(sensor, src, levels, gains, fix, |normalize| {
            srgb_linear_plane_rows_with(sensor, &rows, &normalize, &coefficients, dst, &store)
        });
    };
    with_normalizer!(sensor, src, levels, gains, fix, |normalize| {
        srgb_linear_plane_rows_shifted(
            sensor,
            &rows,
            &normalize,
            &shift,
            &coefficients,
            dst,
            &store,
        )
    })
}

/// [`srgb_linear_plane_rows`]' body for one resolved normalizer: develop the band
/// (plus its halo) and write each of its pixels at its row offset from
/// `rows.start`.
fn srgb_linear_plane_rows_with<T, K, S, N, const C: usize>(
    sensor: &Sensor,
    rows: &core::ops::Range<u32>,
    normalize: &N,
    coefficients: &K,
    dst: &mut [T],
    store: &S,
) -> Result<(), Error>
where
    S: Fn(&mut [T; C], &K, [u16; 3]),
    N: Fn(u32, u32) -> u16,
{
    let to_usize = |v: u32| usize::try_from(v).unwrap_or(usize::MAX);
    let (start, end) = (to_usize(rows.start), to_usize(rows.end));
    // The band's first pixel, as a whole-plane index: `dst` starts there.
    let first = start.saturating_mul(to_usize(sensor.width));
    let (groups, _remainder) = dst.as_chunks_mut::<C>();
    develop_rows_banded(sensor, (start, end), normalize, |pixel, r, g, b| {
        if let Some(out) = pixel.checked_sub(first).and_then(|i| groups.get_mut(i)) {
            store(out, coefficients, [r, g, b]);
        }
    })
}

/// Validate a sensor-geometry plane's buffers (`SPEC-091`) in
/// [`check_color_buffers`]' order: `src` is `width·height`
/// ([`Error::ColorSourceWrongLength`]), then the geometry resolves (the same
/// typed errors as the cropped develop), then, for a band, the row range
/// ([`Error::InvalidRowRange`]), then `dst` is `rows·width` times the samples
/// per pixel ([`Error::RgbBufferWrongLength`] for an RGB plane,
/// [`Error::MonoBufferWrongLength`] for the `SPEC-092` mono mix; `rows` the
/// band's or the plane's height).
fn check_plane_buffers(
    sensor: &Sensor,
    src_len: usize,
    rows: Option<&core::ops::Range<u32>>,
    dst_len: usize,
    samples: PlaneSamples,
) -> Result<(), Error> {
    let pixels = pixel_count(sensor)?;
    let expected_src = usize::try_from(pixels).unwrap_or(usize::MAX);
    if src_len != expected_src {
        return Err(Error::ColorSourceWrongLength {
            expected: pixels,
            actual: src_len,
        });
    }
    resolve_geometry(sensor)?;

    let band_rows = match rows {
        None => sensor.height,
        Some(range) => {
            if range.start >= range.end || range.end > sensor.height {
                return Err(Error::InvalidRowRange {
                    start: range.start,
                    end: range.end,
                    height: sensor.height,
                });
            }
            range.end.saturating_sub(range.start)
        }
    };
    let dst_expected = u64::from(sensor.width)
        .checked_mul(u64::from(band_rows))
        .and_then(|v| v.checked_mul(samples.per_pixel()))
        .ok_or(samples.wrong_length(u64::MAX, dst_len))?;
    if usize::try_from(dst_expected).ok() != Some(dst_len) {
        return Err(samples.wrong_length(dst_expected, dst_len));
    }
    Ok(())
}

/// [`develop_color_into`] with opt-in **output-row-band** parallelism
/// (`SPEC-051`, `DEC-044`): the same cropped, oriented linear-sRGB render, byte
/// for byte, split across `threads` scoped threads.
///
/// `threads <= 1` is a straight call to [`develop_color_into`]'s body — no
/// banding beyond its own (one band of a warped body). With `threads >= 2` the geometry is resolved once, then:
///
/// - **Orientations 1–4 (non-transposing)** are threaded. Each output row comes
///   from one source row (identity or vertically flipped), so an output row band
///   is fed by a contiguous source row band. The output rows are split into
///   `min(threads, out_height)` bands, each thread owning a **disjoint** `dst`
///   slice; it develops its source band plus a three-row halo through the same
///   fused traversal (local green buffer, the `SPEC-049` rolling cache) and
///   scatters through the same `SPEC-050` crop/orient map, keeping only the
///   pixels that land in its own slice.
/// - **Orientations 5–8 (the 90° rotations) fall back to [`develop_color_into`]**:
///   an output row band there is fed by source *columns* spanning every source
///   row, so no contiguous source band feeds it. Correct, just not parallel.
/// - **A mandatory first `WarpRectilinear` is threaded over bands of crop
///   rows** (`SPEC-109`, `DEC-093`), every orientation 1 to 8 included: after
///   [`develop_color_into`]'s own checks, on the calling thread, the crop rows
///   are split into bands (fewer when the rings would sum past the
///   `ActiveArea` height) and `dst` into each band's disjoint row segments;
///   each band develops the camera rows its gather reads (the CA step's rows
///   form with its halo when it runs) into its own ring of camera rows,
///   gathering as they arrive. It is the single-thread entry's own body, one
///   band there, so every output sample is the same function of the same
///   camera samples and the bytes are the single-thread warped body's
///   (`SPEC-100`, `DEC-088` item 2).
///
/// Every pixel is computed by the same kernel, from the same neighbours, with
/// the same `f64` matrix, in the same order — there is no cross-thread
/// reduction — so the output is byte-identical to [`develop_color_into`] and
/// independent of `threads` and of scheduling. No `DEVELOP_VERSION` change:
/// threading is output-invariant. The local green buffers sum to about one
/// `width·height` plane (the single-thread plane, partitioned); no RGB
/// intermediate exists.
///
/// # Errors
///
/// Exactly [`develop_color_into`]'s, in the same order: any input the threaded
/// path does not accept is handed to [`develop_color_into`], which returns its
/// typed error. [`Error::InvalidLevels`] (`W ≤ B`, `DEC-070` §3) is among them,
/// refused on the calling thread before any write.
///
/// Never panics: inputs (buffers, geometry, CFA, colour matrix) are validated
/// once before any thread is spawned; a thread the OS refuses to spawn only
/// means fewer workers.
pub fn develop_color_into_threaded(
    sensor: &Sensor,
    src: &[u16],
    dst: &mut [u16],
    threads: usize,
) -> Result<(), Error> {
    develop_color_into_threaded_bands(sensor, src, dst, threads).map(|_| ())
}

/// [`develop_color_into_threaded`]'s body. Returns the warped body's report
/// (`SPEC-109` AC1: [`WarpedBands`], for `threads <= 1` too), `None` on every
/// other path, so a unit test can see the band count, the rings and the
/// misses of a warped sensor.
fn develop_color_into_threaded_bands(
    sensor: &Sensor,
    src: &[u16],
    dst: &mut [u16],
    threads: usize,
) -> Result<Option<WarpedBands>, Error> {
    // Its own door, so its own check (`SPEC-054`): the banded path below never
    // passes through `develop_color_into`.
    check_colour_required_processing(sensor)?;
    if threads <= 1 {
        return develop_color_into_with_threads(sensor, src, dst, 1);
    }
    // A warp the colour develop applies runs the warped body's band driver
    // (`SPEC-109`, `DEC-093`), after the single-thread entry's own checks, in
    // its order.
    if colour_warp_applies(sensor) {
        return develop_color_into_with_threads(sensor, src, dst, threads);
    }
    let Some(plan) = colour_band_plan(sensor, src.len(), dst.len(), threads) else {
        return develop_color_into(sensor, src, dst).map(|()| None);
    };
    // The single-thread sink's arithmetic, the same function (`develop_color_into`).
    develop_color_bands(sensor, src, dst, threads, &plan, store_u16).map(|()| None)
}

/// [`develop_color_f32_into`] with opt-in output-row-band parallelism
/// (`SPEC-051`, `DEC-044`) — exactly `to_linear_f32_into(develop_color_into_threaded(..))`,
/// bit for bit, and so exactly [`develop_color_f32_into`].
///
/// Same banding as [`develop_color_into_threaded`]: `threads <= 1` is a straight
/// call to [`develop_color_f32_into`]; orientations 1–4 are threaded over
/// disjoint output row bands; the 90° rotations (5–8) fall back to
/// [`develop_color_f32_into`]; a mandatory first `WarpRectilinear` is threaded
/// over bands of crop rows, each with its own camera-row ring (`SPEC-109`,
/// `DEC-093`), every orientation included.
///
/// # Errors
///
/// Exactly [`develop_color_f32_into`]'s, in the same order, including
/// [`Error::InvalidLevels`] (`W ≤ B`, `DEC-070` §3), refused on the calling
/// thread before any write.
///
/// Never panics.
pub fn develop_color_f32_into_threaded(
    sensor: &Sensor,
    src: &[u16],
    dst: &mut [f32],
    threads: usize,
) -> Result<(), Error> {
    develop_color_f32_into_threaded_bands(sensor, src, dst, threads).map(|_| ())
}

/// [`develop_color_f32_into_threaded`]'s body, returning the warped body's
/// report as [`develop_color_into_threaded_bands`] does (`SPEC-109` AC1).
fn develop_color_f32_into_threaded_bands(
    sensor: &Sensor,
    src: &[u16],
    dst: &mut [f32],
    threads: usize,
) -> Result<Option<WarpedBands>, Error> {
    // Its own door, so its own check (`SPEC-054`), as in
    // `develop_color_into_threaded`.
    check_colour_required_processing(sensor)?;
    if threads <= 1 {
        return develop_color_f32_into_with_threads(sensor, src, dst, 1);
    }
    // As in `develop_color_into_threaded` (`SPEC-109`, `DEC-093`).
    if colour_warp_applies(sensor) {
        return develop_color_f32_into_with_threads(sensor, src, dst, threads);
    }
    let Some(plan) = colour_band_plan(sensor, src.len(), dst.len(), threads) else {
        return develop_color_f32_into(sensor, src, dst).map(|()| None);
    };
    // The single-thread sink's quantise-then-divide, the same function
    // (`develop_color_f32_into`).
    develop_color_bands(sensor, src, dst, threads, &plan, store_f32_quantised).map(|()| None)
}

/// The colour path's required-processing check (`SPEC-054`, `DEC-049`): it
/// applies `OpcodeList1`'s first `FixBadPixelsConstant` (`SPEC-098`,
/// `DEC-086`), every `OpcodeList2` `GainMap` (`SPEC-059`, `DEC-069`) and
/// `OpcodeList3`'s first `WarpRectilinear` (`SPEC-100`, `DEC-088`) and nothing
/// else, so any other mandatory opcode in any list is refused. Every
/// developed colour entry calls this first, before any allocation or decode.
fn check_colour_required_processing(sensor: &Sensor) -> Result<(), Error> {
    crate::opcode::check_required_processing(sensor, crate::opcode::DevelopPath::Colour)
}

/// The sensor-geometry entries' required-processing check (`SPEC-098`,
/// `DEC-086` item 5): the colour path's, and the first `WarpRectilinear` in
/// `OpcodeList3` is accepted: its per-plane chromatic aberration is applied
/// here when its sets differ (`SPEC-099`, `DEC-087`) and green's lens warp is
/// left to the consumer.
fn check_sensor_geometry_required_processing(sensor: &Sensor) -> Result<(), Error> {
    crate::opcode::check_required_processing(sensor, crate::opcode::DevelopPath::SensorGeometry)
}

/// What a threaded colour develop needs, resolved once before spawning.
struct ColourBandPlan {
    /// The camera → linear-sRGB matrix (the single-thread path's own).
    matrix: [[f64; 3]; 3],
    /// The crop rectangle's rows, in raw-plane coordinates.
    crop_top: usize,
    crop_height: usize,
    /// Orientations 3 and 4: output row `oy` comes from crop row
    /// `crop_height − 1 − oy` (a vertical flip), else from crop row `oy`.
    vertical_flip: bool,
    out_width: usize,
    out_height: usize,
}

/// The [`ColourBandPlan`], or `None` when the input belongs on the single-thread
/// path: anything [`develop_color_into`] would reject (so its typed error comes
/// back unchanged, in its order), a transposing orientation (5–8, `DEC-044`'s
/// fallback), or fewer than two output rows (or threads) to split.
fn colour_band_plan(
    sensor: &Sensor,
    src_len: usize,
    dst_len: usize,
    threads: usize,
) -> Option<ColourBandPlan> {
    check_color_buffers(sensor, src_len, dst_len).ok()?;
    let geometry = resolve_geometry(sensor).ok()?;
    let vertical_flip = match geometry.orientation {
        1 | 2 => false,
        3 | 4 => true,
        _ => return None,
    };
    if !is_supported_bayer(sensor) {
        return None;
    }
    let matrix = build_camera_to_srgb_linear(sensor).ok()?;
    let to_usize = |v: u32| usize::try_from(v).ok();
    let out_height = to_usize(geometry.crop_height)?;
    if core::cmp::min(threads, out_height) < 2 {
        return None;
    }
    Some(ColourBandPlan {
        matrix,
        crop_top: to_usize(geometry.active_top.saturating_add(geometry.crop_origin_y))?,
        crop_height: out_height,
        vertical_flip,
        out_width: to_usize(geometry.crop_width)?,
        out_height,
    })
}

/// Develop a non-transposing colour render over disjoint output row bands
/// (`SPEC-051`, `DEC-044`). Each band works backwards from its output rows to the
/// contiguous source rows that feed them, runs the fused traversal over those
/// rows ([`develop_rows_banded`]), maps each developed pixel through the same
/// `SPEC-050` [`CropScatter`] as the single-thread sink, and `store`s the pixels
/// that land in its own slice. Generic over the output sample so the `u16` and
/// `f32` entries share it; `store` is each entry's single-thread sink arithmetic.
fn develop_color_bands<T, S>(
    sensor: &Sensor,
    src: &[u16],
    dst: &mut [T],
    threads: usize,
    plan: &ColourBandPlan,
    store: S,
) -> Result<(), Error>
where
    T: Send,
    S: Fn(&mut [T; 3], &[[f64; 3]; 3], [u16; 3]) + Sync,
{
    // Resolved once, before any band runs or `dst` is touched (`DEC-068` §2,
    // `DEC-069` §3): a refused pattern or `GainMap` returns here, from the
    // calling thread.
    let levels = resolve_colour_levels(sensor)?;
    let gains = resolve_colour_gain_maps(sensor)?;
    let fix = resolve_colour_bad_pixels(sensor)?;
    with_normalizer!(sensor, src, levels, gains, fix, |normalize| {
        develop_color_bands_with(sensor, &normalize, dst, threads, plan, store)
    })
}

/// [`develop_color_bands`]' body for one resolved normalizer.
fn develop_color_bands_with<T, S, N>(
    sensor: &Sensor,
    normalize: &N,
    dst: &mut [T],
    threads: usize,
    plan: &ColourBandPlan,
    store: S,
) -> Result<(), Error>
where
    T: Send,
    S: Fn(&mut [T; 3], &[[f64; 3]; 3], [u16; 3]) + Sync,
    N: Fn(u32, u32) -> u16 + Sync,
{
    let (triples, _remainder) = dst.as_chunks_mut::<3>();
    run_row_bands(
        triples,
        plan.out_width,
        plan.out_height,
        threads,
        |oy0, oy1, band| {
            // Output rows `oy0..oy1` come from crop rows `oy0..oy1`, or — under a
            // vertical flip — from crop rows `crop_height − oy1 .. crop_height − oy0`.
            let (cy0, cy1) = if plan.vertical_flip {
                (
                    plan.crop_height.saturating_sub(oy1),
                    plan.crop_height.saturating_sub(oy0),
                )
            } else {
                (oy0, oy1)
            };
            let rows = (
                plan.crop_top.saturating_add(cy0),
                plan.crop_top.saturating_add(cy1),
            );
            let first = oy0.saturating_mul(plan.out_width);
            let mut scatter = CropScatter::new(sensor)?;
            develop_rows_banded(sensor, rows, normalize, |pixel, r, g, b| {
                let Some(slot) = scatter.slot_of(pixel) else {
                    return;
                };
                if let Some(out) = slot.checked_sub(first).and_then(|i| band.get_mut(i)) {
                    store(out, &plan.matrix, [r, g, b]);
                }
            })
        },
    )
}

/// Validate a colour develop's buffers against `sensor`, in `develop_into`'s
/// order: `src` is `width·height` ([`Error::ColorSourceWrongLength`]), then the
/// geometry resolves (`resolve_geometry`'s typed `InvalidActiveArea` /
/// `InvalidDefaultCrop` / `UnsupportedOrientation`), then `dst` is
/// `output_dimensions·3` ([`Error::RgbBufferWrongLength`]). Returns the sink's
/// crop/orient map.
fn check_color_buffers(
    sensor: &Sensor,
    src_len: usize,
    dst_len: usize,
) -> Result<CropScatter, Error> {
    let pixels = pixel_count(sensor)?;
    let expected_src = usize::try_from(pixels).unwrap_or(usize::MAX);
    if src_len != expected_src {
        return Err(Error::ColorSourceWrongLength {
            expected: pixels,
            actual: src_len,
        });
    }

    let output = CropScatter::new(sensor)?;
    let rgb_len = u64::from(output.out_width)
        .checked_mul(u64::from(output.out_height))
        .and_then(|v| v.checked_mul(3))
        .ok_or(Error::RgbBufferWrongLength {
            expected: u64::MAX,
            actual: dst_len,
        })?;
    if usize::try_from(rgb_len).ok() != Some(dst_len) {
        return Err(Error::RgbBufferWrongLength {
            expected: rgb_len,
            actual: dst_len,
        });
    }
    Ok(output)
}

/// The colour path's crop + orient scatter (`SPEC-050`, `DEC-043`): maps each
/// developed plane pixel, by its raster index, to its slot in the output — or
/// drops it. It applies the mono path's resolved geometry (`ActiveArea` →
/// `DefaultCrop`, relative to the ActiveArea per `DEC-019` → `Orientation`), so
/// the colour output has [`crate::develop::output_dimensions`]'s shape.
///
/// Every orientation is a flip/transpose of the crop rectangle, so the output
/// index is affine in the crop coordinates: `base + crop_x·step_x +
/// crop_y·step_y`. The three coefficients are read off
/// [`output_coords_from_crop`] once, here, rather than matching the orientation
/// per pixel. The kernel emits each row's pixels together, so the row
/// (`y`, and with it `base + crop_y·step_y`) is re-derived — one `checked_div` —
/// only when the pixel index leaves the current row; any emit order is still
/// correct, a pixel outside the cached row just re-derives it.
struct CropScatter {
    plane_width: usize,
    /// The crop rectangle in raw-plane coordinates: `ActiveArea` origin +
    /// `DefaultCropOrigin`, and `DefaultCropSize`.
    crop_left: usize,
    crop_top: usize,
    crop_width: usize,
    crop_height: usize,
    /// [`crate::develop::output_dimensions`] — the crop, transposed for 5-8.
    out_width: u32,
    out_height: u32,
    /// The affine output-index map (in output pixels, not samples).
    base: i64,
    step_x: i64,
    step_y: i64,
    /// The cached row: plane indices `row_start..row_end`, and its
    /// `base + crop_y·step_y` (`None` when the row is outside the crop).
    row_start: usize,
    row_end: usize,
    row_base: Option<i64>,
}

impl CropScatter {
    fn new(sensor: &Sensor) -> Result<Self, Error> {
        let geometry = resolve_geometry(sensor)?;
        Ok(Self::from_geometry(sensor.width, &geometry))
    }

    /// The scatter for an already-resolved geometry on a plane `plane_width`
    /// wide (`SPEC-093`): the developed mix builds it from the
    /// options-applied geometry, so the framing and `apply_orientation` are the
    /// mono develop's.
    fn from_geometry(plane_width: u32, geometry: &Geometry) -> Self {
        let orientation = geometry.orientation;
        let (crop_width, crop_height) = (geometry.crop_width, geometry.crop_height);
        let (out_width, out_height) = oriented_dimensions(orientation, crop_width, crop_height);

        // The output index of crop pixel (cx, cy), via the inverse orientation map.
        let index_of = |crop_x: u32, crop_y: u32| -> i64 {
            let (out_x, out_y) =
                output_coords_from_crop(orientation, crop_x, crop_y, crop_width, crop_height);
            i64::from(out_y)
                .wrapping_mul(i64::from(out_width))
                .wrapping_add(i64::from(out_x))
        };
        let base = index_of(0, 0);
        // A one-pixel-wide (or -tall) crop never moves along that axis, so its
        // step is irrelevant; 0 keeps it from reading outside the rectangle.
        let step_x = if crop_width > 1 {
            index_of(1, 0).wrapping_sub(base)
        } else {
            0
        };
        let step_y = if crop_height > 1 {
            index_of(0, 1).wrapping_sub(base)
        } else {
            0
        };

        let to_usize = |v: u32| usize::try_from(v).unwrap_or(usize::MAX);
        Self {
            plane_width: to_usize(plane_width),
            // Cannot overflow: `resolve_geometry` proved the crop fits inside
            // the ActiveArea, which fits inside the `u32`-sized plane.
            crop_left: to_usize(geometry.active_left.saturating_add(geometry.crop_origin_x)),
            crop_top: to_usize(geometry.active_top.saturating_add(geometry.crop_origin_y)),
            crop_width: to_usize(crop_width),
            crop_height: to_usize(crop_height),
            out_width,
            out_height,
            base,
            step_x,
            step_y,
            row_start: 0,
            row_end: 0,
            row_base: None,
        }
    }

    /// Re-derive the cached row for `pixel`.
    fn enter_row(&mut self, pixel: usize) {
        let y = pixel.checked_div(self.plane_width).unwrap_or(0);
        self.row_start = y.saturating_mul(self.plane_width);
        self.row_end = self.row_start.saturating_add(self.plane_width);
        self.row_base = y
            .checked_sub(self.crop_top)
            .filter(|crop_y| *crop_y < self.crop_height)
            .and_then(|crop_y| i64::try_from(crop_y).ok())
            .map(|crop_y| self.base.wrapping_add(crop_y.wrapping_mul(self.step_y)));
    }
}

impl PixelSlot for CropScatter {
    /// The output pixel index (into `dst`'s RGB triples) for plane pixel
    /// `pixel = y·width + x`, or `None` if it lies outside the crop rectangle
    /// (the masked border and the non-crop active margin are developed — their
    /// green feeds neighbours — but never written).
    fn slot_of(&mut self, pixel: usize) -> Option<usize> {
        if pixel < self.row_start || pixel >= self.row_end {
            self.enter_row(pixel);
        }
        let row_base = self.row_base?;
        let crop_x = pixel
            .wrapping_sub(self.row_start)
            .checked_sub(self.crop_left)
            .filter(|crop_x| *crop_x < self.crop_width)?;
        let offset = i64::try_from(crop_x).ok()?.wrapping_mul(self.step_x);
        usize::try_from(row_base.wrapping_add(offset)).ok()
    }
}

/// `width·height·3`, the interleaved-RGB sample count, as `u64` — errors (rather
/// than wrapping) if the product overflows, mirroring `demosaic_into`.
fn interleaved_rgb_len(sensor: &Sensor) -> Result<u64, Error> {
    pixel_count(sensor)?
        .checked_mul(3)
        .ok_or(Error::RgbBufferWrongLength {
            expected: u64::MAX,
            actual: 0,
        })
}

/// `width·height`, the mosaic / pixel count, as `u64`.
fn pixel_count(sensor: &Sensor) -> Result<u64, Error> {
    u64::from(sensor.width)
        .checked_mul(u64::from(sensor.height))
        .ok_or(Error::ColorSourceWrongLength {
            expected: u64::MAX,
            actual: 0,
        })
}

/// Build the single camera-linear-RGB → linear-sRGB matrix `M = C · cam2xyz`
/// from `sensor`'s colour metadata (`DEC-033`, `DEC-034`, `DEC-076`):
/// `C = S · B` (committed), and `cam2xyz` from the calibration at the scene
/// weight `g` ([`scene_weight`]), or from illuminant 1 alone when interpolation
/// does not apply. `AnalogBalance` and, under the signature rule,
/// `CameraCalibration1/2` are folded in ([`resolve_calibration`]); an exactly
/// identity calibration takes today's arithmetic, so its output is unchanged
/// to the bit.
///
/// # Errors
///
/// [`Error::MissingColorCalibration`] if `AsShotNeutral` is absent / ill-shaped
/// / non-positive, neither `ForwardMatrix1` nor `ColorMatrix1` is present and
/// well-shaped, a required rational has a zero denominator, an applied
/// calibration or `AnalogBalance` is ill-shaped (`DEC-076` §3), the folded
/// `ColorMatrix` or the calibration `K` is singular, or the ForwardMatrix
/// path's reference neutral has a non-positive component.
fn build_camera_to_srgb_linear(sensor: &Sensor) -> Result<[[f64; 3]; 3], Error> {
    let asn = sensor
        .as_shot_neutral
        .as_ref()
        .ok_or(Error::MissingColorCalibration)?;
    let wb = wb_diagonal(asn)?;

    // `SPEC-034`'s preconditions decide whether the dual-illuminant path runs;
    // that in turn decides whether `CameraCalibration2` is used, and so checked
    // (`DEC-076` §3).
    let dual = dual_illuminant(sensor)?;
    let calibration = resolve_calibration(sensor, dual.is_some())?;

    // The scene weight (`NeutralToXY` to convergence, `DEC-076` §5), found once
    // per image. `None` ⇒ the single-illuminant path.
    let weighted = dual
        .as_ref()
        .and_then(|d| scene_weight(d, &calibration, asn).map(|g| (d, g)));
    let cam2xyz = match weighted {
        Some((d, g)) => cam_to_xyz_interpolated(sensor, &wb, asn, &calibration, d, g)?,
        None => cam_to_xyz_single_illuminant(sensor, &wb, asn, &calibration)?,
    };

    let c = mat_mul(SRGB_FROM_XYZ_D65, BRADFORD_D50_TO_D65);
    Ok(mat_mul(c, cam2xyz))
}

/// The 3×3 identity: an absent `AnalogBalance` or calibration, and the test for
/// "the calibration changes nothing" (`DEC-076` §4).
const IDENTITY: [[f64; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// The camera calibration the develop applies (`DEC-076` §2–3): `AB` as a
/// diagonal, `CC_1`/`CC_2` after the signature rule (the identity when it says
/// no or the tag is absent), and the folded `K_i = AB · CC_i`.
struct Calibration {
    ab: [[f64; 3]; 3],
    cc1: [[f64; 3]; 3],
    cc2: [[f64; 3]; 3],
    k1: [[f64; 3]; 3],
    k2: [[f64; 3]; 3],
}

/// Resolve [`Calibration`] from `sensor` (`DEC-076` §2–3).
///
/// - `AnalogBalance` is not gated: absent is the identity, present must be 3
///   rationals with positive numerators and denominators.
/// - `CameraCalibration1/2` apply only when `CameraCalibrationSignature` equals
///   `ProfileCalibrationSignature`, an absent signature counting as empty.
/// - Every **present** calibration is checked, used or not (`DEC-078` §7.2,
///   `SPEC-089`): it must be 9 rationals with non-zero denominators. Only
///   what is used is applied: `CameraCalibration1` whenever the rule applies,
///   `CameraCalibration2` only when it applies **and** `dual` (the
///   dual-illuminant path runs). Absent or unused, it is the identity.
///
/// Anything else is [`Error::MissingColorCalibration`], before any write.
fn resolve_calibration(sensor: &Sensor, dual: bool) -> Result<Calibration, Error> {
    let ab = match sensor.analog_balance.as_deref() {
        None => IDENTITY,
        Some([r, g, b]) => [
            [positive_rational(r)?, 0.0, 0.0],
            [0.0, positive_rational(g)?, 0.0],
            [0.0, 0.0, positive_rational(b)?],
        ],
        Some(_) => return Err(Error::MissingColorCalibration),
    };
    let camera: &[u8] = sensor
        .camera_calibration_signature
        .as_deref()
        .unwrap_or_default();
    let profile: &[u8] = sensor
        .profile_calibration_signature
        .as_deref()
        .unwrap_or_default();
    let applies = camera == profile;
    // A present calibration is read (and so validated) whether or not it is
    // used: an unusable one is never silently the identity (`DEC-078` §7.2).
    let used = |tag: Option<&Vec<Rational>>, used: bool| -> Result<[[f64; 3]; 3], Error> {
        match tag
            .map(|entries| matrix_from_rationals(entries))
            .transpose()?
        {
            Some(matrix) if used => Ok(matrix),
            _ => Ok(IDENTITY),
        }
    };
    let cc1 = used(sensor.camera_calibration_1.as_ref(), applies)?;
    let cc2 = used(sensor.camera_calibration_2.as_ref(), applies && dual)?;
    Ok(Calibration {
        ab,
        cc1,
        cc2,
        k1: mat_mul(ab, cc1),
        k2: mat_mul(ab, cc2),
    })
}

/// `num/den` for a rational both of whose parts are positive, else
/// [`Error::MissingColorCalibration`] (an `AnalogBalance` gain, `DEC-076` §3).
fn positive_rational(r: &Rational) -> Result<f64, Error> {
    if r.num <= 0 || r.den <= 0 {
        return Err(Error::MissingColorCalibration);
    }
    Ok(f64::from(r.num) / f64::from(r.den))
}

/// The folded `X = K · CM` (`DEC-076` §4), or `CM` itself when `K` is exactly
/// the identity, so an identity calibration is byte-identical to none.
fn fold(k: [[f64; 3]; 3], cm: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    if k == IDENTITY {
        cm
    } else {
        mat_mul(k, cm)
    }
}

/// The single-illuminant `cam2xyz` — illuminant 1 only (`SPEC-033`, `DEC-076`
/// §4): the ForwardMatrix path with `K = AB · CC_1` when `ForwardMatrix1` is
/// present and well-shaped, else `CA · inv(AB · CC_1 · CM_1)`, else
/// [`Error::MissingColorCalibration`]. With an identity calibration this is
/// byte-identical to `SPEC-033` (the regression guard). `CameraCalibration2` is
/// never read here.
fn cam_to_xyz_single_illuminant(
    sensor: &Sensor,
    wb: &[[f64; 3]; 3],
    asn: &[Rational],
    calibration: &Calibration,
) -> Result<[[f64; 3]; 3], Error> {
    if let Some(fm1) = sensor.forward_matrix_1.as_ref() {
        let fm = matrix_from_rationals(fm1)?;
        let k = (calibration.k1 != IDENTITY).then_some(calibration.k1);
        fm_path_cam_to_xyz(fm, wb, asn, k)
    } else if let Some(cm1) = sensor.color_matrix_1.as_ref() {
        let x = fold(calibration.k1, matrix_from_rationals(cm1)?);
        let inv_x = inv(x).ok_or(Error::MissingColorCalibration)?;
        cm_path_cam_to_xyz(&inv_x, asn)
    } else {
        Err(Error::MissingColorCalibration)
    }
}

/// The interpolated `cam2xyz` at a known scene weight `g` (`SPEC-034`,
/// `DEC-076` §4). The **ForwardMatrix path**, `FM(g) = lerp(FM1, FM2, g)` with
/// `K(g) = AB · lerp(CC_1, CC_2, g)`, runs when **both** forward matrices are
/// present; otherwise (one absent) the **ColorMatrix path** inverts the lerp of
/// the folded products, `X(g) = lerp(AB·CC_1·CM_1, AB·CC_2·CM_2, g)` (the SDK's
/// form). A present forward matrix that cannot be read is an error, never a
/// switch to the ColorMatrix path (`DEC-078` §7.2). A singular `X(g)` is
/// [`Error::MissingColorCalibration`].
fn cam_to_xyz_interpolated(
    sensor: &Sensor,
    wb: &[[f64; 3]; 3],
    asn: &[Rational],
    calibration: &Calibration,
    dual: &DualIlluminant,
    g: f64,
) -> Result<[[f64; 3]; 3], Error> {
    let fm1 = sensor
        .forward_matrix_1
        .as_deref()
        .map(matrix_from_rationals)
        .transpose()?;
    let fm2 = sensor
        .forward_matrix_2
        .as_deref()
        .map(matrix_from_rationals)
        .transpose()?;
    if let (Some(f1), Some(f2)) = (fm1, fm2) {
        let fm = lerp_matrix(f1, f2, g);
        let k = if calibration.k1 == IDENTITY && calibration.k2 == IDENTITY {
            None
        } else {
            Some(mat_mul(
                calibration.ab,
                lerp_matrix(calibration.cc1, calibration.cc2, g),
            ))
        };
        return fm_path_cam_to_xyz(fm, wb, asn, k);
    }

    let x = lerp_matrix(
        fold(calibration.k1, dual.cm1),
        fold(calibration.k2, dual.cm2),
        g,
    );
    let inv_x = inv(x).ok_or(Error::MissingColorCalibration)?;
    cm_path_cam_to_xyz(&inv_x, asn)
}

/// `cam2xyz` for the **ForwardMatrix** path (`DEC-076` §4, DNG spec ch. 6).
/// With no calibration (`k` is `None`) it is `DEC-033`'s `FM · D`, `D` built from
/// the `AsShotNeutral` rationals. With a calibration `K` it takes the reference
/// neutral `R = inv(K) · AsShotNeutral` and returns `FM · diag(1/R) · inv(K)`.
///
/// [`Error::MissingColorCalibration`] if `K` is singular or any component of
/// `R` is not positive.
fn fm_path_cam_to_xyz(
    fm: [[f64; 3]; 3],
    wb: &[[f64; 3]; 3],
    asn: &[Rational],
    k: Option<[[f64; 3]; 3]>,
) -> Result<[[f64; 3]; 3], Error> {
    let Some(k) = k else {
        return Ok(mat_mul(fm, *wb));
    };
    let inv_k = inv(k).ok_or(Error::MissingColorCalibration)?;
    let neutral = neutral_vector(asn).ok_or(Error::MissingColorCalibration)?;
    let [r0, r1, r2] = mul_mat_vec(&inv_k, neutral);
    if !(r0 > 0.0 && r1 > 0.0 && r2 > 0.0) {
        return Err(Error::MissingColorCalibration);
    }
    let d = [
        [1.0 / r0, 0.0, 0.0],
        [0.0, 1.0 / r1, 0.0],
        [0.0, 0.0, 1.0 / r2],
    ];
    Ok(mat_mul(fm, mat_mul(d, inv_k)))
}

/// Bradford cone-response matrix (XYZ → sharpened RGB), the `M_A` of the
/// Bradford chromatic-adaptation transform. A committed `f64` constant
/// (`DEC-033`), transcribed once from the standard (Lindbloom / CIE).
const BRADFORD_CONE: [[f64; 3]; 3] = [
    [0.8951, 0.2664, -0.1614],
    [-0.7502, 1.7135, 0.0367],
    [0.0389, -0.0685, 1.0296],
];

/// CIE XYZ of the D50 white (the DNG profile connection space white), `Y = 1`.
const D50_WHITE: [f64; 3] = [0.96422, 1.0, 0.82521];

/// `cam2xyz` for the **ColorMatrix** path: `CA(W → D50) · inv(CM)`, where the
/// scene white is `W = inv(CM) · AsShotNeutral` (DNG spec ch. 6, "Mapping Camera
/// Color Space to CIE XYZ Space"). `ColorMatrix` maps XYZ **under the
/// calibration illuminant** to camera values, so `inv(CM)` already yields XYZ
/// of the scene as lit; no white-balance diagonal `D` may be applied (it would
/// count white balance twice and tint neutral magenta). Instead the scene white
/// is Bradford-adapted to D50, so a raw neutral `c = AsShotNeutral` lands on D50
/// white (`Y = 1`), which the committed `C = S · B` maps to linear sRGB
/// `(1, 1, 1)`. Basic `f64` ops only (`DEC-033`): the cone matrix, its inverse
/// and a diagonal of ratios.
///
/// [`Error::MissingColorCalibration`] if the neutral is malformed, or the white
/// is degenerate (non-positive cone responses) or the cone matrix fails to invert.
fn cm_path_cam_to_xyz(inv_cm: &[[f64; 3]; 3], asn: &[Rational]) -> Result<[[f64; 3]; 3], Error> {
    let neutral = neutral_vector(asn).ok_or(Error::MissingColorCalibration)?;
    let white = mul_mat_vec(inv_cm, neutral);
    let rho_src = mul_mat_vec(&BRADFORD_CONE, white);
    let rho_dst = mul_mat_vec(&BRADFORD_CONE, D50_WHITE);
    if !(rho_src[0] > 0.0 && rho_src[1] > 0.0 && rho_src[2] > 0.0) {
        return Err(Error::MissingColorCalibration);
    }
    let scale = [
        [rho_dst[0] / rho_src[0], 0.0, 0.0],
        [0.0, rho_dst[1] / rho_src[1], 0.0],
        [0.0, 0.0, rho_dst[2] / rho_src[2]],
    ];
    let cone_inv = inv(BRADFORD_CONE).ok_or(Error::MissingColorCalibration)?;
    let ca = mat_mul(cone_inv, mat_mul(scale, BRADFORD_CONE));
    Ok(mat_mul(ca, *inv_cm))
}

/// What the dual-illuminant path needs (`SPEC-034`): both `ColorMatrix`es and
/// the reciprocal-temperature blend's constants.
struct DualIlluminant {
    cm1: [[f64; 3]; 3],
    cm2: [[f64; 3]; 3],
    /// `1/T1`.
    inv_t1: f64,
    /// `1/T1 − 1/T2`, never zero.
    denom: f64,
}

/// The dual-illuminant preconditions (`DEC-034`): `Ok(Some(_))` when
/// `ColorMatrix1` **and** `ColorMatrix2` are present, **and** both
/// `CalibrationIlluminant` codes are present and known (in
/// [`ILLUMINANT_CCT`]) with distinct reciprocal temperatures.
///
/// `Ok(None)`, the single-illuminant path, only when a tag is **absent**, a
/// code is unknown, or the temperatures coincide. A **present** `ColorMatrix`
/// that cannot be read is [`Error::MissingColorCalibration`], never the
/// single-illuminant fallback (`DEC-078` §7.2, `SPEC-089`); the sensor reader
/// refuses such a tag first, so this is the second line for a hand-built
/// [`Sensor`].
fn dual_illuminant(sensor: &Sensor) -> Result<Option<DualIlluminant>, Error> {
    let cm1 = sensor
        .color_matrix_1
        .as_deref()
        .map(matrix_from_rationals)
        .transpose()?;
    let cm2 = sensor
        .color_matrix_2
        .as_deref()
        .map(matrix_from_rationals)
        .transpose()?;
    let (Some(cm1), Some(cm2)) = (cm1, cm2) else {
        return Ok(None);
    };
    let known = |code: Option<u32>| code.and_then(cct_of_illuminant);
    let (Some(t1), Some(t2)) = (
        known(sensor.calibration_illuminant_1),
        known(sensor.calibration_illuminant_2),
    ) else {
        return Ok(None);
    };
    let inv_t1 = 1.0 / t1;
    let denom = inv_t1 - 1.0 / t2;
    if denom == 0.0 {
        // `T1 == T2` (or coincident reciprocals): the mired blend is undefined.
        return Ok(None);
    }
    Ok(Some(DualIlluminant {
        cm1,
        cm2,
        inv_t1,
        denom,
    }))
}

/// The D50 chromaticity `NeutralToXY` starts from (`DEC-076` §5).
const D50_XY: (f64, f64) = (0.3457, 0.3585);

/// `NeutralToXY` stops when one pass moves the chromaticity by less than this,
/// `|Δx| + |Δy|` (`DEC-076` §5).
const NEUTRAL_TO_XY_TOLERANCE: f64 = 0.0000001;

/// The most passes `NeutralToXY` runs (`DEC-076` §5).
const NEUTRAL_TO_XY_MAX_PASSES: u32 = 30;

/// The scene interpolation weight `g ∈ [0, 1]` (the weight of illuminant 2) by
/// the DNG `NeutralToXY` method, run to convergence (`DEC-076` §5, which
/// replaces `DEC-034`'s fixed 3 passes), or `None` for the single-illuminant
/// fallback.
///
/// From the D50 chromaticity, each pass takes the McCamy CCT `T` of the
/// current `xy`, the mired weight `g = clamp((1/T1 − 1/T) / (1/T1 − 1/T2), 0, 1)`,
/// and `next = xy(inv(X(g)) · AsShotNeutral)` with `X(g)` the lerp of the folded
/// `AB · CC_i · CM_i`. It stops when `|Δx| + |Δy| < 1e-7`, taking `next`; after
/// 30 passes without converging it takes the midpoint of the last two `xy`. The
/// weight is read at the final `xy`.
///
/// `None` whenever a step is degenerate (a singular `X(g)`, an `xy` with sum
/// ≤ 0, a McCamy zero denominator, a malformed neutral) — never a panic or a
/// NaN. The whole computation is `f64` `+ − × ÷` only (McCamy is a polynomial)
/// and runs once per image, off the per-pixel path.
fn scene_weight(dual: &DualIlluminant, calibration: &Calibration, asn: &[Rational]) -> Option<f64> {
    let neutral = neutral_vector(asn)?;
    let x1 = fold(calibration.k1, dual.cm1);
    let x2 = fold(calibration.k2, dual.cm2);
    let weight_at = |(x, y): (f64, f64)| -> Option<f64> {
        let t = mccamy_cct(x, y)?; // zero denominator → fallback
        Some(((dual.inv_t1 - 1.0 / t) / dual.denom).clamp(0.0, 1.0))
    };

    let mut last = D50_XY;
    for pass in 1..=NEUTRAL_TO_XY_MAX_PASSES {
        let g = weight_at(last)?;
        let inv_x = inv(lerp_matrix(x1, x2, g))?; // singular X(g) → fallback
        let mut next = xyz_to_xy(mul_mat_vec(&inv_x, neutral))?; // sum ≤ 0 → fallback
        if (next.0 - last.0).abs() + (next.1 - last.1).abs() < NEUTRAL_TO_XY_TOLERANCE {
            last = next;
            break;
        }
        if pass == NEUTRAL_TO_XY_MAX_PASSES {
            // Not converged: most likely a two-value oscillation, so settle
            // between the last two estimates.
            next = ((last.0 + next.0) * 0.5, (last.1 + next.1) * 0.5);
        }
        last = next;
    }
    weight_at(last)
}

/// [`scene_weight`] straight from a `Sensor`, as the build finds it: `None`
/// when the dual-illuminant preconditions fail or the calibration is unusable.
#[cfg(test)]
fn interpolation_weight(sensor: &Sensor) -> Option<f64> {
    let dual = dual_illuminant(sensor).ok()??;
    let calibration = resolve_calibration(sensor, true).ok()?;
    scene_weight(&dual, &calibration, sensor.as_shot_neutral.as_ref()?)
}

/// The CCT (kelvin) of a `CalibrationIlluminant` / EXIF `LightSource` code from
/// the committed [`ILLUMINANT_CCT`] table, or `None` for an unrecognised code
/// (which takes the single-illuminant fallback rather than a guessed temperature).
fn cct_of_illuminant(code: u32) -> Option<f64> {
    ILLUMINANT_CCT
        .iter()
        .find(|&&(c, _)| c == code)
        .map(|&(_, t)| t)
}

/// McCamy's cubic CCT from a chromaticity `(x, y)` (`DEC-034`):
/// `n = (x − 0.3320) / (0.1858 − y)`, `T = 449·n³ + 3525·n² + 6823.3·n + 5520.33`.
/// `None` when the denominator `0.1858 − y` is exactly zero (never a divide to
/// `inf`/`NaN`). A polynomial — `n³ = n·n·n`, no `powf` — so it stays `+ − × ÷`
/// only and byte-identical across targets.
fn mccamy_cct(x: f64, y: f64) -> Option<f64> {
    let denom = MCCAMY_EPICENTRE_Y - y;
    if denom == 0.0 {
        return None;
    }
    let n = (x - MCCAMY_EPICENTRE_X) / denom;
    Some(MCCAMY_C3 * n * n * n + MCCAMY_C2 * n * n + MCCAMY_C1 * n + MCCAMY_C0)
}

/// The chromaticity `(x, y) = (X/(X+Y+Z), Y/(X+Y+Z))` of an XYZ triple, or `None`
/// when the sum `X+Y+Z` is non-positive (never a 0-divide).
fn xyz_to_xy(xyz: [f64; 3]) -> Option<(f64, f64)> {
    let [x, y, z] = xyz;
    let sum = x + y + z;
    if sum <= 0.0 {
        return None;
    }
    Some((x / sum, y / sum))
}

/// The element-wise linear interpolation `(1−g)·a + g·b` of two 3×3 matrices,
/// fully unrolled (no indexing). At `g = 0` this is exactly `a` and at `g = 1`
/// exactly `b` (`1.0·x == x`, `0.0·x + x == x` in IEEE), so the endpoints
/// reproduce illuminant 1 / illuminant 2 to the bit.
fn lerp_matrix(a: [[f64; 3]; 3], b: [[f64; 3]; 3], g: f64) -> [[f64; 3]; 3] {
    let [[a00, a01, a02], [a10, a11, a12], [a20, a21, a22]] = a;
    let [[b00, b01, b02], [b10, b11, b12], [b20, b21, b22]] = b;
    let w = 1.0 - g;
    [
        [w * a00 + g * b00, w * a01 + g * b01, w * a02 + g * b02],
        [w * a10 + g * b10, w * a11 + g * b11, w * a12 + g * b12],
        [w * a20 + g * b20, w * a21 + g * b21, w * a22 + g * b22],
    ]
}

/// The matrix-vector product `m · v` of a row-major 3×3 and a 3-vector, each dot
/// summed left to right. Only `f64` `+`/`×` (no FMA), byte-identical across
/// targets (`DEC-033`). Used to map the camera neutral through `inv(CM(g))`.
fn mul_mat_vec(m: &[[f64; 3]; 3], v: [f64; 3]) -> [f64; 3] {
    let [[m00, m01, m02], [m10, m11, m12], [m20, m21, m22]] = *m;
    let [v0, v1, v2] = v;
    [
        m00 * v0 + m01 * v1 + m02 * v2,
        m10 * v0 + m11 * v1 + m12 * v2,
        m20 * v0 + m21 * v1 + m22 * v2,
    ]
}

/// The three `AsShotNeutral` rationals as an `f64` vector `(R, G, B)` — the
/// camera neutral the `NeutralToXY` iteration maps. A length other than 3, or a
/// zero-denominator entry, is `None` (→ the single-illuminant fallback). Unlike
/// [`wb_diagonal`] this does **not** require a positive neutral: the weight
/// iteration only reads the chromaticity, and a non-positive component surfaces
/// later as a degenerate `xy` (sum ≤ 0) → fallback, not here.
fn neutral_vector(asn: &[Rational]) -> Option<[f64; 3]> {
    match asn {
        [r, g, b] => Some([
            rational_to_f64(r).ok()?,
            rational_to_f64(g).ok()?,
            rational_to_f64(b).ok()?,
        ]),
        _ => None,
    }
}

/// The white-balance diagonal `D = diag(1/asn_R, 1/asn_G, 1/asn_B)` from the
/// three positive `AsShotNeutral` rationals. Each diagonal entry is `den/num`
/// (`1 / (num/den)`); a zero numerator or denominator, or a non-positive
/// neutral, is [`Error::MissingColorCalibration`] — never a divide that yields
/// `inf`/`NaN`.
fn wb_diagonal(asn: &[Rational]) -> Result<[[f64; 3]; 3], Error> {
    match asn {
        [r, g, b] => Ok([
            [reciprocal_rational(r)?, 0.0, 0.0],
            [0.0, reciprocal_rational(g)?, 0.0],
            [0.0, 0.0, reciprocal_rational(b)?],
        ]),
        _ => Err(Error::MissingColorCalibration),
    }
}

/// `1 / (num/den) = den/num` for a positive neutral. Requires `num > 0` and
/// `den > 0` (`AsShotNeutral` is a positive rational per DNG); anything else is
/// [`Error::MissingColorCalibration`].
fn reciprocal_rational(r: &Rational) -> Result<f64, Error> {
    if r.num <= 0 || r.den <= 0 {
        return Err(Error::MissingColorCalibration);
    }
    Ok(f64::from(r.den) / f64::from(r.num))
}

/// A row-major 3×3 `f64` matrix from exactly 9 rationals. A length other than 9,
/// or a zero-denominator entry, is [`Error::MissingColorCalibration`] (a matrix
/// that cannot be read is unusable calibration, not a panic).
fn matrix_from_rationals(entries: &[Rational]) -> Result<[[f64; 3]; 3], Error> {
    match entries {
        [a, b, c, d, e, f, g, h, i] => Ok([
            [
                rational_to_f64(a)?,
                rational_to_f64(b)?,
                rational_to_f64(c)?,
            ],
            [
                rational_to_f64(d)?,
                rational_to_f64(e)?,
                rational_to_f64(f)?,
            ],
            [
                rational_to_f64(g)?,
                rational_to_f64(h)?,
                rational_to_f64(i)?,
            ],
        ]),
        _ => Err(Error::MissingColorCalibration),
    }
}

/// `num/den` as `f64`. A zero denominator is [`Error::MissingColorCalibration`]
/// rather than a divide to `inf`/`NaN` (`DEC-030`'s rationals keep `den` verbatim,
/// zero included). `f64::from` is lossless for `i32`.
fn rational_to_f64(r: &Rational) -> Result<f64, Error> {
    if r.den == 0 {
        return Err(Error::MissingColorCalibration);
    }
    Ok(f64::from(r.num) / f64::from(r.den))
}

/// The matrix product `A · B` of two row-major 3×3 `f64` matrices, fully
/// unrolled: `(A·B)[i][j] = Σ_k A[i][k]·B[k][j]`, each dot summed left to right.
/// Only `f64` `+`/`×` (no FMA), so it is byte-identical across targets (`DEC-033`).
fn mat_mul(a: [[f64; 3]; 3], b: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let [[a00, a01, a02], [a10, a11, a12], [a20, a21, a22]] = a;
    let [[b00, b01, b02], [b10, b11, b12], [b20, b21, b22]] = b;
    [
        [
            a00 * b00 + a01 * b10 + a02 * b20,
            a00 * b01 + a01 * b11 + a02 * b21,
            a00 * b02 + a01 * b12 + a02 * b22,
        ],
        [
            a10 * b00 + a11 * b10 + a12 * b20,
            a10 * b01 + a11 * b11 + a12 * b21,
            a10 * b02 + a11 * b12 + a12 * b22,
        ],
        [
            a20 * b00 + a21 * b10 + a22 * b20,
            a20 * b01 + a21 * b11 + a22 * b21,
            a20 * b02 + a21 * b12 + a22 * b22,
        ],
    ]
}

/// The exact 3×3 cofactor inverse in `f64`, or `None` if the matrix is singular
/// (`det == 0.0`). Used for the `ColorMatrix1` path (XYZ→camera inverted to
/// camera→XYZ); a singular `ColorMatrix` surfaces as
/// [`Error::MissingColorCalibration`] in [`build_camera_to_srgb_linear`], never
/// a divide by zero.
fn inv(m: [[f64; 3]; 3]) -> Option<[[f64; 3]; 3]> {
    let [[a, b, c], [d, e, f], [g, h, i]] = m;
    let det = a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g);
    if det == 0.0 {
        return None;
    }
    let inv_det = 1.0 / det;
    Some([
        [
            (e * i - f * h) * inv_det,
            (c * h - b * i) * inv_det,
            (b * f - c * e) * inv_det,
        ],
        [
            (f * g - d * i) * inv_det,
            (a * i - c * g) * inv_det,
            (c * d - a * f) * inv_det,
        ],
        [
            (d * h - e * g) * inv_det,
            (b * g - a * h) * inv_det,
            (a * e - b * d) * inv_det,
        ],
    ])
}

/// Apply a built matrix `m` per pixel over interleaved camera RGB into `dst`
/// (`out_i = Σ_j m[i][j]·cam_j`, then [`quantize`]). The buffers are consumed in
/// lock-step 3-sample chunks, so a length mismatch simply stops at the shorter
/// (the callers validate lengths first); every element written is a clamped,
/// rounded `u16`, never a panic or a NaN.
fn apply_matrix_into(m: &[[f64; 3]; 3], camera_rgb: &[u16], dst: &mut [u16]) {
    let [[m00, m01, m02], [m10, m11, m12], [m20, m21, m22]] = *m;
    let (src_triples, _) = camera_rgb.as_chunks::<3>();
    let (dst_triples, _) = dst.as_chunks_mut::<3>();
    for (&[r, g, b], [out_r, out_g, out_b]) in src_triples.iter().zip(dst_triples.iter_mut()) {
        let rf = f64::from(r);
        let gf = f64::from(g);
        let bf = f64::from(b);
        *out_r = quantize(m00 * rf + m01 * gf + m02 * bf);
        *out_g = quantize(m10 * rf + m11 * gf + m12 * bf);
        *out_b = quantize(m20 * rf + m21 * gf + m22 * bf);
    }
}

/// Clamp a transform result to `[0, 65535]` **before** rounding half up, so the
/// rounding is well-defined and can never leave `u16` range (`DEC-018`): a
/// negative off-gamut mix pins to `0`, an overshoot to `65535`. `(v + 0.5).floor()`
/// on a value already in `[0, 65535]` is in `[0, 65535]`, so the cast cannot
/// truncate — the same `as u16` pattern [`crate::warp`]'s resampler uses.
fn quantize(value: f64) -> u16 {
    let clamped = value.clamp(0.0, 65535.0);
    (clamped + 0.5).floor() as u16
}

/// `OpcodeList2`'s `GainMap`s for this sensor's `ActiveArea`-sized stage 2
/// (`SPEC-059`, `DEC-069` §1), or none. The geometry was already validated by
/// [`check_color_buffers`]; a geometry error here is that same typed error.
fn resolve_colour_gain_maps(sensor: &Sensor) -> Result<GainMaps<'_>, Error> {
    let geometry = resolve_geometry(sensor)?;
    crate::develop::resolve_gain_maps(sensor, geometry.active_width, geometry.active_height)
}

/// `inner` (a level normaliser over raw-plane coordinates) followed by
/// `gains` at stage 2 (`DEC-069` §1): `(x, y)` maps to `(r, c) = (y − top,
/// x − left)` from the `ActiveArea` origin. A read outside the `ActiveArea`
/// (the demosaic's reflected border, or a masked photosite) is not part of
/// stage 2 and is left at its normalised value.
fn gained_normalizer<'a, N>(
    sensor: &Sensor,
    inner: N,
    gains: &'a GainMaps<'a>,
) -> impl Fn(u32, u32) -> u16 + Sync + 'a
where
    N: Fn(u32, u32) -> u16 + Sync + 'a,
{
    let (top, left) = active_area_origin(sensor);
    move |x: u32, y: u32| -> u16 {
        let v = inner(x, y);
        match (y.checked_sub(top), x.checked_sub(left)) {
            // `apply` leaves a sample past the bottom or right edge unchanged.
            (Some(r), Some(c)) => gains.apply(r, c, v),
            _ => v,
        }
    }
}

/// `OpcodeList1`'s first `FixBadPixelsConstant`, resolved once per call for
/// the colour paths (`SPEC-098`, `DEC-086` items 1 to 4), or `None` when the
/// list or the opcode is absent, or when the CFA is not a supported 2×2 Bayer
/// mosaic (the entry then refuses at its own CFA check, which runs before any
/// sample is read).
///
/// Ranks after the levels and the `GainMap`s and before the CFA (`DEC-086`
/// item 7): a malformed first instance is [`Error::MalformedOpcodeParams`]
/// `{ id: 4, .. }` here when it is mandatory. An optional first instance whose
/// block cannot be read is skipped (`SPEC-126`, `DEC-104` items 1 to 3): `None`,
/// nothing applied, and a later well-formed instance does not take over, as no
/// other opcode's block is read at all. `BayerPhase` is parsed (so a malformed
/// block is refused) and not used: the colour comes from `CFAPattern` (item 4).
fn resolve_colour_bad_pixels(sensor: &Sensor) -> Result<Option<CfaBadPixels>, Error> {
    let Some(bytes) = sensor.opcode_list_1.as_deref() else {
        return Ok(None);
    };
    let Some(constant) = crate::opcode::first_fix_bad_pixels_constant_skipping(bytes)? else {
        return Ok(None);
    };
    Ok(CfaBadPixels::new(sensor, constant))
}

/// The colour paths' `FixBadPixelsConstant` kernel (`DEC-086` item 3), applied
/// at the raw read of [`slot_normalizer`] and [`pattern_normalizer`], the only
/// two places the colour path reads `src` (item 2). A pure function of `src`:
/// it reads only unfixed values and writes nothing back, so every traversal
/// (the fused one, the bands and their halos, the threads, the developed mix's
/// strips) sees the same fixed value, and no visiting order changes it.
/// `Copy`, a few words: resolved once, never per pixel.
#[derive(Debug, Clone, Copy)]
pub(crate) struct CfaBadPixels {
    /// `Constant`, compared with each raw sample as a `u32`: one above 65535
    /// matches nothing.
    constant: u32,
    /// The plane's size: a neighbour counts anywhere inside it, the masked
    /// border included (`SPEC-017` rule 1).
    width: u32,
    height: u32,
    /// The `ActiveArea`, clamped to the plane: only a photosite inside it is a
    /// candidate, and its colour is indexed from its origin (`DEC-040`).
    top: u32,
    left: u32,
    bottom: u32,
    right: u32,
    /// Whether each 2×2 slot `(row & 1)·2 + (col & 1)` from the `ActiveArea`
    /// origin is green in `CFAPattern`.
    green: [bool; 4],
}

impl CfaBadPixels {
    /// The kernel for `constant` on `sensor`'s CFA, or `None` when the CFA is
    /// not a supported 2×2 Bayer mosaic.
    fn new(sensor: &Sensor, constant: u32) -> Option<CfaBadPixels> {
        if !is_supported_bayer(sensor) {
            return None;
        }
        let cfa = sensor.color_filter.as_ref()?;
        let mut green = [false; 4];
        for (slot, &colour) in green.iter_mut().zip(cfa.pattern.iter()) {
            *slot = colour == 1;
        }
        let (top, left) = active_area_origin(sensor);
        let (bottom, right) = match sensor.active_area {
            Some(a) => (a.bottom.min(sensor.height), a.right.min(sensor.width)),
            None => (sensor.height, sensor.width),
        };
        Some(CfaBadPixels {
            constant,
            width: sensor.width,
            height: sensor.height,
            top,
            left,
            bottom,
            right,
            green,
        })
    }

    /// The fixed value of the raw sample `v` at `(x, y)`. Not a candidate
    /// (`v` returned) unless `v` equals `Constant` and `(x, y)` is inside the
    /// `ActiveArea`. A green candidate reads its four diagonals, a red or blue
    /// one the four photosites two away on the axes; each neighbour inside the
    /// plane whose **unfixed** value is not `Constant` counts. The result is
    /// `⌊(t + ⌊n/2⌋) / n⌋` for `n` neighbours summing to `t` (the mean rounded
    /// half up), or `v` when `n` is 0. Checked arithmetic only: `n ≤ 4` and
    /// `t ≤ 4·65535`.
    #[inline]
    fn sample(&self, src: &[u16], x: u32, y: u32, v: u16) -> u16 {
        if u32::from(v) != self.constant
            || y < self.top
            || y >= self.bottom
            || x < self.left
            || x >= self.right
        {
            return v;
        }
        let row_odd = y.wrapping_sub(self.top) & 1 == 1;
        let col_odd = x.wrapping_sub(self.left) & 1 == 1;
        let slot = match (row_odd, col_odd) {
            (false, false) => 0,
            (false, true) => 1,
            (true, false) => 2,
            (true, true) => 3,
        };
        let green = self.green.get(slot).copied().unwrap_or(false);
        let offsets: [(i64, i64); 4] = if green {
            [(-1, -1), (1, -1), (-1, 1), (1, 1)]
        } else {
            [(0, -2), (-2, 0), (2, 0), (0, 2)]
        };
        let width = usize::try_from(self.width).unwrap_or(0);
        let (mut n, mut t) = (0u32, 0u32);
        for (dx, dy) in offsets {
            let nx = i64::from(x).checked_add(dx);
            let ny = i64::from(y).checked_add(dy);
            let (Some(nx), Some(ny)) = (nx, ny) else {
                continue;
            };
            let (Ok(nx), Ok(ny)) = (u32::try_from(nx), u32::try_from(ny)) else {
                continue;
            };
            if nx >= self.width || ny >= self.height {
                continue;
            }
            let index = usize::try_from(ny)
                .ok()
                .and_then(|row| row.checked_mul(width))
                .and_then(|base| base.checked_add(usize::try_from(nx).ok()?));
            let Some(&neighbour) = index.and_then(|i| src.get(i)) else {
                continue;
            };
            if u32::from(neighbour) != self.constant {
                n = n.saturating_add(1);
                t = t.saturating_add(u32::from(neighbour));
            }
        }
        match t.checked_add(n / 2).and_then(|sum| sum.checked_div(n)) {
            Some(mean) => u16::try_from(mean).unwrap_or(v),
            None => v,
        }
    }
}

/// The colour path's resolved levels, in one of two shapes (`SPEC-075`,
/// `DEC-068` §2). [`resolve_colour_levels`] resolves them once per develop;
/// each entry point then matches once, builds that shape's normalizer and runs
/// a body generic over it, so no per-pixel branch picks the shape (the mono
/// path's `Blacks` does the same).
#[derive(Clone, Copy)]
enum ColourLevels<'a> {
    /// `BlackLevelRepeatDim` rows and columns each 1 or 2, or no per-position
    /// black: the four `(row_odd, col_odd)` slots' `(black, range)`, for
    /// [`slot_normalizer`]. Every held file. `range` is `W − B`, the same in
    /// every slot (`DEC-070` §1).
    Slots([(u32, u32); 4]),
    /// A larger pattern and its range `W − B`, for [`pattern_normalizer`]'s
    /// per-photosite lookup.
    Pattern(BlackPattern<'a>, u32),
}

/// A black pattern too large for the four-slot table (`DEC-068` §2): `values`
/// is `rows × cols` long (checked by [`black_pattern_dims`]), and `(top, left)`
/// is the `ActiveArea` origin it repeats from (`DEC-040`).
#[derive(Clone, Copy)]
struct BlackPattern<'a> {
    values: &'a [u32],
    rows: u32,
    cols: u32,
    top: u32,
    left: u32,
}

impl BlackPattern<'_> {
    /// The black at raw `(x, y)`, `values[pattern_index(..)]`. The fallback 0
    /// is unreachable: the index is `< rows × cols == values.len()`.
    fn at(&self, x: u32, y: u32) -> u32 {
        pattern_index(x, y, (self.top, self.left), [self.rows, self.cols])
            .and_then(|i| self.values.get(i))
            .copied()
            .unwrap_or(0)
    }
}

/// The `BlackLevel` index of pattern cell `(row, col)` for a `[rows, cols]`
/// repeat (`DEC-061` §3): `(row mod rows) × cols + (col mod cols)`. `None`
/// only for a zero dimension, which [`black_pattern_dims`] refuses first.
fn pattern_cell(row: u32, col: u32, [rows, cols]: [u32; 2]) -> Option<usize> {
    let r = row.checked_rem(rows)?;
    let c = col.checked_rem(cols)?;
    let index = r.checked_mul(cols)?.checked_add(c)?;
    usize::try_from(index).ok()
}

/// The `BlackLevel` index of the photosite at raw `(x, y)`, for a `[rows, cols]`
/// pattern repeating from the `ActiveArea` origin `(top, left)` (`DEC-061` §3,
/// `DEC-068` §2): [`pattern_cell`] of `(y − top) mod rows`, `(x − left) mod
/// cols`. The offsets are taken mod the repeat in `i64` with a Euclidean
/// remainder, so a photosite above or left of the origin (a reflected border
/// read) still lands on its true cell.
fn pattern_index(x: u32, y: u32, (top, left): (u32, u32), dims: [u32; 2]) -> Option<usize> {
    let [rows, cols] = dims;
    let row = i64::from(y)
        .checked_sub(i64::from(top))?
        .checked_rem_euclid(i64::from(rows))?;
    let col = i64::from(x)
        .checked_sub(i64::from(left))?
        .checked_rem_euclid(i64::from(cols))?;
    pattern_cell(u32::try_from(row).ok()?, u32::try_from(col).ok()?, dims)
}

/// Resolve the colour develop's levels once (`SPEC-049`, `DEC-042`; the black
/// rule is `SPEC-075`, `DEC-068` §2).
///
/// - **White**, for every photosite (`DEC-061` §3): the first `white_levels`
///   value, else `white_level`, else `2^BitsPerSample − 1`.
/// - **Black:** `[R, C]` is `BlackLevelRepeatDim`, or `[1, 1]`. An empty
///   `black_levels` gives every photosite `black_level`, else 0. Otherwise
///   `black_levels.len()` must be `R × C`, or this is
///   [`Error::InvalidBlackLevelPattern`] (the check is
///   [`black_pattern_dims`], shared with the mono path). The black at raw
///   `(x, y)` is `black_levels[((y − top) mod R) × C + ((x − left) mod C)]`
///   from the `ActiveArea` origin.
///
/// When `R` and `C` are each 1 or 2, every photosite's black depends only on
/// the parity of its offset from the origin, so the four `(row_odd, col_odd)`
/// slots are filled from that rule and [`slot_normalizer`] runs, the fused
/// path's existing closure. A larger pattern takes [`pattern_normalizer`].
///
/// **The scale (`DEC-070`):** every photosite scales by `W − B`, with `B` the
/// maximum of the blacks the pattern applies, as the DNG specification's
/// Rescaling step defines; each subtracts its own black first. With one black
/// everywhere `B` is that black and the map is `DEC-018`'s.
///
/// **The refusal (`DEC-070` §3, second amendment; `SPEC-080`):** on every
/// branch (the scalar black, the slots, the general pattern), `W ≤ B` is
/// [`Error::InvalidLevels`] reporting `B` and `W`, as the mono path refuses
/// it. Before `SPEC-080` such a plane developed to all zeros.
///
/// Returns before anything is written, so every colour entry point refuses a
/// bad pattern with `dst` untouched.
fn resolve_colour_levels(sensor: &Sensor) -> Result<ColourLevels<'_>, Error> {
    let white_default = max_value_for_bits(sensor.bits_per_sample).unwrap_or(u32::from(u16::MAX));
    let white = sensor
        .white_levels
        .first()
        .copied()
        .or(sensor.white_level)
        .unwrap_or(white_default);
    let values = sensor.black_levels.as_slice();
    if values.is_empty() {
        let black = sensor.black_level.unwrap_or(0);
        let range = colour_range(white, black)?;
        return Ok(ColourLevels::Slots([(black, range); 4]));
    }
    let dims = black_pattern_dims(sensor)?;
    let [rows, cols] = dims;
    if rows <= 2 && cols <= 2 {
        // Slot order is `(row_odd, col_odd)` = (0,0), (0,1), (1,0), (1,1).
        const PARITIES: [(u32, u32); 4] = [(0, 0), (0, 1), (1, 0), (1, 1)];
        let mut blacks = [0u32; 4];
        for (slot, (row_odd, col_odd)) in blacks.iter_mut().zip(PARITIES) {
            *slot = pattern_cell(row_odd, col_odd, dims)
                .and_then(|i| values.get(i))
                .copied()
                .unwrap_or(0);
        }
        // `B` over the blacks the slots apply (`DEC-070` §1): a `[1, 2]` or
        // `[2, 1]` pattern fills all four slots from its two values.
        let max_black = blacks.iter().copied().max().unwrap_or(0);
        let range = colour_range(white, max_black)?;
        return Ok(ColourLevels::Slots(blacks.map(|black| (black, range))));
    }
    // `values` is non-empty here, so the fallback is never taken.
    let max_black = values.iter().copied().max().unwrap_or(0);
    let range = colour_range(white, max_black)?;
    let (top, left) = active_area_origin(sensor);
    Ok(ColourLevels::Pattern(
        BlackPattern {
            values,
            rows,
            cols,
            top,
            left,
        },
        range,
    ))
}

/// The colour plane's range `W − B` (`DEC-070` §1), or
/// [`Error::InvalidLevels`] reporting `B` and `W` when `W ≤ B` (`DEC-070` §3,
/// second amendment), as the mono path's `resolve_levels_with` refuses it.
/// `max_black` is the maximum black the branch applies, never its first.
fn colour_range(white: u32, max_black: u32) -> Result<u32, Error> {
    if white <= max_black {
        return Err(Error::InvalidLevels {
            black_level: max_black,
            white_level: white,
        });
    }
    Ok(white.saturating_sub(max_black))
}

/// The per-cell level-normalize map the fused develop path
/// ([`develop_color_fused`]) fills its rolling row cache from, for a black
/// pattern that fits the four 2×2 slots ([`resolve_colour_levels`]). Given a mosaic
/// cell `(col, row)` — already reflected into range by the demosaic logic — it
/// returns the level-normalized value for that cell: `[black, white] → [0,
/// 65535]` by the cell's slot in `levels`: its own black subtracted, scaled by
/// the plane's `W − B` and clamped per `DEC-018` and `DEC-070`.
///
/// The fuse calls it **once per row** as that row enters the rolling cache (not
/// a full scratch plane, and not re-run per neighbour read), so each sample is
/// normalised exactly once. The four slot `(black, white)` pairs were resolved
/// once by [`resolve_colour_levels`]; this closure does no per-read division to find
/// its slot.
///
/// The 2×2 slot is taken **relative to the `ActiveArea` origin** (`DEC-040`): in
/// DNG the per-slot level pattern starts at the active area, not the plane's
/// top-left, so a file with an odd `ActiveArea.top`/`.left` would otherwise
/// subtract the wrong black at every photosite. The offset form
/// `(row − active_top) & 1` is computed with `wrapping_sub`, panic-free and
/// parity-correct even above/left of the origin (the low bit of a wrapping
/// subtraction is still the true parity); for an even origin — the whole existing
/// corpus — it reduces to `row & 1`, so the goldens are unchanged. The demosaic
/// uses the same origin for the CFA phase.
fn slot_normalizer<'a>(
    sensor: &'a Sensor,
    src: &'a [u16],
    levels: [(u32, u32); 4],
    fix: Option<CfaBadPixels>,
) -> impl Fn(u32, u32) -> u16 + Sync + 'a {
    let width = usize::try_from(sensor.width).unwrap_or(0);
    let (active_top, active_left) = active_area_origin(sensor);
    let active_top = usize::try_from(active_top).unwrap_or(0);
    let active_left = usize::try_from(active_left).unwrap_or(0);

    move |x: u32, y: u32| -> u16 {
        let col = usize::try_from(x).unwrap_or(0);
        let row = usize::try_from(y).unwrap_or(0);
        let row_odd = (row.wrapping_sub(active_top) & 1) == 1;
        let col_odd = (col.wrapping_sub(active_left) & 1) == 1;
        let pos = match (row_odd, col_odd) {
            (false, false) => 0,
            (false, true) => 1,
            (true, false) => 2,
            (true, true) => 3,
        };
        let (black, range) = levels.get(pos).copied().unwrap_or((0, u32::from(u16::MAX)));
        let index = row.checked_mul(width).and_then(|rb| rb.checked_add(col));
        let sample = index.and_then(|i| src.get(i)).copied().unwrap_or(0);
        // `DEC-086` item 2: the fix runs on the raw sample, before the levels.
        let sample = fix.map_or(sample, |f| f.sample(src, x, y, sample));
        normalize_range(sample, black, range)
    }
}

/// [`slot_normalizer`] for a black pattern larger than 2×2 (`DEC-068` §2): the
/// black is looked up per photosite through [`BlackPattern::at`], with no
/// allocation, and `range` is the plane's one `W − B` (`DEC-070`).
fn pattern_normalizer<'a>(
    sensor: &'a Sensor,
    src: &'a [u16],
    pattern: BlackPattern<'a>,
    range: u32,
    fix: Option<CfaBadPixels>,
) -> impl Fn(u32, u32) -> u16 + Sync + 'a {
    let width = usize::try_from(sensor.width).unwrap_or(0);
    move |x: u32, y: u32| -> u16 {
        let col = usize::try_from(x).unwrap_or(0);
        let row = usize::try_from(y).unwrap_or(0);
        let black = pattern.at(x, y);
        let index = row.checked_mul(width).and_then(|rb| rb.checked_add(col));
        let sample = index.and_then(|i| src.get(i)).copied().unwrap_or(0);
        // `DEC-086` item 2: the fix runs on the raw sample, before the levels.
        let sample = fix.map_or(sample, |f| f.sample(src, x, y, sample));
        normalize_range(sample, black, range)
    }
}

/// Map one raw sample through `[black, white] → [0, u16::MAX]`, round to
/// nearest, clamped (`DEC-018`) — the per-channel analogue of
/// [`crate::develop`]'s scalar `normalize`, made total: if `black > white`
/// (malformed) or `black == white` the result is `0` rather than a panic.
/// The develop runs [`normalize_range`] with `W − B` (`DEC-070`); with one
/// black everywhere that is this map exactly, which the unit tests pin.
#[cfg(test)]
fn normalize_sample(sample: u16, black: u32, white: u32) -> u16 {
    let value = u32::from(sample);
    // Clamp without panicking even if `black > white` (`u32::clamp` requires
    // `min <= max`): the normal path has `black <= white` and this is identical.
    let clamped = value.clamp(black.min(white), black.max(white));
    let numerator = u64::from(clamped.saturating_sub(black)).saturating_mul(u64::from(u16::MAX));
    let denominator = u64::from(white.saturating_sub(black));
    let half = denominator.checked_div(2).unwrap_or(0);
    let scaled = numerator
        .checked_add(half)
        .and_then(|v| v.checked_div(denominator))
        .unwrap_or(0);
    u16::try_from(scaled).unwrap_or(u16::MAX)
}

/// `2^bits - 1`, without the panicking `pow`/shift the crate-root lint forbids;
/// `None` if `2^bits` does not fit `u32` (mirrors `develop::max_value_for_bits`).
fn max_value_for_bits(bits: u32) -> Option<u32> {
    2u32.checked_pow(bits)?.checked_sub(1)
}

#[cfg(test)]
#[allow(
    // Unit tests are not a decode path exercised on untrusted input
    // (AGENTS.md §11); the same five lints are allowed here as in the other
    // modules' test blocks and in src/bin/irr.rs.
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;

    /// A 3×3 identity, for round-trip / neutral assertions.
    const IDENTITY: [[f64; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

    /// Apply a matrix to a single camera triple, returning the quantized RGB —
    /// a one-pixel wrapper over `apply_matrix_into`.
    fn apply_one(m: &[[f64; 3]; 3], rgb: [u16; 3]) -> [u16; 3] {
        let mut out = [0u16; 3];
        apply_matrix_into(m, &rgb, &mut out);
        out
    }

    #[test]
    fn apply_matrix_is_bit_exact_for_injected_matrices() {
        // Identity passes the camera triple through unchanged.
        assert_eq!(apply_one(&IDENTITY, [100, 200, 300]), [100, 200, 300]);

        // A diagonal of 0.5 halves each channel, with an exact round-half-up
        // tie: 2001·0.5 = 1000.5 → 1001, 2003·0.5 = 1001.5 → 1002, 5·0.5 = 2.5 → 3.
        let half = [[0.5, 0.0, 0.0], [0.0, 0.5, 0.0], [0.0, 0.0, 0.5]];
        assert_eq!(apply_one(&half, [2001, 2003, 5]), [1001, 1002, 3]);

        // A negative entry can drive a channel below zero → clamps to 0.
        // Row0 = R - G = 100 - 150 = -50 → 0; rows 1/2 are the identity.
        let negative = [[1.0, -1.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        assert_eq!(apply_one(&negative, [100, 150, 7]), [0, 150, 7]);

        // An overshoot clamps to 65535: Row0 = 2·R = 2·40000 = 80000 → 65535.
        let overshoot = [[2.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        assert_eq!(apply_one(&overshoot, [40000, 10, 20]), [65535, 10, 20]);
    }

    #[test]
    fn quantize_clamps_before_rounding() {
        assert_eq!(quantize(-1.0), 0); // negative pins to 0
        assert_eq!(quantize(-0.4), 0);
        assert_eq!(quantize(0.5), 1); // half rounds up
        assert_eq!(quantize(0.4999), 0);
        assert_eq!(quantize(2.5), 3);
        assert_eq!(quantize(2.4999), 2);
        assert_eq!(quantize(65535.0), 65535);
        assert_eq!(quantize(65535.5), 65535); // clamp before +0.5, never 65536
        assert_eq!(quantize(70000.0), 65535); // overshoot pins to 65535
    }

    #[test]
    fn inv_3x3_round_trips_and_flags_singular() {
        // An integer upper-triangular matrix with det = 1: its inverse is the
        // integer matrix [[1,-2,5],[0,1,-4],[0,0,1]], exactly representable, so
        // inv(CM)·CM == I to the bit.
        let cm = [[1.0, 2.0, 3.0], [0.0, 1.0, 4.0], [0.0, 0.0, 1.0]];
        let inverse = inv(cm).expect("non-singular");
        assert_eq!(
            inverse,
            [[1.0, -2.0, 5.0], [0.0, 1.0, -4.0], [0.0, 0.0, 1.0]]
        );
        assert_eq!(mat_mul(inverse, cm), IDENTITY);

        // A singular matrix (row 1 = 2·row 0) has det 0 → None.
        let singular = [[1.0, 2.0, 3.0], [2.0, 4.0, 6.0], [0.0, 0.0, 1.0]];
        assert!(inv(singular).is_none());
    }

    #[test]
    fn build_matrix_matches_independent_rederivation() {
        // The builder must assemble exactly M = C · cam2xyz, C = S · B, with
        // cam2xyz = FM1·D (forward path) or inv(CM1)·D (matrix path). Re-derive
        // each independently and compare to the bit.

        // Forward path: a synthetic FM1 and asn = (1/2, 1/1, 1/2).
        let fm1_entries = matrix_rationals([
            [60000, 30000, 6422],
            [20000, 70000, 10000],
            [10000, 10000, 62521],
        ]);
        let asn = vec![
            Rational { num: 1, den: 2 },
            Rational { num: 1, den: 1 },
            Rational { num: 1, den: 2 },
        ];
        let sensor = color_sensor(ColorMeta {
            forward_matrix_1: Some(fm1_entries.clone()),
            color_matrix_1: None,
            as_shot_neutral: Some(asn.clone()),
        });
        let fm = reference_matrix(&fm1_entries);
        let wb = reference_wb(&asn);
        let c = reference_mat_mul(SRGB_FROM_XYZ_D65, BRADFORD_D50_TO_D65);
        let expected = reference_mat_mul(c, reference_mat_mul(fm, wb));
        assert_eq!(build_camera_to_srgb_linear(&sensor).unwrap(), expected);

        // Matrix path: an invertible CM1 and the same asn, no ForwardMatrix.
        let cm1_entries = matrix_rationals([[10000, 2000, 3000], [0, 10000, 4000], [0, 0, 10000]]);
        let sensor = color_sensor(ColorMeta {
            forward_matrix_1: None,
            color_matrix_1: Some(cm1_entries.clone()),
            as_shot_neutral: Some(asn.clone()),
        });
        // cam2xyz = CA(W→D50) · inv(CM1) with W = inv(CM1)·asn — no `D` (it would
        // double-count white balance). Re-derive CA by explicit Bradford steps.
        let inv_cm = inv(reference_matrix(&cm1_entries)).expect("invertible");
        let asn_v = [0.5, 1.0, 0.5];
        let w = ref_mul_vec(inv_cm, asn_v);
        let (rs, rd) = (
            ref_mul_vec(BRADFORD_CONE, w),
            ref_mul_vec(BRADFORD_CONE, D50_WHITE),
        );
        let scale = [
            [rd[0] / rs[0], 0.0, 0.0],
            [0.0, rd[1] / rs[1], 0.0],
            [0.0, 0.0, rd[2] / rs[2]],
        ];
        let ca = reference_mat_mul(
            inv(BRADFORD_CONE).expect("cone invertible"),
            reference_mat_mul(scale, BRADFORD_CONE),
        );
        let expected = reference_mat_mul(c, reference_mat_mul(ca, inv_cm));
        let built = build_camera_to_srgb_linear(&sensor).unwrap();
        assert_eq!(built, expected);
        // Defining property: a raw neutral develops to linear-sRGB (1, 1, 1).
        for v in ref_mul_vec(built, asn_v) {
            assert!((v - 1.0).abs() < 1e-6, "grey must map to white, got {v}");
        }
    }

    #[test]
    fn missing_or_unusable_calibration_is_a_typed_error() {
        let asn = vec![
            Rational { num: 1, den: 2 },
            Rational { num: 1, den: 1 },
            Rational { num: 1, den: 2 },
        ];

        // No ForwardMatrix and no ColorMatrix.
        let sensor = color_sensor(ColorMeta {
            forward_matrix_1: None,
            color_matrix_1: None,
            as_shot_neutral: Some(asn.clone()),
        });
        assert!(matches!(
            build_camera_to_srgb_linear(&sensor),
            Err(Error::MissingColorCalibration)
        ));

        // No AsShotNeutral.
        let sensor = color_sensor(ColorMeta {
            forward_matrix_1: Some(matrix_rationals([[1, 1, 1]; 3])),
            color_matrix_1: None,
            as_shot_neutral: None,
        });
        assert!(matches!(
            build_camera_to_srgb_linear(&sensor),
            Err(Error::MissingColorCalibration)
        ));

        // A zero-denominator neutral.
        let sensor = color_sensor(ColorMeta {
            forward_matrix_1: Some(matrix_rationals([[1, 1, 1]; 3])),
            color_matrix_1: None,
            as_shot_neutral: Some(vec![
                Rational { num: 1, den: 0 },
                Rational { num: 1, den: 1 },
                Rational { num: 1, den: 1 },
            ]),
        });
        assert!(matches!(
            build_camera_to_srgb_linear(&sensor),
            Err(Error::MissingColorCalibration)
        ));

        // A singular ColorMatrix.
        let sensor = color_sensor(ColorMeta {
            forward_matrix_1: None,
            color_matrix_1: Some(matrix_rationals([
                [10000, 20000, 30000],
                [20000, 40000, 60000],
                [0, 0, 10000],
            ])),
            as_shot_neutral: Some(asn),
        });
        assert!(matches!(
            build_camera_to_srgb_linear(&sensor),
            Err(Error::MissingColorCalibration)
        ));
    }

    // ── test-only reference helpers (independent of the shipped code path) ──

    /// The colour fields a `Sensor` fixture needs for the matrix builder.
    struct ColorMeta {
        forward_matrix_1: Option<Vec<Rational>>,
        color_matrix_1: Option<Vec<Rational>>,
        as_shot_neutral: Option<Vec<Rational>>,
    }

    /// A `Sensor` carrying only colour metadata (everything else absent/empty).
    fn color_sensor(meta: ColorMeta) -> Sensor {
        use crate::ifd::Compression;
        Sensor {
            ifd_index: 0,
            width: 2,
            height: 2,
            bits_per_sample: 16,
            samples_per_pixel: 1,
            photometric: 32803,
            compression: Compression::Uncompressed,
            rows_per_strip: None,
            strip_offsets: vec![],
            strip_byte_counts: vec![],
            tile_width: None,
            tile_length: None,
            tile_offsets: vec![],
            tile_byte_counts: vec![],
            black_level: None,
            white_level: None,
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
            color_matrix_1: meta.color_matrix_1,
            color_matrix_2: None,
            forward_matrix_1: meta.forward_matrix_1,
            forward_matrix_2: None,
            as_shot_neutral: meta.as_shot_neutral,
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

    /// Nine `num/10000` rationals (row-major) from integer numerators.
    fn matrix_rationals(rows: [[i32; 3]; 3]) -> Vec<Rational> {
        let mut out = Vec::with_capacity(9);
        for row in rows {
            for num in row {
                out.push(Rational { num, den: 10000 });
            }
        }
        out
    }

    /// A reference 3×3 `f64` matrix from 9 rationals — a triple-loop, written
    /// separately from `matrix_from_rationals`.
    fn reference_matrix(entries: &[Rational]) -> [[f64; 3]; 3] {
        let mut m = [[0.0f64; 3]; 3];
        for (idx, r) in entries.iter().enumerate() {
            m[idx / 3][idx % 3] = f64::from(r.num) / f64::from(r.den);
        }
        m
    }

    /// A reference WB diagonal from the three neutral rationals.
    fn reference_wb(asn: &[Rational]) -> [[f64; 3]; 3] {
        let mut d = [[0.0f64; 3]; 3];
        for (idx, r) in asn.iter().enumerate().take(3) {
            d[idx][idx] = f64::from(r.den) / f64::from(r.num);
        }
        d
    }

    /// A reference matrix product via the standard i/j/k triple loop with a
    /// zero accumulator. `0.0 + x == x` in IEEE, so this matches
    /// `mat_mul`'s left-to-right unrolled sum to the bit.
    fn reference_mat_mul(a: [[f64; 3]; 3], b: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
        let mut out = [[0.0f64; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                let mut sum = 0.0f64;
                for k in 0..3 {
                    sum += a[i][k] * b[k][j];
                }
                out[i][j] = sum;
            }
        }
        out
    }

    #[test]
    fn reference_mat_mul_agrees_with_mat_mul() {
        // The independent reference must match the shipped `mat_mul` to the bit,
        // so the builder test's expected values are a real cross-check.
        let a = SRGB_FROM_XYZ_D65;
        let b = BRADFORD_D50_TO_D65;
        assert_eq!(reference_mat_mul(a, b), mat_mul(a, b));
    }

    /// `SPEC-075` AC5: the general path's per-photosite index, against a table
    /// written out by hand, for a `[3, 2]` pattern (3 rows, 2 columns) from
    /// the odd origin top 1, left 3. A 3-by-2 pattern has no 2×2 form, so only
    /// the general path can serve it.
    #[test]
    fn general_black_pattern_index_matches_hand_table() {
        // Row y has pattern row (y − 1) mod 3 = 2, 0, 1, 2, 0, 1; column x has
        // pattern column (x − 3) mod 2 = 1, 0, 1, 0. Index = row × 2 + col.
        #[rustfmt::skip]
        const TABLE: [[usize; 4]; 6] = [
            [5, 4, 5, 4],
            [1, 0, 1, 0],
            [3, 2, 3, 2],
            [5, 4, 5, 4],
            [1, 0, 1, 0],
            [3, 2, 3, 2],
        ];
        for (y, row) in TABLE.iter().enumerate() {
            for (x, &want) in row.iter().enumerate() {
                let got = pattern_index(x as u32, y as u32, (1, 3), [3, 2]);
                assert_eq!(got, Some(want), "(x {x}, y {y})");
            }
        }

        // The same through `resolve_colour_levels`: a [3, 2] pattern takes the
        // general path, and each photosite gets its value's black. Each sample
        // is its own black + 1000, so with white 65535 the output is
        // 1000 × 65535 / (65535 − black), rounded half up: a wrong black shows.
        let mut sensor = color_sensor(ColorMeta {
            forward_matrix_1: None,
            color_matrix_1: None,
            as_shot_neutral: None,
        });
        sensor.width = 4;
        sensor.height = 6;
        sensor.white_level = Some(65_535);
        sensor.black_levels = vec![100, 200, 300, 400, 500, 600];
        sensor.black_level = Some(100);
        sensor.black_level_repeat_dim = Some([3, 2]);
        sensor.active_area = Some(crate::ifd::ActiveArea {
            top: 1,
            left: 3,
            bottom: 6,
            right: 4,
        });
        let blacks = [100u16, 200, 300, 400, 500, 600];
        let mut src = vec![0u16; 24];
        for (y, row) in TABLE.iter().enumerate() {
            for (x, &i) in row.iter().enumerate() {
                src[y * 4 + x] = blacks[i] + 1000;
            }
        }
        let Ok(ColourLevels::Pattern(pattern, range)) = resolve_colour_levels(&sensor) else {
            panic!("a [3, 2] pattern must take the general path");
        };
        let normalize = pattern_normalizer(&sensor, &src, pattern, range, None);
        // `DEC-070`: every photosite subtracts its own black but scales by
        // white minus the fixture's largest black, 65535 − 600.
        let max_black = u64::from(*blacks.iter().max().unwrap());
        for (y, row) in TABLE.iter().enumerate() {
            for (x, &i) in row.iter().enumerate() {
                let range = 65_535 - max_black;
                // The sample less the hand table's black for this photosite:
                // 1000, but only if the general path indexed the same cell.
                let shifted = u64::from(src[y * 4 + x]) - u64::from(blacks[i]);
                let want = (shifted * 65_535 + range / 2) / range;
                let got = normalize(x as u32, y as u32);
                assert_eq!(u64::from(got), want, "(x {x}, y {y})");
            }
        }
    }

    /// The 2×2 fast path fills its slots from the same rule: `[1, 2]` and
    /// `[2, 1]` are each one slot away from what the pre-`SPEC-075` slot
    /// lookup gave (`DEC-068` §2).
    #[test]
    fn small_patterns_take_the_slot_path() {
        let mut sensor = color_sensor(ColorMeta {
            forward_matrix_1: None,
            color_matrix_1: None,
            as_shot_neutral: None,
        });
        sensor.black_levels = vec![7, 9];
        for repeat in [[1, 2], [2, 1], [1, 1], [2, 2]] {
            sensor.black_level_repeat_dim = Some(repeat);
            let result = resolve_colour_levels(&sensor);
            match repeat {
                [1, 1] | [2, 2] => assert!(
                    matches!(result, Err(Error::InvalidBlackLevelPattern { .. })),
                    "{repeat:?} with 2 values"
                ),
                _ => assert!(matches!(result, Ok(ColourLevels::Slots(_))), "{repeat:?}"),
            }
        }
    }

    #[test]
    fn normalize_sample_matches_the_scalar_affine_map() {
        // black 100, white 4100 → span 4000; 2100 is the midpoint → 32768.
        assert_eq!(normalize_sample(2100, 100, 4100), 32768);
        assert_eq!(normalize_sample(100, 100, 4100), 0); // at black
        assert_eq!(normalize_sample(4100, 100, 4100), 65535); // at white
        assert_eq!(normalize_sample(50, 100, 4100), 0); // below black clamps
        assert_eq!(normalize_sample(9000, 100, 4100), 65535); // above white clamps
        assert_eq!(normalize_sample(500, 100, 100), 0); // degenerate span, no panic
    }

    /// `SPEC-078` AC1 on the colour normaliser (`DEC-070`): blacks `[2047,
    /// 2047, 2047, 2048]` on `[2, 2]`, white 15000, so `B = 2048` and `W − B =
    /// 12952`. Each `(x, y, sample, black, DEC-070)` row is placed at a
    /// photosite whose slot holds that black; the arithmetic is
    /// `tests/black_normalisation.rs`'s `AC1_ROWS`:
    /// `⌊clamp(v − b, 0, 12952) · 65535 / 12952 + ½⌋`.
    const AC1_COLOUR: [(u32, u32, u16, u32, u16); 6] = [
        (0, 0, 8523, 2047, 32768),  // 6476 of 12952 (today 32765)
        (1, 1, 8524, 2048, 32768),  // 6476 of 12952 on both rules
        (2, 0, 4000, 2047, 9882),   // 1953 of 12952 (today 9881)
        (1, 0, 14999, 2047, 65535), // 12952 of 12952 (today 65530)
        (0, 1, 15000, 2047, 65535), // 12953, clipped at 12952
        (3, 0, 2000, 2047, 0),      // below black
    ];

    /// The AC1 sensor: 4×2, RGGB, the AC1 levels on `[2, 2]` (no
    /// `ActiveArea`, so slot 3 is odd row, odd column), or `blacks` if given.
    fn ac1_colour_sensor(blacks: &[u32]) -> (Sensor, Vec<u16>) {
        let mut sensor = color_sensor(ColorMeta {
            forward_matrix_1: None,
            color_matrix_1: None,
            as_shot_neutral: None,
        });
        sensor.width = 4;
        sensor.height = 2;
        sensor.white_level = Some(15_000);
        sensor.black_levels = blacks.to_vec();
        sensor.black_level_repeat_dim = Some([2, 2]);
        let mut src = vec![5000u16; 8];
        for (x, y, sample, _, _) in AC1_COLOUR {
            src[(y * 4 + x) as usize] = sample;
        }
        (sensor, src)
    }

    #[test]
    fn colour_slots_scale_by_white_minus_the_maximum_black() {
        let (sensor, src) = ac1_colour_sensor(&[2047, 2047, 2047, 2048]);
        let Ok(ColourLevels::Slots(levels)) = resolve_colour_levels(&sensor) else {
            panic!("a [2, 2] pattern takes the slot path");
        };
        assert_eq!(
            levels,
            [(2047, 12952), (2047, 12952), (2047, 12952), (2048, 12952)],
            "every slot scales by W − B"
        );
        let normalize = slot_normalizer(&sensor, &src, levels, None);
        for (x, y, sample, black, want) in AC1_COLOUR {
            assert_eq!(
                normalize(x, y),
                want,
                "sample {sample} at black {black} ({x}, {y})"
            );
        }
    }

    #[test]
    fn colour_general_pattern_scales_by_white_minus_the_maximum_black() {
        // The same 2×2 tiled as a 4×4 pattern takes the general path.
        #[rustfmt::skip]
        let tiled = [
            2047, 2047, 2047, 2047,
            2047, 2048, 2047, 2048,
            2047, 2047, 2047, 2047,
            2047, 2048, 2047, 2048,
        ];
        let (mut sensor, src) = ac1_colour_sensor(&tiled);
        sensor.black_level_repeat_dim = Some([4, 4]);
        let Ok(ColourLevels::Pattern(pattern, range)) = resolve_colour_levels(&sensor) else {
            panic!("a [4, 4] pattern takes the general path");
        };
        assert_eq!(range, 12952, "W − B");
        let normalize = pattern_normalizer(&sensor, &src, pattern, range, None);
        for (x, y, sample, black, want) in AC1_COLOUR {
            assert_eq!(
                normalize(x, y),
                want,
                "sample {sample} at black {black} ({x}, {y})"
            );
        }
    }

    #[test]
    fn colour_uniform_black_is_todays_map() {
        // Black 2047 in every slot: W − B = 12953, `normalize_sample` exactly.
        let (sensor, src) = ac1_colour_sensor(&[2047; 4]);
        let Ok(ColourLevels::Slots(levels)) = resolve_colour_levels(&sensor) else {
            panic!("a [2, 2] pattern takes the slot path");
        };
        let normalize = slot_normalizer(&sensor, &src, levels, None);
        for (x, y, sample, _, _) in AC1_COLOUR {
            assert_eq!(
                normalize(x, y),
                normalize_sample(sample, 2047, 15_000),
                "sample {sample} ({x}, {y})"
            );
        }
        // And an absent `BlackLevel` pattern: the scalar black, today's map.
        let (mut scalar, src) = ac1_colour_sensor(&[]);
        scalar.black_level = Some(2047);
        let Ok(ColourLevels::Slots(levels)) = resolve_colour_levels(&scalar) else {
            panic!("no pattern takes the slot path");
        };
        assert_eq!(levels, [(2047, 12953); 4]);
        let normalize = slot_normalizer(&scalar, &src, levels, None);
        assert_eq!(normalize(0, 0), 32765, "today's value at 8523");
    }

    /// `resolve_colour_levels`' result, required to be exactly
    /// `InvalidLevels { black_level: black, white_level: white }`.
    fn assert_invalid_levels(sensor: &Sensor, black: u32, white: u32, ctx: &str) {
        match resolve_colour_levels(sensor) {
            Err(Error::InvalidLevels {
                black_level,
                white_level,
            }) => assert_eq!((black_level, white_level), (black, white), "{ctx}"),
            Err(other) => panic!("{ctx}: expected InvalidLevels, got {other:?}"),
            Ok(_) => panic!("{ctx}: expected InvalidLevels, got Ok"),
        }
    }

    #[test]
    fn colour_with_no_range_is_refused() {
        // SPEC-080 (DEC-070 §3, second amendment) rewrites SPEC-078's
        // `colour_with_no_range_maps_to_zero_without_panicking`: `W ≤ B` is now
        // `InvalidLevels` reporting `B`, as on the mono path, on every branch.
        //
        // The slot branch, with the old test's fixture: W = B = 15000, at the
        // last index.
        let (sensor, _) = ac1_colour_sensor(&[2047, 2047, 2047, 15_000]);
        assert_invalid_levels(&sensor, 15_000, 15_000, "2x2, W = B, B last");
        // B neither first nor last, and the first black below W.
        let (sensor, _) = ac1_colour_sensor(&[2047, 16_000, 2047, 2047]);
        assert_invalid_levels(&sensor, 16_000, 15_000, "2x2, W < B, B second");
        // A [1, 2] pattern fills the slots from two values.
        let (mut sensor, _) = ac1_colour_sensor(&[2047, 15_000]);
        sensor.black_level_repeat_dim = Some([1, 2]);
        assert_invalid_levels(&sensor, 15_000, 15_000, "[1, 2], W = B");
        // The general branch: a 3x3 pattern, B in the middle.
        let (mut sensor, _) =
            ac1_colour_sensor(&[2047, 2047, 2047, 2047, 15_001, 2047, 2047, 2047, 2047]);
        sensor.black_level_repeat_dim = Some([3, 3]);
        assert_invalid_levels(&sensor, 15_001, 15_000, "[3, 3], W < B, B middle");
        // The scalar branch: no pattern, the scalar black.
        let (mut sensor, _) = ac1_colour_sensor(&[]);
        sensor.black_level = Some(15_000);
        assert_invalid_levels(&sensor, 15_000, 15_000, "scalar, W = B");
        // The colour white is white_levels' first value, not white_level.
        let (mut sensor, _) = ac1_colour_sensor(&[2047, 2047, 2047, 2047]);
        sensor.white_levels = vec![2047, 60_000];
        assert_invalid_levels(&sensor, 2047, 2047, "white_levels first");
    }

    #[test]
    fn colour_one_code_of_range_is_accepted_and_clips_at_white() {
        // W = B + 1 on each branch: Ok, range 1, and a sample at or above W
        // maps to 65535 while one at the black maps to 0.
        let (sensor, src) = ac1_colour_sensor(&[2047, 14_999, 2047, 2047]);
        let Ok(ColourLevels::Slots(levels)) = resolve_colour_levels(&sensor) else {
            panic!("a [2, 2] pattern at W = B + 1 takes the slot path");
        };
        assert_eq!(levels.map(|(_, range)| range), [1; 4], "range W − B");
        // With one code of range, a sample above its own black maps to 65535
        // and one at or below it to 0 (the hand rule; no crate call).
        let blacks = [2047, 14_999, 2047, 2047];
        let expect = |sample: u16, black: u32| if u32::from(sample) > black { 65_535 } else { 0 };
        let normalize = slot_normalizer(&sensor, &src, levels, None);
        for y in 0..2u32 {
            for x in 0..4u32 {
                let sample = src[(y * 4 + x) as usize];
                let black = blacks[((y % 2) * 2 + x % 2) as usize];
                assert_eq!(
                    normalize(x, y),
                    expect(sample, black),
                    "slot: sample {sample} at black {black} ({x}, {y})"
                );
            }
        }
        // A sample of W and of u16::MAX through the slot holding B.
        assert_eq!(normalize_range(15_000, 14_999, 1), 65_535, "W at B");
        assert_eq!(normalize_range(u16::MAX, 14_999, 1), 65_535, "above W");

        #[rustfmt::skip]
        let general = [
            2047, 2047, 2047,
            2047, 14_999, 2047,
            2047, 2047, 2047,
        ];
        let (mut sensor, src) = ac1_colour_sensor(&general);
        sensor.black_level_repeat_dim = Some([3, 3]);
        let Ok(ColourLevels::Pattern(pattern, range)) = resolve_colour_levels(&sensor) else {
            panic!("a [3, 3] pattern at W = B + 1 takes the general path");
        };
        assert_eq!(range, 1, "range W − B");
        let normalize = pattern_normalizer(&sensor, &src, pattern, range, None);
        for y in 0..2u32 {
            for x in 0..4u32 {
                let sample = src[(y * 4 + x) as usize];
                let black = general[((y % 3) * 3 + x % 3) as usize];
                assert_eq!(
                    normalize(x, y),
                    expect(sample, black),
                    "general: sample {sample} at black {black} ({x}, {y})"
                );
            }
        }

        let (mut sensor, _) = ac1_colour_sensor(&[]);
        sensor.black_level = Some(14_999);
        let Ok(ColourLevels::Slots(levels)) = resolve_colour_levels(&sensor) else {
            panic!("no pattern takes the slot path");
        };
        assert_eq!(levels, [(14_999, 1); 4]);
    }

    #[test]
    fn normalize_range_stays_total_at_range_zero() {
        // The refusal sits in the resolvers; the normaliser itself still maps
        // range 0 to 0 without dividing by zero (it also serves the mono path).
        for sample in [0, 1, 2047, 15_000, u16::MAX] {
            for black in [0, 2047, 15_000, u32::MAX] {
                assert_eq!(normalize_range(sample, black, 0), 0, "{sample} at {black}");
            }
        }
    }

    // ── SPEC-034: dual-illuminant interpolation (DNG NeutralToXY + McCamy) ──

    /// EXIF/DNG `CalibrationIlluminant` codes used in the fixtures.
    const ILLUMINANT_A: u32 = 17; // Standard light A → 2856 K
    const ILLUMINANT_D65: u32 = 21; // D65 → 6504 K

    /// A `Sensor` with the full dual-calibration colour metadata (reuses
    /// [`color_sensor`] for the inert fields).
    #[allow(clippy::too_many_arguments)]
    fn dual_sensor(
        color_matrix_1: Option<Vec<Rational>>,
        color_matrix_2: Option<Vec<Rational>>,
        forward_matrix_1: Option<Vec<Rational>>,
        forward_matrix_2: Option<Vec<Rational>>,
        as_shot_neutral: Option<Vec<Rational>>,
        calibration_illuminant_1: Option<u32>,
        calibration_illuminant_2: Option<u32>,
    ) -> Sensor {
        let mut s = color_sensor(ColorMeta {
            forward_matrix_1: None,
            color_matrix_1: None,
            as_shot_neutral,
        });
        s.color_matrix_1 = color_matrix_1;
        s.color_matrix_2 = color_matrix_2;
        s.forward_matrix_1 = forward_matrix_1;
        s.forward_matrix_2 = forward_matrix_2;
        s.calibration_illuminant_1 = calibration_illuminant_1;
        s.calibration_illuminant_2 = calibration_illuminant_2;
        s
    }

    /// The fixture neutral `(1/2, 1/1, 1/2)`.
    fn asn_half_one_half() -> Vec<Rational> {
        vec![
            Rational { num: 1, den: 2 },
            Rational { num: 1, den: 1 },
            Rational { num: 1, den: 2 },
        ]
    }

    /// The fixture `ColorMatrix1` (warm calibration) — `num/10000`. Built so the
    /// neutral maps toward a warm white; invertible.
    fn fixture_cm1() -> Vec<Rational> {
        matrix_rationals([
            [39216, -17647, -39216],
            [-24510, 73529, -100490],
            [-9804, -70588, 259804],
        ])
    }

    /// The fixture `ColorMatrix2` (cool calibration) — `num/10000`; invertible.
    fn fixture_cm2() -> Vec<Rational> {
        matrix_rationals([
            [35893, -13393, -9821],
            [-6071, 41071, -23214],
            [-32143, -17857, 53571],
        ])
    }

    /// A 3×3 identity as `num/10000` rationals (`inv(identity) == identity`).
    fn identity_rationals() -> Vec<Rational> {
        matrix_rationals([[10000, 0, 0], [0, 10000, 0], [0, 0, 10000]])
    }

    // Independent reference transcription of the NeutralToXY weight iteration —
    // triple-loop lerp / mat-vec and a plainly-written McCamy, separate from the
    // shipped unrolled helpers (the genuine cross-check is `tests/color_oracle.rs`
    // + the perturbed-ColorMatrix2 red-proof; these mirror the file's existing
    // in-module reference convention, which reuses the private `inv`).

    fn ref_lerp(a: [[f64; 3]; 3], b: [[f64; 3]; 3], g: f64) -> [[f64; 3]; 3] {
        let mut o = [[0.0f64; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                o[i][j] = (1.0 - g) * a[i][j] + g * b[i][j];
            }
        }
        o
    }

    fn ref_mul_vec(m: [[f64; 3]; 3], v: [f64; 3]) -> [f64; 3] {
        let mut o = [0.0f64; 3];
        for i in 0..3 {
            o[i] = m[i][0] * v[0] + m[i][1] * v[1] + m[i][2] * v[2];
        }
        o
    }

    fn ref_mccamy(x: f64, y: f64) -> f64 {
        let n = (x - 0.3320) / (0.1858 - y);
        449.0 * n * n * n + 3525.0 * n * n + 6823.3 * n + 5520.33
    }

    /// The reference mired weight of illuminant 2 at a chromaticity.
    fn ref_weight_at(xy: (f64, f64), inv_t1: f64, denom: f64) -> f64 {
        ((inv_t1 - 1.0 / ref_mccamy(xy.0, xy.1)) / denom).clamp(0.0, 1.0)
    }

    /// `xy(inv(CM(g)) · neutral)` for the reference.
    fn ref_neutral_xy(
        m1: [[f64; 3]; 3],
        m2: [[f64; 3]; 3],
        neutral: [f64; 3],
        g: f64,
    ) -> (f64, f64) {
        let ic = inv(ref_lerp(m1, m2, g)).expect("reference CM(g) invertible");
        let w = ref_mul_vec(ic, neutral);
        let sum = w[0] + w[1] + w[2];
        (w[0] / sum, w[1] / sum)
    }

    /// A reference NeutralToXY weight from the two ColorMatrices, the neutral,
    /// and the two illuminant CCTs: `passes == None` runs the SDK 1.7.1 loop to
    /// convergence (`DEC-076` §5: from D50, at most 30 passes, `|Δx| + |Δy| <
    /// 1e-7`, else the midpoint of the last two); `Some(3)` runs `DEC-034`'s
    /// superseded fixed 3 passes from `g = 0`, kept as the contrast.
    fn ref_weight(
        cm1: &[Rational],
        cm2: &[Rational],
        asn: &[Rational],
        t1: f64,
        t2: f64,
        passes: Option<u32>,
    ) -> f64 {
        let m1 = reference_matrix(cm1);
        let m2 = reference_matrix(cm2);
        let neutral = [
            f64::from(asn[0].num) / f64::from(asn[0].den),
            f64::from(asn[1].num) / f64::from(asn[1].den),
            f64::from(asn[2].num) / f64::from(asn[2].den),
        ];
        let inv_t1 = 1.0 / t1;
        let denom = inv_t1 - 1.0 / t2;
        if let Some(n) = passes {
            let mut g = 0.0f64;
            for _ in 0..n {
                g = ref_weight_at(ref_neutral_xy(m1, m2, neutral, g), inv_t1, denom);
            }
            return g;
        }
        let mut last = (0.3457, 0.3585);
        for pass in 0..30 {
            let g = ref_weight_at(last, inv_t1, denom);
            let mut next = ref_neutral_xy(m1, m2, neutral, g);
            if (next.0 - last.0).abs() + (next.1 - last.1).abs() < 0.0000001 {
                last = next;
                break;
            }
            if pass == 29 {
                next = ((last.0 + next.0) * 0.5, (last.1 + next.1) * 0.5);
            }
            last = next;
        }
        ref_weight_at(last, inv_t1, denom)
    }

    #[test]
    fn interpolation_weight_matches_dng_neutral_to_xy() {
        let cm1 = fixture_cm1();
        let cm2 = fixture_cm2();
        let asn = asn_half_one_half();
        let sensor = dual_sensor(
            Some(cm1.clone()),
            Some(cm2.clone()),
            None,
            None,
            Some(asn.clone()),
            Some(ILLUMINANT_A),
            Some(ILLUMINANT_D65),
        );

        let g = interpolation_weight(&sensor).expect("dual calibration interpolates");
        let g_ref = ref_weight(&cm1, &cm2, &asn, 2856.0, 6504.0, None);

        // Bit-exact against the independent NeutralToXY re-derivation.
        assert_eq!(
            g, g_ref,
            "the weight must match the independent NeutralToXY reference to the bit"
        );
        // A genuine interior blend — not a trivially-clamped endpoint — and the
        // hand-computed value.
        assert!(g > 0.0 && g < 1.0, "expected an interior weight, got {g}");
        // Re-pinned at SPEC-085 (DEC-076 §5): the converged weight.
        assert!(
            (g - 0.6708871184066116).abs() < 1e-9,
            "weight drifted from the hand-computed value: {g}"
        );
        // The contrast: DEC-034's fixed 3 passes gave SPEC-034's pinned value,
        // which the converged loop is not.
        let g_three = ref_weight(&cm1, &cm2, &asn, 2856.0, 6504.0, Some(3));
        assert!(
            (g_three - 0.5202685520213226).abs() < 1e-9,
            "the 3-pass contrast drifted: {g_three}"
        );
        assert!((g - g_three).abs() > 1e-4);
    }

    #[test]
    fn weight_clamps_outside_the_calibration_range() {
        // Identity ColorMatrices → the neutral maps to itself (as XYZ), so the
        // McCamy CCT is read straight off the neutral's chromaticity and the
        // weight is a single fixed clamp.
        let identity = identity_rationals();

        // A warm neutral (McCamy ≈ 2714 K, cooler than T1 = 2856 K) → g clamps to 0.
        let warm = vec![
            Rational { num: 6, den: 5 }, // 1.2
            Rational { num: 1, den: 1 }, // 1.0
            Rational { num: 3, den: 5 }, // 0.6
        ];
        let sensor = dual_sensor(
            Some(identity.clone()),
            Some(identity.clone()),
            None,
            None,
            Some(warm),
            Some(ILLUMINANT_A),
            Some(ILLUMINANT_D65),
        );
        assert_eq!(
            interpolation_weight(&sensor),
            Some(0.0),
            "a neutral cooler than T1 must clamp to g = 0 (illuminant 1)"
        );

        // A cool neutral (McCamy ≈ 9930 K, hotter than T2 = 6504 K) → g clamps to 1.
        let cool = vec![
            Rational { num: 9, den: 10 }, // 0.9
            Rational { num: 1, den: 1 },  // 1.0
            Rational { num: 7, den: 5 },  // 1.4
        ];
        let sensor = dual_sensor(
            Some(identity.clone()),
            Some(identity),
            None,
            None,
            Some(cool),
            Some(ILLUMINANT_A),
            Some(ILLUMINANT_D65),
        );
        assert_eq!(
            interpolation_weight(&sensor),
            Some(1.0),
            "a neutral hotter than T2 must clamp to g = 1 (illuminant 2)"
        );
    }

    #[test]
    fn mccamy_cct_matches_known_chromaticities() {
        // D65 xy → ≈ 6504 K; D50 xy → ≈ 5003 K (McCamy's own exactness).
        let d65 = mccamy_cct(0.31271, 0.32902).expect("D65 is well-defined");
        assert!((d65 - 6504.0).abs() < 5.0, "D65 McCamy CCT off: {d65}");
        let d50 = mccamy_cct(0.34567, 0.35850).expect("D50 is well-defined");
        assert!((d50 - 5002.0).abs() < 5.0, "D50 McCamy CCT off: {d50}");

        // A zero denominator `0.1858 − y` is guarded (no divide to inf/NaN).
        assert_eq!(mccamy_cct(0.4, 0.1858), None);
    }

    #[test]
    fn interpolation_preconditions_that_fall_back() {
        let cm1 = fixture_cm1();
        let cm2 = fixture_cm2();
        let asn = asn_half_one_half();

        // No ColorMatrix2 → cannot interpolate.
        let no_cm2 = dual_sensor(
            Some(cm1.clone()),
            None,
            None,
            None,
            Some(asn.clone()),
            Some(ILLUMINANT_A),
            Some(ILLUMINANT_D65),
        );
        assert_eq!(interpolation_weight(&no_cm2), None);

        // An unknown CalibrationIlluminant code → cannot interpolate.
        let unknown_illum = dual_sensor(
            Some(cm1.clone()),
            Some(cm2.clone()),
            None,
            None,
            Some(asn.clone()),
            Some(99),
            Some(ILLUMINANT_D65),
        );
        assert_eq!(interpolation_weight(&unknown_illum), None);

        // T1 == T2 (both Standard A) → the mired blend is undefined.
        let same_temp = dual_sensor(
            Some(cm1),
            Some(cm2),
            None,
            None,
            Some(asn),
            Some(ILLUMINANT_A),
            Some(ILLUMINANT_A),
        );
        assert_eq!(interpolation_weight(&same_temp), None);
    }

    #[test]
    fn single_illuminant_build_is_byte_identical_to_spec_033() {
        // A ForwardMatrix1 + ColorMatrix1 sensor with NO ColorMatrix2 falls back
        // to the SPEC-033 illuminant-1 path — byte-identical. Build the SPEC-033
        // result independently (C · FM1 · D) and compare to the bit.
        let fm1 = matrix_rationals([[6000, 3000, 642], [2000, 7000, 1000], [1000, 1000, 6252]]);
        let asn = asn_half_one_half();
        let sensor = dual_sensor(
            Some(fixture_cm1()),
            None, // no CM2 ⇒ fallback
            Some(fm1.clone()),
            None,
            Some(asn.clone()),
            Some(ILLUMINANT_A),
            Some(ILLUMINANT_D65),
        );
        assert_eq!(interpolation_weight(&sensor), None, "no CM2 ⇒ fallback");

        let c = reference_mat_mul(SRGB_FROM_XYZ_D65, BRADFORD_D50_TO_D65);
        let expected = reference_mat_mul(
            c,
            reference_mat_mul(reference_matrix(&fm1), reference_wb(&asn)),
        );
        assert_eq!(
            build_camera_to_srgb_linear(&sensor).unwrap(),
            expected,
            "the single-illuminant fallback must equal SPEC-033's C · FM1 · D to the bit"
        );
    }

    #[test]
    fn degenerate_interpolation_inputs_do_not_panic() {
        let asn = asn_half_one_half();

        // (a) A ColorMatrix2 with a zero-denominator entry is unusable. Before
        //     SPEC-089 that silently fell back to single-illuminant colour via
        //     ForwardMatrix1; DEC-078 §7.2 makes it an error, never a panic.
        let mut bad_cm2 = fixture_cm2();
        bad_cm2[0] = Rational { num: 1, den: 0 };
        let fm1 = matrix_rationals([[6000, 3000, 642], [2000, 7000, 1000], [1000, 1000, 6252]]);
        let sensor = dual_sensor(
            Some(fixture_cm1()),
            Some(bad_cm2),
            Some(fm1),
            None,
            Some(asn.clone()),
            Some(ILLUMINANT_A),
            Some(ILLUMINANT_D65),
        );
        assert_eq!(interpolation_weight(&sensor), None);
        assert!(matches!(
            build_camera_to_srgb_linear(&sensor),
            Err(Error::MissingColorCalibration)
        ));

        // (b) A singular ColorMatrix1 (row 1 = 2·row 0), no ForwardMatrix, with a
        //     present ColorMatrix2 and illuminants. Before SPEC-085 the 3-pass
        //     loop started at g = 0, inverted the singular CM1, fell back and
        //     refused. The converged loop (DEC-076 §5) starts at D50 like the
        //     SDK's, settles at g = 1 and so develops on CM2 alone: the singular
        //     CM1 is never inverted. Approved behaviour change at SPEC-085's
        //     build; whether a singular ColorMatrix_i should refuse even when
        //     unused belongs to SPEC-087. Still never a panic and never a NaN.
        let singular_cm1 =
            matrix_rationals([[10000, 20000, 30000], [20000, 40000, 60000], [0, 0, 10000]]);
        let sensor = dual_sensor(
            Some(singular_cm1),
            Some(fixture_cm2()),
            None,
            None,
            Some(asn),
            Some(ILLUMINANT_A),
            Some(ILLUMINANT_D65),
        );
        assert_eq!(interpolation_weight(&sensor), Some(1.0));
        let built = build_camera_to_srgb_linear(&sensor).expect("develops on CM2 alone");
        assert!(built.iter().flatten().all(|v| v.is_finite()), "{built:?}");

        // (c) The chromaticity guard: a non-positive XYZ sum is None, not a divide.
        assert_eq!(xyz_to_xy([-1.0, 0.0, 0.0]), None);
        assert_eq!(xyz_to_xy([0.0, 0.0, 0.0]), None);
        assert!(xyz_to_xy([0.3, 0.4, 0.3]).is_some());
    }

    // ── SPEC-089 AC4 (DEC-078 §7.2): a present matrix's error propagates ─────
    //
    // Hand-built sensors, bypassing the reader (which refuses these shapes
    // first): the colour code is the second line, and it no longer turns a
    // present matrix it cannot use into a fallback.

    /// `entries` cut to its first eight: the misshapen form of a 3×3 matrix.
    fn eight(entries: Vec<Rational>) -> Vec<Rational> {
        entries.into_iter().take(8).collect()
    }

    #[test]
    fn ac4_dual_illuminant_propagates_a_present_matrix_error() {
        // Both illuminants known and distinct, so only the matrix decides
        // (mutant (d)'s distinguishing fixture).
        let asn = asn_half_one_half();
        let misshapen = dual_sensor(
            Some(fixture_cm1()),
            Some(eight(fixture_cm2())),
            None,
            None,
            Some(asn.clone()),
            Some(ILLUMINANT_A),
            Some(ILLUMINANT_D65),
        );
        assert!(matches!(
            dual_illuminant(&misshapen),
            Err(Error::MissingColorCalibration)
        ));
        assert!(matches!(
            build_camera_to_srgb_linear(&misshapen),
            Err(Error::MissingColorCalibration)
        ));

        // The absent control still takes the single-illuminant path, Ok.
        let absent = dual_sensor(
            Some(fixture_cm1()),
            None,
            None,
            None,
            Some(asn.clone()),
            Some(ILLUMINANT_A),
            Some(ILLUMINANT_D65),
        );
        assert!(matches!(dual_illuminant(&absent), Ok(None)));
        let single = build_camera_to_srgb_linear(&absent).expect("absent CM2 develops");
        // And it is exactly what an unknown illuminant gives (rank 8 keeps its
        // fallback): today's single-illuminant output.
        let unknown = dual_sensor(
            Some(fixture_cm1()),
            Some(fixture_cm2()),
            None,
            None,
            Some(asn),
            Some(ILLUMINANT_A),
            Some(99),
        );
        assert!(matches!(dual_illuminant(&unknown), Ok(None)));
        assert_eq!(build_camera_to_srgb_linear(&unknown).unwrap(), single);
    }

    /// The AC4 `ForwardMatrix1`.
    fn fm1_fixture() -> Vec<Rational> {
        matrix_rationals([[6000, 3000, 642], [2000, 7000, 1000], [1000, 1000, 6252]])
    }

    /// A `ForwardMatrix2` distinct from [`fm1_fixture`], so the ForwardMatrix
    /// path differs from the ColorMatrix path.
    fn fm2_fixture() -> Vec<Rational> {
        matrix_rationals([[6500, 2500, 642], [2500, 6500, 1000], [800, 1200, 6252]])
    }

    #[test]
    fn ac4_forward_matrix_error_propagates() {
        let asn = asn_half_one_half();
        let with_fm2 = |fm2: Option<Vec<Rational>>| {
            dual_sensor(
                Some(fixture_cm1()),
                Some(fixture_cm2()),
                Some(fm1_fixture()),
                fm2,
                Some(asn.clone()),
                Some(ILLUMINANT_A),
                Some(ILLUMINANT_D65),
            )
        };
        // The two valid paths differ, so taking the wrong one would show
        // (mutant (e)'s distinguishing fixture).
        let fm_path = build_camera_to_srgb_linear(&with_fm2(Some(fm2_fixture())))
            .expect("the ForwardMatrix path develops");
        let cm_path =
            build_camera_to_srgb_linear(&with_fm2(None)).expect("the ColorMatrix path develops");
        assert_ne!(fm_path, cm_path);

        // A present, misshapen ForwardMatrix2 is an error, not the ColorMatrix
        // path's output.
        let misshapen = with_fm2(Some(eight(fm2_fixture())));
        assert!(matches!(
            build_camera_to_srgb_linear(&misshapen),
            Err(Error::MissingColorCalibration)
        ));
    }

    #[test]
    fn ac4_unused_calibration_is_validated() {
        // Single-illuminant (one CalibrationIlluminant, no ColorMatrix2), so
        // CameraCalibration2 is never applied (mutant (f)'s distinguishing
        // fixture: on a dual sensor the old code already refused).
        let asn = asn_half_one_half();
        let mut sensor = dual_sensor(
            Some(fixture_cm1()),
            None,
            None,
            None,
            Some(asn),
            Some(ILLUMINANT_A),
            None,
        );
        let control = build_camera_to_srgb_linear(&sensor).expect("no calibration develops");
        assert!(resolve_calibration(&sensor, false).is_ok());

        sensor.camera_calibration_2 = Some(eight(identity_rationals()));
        assert!(matches!(
            resolve_calibration(&sensor, false),
            Err(Error::MissingColorCalibration)
        ));
        assert!(matches!(
            build_camera_to_srgb_linear(&sensor),
            Err(Error::MissingColorCalibration)
        ));

        // A well-formed but unused CameraCalibration2 changes nothing.
        sensor.camera_calibration_2 = Some(matrix_rationals([
            [10500, 0, 0],
            [0, 10000, 0],
            [0, 0, 9500],
        ]));
        assert_eq!(build_camera_to_srgb_linear(&sensor).unwrap(), control);
    }

    /// `SPEC-091` AC5: each `f32` of the sensor-geometry plane is the matrix's
    /// `f64` sum on the demosaiced camera triple, divided by `65535.0` and cast
    /// once, unclamped — recomputed here from `build_camera_to_srgb_linear` and
    /// `demosaic_into`, and compared by bits. The levels are the identity (16
    /// bits, no black, no white), so `demosaic_into`'s camera values are the
    /// fused traversal's. A strong white balance gives negative and over-1.0
    /// values, so a clamp, a quantise or a `/ 65536` cannot pass.
    #[test]
    fn ac5_the_f32_plane_is_the_unquantised_sum() {
        use crate::ifd::Cfa;
        let mut sensor = color_sensor(ColorMeta {
            forward_matrix_1: Some(matrix_rationals([
                [6000, 3000, 642],
                [2000, 7000, 1000],
                [1000, 1000, 6252],
            ])),
            color_matrix_1: None,
            as_shot_neutral: Some(vec![
                Rational { num: 1, den: 3 },
                Rational { num: 1, den: 1 },
                Rational { num: 2, den: 5 },
            ]),
        });
        let (w, h) = (6u32, 5u32);
        sensor.width = w;
        sensor.height = h;
        sensor.color_filter = Some(Cfa {
            repeat_dim: [2, 2],
            pattern: vec![0, 1, 1, 2],
            plane_color: vec![0, 1, 2],
            layout: 1,
        });
        let n = (w * h) as usize;
        let src: Vec<u16> = (0..n).map(|i| ((i * 7919 + 1234) % 65536) as u16).collect();

        let mut camera = vec![0u16; n * 3];
        crate::demosaic::demosaic_into(&sensor, &src, &mut camera).unwrap();
        let m = build_camera_to_srgb_linear(&sensor).unwrap();
        let expected: Vec<u32> = camera
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|&[r, g, b]| {
                let (r, g, b) = (f64::from(r), f64::from(g), f64::from(b));
                m.map(|row| (((row[0] * r + row[1] * g + row[2] * b) / 65535.0) as f32).to_bits())
            })
            .collect();

        let mut plane = vec![0f32; n * 3];
        srgb_linear_plane_f32_into(&sensor, &src, &mut plane).unwrap();
        let got: Vec<u32> = plane.iter().map(|v| v.to_bits()).collect();
        assert_eq!(got, expected);
        assert!(
            plane.iter().any(|&v| v < 0.0),
            "a negative value is exercised"
        );
        assert!(
            plane.iter().any(|&v| v > 1.0),
            "an over-1.0 value is exercised"
        );
    }

    /// `SPEC-091` mutant (k): the unclamped `f32` sink's sums are separate
    /// multiplies and adds, never a fused `mul_add` (`DEC-033`: Rust never
    /// contracts one, and the crate must not call it). On real camera data an
    /// FMA moves the `f64` sum by about one ulp, which the single cast to `f32`
    /// almost always absorbs, so neither AC5 nor the determinism hash can see
    /// it. This injected matrix makes the sum pure rounding error: `0.1·3`
    /// rounds up in `f64` and `−0.3` cancels it, leaving `2^-54` when the
    /// product is rounded first and `2^-55` when it is fused, which the `f32`
    /// keeps apart.
    #[test]
    fn the_f32_sink_never_fuses_a_multiply_and_an_add() {
        let m = [[0.1, -0.3, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let (rf, gf, bf) = (3.0f64, 1.0f64, 0.0f64);
        let separate = ((m[0][0] * rf + m[0][1] * gf + m[0][2] * bf) / 65535.0) as f32;
        let fused = (m[0][0].mul_add(rf, m[0][1] * gf + m[0][2] * bf) / 65535.0) as f32;
        assert_ne!(
            separate.to_bits(),
            fused.to_bits(),
            "the fixture must tell a fused sum from a separate one"
        );
        let mut out = [0f32; 3];
        store_f32_unclamped(&mut out, &m, [3, 1, 0]);
        assert_eq!(
            out[0].to_bits(),
            separate.to_bits(),
            "separate multiply and add"
        );
        assert!(out[0] > 0.0, "the cancellation leaves a positive residue");
    }

    /// `SPEC-091` verify, mutant (k) everywhere: the test above places the
    /// cancellation in channel 0's first term only, so a `mul_add` in channel 1
    /// or 2, or on another term, passes it. Here the inexact product `0.1·3`
    /// sits at every term `j` of every channel `i`, with the cancelling `−0.3`
    /// at each other term `k`, so whichever multiply is fused into an add that
    /// already holds `−0.3`, one case sees `2^-55` instead of `2^-54`.
    #[test]
    fn the_u16_sink_keeps_todays_operation_order() {
        // `SPEC-091` verify: `store_u16` is shared by `develop_color_into` and
        // the plane, so AC1 (plane vs developed image) cannot see a reordered
        // sum: both sides move together. On real data `quantize` almost always
        // absorbs the one-ulp difference, so no hash sees it either. This row
        // sums to just under `2635.5` in today's order `(m0·r + m1·g) + m2·b`
        // and to just over it in every other order, so the round-half-up
        // differs. (Swapping the first two terms is exact, so it is not tested.)
        let row = [1.1f64, 0.3, -0.1];
        let cam = [476u16, 15845, 26416];
        let [r, g, b] = cam.map(f64::from);
        let today = (row[0] * r + row[1] * g) + row[2] * b;
        let reordered = (row[2] * b + row[1] * g) + row[0] * r;
        assert_ne!(
            quantize(today),
            quantize(reordered),
            "the fixture must tell the two orders apart"
        );
        for i in 0..3 {
            let mut m = [[0.0f64; 3]; 3];
            m[i] = row;
            let mut out = [0u16; 3];
            store_u16(&mut out, &m, cam);
            assert_eq!(out[i], quantize(today), "channel {i}");
            assert_eq!(out[i], 2636, "channel {i}");
        }
    }

    #[test]
    fn the_f32_sink_fuses_no_term_of_any_channel() {
        let separate = ((0.1f64 * 3.0 - 0.3) / 65535.0) as f32;
        let fused = (0.1f64.mul_add(3.0, -0.3) / 65535.0) as f32;
        assert_ne!(
            separate.to_bits(),
            fused.to_bits(),
            "the fixture must tell a fused sum from a separate one"
        );
        for i in 0..3 {
            for j in 0..3 {
                for k in (0..3).filter(|&k| k != j) {
                    let mut m = [[0.0f64; 3]; 3];
                    m[i][j] = 0.1;
                    m[i][k] = -0.3;
                    let mut cam = [0u16; 3];
                    cam[j] = 3;
                    cam[k] = 1;
                    let mut out = [f32::NAN; 3];
                    store_f32_unclamped(&mut out, &m, cam);
                    assert_eq!(
                        out[i].to_bits(),
                        separate.to_bits(),
                        "channel {i}: 0.1 at term {j}, -0.3 at term {k}"
                    );
                }
            }
        }
    }

    // ─────────────────────────────────────────────────────────────────────────
    // SPEC-092: the mono mixer's row build and kernel.
    // ─────────────────────────────────────────────────────────────────────────

    /// The kernel's independent oracle (AC1, AC14): `i128`, a division by
    /// `2^37` with `div_euclid` (floor) instead of a shift, so it shares no
    /// code with `mono_mix_pixel`.
    fn mix_oracle(q: &[i32; 3], x: [u16; 3]) -> u16 {
        let (mut p, mut n) = (0i128, 0i128);
        for (&qi, &xi) in q.iter().zip(&x) {
            let t = i128::from(qi) * i128::from(xi);
            if qi >= 0 {
                p += t;
            } else {
                n += t;
            }
        }
        let m = i128::from(*x.iter().max().unwrap());
        let u = (65535 - m).min(8192);
        let num = p * 8192 + n * u + (1i128 << 36);
        num.div_euclid(1i128 << 37).clamp(0, 65535) as u16
    }

    /// The plain fold rounded half up, `clamp(⌊(Σ q_i·x_i + 2^23) / 2^24⌋)`,
    /// in `i128` (AC3, AC6's control).
    fn plain_fold(q: &[i32; 3], x: [u16; 3]) -> u16 {
        let acc: i128 = q
            .iter()
            .zip(&x)
            .map(|(&qi, &xi)| i128::from(qi) * i128::from(xi))
            .sum();
        (acc + (1i128 << 23))
            .div_euclid(1i128 << 24)
            .clamp(0, 65535) as u16
    }

    fn xorshift(state: &mut u32) -> u32 {
        let mut x = *state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        *state = x;
        x
    }

    #[test]
    fn ac3_no_negative_row_is_the_plain_fold() {
        let mut values: Vec<u16> = vec![0, 1, 57342, 57343, 57344, 61439, 65534, 65535];
        let mut state = 0x5092_0003;
        values.extend((0..64).map(|_| (xorshift(&mut state) & 0xffff) as u16));
        let rows: [[i32; 3]; 4] = [
            [9_238_644, 11_642_451, 1_534_676], // Pixel 3a luminance (AC5)
            [6_580_281, 12_748_060, 1_667_508], // Pixel 4a luminance (AC5)
            [21_010, 8_388_347, 14_980_760],    // Pixel 7 Pro ortho (AC5)
            [16_777_216, 0, 33_554_432],        // a zero entry and a weight above one
        ];
        let mut above = 0usize;
        for q in &rows {
            assert!(q.iter().all(|&v| v >= 0), "{q:?} has no negative entry");
            for &r in &values {
                for &g in &values {
                    for &b in &values {
                        let x = [r, g, b];
                        above += usize::from(r.max(g).max(b) >= 57344);
                        assert_eq!(mono_mix_pixel(q, x), plain_fold(q, x), "row {q:?}, x {x:?}");
                    }
                }
            }
        }
        assert!(above > 0, "some x lie above the threshold");
    }

    /// Whether the kernel ever decreases along a saturating ray
    /// `x_i(k) = min(k·c_i, 65535)`, `k` from 0 until every non-zero channel
    /// is white; returns the number of rays that decrease.
    fn decreasing_rays(q: &[i32; 3], mix: impl Fn(&[i32; 3], [u16; 3]) -> u16) -> usize {
        let mut bad = 0;
        for a in (0..=598u32).step_by(2) {
            for b in (0..=598u32).step_by(2) {
                let c = [a, 299, b];
                let cmin = c.iter().copied().filter(|&v| v > 0).min().unwrap();
                let kmax = 65535 / cmin + 1;
                let mut prev = 0u16;
                for k in 0..=kmax {
                    let x = c.map(|ci| (ci * k).min(65535) as u16);
                    let f = mix(q, x);
                    if f < prev {
                        bad += 1;
                        break;
                    }
                    prev = f;
                }
            }
        }
        bad
    }

    #[test]
    fn ac6_the_fade_is_monotone_on_the_saturating_ray_grid() {
        let rows: [(&str, [i32; 3]); 5] = [
            ("Canon luminance", [6_222_052, 14_856_368, -4_008_594]),
            ("Canon ortho", [-3_895_542, 7_681_333, 24_802_109]),
            ("Canon one-hot green", [-8_076_979, 27_606_901, -12_847_745]),
            ("Nikon luminance", [9_666_745, 12_584_293, -2_609_097]),
            ("Pixel 4a one-hot green", [-528_141, 17_561_180, -943_847]),
        ];
        for (name, q) in &rows {
            let bad = decreasing_rays(q, mono_mix_pixel);
            assert_eq!(bad, 0, "{name}: {bad} rays decrease under the fade");
        }
        // The control: the plain fold on the Canon luminance row is not
        // monotone, so the grid can fail.
        let control = decreasing_rays(&rows[0].1, plain_fold);
        eprintln!("AC6 control: the plain fold decreases on {control} of 90000 rays");
        assert!(control > 0, "the grid must catch a non-monotone mix");
    }

    #[test]
    fn ac8_the_fade_starts_after_57343_and_reads_the_largest_channel() {
        let q = [0, 1 << 30, -(1 << 30)];
        assert_eq!(
            mono_mix_pixel(&q, [0, 57343, 57343]),
            0,
            "u = 8192, no fade"
        );
        // Well below the threshold, u stays capped at 8192: the plain fold
        // 2^30·(1000 − 500)/2^24 = 32000. An uncapped u (65535 − m) would
        // weigh the negative term 7.9 times and clamp to 0.
        assert_eq!(
            mono_mix_pixel(&q, [0, 1000, 500]),
            32000,
            "m far below, u = 8192"
        );
        assert_eq!(
            mono_mix_pixel(&q, [0, 57344, 57344]),
            448,
            "u = 8191, one step"
        );
        assert_eq!(
            mono_mix_pixel(&q, [0, 65535, 65535]),
            65535,
            "u = 0, positive terms only, clamped"
        );
        let q = [1 << 22, 1 << 22, -(1 << 22)];
        for (x, want, plain) in [
            ([65535, 1000, 1000], 16634, 16384),
            ([1000, 65535, 1000], 16634, 16384),
            ([1000, 1000, 65535], 500, 0),
        ] {
            assert_eq!(mono_mix_pixel(&q, x), want, "x {x:?}");
            assert_eq!(plain_fold(&q, x), plain, "x {x:?}: the plain fold");
        }
    }

    /// The unfused value of the cancellation `0.1·3 − 0.3`.
    const CANCEL_UNFUSED: f64 = 5.551_115_123_125_783e-17;
    /// The same with the multiply and the add fused.
    const CANCEL_FUSED: f64 = 2.775_557_561_562_891_4e-17;

    #[test]
    fn ac11_the_row_fuses_no_term_of_any_channel() {
        assert_eq!(0.1f64 * 3.0 - 0.3, CANCEL_UNFUSED);
        assert_eq!(0.1f64.mul_add(3.0, -0.3), CANCEL_FUSED);
        for i in 0..3 {
            for j in 0..3 {
                // The cancellation sits on site `j` of column `i`; the
                // partner term carries the −0.3.
                let mut w = [0.0f64; 3];
                let mut m = [[0.0f64; 3]; 3];
                let partner = if j == 0 { 1 } else { 0 };
                w[j] = 0.1;
                w[partner] = 1.0;
                m[j][i] = 3.0;
                m[partner][i] = -0.3;
                let row = fold_mix_row(w, &m);
                // The mutant fusing site `j`, computed here.
                let t = |k: usize| w[k] * m[k][i];
                let mutant = match j {
                    0 => w[0].mul_add(m[0][i], t(1)) + t(2),
                    1 => w[1].mul_add(m[1][i], t(0)) + t(2),
                    _ => w[2].mul_add(m[2][i], t(0) + t(1)),
                };
                assert_eq!(
                    row[i].to_bits(),
                    CANCEL_UNFUSED.to_bits(),
                    "channel {i}, site {j}"
                );
                assert_ne!(
                    mutant.to_bits(),
                    row[i].to_bits(),
                    "channel {i}, site {j}: the fixture must tell a fused site"
                );
                for other in (0..3).filter(|&o| o != i) {
                    assert_eq!(row[other], 0.0, "channel {i}, site {j}: column {other}");
                }
            }
        }
    }

    #[test]
    fn ac11_the_row_keeps_its_summation_order() {
        let e52 = f64::EPSILON; // 2^-52
        let e53 = e52 / 2.0; // 2^-53
                             // (terms, the wrong pairing it catches)
        let cases: [([f64; 3], &str); 2] = [
            ([1.0, e52, e53], "(t0 + t2) + t1"),
            ([e53, e53, 1.0], "(t1 + t2) + t0"),
        ];
        for i in 0..3 {
            for (t, pairing) in cases {
                let mut m = [[0.0f64; 3]; 3];
                for j in 0..3 {
                    m[j][i] = t[j];
                }
                let row = fold_mix_row([1.0; 3], &m);
                let right = (t[0] + t[1]) + t[2];
                let wrong = if pairing.starts_with("(t0") {
                    (t[0] + t[2]) + t[1]
                } else {
                    (t[1] + t[2]) + t[0]
                };
                assert_eq!(row[i].to_bits(), right.to_bits(), "channel {i}, {pairing}");
                assert_ne!(
                    right.to_bits(),
                    wrong.to_bits(),
                    "channel {i}: {pairing} must differ"
                );
            }
        }
        // The hand-derived values.
        assert_eq!((1.0 + e52) + e53, 1.0 + 2.0 * e52);
        assert_eq!((1.0 + e53) + e52, 1.0 + e52);
        assert_eq!((e53 + e53) + 1.0, 1.0 + e52);
        assert_eq!((e53 + 1.0) + e53, 1.0);
    }

    #[test]
    fn ac11_a_weight_converts_by_one_division() {
        let w = weight_to_f64(&Rational { num: 3, den: 10 });
        assert_eq!(w.to_bits(), 0.3f64.to_bits());
        let reciprocal = 3.0 * (1.0f64 / 10.0);
        assert_eq!(reciprocal, 0.300_000_000_000_000_04);
        assert_ne!(
            reciprocal.to_bits(),
            w.to_bits(),
            "the fixture tells the mutant"
        );
    }

    #[test]
    fn ac11_the_row_rounds_half_up() {
        let mut m = IDENTITY;
        m[0][0] = 2.5 / 16_777_216.0;
        assert_eq!(mix_row_of([1.0, 0.0, 0.0], &m).unwrap(), [3, 0, 0]);
        assert_ne!(2.5f64.round_ties_even(), 3.0, "half to even gives 2");
        m[0][0] = -2.5 / 16_777_216.0;
        assert_eq!(mix_row_of([1.0, 0.0, 0.0], &m).unwrap(), [-2, 0, 0]);
        assert_ne!((-2.5f64).round(), -2.0, "half away from zero gives -3");
    }

    #[test]
    fn ac14_no_overflow_at_the_extremes() {
        let rows = [[i32::MAX; 3], [i32::MIN; 3], [i32::MAX, i32::MIN, i32::MAX]];
        let xs = [[65535u16; 3], [65535, 0, 65535], [57344, 57344, 57344]];
        for q in &rows {
            for &x in &xs {
                assert_eq!(mono_mix_pixel(q, x), mix_oracle(q, x), "row {q:?}, x {x:?}");
            }
        }
        assert_eq!(quantize_row_entry(2_147_483_646.5), Some(i32::MAX));
        assert_eq!(quantize_row_entry(-2_147_483_648.5), Some(i32::MIN));
        for t in [
            2_147_483_647.5,
            -2_147_483_649.0,
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
        ] {
            assert_eq!(quantize_row_entry(t), None, "t = {t}");
        }
    }

    #[test]
    fn mono_mix_kernel_matches_the_oracle_on_random_rows() {
        let mut state = 0x5092_0001;
        for _ in 0..20_000 {
            let q = [0; 3].map(|_| (xorshift(&mut state) as i32) >> (xorshift(&mut state) % 8));
            let x = [0; 3].map(|_| {
                let v = xorshift(&mut state);
                if v & 3 == 0 {
                    65535 - (v >> 20) as u16 % 9000
                } else {
                    (v >> 8) as u16
                }
            });
            assert_eq!(
                mono_mix_pixel(&q, x),
                mix_oracle(&q, x),
                "row {q:?}, x {x:?}"
            );
        }
    }

    /// Verify (`SPEC-092`, HANDOFF-203): the public constants describe the
    /// kernel, but the kernel reads private ones, so a change to one side alone
    /// moved no test. Pin each public constant to its designed value and to
    /// the private constant the kernel uses, and check the boundary it names.
    #[test]
    fn the_public_mixer_constants_are_the_kernels() {
        assert_eq!(MONO_MIX_ROW_FRACTION_BITS, 24);
        assert_eq!(MONO_MIX_FADE_WIDTH_BITS, 13);
        assert_eq!(MONO_MIX_FADE_START, 57343);
        assert_eq!((MONO_MIX_BLACK, MONO_MIX_WHITE), (0, 65535));
        assert_eq!(MIX_ROW_SCALE, f64::from(1u32 << MONO_MIX_ROW_FRACTION_BITS));
        assert_eq!(MIX_FADE_WIDTH, 1i64 << MONO_MIX_FADE_WIDTH_BITS);
        assert_eq!(
            MIX_SHIFT,
            MONO_MIX_ROW_FRACTION_BITS + MONO_MIX_FADE_WIDTH_BITS
        );
        assert_eq!(MIX_HALF, 1i64 << (MIX_SHIFT - 1));
        assert_eq!(
            i64::from(MONO_MIX_FADE_START),
            i64::from(MONO_MIX_WHITE) - MIX_FADE_WIDTH
        );
        // The last level with no fade is MONO_MIX_FADE_START, the next fades.
        let q = [0, 1 << 30, -(1 << 30)];
        let t = MONO_MIX_FADE_START;
        assert_eq!(mono_mix_pixel(&q, [0, t, t]), 0);
        assert_ne!(mono_mix_pixel(&q, [0, t + 1, t + 1]), 0);
        // A unit weight on an identity entry is 2^MONO_MIX_ROW_FRACTION_BITS.
        assert_eq!(
            mix_row_of([1.0, 0.0, 0.0], &IDENTITY).unwrap(),
            [1 << MONO_MIX_ROW_FRACTION_BITS, 0, 0]
        );
    }

    /// Verify (`SPEC-092`, HANDOFF-203): the kernel rounds an exact tie up.
    /// Only the local corpus digests saw a round-half-down kernel; these ties
    /// put it in the CI suite. `q = 2^23` on `x = 1` is exactly half a code.
    #[test]
    fn the_kernel_rounds_an_exact_tie_up() {
        assert_eq!(mono_mix_pixel(&[1 << 23, 0, 0], [1, 0, 0]), 1);
        assert_eq!(mono_mix_pixel(&[1 << 23, 0, 0], [3, 0, 0]), 2);
        // With the fade engaged: m = 61439, so u = 4096 and the negative term
        // is weighed by one half. q = [0, 2^24, -2^24] on x = [0, 61439, 61438]
        // is 61439 - 61438/2 = 30720 exactly; x_B = 61437 gives the tie
        // 30720.5, which rounds up to 30721.
        assert_eq!(
            mono_mix_pixel(&[0, 1 << 24, -(1 << 24)], [0, 61439, 61438]),
            30720
        );
        assert_eq!(
            mono_mix_pixel(&[0, 1 << 24, -(1 << 24)], [0, 61439, 61437]),
            30721
        );
        for x in [[1u16, 0, 0], [3, 0, 0]] {
            assert_eq!(
                mono_mix_pixel(&[1 << 23, 0, 0], x),
                mix_oracle(&[1 << 23, 0, 0], x)
            );
        }
    }

    // ── SPEC-099 / DEC-087: the CA step at sensor geometry ──────────────────

    /// A one-`WarpRectilinear` `OpcodeList3` with `sets` (`kr`, no `kt`).
    fn ca_warp_list(sets: &[[f64; 4]]) -> Vec<u8> {
        let mut params = Vec::new();
        params.extend_from_slice(&u32::try_from(sets.len()).unwrap().to_be_bytes());
        for kr in sets {
            for v in kr.iter().chain(&[0.0, 0.0]) {
                params.extend_from_slice(&v.to_be_bytes());
            }
        }
        params.extend_from_slice(&0.5f64.to_be_bytes());
        params.extend_from_slice(&0.5f64.to_be_bytes());
        let mut list = Vec::new();
        for word in [
            1u32,
            1,
            0x0103_0000,
            0,
            u32::try_from(params.len()).unwrap(),
        ] {
            list.extend_from_slice(&word.to_be_bytes());
        }
        list.extend_from_slice(&params);
        list
    }

    const CA_GREEN: [f64; 4] = [1.0, -0.05, -0.05, 0.0];
    const CA_RED: [f64; 4] = [1.08, -0.04, -0.05, 0.01];
    const CA_BLUE: [f64; 4] = [0.94, -0.06, -0.04, 0.0];

    /// A 24×20 RGGB sensor with a colour calibration and `list3`.
    fn ca_sensor(list3: Vec<u8>) -> Sensor {
        use crate::ifd::Cfa;
        let mut sensor = color_sensor(ColorMeta {
            forward_matrix_1: Some(matrix_rationals([
                [6000, 3000, 642],
                [2000, 7000, 1000],
                [1000, 1000, 6252],
            ])),
            color_matrix_1: None,
            as_shot_neutral: Some(vec![
                Rational { num: 1, den: 2 },
                Rational { num: 1, den: 1 },
                Rational { num: 1, den: 2 },
            ]),
        });
        sensor.width = 24;
        sensor.height = 20;
        sensor.color_filter = Some(Cfa {
            repeat_dim: [2, 2],
            pattern: vec![0, 1, 1, 2],
            plane_color: vec![0, 1, 2],
            layout: 1,
        });
        sensor.opcode_list_3 = Some(list3);
        sensor.opcode_lists[2] = true;
        sensor
    }

    fn ca_src() -> Vec<u16> {
        (0..24u32 * 20)
            .map(|i| u16::try_from((i * 7919 + 1234) % 50000 + 3000).unwrap())
            .collect()
    }

    /// Rule-clause map, DEC-087 item 2: a plane whose set equals green's is
    /// not resampled, and with both equal no step (and no ring) is built.
    #[test]
    fn ca_equal_sets_build_no_step() {
        let none = |sets: &[[f64; 4]]| {
            resolve_chromatic_shift(&ca_sensor(ca_warp_list(sets)))
                .unwrap()
                .is_none()
        };
        assert!(none(&[CA_GREEN, CA_GREEN, CA_GREEN]), "identical sets");
        assert!(none(&[CA_RED]), "N = 1");
        assert!(!none(&[CA_RED, CA_GREEN, CA_BLUE]), "differing sets");
        // Only red differs: blue is not resampled.
        let shift =
            resolve_chromatic_shift(&ca_sensor(ca_warp_list(&[CA_RED, CA_GREEN, CA_GREEN])))
                .unwrap()
                .unwrap();
        assert!(shift.value(0, 5, 5, |_, _| 9).is_some(), "red resampled");
        assert_eq!(shift.value(2, 5, 5, |_, _| 9), None, "blue not resampled");
        let shift =
            resolve_chromatic_shift(&ca_sensor(ca_warp_list(&[CA_GREEN, CA_GREEN, CA_BLUE])))
                .unwrap()
                .unwrap();
        assert_eq!(shift.value(0, 5, 5, |_, _| 9), None, "red not resampled");
        assert!(shift.value(2, 5, 5, |_, _| 9).is_some(), "blue resampled");
    }

    /// SPEC-099 AC4: the `u16`, unclamped `f32` and mono stores all read the
    /// one corrected camera triple. The triple is captured through the same
    /// body with a store that writes the camera triple itself.
    #[test]
    fn ac4_every_store_sees_the_corrected_triple() {
        let sensor = ca_sensor(ca_warp_list(&[CA_RED, CA_GREEN, CA_BLUE]));
        let src = ca_src();
        let n = 24 * 20;
        let capture = |out: &mut [u16; 3], _: &(), rgb: [u16; 3]| *out = rgb;
        let mut triples = vec![0u16; n * 3];
        srgb_linear_plane(
            &sensor,
            &src,
            &mut triples,
            PlaneSamples::Rgb,
            || Ok(()),
            capture,
        )
        .unwrap();
        // The captured triple is CA-corrected: green is the demosaic's, red and
        // blue moved.
        let mut camera = vec![0u16; n * 3];
        let mut plain = sensor.clone();
        plain.opcode_list_3 = None;
        plain.opcode_lists[2] = false;
        crate::demosaic::demosaic_into(&plain, &src, &mut camera).unwrap();
        let (t, c) = (triples.as_chunks::<3>().0, camera.as_chunks::<3>().0);
        assert!(
            t.iter().zip(c).all(|(a, b)| a[1] == b[1]),
            "green passes through"
        );
        assert!(t.iter().zip(c).any(|(a, b)| a[0] != b[0]), "red moved");
        assert!(t.iter().zip(c).any(|(a, b)| a[2] != b[2]), "blue moved");

        let m = build_camera_to_srgb_linear(&sensor).unwrap();
        let mut u16_plane = vec![0u16; n * 3];
        srgb_linear_plane_into(&sensor, &src, &mut u16_plane).unwrap();
        let mut f32_plane = vec![0f32; n * 3];
        srgb_linear_plane_f32_into(&sensor, &src, &mut f32_plane).unwrap();
        let weights = [
            Rational {
                num: 2126,
                den: 10000,
            },
            Rational {
                num: 7152,
                den: 10000,
            },
            Rational {
                num: 722,
                den: 10000,
            },
        ];
        let row = mono_mix_row(&sensor, &weights).unwrap();
        let mut mono = vec![0u16; n];
        mono_mix_plane_into(&sensor, &src, &weights, &mut mono).unwrap();
        for (i, &tri) in t.iter().enumerate() {
            let mut want_u16 = [0u16; 3];
            store_u16(&mut want_u16, &m, tri);
            assert_eq!(u16_plane[i * 3..i * 3 + 3], want_u16, "u16 pixel {i}");
            let mut want_f32 = [0f32; 3];
            store_f32_unclamped(&mut want_f32, &m, tri);
            let got: Vec<u32> = f32_plane[i * 3..i * 3 + 3]
                .iter()
                .map(|v| v.to_bits())
                .collect();
            assert_eq!(got, want_f32.map(f32::to_bits), "f32 pixel {i}");
            assert_eq!(mono[i], mono_mix_pixel(&row, tri), "mono pixel {i}");
        }
    }

    // ── SPEC-112 (DEC-095 items 3 and 4): one band, the column table ────────

    /// SPEC-112 AC4: the mix's rows run as one band. On an 8 × 1,100 plane,
    /// without and with the CA step (`H > 8`), a normaliser that counts its
    /// calls per raw row sees exactly the calls of one band traversal over
    /// rows `start − H .. end + H` (clamped; `H = 0` without the step): no row
    /// outside that band's extent (`BAND_HALO` more each side, the top rounded
    /// down to even) is read, and no row is read more often than one pass
    /// reads it. The band kernel reads a raw sample several times (its
    /// neighbours), so the count is per pass, not one per sample; the 512-row
    /// strips re-developed their halos and counted more.
    #[test]
    fn the_mix_develops_its_rows_in_one_band() {
        use crate::demosaic::BAND_HALO;
        use core::cell::Cell;
        let mut sensor = ca_sensor(ca_warp_list(&[CA_RED, CA_GREEN, CA_BLUE]));
        sensor.width = 8;
        sensor.height = 1100;
        let (w, h) = (8usize, 1100usize);
        let shift = resolve_chromatic_shift(&sensor).unwrap().unwrap();
        let halo = shift.halo();
        assert!(halo > 8, "H = {halo}");
        let geometry = resolve_geometry(&sensor).unwrap();
        let row = mono_mix_row(
            &sensor,
            &[
                Rational { num: 1, den: 3 },
                Rational { num: 1, den: 3 },
                Rational { num: 1, den: 3 },
            ],
        )
        .unwrap();
        let work_len = crate::demosaic::mix_strip_work_len(8, 1100).unwrap() as usize;
        let calls: Vec<Cell<usize>> = (0..h).map(|_| Cell::new(0)).collect();
        let normalize = |x: u32, y: u32| {
            let c = &calls[y as usize];
            c.set(c.get() + 1);
            u16::try_from((x * 7919 + y * 31 + 1234) % 50000 + 3000).unwrap()
        };
        let take = || calls.iter().map(|c| c.replace(0)).collect::<Vec<usize>>();
        // One band over `rows`, the reference.
        let one_pass = |rows: (usize, usize)| {
            let mut work = vec![0u16; work_len];
            develop_rows_banded_in(&sensor, rows, &normalize, &mut work, |_, _, _, _| {}).unwrap();
            take()
        };
        let in_extent = |rows: (usize, usize), y: usize| {
            y >= (rows.0.saturating_sub(BAND_HALO) & !1)
                && y < core::cmp::min(h, rows.1 + BAND_HALO)
        };
        for (start, end) in [(0usize, 1100usize), (3, 1097), (600, 1100), (20, 530)] {
            let mut out = vec![0u16; w * h];
            let mut work = vec![0xA5A5u16; work_len];
            let slots = ActiveWindow::new(sensor.width, &geometry);
            mix_strips_with(
                &sensor,
                &normalize,
                &row,
                (start, end),
                &mut SlotSink {
                    slots,
                    out: &mut out,
                },
                &mut work,
            )
            .unwrap();
            let got = take();
            assert_eq!(got, one_pass((start, end)), "{start}..{end}");
            assert!(got
                .iter()
                .enumerate()
                .all(|(y, &n)| (n > 0) == in_extent((start, end), y)));

            let mut ring = vec![0xA5A5u16; ca_ring_len(halo, sensor.width)];
            let mut columns = vec![0xA5A5u16; 4 * w];
            let ca = MixCa {
                shift: &shift,
                ring: &mut ring,
                columns: &mut columns,
            };
            let slots = ActiveWindow::new(sensor.width, &geometry);
            mix_strips_shifted(
                &sensor,
                &normalize,
                &row,
                (start, end),
                &mut SlotSink {
                    slots,
                    out: &mut out,
                },
                &mut work,
                ca,
            )
            .unwrap();
            let got = take();
            let developed = (start.saturating_sub(halo), core::cmp::min(end + halo, h));
            assert_eq!(got, one_pass(developed), "CA {start}..{end}");
            assert!(got
                .iter()
                .enumerate()
                .all(|(y, &n)| (n > 0) == in_extent(developed, y)));
        }
    }

    /// SPEC-112 verify, AC4 with the CA step at every parity: the band develops
    /// exactly `start − H .. end + H`. AC4's starts all make `start − H` odd or
    /// saturate at 0, where the band's even rounding hides a halo one row
    /// short; here `start` runs over 17 consecutive rows past `H` (both
    /// parities) and `end` over both parities before the bottom, and each
    /// band's per-row normaliser calls equal one traversal of exactly that
    /// extent.
    #[test]
    fn verify_the_ca_band_develops_h_rows_each_side_at_every_parity() {
        use core::cell::Cell;
        let mut sensor = ca_sensor(ca_warp_list(&[CA_RED, CA_GREEN, CA_BLUE]));
        sensor.width = 8;
        sensor.height = 400;
        let (w, h) = (8usize, 400usize);
        let shift = resolve_chromatic_shift(&sensor).unwrap().unwrap();
        let halo = shift.halo();
        assert!(halo > 4 && halo + 40 < h / 2, "H = {halo}");
        let geometry = resolve_geometry(&sensor).unwrap();
        let row = mono_mix_row(
            &sensor,
            &[
                Rational { num: 1, den: 3 },
                Rational { num: 1, den: 3 },
                Rational { num: 1, den: 3 },
            ],
        )
        .unwrap();
        let work_len = crate::demosaic::mix_strip_work_len(8, 400).unwrap() as usize;
        let calls: Vec<Cell<usize>> = (0..h).map(|_| Cell::new(0)).collect();
        let normalize = |x: u32, y: u32| {
            let c = &calls[y as usize];
            c.set(c.get() + 1);
            u16::try_from((x * 7919 + y * 31 + 1234) % 50000 + 3000).unwrap()
        };
        let take = || calls.iter().map(|c| c.replace(0)).collect::<Vec<usize>>();
        let mut checked = 0;
        for start in halo + 1..=halo + 17 {
            for end in [h - halo - 9, h - halo - 8, h - halo - 1, h] {
                let mut out = vec![0u16; w * h];
                let mut work = vec![0xA5A5u16; work_len];
                let mut ring = vec![0xA5A5u16; ca_ring_len(halo, sensor.width)];
                let mut columns = vec![0xA5A5u16; 4 * w];
                let ca = MixCa {
                    shift: &shift,
                    ring: &mut ring,
                    columns: &mut columns,
                };
                let slots = ActiveWindow::new(sensor.width, &geometry);
                mix_strips_shifted(
                    &sensor,
                    &normalize,
                    &row,
                    (start, end),
                    &mut SlotSink {
                        slots,
                        out: &mut out,
                    },
                    &mut work,
                    ca,
                )
                .unwrap();
                let got = take();
                let developed = (start - halo, core::cmp::min(end + halo, h));
                let mut work = vec![0u16; work_len];
                develop_rows_banded_in(&sensor, developed, &normalize, &mut work, |_, _, _, _| {})
                    .unwrap();
                assert_eq!(got, take(), "CA {start}..{end}");
                checked += 1;
            }
        }
        assert_eq!(checked, 17 * 4);
    }

    /// SPEC-112 AC5: the table the developed mix writes into its scratch
    /// decodes to `ChromaticShift::column`, by `to_bits`, for `ActiveArea`
    /// widths 1, 2, 13 and 9,536 and `cx` at 0, 0.5, 0.37 and 1; its words are
    /// the bits low word first; a column past the table is computed.
    #[test]
    fn the_mix_column_table_is_the_column() {
        for aw in [1u32, 2, 13, 9536] {
            for cx in [0.0, 0.5, 0.37, 1.0] {
                let set = |kr| crate::opcode::WarpRect {
                    kr,
                    kt: [0.0, 0.0],
                    cx,
                    cy: 0.5,
                    planes: 1,
                };
                let shift =
                    ChromaticShift::new(&set(CA_GREEN), Some(&set(CA_RED)), None, (5, 2, aw, 7))
                        .unwrap()
                        .unwrap();
                let mut words = vec![0xA5A5u16; 4 * aw as usize];
                shift.write_column_words(&mut words);
                for ax in 0..aw {
                    let want = shift.column(ax);
                    let got = shift.column_from_words(&words, ax);
                    let case = format!("aw {aw} cx {cx} ax {ax}");
                    assert_eq!(got.dxx.to_bits(), want.dxx.to_bits(), "{case}");
                    assert_eq!(got.fxc.to_bits(), want.fxc.to_bits(), "{case}");
                    let bits = want.dxx.to_bits();
                    let i = 4 * ax as usize;
                    let low_first = [0, 16, 32, 48].map(|k| ((bits >> k) & 0xFFFF) as u16);
                    assert_eq!(words[i..i + 4], low_first, "{case}");
                }
                let past = shift.column_from_words(&words, aw);
                assert_eq!(past.dxx.to_bits(), shift.column(aw).dxx.to_bits());
            }
        }
    }

    /// SPEC-112 mutant 8's fixture: with an `ActiveArea` whose left edge is not
    /// column 0, the developed mix (no warp, the whole `ActiveArea`, on
    /// `0xA5A5` scratch) is the whole-plane `mono_mix_plane_into` at every
    /// `ActiveArea` pixel, so its column table is read by `ActiveArea` column.
    #[test]
    fn the_mix_reads_its_columns_by_active_column() {
        use crate::develop::{
            develop_with_scratch_into, output_dimensions_with, scratch_len, DevelopOptions, Framing,
        };
        let mut sensor = ca_sensor(ca_warp_list(&[CA_RED, CA_GREEN, CA_BLUE]));
        sensor.width = 30;
        sensor.height = 24;
        sensor.active_area = active(2, 5, 22, 27);
        let src: Vec<u16> = (0..30u32 * 24)
            .map(|i| u16::try_from((i * 7919 + 1234) % 50000 + 3000).unwrap())
            .collect();
        let weights = [
            Rational {
                num: 2126,
                den: 10000,
            },
            Rational {
                num: 7152,
                den: 10000,
            },
            Rational {
                num: 722,
                den: 10000,
            },
        ];
        let mut plane = vec![0u16; 30 * 24];
        mono_mix_plane_into(&sensor, &src, &weights, &mut plane).unwrap();
        let options = DevelopOptions {
            framing: Framing::FullActiveArea,
            apply_orientation: false,
            warp_alpha: 0.0,
            mono_mix: Some(weights),
            ..DevelopOptions::default()
        };
        let (ow, oh) = output_dimensions_with(&sensor, &options).unwrap();
        assert_eq!((ow, oh), (22, 20));
        let mut dst = vec![0u16; 22 * 20];
        let mut scratch = vec![0xA5A5u16; scratch_len(&sensor, &options).unwrap()];
        develop_with_scratch_into(&sensor, &src, &mut dst, &mut scratch, &options).unwrap();
        for y in 0..20usize {
            for x in 0..22usize {
                assert_eq!(dst[y * 22 + x], plane[(y + 2) * 30 + x + 5], "({x}, {y})");
            }
        }
    }

    // ── SPEC-112 verify: the column table's range and the mix on tiny areas ──

    /// SPEC-112 verify: the column table is exact for `ActiveArea` widths at
    /// and past `u16::MAX` (each column's `f64` is four words, so the width has
    /// no `u16` limit), at every column near the ends and on a stride through
    /// the middle; a table one word short computes its last column; and the
    /// decode reads the words it is given (a poisoned cell decodes to the
    /// poison, so the table is not silently recomputed).
    #[test]
    fn verify_the_column_table_past_u16_widths_and_reads_its_words() {
        for aw in [65_534u32, 65_535, 65_536, 65_537, 70_001] {
            let set = |kr| crate::opcode::WarpRect {
                kr,
                kt: [0.0, 0.0],
                cx: 0.37,
                cy: 0.5,
                planes: 1,
            };
            let shift =
                ChromaticShift::new(&set(CA_GREEN), Some(&set(CA_RED)), None, (3, 1, aw, 9))
                    .unwrap()
                    .unwrap();
            let n = 4 * aw as usize;
            let mut words = vec![0xA5A5u16; n];
            shift.write_column_words(&mut words);
            let probe = (0..64u32)
                .chain(aw - 64..aw)
                .chain((0..aw).step_by(997))
                .chain([65_534, 65_535, 65_536].into_iter().filter(|&ax| ax < aw));
            for ax in probe {
                let want = shift.column(ax);
                let got = shift.column_from_words(&words, ax);
                assert_eq!(got.dxx.to_bits(), want.dxx.to_bits(), "aw {aw} ax {ax}");
                assert_eq!(got.fxc.to_bits(), want.fxc.to_bits(), "aw {aw} ax {ax}");
            }
            // One word short: the last column falls back to the computation.
            let short = &words[..n - 1];
            let last = shift.column_from_words(short, aw - 1);
            assert_eq!(last.dxx.to_bits(), shift.column(aw - 1).dxx.to_bits());
            // A poisoned cell decodes to the poison: the words are read.
            let poison = 42.0f64.to_bits();
            let ax = aw - 2;
            let i = 4 * ax as usize;
            for (k, word) in words[i..i + 4].iter_mut().enumerate() {
                *word = ((poison >> (16 * k)) & 0xFFFF) as u16;
            }
            assert_eq!(shift.column_from_words(&words, ax).dxx, 42.0, "aw {aw}");
        }
    }

    /// SPEC-112 verify: the developed mix with the CA step (no warp, the whole
    /// `ActiveArea`, garbage scratch) on a plane wider than `u16::MAX` equals
    /// the whole-plane `mono_mix_plane_into` at every `ActiveArea` pixel, with
    /// the `ActiveArea` offset on both axes, so the table is written and read
    /// past column 65,535 by `ActiveArea` column.
    #[test]
    fn verify_the_mix_reads_columns_past_u16_widths() {
        use crate::develop::{
            develop_with_scratch_into, output_dimensions_with, scratch_len, DevelopOptions, Framing,
        };
        let mut sensor = ca_sensor(ca_warp_list(&[CA_RED, CA_GREEN, CA_BLUE]));
        let (pw, ph) = (65_542u32, 10u32);
        sensor.width = pw;
        sensor.height = ph;
        sensor.active_area = active(1, 3, 9, 65_541);
        let (aw, ah) = (65_538usize, 8usize);
        let src: Vec<u16> = (0..pw * ph)
            .map(|i| u16::try_from((i.wrapping_mul(7919) + 1234) % 50000 + 3000).unwrap())
            .collect();
        let weights = [
            Rational { num: 1, den: 3 },
            Rational { num: 1, den: 2 },
            Rational { num: 1, den: 6 },
        ];
        let mut plane = vec![0u16; (pw * ph) as usize];
        mono_mix_plane_into(&sensor, &src, &weights, &mut plane).unwrap();
        let options = DevelopOptions {
            framing: Framing::FullActiveArea,
            apply_orientation: false,
            warp_alpha: 0.0,
            mono_mix: Some(weights),
            ..DevelopOptions::default()
        };
        let (ow, oh) = output_dimensions_with(&sensor, &options).unwrap();
        assert_eq!((ow as usize, oh as usize), (aw, ah));
        let len = scratch_len(&sensor, &options).unwrap();
        let mut dst = vec![0u16; aw * ah];
        let mut scratch = vec![0xA5A5u16; len];
        develop_with_scratch_into(&sensor, &src, &mut dst, &mut scratch, &options).unwrap();
        let pw = pw as usize;
        for y in 0..ah {
            for x in 0..aw {
                assert_eq!(dst[y * aw + x], plane[(y + 1) * pw + x + 3], "({x}, {y})");
            }
        }
    }

    /// SPEC-112 verify: the developed mix with the CA step on tiny and odd
    /// `ActiveArea`s (1 to 5 columns and rows, odd origins, inside a 24 × 20
    /// plane), without a warp, equals the whole-plane `mono_mix_plane_into` at
    /// every `ActiveArea` pixel, on both entries (garbage scratch); every size
    /// but 1 × 1 (where `m = 0`) runs the CA step.
    #[test]
    fn verify_the_mix_on_tiny_active_areas() {
        use crate::develop::{
            develop_with_into, develop_with_scratch_into, output_dimensions_with, scratch_len,
            DevelopOptions, Framing,
        };
        let weights = [
            Rational { num: 1, den: 4 },
            Rational { num: 5, den: 8 },
            Rational { num: 1, den: 8 },
        ];
        let src: Vec<u16> = (0..24u32 * 20)
            .map(|i| u16::try_from((i * 7919 + 1234) % 50000 + 3000).unwrap())
            .collect();
        let mut ran = 0;
        for (top, left) in [(0u32, 0u32), (3, 5), (2, 1)] {
            for aw in 1u32..=5 {
                for ah in 1u32..=5 {
                    let mut sensor = ca_sensor(ca_warp_list(&[CA_RED, CA_GREEN, CA_BLUE]));
                    sensor.active_area = active(top, left, top + ah, left + aw);
                    sensor.default_crop_origin = None;
                    sensor.default_crop_size = None;
                    let options = DevelopOptions {
                        framing: Framing::FullActiveArea,
                        apply_orientation: false,
                        warp_alpha: 0.0,
                        mono_mix: Some(weights),
                        ..DevelopOptions::default()
                    };
                    let case = format!("active {aw}x{ah} at ({left}, {top})");
                    let (ow, oh) = output_dimensions_with(&sensor, &options).unwrap();
                    assert_eq!((ow, oh), (aw, ah), "{case}");
                    let n = (ow * oh) as usize;
                    let mut whole = vec![0x5A5Au16; n];
                    develop_with_into(&sensor, &src, &mut whole, &options).unwrap();
                    let len = scratch_len(&sensor, &options).unwrap();
                    let mut dst = vec![0x5A5Au16; n];
                    let mut scratch = vec![0xA5A5u16; len];
                    develop_with_scratch_into(&sensor, &src, &mut dst, &mut scratch, &options)
                        .unwrap();
                    assert_eq!(dst, whole, "{case}");
                    let mut plane = vec![0u16; 24 * 20];
                    mono_mix_plane_into(&sensor, &src, &weights, &mut plane).unwrap();
                    for y in 0..oh as usize {
                        for x in 0..ow as usize {
                            assert_eq!(
                                dst[y * ow as usize + x],
                                plane[(y + top as usize) * 24 + x + left as usize],
                                "{case} ({x}, {y})"
                            );
                        }
                    }
                    if resolve_chromatic_shift(&sensor).unwrap().is_some() {
                        ran += 1;
                    }
                }
            }
        }
        assert_eq!(ran, 3 * 24, "tiny areas that ran the CA step");
    }

    // ─────────────────────────────────────────────────────────────────────
    // SPEC-109 (DEC-093): the warped colour develop's fixtures and their
    // digests computed on `main` (ed02a01) before the ring path replaced the
    // full camera buffer, so tier A can say the bytes did not move.
    // ─────────────────────────────────────────────────────────────────────

    /// 64-bit FNV-1a over `bytes`, as `tests/determinism.rs` hashes.
    fn fnv1a(bytes: impl IntoIterator<Item = u8>) -> u64 {
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        for b in bytes {
            hash ^= u64::from(b);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        hash
    }

    /// A one-`WarpRectilinear` `OpcodeList3` with `sets` and the optical
    /// centre `(cx, cy)`.
    fn warp_list_at(sets: &[[f64; 4]], cx: f64, cy: f64) -> Vec<u8> {
        let mut list = ca_warp_list(sets);
        let at = list.len() - 16;
        list[at..at + 8].copy_from_slice(&cx.to_be_bytes());
        list[at + 8..].copy_from_slice(&cy.to_be_bytes());
        list
    }

    /// One ring-path fixture: a `width × height` sensor (the `ca_sensor`
    /// calibration and RGGB), its `ActiveArea` and its `OpcodeList3`.
    struct RingFixture {
        name: &'static str,
        width: u32,
        height: u32,
        active: Option<crate::ifd::ActiveArea>,
        list: Vec<u8>,
    }

    impl RingFixture {
        fn sensor(&self, orientation: u32) -> Sensor {
            let mut sensor = ca_sensor(self.list.clone());
            sensor.width = self.width;
            sensor.height = self.height;
            sensor.active_area = self.active;
            sensor.orientation = Some(orientation);
            sensor
        }

        fn src(&self) -> Vec<u16> {
            (0..self.width * self.height)
                .map(|i| u16::try_from((i * 7919 + 1234) % 50000 + 3000).unwrap())
                .collect()
        }
    }

    fn active(top: u32, left: u32, bottom: u32, right: u32) -> Option<crate::ifd::ActiveArea> {
        Some(crate::ifd::ActiveArea {
            top,
            left,
            bottom,
            right,
        })
    }

    /// The fixtures `warped_colour_is_main_s_bytes` pins, in order:
    /// - the three cases of `warped_colour_runs_the_ring_and_never_misses`
    ///   (SPEC-108's AC1 cases: `N = 3` differing sets, `N = 1`, and the
    ///   verify's narrow two-column strong-red `ActiveArea`);
    /// - `tall`, `tall-n1`, `tall-identity`: 36 × 160 `ActiveArea`s that keep
    ///   several bands under the hostile cap, with and without the CA step,
    ///   and with an identity `W` (the copy, whose ring heights the AC1 test
    ///   checks by hand);
    /// - `overlap`: a 6 × 400 `ActiveArea` whose `W` folds (`f = 1 − 0.9 u²`),
    ///   so the edge bands read rows of their neighbours and a tile's raw
    ///   per-row bounds are not monotone;
    /// - `hostile`, `hostile-huge`: the two `W`s of
    ///   `the_hostile_cap_halves_the_bands` (every row reading across the
    ///   frame, and a huge `kr1` that overflows to a non-finite `sy`).
    fn ring_fixtures() -> Vec<RingFixture> {
        let strong_red = [0.6, -0.04, -0.05, 0.01];
        vec![
            RingFixture {
                name: "n3",
                width: 24,
                height: 20,
                active: None,
                list: ca_warp_list(&[CA_RED, CA_GREEN, CA_BLUE]),
            },
            RingFixture {
                name: "n1",
                width: 24,
                height: 20,
                active: None,
                list: ca_warp_list(&[CA_GREEN]),
            },
            RingFixture {
                name: "narrow",
                width: 24,
                height: 20,
                active: active(0, 10, 20, 12),
                list: ca_warp_list(&[strong_red, CA_GREEN, CA_BLUE]),
            },
            RingFixture {
                name: "tall",
                width: 40,
                height: 164,
                active: active(3, 2, 163, 38),
                list: ca_warp_list(&[CA_RED, CA_GREEN, CA_BLUE]),
            },
            RingFixture {
                name: "tall-n1",
                width: 40,
                height: 164,
                active: active(3, 2, 163, 38),
                list: warp_list_at(&[CA_GREEN], 0.4, 0.55),
            },
            RingFixture {
                name: "tall-identity",
                width: 40,
                height: 164,
                active: active(3, 2, 163, 38),
                list: ca_warp_list(&[[1.0, 0.0, 0.0, 0.0]]),
            },
            RingFixture {
                name: "overlap",
                width: 12,
                height: 404,
                active: active(2, 3, 402, 9),
                list: ca_warp_list(&[[1.0, 0.0, -0.9, 0.0]]),
            },
            RingFixture {
                name: "hostile",
                width: 40,
                height: 164,
                active: active(3, 2, 163, 38),
                list: ca_warp_list(&[[1.0, -2.0, 0.0, 0.0]]),
            },
            RingFixture {
                name: "hostile-huge",
                width: 40,
                height: 164,
                active: active(3, 2, 163, 38),
                list: ca_warp_list(&[[1.0, 1e308, 0.0, 0.0]]),
            },
            RingFixture {
                name: "vanishing-cubic",
                width: 96,
                height: 80,
                active: None,
                list: ca_warp_list(&[VANISHING_CUBIC]),
            },
            RingFixture {
                name: "vanishing-cubic-ca",
                width: 96,
                height: 80,
                active: None,
                list: ca_warp_list(&[CA_RED, VANISHING_CUBIC, CA_BLUE]),
            },
            RingFixture {
                name: "edge-centre-ca",
                width: 8,
                height: 164,
                active: active(2, 1, 162, 7),
                list: warp_list_at(&[EDGE_RED, [0.98, 0.0, 0.0, 0.0], EDGE_RED], 0.5, 0.0),
            },
            RingFixture {
                name: "capped",
                width: 40,
                height: 104,
                active: active(3, 2, 103, 38),
                list: ca_warp_list(&[[1.0, -0.1, 0.0, 0.0]]),
            },
        ]
    }

    /// Red and blue of `edge-centre-ca`: 1 % outward of green's `0.98`, so
    /// with the optical centre on the top row the CA reach grows down the
    /// frame and is near its bound `B` at the lower bands' interior edges.
    const EDGE_RED: [f64; 4] = [0.98 * 1.01, 0.0, 0.0, 0.0];

    /// `f = 1 − 2u + 2u² + 1e-16·u³`: a fitted quadratic with float noise
    /// in `kr3`, whose interior critical point (`u = 1/2`) the textbook
    /// root formula of `f'` cancelled away (`SPEC-109` verify); the bound
    /// then missed rows the warp reads, and the ring read them as `0`.
    const VANISHING_CUBIC: [f64; 4] = [1.0, -2.0, 2.0, 1e-16];

    /// The digest of `fixture` at `orientation`: the `u16` bytes, then the
    /// `f32` bit patterns, of the single-thread entries.
    fn ring_digest(fixture: &RingFixture, orientation: u32, threads: usize) -> u64 {
        let sensor = fixture.sensor(orientation);
        let src = fixture.src();
        let (ow, oh) = crate::develop::output_dimensions(&sensor).unwrap();
        let n = usize::try_from(ow * oh * 3).unwrap();
        let mut a = vec![0xA5A5u16; n];
        let mut b = vec![-1f32; n];
        if threads == 1 {
            develop_color_into(&sensor, &src, &mut a).unwrap();
            develop_color_f32_into(&sensor, &src, &mut b).unwrap();
        } else {
            develop_color_into_threaded(&sensor, &src, &mut a, threads).unwrap();
            develop_color_f32_into_threaded(&sensor, &src, &mut b, threads).unwrap();
        }
        fnv1a(
            a.iter()
                .flat_map(|v| v.to_le_bytes())
                .chain(b.iter().flat_map(|v| v.to_bits().to_le_bytes())),
        )
    }

    /// Each fixture's digests at orientations 1 to 8, computed on `main`
    /// (ed02a01, the full-buffer body) by the single-thread entries.
    const MAIN_RING_PINS: [(&str, [u64; 8]); 13] = [
        (
            "n3",
            [
                0x7791b02c7b0bee71,
                0x419a79420b26346d,
                0xd2a7dcfde3b63ed9,
                0x3a18ccc45213bf1d,
                0x248dac2397979a39,
                0xb41160f3d8d7f7e9,
                0xa9ec43ebed930499,
                0x89f258409e27cc89,
            ],
        ),
        (
            "n1",
            [
                0x3f936d19f22e2e43,
                0x8c5ec99c3e406ef7,
                0x050ff539f6e6723f,
                0x53229e38f490d513,
                0xc11871817c55bc2b,
                0x0ce57c726f33248f,
                0x09dd8678897277af,
                0xb44d3954b91ee7f3,
            ],
        ),
        (
            "narrow",
            [
                0xd574a4f494509076,
                0x54696ae4a91667ba,
                0x36e8183e6acfb596,
                0x22c7abe2b32abf92,
                0x62563947faec36a6,
                0xc2cf05fa17e8f932,
                0xcd04b6b440761056,
                0x688b4af93db225f2,
            ],
        ),
        (
            "tall",
            [
                0x43e13d37318a4a9b,
                0x2f7db99e2c0ec517,
                0x9b604e7916879917,
                0xfa374da9f38bdb93,
                0x310fed262cac20d3,
                0x881c0caace76bc77,
                0xd6608b375fdc8077,
                0x4dcac43863d1df6b,
            ],
        ),
        (
            "tall-n1",
            [
                0xdc47dd130ac370f3,
                0x26769850bc91a50f,
                0xe332b92247fdc3fb,
                0x562a0ab933e88127,
                0x81a46b4a5e96a3fb,
                0x4cd154c58a4edecb,
                0xde02c3a3f1226083,
                0x90df6716952f136b,
            ],
        ),
        (
            "tall-identity",
            [
                0x8fade39d853828ec,
                0x0d82138bcd62044c,
                0x00940402f1b1db9c,
                0x61fca729f9654584,
                0xec5cea4481477844,
                0xc5a3804648ba4194,
                0x11fff8fecf2813ec,
                0x5bcb5dfccf7f6de4,
            ],
        ),
        (
            "overlap",
            [
                0xc79856c3ddda7e85,
                0x44ef0d34f815e159,
                0x5287d689b331b42d,
                0x72646c5c10506979,
                0x6a86721634afc42d,
                0x363c4216c5af5ad5,
                0x85a068d42eec240d,
                0x1014ab1bbe782705,
            ],
        ),
        (
            "hostile",
            [
                0x19fed278a0081c5b,
                0x44c9a6f310671bef,
                0xc4c4378bd69f7d47,
                0xb14db6e233ed4a3b,
                0xad0209620b24eb83,
                0xb4c3d4838e7a3adf,
                0x42d17d0106266edf,
                0xdeca5c51dd2df35b,
            ],
        ),
        (
            "hostile-huge",
            [
                0x30534eebed5f6265,
                0x1f17d826e3e03a65,
                0xd9f1b73e5cb03d65,
                0xead489b012e56565,
                0x79b461c4cd63f865,
                0xc499cce132e1ba65,
                0x3ec53fccec5ec865,
                0x02ebcde09bccc065,
            ],
        ),
        (
            "vanishing-cubic",
            [
                0x4e867329b44fe872,
                0x838d5cedde303862,
                0xd677af25755cf98e,
                0x13f8ecdb8657e2f6,
                0x1593ed3663989a4a,
                0x5aaa978fe4a07802,
                0x5d08f300031791ae,
                0xaa1ace1d299a1b4e,
            ],
        ),
        (
            "vanishing-cubic-ca",
            [
                0xcdab0e513fb36046,
                0xf72919512d845e26,
                0x1d682033a7fa934e,
                0x9cd337a2d9d460f6,
                0xe59c80e2be8a77b2,
                0xcf2314d2f25be546,
                0x4e74baa5995b87f2,
                0xc61f8127960f46ce,
            ],
        ),
        (
            "edge-centre-ca",
            [
                0x6b59bb42c0d14adc,
                0x9b172be339e17e1c,
                0xb4a37b8c91aafe90,
                0x0f4703b3055126b8,
                0x35f9a8f9a9653810,
                0xea51e66cab06a920,
                0x3c4e30a58dd4281c,
                0x10313ecea049e74c,
            ],
        ),
        (
            "capped",
            [
                0x6a1c28bb7c118164,
                0x7fbde3d1de3e66a4,
                0xc25b0ba0fc5785a0,
                0x03af41ffe86e86c8,
                0x0131e829892f8268,
                0x1ac20c87e94fc15c,
                0x14b7b8bc1b6bd59c,
                0x64c754df6065d488,
            ],
        ),
    ];

    /// SPEC-109 AC2 (`DEC-093`): every warped entry, single-thread and
    /// threaded at T = 1, 2, 3, 4, 5, 7, 8, 13 and 64, gives `main`'s bytes on
    /// every ring fixture and orientation. The old body is gone, so these
    /// pins are tier A's only oracle for "unchanged".
    #[test]
    fn warped_colour_is_main_s_bytes() {
        let fixtures = ring_fixtures();
        let got: Vec<(&str, [u64; 8])> = fixtures
            .iter()
            .map(|f| {
                (
                    f.name,
                    core::array::from_fn(|o| ring_digest(f, o as u32 + 1, 1)),
                )
            })
            .collect();
        assert_eq!(got.as_slice(), MAIN_RING_PINS.as_slice(), "{got:#x?}");
        for (fixture, (_, pins)) in fixtures.iter().zip(MAIN_RING_PINS) {
            for (orientation, pin) in (1u32..=8).zip(pins) {
                for threads in [2usize, 3, 4, 5, 7, 8, 13, 64] {
                    assert_eq!(
                        ring_digest(fixture, orientation, threads),
                        pin,
                        "{} orientation {orientation}, {threads} threads",
                        fixture.name
                    );
                }
            }
        }
    }

    /// The fixture named `name`, and its pins.
    fn ring_fixture(name: &str) -> (RingFixture, [u64; 8]) {
        let fixture = ring_fixtures()
            .into_iter()
            .find(|f| f.name == name)
            .unwrap();
        let pins = MAIN_RING_PINS.iter().find(|(n, _)| *n == name).unwrap().1;
        (fixture, pins)
    }

    /// Run both `_bands` entries on `fixture` at `orientation` and `threads`:
    /// the `u16` report, then the digest of the `u16` and `f32` outputs
    /// (`ring_digest`'s), after checking the `f32` report equals the `u16`'s.
    fn ring_report(fixture: &RingFixture, orientation: u32, threads: usize) -> (WarpedBands, u64) {
        let sensor = fixture.sensor(orientation);
        let src = fixture.src();
        let (ow, oh) = crate::develop::output_dimensions(&sensor).unwrap();
        let n = usize::try_from(ow * oh * 3).unwrap();
        let mut a = vec![0xA5A5u16; n];
        let mut b = vec![-1f32; n];
        let report = develop_color_into_threaded_bands(&sensor, &src, &mut a, threads)
            .unwrap()
            .unwrap();
        let report_f32 = develop_color_f32_into_threaded_bands(&sensor, &src, &mut b, threads)
            .unwrap()
            .unwrap();
        assert_eq!(
            report, report_f32,
            "{} orientation {orientation}",
            fixture.name
        );
        let digest = fnv1a(
            a.iter()
                .flat_map(|v| v.to_le_bytes())
                .chain(b.iter().flat_map(|v| v.to_bits().to_le_bytes())),
        );
        (report, digest)
    }

    /// SPEC-109 verify (`DEC-093` items 1 and 5): a `W` whose `f'` has a
    /// root the textbook quadratic formula cancels (`VANISHING_CUBIC`, with
    /// and without the CA step) never misses at any orientation or thread
    /// count and gives `main`'s bytes. Before the stable root form the bound
    /// dropped the breakpoint: on orientation 1 alone, 1,104 misses at T = 1
    /// and bytes that changed with the thread count.
    #[test]
    fn a_vanishing_cubic_term_never_misses() {
        for name in ["vanishing-cubic", "vanishing-cubic-ca"] {
            let (fixture, pins) = ring_fixture(name);
            for (orientation, pin) in (1u32..=8).zip(pins) {
                for threads in [1usize, 2, 4, 7, 64] {
                    let (report, digest) = ring_report(&fixture, orientation, threads);
                    let case = format!("{name} orientation {orientation}, T = {threads}");
                    assert_eq!(report.misses, 0, "{case}");
                    assert_eq!(digest, pin, "{case}");
                }
            }
        }
    }

    /// SPEC-109 verify (`DEC-093` items 1 to 5): a seeded sweep of warped
    /// colour sensors (odd and even sizes, `ActiveArea`s from one pixel to the
    /// whole plane at odd offsets, optical centres inside and outside the
    /// frame, barrel, pincushion, folding and two-critical-point radial sets,
    /// with and without the CA step), every orientation and thread counts that
    /// do not divide the height: no ring read misses, and every thread count
    /// gives the single-thread bytes, `u16` and `f32`. A refusal (a CA set
    /// the fold check rejects) must be the same refusal at every count.
    #[test]
    fn the_ring_never_misses_on_a_seeded_sweep() {
        let mut state = 0x2545_f491_4f6c_dd1du64;
        let mut unit = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 11) as f64 / (1u64 << 53) as f64
        };
        let shapes: [[f64; 4]; 6] = [
            [1.0, -0.05, -0.05, 0.0],
            [0.9, 0.08, 0.02, 0.0],
            [1.0, 0.0, -0.9, 0.0],
            [0.8, 2.25, -6.0, 4.0],
            [1.0, -2.0, 2.0, 1e-16],
            [1.1, -0.3, 0.1, -0.05],
        ];
        let (mut refused, mut multi) = (0usize, 0usize);
        for case in 0..48 {
            let pick = |u: f64, n: usize| ((u * n as f64) as usize).min(n - 1);
            let width = 6 + 2 * pick(unit(), 10) as u32;
            let height = 24 + pick(unit(), 220) as u32;
            let left = pick(unit(), (width / 2) as usize) as u32;
            let top = pick(unit(), (height / 8) as usize) as u32;
            let right = left + 1 + pick(unit(), (width - left) as usize) as u32;
            let bottom = if unit() < 0.2 {
                top + 1 + pick(unit(), 3) as u32
            } else {
                height - pick(unit(), (height / 8) as usize) as u32
            };
            let mut green = shapes[pick(unit(), shapes.len())];
            green[0] += (unit() - 0.5) * 0.1;
            let (cx, cy) = (unit() * 1.6 - 0.3, unit() * 1.6 - 0.3);
            let sets: Vec<[f64; 4]> = if unit() < 0.5 {
                vec![green]
            } else {
                vec![CA_RED, green, CA_BLUE]
            };
            let fixture = RingFixture {
                name: "seeded",
                width,
                height,
                active: active(top, left, bottom, right),
                list: warp_list_at(&sets, cx, cy),
            };
            let orientation = 1 + pick(unit(), 8) as u32;
            let sensor = fixture.sensor(orientation);
            let src = fixture.src();
            let Ok((ow, oh)) = crate::develop::output_dimensions(&sensor) else {
                continue;
            };
            let n = usize::try_from(ow * oh * 3).unwrap();
            let run = |threads: usize| {
                let mut a = vec![0xA5A5u16; n];
                let mut b = vec![-1f32; n];
                let ra = develop_color_into_threaded_bands(&sensor, &src, &mut a, threads);
                let rb = develop_color_f32_into_threaded_bands(&sensor, &src, &mut b, threads);
                let digest = fnv1a(
                    a.iter()
                        .flat_map(|v| v.to_le_bytes())
                        .chain(b.iter().flat_map(|v| v.to_bits().to_le_bytes())),
                );
                (ra, rb, digest)
            };
            let case = format!(
                "case {case}: {width}x{height} active ({top}, {left}, {bottom}, {right}) \
                 sets {sets:?} centre ({cx}, {cy}) orientation {orientation}"
            );
            let (one_a, one_b, one) = run(1);
            refused += usize::from(one_a.is_err());
            let mut banded = false;
            for threads in [1usize, 2, 3, 5, 7, 22] {
                let (ra, rb, digest) = run(threads);
                match (&ra, &rb) {
                    (Ok(Some(ua)), Ok(Some(ub))) => {
                        assert_eq!(ua.misses, 0, "{case}, T = {threads}");
                        assert_eq!(ua, ub, "{case}, T = {threads}");
                        assert_eq!(digest, one, "{case}, T = {threads}");
                        banded |= ua.bands > 1;
                    }
                    _ => {
                        let shape = |r: &Result<Option<WarpedBands>, Error>| {
                            r.as_ref().map(|_| ()).map_err(ToString::to_string)
                        };
                        assert_eq!(
                            (shape(&ra), shape(&rb)),
                            (shape(&one_a), shape(&one_b)),
                            "{case}, T = {threads}"
                        );
                    }
                }
            }
            multi += usize::from(banded);
        }
        assert!(refused < 12, "{refused} of 48 cases refused");
        assert!(
            multi >= 20,
            "only {multi} of 48 cases ran more than one band"
        );
    }

    /// SPEC-109 verify (`DEC-093` item 4, `DEC-092`'s halo `H`): the CA halo
    /// holds at **interior** band edges. The `narrow` fixture that pinned a
    /// short halo in SPEC-108 now runs one band under the hostile cap, and the
    /// one-row widening of the bound leaves each window's edge row unread, so
    /// `H − 1` and `H − 2` are equivalent here. `edge-centre-ca` puts the
    /// optical centre on the top row, so the reach is near `B` at the lower
    /// bands' interior edges: at T = 4 and 8 it runs that many bands, never
    /// misses and gives `main`'s bytes, and a halo three rows short at the
    /// interior edges alone changes them.
    #[test]
    fn the_ca_halo_holds_at_interior_band_edges() {
        let (fixture, pins) = ring_fixture("edge-centre-ca");
        for (orientation, pin) in (1u32..=8).zip(pins) {
            for threads in [4usize, 8] {
                let (report, digest) = ring_report(&fixture, orientation, threads);
                let case = format!("orientation {orientation}, T = {threads}");
                assert_eq!(report.bands, threads, "{case}");
                assert_eq!(report.misses, 0, "{case}");
                assert_eq!(digest, pin, "{case}");
            }
        }
    }

    /// SPEC-109 verify (`DEC-093` item 2): the hostile cap **halves**. On
    /// `capped` (`f = 1 − 0.1u`, `A_h = 100`) the uncapped rings of 6, 7 and
    /// 8 bands sum past 100 rows and those of 5 or fewer do not, so T = 8 and
    /// 7 run `⌈n / 2⌉ = 4` bands, T = 6 runs 3, and T = 5 and 3 run uncapped.
    /// A cap that stepped `n` down by one would stop at 5. No miss, `main`'s
    /// bytes at every count.
    #[test]
    fn the_hostile_cap_halves_to_the_first_count_that_fits() {
        let (fixture, pins) = ring_fixture("capped");
        let sensor = fixture.sensor(1);
        let geometry = resolve_geometry(&sensor).unwrap();
        let warp = resolve_colour_warp(&sensor).unwrap().unwrap().warp;
        let bounds = ring_row_bounds(&geometry, &warp);
        let uncapped = |n: usize| -> usize {
            (0..n)
                .map(|i| {
                    let c = (band_edge(100, n, i), band_edge(100, n, i + 1));
                    plan_ring_band(&bounds, c).ring_rows
                })
                .sum()
        };
        for n in 1..=8 {
            assert_eq!(
                uncapped(n) > 100,
                n >= 6,
                "{n} bands sum to {}",
                uncapped(n)
            );
        }
        for (threads, bands) in [(8usize, 4usize), (7, 4), (6, 3), (5, 5), (3, 3)] {
            assert_eq!(plan_ring_bands(&geometry, &warp, threads).len(), bands);
            for (orientation, pin) in (1u32..=8).zip(pins) {
                let (report, digest) = ring_report(&fixture, orientation, threads);
                let case = format!("orientation {orientation}, T = {threads}");
                assert_eq!(report.bands, bands, "{case}");
                assert_eq!(report.misses, 0, "{case}");
                assert_eq!(digest, pin, "{case}");
            }
        }
    }

    /// The band plan `fixture` should run at `threads`, from the bound.
    fn ring_plan(fixture: &RingFixture, threads: usize) -> Vec<RingBand> {
        let sensor = fixture.sensor(1);
        let geometry = resolve_geometry(&sensor).unwrap();
        let warp = resolve_colour_warp(&sensor).unwrap().unwrap().warp;
        plan_ring_bands(&geometry, &warp, threads)
    }

    /// SPEC-109 AC1 (`DEC-093`; replaces SPEC-108's
    /// `threaded_warped_colour_takes_the_banded_path`): every warped entry,
    /// single-thread and threaded at T = 1, 2, 4, 7, 22 and `usize::MAX`, runs
    /// the band driver for orientations 1 to 8, with the CA step (`n3`,
    /// `narrow`, `tall`) and without (`n1`, `tall-n1`, `tall-identity`): its
    /// report is the plan the bound predicts (band count and each ring's
    /// rows), it never misses, and its bytes are `main`'s. The 20-row
    /// fixtures run one band at every T: a band's ring is at least a tile and
    /// its bilinear rows, so more than one would sum past `A_h` and the
    /// hostile cap halves them to one; the 160-row ones keep `band_count(160,
    /// T)` bands at T = 2 and 4 with every ring far shorter than `A_h`.
    /// `narrow` is the SPEC-108 verify's two-column strong-red case, which a
    /// band window two rows short of the CA halo `H` fails (mutant 6).
    #[test]
    fn warped_colour_runs_the_ring_and_never_misses() {
        for name in ["n3", "n1", "narrow", "tall", "tall-n1", "tall-identity"] {
            let (fixture, pins) = ring_fixture(name);
            for threads in [1usize, 2, 4, 7, 22, usize::MAX] {
                let plan = ring_plan(&fixture, threads);
                let want = WarpedBands {
                    bands: plan.len(),
                    ring_rows: plan.iter().map(|band| band.ring_rows).collect(),
                    misses: 0,
                };
                for (orientation, pin) in (1u32..=8).zip(pins) {
                    let (report, digest) = ring_report(&fixture, orientation, threads);
                    assert_eq!(
                        report, want,
                        "{name} orientation {orientation}, T = {threads}"
                    );
                    assert_eq!(
                        digest, pin,
                        "{name} orientation {orientation}, T = {threads}"
                    );
                }
                if name.starts_with("tall") && matches!(threads, 2 | 4) {
                    assert_eq!(plan.len(), band_count(160, threads), "{name} T = {threads}");
                    assert!(
                        plan.iter().all(|band| band.ring_rows < 40),
                        "{name}: {want:?}"
                    );
                }
                if !name.starts_with("tall") {
                    assert_eq!(plan.len(), 1, "{name} T = {threads}");
                }
            }
        }
        // By hand: the identity `W` copies row `a`, so a row's bound is
        // `a − 1..=a + 1`. At T = 4 the bands are 40 crop rows (crop row =
        // `ActiveArea` row here), tiles of 16, 16 and 8; a full tile needs 16
        // rows plus one each side, 18, and the edge tiles are clamped shorter.
        let (fixture, _) = ring_fixture("tall-identity");
        let (report, _) = ring_report(&fixture, 1, 4);
        assert_eq!(report.ring_rows, vec![18, 18, 18, 18]);
        let windows: Vec<_> = ring_plan(&fixture, 4).iter().map(|b| b.window).collect();
        assert_eq!(windows, vec![(0, 40), (39, 80), (79, 120), (119, 159)]);
    }

    /// SPEC-109 AC1 and AC2 (`DEC-093` items 1 and 4): `overlap`'s `W`
    /// (`f = 1 − 0.9 u²` on a 6 × 400 `ActiveArea`) pulls the edge rows far
    /// inward, so at T = 8 (50-row bands) the edge bands' windows lie wholly
    /// inside their neighbours' rows and neighbouring bands develop shared
    /// rows; and its rows fold (`sy` turns back toward the centre near the
    /// edges), so a tile's raw per-row bounds are not monotone and the
    /// suffix minimum and prefix maximum are what keep the ring in order.
    /// Every T gives `main`'s bytes with no miss. A tile gathered one row
    /// early (mutant 3) or a ring a row short (mutant 4) misses here.
    #[test]
    fn ring_bands_overlap_when_the_reach_exceeds_a_band() {
        let (fixture, pins) = ring_fixture("overlap");
        let plan = ring_plan(&fixture, 8);
        assert_eq!(plan.len(), 8, "no halving at T = 8");
        let (first, last) = (&plan[0], &plan[7]);
        assert_eq!((first.crop, last.crop), ((0, 50), (350, 400)));
        assert!(
            first.window.0 >= first.crop.1,
            "band 0 reads only rows past its own: {first:?}"
        );
        assert!(
            last.window.1 < last.crop.0,
            "band 7 reads only rows before its own: {last:?}"
        );
        assert!(
            plan.windows(2)
                .any(|pair| pair[0].window.1 >= pair[1].window.0),
            "neighbouring bands develop shared rows"
        );
        // The raw per-row low bound falls as the crop row rises somewhere
        // inside one tile of band 0, so it is not monotone.
        let sensor = fixture.sensor(1);
        let geometry = resolve_geometry(&sensor).unwrap();
        let warp = resolve_colour_warp(&sensor).unwrap().unwrap().warp;
        let bounds = ring_row_bounds(&geometry, &warp);
        let falls: Vec<usize> = (1..50).filter(|&c| bounds[c].0 < bounds[c - 1].0).collect();
        assert!(!falls.is_empty(), "{:?}", &bounds[..50]);
        assert!(
            falls.iter().any(|&c| c % RING_TILE_ROWS != 0),
            "a fall inside a tile: {falls:?}"
        );
        for threads in [1usize, 2, 3, 4, 5, 7, 8, 13, 64] {
            let plan = ring_plan(&fixture, threads);
            for (orientation, pin) in (1u32..=8).zip(pins) {
                let (report, digest) = ring_report(&fixture, orientation, threads);
                assert_eq!(report.bands, plan.len(), "T = {threads}");
                assert_eq!(report.misses, 0, "orientation {orientation}, T = {threads}");
                assert_eq!(digest, pin, "orientation {orientation}, T = {threads}");
            }
        }
    }

    /// SPEC-109 AC1 (`DEC-093` item 2, the hostile cap; item 1, the
    /// non-finite fallback): two `W`s whose rows read across the whole
    /// `ActiveArea`. `hostile` (`f = 1 − 2u`: the edge rows reach the opposite
    /// edge) gives the edge tiles a window of every row; `hostile-huge`
    /// (`kr1 = 1e308`, so `f·(y − cy)` overflows and `sy` is not finite)
    /// makes the bound of every row two or more rows from the centre the
    /// whole `ActiveArea`. At T = 8 the eight
    /// uncapped rings sum past `A_h = 160`, so the plan halves to 4, 2 and 1
    /// band, one ring of 160 rows; no miss, `main`'s bytes.
    #[test]
    fn the_hostile_cap_halves_the_bands() {
        for name in ["hostile", "hostile-huge"] {
            let (fixture, pins) = ring_fixture(name);
            let sensor = fixture.sensor(1);
            let geometry = resolve_geometry(&sensor).unwrap();
            let warp = resolve_colour_warp(&sensor).unwrap().unwrap().warp;
            let bounds = ring_row_bounds(&geometry, &warp);
            for n in [8usize, 4, 2] {
                let uncapped: usize = (0..n)
                    .map(|i| {
                        let c = (band_edge(160, n, i), band_edge(160, n, i + 1));
                        plan_ring_band(&bounds, c).ring_rows
                    })
                    .sum();
                assert!(uncapped > 160, "{name}: {n} bands sum to {uncapped}");
            }
            if name == "hostile-huge" {
                // Away from the centre `f·(y − cy)` overflows: the fallback.
                // Near it `sy` is finite but far outside the frame, so the
                // clamped reads are the first or last two rows.
                for (c, &b) in bounds.iter().enumerate() {
                    let fallback = !(62..98).contains(&c);
                    let edge = if c < 80 { (0, 2) } else { (158, 159) };
                    let want = if fallback { (0, 159) } else { edge };
                    assert_eq!(b, want, "{name}: crop row {c}");
                }
            }
            for (orientation, pin) in (1u32..=8).zip(pins) {
                let (report, digest) = ring_report(&fixture, orientation, 8);
                let want = WarpedBands {
                    bands: 1,
                    ring_rows: vec![160],
                    misses: 0,
                };
                assert_eq!(report, want, "{name} orientation {orientation}");
                assert_eq!(digest, pin, "{name} orientation {orientation}");
            }
        }
    }

    /// SPEC-109 (`DEC-093` item 3; replaces SPEC-108's row-range walk test):
    /// for every orientation and band count, the carved segments cover each
    /// output pixel exactly once, and the pixel a band's gather writes for
    /// its crop pixel `(x, y)` (segment `out_y − row0`, item `out_x − col0`)
    /// is that pixel's slot in the whole output, so a band writes only its
    /// own pixels. Orientation 6 carved as 5 (mutant 5) fails it.
    #[test]
    fn ring_segments_cover_the_output_once() {
        for (crop_w, crop_h) in [(1u32, 1u32), (5, 3), (7, 40), (33, 17)] {
            for orientation in 1u32..=8 {
                let mut sensor = color_sensor(ColorMeta {
                    forward_matrix_1: None,
                    color_matrix_1: None,
                    as_shot_neutral: None,
                });
                sensor.width = crop_w + 3;
                sensor.height = crop_h + 2;
                sensor.active_area = Some(crate::ifd::ActiveArea {
                    top: 1,
                    left: 2,
                    bottom: crop_h + 1,
                    right: crop_w + 2,
                });
                sensor.orientation = Some(orientation);
                let geometry = resolve_geometry(&sensor).unwrap();
                assert_eq!(
                    (geometry.crop_width, geometry.crop_height),
                    (crop_w, crop_h)
                );
                let (ow, oh) =
                    oriented_dimensions(orientation, geometry.crop_width, geometry.crop_height);
                let pixels = usize::try_from(ow * oh).unwrap();
                let h = usize::try_from(crop_h).unwrap();
                for n in [1usize, 2, 3, 7, h] {
                    let n = band_count(h, n);
                    let plan: Vec<RingBand> = (0..n)
                        .map(|i| RingBand {
                            crop: (band_edge(h, n, i), band_edge(h, n, i + 1)),
                            window: (0, 0),
                            ring_rows: 1,
                            tiles: Vec::new(),
                        })
                        .collect();
                    // Each output group holds its own index, so a write lands
                    // where it says it does.
                    let mut groups: Vec<[usize; 3]> =
                        (0..pixels).map(|i| [i, usize::MAX, 0]).collect();
                    let mut carved = carve_ring_segments(&geometry, &plan, &mut groups).unwrap();
                    for (b, (band, segments)) in plan.iter().zip(carved.iter_mut()).enumerate() {
                        for crop_y in band.crop.0..band.crop.1 {
                            for crop_x in 0..crop_w {
                                let crop_y = u32::try_from(crop_y).unwrap();
                                let (ox, oy) = output_coords_from_crop(
                                    orientation,
                                    crop_x,
                                    crop_y,
                                    crop_w,
                                    crop_h,
                                );
                                let group = &mut segments.rows
                                    [usize::try_from(oy).unwrap() - segments.row0]
                                    [usize::try_from(ox).unwrap() - segments.col0];
                                let at = usize::try_from(oy * ow + ox).unwrap();
                                assert_eq!(group[0], at, "orientation {orientation}, {n} bands");
                                assert_eq!(group[1], usize::MAX, "written twice");
                                group[1] = b;
                                group[2] += 1;
                            }
                        }
                    }
                    drop(carved);
                    assert!(
                        groups.iter().all(|g| g[2] == 1),
                        "orientation {orientation}, {n} bands: every pixel once"
                    );
                }
            }
        }
    }

    /// `SPEC-110` (rule-clause map, "ring row by window, cold modulo"): for
    /// `H` in 0, 1, 3, 7 and one capped at a 20-row plane, every finished row
    /// `y` and every `r` in `y − H − 2 ..= y + H + 2`, the window's ring row is
    /// `r mod (2H + 2)`, the slot the row was written to; outside the window
    /// that is the cold path's answer. And a window whose sizes saturated takes
    /// only its own `lo` by offset.
    #[test]
    fn ca_ring_row_by_window_equals_the_modulo() {
        let plane_rows = 20usize;
        for halo in [0usize, 1, 3, 7, plane_rows] {
            let rows = 2 * halo + 2;
            let mut outside = 0;
            for y in 0..plane_rows {
                let window = RingWindow::new(y, halo, rows);
                let lo = y.saturating_sub(halo + 2);
                for r in lo..=y + halo + 2 {
                    assert_eq!(window.ring_row(r), r % rows, "H {halo}, y {y}, r {r}");
                    if r < y.saturating_sub(halo) || r > y.saturating_sub(halo) + 2 * halo {
                        outside += 1;
                    }
                }
                assert_eq!(
                    window.ring_row(usize::MAX),
                    usize::MAX % rows,
                    "H {halo}, y {y}"
                );
            }
            assert!(outside > 0, "H {halo}: the cold path ran");
        }
        let window = RingWindow::new(5, usize::MAX, usize::MAX);
        for r in [0usize, 1, 5, 1 << 40, usize::MAX - 1, usize::MAX] {
            assert_eq!(window.ring_row(r), r % usize::MAX, "saturated, r {r}");
        }
        assert_eq!(ring_row_cold(7, 0), usize::MAX, "R = 0 reads past any ring");
    }

    /// `SPEC-110` verify: when [`RingRows::handles_fit`] holds, every handle
    /// [`RingRows::row`] returns is at most `(R − 1)·stride`, and at every
    /// handle up to `2^63 − 1` (past the ring included), every column up to
    /// `u32::MAX` and every plane (past 2 included) [`RingTaps`] reads the
    /// sample [`RingRows`] reads. `handles_fit` fails for `R = 0` and for a
    /// stride whose rows could not be addressed.
    #[test]
    fn verify_ring_taps_read_what_ring_rows_reads() {
        let (rows, width) = (4usize, 5usize);
        let stride = width * 3;
        let ring: Vec<u16> = (0..rows * stride).map(|i| i as u16 * 7 + 1).collect();
        let reader = RingRows {
            ring: &ring,
            window: RingWindow::new(3, 1, rows),
            stride,
        };
        assert!(reader.handles_fit());
        let len = ring.len();
        let handles = [
            0,
            1,
            stride,
            len - stride,
            len - 1,
            len,
            len + 1,
            usize::MAX >> 1,
        ];
        let columns = [
            0u32,
            1,
            4,
            5,
            6,
            1 << 20,
            u32::MAX / 3,
            u32::MAX - 1,
            u32::MAX,
        ];
        let planes = [0usize, 1, 2, 3, 1 << 40, usize::MAX];
        let taps = RingTaps(reader);
        let mut inside = 0;
        for &h in &handles {
            for &x in &columns {
                for &c in &planes {
                    let want = taps.0.sample(h, x, c);
                    assert_eq!(taps.sample(h, x, c), want, "handle {h}, x {x}, c {c}");
                    inside += usize::from(want != 0);
                }
            }
        }
        assert!(inside > 0, "some reads land in the ring");
        for r in (0..64u32).chain([u32::MAX - 1, u32::MAX]) {
            assert_eq!(taps.row(r), taps.0.row(r), "row {r}");
            assert!(taps.row(r) <= (rows - 1) * stride, "row {r}");
        }
        let empty = RingRows {
            ring: &ring,
            window: RingWindow::new(0, 0, 0),
            stride,
        };
        assert!(!empty.handles_fit(), "R = 0");
        let huge = RingRows {
            ring: &ring,
            window: RingWindow::new(0, 1, rows),
            stride: usize::MAX / 2,
        };
        assert!(!huge.handles_fit(), "rows past 2^63");
    }

    // ── SPEC-114 / DEC-095 item 1 amendment: the colour warp's hoisted map ──

    /// A `DefaultCrop` inside the `ActiveArea`, at odd sizes and a non-zero
    /// origin, with an off-centre optical centre: the hoisted map must be
    /// built over the `ActiveArea` (not the plane, not the crop) and fed
    /// `ActiveArea` coordinates (the crop origin added). None of the 13 ring
    /// fixtures has a crop smaller than its area (SPEC-114 mutants 3 and 4).
    fn cropped_ring_fixtures() -> Vec<(
        RingFixture,
        crate::ifd::DefaultCropOrigin,
        crate::ifd::DefaultCropSize,
    )> {
        use crate::ifd::{DefaultCropOrigin, DefaultCropSize};
        vec![
            (
                RingFixture {
                    name: "cropped-ca",
                    width: 40,
                    height: 44,
                    active: active(3, 2, 43, 38),
                    list: warp_list_at(&[CA_RED, CA_GREEN, CA_BLUE], 0.37, 0.61),
                },
                DefaultCropOrigin { x: 5, y: 3 },
                DefaultCropSize {
                    width: 23,
                    height: 29,
                },
            ),
            (
                RingFixture {
                    name: "cropped-n1",
                    width: 40,
                    height: 44,
                    active: active(3, 2, 43, 38),
                    list: warp_list_at(&[[1.0, -0.35, 0.12, -0.04]], 0.37, 0.61),
                },
                DefaultCropOrigin { x: 7, y: 4 },
                DefaultCropSize {
                    width: 21,
                    height: 27,
                },
            ),
        ]
    }

    /// Each cropped fixture's digests (`ring_digest`'s bytes) at orientations
    /// 1 to 8, computed on `main` (7f0b584, `warp_sample3` per pixel) by the
    /// single-thread entries before the hoist.
    const MAIN_CROPPED_PINS: [(&str, [u64; 8]); 2] = [
        (
            "cropped-ca",
            [
                0xa660_153f_9cde_1bf0,
                0x5cdc_4886_b93d_02bc,
                0x72c1_0024_5030_f544,
                0x6a27_543a_fb6d_e088,
                0x29a1_83ad_ab29_3e48,
                0xbe48_9799_b35b_1750,
                0x2cf1_d3e0_e8ac_197c,
                0x2b7c_988b_6538_d54c,
            ],
        ),
        (
            "cropped-n1",
            [
                0xf975_cb47_40d0_0878,
                0x97eb_7c39_5d17_2fe8,
                0x5ca5_3eb9_3cf1_1498,
                0x930c_e75c_f5bb_3408,
                0xb228_9f89_9305_46b4,
                0xa242_12bf_92d0_5830,
                0x65ca_5f0a_a3d8_7b54,
                0x73aa_3543_f10b_a2d0,
            ],
        ),
    ];

    /// SPEC-114 AC3 (mutants 3 and 4): a warped colour develop whose crop
    /// lies inside its `ActiveArea` gives `main`'s bytes at every orientation,
    /// single-thread and threaded, and never misses.
    #[test]
    fn a_cropped_warped_colour_is_main_s_bytes() {
        let mut got = Vec::new();
        for (fixture, origin, size) in cropped_ring_fixtures() {
            let digest = |orientation: u32, threads: usize| {
                let mut sensor = fixture.sensor(orientation);
                sensor.default_crop_origin = Some(origin);
                sensor.default_crop_size = Some(size);
                let src = fixture.src();
                let (ow, oh) = crate::develop::output_dimensions(&sensor).unwrap();
                let n = usize::try_from(ow * oh * 3).unwrap();
                let mut a = vec![0xA5A5u16; n];
                let mut b = vec![-1f32; n];
                let report = develop_color_into_threaded_bands(&sensor, &src, &mut a, threads)
                    .unwrap()
                    .unwrap();
                develop_color_f32_into_threaded_bands(&sensor, &src, &mut b, threads)
                    .unwrap()
                    .unwrap();
                assert_eq!(
                    report.misses, 0,
                    "{} orientation {orientation}",
                    fixture.name
                );
                fnv1a(
                    a.iter()
                        .flat_map(|v| v.to_le_bytes())
                        .chain(b.iter().flat_map(|v| v.to_bits().to_le_bytes())),
                )
            };
            let pins: [u64; 8] = core::array::from_fn(|o| digest(o as u32 + 1, 1));
            for (orientation, pin) in (1u32..=8).zip(pins) {
                for threads in [2usize, 3, 8, 64] {
                    assert_eq!(
                        digest(orientation, threads),
                        pin,
                        "{} orientation {orientation}, {threads} threads",
                        fixture.name
                    );
                }
            }
            got.push((fixture.name, pins));
        }
        assert_eq!(got.as_slice(), MAIN_CROPPED_PINS.as_slice(), "{got:#x?}");
    }

    // ─────────────────────────────────────────────────────────────────────
    // SPEC-122 (SPEC-114 F-1): one-pixel `ActiveArea`s on the warped colour
    // path, so a change to `RadialMap::source`'s `m = 0` shortcut turns a
    // colour test red, not only the `RadialMap` unit tests.
    // ─────────────────────────────────────────────────────────────────────

    /// The one-pixel ring fixtures on the 24 × 20 `ca_sensor`:
    /// - `one-by-one`, `one-by-one-n1`: a 1 × 1 `ActiveArea` with `N = 3`
    ///   differing sets and with `N = 1`. The map's `m` is 0, so the pixel is
    ///   the optical centre and any `W` leaves it where it is;
    /// - `one-wide`: a 1 × 20 `ActiveArea` (one camera column through the
    ///   ring, `mx = 0` but `m > 0`) with `N = 3`.
    fn one_pixel_fixtures() -> Vec<RingFixture> {
        vec![
            RingFixture {
                name: "one-by-one",
                width: 24,
                height: 20,
                active: active(9, 11, 10, 12),
                list: ca_warp_list(&[CA_RED, CA_GREEN, CA_BLUE]),
            },
            RingFixture {
                name: "one-by-one-n1",
                width: 24,
                height: 20,
                active: active(9, 11, 10, 12),
                list: ca_warp_list(&[CA_GREEN]),
            },
            RingFixture {
                name: "one-wide",
                width: 24,
                height: 20,
                active: active(0, 11, 20, 12),
                list: ca_warp_list(&[CA_RED, CA_GREEN, CA_BLUE]),
            },
        ]
    }

    /// The developed mix of `sensor` (Rec. 709 luma) at `threads`.
    fn one_pixel_mix(sensor: &Sensor, src: &[u16], threads: usize) -> Vec<u16> {
        use crate::develop::{develop_with_into_threaded, output_dimensions_with, DevelopOptions};
        let options = DevelopOptions {
            mono_mix: Some([
                Rational {
                    num: 2126,
                    den: 10000,
                },
                Rational {
                    num: 7152,
                    den: 10000,
                },
                Rational {
                    num: 722,
                    den: 10000,
                },
            ]),
            ..DevelopOptions::default()
        };
        let (ow, oh) = output_dimensions_with(sensor, &options).unwrap();
        let mut dst = vec![0x5A5Au16; usize::try_from(ow * oh).unwrap()];
        develop_with_into_threaded(sensor, src, &mut dst, &options, threads).unwrap();
        dst
    }

    /// SPEC-122 AC (F-1): on a 1 × 1 `ActiveArea` every `W` is the identity,
    /// so each warped colour entry and the developed mix, single-thread and
    /// threaded, give the bytes of the same sensor with `OpcodeList3` removed.
    #[test]
    fn a_one_pixel_active_area_warps_as_the_identity() {
        for fixture in one_pixel_fixtures()
            .into_iter()
            .filter(|f| f.name.starts_with("one-by-one"))
        {
            let src = fixture.src();
            for orientation in [1u32, 6] {
                let warped = fixture.sensor(orientation);
                let mut plain = warped.clone();
                plain.opcode_list_3 = None;
                plain.opcode_lists[2] = false;
                assert_eq!(
                    crate::develop::output_dimensions(&warped).unwrap(),
                    (1, 1),
                    "{}",
                    fixture.name
                );
                let mut want_u16 = [0x5A5Au16; 3];
                develop_color_into(&plain, &src, &mut want_u16).unwrap();
                let mut want_f32 = [-1f32; 3];
                develop_color_f32_into(&plain, &src, &mut want_f32).unwrap();
                let want_mix = one_pixel_mix(&plain, &src, 1);
                for threads in [1usize, 2, 8] {
                    let case = format!(
                        "{} orientation {orientation}, {threads} threads",
                        fixture.name
                    );
                    let mut a = [0xA5A5u16; 3];
                    let mut b = [-2f32; 3];
                    if threads == 1 {
                        develop_color_into(&warped, &src, &mut a).unwrap();
                        develop_color_f32_into(&warped, &src, &mut b).unwrap();
                    } else {
                        develop_color_into_threaded(&warped, &src, &mut a, threads).unwrap();
                        develop_color_f32_into_threaded(&warped, &src, &mut b, threads).unwrap();
                    }
                    assert_eq!(a, want_u16, "{case}: u16");
                    assert_eq!(
                        b.map(f32::to_bits),
                        want_f32.map(f32::to_bits),
                        "{case}: f32"
                    );
                    assert_eq!(
                        one_pixel_mix(&warped, &src, threads),
                        want_mix,
                        "{case}: mix"
                    );
                }
            }
        }
    }

    /// The one-pixel fixtures' digests at orientations 1 to 8 (`ring_digest`,
    /// single-thread), computed on `main` (add09b7) before this spec.
    const MAIN_ONE_PIXEL_PINS: [(&str, [u64; 8]); 3] = [
        (
            "one-by-one",
            [
                0xc862a384b12d80b5,
                0xc862a384b12d80b5,
                0xc862a384b12d80b5,
                0xc862a384b12d80b5,
                0xc862a384b12d80b5,
                0xc862a384b12d80b5,
                0xc862a384b12d80b5,
                0xc862a384b12d80b5,
            ],
        ),
        (
            "one-by-one-n1",
            [
                0xc862a384b12d80b5,
                0xc862a384b12d80b5,
                0xc862a384b12d80b5,
                0xc862a384b12d80b5,
                0xc862a384b12d80b5,
                0xc862a384b12d80b5,
                0xc862a384b12d80b5,
                0xc862a384b12d80b5,
            ],
        ),
        (
            "one-wide",
            [
                0x92cae0aa4a671f38,
                0x92cae0aa4a671f38,
                0x44e8afff2078e888,
                0x44e8afff2078e888,
                0x92cae0aa4a671f38,
                0x44e8afff2078e888,
                0x44e8afff2078e888,
                0x92cae0aa4a671f38,
            ],
        ),
    ];

    /// SPEC-122 AC (F-1): the one-pixel fixtures give `main`'s bytes at every
    /// orientation, single-thread and threaded at T = 2, 3, 8 and 64.
    #[test]
    fn one_pixel_ring_fixtures_are_main_s_bytes() {
        let fixtures = one_pixel_fixtures();
        let got: Vec<(&str, [u64; 8])> = fixtures
            .iter()
            .map(|f| {
                (
                    f.name,
                    core::array::from_fn(|o| ring_digest(f, o as u32 + 1, 1)),
                )
            })
            .collect();
        assert_eq!(got.as_slice(), MAIN_ONE_PIXEL_PINS.as_slice(), "{got:#x?}");
        for (fixture, (_, pins)) in fixtures.iter().zip(MAIN_ONE_PIXEL_PINS) {
            for (orientation, pin) in (1u32..=8).zip(pins) {
                for threads in [2usize, 3, 8, 64] {
                    assert_eq!(
                        ring_digest(fixture, orientation, threads),
                        pin,
                        "{} orientation {orientation}, {threads} threads",
                        fixture.name
                    );
                }
            }
        }
    }

    /// `ca_warp_list(sets)` with `W`'s (the last set's) tangential terms set
    /// to `kt`.
    fn tangential_warp_list(sets: &[[f64; 4]], kt: [f64; 2]) -> Vec<u8> {
        let mut list = ca_warp_list(sets);
        // The params follow the 20-byte opcode header: the set count, then
        // six f64 per set (`kr0..kr3`, `kt0`, `kt1`), then the centre.
        let last = 20 + 4 + (sets.len() - 1) * 48;
        list[last + 32..last + 40].copy_from_slice(&kt[0].to_be_bytes());
        list[last + 40..last + 48].copy_from_slice(&kt[1].to_be_bytes());
        list
    }

    /// SPEC-114 AC4 (mutant 9): a warped colour sensor whose `W` has a
    /// tangential term is refused with `UnsupportedWarpTangentialTerms`
    /// before any band runs, so `dst` keeps its sentinel, at T = 1 and 8,
    /// `u16` and `f32`.
    #[test]
    fn a_tangential_colour_warp_is_refused_before_any_write() {
        for list in [
            tangential_warp_list(&[[1.0, -0.35, 0.12, -0.04]], [0.0, 1e-3]),
            tangential_warp_list(&[[1.0, -0.35, 0.12, -0.04]], [-2e-3, 0.0]),
        ] {
            let mut sensor = ca_sensor(list);
            sensor.width = 40;
            sensor.height = 44;
            sensor.active_area = active(3, 2, 43, 38);
            let src: Vec<u16> = (0..40u32 * 44)
                .map(|i| u16::try_from((i * 7919 + 1234) % 50000 + 3000).unwrap())
                .collect();
            let (ow, oh) = crate::develop::output_dimensions(&sensor).unwrap();
            let n = usize::try_from(ow * oh * 3).unwrap();
            for threads in [1usize, 8] {
                let mut a = vec![0xA5A5u16; n];
                let mut b = vec![-1f32; n];
                let results = if threads == 1 {
                    [
                        develop_color_into(&sensor, &src, &mut a),
                        develop_color_f32_into(&sensor, &src, &mut b),
                    ]
                } else {
                    [
                        develop_color_into_threaded(&sensor, &src, &mut a, threads),
                        develop_color_f32_into_threaded(&sensor, &src, &mut b, threads),
                    ]
                };
                for r in results {
                    assert!(
                        matches!(r, Err(Error::UnsupportedWarpTangentialTerms { .. })),
                        "T = {threads}: {r:?}"
                    );
                }
                assert!(a.iter().all(|&v| v == 0xA5A5), "u16 written, T = {threads}");
                assert!(
                    b.iter().all(|v| v.to_bits() == (-1f32).to_bits()),
                    "f32 written, T = {threads}"
                );
            }
        }
    }
}
