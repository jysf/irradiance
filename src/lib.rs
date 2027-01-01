//! `irradiance` — a permissively-licensed, pure-Rust library that reads
//! camera RAW files and develops them into images: sensor data in, pixels
//! and metadata out.
//!
//! This crate does **no I/O**, ships **no CLI**, and depends on **no async
//! runtime** (constraint `library-not-application`, `guidance/constraints.yaml`).
//! The `irr` binary alongside this crate is an internal dev/oracle tool only
//! and is never part of the public API — see `src/bin/irr.rs`.
//!
//! # Panic policy
//!
//! RAW is attacker-influenced binary input (vendor-supplied offsets, tile
//! tables, Huffman tables). Every fallible read on a parse/decode path
//! returns a typed [`Error`] instead of panicking. This is enforced
//! mechanically, not only by review: the five lints below are `deny`-level
//! here and are only relaxed in `#[cfg(test)]` and in `src/bin/irr.rs`,
//! neither of which is a library path.
//!
//! That claim is itself checked. `scripts/lint-red-proof.sh` (CI job
//! `lint-policy-red-proof`, `DEC-009`) runs clippy over a temp-dir copy of
//! this crate three times: once **unmutated**, which must pass; once with one
//! violation per lint injected after the attribute prologue, which must fail
//! with all five lints firing *at the injected lines*; and once more without
//! CI's blanket `-D warnings`, which must also fail — that last run is what
//! pins the block below at `deny` rather than `warn`.
//!
//! The unmutated run is the **control**, and it is the load-bearing part: it
//! is what makes a failure of the mutated run attributable to the injection
//! rather than to a syntax error, a broken copy, or a toolchain fault. Delete
//! the block below, weaken it to `allow`, downgrade it to `warn`, or drop a
//! single lint from it, and the proof fails — which is the only reason the
//! sentence above is allowed to say "mechanically".
//!
//! What the proof does **not** establish: that code in a module carrying its
//! own `#[allow(...)]` is covered. It pins the policy at the crate root.
//! Nor do the lints see every panic: a standard-library call can still panic
//! on its own preconditions (a length mismatch in `copy_from_slice`, a zero
//! `step_by`), so each such call is guarded by an explicit check before it.
//! Fuzzing samples inputs rather than covering them all, and a failed
//! allocation aborts the process rather than returning an [`Error`]; bound
//! plane size up front with your own `max_pixels` budget in
//! [`plane::validate`].
//!
//! See constraint `no-panics-on-untrusted-input` in `guidance/constraints.yaml`
//! and AGENTS.md §11/§12.
//!
//! `SPEC-001` scaffolded the crate; `SPEC-003` added [`ifd`], the TIFF/IFD
//! container reader and its fuzz target; `SPEC-004` added the develop
//! pipeline's remaining DNG integer tags (`BlackLevel`, `WhiteLevel`,
//! `ActiveArea`, `DefaultCropOrigin`/`Size`, `Orientation`, opcode-list
//! presence) as typed extraction; `SPEC-007` added `RATIONAL` and made the
//! extraction path obey `DEC-012`'s structure/interpretation split — a
//! malformed *interpretation* tag costs that field, never the plane;
//! `SPEC-012` added [`plane`], the sensor-plane unpacker (`DEC-008`'s
//! two-path rule, selected by `bits_per_sample % 8`) — the first spec that
//! produces pixels rather than tags. `SPEC-014` added [`develop`], turning
//! that plane into an image: levels normalization (`DEC-018`) and the
//! `ActiveArea` → `DefaultCrop` (`DEC-019`) → `Orientation` geometry — the
//! first spec with no oracle at all (`DEC-004`; `SPEC-015` is the analytic
//! oracle that will cover it). `SPEC-018` added [`opcode`] (the `OpcodeList`
//! byte-stream parser, DNG 1.7.0.0 Chapter 7 — big-endian regardless of the
//! file's own byte order) and [`warp`] (the `WarpRectilinear` resampler),
//! applied inside `develop_into` after levels normalization, over the full
//! `ActiveArea` window, and BEFORE `DefaultCrop` extracts the final image
//! area and `Orientation` reorients it (`DEC-024` Finding 1 — the
//! design-time assumption that the warp ran after cropping and orientation
//! was backwards; this sentence stated that pre-correction order in the very
//! commit, `40f5d45`, that corrected the code). `SPEC-017` extended [`opcode`]
//! with `Opcode::FixBadPixelsConstant` (`OpcodeID` 4, DNG 1.7.0.0 Chapter 7 —
//! `SPEC-017`'s own handoff mis-cited this as Chapter 6, corrected in
//! `src/opcode.rs`'s module doc) and added its applier,
//! [`develop::apply_fix_bad_pixels_constant`] (a 3x3 median-of-valid-
//! neighbours, this build's own algorithm since the spec names only the
//! marker value and leaves the kernel unspecified), applied inside
//! `develop_into` on the raw plane BEFORE levels normalization — the
//! opposite end of the pipeline from `SPEC-018`'s warp stage. `SPEC-019`
//! added [`tone`], the display-encode layer: the sRGB OETF (IEC 61966-2-1) as
//! three committed, table-driven encoders ([`tone::to_linear_f32_into`],
//! [`tone::encode_srgb16_into`], [`tone::encode_srgb8_into`]) that turn
//! `develop_into`'s scene-linear `u16` into scene-linear `f32` or
//! display-referred 8-/16-bit sRGB — an additive layer that does not reopen
//! `DEC-018` (`develop_into` stays scene-linear). `SPEC-030` added
//! [`demosaic`], the first PROJ-002 colour step: a **bilinear** baseline
//! demosaic ([`demosaic::demosaic_into`]) that turns STAGE-006's bit-exact
//! Bayer mosaic plane into a 3-channel, interleaved, **camera-space linear**
//! RGB image (`u16`, same representation as `DEC-018`), driven by the parsed
//! `Cfa` pattern (not hard-coded RGGB) with a phase-preserving reflect border.
//! It is pure interpolation — no white balance, no colour matrix, no levels
//! (STAGE-008) — so its output reads greenish/flat; the quality kernel
//! (clean-room Malvar-He-Cutler) swaps in at `SPEC-031` against the same
//! harness. `SPEC-033` added [`color`], STAGE-008's colour transform: white
//! balance (`AsShotNeutral`) + camera→XYZ (`ForwardMatrix1`, else inverted
//! `ColorMatrix1`; single illuminant) + XYZ(D50)→linear-sRGB folded into one
//! committed-`f64` 3×3 matrix ([`color::to_srgb_linear_into`]), and the mosaic
//! compose ([`color::develop_color_into`]) that normalizes levels per CFA
//! colour, demosaics, and applies it — the first display-referred colour render
//! (`DEC-033`; the `tone` OETF still does the final sRGB encode, `DEC-025`).
//! `SPEC-049` fused that compose from three buffered passes into two
//! (level-normalise once into a rolling row cache, colour matrix straight into
//! `dst`, one `width·height` green plane the only scratch) and added
//! [`color::develop_color_f32_into`], a scene-linear `f32` entry point equal to
//! `to_linear_f32_into(develop_color_into(..))` to the bit — the `u16` render is
//! unchanged (`DEC-042`). `SPEC-050` made that compose crop and orient to the
//! same geometry as [`develop::develop_into`] — `ActiveArea` → `DefaultCrop` →
//! `Orientation`, output at [`develop::output_dimensions`], the masked border
//! dropped — by scattering each developed pixel to its output slot as the fused
//! kernel emits it; the kept pixels' colours are unchanged (`DEC-043`).
//! `SPEC-051` added opt-in parallelism as three additive siblings —
//! [`demosaic::demosaic_into_threaded`], [`color::develop_color_into_threaded`]
//! and [`color::develop_color_f32_into_threaded`] — that split the **output**
//! rows into bands over `std::thread::scope` (no dependency, no `unsafe`);
//! `threads <= 1` is the single-thread call, and any thread count is
//! byte-identical to it. The colour 90° rotations (orientations 5–8) fall back
//! to the single-thread develop (`DEC-044`).
//! Later waves added the SOF-3 lossless-JPEG (`Compression 7`) plane decode
//! (PROJ-003), and tiled planes, embedded previews, develop options, plane
//! units and the `OpcodeList2` `GainMap` (PROJ-004); the CHANGELOG records
//! each.
//! Still absent, by design:
//! `ASCII` and the signed field types (no DNG tag PROJ-001 reads needs them
//! yet).

#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::arithmetic_side_effects
)]

pub mod color;
pub mod demosaic;
pub mod develop;
pub mod ifd;
pub mod opcode;
pub mod plane;
pub mod tone;
pub mod warp;

/// Writing DNG files, behind the `write` feature (`DEC-055`, `SPEC-061`).
#[cfg(feature = "write")]
pub mod dng;

/// The two types the writer's [`Error`] variants carry, compiled in every
/// build so `Error`'s shape does not depend on features (`DEC-080`). Named
/// publicly at `dng::write` when the `write` feature is on.
mod write_types;

// The SOF-3 lossless-JPEG decoder (DNG `Compression 7`, ITU-T T.81 Annex H).
// Crate-internal (`pub(crate)`): the container wiring and the public surface
// are STAGE-010's call, not this module's. `SPEC-036` built its entropy
// front-end (marker/frame parse, the `0xFF`-destuffing JPEG bit reader, DC
// Huffman decode to per-sample differences); `SPEC-037` adds predictor
// reconstruction in the same module. Patent clearance + provenance: `DEC-035`.
//
// A plain comment, not `///` (PATCH-007): an outer doc here merges with the
// module's own `//!` docs, and rustdoc then resolves those docs' links from
// the crate root, where `parse_headers`, `HuffTable` and the rest are not in
// scope (14 unresolved links in the private-items doc build).
mod ljpeg;

/// The committed, generated sRGB OETF encode tables backing [`tone`]. Private:
/// it is data, not API — `examples/gen-tone-table.rs` writes it, `just
/// gen-tone-table` regenerates it. See `DEC-025`.
mod tone_table;

use core::fmt;

/// The develop **algorithm epoch** — bumped whenever the develop pipeline's
/// output changes for the same input bytes (a new or changed opcode, a tone
/// change, a geometry fix), **independently of the crate's semver**. The crate
/// version (`Cargo.toml`) tracks API compatibility and stays on one semver
/// line across many epochs; this string tracks output identity.
///
/// It exists for downstream determinism, not for this library's own use.
/// `crustyimg` folds it into its build-cache key, so `crustyimg build
/// --frozen` re-develops a RAW when the algorithm that produced the cached
/// pixels has changed even though no source byte and no crate version did —
/// the one signal a lockfile cannot carry. Bump it (`"2"`, `"3"`, …) in the
/// same change that alters develop output; leave it alone for changes that
/// cannot (docs, tests, refactors that are bit-identical). See `DEC-028`.
///
/// `"5"`: SPEC-075 (`DEC-068` §4) rounds a fractional `BlackLevel` instead of
/// taking black 0, and the colour develop indexes `BlackLevelRepeatDim`.
///
/// `"6"`: SPEC-059 (`DEC-069` §5) applies every `OpcodeList2` `GainMap` on
/// both develop paths, so a file whose `GainMap`s are all optional, developed
/// before with them skipped, now develops with them applied.
///
/// `"7"`: SPEC-078 (`DEC-070`) scales black-subtracted samples by white minus
/// the maximum black, as the DNG specification's Rescaling step defines, on
/// the colour develop and on mono [`develop::BlackLevels::PerPosition`]. Output changes
/// only for a file whose blacks differ by position; every mono default develop
/// is unchanged.
///
/// `"8"`: SPEC-085 (`DEC-076`) applies `AnalogBalance` and, under the
/// calibration-signature rule, `CameraCalibration1/2` on the colour develop,
/// and runs the `NeutralToXY` illuminant weight to convergence. Colour output
/// changes on every dual-illuminant file; mono output does not.
///
/// `"9"`: SPEC-115 (`DEC-096`) corrects the first-row prediction of a
/// lossless-JPEG restart interval: the first row of each interval predicts
/// from the left, as T.81 H.1.2.1 says, where it predicted from the row above.
/// The develop output changes only for a SOF-3 plane with a nonzero restart
/// interval and a predictor from 2 to 7; no held file is one. A stream whose
/// interval is not whole rows is now refused
/// ([`Error::LjpegRestartIntervalNotWholeRows`]). This is STAGE-042's one bump.
/// SPEC-116 (`DEC-097`) changes output under it too: an uncompressed 12- or
/// 14-bit row that is not whole bytes now starts on a byte, as TIFF 6.0 says,
/// which corrects a 14-bit plane whose width is one more than a multiple of 4
/// in strips of 2 or 3 rows and accepts the planes the continuous reading
/// refused; no held file is one. SPEC-117 (`DEC-098`) changes output under it
/// too: a lossless-JPEG category-16 code in a DNG before 1.1 is read with the
/// 16 extra bits Adobe's encoder wrote then, so such a plane, silently wrong or
/// refused before, decodes as Adobe's SDK decodes it; no held file is one.
/// SPEC-098 (`DEC-086`) changes colour output under it too, without a bump of
/// its own: the colour develop now applies an optional first
/// `FixBadPixelsConstant` in `OpcodeList1`, which 0.2.7 skipped, so such a
/// file's colour output changes wherever a photosite inside the `ActiveArea`
/// equals `Constant`. (0.3.0 also refused a malformed optional
/// `FixBadPixelsConstant`, `GainMap` or `WarpRectilinear` anywhere in
/// `OpcodeList1`, which developed before; SPEC-126, `DEC-104`, undoes that for
/// the colour family: an optional opcode whose parameter block cannot be read
/// is skipped, as 0.2.7 skipped it, and the mono develop still refuses it.) Mono
/// output does not change; no held file is one.
///
/// **The developed mix** (`SPEC-093`, `DEC-084` item 8,
/// [`develop::DevelopOptions::mono_mix`]) is fixed by the pair
/// (`DEVELOP_VERSION`, [`color::MONO_MIX_VERSION`]) and the options, weights
/// included. A change to where the mix sits in the develop, to the strip
/// routing's output or to the opcode set it applies bumps this; a change to
/// the mixer's own arithmetic bumps `MONO_MIX_VERSION`. `SPEC-093` added the
/// option without a bump: no existing output changed.
pub const DEVELOP_VERSION: &str = "9";

