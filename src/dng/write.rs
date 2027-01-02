//! The `u16` DNG writer: one sensor plane, monochrome (`SPEC-061`) or a 2×2
//! Bayer colour filter array (`SPEC-102`) with its colour tags (`SPEC-103`),
//! unchanged, as an uncompressed little-endian DNG in a caller-sized buffer.
//! Either kind can carry the raw-image tags its source had (`SPEC-104`).
//!
//! # Use
//!
//! Ask for the size, allocate, write:
//!
//! ```
//! use irradiance::dng::write::{write_into, written_len, Framing, WriteOptions};
//!
//! let (width, height) = (4, 2);
//! let samples = [0u16, 1, 2, 3, 4, 5, 6, 7];
//! let mut options = WriteOptions::default();
//! options.framing = Framing::FullSensor;
//! options.unique_camera_model = Some("Example Monochrome");
//! let max_pixels = 1 << 28;
//!
//! let len = written_len(&samples, width, height, &options, max_pixels)?;
//! let mut file = vec![0u8; len];
//! write_into(&samples, width, height, &options, max_pixels, &mut file)?;
//! assert_eq!(&file[..4], b"II*\0");
//! # Ok::<(), irradiance::Error>(())
//! ```
//!
//! [`write_to_vec`] does both steps with one allocation.
//!
//! # What is written
//!
//! The raw plane is IFD0 (`NewSubFileType` 0), stored as one strip of
//! little-endian `u16` samples (`DEC-075` §1, §2). `DNGBackwardVersion` is
//! the highest of 1.1.0.0, 1.3.0.0 when any opcode list is written, and the
//! version every mandatory opcode (flags bit 0 clear) declares, in any of the
//! three lists; `DNGVersion` is the higher of 1.4.0.0 and that (`DEC-099`,
//! amending `DEC-075` §3). Optional opcodes raise neither. `Orientation`,
//! `WhiteLevel`, `DefaultCropOrigin`/`Size` and `UniqueCameraModel` are
//! always written; `BlackLevel`,
//! `BlackLevelRepeatDim`, `ActiveArea`, `MaskedAreas` and the three opcode
//! lists when the options carry them and the framing keeps them.
//!
//! Metadata a source carries (`SPEC-081`) is written whenever its option is
//! `Some`, under every framing: the eight descriptive ASCII tags (`Make`,
//! `Model`, `Software`, `DateTime`, `Artist`, `Copyright`,
//! `LocalizedCameraModel`, `CameraSerialNumber`; an empty string writes an
//! empty tag, `DEC-081` §2), `XMLPacket` (the XMP packet as `BYTE`s, never
//! parsed), and the raw-image tags below.
//!
//! An [`ExifBlock`] is copied verbatim to file offset [`EXIF_BLOCK_BASE`] (8),
//! right after the header, and never parsed or rebased (`DEC-072`): the caller
//! builds it for that base (ask [`exif_block_base`]). One 0 pad byte follows
//! an odd-length block, then IFD0. `ExifIFD` and `GPSInfo` are written as the
//! base plus each in-block offset given:
//!
//! ```text
//! offset 0   II 42 <IFD0 offset>
//! offset 8   the EXIF block, verbatim (when given), then a 0 pad if odd
//!            IFD0
//!            out-of-line values, in tag order, each at an even offset
//!            the preview IFD and its out-of-line values (with a preview)
//!            the JPEG (with a preview), at an even offset
//!            the raw strip, at an even offset, last
//! ```
//!
//! Every pad byte is 0.
//!
//! A [`JpegPreview`] (`SPEC-082`, `DEC-082`) is a reduced-resolution
//! subfile: IFD0 gains a `SubIFDs` entry (330, `LONG`, count 1) pointing at
//! one preview IFD, which has no next IFD (nor has IFD0). Its tags, in order:
//! `NewSubFileType` 1, `ImageWidth` and `ImageLength` (the caller's),
//! `BitsPerSample` (8, 8, 8 for YCbCr; 8 for gray), `Compression` 7,
//! `PhotometricInterpretation` (6 YCbCr, 1 gray), `StripOffsets` (the JPEG),
//! `SamplesPerPixel` (3 or 1), `RowsPerStrip` (the height), `StripByteCounts`
//! (the JPEG's length), `PlanarConfiguration` 1. The JPEG is copied verbatim
//! and never decoded. Without a preview none of this is written.
//!
//! ## Raw-image tags
//!
//! These describe the raw image to a raw converter (`DEC-074`, `DEC-111`).
//! Each is written when its option is given, for a monochrome or a CFA plane
//! and under every framing. There are two exceptions: `BayerGreenSplit` needs a
//! CFA, and `DefaultUserCrop` is written under one framing only.
//!
//! | Tag | Type | Count | Checked |
//! |---|---|---|---|
//! | `LinearizationTable` (50712) | `SHORT` | entries | 2 to 65536 entries |
//! | `DefaultScale` (50718) | `RATIONAL` | 2 | each value unsigned |
//! | `BaselineExposure` (50730) | `SRATIONAL` | 1 | no zero denominator |
//! | `BaselineNoise` (50731) | `RATIONAL` | 1 | unsigned |
//! | `BaselineSharpness` (50732) | `RATIONAL` | 1 | unsigned |
//! | `BayerGreenSplit` (50733) | `LONG` | 1 | needs a CFA |
//! | `LinearResponseLimit` (50734) | `RATIONAL` | 1 | unsigned |
//! | `AntiAliasStrength` (50738) | `RATIONAL` | 1 | unsigned |
//! | `ShadowScale` (50739) | `RATIONAL` | 1 | unsigned |
//! | `BestQualityScale` (50780) | `RATIONAL` | 1 | unsigned |
//! | `RawDataUniqueID` (50781) | `BYTE` | 16 | nothing |
//! | `NoiseProfile` (51041) | `DOUBLE` | 2 × functions | one function, or one per colour plane; each finite, its scale above 0, its offset at least 0 |
//! | `DefaultUserCrop` (51125) | `RATIONAL` | 4 | unsigned, not empty, inside 0 to 1; written only under [`Framing::StandardCrop`] |
//!
//! "Unsigned" means no zero denominator and no negative part. Values are
//! written exactly as given: no rational is reduced, and a `DOUBLE` keeps its
//! bits. What a well-formed value means is not checked, so a value that Adobe's
//! `dng_validate` complains about is written all the same. The ones we know of:
//! a zero `DefaultScale`, a `BestQualityScale` below 1, or a huge value in
//! either, such as 2147483647 (an error); and a zero `ShadowScale` or an
//! `AntiAliasStrength` above 1 (a warning).
//!
//! The writer applies none of them. irradiance's own develops ignore them too,
//! except that they refuse a file with a `LinearizationTable`; see
//! [`WriteOptions::linearization_table`]. [`WriteOptions::raw_data_unique_id`]
//! says when a source's ID may be copied.
//!
//! ## A colour filter array
//!
//! With [`WriteOptions::cfa`] the plane is a CFA mosaic (`DEC-090`). The file
//! is the monochrome one, laid out the same way, with these tags changed or
//! added:
//!
//! | Tag | Type | Count | Value |
//! |---|---|---|---|
//! | `PhotometricInterpretation` (262) | `SHORT` | 1 | 32803, in place of 34892 |
//! | `CFARepeatPatternDim` (33421) | `SHORT` | 2 | rows, columns |
//! | `CFAPattern` (33422) | `BYTE` | rows × columns | the pattern, verbatim |
//! | `CFAPlaneColor` (50710) | `BYTE` | colours | always written |
//! | `CFALayout` (50711) | `SHORT` | 1 | 1 (rectangular), always written |
//! | `ColorMatrix1` (50721) | `SRATIONAL` | 3 × colours | required, verbatim |
//! | `ColorMatrix2` (50722) | `SRATIONAL` | 3 × colours | when given, verbatim |
//! | `CameraCalibration1` (50723) | `SRATIONAL` | colours × colours | when given, verbatim |
//! | `CameraCalibration2` (50724) | `SRATIONAL` | colours × colours | when given, verbatim |
//! | `AnalogBalance` (50727) | `RATIONAL` | colours | when given, verbatim |
//! | `AsShotNeutral` (50728) | `RATIONAL` | colours | when given, verbatim |
//! | `CalibrationIlluminant1` (50778) | `SHORT` | 1 | when given, verbatim |
//! | `CalibrationIlluminant2` (50779) | `SHORT` | 1 | when given, verbatim |
//! | `CameraCalibrationSignature` (50931) | `ASCII` | length + NUL | when given, verbatim |
//! | `ProfileCalibrationSignature` (50932) | `ASCII` | length + NUL | when given, verbatim |
//! | `ForwardMatrix1` (50964) | `SRATIONAL` | 3 × colours | when given, verbatim |
//! | `ForwardMatrix2` (50965) | `SRATIONAL` | 3 × colours | when given, verbatim |
//!
//! ```
//! use irradiance::dng::write::{write_to_vec, CfaPattern, WriteOptions};
//! use irradiance::ifd::Rational;
//!
//! let samples = vec![1000u16; 64 * 48];
//! let r = |num| Rational { num, den: 10_000 };
//! // Made-up numbers: use your own sensor's XYZ-to-camera matrix.
//! let matrix = [
//!     r(8000), r(-2000), r(-1000),
//!     r(-4000), r(12000), r(2000),
//!     r(-500), r(1500), r(6000),
//! ];
//! let neutral = [r(5000), r(10_000), r(6000)];
//! let mut options = WriteOptions::default();
//! options.unique_camera_model = Some("Example Bayer");
//! options.cfa = Some(CfaPattern::new([2, 2], &[0, 1, 1, 2])); // RGGB
//! options.color_matrix_1 = &matrix;
//! options.as_shot_neutral = &neutral;
//! let file = write_to_vec(&samples, 64, 48, &options, 1 << 28)?;
//! assert_eq!(&file[..4], b"II*\0");
//! # Ok::<(), irradiance::Error>(())
//! ```
//!
//! Accepted today are the four Bayer phases (RGGB, BGGR, GRBG, GBRG) over
//! `CFAPlaneColor` 0, 1, 2; any other valid pattern is
//! [`Error::UnsupportedCfaForWriting`]. `CFAPattern` and the `BlackLevel`
//! repeat count from the active area's origin (`DEC-040`), which is where the
//! framings that cut, cut. So neither is ever rewritten, and every photosite
//! keeps its colour, at odd origins too.
//!
//! A CFA file at [`Framing::FullSensor`] or [`Framing::FullActiveArea`] has a
//! default crop reaching the active area's edge. Adobe's `dng_validate` then
//! warns "Too little padding" on each edge, because its demosaic wants two
//! photosites around the crop. That is what those framings mean (`DEC-090`
//! item 6); use [`Framing::StandardCrop`] with an inset crop to avoid it.
//! Leaving out `AsShotNeutral` is legal and also draws a warning.
//!
//! `BlackLevel` is `LONG` from [`WriteOptions::black_level`] or `RATIONAL`
//! from [`WriteOptions::black_level_exact`], for a monochrome plane as well.
//!
//! ## Colour tags
//!
//! The colour tags (`DEC-109`) are everything
//! [`crate::color::develop_color_into`] reads, so a file re-written with all
//! the tags its source carries develops like its source. The one exception is
//! near the active area's edge, under a framing that cuts, when the source
//! stores pixels outside its active area: the source's develop reads them and
//! the written file no longer has them. [`Framing::FullActiveArea`] says how
//! far that reaches. [`Framing::FullSensor`] cuts nothing and has no exception.
//!
//! Values are written as given and only their shape is checked: the counts
//! above, no zero denominator, both parts of every `AnalogBalance` and
//! `AsShotNeutral` value positive, and printable ASCII of at most 1024 bytes
//! in a signature (an empty one writes an empty tag). How the tags fit
//! together is not checked. These four inputs are written, and Adobe's
//! `dng_validate` complains about each:
//!
//! - `ColorMatrix2` with an illuminant missing, or with two equal ones: a
//!   warning ("Invalid CalibrationIlluminant pair").
//! - `ColorMatrix2` with an illuminant of 0 (unknown): the same warning.
//! - A colour matrix or a calibration that cannot be inverted: an error.
//! - A `ForwardMatrix1` that does not map equal camera values to D50 white: an
//!   error. So is such a `ForwardMatrix2`, but only beside `ColorMatrix2` and
//!   both illuminants.
//!
//! In the first two cases the develop uses the first illuminant alone. It does
//! the same for an illuminant code it does not know (255, say), and there
//! `dng_validate` does not warn.
//!
//! The develop applies `CameraCalibration1` and `CameraCalibration2` only when
//! the two signatures are equal, and an absent signature counts as an empty
//! one. So leaving out one of a source's two equal signatures changes the
//! develop.
//!
//! ## Tags not written
//!
//! Only the tags named here are written. There is no pass-through for a
//! source's other tags, so re-writing a file drops them: among them
//! `DNGPrivateData`, the MakerNote (unless the caller's [`ExifBlock`] holds
//! one), `OriginalRawFileData` and `OriginalRawFileName`. Adobe's converter
//! keeps MakerNotes; this writer does not.
//!
//! `AsShotWhiteXY` is never written; give `AsShotNeutral`, which the develop
//! needs. Neither raw digest (`NewRawImageDigest`, `RawImageDigest`) is
//! written either, so re-writing a file drops its digest: a copied one would be
//! wrong as soon as a sample or the framing changed (`DEC-109` items 4 and 5).
//!
//! ## Camera name
//!
//! `UniqueCameraModel` is the caller's choice, and raw converters act on it:
//! Lightroom looks up its own camera profile by that name. A file that names
//! a real camera can therefore render with Adobe's profile instead of the
//! matrix written here. Give a made-up or modified sensor its own name. The
//! writer neither checks the name nor marks a file as synthetic.
//!
//! ## Framing
//!
//! Framing (`DEC-073`) is expressed as tags. Samples are cut only at the
//! `ActiveArea` edge and never rotated:
//!
//! | [`Framing`] | Samples | `ActiveArea` | `DefaultCrop` | `MaskedAreas` |
//! |---|---|---|---|---|
//! | `FullSensor` | the whole plane | when given | the whole active area | when given |
//! | `FullActiveArea` | the active area | omitted | the whole active area | refused |
//! | `StandardCrop` | the active area | omitted | the caller's, or the whole active area | refused |
//!
//! Opcode lists are copied verbatim, never applied or edited. Every list's
//! opcode headers (id, version, flags, size) are walked under every framing,
//! for the versions above; a list whose headers do not add up to its length
//! is refused, and so is a mandatory opcode declaring a version newer than
//! 1.7.1.0, the newest irradiance knows (`DEC-099` §4). Under the two
//! framings that cut, `OpcodeList1` (which works on stored-plane coordinates)
//! is accepted only when every opcode in it is position-independent: today
//! only `FixBadPixelsConstant` (id 4, `DEC-075` §5). Not even that one is
//! accepted for a CFA plane whose active area's top or left is odd: the opcode
//! names a Bayer phase counted from the stored plane's origin, which such a
//! cut would shift (`DEC-090` item 4). Write it at full-sensor framing.
//!
//! # Checks and their order
//!
//! [`written_len`] and [`write_into`] run the same checks in the same order
//! and return the same error for the same input; [`write_into`] then also
//! checks `dst`'s length. The order is: the pixel budget
//! ([`Error::PlaneTooLarge`], before any size arithmetic), the sample count,
//! the geometry (active area, default crop, masked areas), the levels (the
//! repeat dimensions, not both forms, the count, then exact values), the CFA
//! (its repeat dimensions, the pattern's count, the plane colours, each
//! pattern value, then whether the writer supports it), the colour tags in
//! tag order (without a CFA, the first one given is refused, `BayerGreenSplit`
//! among them, between `AsShotNeutral` and `CalibrationIlluminant1`; with one,
//! `ColorMatrix1` present, its count and its values, then the count and the
//! values of each of `ColorMatrix2`, `CameraCalibration1`,
//! `CameraCalibration2`, `AnalogBalance` and `AsShotNeutral`, then
//! `CameraCalibrationSignature` and `ProfileCalibrationSignature`, then the
//! count and the values of `ForwardMatrix1` and `ForwardMatrix2`), the
//! orientation,
//! `UniqueCameraModel`, the descriptive strings in tag order
//! (printable ASCII of at most 1024 bytes, then `DateTime`'s form), the
//! raw-image tags in the order of their table (each `NoiseProfile`'s count
//! before its values, and `DefaultUserCrop`'s values before its bounds), the EXIF block's IFD offsets (at least one,
//! each even and leaving room for its entry count inside the block), the XMP
//! packet (not empty), the preview (its bytes start `FF D8`, then each
//! dimension is 1 to 65535), the opcode lists (none empty; then the walk of
//! lists 1, 2 and 3, each well-formed; then no mandatory opcode newer than
//! 1.7.1.0; then `OpcodeList1`'s allow-list under a cut), the output size.
//! Every refusal is [`Error::InvalidWriteInput`] with a [`WriteInputError`]
//! reason (`ErrorKind::CallerError`), except a mandatory opcode newer than
//! 1.7.1.0, which is [`Error::UnsupportedOpcodeVersion`], an `OpcodeList1`
//! opcode a cut would shift, which is
//! [`Error::UnsupportedOpcodeForFraming`], and a valid CFA the writer does not
//! write yet, which is [`Error::UnsupportedCfaForWriting`] (all three
//! `ErrorKind::Unsupported`).
//!
//! # Allocation and determinism
//!
//! [`written_len`] and [`write_into`] allocate nothing (`DEC-075` §9).
//! [`write_into`] writes every byte of `dst`, so whatever the buffer held
//! never reaches the file, and the same input always gives the same bytes.
//!
//! **Provenance** (`docs/provenance-ledger.md`): TIFF 6.0 §2 and §8, the Adobe
//! DNG Specification 1.7.1 (tag set and placement, the opcode-list header
//! layout and flags, Appendix A issues 7 and 16 for `DNGBackwardVersion`
//! against mandatory opcodes, tags 50709, 50712, 50718, 50730 to 50735, 50738,
//! 50739, 50780, 50781, 51041 and 51125), Exif 2.32 §4.6.3 (the `ExifIFD` and `GPSInfo` pointers), XMP
//! Specification Part 3 §1.1.4 (tag 700), TIFF Technical Note 2 and TIFF/EP
//! (the JPEG preview subfile), ITU-T T.81 (the SOI marker only), `DEC-072`,
//! `DEC-074`, `DEC-081`, `DEC-082`, `DEC-111` and `DEC-008` in the writing direction; for
//! a CFA plane, TIFF/EP (`CFARepeatPatternDim`, `CFAPattern` and the colour
//! codes) and DNG 1.7.1 (tags 50710, 50711, 50714, 50721 to 50724, 50727,
//! 50728, 50778, 50779, 50931, 50932, 50964 and 50965); the layout follows this repository's own test writer
//! (`tests/support/dng_writer.rs`, `SPEC-057`). No writer implementation was
//! read.

