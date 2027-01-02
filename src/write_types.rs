//! The two types the DNG writer's [`crate::Error`] variants carry
//! (`SPEC-061`, `DEC-075` §7, `DEC-080`).
//!
//! They live here, compiled in every build, and not in `src/dng/write.rs`
//! (behind the `write` feature), because [`crate::Error`]'s shape must not
//! depend on features: `Error::InvalidWriteInput` and
//! `Error::UnsupportedOpcodeForFraming` exist in every build. With the `write`
//! feature on they are named `dng::write::Framing` and
//! `dng::write::WriteInputError` (re-exported there); without it no
//! function can return those two variants, so the types are present but have
//! no public path. `DEC-080` records the choice.

use core::fmt;

/// How much of the stored plane the writer puts in the file, and how it frames
/// it (`DEC-073`, `SPEC-061` §3).
///
/// Distinct from [`crate::develop::Framing`]: that one picks which rectangle a
/// develop outputs, this one picks which samples a written DNG stores. The
/// writer never rotates or crops inside the active area; it cuts samples only
/// at the `ActiveArea` edge and expresses every other framing as tags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum Framing {
    /// The whole stored plane, margin included. `ActiveArea` is written when
    /// the caller gave one, `MaskedAreas` when the list is non-empty, every
    /// opcode list verbatim, and the default crop is the whole active area.
    FullSensor,
    /// Only the active area's samples, with the default crop set to the whole
    /// of them. `ActiveArea` and `MaskedAreas` are not written.
    ///
    /// When the source stores pixels outside its active area, a colour
    /// develop of the source reads them for the pixels near that area's edge,
    /// and this framing has cut them off. So there the written file can
    /// develop differently from its source: in the outermost 3 rows and
    /// columns from the demosaic alone, and a little further in when an opcode
    /// list repairs bad pixels or warps the image (`DEC-109` item 6).
    FullActiveArea,
    /// Only the active area's samples, with the caller's default crop (or the
    /// whole active area when none is given) as tags. The default.
    ///
    /// The samples are cut as for [`Framing::FullActiveArea`], so a crop at or
    /// close to the active area's edge has the same exception.
    #[default]
    StandardCrop,
}

impl fmt::Display for Framing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Framing::FullSensor => "full sensor",
            Framing::FullActiveArea => "full active area",
            Framing::StandardCrop => "standard crop",
        })
    }
}