/// libFuzzer entry for the SOF-3 lossless-JPEG decoder (`ljpeg::decode_into`,
/// one- or two-component — `SPEC-046`) — `SPEC-038`, `DEC-036`.
///
/// Compiled in **only** under the `fuzzing` cargo feature, which the separate
/// `irradiance-fuzz` crate turns on (`fuzz/Cargo.toml`). A default `cargo
/// build` and the published crate leave it out, so `ljpeg` stays `pub(crate)`
/// and the real public decode surface remains STAGE-010's call. `#[doc(hidden)]`
/// because it is a fuzz hook, not API — it never appears in `cargo doc`.
///
/// It parses the header to learn the plane dimensions, bounds `lines ×
/// samples_per_line` with checked arithmetic against a cap (mirroring
/// `fuzz/fuzz_targets/plane.rs`: declining to chase an OOM on a forged `65535 ×
/// 65535` is this harness's choice, not a weakened library guarantee —
/// `ljpeg::decode_into` would reject such a buffer with
/// [`Error::LjpegPlaneWrongLength`] in any case), allocates a capped `u16`
/// plane, and drives the decoder; a typed error itself is not inspected. Every
/// byte string returns; nothing panics (`no-panics-on-untrusted-input`). It is
/// held to the five-lint panic-free policy because it is compiled under
/// `--all-features`.
///
/// `SPEC-053` (`DEC-047`, amended by `SPEC-119`, `DEC-100`): on every header
/// that parses it also runs both frame bindings, the strip's sample-count
/// check (`plane::check_strip_samples`) and the tile's shape check
/// (`plane::check_tile_shape`), and returns whether their invariants held —
/// the frame's own effective shape (`samples_per_line × components` by
/// `lines`) passes both; its non-square transpose passes the strip check and
/// the tile check refuses it with [`Error::LjpegReshapedTileUnsupported`]; a
/// shape one line shorter is refused by both with
/// [`Error::LjpegPlaneShapeMismatch`]; and a `decode_into` `Ok` returns the
/// same frame the pre-decode parse saw (so `Ok` implies the decoded shape is
/// the buffer's intended shape). The sampling-factor guard
/// ([`Error::LjpegUnsupportedSampling`]) runs inside `parse_headers` on every
/// input. `false` is an invariant violation the fuzz target turns into a
/// crash; a rejected or oversized input is `true` (a typed error is success).
#[cfg(feature = "fuzzing")]
#[doc(hidden)]
#[must_use]
pub fn __fuzz_ljpeg(data: &[u8]) -> bool {
    // The allocation THIS ENTRY is willing to make (see the `plane.rs` note).
    const MAX_PIXELS: u64 = 4_000_000;

    let Ok((frame, _table, _offset)) = ljpeg::parse_headers(data) else {
        // A rejected header is a success for the target: a typed error, never
        // a panic.
        return true;
    };

    // The frame bindings (`DEC-100`), on every parsed header. A strip binds
    // the sample count and a tile the shape, so: the frame's own effective
    // shape passes both; when it is not square, its transpose (the same count
    // in another shape) passes the strip check and is refused by the tile
    // check as unsupported; and a shape one line shorter (a different count)
    // is refused by both as a shape mismatch.
    let effective_width =
        u32::from(frame.samples_per_line).saturating_mul(u32::from(frame.components));
    let lines = u32::from(frame.lines);
    if plane::check_strip_samples(&frame, effective_width, lines).is_err()
        || plane::check_tile_shape(&frame, effective_width, lines).is_err()
    {
        return false;
    }
    if effective_width != lines
        && (plane::check_strip_samples(&frame, lines, effective_width).is_err()
            || !matches!(
                plane::check_tile_shape(&frame, lines, effective_width),
                Err(Error::LjpegReshapedTileUnsupported { .. })
            ))
    {
        return false;
    }
    // One line shorter. A frame of zero lines has no shorter shape, and with a
    // zero effective width every shape holds zero samples (the counts agree),
    // so only a nonzero width and line count are checked.
    if let Some(shorter) = lines.checked_sub(1) {
        if effective_width != 0
            && (!matches!(
                plane::check_strip_samples(&frame, effective_width, shorter),
                Err(Error::LjpegPlaneShapeMismatch { .. })
            ) || !matches!(
                plane::check_tile_shape(&frame, effective_width, shorter),
                Err(Error::LjpegPlaneShapeMismatch { .. })
            ))
        {
            return false;
        }
    }

    // `Nf · X · Y`: the two-component column-interleave plane is `2·X` wide
    // (SPEC-046), so a two-component header must size `out` by its component
    // count or `decode_into` would always reject it with a length error before
    // the decode path is fuzzed at all.
    let Some(pixels) = u64::from(frame.lines)
        .checked_mul(u64::from(frame.samples_per_line))
        .and_then(|p| p.checked_mul(u64::from(frame.components)))
    else {
        return true;
    };
    if pixels > MAX_PIXELS {
        return true;
    }
    let Ok(len) = usize::try_from(pixels) else {
        return true;
    };
    let mut out = vec![0u16; len];
    match ljpeg::decode_into(data, &mut out) {
        // `Ok` must report the frame the shape check bound: a decode that
        // "succeeded" with a different shape is exactly the silent garble.
        Ok(decoded) => decoded == frame,
        Err(_) => true,
    }
}

/// libFuzzer entry for the required-processing check
/// (`opcode::check_lists`, the `pub(crate)` raw-bytes body of
/// [`opcode::check_required_processing`]) — `SPEC-054`,
/// `DEC-049`. Same `fuzzing`-feature gating and `#[doc(hidden)]` rationale as
/// [`__fuzz_ljpeg`]: compiled in only for the `irradiance-fuzz` crate, so the
/// raw-bytes body stays internal (the `Sensor`-level check is public since
/// `SPEC-056`).
///
/// Runs `lists` (`OpcodeList1`/`2`/`3`) through the check for four develop
/// paths and returns `[mono_ok, colour_ok, mono_mix_ok, sensor_geometry_ok]`,
/// so the fuzz target can assert the path chain (`SPEC-098`): each path
/// applies a superset of the one before it in Colour, MonoMix,
/// SensorGeometry, Mono, so whatever a path accepts, every later path must
/// accept. Never panics.
#[cfg(feature = "fuzzing")]
#[doc(hidden)]
pub fn __fuzz_required_processing(lists: [Option<&[u8]>; 3]) -> [bool; 4] {
    let ok = |path| opcode::check_lists(lists, [false; 3], path).is_ok();
    [
        ok(opcode::DevelopPath::Mono),
        ok(opcode::DevelopPath::Colour),
        ok(opcode::DevelopPath::MonoMix),
        ok(opcode::DevelopPath::SensorGeometry),
    ]
}

/// libFuzzer entry for the per-plane `WarpRectilinear` parse (`SPEC-099`,
/// `DEC-087` item 1): the crate-private first-warp walk with every set, and the
/// description [`opcode::sensor_geometry_warp`] returns for a sensor whose
/// `CFAPlaneColor` is `plane_color` (`None`: no CFA). Same `fuzzing`-feature
/// gating and `#[doc(hidden)]` rationale as [`__fuzz_ljpeg`]. Never panics.
#[cfg(feature = "fuzzing")]
#[doc(hidden)]
pub fn __fuzz_warp_planes(
    list: &[u8],
    plane_color: Option<&[u8]>,
) -> Result<Option<opcode::SensorGeometryWarp>, Error> {
    let Some(planes) = opcode::first_warp_planes(list)? else {
        return Ok(None);
    };
    opcode::describe_warp_planes(&planes, plane_color).map(Some)
}

/// libFuzzer entry for the colour family's skipping lookups (`SPEC-126`,
/// `DEC-104`): `[first FixBadPixelsConstant's Constant, first WarpRectilinear's
/// set count]`, each `Ok(None)` when the opcode is absent or its optional first
/// instance was skipped. The fuzz target compares them with the strict walks.
/// Same `fuzzing`-feature gating and `#[doc(hidden)]` rationale as
/// [`__fuzz_ljpeg`]. Never panics.
#[cfg(feature = "fuzzing")]
#[doc(hidden)]
pub fn __fuzz_skipping_lookups(list: &[u8]) -> [Result<Option<u32>, Error>; 2] {
    [
        opcode::first_fix_bad_pixels_constant_skipping(list),
        opcode::first_warp_planes_skipping(list)
            .map(|found| found.and_then(|planes| u32::try_from(planes.len).ok())),
    ]
}