use crate::ifd::{
    ActiveArea, DefaultCropOrigin, DefaultCropSize, TAG_ACTIVE_AREA, TAG_ANALOG_BALANCE,
    TAG_AS_SHOT_NEUTRAL, TAG_BITS_PER_SAMPLE, TAG_BLACK_LEVEL, TAG_BLACK_LEVEL_REPEAT_DIM,
    TAG_CALIBRATION_ILLUMINANT_1, TAG_CALIBRATION_ILLUMINANT_2, TAG_CAMERA_CALIBRATION_1,
    TAG_CAMERA_CALIBRATION_2, TAG_CAMERA_CALIBRATION_SIGNATURE, TAG_CFA_LAYOUT, TAG_CFA_PATTERN,
    TAG_CFA_PLANE_COLOR, TAG_CFA_REPEAT_PATTERN_DIM, TAG_COLOR_MATRIX_1, TAG_COLOR_MATRIX_2,
    TAG_COMPRESSION, TAG_DEFAULT_CROP_ORIGIN, TAG_DEFAULT_CROP_SIZE, TAG_DNG_BACKWARD_VERSION,
    TAG_DNG_VERSION, TAG_FORWARD_MATRIX_1, TAG_FORWARD_MATRIX_2, TAG_IMAGE_LENGTH, TAG_IMAGE_WIDTH,
    TAG_LINEARIZATION_TABLE, TAG_MASKED_AREAS, TAG_NEW_SUBFILE_TYPE, TAG_OPCODE_LIST_1,
    TAG_OPCODE_LIST_2, TAG_OPCODE_LIST_3, TAG_ORIENTATION, TAG_PHOTOMETRIC,
    TAG_PROFILE_CALIBRATION_SIGNATURE, TAG_ROWS_PER_STRIP, TAG_SAMPLES_PER_PIXEL,
    TAG_STRIP_BYTE_COUNTS, TAG_STRIP_OFFSETS, TAG_SUB_IFDS, TAG_WHITE_LEVEL,
};
use crate::ifd::{NoiseFunction, Rational};
use crate::opcode::{FLAG_OPTIONAL, MAX_SUPPORTED_OPCODE_VERSION};
use crate::Error;

pub use crate::write_types::{Framing, WriteInputError};

// ─────────────────────────────────────────────────────────────────────────────
// The options
// ─────────────────────────────────────────────────────────────────────────────