/// Why the writer refused the caller's input, carried by
/// [`crate::Error::InvalidWriteInput`] (`SPEC-061` §5, `DEC-075` §7).
///
/// Every reason is about the arguments of one call, so the error is classified
/// [`crate::ErrorKind::CallerError`]. `#[non_exhaustive]` (`DEC-052`): a later
/// writer spec adds reasons without a breaking change.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum WriteInputError {
    /// The plane's width or height is 0.
    EmptyPlane,
    /// `samples.len()` is not `width × height`.
    SampleCountMismatch {
        /// `width × height`.
        expected: u64,
        /// `samples.len()`.
        actual: usize,
    },
    /// The active area is empty, inverted, or reaches past the plane.
    ActiveAreaInvalid,
    /// The default crop is empty, or its origin plus size reaches past the
    /// active area.
    DefaultCropInvalid,
    /// A masked area is empty, reaches past the plane, or intersects the
    /// active area.
    MaskedAreaInvalid {
        /// The rectangle's position in the caller's list.
        index: usize,
    },
    /// Masked areas were given for a framing that drops the margin they
    /// describe (`DEC-075` §6). Only [`Framing::FullSensor`] writes them.
    MaskedAreasNeedFullSensor,
    /// `Orientation` is not one of TIFF's eight values (1 to 8).
    OrientationInvalid {
        /// The caller's value.
        value: u16,
    },
    /// The number of `BlackLevel` values does not match the repeat
    /// dimensions (rows × cols, or 1 without a repeat dimension; none at all is
    /// allowed only without one).
    BlackLevelCount {
        /// rows × cols, or 1.
        expected: u32,
        /// The number of values given.
        actual: usize,
    },
    /// `BlackLevelRepeatDim` has a zero dimension.
    BlackLevelRepeatDimInvalid,
    /// `UniqueCameraModel` is missing, empty, or only spaces (`DEC-071` §3a).
    MissingUniqueCameraModel,
    /// An ASCII field holds a byte outside printable ASCII (0x20 to 0x7E), or
    /// is longer than 1024 bytes.
    InvalidAscii {
        /// The DNG tag name of the field.
        field: &'static str,
    },
    /// `DateTime` is not in TIFF 6.0's `YYYY:MM:DD HH:MM:SS` form: 19 bytes,
    /// ASCII digits at the digit places, `:` and one space where shown
    /// (`DEC-071` §3a, `DEC-081` §6). The form is checked, not the calendar.
    DateTimeInvalid,
    /// A rendering hint (`DEC-074`) has a zero denominator, or one of the
    /// three unsigned `RATIONAL` hints has a negative numerator or denominator
    /// (`DEC-081` §3). `BaselineExposure` (`SRATIONAL`) takes any sign.
    ///
    /// Also (`DEC-090` item 5) an exact `BlackLevel` with a zero denominator
    /// or a negative part. Also (`DEC-109` item 2) a value with a zero
    /// denominator in `ColorMatrix1`, `ColorMatrix2`, `CameraCalibration1`,
    /// `CameraCalibration2`, `ForwardMatrix1` or `ForwardMatrix2`, or an
    /// `AnalogBalance` or `AsShotNeutral` value whose two parts are not both
    /// positive. Also (`DEC-111` item 3) a zero denominator or a negative part
    /// in `DefaultScale`, `AntiAliasStrength`, `ShadowScale`,
    /// `BestQualityScale` or `DefaultUserCrop`.
    RationalInvalid {
        /// The DNG tag name of the field.
        field: &'static str,
    },
    /// An EXIF block was given with neither an Exif nor a GPS IFD offset
    /// (`DEC-072`, amended): there would be nothing to point at it.
    ExifBlockWithoutIfd,
    /// An IFD offset inside the EXIF block is odd, or leaves no room for the
    /// IFD's 2-byte entry count inside the block (`DEC-072`, `DEC-081` §5).
    ExifIfdOffsetInvalid {
        /// `"Exif"` or `"GPS"`.
        ifd: &'static str,
        /// The caller's offset, relative to the block's start.
        offset: u32,
    },
    /// The XMP packet is empty: a count-0 `XMLPacket` is malformed
    /// (`DEC-081` §2). Leave the option `None` to write no packet.
    EmptyXmp,
    /// The preview's bytes are empty or do not start with the JPEG SOI marker
    /// `FF D8` (`DEC-082` §5). Only those two bytes are looked at.
    PreviewNotJpeg,
    /// The preview's width or height is 0 or above 65535, JPEG's own limit
    /// (`DEC-082` §5).
    PreviewDimensionsInvalid,
    /// An opcode list was given with no bytes. A count-0 tag is malformed, and
    /// there is no count header to walk (`DEC-081` follow-up). Leave the option
    /// `None` to write no list.
    EmptyOpcodeList {
        /// 1, 2 or 3.
        list: u8,
    },
    /// An opcode list's headers cannot be walked: the declared count and the
    /// per-opcode parameter sizes do not add up to exactly the list's length.
    /// Every list is walked, under every framing (`DEC-099` §1).
    MalformedOpcodeList {
        /// 1, 2 or 3.
        list: u8,
    },
    /// An offset or the file's total length would not fit TIFF's 32 bits.
    OutputTooLarge,
    /// `dst` is not exactly the length the size query returned.
    OutputBufferWrongLength {
        /// The required length, in bytes.
        expected: usize,
        /// `dst.len()`.
        actual: usize,
    },
    // SPEC-102's reasons follow the 0.3.2 ones: inserting them above would
    // renumber published variants, which cargo-semver-checks reports as breaking.
    /// Both `black_level` and `black_level_exact` were given: the file has one
    /// `BlackLevel` tag (`DEC-090` item 5).
    BlackLevelBothForms,
    /// `CFARepeatPatternDim` has a zero dimension (`DEC-090` item 5).
    CfaRepeatDimInvalid,
    /// The number of `CFAPattern` values is not rows × cols of the repeat
    /// dimensions.
    CfaPatternCount {
        /// rows × cols.
        expected: u32,
        /// The number of values given.
        actual: usize,
    },
    /// `CFAPlaneColor` is empty, repeats a colour, or holds a code above 6
    /// (TIFF/EP's last, white).
    CfaPlaneColorInvalid,
    /// A `CFAPattern` value names a colour that `CFAPlaneColor` does not list.
    CfaPatternColorInvalid {
        /// The first such value's position in the pattern.
        index: usize,
    },
    /// A CFA was given without `ColorMatrix1`, which DNG requires with it.
    MissingColorMatrix,
    /// A colour tag's number of values does not match the CFA's colours.
    ColorTagCount {
        /// The DNG tag name of the field.
        field: &'static str,
        /// 3 × colours for `ColorMatrix1`, `ColorMatrix2`, `ForwardMatrix1`
        /// and `ForwardMatrix2`; colours × colours for `CameraCalibration1`
        /// and `CameraCalibration2`; colours for `AnalogBalance` and
        /// `AsShotNeutral`.
        expected: usize,
        /// The number of values given.
        actual: usize,
    },
    /// A colour tag was given without a CFA: a monochrome plane has none. That
    /// is any of `ColorMatrix1`, `ColorMatrix2`, `CameraCalibration1`,
    /// `CameraCalibration2`, `AnalogBalance`, `AsShotNeutral`,
    /// `BayerGreenSplit`, `CalibrationIlluminant1`, `CalibrationIlluminant2`,
    /// `CameraCalibrationSignature`, `ProfileCalibrationSignature`,
    /// `ForwardMatrix1` and `ForwardMatrix2`; the first given is named.
    ColorTagWithoutCfa {
        /// The DNG tag name of the field.
        field: &'static str,
    },
    // SPEC-104's reasons, last for the same reason as SPEC-102's.
    /// `LinearizationTable` was given with fewer than 2 entries or more than
    /// 65536, the number a 16-bit sample can index (`DEC-111` item 3).
    LinearizationTableLength {
        /// The number of entries given.
        actual: usize,
    },
    /// `NoiseProfile` has neither one function nor one per colour plane
    /// (`DEC-111` item 3).
    NoiseProfileCount {
        /// The colour planes: the CFA's plane colours, or 1 without a CFA.
        planes: usize,
        /// The number of functions given.
        actual: usize,
    },
    /// A `NoiseProfile` function holds a value that is not finite, a scale that
    /// is not above 0, or an offset below 0 (`DEC-111` item 3).
    NoiseProfileInvalid {
        /// The first such function's position in the caller's list.
        index: usize,
    },
    /// `DefaultUserCrop` is empty or inverted in an axis, or reaches past 1
    /// (`DEC-111` item 3). Compared exactly, as fractions.
    DefaultUserCropInvalid,
}