/// Errors produced while reading or developing a RAW file.
///
/// Every fallible path in this crate returns this type rather than
/// panicking (constraint `no-panics-on-untrusted-input`). `#[non_exhaustive]`
/// because later specs (SPEC-003 onward: the IFD reader, the tag model, the
/// plane unpacker) will add variants, and a match against this enum outside
/// the crate must not be able to assume today's variant set is complete.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// The input ended before the expected data could be read.
    ///
    /// `at` is the byte offset the read started at; `len` is the number of
    /// bytes that were needed from that offset.
    Truncated {
        /// Byte offset the truncated read started at.
        at: usize,
        /// Number of bytes the read needed but did not have.
        len: usize,
    },

    /// The first two bytes were neither `II` nor `MM`, so this is not a TIFF
    /// container (TIFF 6.0 §2, "Image File Header").
    NotTiff {
        /// The two bytes actually found.
        mark: [u8; 2],
    },

    /// The byte-order mark was valid but the version word was not 42.
    UnsupportedTiffVersion {
        /// The version word actually found.
        version: u16,
    },

    /// An IFD offset was reached twice. The cycle guard — a `SubIFD` chain
    /// that points at itself terminates here instead of recursing forever.
    CyclicIfd {
        /// The offset that was about to be visited a second time.
        offset: u32,
    },

    /// `SubIFD` recursion went deeper than [`ifd::MAX_IFD_DEPTH`].
    IfdDepthExceeded {
        /// The depth limit that was exceeded.
        limit: u32,
    },

    /// The walk reached [`ifd::MAX_IFDS`] directories. A chain long enough to
    /// hit this is hostile even when it is acyclic.
    TooManyIfds {
        /// The IFD-count limit that was reached.
        limit: usize,
    },

    /// The IFD entry tables walked so far declare more bytes, in total, than
    /// the whole file holds (`DEC-046`, `SPEC-052`).
    ///
    /// Every table must lie inside the file, but tables at *distinct* offsets
    /// may overlap the same bytes, so without this bound a small file could
    /// drive a parse of millions of entries. A well-formed file's tables are
    /// disjoint and sum to at most its length, so this never fires on one.
    IfdTableBytesExceedFile {
        /// The running total of `count × 12` table bytes at the point of
        /// rejection (including the IFD that tipped it over).
        declared: u64,
        /// The length of the whole file, in bytes.
        file_len: usize,
    },

    /// A tag was present but carried a field type this reader does not read as
    /// an integer. The wider type model is `SPEC-004`'s.
    UnexpectedFieldType {
        /// The tag whose type was unexpected.
        tag: u16,
        /// The TIFF field type found (TIFF 6.0 §2, "Types").
        field_type: u16,
    },

    /// `count × sizeof(type)` overflowed, or a value did not fit the type it
    /// was being converted into.
    ValueOverflow {
        /// The tag whose size arithmetic overflowed.
        tag: u16,
    },

    /// A `RATIONAL` value's shape is malformed: a zero denominator, or a
    /// ratio that is not an integer. `SPEC-007`/`SPEC-004` FU-17 — DNG
    /// permits `RATIONAL` for several tags this reader extracts, and reading
    /// one exactly is preferred, but a malformed one costs only the field it
    /// came from when the caller is an interpretation tag (`DEC-012`).
    MalformedRationalValue {
        /// The tag carrying the malformed ratio.
        tag: u16,
        /// The numerator as read from the file.
        numerator: u32,
        /// The denominator as read from the file.
        denominator: u32,
    },

    /// A `RATIONAL` (unsigned, type 5) numerator or denominator exceeded
    /// `i32::MAX` while being read as a signed [`ifd::Rational`]
    /// (`SPEC-026`, [`ifd::Container::rationals`]). The narrowing is
    /// `i32::try_from`, so a value past the signed range is this typed error
    /// rather than a silent wrap — the `no-panics-on-untrusted-input` discipline
    /// applied to the one lossy conversion the reader makes.
    RationalValueOutOfRange {
        /// The tag carrying the out-of-range value.
        tag: u16,
        /// The unsigned value that did not fit `i32`.
        value: u32,
    },

    /// A tag declared more values than [`ifd::MAX_TAG_VALUES`]. Bounds
    /// allocation from a hostile `count` independently of the file's length.
    TagTooLarge {
        /// The tag with the outsized count.
        tag: u16,
        /// The count the file declared.
        count: u32,
        /// The limit that was exceeded.
        limit: usize,
    },

    /// A tag the caller required is not present in the IFD.
    MissingTag {
        /// The absent tag.
        tag: u16,
    },

    /// An offset in the file is larger than this platform can address.
    OffsetOutOfRange {
        /// The offset that could not be represented as a `usize`.
        offset: u32,
    },

    /// No IFD matched the sensor-plane selection rule
    /// (`NewSubfileType == 0 && PhotometricInterpretation == 34892 &&
    /// SamplesPerPixel == 1`).
    NoSensorIfd,

    /// No IFD matched the sensor-plane rule outright, **and** at least one
    /// IFD's identifying tag (`NewSubfileType`, `PhotometricInterpretation`,
    /// or `SamplesPerPixel`) could not be read at all — that IFD's identity
    /// is *unknown*, not "not the sensor". Returned instead of a bare
    /// [`Error::NoSensorIfd`] so a malformed tag on the true sensor IFD does
    /// not silently masquerade as "this file has no raw plane" (`DEC-012`;
    /// `SPEC-004` FU-11).
    NoSensorIfdCandidatesMalformed {
        /// `(ifd_index, tag)` for every IFD whose identity could not be
        /// determined — `tag` is whichever identifying tag failed to read.
        candidates: Vec<(usize, u16)>,
    },

    /// The sensor plane is compressed and this library does not decode that
    /// compression. Three of the seven corpus files land here, and landing
    /// here **is** the clean rejection.
    UnsupportedCompression {
        /// The TIFF `Compression` code found.
        compression: u32,
    },

    /// `BitsPerSample` is not one of the widths [`plane::unpack_into`] knows —
    /// `{8, 12, 14, 16}` (`SPEC-012`, `DEC-008`). A width outside that set is
    /// refused rather than guessed at: `DEC-008`'s two-path rule is defined
    /// for these four, and a fifth would need its own decision, not a
    /// fallback.
    UnsupportedBitDepth {
        /// The `BitsPerSample` value found.
        bits: u32,
    },

    /// The sensor IFD's `StripOffsets`/`StripByteCounts` cannot be assembled
    /// into a plane: the two tags carry a **different** number of values, or
    /// there are zero strips. `SPEC-028` lifted `SPEC-012`'s single-strip
    /// restriction — `N` strips (`N >= 1`) now assemble into the plane, each
    /// unpacked independently (`DEC-008`) — so this no longer fires on a
    /// well-formed multi-strip plane. It fires on the two genuinely
    /// unassemblable shapes: a count mismatch between the two tags, and an
    /// empty strip list (a plane with neither strip nor tile tags). Tiled
    /// planes (`SPEC-058`) take their own path and their own errors
    /// ([`Error::InvalidTileLayout`], [`Error::StripsAndTiles`],
    /// [`Error::UnsupportedTileRowBits`]).
    UnsupportedStripLayout {
        /// `StripOffsets.len()`.
        strip_offsets: usize,
        /// `StripByteCounts.len()`.
        strip_byte_counts: usize,
    },

    /// `SPEC-058` (`DEC-056`). A tiled plane's tile table cannot describe the
    /// plane: `TileWidth` or `TileLength` is absent or zero, or `TileOffsets`
    /// and `TileByteCounts` do not both hold exactly `ceil(width / TileWidth) ×
    /// ceil(height / TileLength)` entries (computed in `u64`, so a product past
    /// `u32` cannot wrap into a false match). Checked by [`plane::validate`]
    /// and [`plane::unpack_into`] alike, before any tile byte is read.
    InvalidTileLayout {
        /// `TileWidth`, or `0` when absent.
        tile_width: u32,
        /// `TileLength`, or `0` when absent.
        tile_length: u32,
        /// `TileOffsets.len()`.
        tile_offsets: usize,
        /// `TileByteCounts.len()`.
        tile_byte_counts: usize,
        /// The tile count the plane geometry requires, or `0` when it cannot be
        /// computed (a zero or absent tile dimension).
        expected_tiles: u64,
    },

    /// `SPEC-058`. The sensor IFD carries **both** strip tags
    /// (`StripOffsets`/`StripByteCounts`) and tile tags. TIFF 6.0 §15 makes the
    /// two layouts mutually exclusive, so the plane's location is ambiguous and
    /// neither reading is guessed at.
    StripsAndTiles {
        /// `StripOffsets.len()`.
        strip_offsets: usize,
        /// `TileOffsets.len()`.
        tile_offsets: usize,
    },

    /// `SPEC-058` (`DEC-056`). An **uncompressed** tiled plane whose tile row,
    /// `TileWidth × BitsPerSample` bits, is not a whole number of bytes. TIFF
    /// 6.0, this reader's per-strip stream rule (`DEC-008`) and dnglab disagree
    /// on how such rows are packed (the `SPEC-057` probe), so the plane is
    /// refused rather than read under an unsettled rule.
    UnsupportedTileRowBits {
        /// `TileWidth`.
        tile_width: u32,
        /// `BitsPerSample`.
        bits: u32,
    },

    /// `SPEC-062` (`DEC-057`). A preview IFD (`NewSubfileType` 1 or 65537)
    /// whose bytes cannot be returned as one contiguous slice of the input:
    /// it is tiled, it is an old-style `JPEGInterchangeFormat` preview with no
    /// strips, or its strips do not each start where the previous one ends.
    /// Yielded as one item by [`ifd::Container::previews`], which then moves on
    /// to the next IFD.
    UnsupportedPreviewLayout {
        /// Index of the preview IFD in [`ifd::Container::ifds`].
        ifd_index: usize,
        /// Which unsupported layout it is.
        layout: UnsupportedPreview,
    },

    /// `SPEC-062` (`DEC-057`). A preview IFD has no usable strip table:
    /// `StripOffsets` or `StripByteCounts` is absent, the two counts differ, or
    /// there are zero strips. Yielded as one item by
    /// [`ifd::Container::previews`], which then moves on to the next IFD.
    InvalidPreviewLayout {
        /// Index of the preview IFD in [`ifd::Container::ifds`].
        ifd_index: usize,
        /// The `StripOffsets` count, `0` when absent.
        strip_offsets: usize,
        /// The `StripByteCounts` count, `0` when absent.
        strip_byte_counts: usize,
    },

    /// A multi-strip plane (`N > 1` strips) carries no usable `RowsPerStrip`,
    /// so the per-strip row partition is undefined and the strips cannot be
    /// mapped to rows. `SPEC-028`: `RowsPerStrip` is **required** once a plane
    /// is split into more than one strip. A single strip is the whole plane and
    /// needs none; a multi-strip plane without it (or with a zero) is this typed
    /// error, never a panic or a silent guess at the band height.
    MissingRowsPerStrip {
        /// The number of strips found (always `> 1` when this fires).
        strips: usize,
    },

    /// The layer-0 invariant does not hold: a strip's packed size, its rows ×
    /// `ceil(width × bits_per_sample / 8)` bytes (each row starts on a byte,
    /// TIFF 6.0 §3, `DEC-097`), in bits, does not equal `StripByteCounts × 8`;
    /// or the strips do not cover the plane. `AGENTS.md` §12 bar 3 —
    /// this check is free and needs no oracle tooling, but it does **not** catch
    /// a per-sample byte-swap: `SPIKE-002`'s byte-swapped plane had the right
    /// total length and passed it. `DEC-008`'s `max <= WhiteLevel` assertion
    /// caught that one; `DEC-029` retired the assertion (a sample above
    /// `WhiteLevel` is legal), so the byte-swap guard now rests on the bit-exact
    /// oracle (`SPEC-025`). Both sides are carried in **bits**. For whole-byte
    /// rows the padded size is [`ifd::Sensor::packed_bits`]'s unpadded product.
    PackedSizeMismatch {
        /// The padded size, in bits: `rows × ceil(width × bits_per_sample / 8)
        /// × 8` for one strip (its own rows), or for the whole plane when the
        /// strips do not cover it. A tile's is its full `TileWidth ×
        /// TileLength × bits_per_sample`.
        expected_bits: u64,
        /// `StripByteCounts × 8`, in bits; for the plane, the padded size of
        /// the rows the strips covered.
        strip_bits: u64,
    },

    /// The caller's destination buffer does not hold exactly
    /// `width × height` samples. `unpack_into` takes no allocator
    /// (`library-not-application`; `DEC-002` is unresolved on `no_std` +
    /// `alloc`) — the caller owns the buffer, and its length is the one
    /// thing this error can check before writing into it.
    PlaneBufferWrongLength {
        /// `width × height`, the required length.
        expected: u64,
        /// `dst.len()` as given.
        actual: usize,
    },

    /// `SPEC-068` (`DEC-063`). The [`plane::Unit`] handed to
    /// [`plane::unpack_unit_into`] is not a unit of this sensor's plane: its
    /// source strip or tile row does not exist, or its rows are not rows that
    /// source can yield (a unit from another sensor, say). Checked against the
    /// layout before `dst` is judged or written, so a foreign unit with a
    /// wrong-length `dst` reports this, not [`Error::PlaneBufferWrongLength`].
    PlaneUnitMismatch {
        /// The unit's first plane row.
        row_start: u32,
        /// The unit's row count.
        row_count: u32,
    },

    /// `SPEC-039` (`DEC-050`). An uncompressed plane's `StripByteCounts` sum to
    /// more bytes than the whole file holds. Every strip is individually in
    /// bounds by the time this is checked, so the strips must alias the same
    /// bytes — the forged shape that would let a tiny file claim an arbitrarily
    /// large plane. Non-overlapping strips always satisfy the bound, so a
    /// well-formed file never trips it. Compressed planes are exempt (their
    /// bytes legitimately expand); [`Error::PlaneTooLarge`] bounds those.
    StripBytesExceedFile {
        /// The sum of every `StripByteCounts` value, in bytes.
        declared: u64,
        /// The length of the whole file, in bytes.
        file_len: usize,
    },

    /// `SPEC-039` (`DEC-050`). The plane's `width × height` exceeds the pixel
    /// budget the caller passed to [`plane::validate`]. Checked first, before
    /// any per-strip work, on both the uncompressed and the Compression-7 path
    /// — for a compressed plane it is the only bound available before decode.
    /// The limit is the caller's own number, not a library cap.
    PlaneTooLarge {
        /// `width × height`, computed as a `u64`.
        pixels: u64,
        /// The caller's `max_pixels`.
        limit: usize,
    },

    /// `SPEC-014`. `ActiveArea` is empty, inverted (`right <= left` or
    /// `bottom <= top`), or extends past the raw plane's own dimensions.
    InvalidActiveArea {
        /// `ActiveArea`'s top edge (or 0, if the tag was absent and this
        /// error came from the plane-sized default somehow not fitting).
        top: u32,
        /// `ActiveArea`'s left edge.
        left: u32,
        /// `ActiveArea`'s bottom edge (exclusive).
        bottom: u32,
        /// `ActiveArea`'s right edge (exclusive).
        right: u32,
        /// The raw plane's `ImageWidth`.
        plane_width: u32,
        /// The raw plane's `ImageLength`.
        plane_height: u32,
    },

    /// `SPEC-014`. The three-stage crop does not fit: `DefaultCropSize` is
    /// zero in either dimension, or `DefaultCropOrigin + DefaultCropSize`
    /// exceeds `ActiveArea` (`AC4`: the origin is relative to `ActiveArea`,
    /// `DEC-019`).
    InvalidDefaultCrop {
        /// `DefaultCropOrigin.x`, relative to `ActiveArea`.
        origin_x: u32,
        /// `DefaultCropOrigin.y`, relative to `ActiveArea`.
        origin_y: u32,
        /// `DefaultCropSize.width`.
        crop_width: u32,
        /// `DefaultCropSize.height`.
        crop_height: u32,
        /// `ActiveArea`'s resolved width (or the raw plane's, if absent).
        active_width: u32,
        /// `ActiveArea`'s resolved height (or the raw plane's, if absent).
        active_height: u32,
    },

    /// `SPEC-014`. `Orientation` is present but outside the eight values
    /// TIFF/Exif define (`1..=8`).
    UnsupportedOrientation {
        /// The `Orientation` value found.
        orientation: u32,
    },

    /// `SPEC-014`. The black `B` is at or above the white `W`, so
    /// normalization has no valid range to map onto. `B` is the black the
    /// develop applies, or the maximum of them when `BlackLevel` holds a
    /// pattern: the mono path checks it under
    /// [`develop::BlackLevels::PerPosition`] (`DEC-070` §3), and the colour
    /// develop entry points in [`color`] check it on every pattern shape
    /// (`SPEC-080`, `DEC-070` §3, second amendment). `W` is that path's white.
    InvalidLevels {
        /// `B`: `BlackLevel`, resolved (0 if absent), or the maximum value of
        /// a black pattern.
        black_level: u32,
        /// `W`: `WhiteLevel`, resolved (`2^BitsPerSample - 1` if absent).
        /// The colour path takes the first `WhiteLevel` value.
        white_level: u32,
    },

    /// `SPEC-066`, `DEC-061`. Under
    /// [`develop::BlackLevels::PerPosition`], `BlackLevel` does not hold
    /// exactly `BlackLevelRepeatDim`'s `rows × cols` values (or a dimension
    /// is 0, or the product overflows). Checked only when the option uses
    /// the pattern. Since `SPEC-075` (`DEC-068` §2) the colour develop
    /// entry points in [`color`] check it too, whenever `BlackLevel` is
    /// non-empty.
    InvalidBlackLevelPattern {
        /// `BlackLevelRepeatDim`'s rows (1 if absent or malformed).
        repeat_rows: u32,
        /// `BlackLevelRepeatDim`'s columns (1 if absent or malformed).
        repeat_cols: u32,
        /// How many `BlackLevel` values the sensor carries.
        count: usize,
    },

    /// `SPEC-014`. [`develop::develop_into`]'s `src` does not hold exactly
    /// `sensor.width * sensor.height` samples — the other end of the pipeline
    /// from [`Error::PlaneBufferWrongLength`].
    SourcePlaneWrongLength {
        /// `width * height`, the required length.
        expected: u64,
        /// `src.len()` as given.
        actual: usize,
    },

    /// `SPEC-014`. [`develop::develop_into`]'s `dst` does not hold exactly
    /// the developed image's `width * height` samples (post-crop,
    /// post-orientation — see [`develop::output_dimensions`]).
    DevelopBufferWrongLength {
        /// The developed image's `width * height`, the required length.
        expected: u64,
        /// `dst.len()` as given.
        actual: usize,
    },

    /// `SPEC-065`, `DEC-060`. [`develop::develop_with_scratch_into`]'s
    /// `scratch` does not hold exactly [`develop::scratch_len`] samples for
    /// this sensor and options. Also returned by [`develop::scratch_len`]
    /// itself, with `expected: u64::MAX` and `actual: 0`, when the length
    /// cannot be represented (a hostile header whose plane is near
    /// `u32::MAX` squared).
    DevelopScratchWrongLength {
        /// [`develop::scratch_len`], the required length; `u64::MAX` when it
        /// overflows.
        expected: u64,
        /// `scratch.len()` as given.
        actual: usize,
    },

    /// `SPEC-018`. An opcode's declared parameter block does not fit the
    /// byte stream it came from, or — for a recognized opcode ID — its
    /// contents do not match what that opcode's own parameter layout
    /// requires. `WarpRectilinear`'s `N` (coefficient-set count) implies an
    /// exact byte length (`4 + 48*N + 16`, DNG 1.7.0.0 §6.4.1); a declared
    /// `DataSize` that disagrees is this error, not a guess. So is a
    /// `WarpRectilinear` coefficient or optical centre that is NaN or
    /// infinite: applied, it would silently resample every pixel to black.
    MalformedOpcodeParams {
        /// The opcode ID whose parameters were malformed.
        id: u32,
        /// The opcode's own declared parameter byte count (`DataSize`).
        declared_size: u32,
    },

    /// `SPEC-018`. An opcode ID this reader does not recognize, with its
    /// `Flags` bit 0 (optional) NOT set — DNG 1.7.0.0's Opcode List
    /// Processing chapter: an optional-and-unknown opcode may be skipped,
    /// but a mandatory one this reader cannot apply must not be silently
    /// dropped, because the resulting image would be processed incorrectly
    /// without it.
    UnsupportedMandatoryOpcode {
        /// The unrecognized, non-optional opcode ID.
        id: u32,
    },

    /// `SPEC-054`, `DEC-049`. A **mandatory** opcode (DNG `Flags` bit 0 unset)
    /// that this reader recognizes but the requested develop path will not
    /// apply. The path's applied set is small: both paths apply every
    /// `GainMap` in `OpcodeList2` (`SPEC-059`, `DEC-069`); the monochrome
    /// [`develop::develop_into`] also applies the first `FixBadPixelsConstant`
    /// in `OpcodeList1` and the first `WarpRectilinear` in `OpcodeList3`; the
    /// colour path ([`color::develop_color_into`] and its variants) applies
    /// nothing else. Any other mandatory opcode — any other in `OpcodeList2`, a
    /// recognized opcode in a list its applier does not read (a `GainMap` in
    /// list 1 or 3 included), or a second instance beyond the one applied —
    /// would otherwise be silently skipped, producing a plausible-looking but
    /// wrongly processed image. Optional opcodes are never this error.
    UnsupportedRequiredOpcode {
        /// Which opcode list (1, 2 or 3) carries it.
        list: u8,
        /// The opcode ID.
        id: u32,
    },

    /// `SPEC-056`, `DEC-053`. An `OpcodeList1`/`2`/`3` tag is **present but
    /// unreadable** — its payload offset or length does not fit the file — so
    /// the develop cannot confirm the list holds no mandatory opcode it would
    /// skip. Parsing stays tolerant (`DEC-012`): the file still reads, the
    /// list's field is `None`, and its tag is in
    /// [`ifd::Sensor::malformed_tags`]. Only a develop (every `develop_*`
    /// entry, the colour stage primitives, and
    /// [`opcode::check_required_processing`]) refuses, rather than render as if
    /// the unreadable list required nothing.
    UnreadableOpcodeList {
        /// Which opcode list (1, 2 or 3) is unreadable.
        list: u8,
    },

    /// `SPEC-018`. A [`opcode::WarpRect`] carries non-zero tangential
    /// coefficients (`kt0`/`kt1`). Every Q2M frame measures `kt0 = kt1 =
    /// 0.0`; [`warp::apply_warp_into`] implements the pure-radial path only
    /// (`## Non-Goals`) and reports a non-zero tangential term as a finding
    /// rather than guessing at an untested code path.
    UnsupportedWarpTangentialTerms {
        /// The warp's `kt0` coefficient.
        kt0: f64,
        /// The warp's `kt1` coefficient.
        kt1: f64,
    },

    /// `SPEC-099`, `DEC-087` item 3. A sensor-geometry entry
    /// ([`color::srgb_linear_plane_into`], [`color::srgb_linear_plane_f32_into`],
    /// [`color::mono_mix_plane_into`] or a `_rows_` form) must resample red and
    /// blue to green's geometry (a `WarpRectilinear` with three sets whose red
    /// or blue differs from green's), but green's radial map `ρ = r·f_g(r²)` is
    /// not strictly increasing on `r ∈ [0, 1]`, so it has no inverse to resample
    /// through. `slope_min` is the minimum over `s ∈ [0, 1]` of
    /// `q(s) = kr0 + 3·kr1·s + 5·kr2·s² + 7·kr3·s³` (green's coefficients),
    /// which must be `> 0`; it may be NaN.
    UnsupportedWarpFold {
        /// The minimum of `q` over `[0, 1]` (not positive, or NaN).
        slope_min: f64,
    },

    /// `SPEC-063`, `DEC-058` §4, narrowed by `SPEC-064`, `DEC-059` §3.
    /// [`develop::develop_with_into`] was asked for
    /// [`develop::Framing::FullActiveArea`] on a sensor whose `OpcodeList3`
    /// carries a `WarpRectilinear` that, lerped to
    /// [`develop::DevelopOptions::warp_alpha`], is not the identity and is not
    /// provably inside the image: its radial scale leaves `[0, 1]` somewhere
    /// on `r² ∈ [0, 1]`, its optical centre lies outside the image, or a
    /// coefficient is not finite. Such a warp would clamp out-of-extent
    /// samples to the nearest edge (`DEC-024`) where they are visible.
    ///
    /// `scale_min` and `scale_max` are the lerped scale's exact extrema on
    /// `[0, 1]`. For a non-finite coefficient or an out-of-image centre they
    /// are whatever that computation gives, possibly NaN.
    UnsupportedWarpedFullActiveArea {
        /// `ActiveArea`'s resolved width (or the raw plane's, if absent).
        active_width: u32,
        /// `ActiveArea`'s resolved height (or the raw plane's, if absent).
        active_height: u32,
        /// The requested [`develop::DevelopOptions::warp_alpha`].
        warp_alpha: f64,
        /// The lerped radial scale's minimum on `r² ∈ [0, 1]`.
        scale_min: f64,
        /// The lerped radial scale's maximum on `r² ∈ [0, 1]`.
        scale_max: f64,
    },

    /// `SPEC-064`, `DEC-059` §2. [`develop::DevelopOptions::warp_alpha`] is
    /// not a finite value in `[0, 1]` (`-0.0` is accepted). Reported first by
    /// [`develop::develop_with_into`] and [`develop::output_dimensions_with`],
    /// whatever the file holds.
    InvalidWarpAlpha {
        /// The value as given.
        warp_alpha: f64,
    },

    /// `SPEC-018`. [`warp::apply_warp_into`]'s `src` does not hold exactly
    /// `width * height` samples.
    WarpSourceWrongLength {
        /// `width * height`, the required length.
        expected: u64,
        /// `src.len()` as given.
        actual: usize,
    },

    /// `SPEC-018`. [`warp::apply_warp_into`]'s `dst` does not hold exactly
    /// `width * height` samples — the warp maps the input extent to itself
    /// (DNG 1.7.0.0 §6.4.1), so `src` and `dst` are always the same size.
    WarpDestWrongLength {
        /// `width * height`, the required length.
        expected: u64,
        /// `dst.len()` as given.
        actual: usize,
    },

    /// `SPEC-017`. [`develop::apply_fix_bad_pixels_constant`]'s `plane` does
    /// not hold exactly `width * height` samples.
    FixBadPixelsPlaneWrongLength {
        /// `width * height`, the required length.
        expected: u64,
        /// `plane.len()` as given.
        actual: usize,
    },

    /// `SPEC-019`. A [`tone`] encoder's `dst` does not hold exactly as many
    /// elements as its `linear` source. The caller owns and sizes the output
    /// buffer (`DEC-016`); its length is the one precondition an encoder
    /// checks before writing, and a mismatch is this typed error, never a
    /// panic.
    OutputBufferWrongLength {
        /// The required length — the `linear` source's length.
        expected: usize,
        /// `dst.len()` as given.
        actual: usize,
    },

    /// `SPEC-030`. [`demosaic::demosaic_into`] was asked to demosaic a plane
    /// whose [`ifd::Sensor::color_filter`] is `None` — a monochrome
    /// `LinearRaw` plane carries one colour per photosite and has nothing to
    /// interpolate. Demosaic requires a colour filter array; a mono plane is
    /// this typed error, never a panic or a silent all-grey output.
    NotAColorFilterArray,

    /// `SPEC-030`. [`demosaic::demosaic_into`]'s [`ifd::Cfa`] is not a 2×2
    /// Bayer mosaic of the RGGB family (one red, two diagonal greens, one
    /// blue). The bilinear baseline is defined for the four 2×2 Bayer phases
    /// only (RGGB/BGGR/GRBG/GBRG); any other `repeat_dim` or colour layout —
    /// an X-Trans 6×6, a non-Bayer arrangement — is refused rather than
    /// guessed at. The Fuji X-Trans path is a later stage (spec Non-Goals).
    UnsupportedCfaPattern {
        /// `CFARepeatPatternDim` as found — `[2, 2]` for every supported case.
        repeat_dim: [u32; 2],
        /// `CFAPattern`'s colour indices as found (row-major).
        pattern: Vec<u8>,
    },

    /// `SPEC-030`. [`demosaic::demosaic_into`]'s `src` does not hold exactly
    /// `sensor.width * sensor.height` mosaic samples — the same caller-owned
    /// precondition as [`Error::SourcePlaneWrongLength`], for the mosaic the
    /// demosaic reads (`DEC-016`).
    DemosaicSourceWrongLength {
        /// `width * height`, the required mosaic length.
        expected: u64,
        /// `src.len()` as given.
        actual: usize,
    },

    /// `SPEC-030`. An interleaved R, G, B output buffer has the wrong length:
    /// [`demosaic::demosaic_into`]'s and [`color::to_srgb_linear_into`]'s `dst`
    /// must hold exactly `sensor.width * sensor.height * 3` samples, and
    /// [`color::develop_color_into`]'s / [`color::develop_color_f32_into`]'s
    /// exactly [`develop::output_dimensions`]`(sensor)`'s product `* 3` — the
    /// cropped, oriented geometry (`SPEC-050`, `DEC-043`). The buffer is
    /// caller-owned (`DEC-016`), and its length is the one precondition checked
    /// before writing into it.
    RgbBufferWrongLength {
        /// The required length (see above for which product).
        expected: u64,
        /// `dst.len()` as given.
        actual: usize,
    },

    /// `SPEC-033`. A [`color`] function's colour **source** does not hold the
    /// expected number of samples — the interleaved camera RGB
    /// ([`color::to_srgb_linear_into`], `width * height * 3`) or the raw Bayer
    /// mosaic ([`color::develop_color_into`], `width * height`). The caller owns
    /// and sizes the input buffer (`DEC-016`); its length is the one
    /// precondition checked before the transform runs, and a mismatch is this
    /// typed error, never a panic. The interleaved RGB **destination** reuses
    /// [`Error::RgbBufferWrongLength`].
    ColorSourceWrongLength {
        /// The required length — `width * height * 3` for the matrix path,
        /// `width * height` for the mosaic compose.
        expected: u64,
        /// The source slice's length as given.
        actual: usize,
    },

    /// `SPEC-033`. [`color`] cannot build the camera → linear-sRGB transform
    /// because `sensor` carries no usable colour calibration: no
    /// `AsShotNeutral`, neither a well-shaped `ForwardMatrix1` nor
    /// `ColorMatrix1`, a required rational with a zero denominator (or a
    /// non-positive neutral), or a singular `ColorMatrix` that cannot be
    /// inverted. Unusable calibration is this typed error, never a panic and
    /// never a `NaN`/`inf` written to `dst`.
    MissingColorCalibration,

    /// `SPEC-036`. A SOF (start-of-frame) marker selects a JPEG process this
    /// decoder does not implement. `ljpeg` decodes only **SOF3** (lossless,
    /// Huffman — ITU-T T.81 Annex H, DNG `Compression 7`); baseline/extended
    /// DCT (SOF0/1), progressive (SOF2), differential (SOF5/6/7) and arithmetic
    /// (SOF9/10/11) are each this typed error rather than a misdecode. The
    /// patent clearance (`DEC-035`) covers SOF3 Huffman only.
    LjpegUnsupportedProcess {
        /// The SOF marker code found (`0xC0`..=`0xCF`, excluding `0xC3`).
        sof: u8,
    },

    /// `SPEC-036`. A SOF3 frame (or its scan) declares a component count this
    /// front-end does not handle. `ljpeg` decodes the **single-component**
    /// (`Nf == 1`) case only; a multi-component / Bayer-in-LJ92 scan
    /// (`Nf != 1`) is a later spec's scope and refused here, never guessed at.
    LjpegUnsupportedComponentCount {
        /// The component count found in the frame or scan header.
        nf: u8,
    },

    /// `SPEC-036`. The SOF3 sample precision `P` is outside the lossless range
    /// ITU-T T.81 Annex H defines (`2..=16`). A precision this decoder cannot
    /// represent is this typed error rather than a truncated sample path.
    LjpegUnsupportedPrecision {
        /// The `P` (sample precision) value found.
        precision: u8,
    },

    /// `SPEC-036`. The SOF3 scan selects a lossless predictor outside the
    /// defined range. T.81 Annex H.1 numbers the seven predictors `1..=7` in
    /// the scan header's `Ss` field (`Ss == 0` is the hierarchical-mode
    /// difference, unsupported here); anything else is this typed error. The
    /// predictor is parsed by the entropy front-end (`SPEC-036`) and *applied*
    /// by reconstruction (`SPEC-037`).
    LjpegUnsupportedPredictor {
        /// The `Ss` (predictor selector) value found.
        predictor: u8,
    },

    /// `SPEC-045`. The SOF-3 scan's point transform `Pt` (the `Al` field of the
    /// scan header) is not below the frame's sample precision `P`. ITU-T T.81
    /// Annex H.1.2.1 requires `Pt < P` for a lossless scan: a transform at or
    /// above the precision would leave no significant bits (and an out-of-range
    /// shift in reconstruction), so it is this typed error rather than a guess.
    LjpegInvalidPointTransform {
        /// The `Pt` (point transform) value found.
        point_transform: u8,
        /// The frame's sample precision `P` it must stay below.
        precision: u8,
    },

    /// `SPEC-115` (`DEC-096`). The SOF-3 stream's restart interval `Ri` (the
    /// DRI segment) is not zero and not a whole multiple of the MCUs in one
    /// MCU-row. ITU-T T.81 H.1.1 requires a lossless restart interval to be "an
    /// integer multiple of the number of MCU in an MCU-row" (H.2.1 applies it
    /// to decoders, Table B.7 gives `n × MCUR`), and defines no prediction for
    /// an interval that starts mid-row, so the stream is refused at header
    /// parse, before any sample is written. With `H = V = 1` enforced, the MCUs
    /// per row is the frame's `samples_per_line` for one and two components.
    LjpegRestartIntervalNotWholeRows {
        /// The `Ri` (restart interval, in MCUs) value found.
        restart_interval: u16,
        /// The MCUs in one MCU-row (`samples_per_line`) it must be a multiple of.
        mcus_per_row: u16,
    },

    /// `SPEC-036`. A DHT (define-Huffman-table) segment is internally
    /// inconsistent: its `BITS` counts do not sum to the `HUFFVAL` length the
    /// segment length allows, or the code lengths over-subscribe the 16-bit
    /// code space (a canonical code would exceed 16 bits — ITU-T T.81 Annex C).
    /// A category symbol that decodes outside the lossless range (`0..=16`),
    /// and an entropy code that does not resolve within 16 bits, also land
    /// here. A malformed table is refused rather than used to misdecode.
    LjpegInvalidHuffmanTable,

    /// `SPEC-036`. A marker required by the SOF3 header walk is absent where it
    /// was expected, or a segment's declared length does not fit its own
    /// contents: no `SOI` at the start, a scan (`SOS`) with no preceding
    /// frame (`SOF3`) or DC table (`DHT`), an `EOI` before any scan, or a
    /// frame/scan/restart segment whose length word disagrees with its fixed
    /// layout (ITU-T T.81 Annex B). EOF within a segment is
    /// [`Error::Truncated`], not this.
    LjpegMissingMarker {
        /// The marker code expected but not found (`0` when a marker was
        /// expected but the byte at that position was not one).
        marker: u8,
    },

    /// `SPEC-036`. A JPEG marker appeared where entropy-coded data (or a
    /// specific restart marker) was expected: a `0xFF` + non-stuffing byte in
    /// the middle of the Huffman-coded scan, or a restart that is not the next
    /// expected `RSTm` in the `D0..D7` cycle (ITU-T T.81 Annex B — `0xFF 0x00`
    /// is a stuffed literal `0xFF`, any other `0xFF xx` is a marker). The byte
    /// where a marker was expected but none was found is reported as `marker`.
    LjpegUnexpectedMarker {
        /// The marker code (or byte) actually found.
        marker: u8,
    },

    /// `SPEC-037`. The caller's destination buffer handed to lossless-JPEG
    /// reconstruction does not hold exactly `lines × samples_per_line`
    /// samples. `ljpeg::reconstruct` takes no allocator (`DEC-016`; the
    /// caller owns the `u16` plane), so this length is the one precondition it
    /// checks before writing — the lossless-JPEG sibling of
    /// [`Error::PlaneBufferWrongLength`], following the crate's `*WrongLength`
    /// convention.
    LjpegPlaneWrongLength {
        /// `frame.lines × frame.samples_per_line`, the required length.
        expected: usize,
        /// `out.len()` as given.
        got: usize,
    },

    /// `SPEC-053` (`DEC-047`, amended by `SPEC-119`, `DEC-100`). A
    /// `Compression = 7` strip's or tile's SOF-3 frame does not hold the
    /// unit's number of samples. The frame's count is its effective plane
    /// width (`samples_per_line × components` — the two-component column
    /// interleave is `2·X` wide) times its `lines`; a strip's is `ImageWidth`
    /// times its row count, a tile's `TileWidth × TileLength`. Checked before
    /// any sample is decoded. A strip frame with the right count decodes in
    /// any shape (`DEC-100` item 1); a tile frame with the right count in
    /// another shape is [`Error::LjpegReshapedTileUnsupported`].
    LjpegPlaneShapeMismatch {
        /// The strip's declared width (`ImageWidth`), or the tile's
        /// `TileWidth`.
        expected_width: u32,
        /// The strip's declared row count, or the tile's `TileLength`.
        expected_height: u32,
        /// The frame's effective width, `samples_per_line × components`.
        decoded_width: u32,
        /// The frame's `lines` (`Y`).
        decoded_height: u32,
    },

    /// `SPEC-119` (`DEC-100` item 3). A `Compression = 7` tile's SOF-3 frame
    /// holds the tile's sample count in another shape: its effective width
    /// (`samples_per_line × components`) is not `TileWidth`, or its `lines`
    /// is not `TileLength`. DNG 1.7.1 allows such a frame, but irradiance
    /// reconstructs a tile straight into the plane through its tile window,
    /// which needs the frame's lines to be the tile's rows, so it does not
    /// decode one. Refused before any sample is decoded. A tile frame with a
    /// different sample count is [`Error::LjpegPlaneShapeMismatch`] instead.
    LjpegReshapedTileUnsupported {
        /// The tile's declared width (`TileWidth`).
        tile_width: u32,
        /// The tile's declared length (`TileLength`).
        tile_length: u32,
        /// The frame's effective width, `samples_per_line × components`.
        decoded_width: u32,
        /// The frame's `lines` (`Y`).
        decoded_height: u32,
    },

    /// `SPEC-053` (`DEC-047`). A SOF-3 frame component declares sampling
    /// factors other than `H = V = 1`. Subsampled lossless-JPEG components are
    /// out of scope (`DEC-037`), and decoding one as if it were `H = V = 1`
    /// would silently garble the plane, so the frame is refused at header
    /// parse time.
    LjpegUnsupportedSampling {
        /// The component's `Hi/Vi` byte as found (`H` in the high nibble, `V`
        /// in the low); only `0x11` is supported.
        factor: u8,
    },
    /// `PATCH-010`. A SOF-3 scan selector `Csj` that matches no frame
    /// component identifier `Ci`, or repeats an earlier selector of the same
    /// scan. The scan must name each declared component exactly once.
    /// Reported at header parse time, before any sample is read.
    LjpegInvalidScanComponent {
        /// The offending selector `Csj` as found.
        selector: u8,
    },
    /// `PATCH-010`. A SOF-3 scan names every frame component once but in
    /// another order than the frame declares them. The reconstruction writes
    /// the scan's first component to the even columns, so decoding it would
    /// swap the interleave against the frame's order; it is refused instead.
    /// Reported at header parse time, before any sample is read.
    LjpegUnsupportedScanComponentOrder {
        /// The first scan selector that is out of the frame's order.
        selector: u8,
    },
    /// `SPEC-059`, `DEC-069` §3. An `OpcodeList2` holds more `GainMap`s than
    /// the 16 a develop keeps in its fixed-capacity array (the mono scratch
    /// develop allocates nothing, `DEC-060`). Reported before any write.
    TooManyGainMaps {
        /// How many `GainMap`s the list holds.
        count: u32,
    },

    /// `SPEC-059`. [`develop::apply_gain_maps`]'s `stage2` image does not hold
    /// exactly `width * height` samples.
    GainMapImageWrongLength {
        /// `width * height`, the required length.
        expected: u64,
        /// `stage2.len()` as given.
        actual: usize,
    },

    /// A **mandatory** opcode (DNG `Flags` bit 0 unset) whose header declares
    /// a DNG specification version newer than irradiance supports (1.7.1.0).
    /// DNG 1.7.0.0 p.105: a reader must not process an opcode version newer
    /// than it understands, so even a recognized ID is not applied — an
    /// optional one is skipped, a mandatory one is this error.
    ///
    /// Returned by the reader's develop and, since `DEC-099`, by the writer
    /// (`irradiance::dng::write`), which cannot declare a `DNGBackwardVersion`
    /// covering such an opcode. The writer reports the first one, in list
    /// order 1, 2, 3.
    UnsupportedOpcodeVersion {
        /// The opcode ID.
        id: u32,
        /// The declared `DNGSpecVersion`, its four bytes read big-endian
        /// (`0x0103_0000` = 1.3.0.0).
        version: u32,
    },

    /// [`warp::apply_warp_into`] was given an [`opcode::WarpRect`] with a NaN
    /// or infinite coefficient or optical centre. The opcode parser never
    /// yields one (it is [`Error::MalformedOpcodeParams`] there), so this is
    /// a hand-built or hand-edited warp; resampling with it would silently
    /// write black.
    NonFiniteWarpCoefficients,

    /// [`demosaic::demosaic_into`]'s [`ifd::Cfa`] has a `CFALayout` other
    /// than 1 (rectangular). Layouts 2–9 (DNG 1.7.0.0 p.26) put alternate rows
    /// or columns at half-pixel offsets; the bilinear baseline interpolates on
    /// a rectangular grid and would misplace every neighbour, so a staggered
    /// layout is refused rather than rendered wrong. Checked after
    /// [`Error::UnsupportedCfaPattern`].
    UnsupportedCfaLayout {
        /// `CFALayout` as found.
        layout: u32,
    },

    /// [`demosaic::demosaic_into`]'s [`ifd::Cfa`] has a `CFAPlaneColor`
    /// other than `[0, 1, 2]`. `CFAPattern` already names each photosite's
    /// colour; `CFAPlaneColor` orders the planes, and so the colour matrices'
    /// columns. The colour pipeline assumes R, G, B plane order, so another
    /// order is refused rather than developed with swapped channels. Checked
    /// after [`Error::UnsupportedCfaLayout`].
    UnsupportedCfaPlaneColor {
        /// `CFAPlaneColor` as found.
        plane_color: Vec<u8>,
    },

    /// `SPEC-086`, `DEC-077` §2. The file's effective DNG backward version is
    /// newer than 1.7.1.0, the version this library is written against. DNG
    /// 1.7.1.0 `DNGBackwardVersion`: a reader older than it must not read the
    /// file. The effective version is `DNGBackwardVersion` when present, else
    /// `DNGVersion` with its last two bytes zeroed. Raised by every develop
    /// entry (through [`opcode::check_required_processing`]) before it writes;
    /// metadata and plane reads still succeed.
    UnsupportedDngVersion {
        /// The effective backward version, e.g. `[1, 8, 0, 0]`.
        backward_version: [u8; 4],
    },

    /// `SPEC-086`, `DEC-077` §2. A tag that changes what the samples mean
    /// (`SampleFormat`, `LinearizationTable`, `BlackLevelDeltaH/V`,
    /// `SubTileBlockSize`, `RowInterleaveFactor`, `ColumnInterleaveFactor`)
    /// holds a value the develop does not apply, or is present but malformed;
    /// or `DNGBackwardVersion` is malformed, or `DNGVersion` is malformed with
    /// no `DNGBackwardVersion` (`SPEC-087`, `DEC-078` §2: the file's reader
    /// version is then unknown). Raised by every develop entry
    /// before it writes, naming the first offending tag in ascending order;
    /// metadata and plane reads still succeed.
    UnsupportedTag {
        /// The tag number, e.g. 50712 for `LinearizationTable`.
        tag: u16,
    },

    /// `SPEC-086`, `DEC-077` §3 as amended by `DEC-085` (`SPEC-097`). A
    /// `Compression = 7` strip or tile's SOF-3 precision `P` is above the
    /// sensor's `BitsPerSample`, or `BitsPerSample` is above 16, the most
    /// lossless JPEG stores. White defaults from `BitsPerSample`, so a wider
    /// frame would clip with `Ok`; the plane is refused at decode, after the
    /// shape check ([`Error::LjpegPlaneShapeMismatch`]). A precision below
    /// `BitsPerSample` decodes unchanged.
    LjpegPrecisionMismatch {
        /// The frame's precision `P`.
        precision: u8,
        /// The sensor's `BitsPerSample`.
        bits_per_sample: u32,
    },

    /// `SPEC-087`, `DEC-078`. A tag the develop path reads is present but
    /// malformed (it is in [`ifd::Sensor::malformed_tags`]), so the develop
    /// cannot use it and does not fall back to the absent-tag default. Raised
    /// by every develop entry (through [`opcode::check_required_processing`])
    /// before it writes, naming the lowest such tag of the path's set;
    /// metadata and plane reads still succeed.
    MalformedTag {
        /// The tag number, e.g. 50717 for `WhiteLevel`.
        tag: u16,
    },

    /// `SPEC-061`, `DEC-075` §7. The DNG writer (`dng::write`, feature
    /// `write`) refused the caller's input; the reason says which argument.
    /// Returned only by the writer, so it never occurs without the `write`
    /// feature, but the variant exists in every build so `Error`'s shape does
    /// not depend on features.
    InvalidWriteInput(write_types::WriteInputError),

    /// `SPEC-061`, `DEC-075` §5. The writer was asked for a framing that cuts
    /// the margin, and `OpcodeList1` holds an opcode the cut would put out of
    /// step with the samples: one that names stored-plane coordinates, or
    /// (`SPEC-102`, `DEC-090` item 4) `FixBadPixelsConstant`, id 4, on a colour
    /// filter array whose active area starts at an odd row or column. That
    /// opcode names no coordinates, but it does name a Bayer phase, which an
    /// odd cut shifts; it is accepted in every other case. The source can
    /// still be written at full-sensor framing. Returned only by the writer.
    UnsupportedOpcodeForFraming {
        /// The opcode list, 1.
        list: u8,
        /// The first opcode id outside the allow-list.
        opcode_id: u32,
        /// The framing that was asked for.
        framing: write_types::Framing,
    },

    /// `SPEC-102`, `DEC-090` item 3. The DNG writer was given a well-formed
    /// colour filter array it does not write yet: anything but the four 2×2
    /// Bayer phases (one red, one blue, two diagonal greens) over
    /// `CFAPlaneColor` 0, 1, 2. A description that is not valid DNG is
    /// [`Error::InvalidWriteInput`] instead. Returned only by the writer.
    UnsupportedCfaForWriting {
        /// `CFARepeatPatternDim` as `[rows, cols]`.
        repeat_dim: [u16; 2],
        /// The number of plane colours given.
        colors: usize,
    },

    /// `SPEC-091`. A row range passed to a band form of the sensor-geometry
    /// linear-sRGB plane ([`color::srgb_linear_plane_rows_into`],
    /// [`color::srgb_linear_plane_rows_f32_into`]) is empty, reversed, or ends
    /// past the plane's height. `start..end` is in whole-plane rows, masked rows
    /// included, so a valid range lies within `0..height` and holds a row.
    InvalidRowRange {
        /// The range's first row.
        start: u32,
        /// The range's end (exclusive).
        end: u32,
        /// The plane's height, `ImageLength`.
        height: u32,
    },

    /// `SPEC-092`. The mono mixer's weights ([`color::mono_mix_row`],
    /// [`color::mono_mix_plane_into`], [`color::mono_mix_plane_rows_into`]) are
    /// not three non-negative rationals with positive denominators summing to
    /// exactly one (`DEC-083` §1). `channel` is the first weight (0 = R, 1 = G,
    /// 2 = B) with a denominator at or below zero or a negative numerator, or
    /// `None` when every weight is well-formed but their exact sum is not one.
    /// Checked first, before the file: the argument alone decides it.
    InvalidMixWeights {
        /// The first ill-formed weight's index, or `None` for a sum other than
        /// one.
        channel: Option<u8>,
    },

    /// `SPEC-092`. A mono mixer plane's destination
    /// ([`color::mono_mix_plane_into`], [`color::mono_mix_plane_rows_into`])
    /// does not hold one sample per pixel: `width * height` for the whole
    /// plane, `(rows.end - rows.start) * width` for a band. The buffer is
    /// caller-owned (`DEC-016`) and nothing is written into a wrong-sized one.
    MonoBufferWrongLength {
        /// The required length.
        expected: u64,
        /// `dst.len()` as given.
        actual: usize,
    },

    /// `SPEC-092`. The mono mixer's folded row `v = wᵀ·M` (`DEC-079`) has an
    /// entry that does not fit the fixed-point row (`DEC-083` §3): it is not
    /// finite, or `v·2^24 + 0.5` lies outside `[−2^31, 2^31)` (about
    /// `|v| ≥ 128`). This file's colour calibration is too extreme for the
    /// `i32` row; no held file is within a factor of 34 of it.
    MixRowOutOfRange {
        /// The camera channel (0, 1 or 2) whose row entry is out of range.
        channel: u8,
    },

    /// `SPEC-101`, `DEC-089` §4. [`tone::ToneMapOptions::exposure`] is NaN,
    /// infinite, or outside the closed range
    /// [`tone::TONE_MAP_PARAM_MIN`]`..=`[`tone::TONE_MAP_PARAM_MAX`]. Checked
    /// first by [`tone::tone_map_f32_into`]; nothing is written.
    InvalidToneMapExposure {
        /// The value as given.
        exposure: f64,
    },

    /// `SPEC-101`, `DEC-089` §4. [`tone::ToneMapOptions::white_point`] is
    /// `Some(w)` with `w` NaN, infinite, or outside the closed range
    /// [`tone::TONE_MAP_PARAM_MIN`]`..=`[`tone::TONE_MAP_PARAM_MAX`]. `None`
    /// is never refused. Checked second; nothing is written.
    InvalidToneMapWhitePoint {
        /// The value as given.
        white_point: f64,
    },

    /// `SPEC-130`, `DEC-108` §2, §3. A constant of
    /// [`tone::ToneMapOptions::hable`] is NaN, infinite or outside its range
    /// (A, B, D and F in `2^-24..=2^24`, C in `2^-24..=1`, E in `0..=2^24`),
    /// or `E < F·C` fails, which names `'E'`. Checked third by
    /// [`tone::tone_map_f32_into`], and only under
    /// [`tone::ToneMapCurve::Hable`]; nothing is written.
    InvalidHableConstant {
        /// The first failing constant, in the order checked: `'A'` to `'F'`.
        constant: char,
        /// The value as given.
        value: f64,
    },

    /// `SPEC-101`, `DEC-089` §5. [`tone::tone_map_f32_into`]'s `src` holds a
    /// NaN or an infinity, which has no display value. The whole input is
    /// scanned before the first write, so nothing is written.
    NonFiniteToneMapInput {
        /// The lowest index, within the `src` slice passed, holding NaN or
        /// ±inf.
        index: usize,
    },

    /// `SPEC-128`, `DEC-105`. The `src` of [`tone::encode_srgb16_from_f32_into`]
    /// or [`tone::encode_srgb8_from_f32_into`] holds a NaN or an infinity,
    /// which has no display value. Checked after the length; the whole input
    /// is scanned before the first write, so nothing is written.
    NonFiniteSrgbEncodeInput {
        /// The lowest index, within the `src` slice passed, holding NaN or
        /// ±inf.
        index: usize,
    },
}