/// What to write beside the samples (`SPEC-061` §2).
///
/// `#[non_exhaustive]` (`DEC-052`): later writer specs add fields (the EXIF
/// block, XMP, descriptive tags, rendering hints, a preview). Start from
/// [`WriteOptions::default`] and assign the fields you need.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct WriteOptions<'a> {
    /// Which samples to store and how to frame them. Default
    /// [`Framing::StandardCrop`].
    pub framing: Framing,
    /// The active area, in stored-plane coordinates. `None` means the whole
    /// plane is active.
    pub active_area: Option<ActiveArea>,
    /// The default crop, relative to the active area (as DNG stores it), so
    /// it carries over a cut unchanged. `None` means the whole active area.
    /// Written only under [`Framing::StandardCrop`]; always validated.
    pub default_crop: Option<(DefaultCropOrigin, DefaultCropSize)>,
    /// TIFF `Orientation`, 1 to 8. Default 1. Always written (`DEC-075` §4).
    pub orientation: u16,
    /// `BlackLevel`, one value per repeat position, row-major. Empty means the
    /// tag is omitted.
    pub black_level: &'a [u32],
    /// `BlackLevelRepeatDim` `[rows, cols]`. `None` means the tag is omitted
    /// (DNG's default is 1 × 1).
    pub black_level_repeat_dim: Option<[u16; 2]>,
    /// `WhiteLevel`. Default 65535, the DNG default for 16-bit samples.
    /// Always written.
    ///
    /// The written file is always 16-bit, so a source with fewer bits needs
    /// its own white level here. When the source has no `WhiteLevel` tag
    /// ([`crate::ifd::Sensor::white_level`] is `None`), DNG's default for it
    /// is `2^bits − 1` (4095 for 12-bit, 16383 for 14-bit): pass that
    /// explicitly, or the written file's samples are read against 65535 and
    /// develop several stops dark.
    pub white_level: u32,
    /// `MaskedAreas`, in stored-plane coordinates. Only
    /// [`Framing::FullSensor`] keeps the margin they describe, so a non-empty
    /// list under another framing is refused (`DEC-075` §6).
    pub masked_areas: &'a [ActiveArea],
    /// `OpcodeList1`'s bytes, written verbatim.
    pub opcode_list_1: Option<&'a [u8]>,
    /// `OpcodeList2`'s bytes, written verbatim.
    pub opcode_list_2: Option<&'a [u8]>,
    /// `OpcodeList3`'s bytes, written verbatim.
    pub opcode_list_3: Option<&'a [u8]>,
    /// `UniqueCameraModel`. Required (`DEC-071` §3a): printable ASCII, 1 to
    /// 1024 bytes, not only spaces.
    pub unique_camera_model: Option<&'a str>,
    /// The caller-built EXIF block, placed verbatim at [`EXIF_BLOCK_BASE`]
    /// (`DEC-072`), with `ExifIFD` / `GPSInfo` pointing into it. `None`
    /// writes neither.
    pub exif_block: Option<ExifBlock<'a>>,
    /// The XMP packet, written verbatim as `XMLPacket` (tag 700, `BYTE`) and
    /// never parsed. Must not be empty (`DEC-081` §2).
    pub xmp: Option<&'a [u8]>,
    /// `Make`. Each descriptive string (`DEC-071` §3a) is printable ASCII of
    /// at most 1024 bytes; an empty string writes an empty tag (`DEC-081`
    /// §2) and `None` writes none.
    pub make: Option<&'a str>,
    /// `Model`, as [`WriteOptions::make`].
    pub model: Option<&'a str>,
    /// `Software`, as [`WriteOptions::make`].
    pub software: Option<&'a str>,
    /// `DateTime`, as [`WriteOptions::make`] and also exactly
    /// `YYYY:MM:DD HH:MM:SS` (TIFF 6.0). The form is checked, not the
    /// calendar. The writer never stamps a time itself.
    pub date_time: Option<&'a str>,
    /// `Artist`, as [`WriteOptions::make`].
    pub artist: Option<&'a str>,
    /// `Copyright`, as [`WriteOptions::make`]: one string, the photographer
    /// part only.
    pub copyright: Option<&'a str>,
    /// `LocalizedCameraModel`, as [`WriteOptions::make`] (ASCII in v1).
    pub localized_camera_model: Option<&'a str>,
    /// `CameraSerialNumber`, as [`WriteOptions::make`].
    pub camera_serial_number: Option<&'a str>,
    /// `BaselineExposure` (`SRATIONAL`, `DEC-074`), written as given. Any
    /// sign; a zero denominator is refused.
    pub baseline_exposure: Option<Rational>,
    /// `BaselineNoise` (`RATIONAL`), written as given. A zero denominator or
    /// a negative part is refused (`DEC-081` §3).
    pub baseline_noise: Option<Rational>,
    /// `BaselineSharpness` (`RATIONAL`), as [`WriteOptions::baseline_noise`].
    pub baseline_sharpness: Option<Rational>,
    /// `LinearResponseLimit` (`RATIONAL`), as
    /// [`WriteOptions::baseline_noise`].
    pub linear_response_limit: Option<Rational>,
    /// A caller-encoded JPEG preview (`DEC-071` §5, `DEC-082`), stored as a
    /// reduced-resolution `SubIFDs` child of IFD0 and never decoded. `None`
    /// writes no preview, and the file is then byte for byte what it was
    /// before previews existed.
    pub preview: Option<JpegPreview<'a>>,
    /// The colour filter array (`SPEC-102`, `DEC-090`). `None`, the default,
    /// writes a monochrome `LinearRaw` plane, byte for byte as before CFAs
    /// existed. `Some` writes a CFA plane and needs
    /// [`WriteOptions::color_matrix_1`]. The writer accepts the four 2×2
    /// Bayer phases; any other valid pattern is
    /// [`Error::UnsupportedCfaForWriting`].
    pub cfa: Option<CfaPattern<'a>>,
    /// `ColorMatrix1` (`SRATIONAL`), XYZ to camera space, row-major: 3 values
    /// per colour of the CFA, written as given. Required with a CFA and
    /// refused without one. A zero denominator is refused. Empty writes no
    /// tag.
    pub color_matrix_1: &'a [Rational],
    /// `AsShotNeutral` (`RATIONAL`), one value per colour of the CFA, each
    /// numerator and denominator positive, written as given. Refused without
    /// a CFA. Empty writes no tag, which is legal but not recommended.
    pub as_shot_neutral: &'a [Rational],
    /// `BlackLevel` as exact `RATIONAL`s, in place of
    /// [`WriteOptions::black_level`], for a source whose levels are fractions
    /// ([`crate::ifd::Sensor::black_levels_exact`]). The same count rule;
    /// giving both forms is refused. A zero denominator or a negative part is
    /// refused. Works for mono and CFA writes. Empty means not given.
    pub black_level_exact: &'a [Rational],
    /// `ColorMatrix2` (`SRATIONAL`, `SPEC-103`, `DEC-109`), XYZ to camera space
    /// under [`WriteOptions::calibration_illuminant_2`]: 3 values per colour of
    /// the CFA, row-major. Written as given; a zero denominator is refused.
    /// Like every colour tag it is refused without a CFA, and empty writes no
    /// tag.
    pub color_matrix_2: &'a [Rational],
    /// `CameraCalibration1` (`SRATIONAL`): colours × colours values,
    /// row-major, as [`WriteOptions::color_matrix_2`]. A develop applies it
    /// only when the two calibration signatures are equal.
    pub camera_calibration_1: &'a [Rational],
    /// `CameraCalibration2`, as [`WriteOptions::camera_calibration_1`].
    pub camera_calibration_2: &'a [Rational],
    /// `AnalogBalance` (`RATIONAL`), one value per colour of the CFA, each
    /// numerator and denominator positive, written as given. Refused without
    /// a CFA. Empty writes no tag.
    pub analog_balance: &'a [Rational],
    /// `CalibrationIlluminant1` (`SHORT`), the EXIF `LightSource` code of the
    /// light `ColorMatrix1`, `CameraCalibration1` and `ForwardMatrix1` are
    /// for. Any value is written. Refused without a CFA.
    pub calibration_illuminant_1: Option<u16>,
    /// `CalibrationIlluminant2`, as [`WriteOptions::calibration_illuminant_1`]
    /// for the second set.
    pub calibration_illuminant_2: Option<u16>,
    /// `CameraCalibrationSignature` (`ASCII`): printable ASCII of at most 1024
    /// bytes. An empty string writes an empty tag and `None` writes none.
    /// Refused without a CFA.
    pub camera_calibration_signature: Option<&'a str>,
    /// `ProfileCalibrationSignature`, as
    /// [`WriteOptions::camera_calibration_signature`].
    pub profile_calibration_signature: Option<&'a str>,
    /// `ForwardMatrix1` (`SRATIONAL`), white-balanced camera space to XYZ D50:
    /// 3 values per colour of the CFA, row-major, as
    /// [`WriteOptions::color_matrix_2`].
    pub forward_matrix_1: &'a [Rational],
    /// `ForwardMatrix2`, as [`WriteOptions::forward_matrix_1`].
    pub forward_matrix_2: &'a [Rational],
    /// `LinearizationTable` (`SHORT`, `SPEC-104`, `DEC-111`): 2 to 65536
    /// entries, in any order. Entry `s` is the linear value of a stored sample
    /// `s`, and a larger sample takes the last entry. The writer never applies
    /// it: the samples are stored as given, and [`WriteOptions::black_level`]
    /// and [`WriteOptions::white_level`] are then in linearised units.
    ///
    /// **irradiance refuses to develop a file that carries one**
    /// ([`Error::UnsupportedTag`], `DEC-077` §2). Empty writes no tag.
    pub linearization_table: &'a [u16],
    /// `DefaultScale` (`RATIONAL`): the horizontal then the vertical scale
    /// that gives square pixels. Written as given; a zero denominator or a
    /// negative part is refused. `None` writes no tag.
    pub default_scale: Option<[Rational; 2]>,
    /// `BayerGreenSplit` (`LONG`): how far the two green photosites of a Bayer
    /// pattern differ, in arbitrary units; 0 is not at all. Any value is
    /// written. Refused without a CFA.
    pub bayer_green_split: Option<u32>,
    /// `AntiAliasStrength` (`RATIONAL`): the strength of the camera's
    /// anti-alias filter, from 0 (none) to 1. Checked as
    /// [`WriteOptions::default_scale`]; a value above 1 is written.
    pub anti_alias_strength: Option<Rational>,
    /// `ShadowScale` (`RATIONAL`): a scale for a raw converter's shadow
    /// control. Checked as [`WriteOptions::default_scale`].
    pub shadow_scale: Option<Rational>,
    /// `BestQualityScale` (`RATIONAL`): what to multiply
    /// [`WriteOptions::default_scale`] by for the best-quality size. Checked as
    /// [`WriteOptions::default_scale`]; a value below 1 is written.
    pub best_quality_scale: Option<Rational>,
    /// `RawDataUniqueID` (16 `BYTE`s). It identifies the raw image data in the
    /// file. The writer neither computes nor checks it.
    ///
    /// Copy a source's ID only when you write all of the source's raw samples,
    /// unchanged. [`Framing::FullSensor`] keeps them all; the other framings cut
    /// off whatever lies outside the active area. If you changed or cut the
    /// samples, give a new ID or `None`, which writes no tag.
    pub raw_data_unique_id: Option<[u8; 16]>,
    /// `NoiseProfile` (`DOUBLE`): one function for all colour planes, or one
    /// per plane in `CFAPlaneColor` order. A monochrome plane has one plane.
    /// Every value must be finite, every scale above 0 and every offset at
    /// least 0. Written bit for bit. Empty writes no tag.
    pub noise_profile: &'a [NoiseFunction],
    /// `DefaultUserCrop` (`RATIONAL`): top, left, bottom, right, as fractions
    /// of the default crop, with `0 <= top < bottom <= 1` and
    /// `0 <= left < right <= 1`.
    ///
    /// Written only under [`Framing::StandardCrop`]: the other framings write
    /// a different default crop, where the same fractions would name other
    /// pixels. Checked under every framing. `None` writes no tag.
    pub default_user_crop: Option<[Rational; 4]>,
}

/// A colour filter array's description (`SPEC-102`, `DEC-090` item 1), for
/// [`WriteOptions::cfa`]. Colour codes are TIFF/EP's: 0 red, 1 green, 2 blue,
/// 3 cyan, 4 magenta, 5 yellow, 6 white.
///
/// The type can describe any rectangular CFA; what the writer accepts today is
/// narrower (see [`WriteOptions::cfa`]). `CFALayout` is always written as 1,
/// rectangular. `#[non_exhaustive]` (`DEC-052`): start from
/// [`CfaPattern::new`] and assign fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct CfaPattern<'a> {
    /// `CFARepeatPatternDim` as `[rows, cols]`.
    pub repeat_dim: [u16; 2],
    /// `CFAPattern`: rows × cols colour codes, row-major. The first is the
    /// photosite at the active area's origin (`DEC-040`), not the stored
    /// plane's. Written verbatim under every framing.
    pub pattern: &'a [u8],
    /// `CFAPlaneColor`: which colour each plane holds. Default `[0, 1, 2]`.
    pub plane_color: &'a [u8],
}

impl<'a> CfaPattern<'a> {
    /// `pattern`, repeating every `repeat_dim` `[rows, cols]`, over red, green
    /// and blue planes. Nothing is checked here; the writer checks it.
    pub const fn new(repeat_dim: [u16; 2], pattern: &'a [u8]) -> Self {
        CfaPattern {
            repeat_dim,
            pattern,
            plane_color: &[0, 1, 2],
        }
    }
}

/// A caller-encoded JPEG preview (`DEC-071` §5, `DEC-082`). The writer never
/// decodes it: it checks only that `jpeg` starts with the SOI marker
/// (`FF D8`) and that the dimensions are 1 to 65535, and writes `width`,
/// `height` and `color` as given. They must describe the JPEG; no reader the
/// design probed checks them against the stream.
///
/// Named `JpegPreview`, not `Preview`, because [`crate::ifd::Preview`] is the
/// reader's type. `#[non_exhaustive]` (`DEC-052`): start from
/// [`JpegPreview::default`] and assign fields.
#[derive(Debug, Clone, Copy, Default)]
#[non_exhaustive]
pub struct JpegPreview<'a> {
    /// The JPEG file's bytes, from its SOI marker on. Copied verbatim.
    pub jpeg: &'a [u8],
    /// The JPEG's width in pixels, 1 to 65535, as its SOF header says.
    pub width: u32,
    /// The JPEG's height in pixels, 1 to 65535, as its SOF header says.
    pub height: u32,
    /// What the JPEG's components are. Default [`JpegPreviewColor::YCbCr`].
    pub color: JpegPreviewColor,
}

/// The colour of a [`JpegPreview`]'s components, which sets the preview
/// IFD's `PhotometricInterpretation`, `SamplesPerPixel` and `BitsPerSample`
/// (`DEC-082` §3). `#[non_exhaustive]` (`DEC-052`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum JpegPreviewColor {
    /// Three components, YCbCr: `PhotometricInterpretation` 6,
    /// `BitsPerSample` 8, 8, 8.
    #[default]
    YCbCr,
    /// One component: `PhotometricInterpretation` 1 (`BlackIsZero`),
    /// `BitsPerSample` 8.
    Gray,
}

/// A caller-built EXIF block (`DEC-072`, `DEC-081` §1): the source's Exif,
/// GPS and Interop IFDs as one little-endian byte run, built for
/// [`EXIF_BLOCK_BASE`], every offset inside it already absolute.
///
/// The writer copies `bytes` verbatim to file offset [`EXIF_BLOCK_BASE`] and
/// never parses or rebases them; it checks only that each given IFD offset is
/// even and leaves room for the IFD's 2-byte entry count inside the block.
/// `#[non_exhaustive]`: start from [`ExifBlock::default`] and assign fields.
#[derive(Debug, Clone, Copy, Default)]
#[non_exhaustive]
pub struct ExifBlock<'a> {
    /// The block, built for [`EXIF_BLOCK_BASE`], little-endian, every offset
    /// in it already absolute. Copied verbatim; never parsed.
    pub bytes: &'a [u8],
    /// The Exif IFD's offset inside `bytes` (the file offset minus the base).
    /// Written as `ExifIFD` = base + offset.
    pub exif_ifd: Option<u32>,
    /// The GPS IFD's offset inside `bytes`. Written as `GPSInfo` = base +
    /// offset.
    pub gps_ifd: Option<u32>,
}

/// Where the EXIF block starts in every written file (`DEC-072`): right after
/// the 8-byte header. Pinned by a test; changing it is a breaking change that
/// needs a DEC.
pub const EXIF_BLOCK_BASE: u32 = 8;

/// The base the caller must build its EXIF block for. Always
/// [`EXIF_BLOCK_BASE`] today; `DEC-072` asks for a function of the options so
/// that a later layout can say otherwise without a new API.
pub fn exif_block_base(options: &WriteOptions<'_>) -> u32 {
    let _ = options;
    EXIF_BLOCK_BASE
}