impl fmt::Display for WriteInputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WriteInputError::EmptyPlane => f.write_str("the plane's width or height is 0"),
            WriteInputError::SampleCountMismatch { expected, actual } => write!(
                f,
                "the plane holds {actual} sample(s), width x height is {expected}"
            ),
            WriteInputError::ActiveAreaInvalid => {
                f.write_str("the active area is empty, inverted, or outside the plane")
            }
            WriteInputError::DefaultCropInvalid => {
                f.write_str("the default crop is empty or reaches outside the active area")
            }
            WriteInputError::MaskedAreaInvalid { index } => write!(
                f,
                "masked area {index} is empty, outside the plane, or overlaps the active area"
            ),
            WriteInputError::MaskedAreasNeedFullSensor => f.write_str(
                "masked areas can only be written at full-sensor framing, which keeps the margin",
            ),
            WriteInputError::OrientationInvalid { value } => {
                write!(f, "orientation {value} is not between 1 and 8")
            }
            WriteInputError::BlackLevelCount { expected, actual } => write!(
                f,
                "{actual} BlackLevel value(s) given, the repeat dimensions need {expected}"
            ),
            WriteInputError::BlackLevelRepeatDimInvalid => {
                f.write_str("BlackLevelRepeatDim has a zero dimension")
            }
            WriteInputError::BlackLevelBothForms => {
                f.write_str("BlackLevel was given both as integers and as exact rationals")
            }
            WriteInputError::CfaRepeatDimInvalid => {
                f.write_str("CFARepeatPatternDim has a zero dimension")
            }
            WriteInputError::CfaPatternCount { expected, actual } => write!(
                f,
                "{actual} CFAPattern value(s) given, the repeat dimensions need {expected}"
            ),
            WriteInputError::CfaPlaneColorInvalid => {
                f.write_str("CFAPlaneColor is empty, repeats a colour, or holds a code above 6")
            }
            WriteInputError::CfaPatternColorInvalid { index } => write!(
                f,
                "CFAPattern value {index} is a colour CFAPlaneColor does not list"
            ),
            WriteInputError::MissingColorMatrix => {
                f.write_str("ColorMatrix1 is required with a colour filter array")
            }
            WriteInputError::ColorTagCount {
                field,
                expected,
                actual,
            } => write!(
                f,
                "{actual} {field} value(s) given, the CFA's colours need {expected}"
            ),
            WriteInputError::ColorTagWithoutCfa { field } => {
                write!(f, "{field} was given without a colour filter array")
            }
            WriteInputError::LinearizationTableLength { actual } => write!(
                f,
                "LinearizationTable holds {actual} entries, it must hold 2 to 65536"
            ),
            WriteInputError::NoiseProfileCount { planes, actual } => write!(
                f,
                "{actual} NoiseProfile function(s) given, {planes} colour plane(s) need one in all or one each"
            ),
            WriteInputError::NoiseProfileInvalid { index } => write!(
                f,
                "NoiseProfile function {index} needs a finite scale above 0 and a finite offset of at least 0"
            ),
            WriteInputError::DefaultUserCropInvalid => f.write_str(
                "DefaultUserCrop must satisfy 0 <= top < bottom <= 1 and 0 <= left < right <= 1",
            ),
            WriteInputError::MissingUniqueCameraModel => {
                f.write_str("UniqueCameraModel is required and must not be empty or blank")
            }
            WriteInputError::InvalidAscii { field } => {
                write!(f, "{field} must be printable ASCII of at most 1024 bytes")
            }
            WriteInputError::DateTimeInvalid => {
                f.write_str("DateTime must have the form YYYY:MM:DD HH:MM:SS")
            }
            WriteInputError::RationalInvalid { field } => write!(
                f,
                "{field} has a zero denominator, or a part whose sign the tag does not allow"
            ),
            WriteInputError::ExifBlockWithoutIfd => {
                f.write_str("the EXIF block names neither an Exif nor a GPS IFD offset")
            }
            WriteInputError::ExifIfdOffsetInvalid { ifd, offset } => write!(
                f,
                "the {ifd} IFD offset {offset} is odd or leaves no room for its entry count inside the EXIF block"
            ),
            WriteInputError::EmptyXmp => f.write_str("the XMP packet is empty"),
            WriteInputError::PreviewNotJpeg => {
                f.write_str("the preview is empty or does not start with the JPEG SOI marker")
            }
            WriteInputError::PreviewDimensionsInvalid => {
                f.write_str("the preview's width and height must each be 1 to 65535")
            }
            WriteInputError::EmptyOpcodeList { list } => {
                write!(f, "OpcodeList{list} is empty")
            }
            WriteInputError::MalformedOpcodeList { list } => {
                write!(
                    f,
                    "OpcodeList{list}'s opcode headers do not add up to its length"
                )
            }
            WriteInputError::OutputTooLarge => {
                f.write_str("the file would be larger than TIFF's 4 GiB offset limit")
            }
            WriteInputError::OutputBufferWrongLength { expected, actual } => write!(
                f,
                "destination buffer holds {actual} byte(s), expected {expected}"
            ),
        }
    }
}