/// Why a preview IFD's bytes are not returned as one slice (`SPEC-062`,
/// `DEC-057`), carried by [`Error::UnsupportedPreviewLayout`].
/// `#[non_exhaustive]` (`DEC-052`): a later release may support one of these
/// layouts, or refuse another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UnsupportedPreview {
    /// `TileOffsets` is present: a tiled preview.
    Tiled,
    /// No `StripOffsets`, but `JPEGInterchangeFormat` (513) is present: an
    /// old-style JPEG preview.
    JpegInterchangeFormat,
    /// Several strips, but one does not start exactly where the previous one
    /// ends (a gap, an overlap or out-of-order strips).
    NonContiguousStrips,
}

impl fmt::Display for UnsupportedPreview {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UnsupportedPreview::Tiled => f.write_str("it is tiled (TileOffsets present)"),
            UnsupportedPreview::JpegInterchangeFormat => {
                f.write_str("it is an old-style JPEGInterchangeFormat preview with no StripOffsets")
            }
            UnsupportedPreview::NonContiguousStrips => f.write_str(
                "its strips are not contiguous (each must start where the previous one ends)",
            ),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Truncated { at, len } => {
                write!(f, "truncated input: needed {len} byte(s) at offset {at}")
            }
            Error::NotTiff { mark } => {
                let (a, b) = (mark.first().copied(), mark.last().copied());
                write!(
                    f,
                    "not a TIFF container: byte-order mark is {:#04x}{:#04x}, expected II or MM",
                    a.unwrap_or(0),
                    b.unwrap_or(0)
                )
            }
            Error::UnsupportedTiffVersion { version } => {
                write!(f, "unsupported TIFF version {version}, expected 42")
            }
            Error::CyclicIfd { offset } => {
                write!(f, "cyclic IFD: offset {offset} was already visited")
            }
            Error::IfdDepthExceeded { limit } => {
                write!(f, "SubIFD recursion exceeded the depth limit of {limit}")
            }
            Error::TooManyIfds { limit } => {
                write!(f, "IFD walk reached the limit of {limit} directories")
            }
            Error::IfdTableBytesExceedFile { declared, file_len } => {
                write!(
                    f,
                    "IFD entry tables declare {declared} bytes, exceeding the {file_len}-byte file"
                )
            }
            Error::UnexpectedFieldType { tag, field_type } => {
                write!(f, "tag {tag} has unreadable field type {field_type}")
            }
            Error::ValueOverflow { tag } => {
                write!(f, "tag {tag}: value size arithmetic overflowed")
            }
            Error::MalformedRationalValue {
                tag,
                numerator,
                denominator,
            } => {
                write!(
                    f,
                    "tag {tag}: RATIONAL {numerator}/{denominator} is not a non-negative integer"
                )
            }
            Error::RationalValueOutOfRange { tag, value } => {
                write!(
                    f,
                    "tag {tag}: RATIONAL value {value} exceeds i32::MAX and cannot be read as a signed rational"
                )
            }
            Error::TagTooLarge { tag, count, limit } => {
                write!(
                    f,
                    "tag {tag} declares {count} values, over the limit of {limit}"
                )
            }
            Error::MissingTag { tag } => write!(f, "required tag {tag} is absent"),
            Error::OffsetOutOfRange { offset } => {
                write!(f, "offset {offset} is not addressable on this platform")
            }
            Error::NoSensorIfd => f.write_str(
                "no IFD matched the sensor-plane rule (NewSubfileType 0, LinearRaw or CFA, 1 sample)",
            ),
            Error::NoSensorIfdCandidatesMalformed { candidates } => {
                write!(
                    f,
                    "no IFD matched the sensor-plane rule, and {} candidate(s) could not be \
                     evaluated because an identifying tag was malformed: {candidates:?}",
                    candidates.len()
                )
            }
            Error::UnsupportedCompression { compression } => {
                write!(
                    f,
                    "compression {compression} is not supported by this library"
                )
            }
            Error::UnsupportedBitDepth { bits } => {
                write!(
                    f,
                    "bits_per_sample {bits} is not one of the supported widths (8, 12, 14, 16)"
                )
            }
            Error::UnsupportedStripLayout {
                strip_offsets,
                strip_byte_counts,
            } => {
                write!(
                    f,
                    "unsupported strip layout: {strip_offsets} StripOffsets and \
                     {strip_byte_counts} StripByteCounts (the counts must match and be \
                     non-zero, or the plane must carry tile tags instead)"
                )
            }
            Error::InvalidTileLayout {
                tile_width,
                tile_length,
                tile_offsets,
                tile_byte_counts,
                expected_tiles,
            } => {
                write!(
                    f,
                    "invalid tile layout: {tile_width}x{tile_length} tiles need {expected_tiles} \
                     tiles, but the plane carries {tile_offsets} TileOffsets and \
                     {tile_byte_counts} TileByteCounts (tile dimensions must be non-zero and \
                     both counts must equal the tile grid)"
                )
            }
            Error::StripsAndTiles {
                strip_offsets,
                tile_offsets,
            } => {
                write!(
                    f,
                    "the sensor plane carries both strip tags ({strip_offsets} StripOffsets) and \
                     tile tags ({tile_offsets} TileOffsets); the layouts are mutually exclusive"
                )
            }
            Error::UnsupportedTileRowBits { tile_width, bits } => {
                write!(
                    f,
                    "an uncompressed {tile_width}-wide tile row of {bits}-bit samples is not a \
                     whole number of bytes, which this library does not read"
                )
            }
            Error::UnsupportedPreviewLayout { ifd_index, layout } => {
                write!(
                    f,
                    "the preview in IFD {ifd_index} cannot be returned as one slice: {layout}"
                )
            }
            Error::InvalidPreviewLayout {
                ifd_index,
                strip_offsets,
                strip_byte_counts,
            } => {
                write!(
                    f,
                    "the preview in IFD {ifd_index} has no usable strip table: \
                     {strip_offsets} StripOffsets and {strip_byte_counts} StripByteCounts (the \
                     counts must match and be non-zero)"
                )
            }
            Error::MissingRowsPerStrip { strips } => {
                write!(
                    f,
                    "a {strips}-strip plane carries no RowsPerStrip, so its strips cannot \
                     be mapped to rows"
                )
            }
            Error::PackedSizeMismatch {
                expected_bits,
                strip_bits,
            } => {
                write!(
                    f,
                    "the packed size, each row padded to a byte, is {expected_bits} bits, \
                     but StripByteCounts x 8 is {strip_bits} bits"
                )
            }
            Error::StripBytesExceedFile { declared, file_len } => {
                write!(
                    f,
                    "strips declare {declared} bytes in total, exceeding the {file_len}-byte file \
                     (the strips alias the same bytes)"
                )
            }
            Error::PlaneTooLarge { pixels, limit } => {
                write!(
                    f,
                    "plane of {pixels} pixel(s) exceeds the caller's limit of {limit}"
                )
            }
            Error::PlaneBufferWrongLength { expected, actual } => {
                write!(
                    f,
                    "destination buffer holds {actual} sample(s), expected {expected}"
                )
            }
            Error::PlaneUnitMismatch {
                row_start,
                row_count,
            } => {
                write!(
                    f,
                    "plane unit of {row_count} row(s) starting at row {row_start} is not a \
                     unit of this sensor's layout"
                )
            }
            Error::InvalidActiveArea {
                top,
                left,
                bottom,
                right,
                plane_width,
                plane_height,
            } => {
                write!(
                    f,
                    "ActiveArea ({top}, {left}, {bottom}, {right}) is empty, inverted, or \
                     exceeds the raw plane ({plane_width} x {plane_height})"
                )
            }
            Error::InvalidDefaultCrop {
                origin_x,
                origin_y,
                crop_width,
                crop_height,
                active_width,
                active_height,
            } => {
                write!(
                    f,
                    "DefaultCrop origin ({origin_x}, {origin_y}) size {crop_width}x{crop_height} \
                     does not fit inside ActiveArea {active_width}x{active_height}"
                )
            }
            Error::UnsupportedOrientation { orientation } => {
                write!(f, "Orientation {orientation} is not one of the eight values TIFF/Exif define (1..=8)")
            }
            Error::InvalidLevels {
                black_level,
                white_level,
            } => {
                write!(
                    f,
                    "BlackLevel {black_level} is not less than WhiteLevel {white_level}"
                )
            }
            Error::InvalidBlackLevelPattern {
                repeat_rows,
                repeat_cols,
                count,
            } => {
                write!(
                    f,
                    "BlackLevel holds {count} value(s), but BlackLevelRepeatDim \
                     {repeat_rows}x{repeat_cols} needs exactly rows x cols (each at least 1)"
                )
            }
            Error::SourcePlaneWrongLength { expected, actual } => {
                write!(
                    f,
                    "source plane holds {actual} sample(s), expected {expected}"
                )
            }
            Error::DevelopBufferWrongLength { expected, actual } => {
                write!(
                    f,
                    "destination image buffer holds {actual} sample(s), expected {expected}"
                )
            }
            Error::DevelopScratchWrongLength { expected, actual } => {
                write!(
                    f,
                    "develop scratch holds {actual} sample(s), expected exactly {expected} \
                     (ask develop::scratch_len)"
                )
            }
            Error::MalformedOpcodeParams { id, declared_size } => {
                write!(
                    f,
                    "opcode {id}: declared parameter size {declared_size} does not match its own layout"
                )
            }
            Error::TooManyGainMaps { count } => {
                write!(
                    f,
                    "OpcodeList2 holds {count} GainMap opcodes; at most 16 are supported"
                )
            }
            Error::GainMapImageWrongLength { expected, actual } => {
                write!(
                    f,
                    "gain-map stage-2 image holds {actual} sample(s), expected {expected}"
                )
            }
            Error::NonFiniteWarpCoefficients => f.write_str(
                "WarpRectilinear has a NaN or infinite coefficient or optical centre",
            ),
            Error::UnsupportedMandatoryOpcode { id } => {
                write!(
                    f,
                    "opcode {id} is unrecognized and not marked optional (DNG Flags bit 0)"
                )
            }
            Error::UnsupportedOpcodeVersion { id, version } => {
                let [a, b, c, d] = version.to_be_bytes();
                write!(
                    f,
                    "opcode {id} declares DNG version {a}.{b}.{c}.{d}, newer than irradiance \
                     supports, and is not marked optional (DNG Flags bit 0)"
                )
            }
            Error::UnsupportedRequiredOpcode { list, id } => {
                write!(
                    f,
                    "OpcodeList{list} requires opcode {id} (not marked optional), which this develop path does not apply"
                )
            }
            Error::UnreadableOpcodeList { list } => {
                write!(
                    f,
                    "OpcodeList{list} is present but unreadable (malformed tag entry); its required processing cannot be confirmed"
                )
            }
            Error::UnsupportedWarpTangentialTerms { kt0, kt1 } => {
                write!(
                    f,
                    "WarpRectilinear has non-zero tangential terms (kt0 {kt0}, kt1 {kt1}), which this build does not apply"
                )
            }
            Error::UnsupportedWarpFold { slope_min } => {
                write!(
                    f,
                    "WarpRectilinear's green coefficient set folds: its radial map is not strictly \
                     increasing on [0, 1] (slope minimum {slope_min}), so red and blue cannot be \
                     resampled to green's geometry"
                )
            }
            Error::UnsupportedWarpedFullActiveArea {
                active_width,
                active_height,
                warp_alpha,
                scale_min,
                scale_max,
            } => {
                write!(
                    f,
                    "full-active-area framing ({active_width}x{active_height}) is not supported with this WarpRectilinear at warp_alpha {warp_alpha}: its radial scale spans [{scale_min}, {scale_max}], and it must stay within [0, 1] with the optical centre inside the image, or clamped edge samples would be visible"
                )
            }
            Error::InvalidWarpAlpha { warp_alpha } => {
                write!(
                    f,
                    "warp_alpha {warp_alpha} is outside the domain [0, 1] (it must be finite, from 0 to 1)"
                )
            }
            Error::WarpSourceWrongLength { expected, actual } => {
                write!(
                    f,
                    "warp source plane holds {actual} sample(s), expected {expected}"
                )
            }
            Error::WarpDestWrongLength { expected, actual } => {
                write!(
                    f,
                    "warp destination buffer holds {actual} sample(s), expected {expected}"
                )
            }
            Error::FixBadPixelsPlaneWrongLength { expected, actual } => {
                write!(
                    f,
                    "fix-bad-pixels plane holds {actual} sample(s), expected {expected}"
                )
            }
            Error::OutputBufferWrongLength { expected, actual } => {
                write!(
                    f,
                    "output buffer holds {actual} element(s), expected {expected}"
                )
            }
            Error::NotAColorFilterArray => f.write_str(
                "this plane has no colour filter array (color_filter is None) — a monochrome \
                 plane has nothing to demosaic",
            ),
            Error::UnsupportedCfaPattern {
                repeat_dim,
                pattern,
            } => {
                write!(
                    f,
                    "CFA pattern {pattern:?} with repeat_dim {repeat_dim:?} is not a supported \
                     2x2 Bayer (RGGB-family) mosaic"
                )
            }
            Error::UnsupportedCfaLayout { layout } => {
                write!(
                    f,
                    "CFALayout {layout} is not supported (only 1, a rectangular grid, is \
                     demosaiced)"
                )
            }
            Error::UnsupportedCfaPlaneColor { plane_color } => {
                write!(
                    f,
                    "CFAPlaneColor {plane_color:?} is not supported (only [0, 1, 2], RGB plane \
                     order)"
                )
            }
            Error::DemosaicSourceWrongLength { expected, actual } => {
                write!(
                    f,
                    "demosaic source mosaic holds {actual} sample(s), expected {expected}"
                )
            }
            Error::RgbBufferWrongLength { expected, actual } => {
                write!(
                    f,
                    "interleaved RGB buffer holds {actual} sample(s), expected {expected} (output width x output height x 3)"
                )
            }
            Error::ColorSourceWrongLength { expected, actual } => {
                write!(
                    f,
                    "colour source holds {actual} sample(s), expected {expected}"
                )
            }
            Error::MissingColorCalibration => f.write_str(
                "no usable colour calibration (AsShotNeutral + ForwardMatrix1 or invertible \
                 ColorMatrix1) — cannot build the camera to linear-sRGB transform",
            ),
            Error::LjpegUnsupportedProcess { sof } => {
                write!(
                    f,
                    "lossless JPEG: SOF marker {sof:#04x} is not SOF3 (only lossless Huffman is supported)"
                )
            }
            Error::LjpegUnsupportedComponentCount { nf } => {
                write!(
                    f,
                    "lossless JPEG: {nf} components, but only single-component (Nf = 1) scans are supported"
                )
            }
            Error::LjpegUnsupportedPrecision { precision } => {
                write!(
                    f,
                    "lossless JPEG: sample precision {precision} is outside the supported range (2..=16)"
                )
            }
            Error::LjpegUnsupportedPredictor { predictor } => {
                write!(
                    f,
                    "lossless JPEG: predictor {predictor} is outside the defined range (Ss in 1..=7)"
                )
            }
            Error::LjpegInvalidPointTransform {
                point_transform,
                precision,
            } => {
                write!(
                    f,
                    "lossless JPEG: point transform {point_transform} is not below the sample precision {precision} (Pt < P)"
                )
            }
            Error::LjpegRestartIntervalNotWholeRows {
                restart_interval,
                mcus_per_row,
            } => {
                write!(
                    f,
                    "lossless JPEG: restart interval {restart_interval} is not a whole multiple of the {mcus_per_row} MCUs per row (T.81 H.1.1)"
                )
            }
            Error::LjpegInvalidHuffmanTable => f.write_str(
                "lossless JPEG: malformed Huffman table (BITS/HUFFVAL length mismatch, a code \
                 that overruns 16 bits, or a symbol out of range)",
            ),
            Error::LjpegMissingMarker { marker } => {
                write!(
                    f,
                    "lossless JPEG: required marker {marker:#04x} is missing, or a segment length does not fit"
                )
            }
            Error::LjpegUnexpectedMarker { marker } => {
                write!(
                    f,
                    "lossless JPEG: unexpected marker {marker:#04x} where entropy data or a restart was expected"
                )
            }
            Error::LjpegPlaneWrongLength { expected, got } => {
                write!(
                    f,
                    "lossless JPEG: destination plane holds {got} sample(s), expected {expected} (lines x samples_per_line)"
                )
            }
            Error::LjpegPlaneShapeMismatch {
                expected_width,
                expected_height,
                decoded_width,
                decoded_height,
            } => {
                write!(
                    f,
                    "lossless JPEG: frame decodes to {decoded_width}x{decoded_height} \
                     (samples_per_line x components by lines), but its strip or tile declares \
                     {expected_width}x{expected_height}, a different number of samples"
                )
            }
            Error::LjpegReshapedTileUnsupported {
                tile_width,
                tile_length,
                decoded_width,
                decoded_height,
            } => {
                write!(
                    f,
                    "lossless JPEG: tile frame decodes to {decoded_width}x{decoded_height} \
                     (samples_per_line x components by lines), the {tile_width}x{tile_length} \
                     tile's sample count in another shape; a reshaped tile frame is valid DNG \
                     but unsupported"
                )
            }
            Error::LjpegUnsupportedSampling { factor } => {
                write!(
                    f,
                    "lossless JPEG: component sampling factors {factor:#04x} are not supported \
                     (only H = V = 1, 0x11)"
                )
            }
            Error::LjpegInvalidScanComponent { selector } => {
                write!(
                    f,
                    "lossless JPEG: scan component selector {selector} matches no frame \
                     component, or repeats an earlier selector"
                )
            }
            Error::LjpegUnsupportedScanComponentOrder { selector } => {
                write!(
                    f,
                    "lossless JPEG: scan lists the frame's components in another order than \
                     the frame (selector {selector} is out of place); only the frame's order \
                     is supported"
                )
            }
            Error::UnsupportedDngVersion { backward_version } => {
                let [a, b, c, d] = backward_version;
                write!(
                    f,
                    "DNG backward version {a}.{b}.{c}.{d} is newer than 1.7.1.0, the newest \
                     this library reads"
                )
            }
            // A malformed DNGBackwardVersion is refused under this variant too
            // (DEC-077 §2), but it says nothing about the samples.
            Error::UnsupportedTag {
                tag: ifd::TAG_DNG_BACKWARD_VERSION,
            } => {
                write!(
                    f,
                    "DNGBackwardVersion ({}) is malformed, so the file's reader version is \
                     unknown",
                    ifd::TAG_DNG_BACKWARD_VERSION
                )
            }
            // A malformed DNGVersion with no DNGBackwardVersion (DEC-078 §2):
            // the backward version's default is then unknown.
            Error::UnsupportedTag {
                tag: ifd::TAG_DNG_VERSION,
            } => {
                write!(
                    f,
                    "DNGVersion ({}) is malformed and DNGBackwardVersion is absent, so the \
                     file's reader version is unknown",
                    ifd::TAG_DNG_VERSION
                )
            }
            Error::UnsupportedTag { tag } => {
                write!(
                    f,
                    "{} ({tag}) changes what the samples mean and is not applied yet",
                    tag_name(*tag)
                )
            }
            Error::LjpegPrecisionMismatch {
                precision,
                bits_per_sample,
            } => {
                write!(
                    f,
                    "lossless JPEG: frame precision {precision} does not match BitsPerSample \
                     {bits_per_sample}"
                )
            }
            Error::MalformedTag { tag } => {
                write!(
                    f,
                    "{} ({tag}) is present but malformed, so the develop cannot use it",
                    tag_name(*tag)
                )
            }
            Error::InvalidWriteInput(reason) => {
                write!(f, "DNG writer input refused: {reason}")
            }
            Error::UnsupportedOpcodeForFraming {
                list,
                opcode_id,
                framing,
            } => {
                write!(
                    f,
                    "OpcodeList{list} opcode {opcode_id} depends on stored-plane positions or \
                     on the Bayer phase, which a {framing} cut would shift; write it at \
                     full-sensor framing"
                )
            }
            Error::UnsupportedCfaForWriting { repeat_dim, colors } => {
                write!(
                    f,
                    "the DNG writer writes only a 2x2 Bayer pattern over red, green and blue, \
                     not this {}x{} pattern over {colors} colour(s)",
                    repeat_dim[0], repeat_dim[1]
                )
            }
            Error::InvalidRowRange { start, end, height } => {
                write!(
                    f,
                    "row range {start}..{end} is not a non-empty range within the plane's {height} row(s)"
                )
            }
            Error::InvalidMixWeights { channel: Some(channel) } => {
                write!(
                    f,
                    "mix weight {channel} is not a non-negative rational with a positive denominator"
                )
            }
            Error::InvalidMixWeights { channel: None } => {
                f.write_str("mix weights do not sum to exactly one")
            }
            Error::MonoBufferWrongLength { expected, actual } => {
                write!(
                    f,
                    "mono buffer holds {actual} sample(s), expected {expected} (width x rows)"
                )
            }
            Error::MixRowOutOfRange { channel } => {
                write!(
                    f,
                    "the mixer's fixed-point row entry for camera channel {channel} is out of range"
                )
            }
            Error::InvalidToneMapExposure { exposure } => {
                write!(
                    f,
                    "tone map exposure {exposure} is outside [2^-24, 2^24] (it must be finite, from 2^-24 to 2^24)"
                )
            }
            Error::InvalidToneMapWhitePoint { white_point } => {
                write!(
                    f,
                    "tone map white point {white_point} is outside [2^-24, 2^24] (it must be finite, from 2^-24 to 2^24)"
                )
            }
            Error::InvalidHableConstant { constant, value } => {
                write!(
                    f,
                    "Hable constant {constant} = {value} is not accepted (A, B, D and F must be finite, from 2^-24 to 2^24; C finite, from 2^-24 to 1; E finite, from 0 to 2^24; and E below F*C)"
                )
            }
            Error::NonFiniteToneMapInput { index } => {
                write!(
                    f,
                    "tone map input sample {index} is NaN or infinite, which has no display value"
                )
            }
            Error::NonFiniteSrgbEncodeInput { index } => {
                write!(
                    f,
                    "sRGB encode input sample {index} is NaN or infinite, which has no display value"
                )
            }
        }
    }
}