impl Default for WriteOptions<'_> {
    fn default() -> Self {
        WriteOptions {
            framing: Framing::default(),
            active_area: None,
            default_crop: None,
            orientation: 1,
            black_level: &[],
            black_level_repeat_dim: None,
            white_level: 65535,
            masked_areas: &[],
            opcode_list_1: None,
            opcode_list_2: None,
            opcode_list_3: None,
            unique_camera_model: None,
            exif_block: None,
            xmp: None,
            make: None,
            model: None,
            software: None,
            date_time: None,
            artist: None,
            copyright: None,
            localized_camera_model: None,
            camera_serial_number: None,
            baseline_exposure: None,
            baseline_noise: None,
            baseline_sharpness: None,
            linear_response_limit: None,
            preview: None,
            cfa: None,
            color_matrix_1: &[],
            as_shot_neutral: &[],
            black_level_exact: &[],
            color_matrix_2: &[],
            camera_calibration_1: &[],
            camera_calibration_2: &[],
            analog_balance: &[],
            calibration_illuminant_1: None,
            calibration_illuminant_2: None,
            camera_calibration_signature: None,
            profile_calibration_signature: None,
            forward_matrix_1: &[],
            forward_matrix_2: &[],
            linearization_table: &[],
            default_scale: None,
            bayer_green_split: None,
            anti_alias_strength: None,
            shadow_scale: None,
            best_quality_scale: None,
            raw_data_unique_id: None,
            noise_profile: &[],
            default_user_crop: None,
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// The entry points
// ─────────────────────────────────────────────────────────────────────────────

/// The length in bytes of the DNG [`write_into`] would write for this input.
///
/// `samples` is the whole stored plane, row-major, `width × height`: exactly
/// what [`crate::plane::unpack_into`] returns. The writer cuts it; the caller
/// never does. `max_pixels` is the caller's budget for `width × height`, as
/// [`crate::plane::validate`] takes it (`DEC-050`).
///
/// Allocates nothing.
///
/// # Errors
///
/// Every error [`write_into`] returns except the `dst` length, in the same
/// order (see the [module documentation](self)).
pub fn written_len(
    samples: &[u16],
    width: u32,
    height: u32,
    options: &WriteOptions<'_>,
    max_pixels: usize,
) -> Result<usize, Error> {
    plan(samples, width, height, options, max_pixels).map(|p| p.total)
}

/// Write the DNG into `dst`, which must be exactly [`written_len`] bytes.
///
/// Writes every byte of `dst` and allocates nothing.
///
/// # Errors
///
/// - [`Error::PlaneTooLarge`] when `width × height` exceeds `max_pixels`.
/// - [`Error::InvalidWriteInput`] for any caller-input problem, its
///   [`WriteInputError`] naming the reason, including a `dst` of the wrong
///   length ([`WriteInputError::OutputBufferWrongLength`], checked last).
/// - [`Error::UnsupportedOpcodeForFraming`] when the framing cuts the margin
///   and `OpcodeList1` holds an opcode whose coordinates the cut would shift,
///   or a `FixBadPixelsConstant` whose Bayer phase it would shift (a CFA whose
///   active area starts at an odd row or column).
/// - [`Error::UnsupportedOpcodeVersion`] when a mandatory opcode declares a
///   version newer than 1.7.1.0.
/// - [`Error::UnsupportedCfaForWriting`] for a valid CFA that is not one of
///   the four 2×2 Bayer phases over red, green and blue.
pub fn write_into(
    samples: &[u16],
    width: u32,
    height: u32,
    options: &WriteOptions<'_>,
    max_pixels: usize,
    dst: &mut [u8],
) -> Result<(), Error> {
    let plan = plan(samples, width, height, options, max_pixels)?;
    if dst.len() != plan.total {
        return Err(invalid(WriteInputError::OutputBufferWrongLength {
            expected: plan.total,
            actual: dst.len(),
        }));
    }
    serialize(&plan, samples, dst)
}

/// [`written_len`] then [`write_into`] into one `Vec` of exactly that length.
///
/// # Errors
///
/// As [`write_into`], except that the buffer is always the right length.
pub fn write_to_vec(
    samples: &[u16],
    width: u32,
    height: u32,
    options: &WriteOptions<'_>,
    max_pixels: usize,
) -> Result<Vec<u8>, Error> {
    let plan = plan(samples, width, height, options, max_pixels)?;
    let mut out = vec![0u8; plan.total];
    serialize(&plan, samples, &mut out)?;
    Ok(out)
}

// ─────────────────────────────────────────────────────────────────────────────
// Constants
// ─────────────────────────────────────────────────────────────────────────────

/// TIFF 6.0 `PlanarConfiguration`.
const TAG_PLANAR_CONFIGURATION: u16 = 284;
/// DNG `UniqueCameraModel`.
const TAG_UNIQUE_CAMERA_MODEL: u16 = 50708;
/// TIFF 6.0 descriptive tags (§8).
const TAG_MAKE: u16 = 271;
const TAG_MODEL: u16 = 272;
const TAG_SOFTWARE: u16 = 305;
const TAG_DATE_TIME: u16 = 306;
const TAG_ARTIST: u16 = 315;
/// XMP Specification Part 3 §1.1.4: the packet in TIFF.
const TAG_XML_PACKET: u16 = 700;
const TAG_COPYRIGHT: u16 = 33432;
/// Exif 2.32 §4.6.3: the IFD0 pointers to the Exif and GPS IFDs.
const TAG_EXIF_IFD: u16 = 34665;
const TAG_GPS_INFO: u16 = 34853;
/// DNG 1.7.1 descriptive and rendering-hint tags.
const TAG_LOCALIZED_CAMERA_MODEL: u16 = 50709;
const TAG_BASELINE_EXPOSURE: u16 = 50730;
const TAG_BASELINE_NOISE: u16 = 50731;
const TAG_BASELINE_SHARPNESS: u16 = 50732;
const TAG_LINEAR_RESPONSE_LIMIT: u16 = 50734;
const TAG_CAMERA_SERIAL_NUMBER: u16 = 50735;
/// DNG 1.7.1 raw-image tags (`DEC-111` item 2).
const TAG_DEFAULT_SCALE: u16 = 50718;
const TAG_BAYER_GREEN_SPLIT: u16 = 50733;
const TAG_ANTI_ALIAS_STRENGTH: u16 = 50738;
const TAG_SHADOW_SCALE: u16 = 50739;
const TAG_BEST_QUALITY_SCALE: u16 = 50780;
const TAG_RAW_DATA_UNIQUE_ID: u16 = 50781;
const TAG_NOISE_PROFILE: u16 = 51041;
const TAG_DEFAULT_USER_CROP: u16 = 51125;

const TYPE_BYTE: u16 = 1;
const TYPE_ASCII: u16 = 2;
const TYPE_SHORT: u16 = 3;
const TYPE_LONG: u16 = 4;
const TYPE_RATIONAL: u16 = 5;
const TYPE_UNDEFINED: u16 = 7;
const TYPE_SRATIONAL: u16 = 10;
const TYPE_DOUBLE: u16 = 12;

/// DNG `LinearRaw`.
const PHOTOMETRIC_LINEAR_RAW: u16 = 34892;
/// TIFF/EP colour filter array.
const PHOTOMETRIC_CFA: u16 = 32803;
/// `CFALayout` rectangular, the only one written (`DEC-090` item 1).
const CFA_LAYOUT_RECTANGULAR: u16 = 1;
/// TIFF/EP's last colour code, white.
const MAX_CFA_COLOR: u8 = 6;

/// The lowest `DNGVersion` written (`DEC-075` §3). It is raised to
/// `DNGBackwardVersion` when that is higher (`DEC-099` §3).
const DNG_VERSION: [u8; 4] = [1, 4, 0, 0];
/// The lowest `DNGBackwardVersion` with any opcode list: opcode lists are a
/// DNG 1.3 feature (`DEC-075` §3). Raised by every mandatory opcode's version
/// (`DEC-099` §2).
const BACKWARD_WITH_OPCODES: [u8; 4] = [1, 3, 0, 0];
/// The `DNGBackwardVersion` with no opcode list (`DEC-075` §3).
const BACKWARD_WITHOUT_OPCODES: [u8; 4] = [1, 1, 0, 0];

/// The JPEG start-of-image marker (ITU T.81 B.2.1), the only preview bytes
/// the writer looks at (`DEC-082` §5).
const JPEG_SOI: [u8; 2] = [0xFF, 0xD8];
/// JPEG's own limit on a dimension (a 16-bit SOF field), and the preview's.
const MAX_PREVIEW_DIMENSION: u32 = 65535;
/// TIFF Technical Note 2 JPEG compression, for the preview.
const COMPRESSION_JPEG: u16 = 7;
/// TIFF 6.0 `PhotometricInterpretation` for a preview.
const PHOTOMETRIC_BLACK_IS_ZERO: u16 = 1;
const PHOTOMETRIC_YCBCR: u16 = 6;

/// The longest ASCII field the writer accepts, in bytes before the NUL.
const MAX_ASCII_LEN: usize = 1024;

/// The entries a `LinearizationTable` may have: dng_validate refuses one, and a
/// 16-bit sample cannot reach past the 65536th (`DEC-111` item 3).
const LINEARIZATION_TABLE_LEN: core::ops::RangeInclusive<usize> = 2..=65536;

/// `OpcodeList1` opcodes that name no coordinates, so a cut cannot move them
/// (`DEC-075` §5): `FixBadPixelsConstant`. Widening it needs a DEC.
const LIST_1_POSITION_INDEPENDENT: [u32; 1] = [4];

/// `DateTime`'s form, TIFF 6.0: `YYYY:MM:DD HH:MM:SS`. `D` is an ASCII digit;
/// every other byte must match exactly.
const DATE_TIME_FORM: &[u8; 19] = b"DDDD:DD:DD DD:DD:DD";

// ─────────────────────────────────────────────────────────────────────────────
// Field values
// ─────────────────────────────────────────────────────────────────────────────

/// One IFD entry's value, borrowed from the caller where it is a slice. Its
/// bytes are produced at serialisation, so planning allocates nothing.
#[derive(Debug, Clone, Copy)]
enum Value<'a> {
    Short(u16),
    Shorts2([u16; 2]),
    /// The YCbCr preview's `BitsPerSample` (`DEC-082` §3).
    Shorts3([u16; 3]),
    Shorts(&'a [u16]),
    Long(u32),
    Longs2([u32; 2]),
    Longs4([u32; 4]),
    Longs(&'a [u32]),
    /// Each rectangle as four LONGs: top, left, bottom, right.
    Rects(&'a [ActiveArea]),
    Bytes4([u8; 4]),
    Bytes16([u8; 16]),
    /// Written with a terminating NUL, which the count includes.
    Ascii(&'a [u8]),
    /// `BYTE`s, verbatim (`XMLPacket`).
    Bytes(&'a [u8]),
    Undefined(&'a [u8]),
    /// One `RATIONAL`: numerator, denominator.
    Rational(u32, u32),
    /// One `SRATIONAL`: numerator, denominator.
    SRational(i32, i32),
    /// `RATIONAL`s, every part checked non-negative by [`plan`].
    Rationals(&'a [Rational]),
    /// As [`Value::Rationals`], for the options that hold their values.
    Rationals2([Rational; 2]),
    Rationals4([Rational; 4]),
    /// `SRATIONAL`s.
    SRationals(&'a [Rational]),
    /// Each function as two `DOUBLE`s: scale, offset.
    Noise(&'a [NoiseFunction]),
    /// The strip's offset, a LONG known only after layout.
    StripOffset,
    /// The preview IFD's offset (IFD0's `SubIFDs`), a LONG known only after
    /// layout.
    PreviewIfdOffset,
    /// The JPEG's offset (the preview IFD's `StripOffsets`), a LONG known
    /// only after layout.
    PreviewStripOffset,
}

impl Value<'_> {
    fn field_type(&self) -> u16 {
        match self {
            Value::Short(_) | Value::Shorts2(_) | Value::Shorts3(_) | Value::Shorts(_) => {
                TYPE_SHORT
            }
            Value::Long(_)
            | Value::Longs2(_)
            | Value::Longs4(_)
            | Value::Longs(_)
            | Value::Rects(_)
            | Value::StripOffset
            | Value::PreviewIfdOffset
            | Value::PreviewStripOffset => TYPE_LONG,
            Value::Bytes4(_) | Value::Bytes16(_) | Value::Bytes(_) => TYPE_BYTE,
            Value::Ascii(_) => TYPE_ASCII,
            Value::Undefined(_) => TYPE_UNDEFINED,
            Value::Rational(..)
            | Value::Rationals(_)
            | Value::Rationals2(_)
            | Value::Rationals4(_) => TYPE_RATIONAL,
            Value::SRational(..) | Value::SRationals(_) => TYPE_SRATIONAL,
            Value::Noise(_) => TYPE_DOUBLE,
        }
    }

    /// The TIFF count: values of the field's type.
    fn count(&self) -> Option<u64> {
        let len = |n: usize| u64::try_from(n).ok();
        match self {
            Value::Short(_)
            | Value::Long(_)
            | Value::StripOffset
            | Value::PreviewIfdOffset
            | Value::PreviewStripOffset
            | Value::Rational(..)
            | Value::SRational(..) => Some(1),
            Value::Shorts2(_) | Value::Longs2(_) | Value::Rationals2(_) => Some(2),
            Value::Shorts3(_) => Some(3),
            Value::Longs4(_) | Value::Bytes4(_) | Value::Rationals4(_) => Some(4),
            Value::Bytes16(_) => Some(16),
            Value::Shorts(v) => len(v.len()),
            Value::Longs(v) => len(v.len()),
            Value::Rationals(v) | Value::SRationals(v) => len(v.len()),
            Value::Rects(v) => len(v.len())?.checked_mul(4),
            Value::Noise(v) => len(v.len())?.checked_mul(2),
            Value::Ascii(v) => len(v.len())?.checked_add(1),
            Value::Undefined(v) | Value::Bytes(v) => len(v.len()),
        }
    }

    /// The value's size in bytes.
    fn byte_len(&self) -> Option<u64> {
        let unit: u64 = match self.field_type() {
            TYPE_SHORT => 2,
            TYPE_LONG => 4,
            TYPE_RATIONAL | TYPE_SRATIONAL | TYPE_DOUBLE => 8,
            _ => 1,
        };
        self.count()?.checked_mul(unit)
    }
}

#[derive(Debug, Clone, Copy)]
struct Entry<'a> {
    tag: u16,
    value: Value<'a>,
}

/// One slot per tag the writer can emit, in ascending tag order, so the IFD
/// is a fixed-size array (no allocation) and sorted by construction.
const SLOTS: usize = 66;

/// The preview IFD's entries (`DEC-082` §3), all always written.
const PREVIEW_SLOTS: usize = 11;

/// The offsets [`emit`] fills in for the values known only after layout.
#[derive(Debug, Clone, Copy)]
struct Resolved {
    /// The raw strip's offset (IFD0's `StripOffsets`).
    strip: u32,
    /// The preview IFD's offset (IFD0's `SubIFDs`); 0 without a preview.
    preview_ifd: u32,
    /// The JPEG's offset (the preview IFD's `StripOffsets`); 0 without one.
    jpeg: u32,
}

/// The preview's part of the [`Plan`] (`DEC-082`).
#[derive(Debug)]
struct PreviewPlan<'a> {
    entries: [Option<Entry<'a>>; PREVIEW_SLOTS],
    value_offsets: [u32; PREVIEW_SLOTS],
    entry_count: u16,
    /// The JPEG's bytes, copied verbatim to [`Resolved::jpeg`].
    jpeg: &'a [u8],
}

/// Everything [`serialize`] needs, decided and checked by [`plan`].
#[derive(Debug)]
struct Plan<'a> {
    entries: [Option<Entry<'a>>; SLOTS],
    /// The offset of each slot's out-of-line value; 0 for an inline one.
    value_offsets: [u32; SLOTS],
    entry_count: u16,
    /// The header's IFD0 offset: after the header and the EXIF block, even.
    ifd0_offset: u32,
    /// The EXIF block, copied verbatim to [`EXIF_BLOCK_BASE`]; empty without
    /// one.
    exif_block: &'a [u8],
    /// The preview IFD and its JPEG; `None` without a preview.
    preview: Option<PreviewPlan<'a>>,
    /// The offsets known only after layout.
    resolved: Resolved,
    /// The stored-plane rectangle written, as rows `top..bottom` and columns
    /// `left..right`.
    cut: ActiveArea,
    /// The stored plane's width, for walking `samples` by row.
    plane_width: u32,
    /// The file's total length.
    total: usize,
}

fn invalid(reason: WriteInputError) -> Error {
    Error::InvalidWriteInput(reason)
}

fn too_large() -> Error {
    invalid(WriteInputError::OutputTooLarge)
}

// ─────────────────────────────────────────────────────────────────────────────
// Planning: every check, then the layout
// ─────────────────────────────────────────────────────────────────────────────

fn plan<'a>(
    samples: &[u16],
    width: u32,
    height: u32,
    options: &WriteOptions<'a>,
    max_pixels: usize,
) -> Result<Plan<'a>, Error> {
    // 1. The pixel budget, first (DEC-050). Two u32s always fit a u64.
    let pixels = u64::from(width).saturating_mul(u64::from(height));
    let budget = u64::try_from(max_pixels).unwrap_or(u64::MAX);
    if pixels > budget {
        return Err(Error::PlaneTooLarge {
            pixels,
            limit: max_pixels,
        });
    }

    // 2. The sample count.
    if width == 0 || height == 0 {
        return Err(invalid(WriteInputError::EmptyPlane));
    }
    if u64::try_from(samples.len()).ok() != Some(pixels) {
        return Err(invalid(WriteInputError::SampleCountMismatch {
            expected: pixels,
            actual: samples.len(),
        }));
    }

    // 3. The geometry.
    let framing = options.framing;
    let active = match options.active_area {
        Some(a) => {
            if a.top >= a.bottom || a.left >= a.right || a.bottom > height || a.right > width {
                return Err(invalid(WriteInputError::ActiveAreaInvalid));
            }
            a
        }
        None => ActiveArea {
            top: 0,
            left: 0,
            bottom: height,
            right: width,
        },
    };
    // Non-empty and inside the plane, so both differences are positive.
    let active_width = active
        .right
        .checked_sub(active.left)
        .ok_or_else(too_large)?;
    let active_height = active
        .bottom
        .checked_sub(active.top)
        .ok_or_else(too_large)?;

    if let Some((origin, size)) = options.default_crop {
        let fits = |o: u32, s: u32, limit: u32| o.checked_add(s).is_some_and(|end| end <= limit);
        if size.width == 0
            || size.height == 0
            || !fits(origin.x, size.width, active_width)
            || !fits(origin.y, size.height, active_height)
        {
            return Err(invalid(WriteInputError::DefaultCropInvalid));
        }
    }

    if !options.masked_areas.is_empty() && framing != Framing::FullSensor {
        return Err(invalid(WriteInputError::MaskedAreasNeedFullSensor));
    }
    for (index, m) in options.masked_areas.iter().enumerate() {
        let empty = m.top >= m.bottom || m.left >= m.right;
        let outside = m.bottom > height || m.right > width;
        let overlaps = m.top < active.bottom
            && active.top < m.bottom
            && m.left < active.right
            && active.left < m.right;
        if empty || outside || overlaps {
            return Err(invalid(WriteInputError::MaskedAreaInvalid { index }));
        }
    }

    // 4. The levels.
    let expected_blacks = match options.black_level_repeat_dim {
        Some([rows, cols]) => {
            if rows == 0 || cols == 0 {
                return Err(invalid(WriteInputError::BlackLevelRepeatDimInvalid));
            }
            // Two u16s: the product always fits a u32.
            u32::from(rows)
                .checked_mul(u32::from(cols))
                .ok_or_else(too_large)?
        }
        None => 1,
    };
    // One BlackLevel tag, in one of two forms (DEC-090 item 5).
    let exact_blacks = options.black_level_exact;
    if !options.black_level.is_empty() && !exact_blacks.is_empty() {
        return Err(invalid(WriteInputError::BlackLevelBothForms));
    }
    let blacks = options.black_level.len().max(exact_blacks.len());
    let blacks_ok = u32::try_from(blacks).ok() == Some(expected_blacks)
        || (blacks == 0 && options.black_level_repeat_dim.is_none());
    if !blacks_ok {
        return Err(invalid(WriteInputError::BlackLevelCount {
            expected: expected_blacks,
            actual: blacks,
        }));
    }

    check_unsigned("BlackLevel", exact_blacks)?;

    // 4a, 4b. The CFA, then the colour tags (DEC-090 item 5, DEC-109 item 2).
    match options.cfa {
        Some(cfa) => {
            check_cfa(&cfa)?;
            check_color_tags(&cfa, options)?;
        }
        None => check_no_color_tags(options)?,
    }

    // 5. The orientation.
    if !(1..=8).contains(&options.orientation) {
        return Err(invalid(WriteInputError::OrientationInvalid {
            value: options.orientation,
        }));
    }

    // 6. The strings.
    let model = options.unique_camera_model.unwrap_or("").as_bytes();
    if model.iter().all(|&b| b == b' ') {
        // Also true for an empty string.
        return Err(invalid(WriteInputError::MissingUniqueCameraModel));
    }
    if !is_ascii_field(model) {
        return Err(invalid(WriteInputError::InvalidAscii {
            field: "UniqueCameraModel",
        }));
    }

    // 6a. The descriptive strings, in tag order (DEC-071 §3a, DEC-081 §4).
    let descriptive = [
        ("Make", options.make),
        ("Model", options.model),
        ("Software", options.software),
        ("DateTime", options.date_time),
        ("Artist", options.artist),
        ("Copyright", options.copyright),
        ("LocalizedCameraModel", options.localized_camera_model),
        ("CameraSerialNumber", options.camera_serial_number),
    ];
    for (field, value) in descriptive {
        let Some(text) = value else { continue };
        let bytes = text.as_bytes();
        if !is_ascii_field(bytes) {
            return Err(invalid(WriteInputError::InvalidAscii { field }));
        }
        if field == "DateTime" && !date_time_form(bytes) {
            return Err(invalid(WriteInputError::DateTimeInvalid));
        }
    }

    // 6b. The raw-image tags, in tag order (DEC-074, DEC-081 §3, DEC-111).
    // BayerGreenSplit has no check here: without a CFA step 4b refused it.
    let table = options.linearization_table;
    if !table.is_empty() && !LINEARIZATION_TABLE_LEN.contains(&table.len()) {
        return Err(invalid(WriteInputError::LinearizationTableLength {
            actual: table.len(),
        }));
    }
    if let Some(scale) = &options.default_scale {
        check_unsigned("DefaultScale", scale)?;
    }
    let baseline_exposure = match options.baseline_exposure {
        Some(r) if r.den == 0 => {
            return Err(invalid(WriteInputError::RationalInvalid {
                field: "BaselineExposure",
            }))
        }
        Some(r) => Some(Value::SRational(r.num, r.den)),
        None => None,
    };
    let baseline_noise = unsigned_hint("BaselineNoise", options.baseline_noise)?;
    let baseline_sharpness = unsigned_hint("BaselineSharpness", options.baseline_sharpness)?;
    let linear_response_limit =
        unsigned_hint("LinearResponseLimit", options.linear_response_limit)?;
    let anti_alias_strength = unsigned_hint("AntiAliasStrength", options.anti_alias_strength)?;
    let shadow_scale = unsigned_hint("ShadowScale", options.shadow_scale)?;
    let best_quality_scale = unsigned_hint("BestQualityScale", options.best_quality_scale)?;
    let planes = options.cfa.map_or(1, |c| c.plane_color.len());
    check_noise_profile(options.noise_profile, planes)?;
    if let Some(user_crop) = &options.default_user_crop {
        check_user_crop(user_crop)?;
    }

    // 6c. The EXIF block (DEC-072, DEC-081 §5). Only the offsets are looked
    // at; no byte of the block is read.
    if let Some(block) = options.exif_block {
        if block.exif_ifd.is_none() && block.gps_ifd.is_none() {
            return Err(invalid(WriteInputError::ExifBlockWithoutIfd));
        }
        let given = [("Exif", block.exif_ifd), ("GPS", block.gps_ifd)];
        for (ifd, offset) in given {
            let Some(offset) = offset else { continue };
            let inside = usize::try_from(offset)
                .ok()
                .and_then(|o| o.checked_add(2))
                .is_some_and(|end| end <= block.bytes.len());
            if offset % 2 != 0 || !inside {
                return Err(invalid(WriteInputError::ExifIfdOffsetInvalid {
                    ifd,
                    offset,
                }));
            }
        }
    }

    // 6d. The XMP packet (DEC-081 §2): never parsed, but never empty.
    if options.xmp.is_some_and(<[u8]>::is_empty) {
        return Err(invalid(WriteInputError::EmptyXmp));
    }

    // 6e. The preview (DEC-082 §5): the SOI marker, then the dimensions. No
    // byte past the first two is read.
    if let Some(preview) = options.preview {
        if !preview.jpeg.starts_with(&JPEG_SOI) {
            return Err(invalid(WriteInputError::PreviewNotJpeg));
        }
        let fits = |n: u32| (1..=MAX_PREVIEW_DIMENSION).contains(&n);
        if !fits(preview.width) || !fits(preview.height) {
            return Err(invalid(WriteInputError::PreviewDimensionsInvalid));
        }
    }

    // 7. The opcode lists (DEC-075 §5). None may be empty (SPEC-094, the
    // DEC-081 follow-up): a count-0 tag is malformed and has no count header
    // to walk. Checked under every framing, lists 1, 2, 3 in order, before
    // the walk.
    for (list, bytes) in [
        (1, options.opcode_list_1),
        (2, options.opcode_list_2),
        (3, options.opcode_list_3),
    ] {
        if bytes.is_some_and(<[u8]>::is_empty) {
            return Err(invalid(WriteInputError::EmptyOpcodeList { list }));
        }
    }
    // Every list's headers are walked under every framing (DEC-099 §1, §5):
    // all three to completion first, so a malformed list is reported before
    // anything an earlier list holds; then a mandatory opcode newer than
    // irradiance knows; then, under a cut, list 1's allow-list (DEC-075 §5),
    // since only list 1 works on stored-plane coordinates.
    //
    // On a CFA plane whose active area starts at an odd row or column, no
    // list-1 opcode survives a cut: FixBadPixelsConstant's BayerPhase counts
    // from the stored plane's origin, which the cut moves (DEC-090 item 4).
    let cut_shifts_phase = options.cfa.is_some() && (active.top % 2 != 0 || active.left % 2 != 0);
    let list_1_allowed = if cut_shifts_phase {
        &[][..]
    } else {
        &LIST_1_POSITION_INDEPENDENT[..]
    };
    let mut walks = [ListWalk::default(); 3];
    for (walk, (list, bytes, allowed)) in walks.iter_mut().zip([
        (1, options.opcode_list_1, list_1_allowed),
        (2, options.opcode_list_2, &[][..]),
        (3, options.opcode_list_3, &[][..]),
    ]) {
        if let Some(bytes) = bytes {
            *walk = walk_list(bytes, list, allowed)?;
        }
    }
    if let Some((id, version)) = walks.iter().find_map(|w| w.first_too_new) {
        return Err(Error::UnsupportedOpcodeVersion { id, version });
    }
    if framing != Framing::FullSensor {
        if let Some(opcode_id) = walks[0].first_unlisted {
            return Err(Error::UnsupportedOpcodeForFraming {
                list: 1,
                opcode_id,
                framing,
            });
        }
    }

    // What is written, per the framing table.
    let (cut, written_active, written_masked) = match framing {
        Framing::FullSensor => (
            ActiveArea {
                top: 0,
                left: 0,
                bottom: height,
                right: width,
            },
            options.active_area,
            options.masked_areas,
        ),
        Framing::FullActiveArea | Framing::StandardCrop => (active, None, &[][..]),
    };
    let (crop_origin, crop_size) = match (framing, options.default_crop) {
        (Framing::StandardCrop, Some((origin, size))) => {
            ([origin.x, origin.y], [size.width, size.height])
        }
        _ => ([0, 0], [active_width, active_height]),
    };
    // Fractions of the default crop, so only beside the caller's (DEC-111
    // item 5).
    let user_crop = match framing {
        Framing::StandardCrop => options.default_user_crop,
        Framing::FullSensor | Framing::FullActiveArea => None,
    };
    let out_width = cut.right.checked_sub(cut.left).ok_or_else(too_large)?;
    let out_height = cut.bottom.checked_sub(cut.top).ok_or_else(too_large)?;

    // 8. The output size: the strip and every offset fit TIFF's u32.
    let strip_bytes = u64::from(out_width)
        .checked_mul(u64::from(out_height))
        .and_then(|n| n.checked_mul(2))
        .ok_or_else(too_large)?;
    let strip_byte_count = u32::try_from(strip_bytes).map_err(|_| too_large())?;

    let any_opcodes = options.opcode_list_1.is_some()
        || options.opcode_list_2.is_some()
        || options.opcode_list_3.is_some();
    // DEC-099 §2, §3: the backward version covers every mandatory opcode,
    // above DEC-075's floors, and DNGVersion is never below it. Versions
    // compare as big-endian u32s, so all four tiers count.
    let floor = if any_opcodes {
        BACKWARD_WITH_OPCODES
    } else {
        BACKWARD_WITHOUT_OPCODES
    };
    let backward = walks
        .iter()
        .map(|w| w.mandatory_max)
        .fold(u32::from_be_bytes(floor), u32::max);
    let dng_version = u32::from_be_bytes(DNG_VERSION).max(backward).to_be_bytes();
    let backward = backward.to_be_bytes();

    // The EXIF block sits at the base, then one pad byte when its length is
    // odd, then IFD0 (DEC-072). Its pointers are the base plus the caller's
    // in-block offsets.
    let exif_block = options.exif_block.map_or(&[][..], |b| b.bytes);
    let block_len = u64::try_from(exif_block.len()).map_err(|_| too_large())?;
    let ifd0_offset = u64::from(EXIF_BLOCK_BASE)
        .checked_add(align2(block_len)?)
        .ok_or_else(too_large)?;
    let pointer = |offset: Option<u32>| -> Result<Option<Value<'a>>, Error> {
        offset
            .map(|o| {
                EXIF_BLOCK_BASE
                    .checked_add(o)
                    .map(Value::Long)
                    .ok_or_else(too_large)
            })
            .transpose()
    };
    let exif_pointer = pointer(options.exif_block.and_then(|b| b.exif_ifd))?;
    let gps_pointer = pointer(options.exif_block.and_then(|b| b.gps_ifd))?;
    let ascii = |text: Option<&'a str>| text.map(|t| Value::Ascii(t.as_bytes()));

    let e = |tag: u16, value: Value<'a>| Some(Entry { tag, value });
    // Optional tags: the slot is filled only when the option is `Some`.
    let o = |tag: u16, value: Option<Value<'a>>| value.map(|value| Entry { tag, value });
    // Slice tags: an empty slice writes no tag.
    let some = |values: &'a [Rational]| (!values.is_empty()).then_some(values);
    let noise = options.noise_profile;
    let photometric = match options.cfa {
        Some(_) => PHOTOMETRIC_CFA,
        None => PHOTOMETRIC_LINEAR_RAW,
    };
    let black_level = match some(options.black_level_exact) {
        Some(exact) => Some(Value::Rationals(exact)),
        None => (!options.black_level.is_empty()).then_some(Value::Longs(options.black_level)),
    };
    // Ascending tag order: the IFD's order is this array's order.
    let entries: [Option<Entry<'a>>; SLOTS] = [
        e(TAG_NEW_SUBFILE_TYPE, Value::Long(0)),
        e(TAG_IMAGE_WIDTH, Value::Long(out_width)),
        e(TAG_IMAGE_LENGTH, Value::Long(out_height)),
        e(TAG_BITS_PER_SAMPLE, Value::Short(16)),
        e(TAG_COMPRESSION, Value::Short(1)),
        e(TAG_PHOTOMETRIC, Value::Short(photometric)),
        o(TAG_MAKE, ascii(options.make)),
        o(TAG_MODEL, ascii(options.model)),
        e(TAG_STRIP_OFFSETS, Value::StripOffset),
        e(TAG_ORIENTATION, Value::Short(options.orientation)),
        e(TAG_SAMPLES_PER_PIXEL, Value::Short(1)),
        e(TAG_ROWS_PER_STRIP, Value::Long(out_height)),
        e(TAG_STRIP_BYTE_COUNTS, Value::Long(strip_byte_count)),
        e(TAG_PLANAR_CONFIGURATION, Value::Short(1)),
        o(TAG_SOFTWARE, ascii(options.software)),
        o(TAG_DATE_TIME, ascii(options.date_time)),
        o(TAG_ARTIST, ascii(options.artist)),
        options
            .preview
            .and_then(|_| e(TAG_SUB_IFDS, Value::PreviewIfdOffset)),
        o(TAG_XML_PACKET, options.xmp.map(Value::Bytes)),
        o(
            TAG_CFA_REPEAT_PATTERN_DIM,
            options.cfa.map(|c| Value::Shorts2(c.repeat_dim)),
        ),
        o(
            TAG_CFA_PATTERN,
            options.cfa.map(|c| Value::Bytes(c.pattern)),
        ),
        o(TAG_COPYRIGHT, ascii(options.copyright)),
        o(TAG_EXIF_IFD, exif_pointer),
        o(TAG_GPS_INFO, gps_pointer),
        e(TAG_DNG_VERSION, Value::Bytes4(dng_version)),
        e(TAG_DNG_BACKWARD_VERSION, Value::Bytes4(backward)),
        e(TAG_UNIQUE_CAMERA_MODEL, Value::Ascii(model_bytes(options))),
        o(
            TAG_LOCALIZED_CAMERA_MODEL,
            ascii(options.localized_camera_model),
        ),
        o(
            TAG_CFA_PLANE_COLOR,
            options.cfa.map(|c| Value::Bytes(c.plane_color)),
        ),
        o(
            TAG_CFA_LAYOUT,
            options.cfa.map(|_| Value::Short(CFA_LAYOUT_RECTANGULAR)),
        ),
        o(
            TAG_LINEARIZATION_TABLE,
            (!table.is_empty()).then_some(Value::Shorts(table)),
        ),
        options
            .black_level_repeat_dim
            .and_then(|d| e(TAG_BLACK_LEVEL_REPEAT_DIM, Value::Shorts2(d))),
        o(TAG_BLACK_LEVEL, black_level),
        e(TAG_WHITE_LEVEL, Value::Long(options.white_level)),
        o(
            TAG_DEFAULT_SCALE,
            options.default_scale.map(Value::Rationals2),
        ),
        e(TAG_DEFAULT_CROP_ORIGIN, Value::Longs2(crop_origin)),
        e(TAG_DEFAULT_CROP_SIZE, Value::Longs2(crop_size)),
        o(
            TAG_COLOR_MATRIX_1,
            some(options.color_matrix_1).map(Value::SRationals),
        ),
        o(
            TAG_COLOR_MATRIX_2,
            some(options.color_matrix_2).map(Value::SRationals),
        ),
        o(
            TAG_CAMERA_CALIBRATION_1,
            some(options.camera_calibration_1).map(Value::SRationals),
        ),
        o(
            TAG_CAMERA_CALIBRATION_2,
            some(options.camera_calibration_2).map(Value::SRationals),
        ),
        o(
            TAG_ANALOG_BALANCE,
            some(options.analog_balance).map(Value::Rationals),
        ),
        o(
            TAG_AS_SHOT_NEUTRAL,
            some(options.as_shot_neutral).map(Value::Rationals),
        ),
        o(TAG_BASELINE_EXPOSURE, baseline_exposure),
        o(TAG_BASELINE_NOISE, baseline_noise),
        o(TAG_BASELINE_SHARPNESS, baseline_sharpness),
        o(
            TAG_BAYER_GREEN_SPLIT,
            options.bayer_green_split.map(Value::Long),
        ),
        o(TAG_LINEAR_RESPONSE_LIMIT, linear_response_limit),
        o(
            TAG_CAMERA_SERIAL_NUMBER,
            ascii(options.camera_serial_number),
        ),
        o(TAG_ANTI_ALIAS_STRENGTH, anti_alias_strength),
        o(TAG_SHADOW_SCALE, shadow_scale),
        o(
            TAG_CALIBRATION_ILLUMINANT_1,
            options.calibration_illuminant_1.map(Value::Short),
        ),
        o(
            TAG_CALIBRATION_ILLUMINANT_2,
            options.calibration_illuminant_2.map(Value::Short),
        ),
        o(TAG_BEST_QUALITY_SCALE, best_quality_scale),
        o(
            TAG_RAW_DATA_UNIQUE_ID,
            options.raw_data_unique_id.map(Value::Bytes16),
        ),
        written_active.and_then(|a| {
            e(
                TAG_ACTIVE_AREA,
                Value::Longs4([a.top, a.left, a.bottom, a.right]),
            )
        }),
        (!written_masked.is_empty())
            .then_some(())
            .and_then(|()| e(TAG_MASKED_AREAS, Value::Rects(written_masked))),
        o(
            TAG_CAMERA_CALIBRATION_SIGNATURE,
            ascii(options.camera_calibration_signature),
        ),
        o(
            TAG_PROFILE_CALIBRATION_SIGNATURE,
            ascii(options.profile_calibration_signature),
        ),
        o(
            TAG_FORWARD_MATRIX_1,
            some(options.forward_matrix_1).map(Value::SRationals),
        ),
        o(
            TAG_FORWARD_MATRIX_2,
            some(options.forward_matrix_2).map(Value::SRationals),
        ),
        options
            .opcode_list_1
            .and_then(|b| e(TAG_OPCODE_LIST_1, Value::Undefined(b))),
        options
            .opcode_list_2
            .and_then(|b| e(TAG_OPCODE_LIST_2, Value::Undefined(b))),
        options
            .opcode_list_3
            .and_then(|b| e(TAG_OPCODE_LIST_3, Value::Undefined(b))),
        o(
            TAG_NOISE_PROFILE,
            (!noise.is_empty()).then_some(Value::Noise(noise)),
        ),
        o(TAG_DEFAULT_USER_CROP, user_crop.map(Value::Rationals4)),
    ];

    // The layout (DEC-075 §1, DEC-072, DEC-082 §2): header, the EXIF block
    // and its pad, IFD0, out-of-line values in tag order, the preview IFD and
    // its values, the JPEG, then the strip, each IFD, value and the strip at
    // an even offset.
    let (entry_count, value_offsets, mut pos) = place_ifd(&entries, ifd0_offset)?;
    let mut preview_ifd_offset = 0;
    let mut jpeg_offset = 0;
    let preview = match options.preview {
        None => None,
        Some(p) => {
            let at = align2(pos)?;
            preview_ifd_offset = u32::try_from(at).map_err(|_| too_large())?;
            let entries = preview_entries(&p)?;
            let (count, offsets, end) = place_ifd(&entries, at)?;
            let at = align2(end)?;
            jpeg_offset = u32::try_from(at).map_err(|_| too_large())?;
            let jpeg_len = u64::try_from(p.jpeg.len()).map_err(|_| too_large())?;
            pos = at.checked_add(jpeg_len).ok_or_else(too_large)?;
            Some(PreviewPlan {
                entries,
                value_offsets: offsets,
                entry_count: u16::try_from(count).map_err(|_| too_large())?,
                jpeg: p.jpeg,
            })
        }
    };
    pos = align2(pos)?;
    let strip_offset = u32::try_from(pos).map_err(|_| too_large())?;
    pos = pos.checked_add(strip_bytes).ok_or_else(too_large)?;
    if pos > u64::from(u32::MAX) {
        return Err(too_large());
    }
    let total = usize::try_from(pos).map_err(|_| too_large())?;

    Ok(Plan {
        entries,
        value_offsets,
        entry_count: u16::try_from(entry_count).map_err(|_| too_large())?,
        ifd0_offset: u32::try_from(ifd0_offset).map_err(|_| too_large())?,
        exif_block,
        preview,
        resolved: Resolved {
            strip: strip_offset,
            preview_ifd: preview_ifd_offset,
            jpeg: jpeg_offset,
        },
        cut,
        plane_width: width,
        total,
    })
}

/// Step 4a (`DEC-090` items 3 and 5): the CFA description is well-formed DNG,
/// and then one the writer writes.
fn check_cfa(cfa: &CfaPattern<'_>) -> Result<(), Error> {
    let [rows, cols] = cfa.repeat_dim;
    if rows == 0 || cols == 0 {
        return Err(invalid(WriteInputError::CfaRepeatDimInvalid));
    }
    // Two u16s: the product always fits a u32.
    let expected = u32::from(rows)
        .checked_mul(u32::from(cols))
        .ok_or_else(too_large)?;
    if u32::try_from(cfa.pattern.len()).ok() != Some(expected) {
        return Err(invalid(WriteInputError::CfaPatternCount {
            expected,
            actual: cfa.pattern.len(),
        }));
    }
    // Seven codes exist, so an over-long list fails within its first eight.
    let bad_code = |(i, &code): (usize, &u8)| {
        code > MAX_CFA_COLOR || cfa.plane_color.iter().take(i).any(|&seen| seen == code)
    };
    if cfa.plane_color.is_empty() || cfa.plane_color.iter().enumerate().any(bad_code) {
        return Err(invalid(WriteInputError::CfaPlaneColorInvalid));
    }
    if let Some(index) = cfa
        .pattern
        .iter()
        .position(|code| !cfa.plane_color.contains(code))
    {
        return Err(invalid(WriteInputError::CfaPatternColorInvalid { index }));
    }
    // The develop's acceptance rule, restated rather than called: a change
    // there must not silently change what is written (SPEC-102 §3).
    let bayer = matches!(
        cfa.pattern,
        [0, 1, 1, 2] | [2, 1, 1, 0] | [1, 0, 2, 1] | [1, 2, 0, 1]
    );
    if cfa.repeat_dim != [2, 2] || cfa.plane_color != [0, 1, 2] || !bayer {
        return Err(Error::UnsupportedCfaForWriting {
            repeat_dim: cfa.repeat_dim,
            colors: cfa.plane_color.len(),
        });
    }
    Ok(())
}

/// Step 4b without a CFA (`DEC-090` item 5, `DEC-109` item 2, `DEC-111` item 3):
/// the first colour tag given, in tag order, is refused. A `BayerGreenSplit`, an
/// illuminant or a signature is given when it is `Some`, whatever its value.
fn check_no_color_tags(options: &WriteOptions<'_>) -> Result<(), Error> {
    let given = [
        ("ColorMatrix1", !options.color_matrix_1.is_empty()),
        ("ColorMatrix2", !options.color_matrix_2.is_empty()),
        (
            "CameraCalibration1",
            !options.camera_calibration_1.is_empty(),
        ),
        (
            "CameraCalibration2",
            !options.camera_calibration_2.is_empty(),
        ),
        ("AnalogBalance", !options.analog_balance.is_empty()),
        ("AsShotNeutral", !options.as_shot_neutral.is_empty()),
        ("BayerGreenSplit", options.bayer_green_split.is_some()),
        (
            "CalibrationIlluminant1",
            options.calibration_illuminant_1.is_some(),
        ),
        (
            "CalibrationIlluminant2",
            options.calibration_illuminant_2.is_some(),
        ),
        (
            "CameraCalibrationSignature",
            options.camera_calibration_signature.is_some(),
        ),
        (
            "ProfileCalibrationSignature",
            options.profile_calibration_signature.is_some(),
        ),
        ("ForwardMatrix1", !options.forward_matrix_1.is_empty()),
        ("ForwardMatrix2", !options.forward_matrix_2.is_empty()),
    ];
    match given.into_iter().find(|&(_, given)| given) {
        Some((field, _)) => Err(invalid(WriteInputError::ColorTagWithoutCfa { field })),
        None => Ok(()),
    }
}

/// Step 4b with a CFA (`DEC-090` item 5, `DEC-109` item 2): every colour tag in
/// tag order, its count before its values. These are the reader's shape rules
/// (`DEC-078` §7) or stricter, so no written tag reads back as malformed.
///
/// The illuminants have no check: any `u16` is a well-formed `SHORT`. What the
/// tags mean together is never checked (`DEC-109` item 3).
fn check_color_tags(cfa: &CfaPattern<'_>, options: &WriteOptions<'_>) -> Result<(), Error> {
    let colors = cfa.plane_color.len();
    let by_xyz = colors.checked_mul(3).ok_or_else(too_large)?;
    let by_colors = colors.checked_mul(colors).ok_or_else(too_large)?;

    if options.color_matrix_1.is_empty() {
        return Err(invalid(WriteInputError::MissingColorMatrix));
    }
    check_matrix("ColorMatrix1", options.color_matrix_1, by_xyz)?;
    check_matrix("ColorMatrix2", options.color_matrix_2, by_xyz)?;
    check_matrix(
        "CameraCalibration1",
        options.camera_calibration_1,
        by_colors,
    )?;
    check_matrix(
        "CameraCalibration2",
        options.camera_calibration_2,
        by_colors,
    )?;
    check_positive("AnalogBalance", options.analog_balance, colors)?;
    check_positive("AsShotNeutral", options.as_shot_neutral, colors)?;
    for (field, signature) in [
        (
            "CameraCalibrationSignature",
            options.camera_calibration_signature,
        ),
        (
            "ProfileCalibrationSignature",
            options.profile_calibration_signature,
        ),
    ] {
        if signature.is_some_and(|text| !is_ascii_field(text.as_bytes())) {
            return Err(invalid(WriteInputError::InvalidAscii { field }));
        }
    }
    check_matrix("ForwardMatrix1", options.forward_matrix_1, by_xyz)?;
    check_matrix("ForwardMatrix2", options.forward_matrix_2, by_xyz)
}

/// An `SRATIONAL` colour tag: when given, `expected` values of any sign, none
/// with a zero denominator.
fn check_matrix(field: &'static str, values: &[Rational], expected: usize) -> Result<(), Error> {
    check_color_tag(field, values, expected, |r| r.den != 0)
}

/// A `RATIONAL` colour tag: when given, `expected` values, both parts of each
/// positive.
fn check_positive(field: &'static str, values: &[Rational], expected: usize) -> Result<(), Error> {
    check_color_tag(field, values, expected, |r| r.num > 0 && r.den > 0)
}

/// A colour tag's count, then its values. Empty is "not given" and passes.
fn check_color_tag(
    field: &'static str,
    values: &[Rational],
    expected: usize,
    valid: fn(&Rational) -> bool,
) -> Result<(), Error> {
    if values.is_empty() {
        return Ok(());
    }
    if values.len() != expected {
        return Err(invalid(WriteInputError::ColorTagCount {
            field,
            expected,
            actual: values.len(),
        }));
    }
    if !values.iter().all(valid) {
        return Err(invalid(WriteInputError::RationalInvalid { field }));
    }
    Ok(())
}

/// Values for a `RATIONAL` tag: no zero denominator and no negative part
/// (`DEC-081` §3).
fn check_unsigned(field: &'static str, values: &[Rational]) -> Result<(), Error> {
    if values.iter().any(|r| r.num < 0 || r.den <= 0) {
        return Err(invalid(WriteInputError::RationalInvalid { field }));
    }
    Ok(())
}

/// `NoiseProfile` (`DEC-111` item 3): one function or one per colour plane,
/// then each function's values. Empty is "not given" and passes.
fn check_noise_profile(functions: &[NoiseFunction], planes: usize) -> Result<(), Error> {
    let actual = functions.len();
    if actual == 0 {
        return Ok(());
    }
    if actual != 1 && actual != planes {
        return Err(invalid(WriteInputError::NoiseProfileCount {
            planes,
            actual,
        }));
    }
    // Every comparison with a NaN is false, and -0.0 >= 0.0 is true.
    let valid = |n: &NoiseFunction| {
        n.scale.is_finite() && n.scale > 0.0 && n.offset.is_finite() && n.offset >= 0.0
    };
    match functions.iter().position(|n| !valid(n)) {
        Some(index) => Err(invalid(WriteInputError::NoiseProfileInvalid { index })),
        None => Ok(()),
    }
}

/// `DefaultUserCrop` (`DEC-111` item 3): its values, then 0 <= low < high <= 1
/// in each axis.
fn check_user_crop(crop: &[Rational; 4]) -> Result<(), Error> {
    check_unsigned("DefaultUserCrop", crop)?;
    let [top, left, bottom, right] = crop;
    if !is_span(top, bottom) || !is_span(left, right) {
        return Err(invalid(WriteInputError::DefaultUserCropInvalid));
    }
    Ok(())
}

/// Whether `low < high <= 1`, exactly, for two rationals [`check_unsigned`]
/// passed.
fn is_span(low: &Rational, high: &Rational) -> bool {
    // Each part is below 2^31, so neither product can overflow a u64.
    let product = |a: i32, b: i32| u64::from(a.unsigned_abs()).checked_mul(b.unsigned_abs().into());
    let below = match (product(low.num, high.den), product(high.num, low.den)) {
        (Some(low), Some(high)) => low < high,
        _ => false,
    };
    below && high.num <= high.den
}

/// Whether `bytes` may be written as an `ASCII` tag: printable ASCII of at most
/// [`MAX_ASCII_LEN`] bytes. Empty passes (`DEC-081` §2).
fn is_ascii_field(bytes: &[u8]) -> bool {
    bytes.len() <= MAX_ASCII_LEN && bytes.iter().all(|b| (0x20..=0x7E).contains(b))
}

/// `UniqueCameraModel`'s bytes, already validated by [`plan`].
fn model_bytes<'a>(options: &WriteOptions<'a>) -> &'a [u8] {
    options.unique_camera_model.unwrap_or("").as_bytes()
}

/// Lay out one IFD at `ifd_offset` (even): its entries, then its
/// out-of-line values in slot order, each at an even offset. Returns the
/// entry count, each slot's value offset (0 for an inline value) and the
/// offset just past the last value.
fn place_ifd<const N: usize>(
    entries: &[Option<Entry<'_>>; N],
    ifd_offset: u64,
) -> Result<(usize, [u32; N], u64), Error> {
    let entry_count = entries.iter().flatten().count();
    let ifd_len = u64::try_from(entry_count)
        .ok()
        .and_then(|n| n.checked_mul(12))
        .and_then(|n| n.checked_add(6)) // 2-byte count + 4-byte next-IFD offset
        .ok_or_else(too_large)?;
    let mut pos = ifd_offset.checked_add(ifd_len).ok_or_else(too_large)?;
    let mut value_offsets = [0u32; N];
    for (slot, offset) in entries.iter().zip(value_offsets.iter_mut()) {
        let Some(entry) = slot else { continue };
        // The count must fit TIFF's u32 too.
        let count = entry.value.count().ok_or_else(too_large)?;
        u32::try_from(count).map_err(|_| too_large())?;
        let len = entry.value.byte_len().ok_or_else(too_large)?;
        if len > 4 {
            pos = align2(pos)?;
            *offset = u32::try_from(pos).map_err(|_| too_large())?;
            pos = pos.checked_add(len).ok_or_else(too_large)?;
        }
    }
    Ok((entry_count, value_offsets, pos))
}

/// The preview IFD's entries, in ascending tag order (`DEC-082` §3). The
/// dimensions were checked by [`plan`]; a JPEG longer than TIFF's 32 bits is
/// [`WriteInputError::OutputTooLarge`].
fn preview_entries<'a>(
    preview: &JpegPreview<'a>,
) -> Result<[Option<Entry<'a>>; PREVIEW_SLOTS], Error> {
    let (bits, photometric, samples) = match preview.color {
        JpegPreviewColor::YCbCr => (Value::Shorts3([8, 8, 8]), PHOTOMETRIC_YCBCR, 3),
        JpegPreviewColor::Gray => (Value::Short(8), PHOTOMETRIC_BLACK_IS_ZERO, 1),
    };
    let byte_count = u32::try_from(preview.jpeg.len()).map_err(|_| too_large())?;
    let e = |tag: u16, value: Value<'a>| Some(Entry { tag, value });
    Ok([
        e(TAG_NEW_SUBFILE_TYPE, Value::Long(1)),
        e(TAG_IMAGE_WIDTH, Value::Long(preview.width)),
        e(TAG_IMAGE_LENGTH, Value::Long(preview.height)),
        e(TAG_BITS_PER_SAMPLE, bits),
        e(TAG_COMPRESSION, Value::Short(COMPRESSION_JPEG)),
        e(TAG_PHOTOMETRIC, Value::Short(photometric)),
        e(TAG_STRIP_OFFSETS, Value::PreviewStripOffset),
        e(TAG_SAMPLES_PER_PIXEL, Value::Short(samples)),
        e(TAG_ROWS_PER_STRIP, Value::Long(preview.height)),
        e(TAG_STRIP_BYTE_COUNTS, Value::Long(byte_count)),
        e(TAG_PLANAR_CONFIGURATION, Value::Short(1)),
    ])
}

/// Whether `bytes` has `DateTime`'s form (`DATE_TIME_FORM`): the form, not
/// the calendar (`DEC-081` §6).
fn date_time_form(bytes: &[u8]) -> bool {
    bytes.len() == DATE_TIME_FORM.len()
        && bytes.iter().zip(DATE_TIME_FORM).all(|(&b, &f)| {
            if f == b'D' {
                b.is_ascii_digit()
            } else {
                b == f
            }
        })
}

/// An optional single `RATIONAL`: a zero denominator or a negative part is
/// refused (`DEC-074`, `DEC-081` §3, `DEC-111` item 3).
fn unsigned_hint<'a>(
    field: &'static str,
    hint: Option<Rational>,
) -> Result<Option<Value<'a>>, Error> {
    let Some(r) = hint else { return Ok(None) };
    let refuse = || invalid(WriteInputError::RationalInvalid { field });
    if r.den == 0 {
        return Err(refuse());
    }
    let num = u32::try_from(r.num).map_err(|_| refuse())?;
    let den = u32::try_from(r.den).map_err(|_| refuse())?;
    Ok(Some(Value::Rational(num, den)))
}

/// `n` rounded up to an even offset (TIFF 6.0 §2: values begin on a word
/// boundary).
fn align2(n: u64) -> Result<u64, Error> {
    n.checked_add(n % 2).ok_or_else(too_large)
}

/// What one walk of an opcode list's headers found. Fixed-size, so the walk
/// allocates nothing (`DEC-075` §9).
#[derive(Debug, Clone, Copy, Default)]
struct ListWalk {
    /// The first opcode ID outside the walk's allow-list.
    first_unlisted: Option<u32>,
    /// The highest version any mandatory opcode declares, 0 with none.
    mandatory_max: u32,
    /// The first mandatory opcode declaring a version newer than
    /// irradiance knows, as `(id, version)`.
    first_too_new: Option<(u32, u32)>,
}

/// Walk one opcode list's headers (DNG 1.7.1 ch. 7: big-endian whatever the
/// file's byte order; a 4-byte count, then per opcode its id, version, flags
/// and parameter byte count, 4 bytes each, and that many parameter bytes).
/// Reads nothing else. `list` is the list's number, for the error; `allowed`
/// is the allow-list `first_unlisted` is judged against.
///
/// An opcode is mandatory when flags bit 0 (`FLAG_OPTIONAL`) is clear; bit 1
/// does not make it optional. The whole list is walked before anything is
/// reported, so a list that is malformed is always reported as malformed
/// (`DEC-099` §5).
fn walk_list(list: &[u8], number: u8, allowed: &[u32]) -> Result<ListWalk, Error> {
    let malformed = || invalid(WriteInputError::MalformedOpcodeList { list: number });
    let be_u32 = |at: usize| -> Result<u32, Error> {
        let end = at.checked_add(4).ok_or_else(malformed)?;
        let bytes = list.get(at..end).ok_or_else(malformed)?;
        let mut word = [0u8; 4];
        copy(&mut word, bytes);
        Ok(u32::from_be_bytes(word))
    };
    let at = |pos: usize, offset: usize| pos.checked_add(offset).ok_or_else(malformed);
    let count = be_u32(0)?;
    let mut pos: usize = 4;
    let mut walk = ListWalk::default();
    // Each opcode takes at least 16 bytes, so a hostile count ends the loop at
    // the list's end, not after `count` iterations.
    for _ in 0..count {
        let id = be_u32(pos)?;
        let version = be_u32(at(pos, 4)?)?;
        let flags = be_u32(at(pos, 8)?)?;
        let size = usize::try_from(be_u32(at(pos, 12)?)?).map_err(|_| malformed())?;
        pos = pos
            .checked_add(16)
            .and_then(|p| p.checked_add(size))
            .ok_or_else(malformed)?;
        if pos > list.len() {
            return Err(malformed());
        }
        if walk.first_unlisted.is_none() && !allowed.contains(&id) {
            walk.first_unlisted = Some(id);
        }
        if flags & FLAG_OPTIONAL == 0 {
            walk.mandatory_max = walk.mandatory_max.max(version);
            if walk.first_too_new.is_none() && version > MAX_SUPPORTED_OPCODE_VERSION {
                walk.first_too_new = Some((id, version));
            }
        }
    }
    if pos != list.len() {
        return Err(malformed());
    }
    Ok(walk)
}

// ─────────────────────────────────────────────────────────────────────────────
// Serialisation
// ─────────────────────────────────────────────────────────────────────────────

/// Write the planned file into `dst`, which is exactly `plan.total` bytes.
/// Every byte is written: the header, IFD0 and values region is zeroed first
/// (its pads stay 0), and the strip runs to the end.
fn serialize(plan: &Plan<'_>, samples: &[u16], dst: &mut [u8]) -> Result<(), Error> {
    let strip_at = usize::try_from(plan.resolved.strip).map_err(|_| too_large())?;
    let (head, strip) = dst.split_at_mut_checked(strip_at).ok_or_else(too_large)?;
    head.fill(0);

    put(head, 0, b"II")?;
    put(head, 2, &42u16.to_le_bytes())?;
    put(head, 4, &plan.ifd0_offset.to_le_bytes())?;
    // The EXIF block, verbatim (DEC-072); its pad byte, if any, stays 0.
    let base = usize::try_from(EXIF_BLOCK_BASE).map_err(|_| too_large())?;
    put(head, base, plan.exif_block)?;

    write_ifd(
        head,
        plan.ifd0_offset,
        plan.entry_count,
        &plan.entries,
        &plan.value_offsets,
        plan.resolved,
    )?;
    // The preview IFD and its JPEG (DEC-082 §2), both in the zeroed head, so
    // a pad byte after an odd-length JPEG stays 0.
    if let Some(preview) = &plan.preview {
        write_ifd(
            head,
            plan.resolved.preview_ifd,
            preview.entry_count,
            &preview.entries,
            &preview.value_offsets,
            plan.resolved,
        )?;
        let at = usize::try_from(plan.resolved.jpeg).map_err(|_| too_large())?;
        put(head, at, preview.jpeg)?;
    }

    write_strip(plan, samples, strip)
}

/// Write one IFD at `ifd_offset`, as [`place_ifd`] laid it out: the entry
/// count, the entries, a 0 next-IFD offset, and each out-of-line value.
fn write_ifd<const N: usize>(
    head: &mut [u8],
    ifd_offset: u32,
    entry_count: u16,
    entries: &[Option<Entry<'_>>; N],
    value_offsets: &[u32; N],
    resolved: Resolved,
) -> Result<(), Error> {
    let mut at = usize::try_from(ifd_offset).map_err(|_| too_large())?;
    at = put(head, at, &entry_count.to_le_bytes())?;
    for (slot, &offset) in entries.iter().zip(value_offsets) {
        let Some(entry) = slot else { continue };
        let value = entry.value;
        let count = value
            .count()
            .and_then(|c| u32::try_from(c).ok())
            .ok_or_else(too_large)?;
        at = put(head, at, &entry.tag.to_le_bytes())?;
        at = put(head, at, &value.field_type().to_le_bytes())?;
        at = put(head, at, &count.to_le_bytes())?;
        let len = value
            .byte_len()
            .and_then(|n| usize::try_from(n).ok())
            .ok_or_else(too_large)?;
        if len > 4 {
            at = put(head, at, &offset.to_le_bytes())?;
            let start = usize::try_from(offset).map_err(|_| too_large())?;
            let end = start.checked_add(len).ok_or_else(too_large)?;
            let out = head.get_mut(start..end).ok_or_else(too_large)?;
            emit(value, out, resolved);
        } else {
            // TIFF 6.0 §2: an inline value is left-justified in the 4-byte
            // field, whatever its type. In little-endian a lone SHORT thus
            // sits in the low half; the rest of the word stays 0.
            let mut word = [0u8; 4];
            let out = word.get_mut(..len).ok_or_else(too_large)?;
            emit(value, out, resolved);
            at = put(head, at, &word)?;
        }
    }
    put(head, at, &0u32.to_le_bytes())?; // no next IFD
    Ok(())
}

/// Copy `bytes` into `dst` at `at`; returns the offset after them.
fn put(dst: &mut [u8], at: usize, bytes: &[u8]) -> Result<usize, Error> {
    let end = at.checked_add(bytes.len()).ok_or_else(too_large)?;
    let out = dst.get_mut(at..end).ok_or_else(too_large)?;
    copy(out, bytes);
    Ok(end)
}

/// `dst[i] = src[i]` over the shorter of the two. Never panics on a length
/// mismatch (unlike `copy_from_slice`); every caller passes equal lengths.
fn copy(dst: &mut [u8], src: &[u8]) {
    for (d, s) in dst.iter_mut().zip(src) {
        *d = *s;
    }
}

/// Write `value`'s little-endian bytes into `out`, which is exactly its
/// `byte_len`.
fn emit(value: Value<'_>, out: &mut [u8], resolved: Resolved) {
    match value {
        Value::Short(v) => copy(out, &v.to_le_bytes()),
        Value::Shorts2(v) => {
            for (o, x) in out.as_chunks_mut::<2>().0.iter_mut().zip(v) {
                *o = x.to_le_bytes();
            }
        }
        Value::Shorts3(v) => {
            for (o, x) in out.as_chunks_mut::<2>().0.iter_mut().zip(v) {
                *o = x.to_le_bytes();
            }
        }
        Value::Shorts(v) => {
            for (o, x) in out.as_chunks_mut::<2>().0.iter_mut().zip(v) {
                *o = x.to_le_bytes();
            }
        }
        Value::Long(v) => copy(out, &v.to_le_bytes()),
        Value::StripOffset => copy(out, &resolved.strip.to_le_bytes()),
        Value::PreviewIfdOffset => copy(out, &resolved.preview_ifd.to_le_bytes()),
        Value::PreviewStripOffset => copy(out, &resolved.jpeg.to_le_bytes()),
        Value::Longs2(v) => longs(out, &v),
        Value::Longs4(v) => longs(out, &v),
        Value::Longs(v) => longs(out, v),
        Value::Rects(v) => {
            for (o, r) in out.as_chunks_mut::<16>().0.iter_mut().zip(v) {
                longs(o, &[r.top, r.left, r.bottom, r.right]);
            }
        }
        Value::Bytes4(v) => copy(out, &v),
        Value::Bytes16(v) => copy(out, &v),
        Value::Rational(num, den) => longs(out, &[num, den]),
        Value::SRational(num, den) => {
            let [n, d] = out.as_chunks_mut::<4>().0 else {
                return;
            };
            *n = num.to_le_bytes();
            *d = den.to_le_bytes();
        }
        // A non-negative i32 has the same bytes as that value's u32, so the
        // checked RATIONALs need no conversion.
        Value::Rationals(v) | Value::SRationals(v) => rationals(out, v),
        Value::Rationals2(v) => rationals(out, &v),
        Value::Rationals4(v) => rationals(out, &v),
        Value::Noise(v) => {
            for (o, n) in out.as_chunks_mut::<16>().0.iter_mut().zip(v) {
                let [scale, offset] = o.as_chunks_mut::<8>().0 else {
                    return;
                };
                *scale = n.scale.to_le_bytes();
                *offset = n.offset.to_le_bytes();
            }
        }
        Value::Ascii(v) => {
            // The NUL terminator is the byte after the text: `out` is
            // `v.len() + 1` long and the caller zeroed it, but write it anyway
            // so the inline path (an unzeroed word) is right too.
            copy(out, v);
            if let Some(last) = out.last_mut() {
                *last = 0;
            }
        }
        Value::Undefined(v) | Value::Bytes(v) => copy(out, v),
    }
}

fn longs(out: &mut [u8], v: &[u32]) {
    for (o, x) in out.as_chunks_mut::<4>().0.iter_mut().zip(v) {
        *o = x.to_le_bytes();
    }
}

/// Each rational's numerator, then its denominator.
fn rationals(out: &mut [u8], v: &[Rational]) {
    for (o, r) in out.as_chunks_mut::<8>().0.iter_mut().zip(v) {
        let [n, d] = o.as_chunks_mut::<4>().0 else {
            return;
        };
        *n = r.num.to_le_bytes();
        *d = r.den.to_le_bytes();
    }
}

/// The strip: the cut's rows, each from its `left` to its `right`, as
/// little-endian `u16`.
fn write_strip(plan: &Plan<'_>, samples: &[u16], strip: &mut [u8]) -> Result<(), Error> {
    let plane_width = usize::try_from(plan.plane_width).map_err(|_| too_large())?;
    let top = usize::try_from(plan.cut.top).map_err(|_| too_large())?;
    let left = usize::try_from(plan.cut.left).map_err(|_| too_large())?;
    let right = usize::try_from(plan.cut.right).map_err(|_| too_large())?;
    let rows = plan
        .cut
        .bottom
        .checked_sub(plan.cut.top)
        .and_then(|n| usize::try_from(n).ok())
        .ok_or_else(too_large)?;
    let row_bytes = right
        .checked_sub(left)
        .and_then(|n| n.checked_mul(2))
        .ok_or_else(too_large)?;
    if plane_width == 0
        || row_bytes == 0
        || strip.len() != row_bytes.checked_mul(rows).ok_or_else(too_large)?
    {
        return Err(too_large());
    }
    let source_rows = samples.chunks_exact(plane_width).skip(top).take(rows);
    for (out_row, source_row) in strip.chunks_exact_mut(row_bytes).zip(source_rows) {
        let source = source_row.get(left..right).ok_or_else(too_large)?;
        for (o, s) in out_row.as_chunks_mut::<2>().0.iter_mut().zip(source) {
            *o = s.to_le_bytes();
        }
    }
    Ok(())
}