impl core::error::Error for Error {}

/// The DNG or TIFF name of a tag [`Error::UnsupportedTag`] (`DEC-077` §2) or
/// [`Error::MalformedTag`] (`DEC-078` §2) can carry, for its `Display`. Any
/// other number reads as "tag".
fn tag_name(tag: u16) -> &'static str {
    match tag {
        ifd::TAG_ORIENTATION => "Orientation",
        ifd::TAG_CFA_PLANE_COLOR => "CFAPlaneColor",
        ifd::TAG_CFA_LAYOUT => "CFALayout",
        ifd::TAG_BLACK_LEVEL_REPEAT_DIM => "BlackLevelRepeatDim",
        ifd::TAG_BLACK_LEVEL => "BlackLevel",
        ifd::TAG_WHITE_LEVEL => "WhiteLevel",
        ifd::TAG_DEFAULT_CROP_ORIGIN => "DefaultCropOrigin",
        ifd::TAG_DEFAULT_CROP_SIZE => "DefaultCropSize",
        ifd::TAG_COLOR_MATRIX_1 => "ColorMatrix1",
        ifd::TAG_COLOR_MATRIX_2 => "ColorMatrix2",
        ifd::TAG_CAMERA_CALIBRATION_1 => "CameraCalibration1",
        ifd::TAG_CAMERA_CALIBRATION_2 => "CameraCalibration2",
        ifd::TAG_ANALOG_BALANCE => "AnalogBalance",
        ifd::TAG_CALIBRATION_ILLUMINANT_1 => "CalibrationIlluminant1",
        ifd::TAG_CALIBRATION_ILLUMINANT_2 => "CalibrationIlluminant2",
        ifd::TAG_ACTIVE_AREA => "ActiveArea",
        ifd::TAG_CAMERA_CALIBRATION_SIGNATURE => "CameraCalibrationSignature",
        ifd::TAG_PROFILE_CALIBRATION_SIGNATURE => "ProfileCalibrationSignature",
        ifd::TAG_FORWARD_MATRIX_1 => "ForwardMatrix1",
        ifd::TAG_FORWARD_MATRIX_2 => "ForwardMatrix2",
        ifd::TAG_SAMPLE_FORMAT => "SampleFormat",
        ifd::TAG_LINEARIZATION_TABLE => "LinearizationTable",
        ifd::TAG_BLACK_LEVEL_DELTA_H => "BlackLevelDeltaH",
        ifd::TAG_BLACK_LEVEL_DELTA_V => "BlackLevelDeltaV",
        ifd::TAG_SUB_TILE_BLOCK_SIZE => "SubTileBlockSize",
        ifd::TAG_ROW_INTERLEAVE_FACTOR => "RowInterleaveFactor",
        ifd::TAG_COLUMN_INTERLEAVE_FACTOR => "ColumnInterleaveFactor",
        _ => "tag",
    }
}

/// The coarse class of an [`Error`], returned by [`Error::kind`] (`SPEC-040`,
/// `DEC-051`).
///
/// It answers one question a batch consumer has about a failed file: skip it,
/// log it as bad data, or fix the calling code. Only the three kinds are
/// stable; an individual [`Error`] variant may be re-classified in a later
/// release. `#[non_exhaustive]` so a fourth kind can be added without breaking
/// a caller's `match`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErrorKind {
    /// The input is well-formed for its format but uses a format, version,
    /// feature or variant this library does not implement — a different or
    /// later decoder could read it. Remedy: skip it or use another tool.
    Unsupported,
    /// The input bytes are malformed, truncated, internally inconsistent, or
    /// hostile (exceed a structural limit, alias, or carry out-of-range
    /// values). Remedy: the file is bad.
    Corrupt,
    /// The outcome was decided by an argument the caller passed, not by the
    /// file: a buffer of the wrong length, or the caller's own pixel budget
    /// ([`Error::PlaneTooLarge`]). Remedy: fix the call.
    CallerError,
}

impl Error {
    /// Classifies this error as [`ErrorKind::Unsupported`],
    /// [`ErrorKind::Corrupt`] or [`ErrorKind::CallerError`] (`DEC-051`).
    ///
    /// Total and infallible. The classification is advisory routing: only the
    /// three kinds are a stability promise, not the kind of any one variant.
    #[must_use]
    pub fn kind(&self) -> ErrorKind {
        // No wildcard arm, deliberately (DEC-051). `Error` is defined in this
        // crate, so this match must name every variant even though `Error` is
        // `#[non_exhaustive]` downstream; a new variant fails to compile here
        // until it is classified. Do not add `_ =>` to silence that error.
        match self {
            // The caller's argument decided it: a mis-sized buffer, or the
            // caller's own `max_pixels` budget (DEC-050).
            Error::PlaneBufferWrongLength { .. }
            | Error::PlaneUnitMismatch { .. }
            | Error::PlaneTooLarge { .. }
            | Error::SourcePlaneWrongLength { .. }
            | Error::DevelopBufferWrongLength { .. }
            | Error::DevelopScratchWrongLength { .. }
            | Error::WarpSourceWrongLength { .. }
            | Error::WarpDestWrongLength { .. }
            | Error::FixBadPixelsPlaneWrongLength { .. }
            | Error::GainMapImageWrongLength { .. }
            | Error::OutputBufferWrongLength { .. }
            | Error::DemosaicSourceWrongLength { .. }
            | Error::RgbBufferWrongLength { .. }
            | Error::ColorSourceWrongLength { .. }
            | Error::LjpegPlaneWrongLength { .. }
            | Error::InvalidWarpAlpha { .. }
            | Error::NonFiniteWarpCoefficients
            | Error::InvalidWriteInput(_)
            | Error::InvalidRowRange { .. }
            | Error::InvalidMixWeights { .. }
            | Error::MonoBufferWrongLength { .. }
            // SPEC-101, DEC-089: the tone map's options and input buffer are
            // the caller's arguments.
            | Error::InvalidToneMapExposure { .. }
            | Error::InvalidToneMapWhitePoint { .. }
            // SPEC-130, DEC-108: Hable's constants are the caller's argument.
            | Error::InvalidHableConstant { .. }
            | Error::NonFiniteToneMapInput { .. }
            // SPEC-128, DEC-105: the sRGB f32 encoders' input buffer is the
            // caller's argument.
            | Error::NonFiniteSrgbEncodeInput { .. } => ErrorKind::CallerError,

            // Well-formed input this library does not decode. A non-TIFF or a
            // TIFF with no RAW sensor IFD is "not a file I read", and a file
            // with no usable colour calibration cannot be colour-developed.
            Error::NotTiff { .. }
            | Error::UnsupportedTiffVersion { .. }
            | Error::NoSensorIfd
            | Error::UnsupportedCompression { .. }
            | Error::UnsupportedBitDepth { .. }
            | Error::UnsupportedStripLayout { .. }
            | Error::UnsupportedTileRowBits { .. }
            | Error::UnsupportedPreviewLayout { .. }
            | Error::UnsupportedOrientation { .. }
            | Error::UnsupportedMandatoryOpcode { .. }
            | Error::UnsupportedOpcodeVersion { .. }
            | Error::UnsupportedRequiredOpcode { .. }
            | Error::UnsupportedWarpTangentialTerms { .. }
            | Error::UnsupportedWarpFold { .. }
            | Error::UnsupportedWarpedFullActiveArea { .. }
            | Error::NotAColorFilterArray
            | Error::UnsupportedCfaPattern { .. }
            | Error::UnsupportedCfaLayout { .. }
            | Error::UnsupportedCfaPlaneColor { .. }
            | Error::UnsupportedDngVersion { .. }
            | Error::UnsupportedTag { .. }
            | Error::MissingColorCalibration
            | Error::MixRowOutOfRange { .. }
            | Error::LjpegUnsupportedProcess { .. }
            | Error::LjpegUnsupportedComponentCount { .. }
            | Error::LjpegUnsupportedPrecision { .. }
            | Error::LjpegUnsupportedPredictor { .. }
            | Error::LjpegUnsupportedSampling { .. }
            | Error::LjpegUnsupportedScanComponentOrder { .. }
            // SPEC-119 (DEC-100 item 3): a valid DNG tile layout irradiance
            // does not decode, not a broken file.
            | Error::LjpegReshapedTileUnsupported { .. }
            | Error::UnsupportedOpcodeForFraming { .. }
            | Error::UnsupportedCfaForWriting { .. } => ErrorKind::Unsupported,

            // Malformed, truncated, inconsistent or hostile bytes, including
            // out-of-range values read from the file (the Invalid* variants).
            Error::Truncated { .. }
            | Error::UnreadableOpcodeList { .. }
            | Error::MalformedTag { .. }
            | Error::CyclicIfd { .. }
            | Error::IfdDepthExceeded { .. }
            | Error::TooManyIfds { .. }
            | Error::TooManyGainMaps { .. }
            | Error::IfdTableBytesExceedFile { .. }
            | Error::UnexpectedFieldType { .. }
            | Error::ValueOverflow { .. }
            | Error::MalformedRationalValue { .. }
            | Error::RationalValueOutOfRange { .. }
            | Error::TagTooLarge { .. }
            | Error::MissingTag { .. }
            | Error::LjpegInvalidScanComponent { .. }
            | Error::OffsetOutOfRange { .. }
            | Error::NoSensorIfdCandidatesMalformed { .. }
            | Error::MissingRowsPerStrip { .. }
            | Error::PackedSizeMismatch { .. }
            | Error::StripBytesExceedFile { .. }
            | Error::InvalidTileLayout { .. }
            | Error::StripsAndTiles { .. }
            | Error::InvalidPreviewLayout { .. }
            | Error::InvalidActiveArea { .. }
            | Error::InvalidDefaultCrop { .. }
            | Error::InvalidLevels { .. }
            | Error::InvalidBlackLevelPattern { .. }
            | Error::MalformedOpcodeParams { .. }
            | Error::LjpegInvalidPointTransform { .. }
            | Error::LjpegRestartIntervalNotWholeRows { .. }
            | Error::LjpegInvalidHuffmanTable
            | Error::LjpegMissingMarker { .. }
            | Error::LjpegUnexpectedMarker { .. }
            | Error::LjpegPlaneShapeMismatch { .. }
            | Error::LjpegPrecisionMismatch { .. } => ErrorKind::Corrupt,
        }
    }
}

#[cfg(test)]
#[allow(
    // Test code is not a parse/decode path exercised on untrusted input
    // (AGENTS.md §11, guidance/toolchain-brief.md); the same five lints are
    // allowed here as in src/bin/irr.rs.
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::arithmetic_side_effects
)]
mod tests {
    #[test]
    fn error_type_is_public_and_non_exhaustive() {
        // Error is constructible from within the crate and Debug-printable.
        let e = crate::Error::Truncated { at: 0, len: 0 };
        assert!(format!("{e:?}").contains("Truncated"));
    }

    #[test]
    fn error_display_carries_context() {
        let e = crate::Error::Truncated { at: 4, len: 2 };
        let msg = e.to_string();
        assert!(msg.contains('4'));
        assert!(msg.contains('2'));
    }

    #[test]
    fn develop_version_is_nonempty() {
        // DEC-028: the epoch string is folded into a downstream cache key, so
        // an empty value would silently stop invalidating. A non-empty assert
        // is the whole contract — the value itself is opaque to this crate.
        assert!(!crate::DEVELOP_VERSION.is_empty());
    }
}
