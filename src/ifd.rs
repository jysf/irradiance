//! TIFF/IFD container reader — bounded, panic-free, cycle-guarded.
//!
//! `SPEC-003`. This module walks the container and nothing else: it finds the
//! IFDs, reads their entries, resolves each entry's payload **inside the
//! buffer it was handed**, and locates the sensor IFD. It does not decode a
//! single pixel — `StripOffsets`/`StripByteCounts` are read here as *tags*,
//! and reading the strip they point at is `STAGE-002`, where `DEC-008`'s
//! two-path (`bits % 8`) unpack rule lands.
//!
//! # Provenance
//!
//! Written from published specifications only — TIFF 6.0 (1992) §2 "Image File
//! Header" and §2 "Image File Directory", and the Adobe DNG Specification
//! 1.7.1.0 for the DNG-private tags. Not from any implementation, and
//! explicitly not from `dnglab`/`rawler`, which are LGPL-2.1 and are run as
//! tools here, never read (`guidance/constraints.yaml`:
//! `provenance-recorded-per-algorithm`, `no-copyleft-dependencies`). See the
//! row in `docs/provenance-ledger.md`.
//!
//! # Panic policy, and what makes it mechanical
//!
//! Every offset, length and count in a TIFF comes from the file, which means
//! it comes from whoever made the file. So every one of them is checked:
//! `.get(range)` for every slice, `try_into()` for every fixed-width read
//! (never `.get()` followed by an index — that pattern is what the crate's
//! `#![deny(clippy::indexing_slicing)]` exists to reject), `checked_*` for
//! every product or sum that could overflow, and a typed [`Error`] on every
//! failure. There is no `unwrap`, no `expect`, no `panic!`, and no `[]` on any
//! path in this file.
//!
//! # The three guards
//!
//! A TIFF is a graph, not a tree, and nothing in the format stops it being
//! cyclic:
//!
//! - **Cycle guard.** Every IFD offset reached is recorded; reaching one twice
//!   is [`Error::CyclicIfd`], not a second visit. A `SubIFD` that points at
//!   itself therefore terminates on the first revisit.
//! - **Depth guard.** `SubIFD` recursion stops at [`MAX_IFD_DEPTH`] with
//!   [`Error::IfdDepthExceeded`]. Native stack depth is bounded by that
//!   constant, which is why the recursion below is safe to write as recursion.
//! - **Count guard.** [`MAX_IFDS`] caps the total number of IFDs walked, so an
//!   acyclic-but-enormous chain cannot be used to burn unbounded time, and
//!   [`MAX_TAG_VALUES`] caps how many values one entry can be asked to
//!   materialise, so a tag declaring 4 billion `LONG`s cannot be used to
//!   allocate a Vec the size of the machine.
//!
//! Only `core` and `alloc` shapes are used here (no `std::` paths), so
//! `DEC-002`'s open `no_std + alloc` question stays open rather than being
//! decided in a build cycle.

use crate::Error;

// ─────────────────────────────────────────────────────────────────────────────
// Limits
// ─────────────────────────────────────────────────────────────────────────────

/// Maximum `SubIFD` nesting depth. IFD0 is depth 0.
///
/// Real DNGs nest one level (`IFD0` → `SubIFD`); TIFF/EP and Exif chains add a
/// second. Eight is far past anything a camera writes and far short of
/// anything that could exhaust the stack.
pub const MAX_IFD_DEPTH: u32 = 8;

/// Maximum number of IFDs walked in one container.
///
/// The cycle guard already makes a walk terminate; this bounds how long
/// terminating takes on a file with a very long acyclic chain.
pub const MAX_IFDS: usize = 512;

/// Maximum number of values one entry may be asked to materialise.
///
/// Bounds allocation from a hostile `count` independently of the file's own
/// length. A tiled 8K DNG has a few thousand strip offsets; this is 1,048,576.
pub const MAX_TAG_VALUES: usize = 1 << 20;

/// TIFF 6.0 §2: the 42 that follows the byte-order mark.
const TIFF_VERSION: u16 = 42;

/// TIFF 6.0 §2: every IFD entry is exactly 12 bytes.
const ENTRY_SIZE: usize = 12;

// ─────────────────────────────────────────────────────────────────────────────
// Tags this module needs
// ─────────────────────────────────────────────────────────────────────────────
//
// The tags SPEC-003's container walk needs, plus SPEC-004's typed extraction
// of the develop pipeline's remaining DNG integer tags. RATIONAL, ASCII and
// the signed field types are still absent — no tag PROJ-001 reads needs them.

/// TIFF 6.0: `NewSubfileType`. **Default 0 when absent** — that default is
/// load-bearing, see [`Container::sensor_ifd`].
pub const TAG_NEW_SUBFILE_TYPE: u16 = 254;
/// TIFF 6.0: `ImageWidth`.
pub const TAG_IMAGE_WIDTH: u16 = 256;
/// TIFF 6.0: `ImageLength` (height).
pub const TAG_IMAGE_LENGTH: u16 = 257;
/// TIFF 6.0: `BitsPerSample`.
pub const TAG_BITS_PER_SAMPLE: u16 = 258;
/// TIFF 6.0: `Compression`.
pub const TAG_COMPRESSION: u16 = 259;
/// TIFF 6.0: `PhotometricInterpretation`.
pub const TAG_PHOTOMETRIC: u16 = 262;
/// TIFF 6.0: `StripOffsets`.
pub const TAG_STRIP_OFFSETS: u16 = 273;
/// TIFF 6.0: `Orientation`.
pub const TAG_ORIENTATION: u16 = 274;
/// TIFF 6.0: `SamplesPerPixel`. Default 1 when absent.
pub const TAG_SAMPLES_PER_PIXEL: u16 = 277;
/// TIFF 6.0: `RowsPerStrip`.
pub const TAG_ROWS_PER_STRIP: u16 = 278;
/// TIFF 6.0: `StripByteCounts`.
pub const TAG_STRIP_BYTE_COUNTS: u16 = 279;
/// TIFF 6.0 §15: `TileWidth` — columns per tile (`SPEC-058`).
pub const TAG_TILE_WIDTH: u16 = 322;
/// TIFF 6.0 §15: `TileLength` — rows per tile.
pub const TAG_TILE_LENGTH: u16 = 323;
/// TIFF 6.0 §15: `TileOffsets` — one byte offset per tile, row-major.
pub const TAG_TILE_OFFSETS: u16 = 324;
/// TIFF 6.0 §15: `TileByteCounts` — one byte count per tile.
pub const TAG_TILE_BYTE_COUNTS: u16 = 325;
/// TIFF/EP + DNG: `SubIFDs` — the offsets this walk recurses into.
pub const TAG_SUB_IFDS: u16 = 330;
/// DNG 1.7 §Chapter 4: `BlackLevelRepeatDim`. Two SHORTs, and one real camera
/// writes one — see [`Sensor::malformed_tags`].
pub const TAG_BLACK_LEVEL_REPEAT_DIM: u16 = 50713;
/// DNG 1.7 §Chapter 4: `BlackLevel`.
pub const TAG_BLACK_LEVEL: u16 = 50714;
/// DNG 1.7 §Chapter 4: `WhiteLevel`.
pub const TAG_WHITE_LEVEL: u16 = 50717;
/// DNG 1.7 §Chapter 4: `DefaultCropOrigin`.
pub const TAG_DEFAULT_CROP_ORIGIN: u16 = 50719;
/// DNG 1.7 §Chapter 4: `DefaultCropSize`.
pub const TAG_DEFAULT_CROP_SIZE: u16 = 50720;
/// DNG 1.7 §Chapter 4: `ActiveArea`.
pub const TAG_ACTIVE_AREA: u16 = 50829;
/// DNG 1.7 §Chapter 4: `MaskedAreas` — the masked (optical-black) rectangles,
/// four SHORT or LONG values each (`SPEC-075`, `DEC-068` §3).
pub const TAG_MASKED_AREAS: u16 = 50830;
/// The most `MaskedAreas` rectangles [`Container::sensor`] reads (`DEC-068`
/// §3). Real layouts use one to four; the cap bounds what a hostile file can
/// make the read allocate. A tag with more is malformed.
pub const MAX_MASKED_AREAS: usize = 16;
/// DNG 1.7 §Chapter 6: `OpcodeList1` — applied to the raw plane.
pub const TAG_OPCODE_LIST_1: u16 = 51008;
/// DNG 1.7 §Chapter 6: `OpcodeList2`.
pub const TAG_OPCODE_LIST_2: u16 = 51009;
/// DNG 1.7 §Chapter 6: `OpcodeList3` — applied after demosaic.
pub const TAG_OPCODE_LIST_3: u16 = 51022;

// The CFA (colour-filter-array) tags a Bayer mosaic carries (TIFF/EP + DNG 1.x
// §Chapter 6). `SPEC-024`: parsed into [`Cfa`], never on the monochrome path.
/// TIFF/EP + DNG: `CFARepeatPatternDim` — two SHORTs, the mosaic's (rows, cols).
pub const TAG_CFA_REPEAT_PATTERN_DIM: u16 = 33421;
/// TIFF/EP + DNG: `CFAPattern` — `rows*cols` BYTE/UNDEFINED colour indices.
pub const TAG_CFA_PATTERN: u16 = 33422;
/// DNG 1.x §Chapter 6: `CFAPlaneColor` — N BYTE, plane-index → colour (default
/// `[0, 1, 2]` = RGB).
pub const TAG_CFA_PLANE_COLOR: u16 = 50710;
/// DNG 1.x §Chapter 6: `CFALayout` — SHORT; default 1 (rectangular).
pub const TAG_CFA_LAYOUT: u16 = 50711;

// The DNG colour-metadata tags STAGE-007/008 consume (DNG 1.7 §Chapter 4).
// `SPEC-026`: parsed into [`Sensor`] and diffed against exiftool, never
// applied to pixels here. The matrices and `AsShotNeutral` live in `IFD0`
// (measured 2026-10-30, not the sensor sub-IFD) and are SRATIONAL/RATIONAL,
// read via [`Container::rationals`]; the illuminants are SHORT scalars.
/// DNG 1.7 §Chapter 4: `ColorMatrix1` — 9 SRATIONAL, the XYZ→camera matrix for
/// `CalibrationIlluminant1`. Tag `0xC621`, confirmed `exiftool -v3`.
pub const TAG_COLOR_MATRIX_1: u16 = 50721;
/// DNG 1.7 §Chapter 4: `ColorMatrix2` — 9 SRATIONAL, for `CalibrationIlluminant2`.
/// Tag `0xC622`.
pub const TAG_COLOR_MATRIX_2: u16 = 50722;
/// DNG 1.7 §Chapter 4: `AsShotNeutral` — the as-shot white balance as N
/// RATIONAL (one per plane colour; 3 on the corpus RGB Bayer files). Tag
/// `0xC628` — note `0xC627` is the adjacent `AnalogBalance`.
pub const TAG_AS_SHOT_NEUTRAL: u16 = 50728;
/// DNG 1.7 §Chapter 4: `CalibrationIlluminant1` — a SHORT LightSource code (17
/// = Standard Illuminant A on both corpus files). Tag `0xC65A`.
pub const TAG_CALIBRATION_ILLUMINANT_1: u16 = 50778;
/// DNG 1.7 §Chapter 4: `CalibrationIlluminant2` — SHORT (21 = D65 on both
/// corpus files). Tag `0xC65B`.
pub const TAG_CALIBRATION_ILLUMINANT_2: u16 = 50779;
/// DNG 1.7 §Chapter 4: `ForwardMatrix1` — 9 SRATIONAL, camera→XYZ(D50) for
/// illuminant 1. Tag `0xC714`. Absent on the Nikon D300S (the free
/// present/absent contrast — `SPEC-026` AC4).
pub const TAG_FORWARD_MATRIX_1: u16 = 50964;
/// DNG 1.7 §Chapter 4: `ForwardMatrix2` — 9 SRATIONAL, for illuminant 2. Tag
/// `0xC715`. Likewise absent on the Nikon.
pub const TAG_FORWARD_MATRIX_2: u16 = 50965;
/// DNG 1.7 §Chapter 4: `CameraCalibration1` — 9 SRATIONAL, the per-camera
/// calibration for illuminant 1 (`XYZtoCamera = AB · CC · CM`). Tag `0xC623`.
/// Applied by the colour develop under the signature rule (`SPEC-085`, `DEC-076`).
pub const TAG_CAMERA_CALIBRATION_1: u16 = 50723;
/// DNG 1.7 §Chapter 4: `CameraCalibration2` — 9 SRATIONAL, for illuminant 2.
/// Tag `0xC624`.
pub const TAG_CAMERA_CALIBRATION_2: u16 = 50724;
/// DNG 1.7 §Chapter 4: `AnalogBalance` — N RATIONAL (one per plane colour), the
/// analog gain already applied to the raw values. Tag `0xC627`, adjacent to
/// `AsShotNeutral`'s `0xC628`.
pub const TAG_ANALOG_BALANCE: u16 = 50727;
/// DNG 1.7 §Chapter 4: `CameraCalibrationSignature` — ASCII or BYTE, names the
/// calibration `CameraCalibration1/2` belong to. Tag `0xC6F3`.
pub const TAG_CAMERA_CALIBRATION_SIGNATURE: u16 = 50931;
/// DNG 1.7 §Chapter 4: `ProfileCalibrationSignature` — ASCII or BYTE, names the
/// calibration the camera profile was made against. Tag `0xC6F4`. The
/// calibration applies only when the two signatures are equal (`DEC-076` §2).
pub const TAG_PROFILE_CALIBRATION_SIGNATURE: u16 = 50932;
/// DNG 1.7 §Chapter 4: `BaselineExposure` — one SRATIONAL, in stops, the
/// amount the camera model's zero point should move. Tag `0xC62A`. Reported
/// on [`Sensor::baseline_exposure`], never applied (`SPEC-132`, `DEC-110`).
pub const TAG_BASELINE_EXPOSURE: u16 = 50730;
/// DNG 1.7 §Chapter 4: `BaselineExposureOffset` — one SRATIONAL, in stops,
/// added to `BaselineExposure`. Tag `0xC7B5`. Reported on
/// [`Sensor::baseline_exposure_offset`], never applied (`DEC-110`).
pub const TAG_BASELINE_EXPOSURE_OFFSET: u16 = 51109;
/// DNG 1.7 §Chapter 4: `NoiseProfile` — `2` or `2 × ColorPlanes` DOUBLEs, a
/// scale and an offset per plane. Tag `0xC761`. Reported on
/// [`Sensor::noise_profile`], never applied (`DEC-110`).
pub const TAG_NOISE_PROFILE: u16 = 51041;

// The tags that change what the samples mean, and the DNG version pair
// (`SPEC-086`, `DEC-077` §1). Read into [`Sensor`] so the develop can refuse a
// value it does not honour (`opcode::check_required_processing`); none is
// applied to pixels yet.
/// TIFF 6.0 §19: `SampleFormat` — SHORT per sample; 1 is unsigned integer, the
/// only format the develop reads (2 is signed, 3 is IEEE float).
pub const TAG_SAMPLE_FORMAT: u16 = 339;
/// DNG 1.7.1.0 §Chapter 4: `DNGVersion` (IFD0) — four BYTEs, e.g. `1, 4, 0, 0`.
pub const TAG_DNG_VERSION: u16 = 50706;
/// DNG 1.7.1.0 §Chapter 4: `DNGBackwardVersion` (IFD0) — four BYTEs, the
/// oldest reader version that can read the file. Defaults to `DNGVersion` with
/// its last two bytes zeroed.
pub const TAG_DNG_BACKWARD_VERSION: u16 = 50707;
/// DNG 1.7.1.0 §Chapter 4: `LinearizationTable` — SHORT × N; the stored
/// samples are indices into it.
pub const TAG_LINEARIZATION_TABLE: u16 = 50712;
/// DNG 1.7.1.0 §Chapter 4: `BlackLevelDeltaH` — SRATIONAL per column, added to
/// the black level.
pub const TAG_BLACK_LEVEL_DELTA_H: u16 = 50715;
/// DNG 1.7.1.0 §Chapter 4: `BlackLevelDeltaV` — SRATIONAL per row.
pub const TAG_BLACK_LEVEL_DELTA_V: u16 = 50716;
/// DNG 1.7.1.0 §Chapter 4: `SubTileBlockSize` — SHORT or LONG × 2, the
/// `[rows, cols]` of the blocks a tile's samples are stored in.
pub const TAG_SUB_TILE_BLOCK_SIZE: u16 = 50974;
/// DNG 1.7.1.0 §Chapter 4: `RowInterleaveFactor` — SHORT or LONG; rows stored
/// in interleaved order when greater than 1.
pub const TAG_ROW_INTERLEAVE_FACTOR: u16 = 50975;
/// DNG 1.7.1.0 §Chapter 4: `ColumnInterleaveFactor` — SHORT or LONG; columns
/// stored in interleaved order when greater than 1.
pub const TAG_COLUMN_INTERLEAVE_FACTOR: u16 = 51157;

/// DNG 1.7: `PhotometricInterpretation = LinearRaw`. The sensor plane *is* the
/// image; there is no CFA to demosaic (`docs/measured-q2m-dng.md`).
pub const PHOTOMETRIC_LINEAR_RAW: u32 = 34892;

/// TIFF/EP + DNG: `PhotometricInterpretation = CFA`. A single-sample Bayer
/// mosaic — colour is encoded by pixel position, read out of [`Cfa`]
/// (`SPEC-024`).
pub const PHOTOMETRIC_CFA: u32 = 32803;

// TIFF 6.0 §2, "Types". Only the ones this module reads as integers are named.
const TYPE_BYTE: u16 = 1;
/// TIFF 6.0 §2: 8-bit bytes holding 7-bit ASCII, NUL-terminated. Read only by
/// the calibration-signature reader (`SPEC-085`).
const TYPE_ASCII: u16 = 2;
const TYPE_SHORT: u16 = 3;
const TYPE_LONG: u16 = 4;
/// TIFF 6.0 §2: two `LONG`s, numerator then denominator. `SPEC-007` —
/// several DNG tags this reader extracts (`BlackLevel`, `DefaultCropSize`
/// among them) legally use this type; a zero denominator or a non-integral
/// ratio is `Error::MalformedRationalValue`, read in [`Container::uints`].
const TYPE_RATIONAL: u16 = 5;
const TYPE_UNDEFINED: u16 = 7;
/// TIFF 6.0 §2: two `SLONG`s, numerator then denominator — a **signed**
/// rational. The DNG colour matrices (`ColorMatrix1/2`, `ForwardMatrix1/2`)
/// carry negative fractional values this type, which [`Container::uints`]
/// refuses; [`Container::rationals`] reads it (`SPEC-026`).
const TYPE_SRATIONAL: u16 = 10;
/// TIFF 6.0 §2: an 8-byte IEEE double in the file's byte order. Read only by
/// [`Container::doubles`], for DNG `NoiseProfile` (`SPEC-132`).
const TYPE_DOUBLE: u16 = 12;
const TYPE_IFD: u16 = 13;

/// Size in bytes of one value of a TIFF field type (TIFF 6.0 §2, "Types";
/// type 13 `IFD` from TIFF/EP). `None` for a type this reader does not know —
/// TIFF says a reader should skip such a field rather than reject the file, so
/// the entry is still recorded and only reading its payload fails.
fn type_size(field_type: u16) -> Option<u64> {
    match field_type {
        1 | 2 | 6 | 7 => Some(1),   // BYTE, ASCII, SBYTE, UNDEFINED
        3 | 8 => Some(2),           // SHORT, SSHORT
        4 | 9 | 11 | 13 => Some(4), // LONG, SLONG, FLOAT, IFD
        5 | 10 | 12 => Some(8),     // RATIONAL, SRATIONAL, DOUBLE
        _ => None,
    }
}

/// `DEC-012`'s Structure class, restated as a predicate so [`Container::uints`]
/// can reject `TYPE_RATIONAL` **per-tag** instead of globally (`SPEC-007`
/// `FU-4`).
///
/// On `main`, every tag read through `uints()` rejected `RATIONAL`, because
/// none of them are legal that way. `SPEC-007` widened `uints()`'s type-gate
/// match arm to let a DNG-legal RATIONAL `DefaultCropSize` read instead of
/// erroring — but that match arm is `uints()`'s only gate, shared by every
/// tag that flows through it, so the widening silently applied to every
/// *other* tag too. Measured consequence: a `SubIFDs` (330) entry encoded as
/// `RATIONAL 400/2` (= 200, a valid-looking offset) walked the SubIFD, where
/// `main` returned `Err(UnexpectedFieldType)`; `StripByteCounts` (279) as
/// `RATIONAL 28/2` silently read `[14]`. `DEC-012` names both tags
/// structural — "what exists" must not depend on an out-of-spec encoding a
/// reader happens to tolerate.
///
/// This list is exactly `DEC-012`'s amended Structure row (the walk-phase
/// items — the header, entry tables, and chain `next` — never reach
/// `uints()` at all, so they need no entry here). Interpretation tags are
/// *not* listed, so they keep the RATIONAL widening `SPEC-007` added them
/// for (`FU-17`: `BlackLevel`, `DefaultCropOrigin`, `DefaultCropSize` and
/// friends may legally be RATIONAL in DNG).
fn is_structural_tag(tag: u16) -> bool {
    matches!(
        tag,
        TAG_NEW_SUBFILE_TYPE
            | TAG_IMAGE_WIDTH
            | TAG_IMAGE_LENGTH
            | TAG_BITS_PER_SAMPLE
            | TAG_COMPRESSION
            | TAG_PHOTOMETRIC
            | TAG_STRIP_OFFSETS
            | TAG_SAMPLES_PER_PIXEL
            | TAG_ROWS_PER_STRIP
            | TAG_STRIP_BYTE_COUNTS
            | TAG_TILE_WIDTH
            | TAG_TILE_LENGTH
            | TAG_TILE_OFFSETS
            | TAG_TILE_BYTE_COUNTS
            | TAG_SUB_IFDS
    )
}

// ─────────────────────────────────────────────────────────────────────────────
// Byte order
// ─────────────────────────────────────────────────────────────────────────────

/// TIFF 6.0 §2: the container's byte order, from the `II`/`MM` header mark.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ByteOrder {
    /// `II` — little-endian (Intel).
    Little,
    /// `MM` — big-endian (Motorola).
    Big,
}

impl ByteOrder {
    fn u16(self, bytes: [u8; 2]) -> u16 {
        match self {
            ByteOrder::Little => u16::from_le_bytes(bytes),
            ByteOrder::Big => u16::from_be_bytes(bytes),
        }
    }

    fn u32(self, bytes: [u8; 4]) -> u32 {
        match self {
            ByteOrder::Little => u32::from_le_bytes(bytes),
            ByteOrder::Big => u32::from_be_bytes(bytes),
        }
    }

    /// A **signed** 32-bit read — `SRATIONAL`'s numerator and denominator are
    /// `SLONG`s (`SPEC-026`). The byte order is the file's, same as [`u32`].
    ///
    /// [`u32`]: ByteOrder::u32
    fn i32(self, bytes: [u8; 4]) -> i32 {
        match self {
            ByteOrder::Little => i32::from_le_bytes(bytes),
            ByteOrder::Big => i32::from_be_bytes(bytes),
        }
    }

    /// A 64-bit read — a `DOUBLE`'s bits (`SPEC-132`). The byte order is the
    /// file's, same as [`u32`].
    ///
    /// [`u32`]: ByteOrder::u32
    fn u64(self, bytes: [u8; 8]) -> u64 {
        match self {
            ByteOrder::Little => u64::from_le_bytes(bytes),
            ByteOrder::Big => u64::from_be_bytes(bytes),
        }
    }
}

/// Read a `u16` at `at`. Bounds-checked with `.get()` and converted with
/// `try_into()` — never `.get()` then index.
fn read_u16(data: &[u8], at: usize, order: ByteOrder) -> Result<u16, Error> {
    let end = at.checked_add(2).ok_or(Error::Truncated { at, len: 2 })?;
    let bytes: [u8; 2] = data
        .get(at..end)
        .ok_or(Error::Truncated { at, len: 2 })?
        .try_into()
        .map_err(|_| Error::Truncated { at, len: 2 })?;
    Ok(order.u16(bytes))
}

/// Read a `u32` at `at`. Same discipline as [`read_u16`].
fn read_u32(data: &[u8], at: usize, order: ByteOrder) -> Result<u32, Error> {
    let end = at.checked_add(4).ok_or(Error::Truncated { at, len: 4 })?;
    let bytes: [u8; 4] = data
        .get(at..end)
        .ok_or(Error::Truncated { at, len: 4 })?
        .try_into()
        .map_err(|_| Error::Truncated { at, len: 4 })?;
    Ok(order.u32(bytes))
}

/// `u32` → `usize`, typed rather than `as`. Infallible on 64-bit; on a 32-bit
/// host a file offset above `usize::MAX` is genuinely unreadable, and this is
/// what says so instead of truncating silently.
fn offset_to_usize(offset: u32) -> Result<usize, Error> {
    usize::try_from(offset).map_err(|_| Error::OffsetOutOfRange { offset })
}

// ─────────────────────────────────────────────────────────────────────────────
// Entries and IFDs
// ─────────────────────────────────────────────────────────────────────────────

/// One 12-byte IFD entry (TIFF 6.0 §2): tag, type, count, and a 4-byte field
/// that holds the value itself when it fits and an offset to it when it does
/// not.
///
/// The 4-byte field is kept **raw**. Whether it is a value or an offset
/// depends on `count × sizeof(type)`, which is exactly the product a hostile
/// file wants to overflow — so it is computed once, checked, in
/// [`Container::payload`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    tag: u16,
    field_type: u16,
    count: u32,
    value: [u8; 4],
}

impl Entry {
    /// The tag number.
    pub fn tag(&self) -> u16 {
        self.tag
    }

    /// The TIFF field type (TIFF 6.0 §2, "Types").
    pub fn field_type(&self) -> u16 {
        self.field_type
    }

    /// The declared value count. **Unvalidated** — this is a number from the
    /// file, and it is only trustworthy after [`Container::payload`] has
    /// checked it against the buffer.
    pub fn count(&self) -> u32 {
        self.count
    }

    /// Total payload size in bytes, or `None` for an unknown field type or a
    /// `count × size` that overflows.
    pub fn byte_len(&self) -> Option<u64> {
        type_size(self.field_type)?.checked_mul(u64::from(self.count))
    }

    fn parse(chunk: &[u8], order: ByteOrder) -> Result<Entry, Error> {
        let tag: [u8; 2] = chunk
            .get(0..2)
            .ok_or(Error::Truncated {
                at: 0,
                len: ENTRY_SIZE,
            })?
            .try_into()
            .map_err(|_| Error::Truncated {
                at: 0,
                len: ENTRY_SIZE,
            })?;
        let field_type: [u8; 2] = chunk
            .get(2..4)
            .ok_or(Error::Truncated {
                at: 2,
                len: ENTRY_SIZE,
            })?
            .try_into()
            .map_err(|_| Error::Truncated {
                at: 2,
                len: ENTRY_SIZE,
            })?;
        let count: [u8; 4] = chunk
            .get(4..8)
            .ok_or(Error::Truncated {
                at: 4,
                len: ENTRY_SIZE,
            })?
            .try_into()
            .map_err(|_| Error::Truncated {
                at: 4,
                len: ENTRY_SIZE,
            })?;
        let value: [u8; 4] = chunk
            .get(8..12)
            .ok_or(Error::Truncated {
                at: 8,
                len: ENTRY_SIZE,
            })?
            .try_into()
            .map_err(|_| Error::Truncated {
                at: 8,
                len: ENTRY_SIZE,
            })?;

        Ok(Entry {
            tag: order.u16(tag),
            field_type: order.u16(field_type),
            count: order.u32(count),
            value,
        })
    }
}

/// One Image File Directory: its entries, where it was found, and how it was
/// reached.
#[derive(Debug, Clone)]
pub struct Ifd {
    offset: u32,
    depth: u32,
    parent: Option<usize>,
    next: u32,
    entries: Vec<Entry>,
}

impl Ifd {
    /// Byte offset this IFD was read from.
    pub fn offset(&self) -> u32 {
        self.offset
    }

    /// `SubIFD` nesting depth; IFD0 and its chain are depth 0.
    pub fn depth(&self) -> u32 {
        self.depth
    }

    /// Index of the IFD whose `SubIFDs` tag pointed here, if any.
    pub fn parent(&self) -> Option<usize> {
        self.parent
    }

    /// Offset of the next IFD in this chain, or 0 for the last.
    pub fn next(&self) -> u32 {
        self.next
    }

    /// Every entry, in file order.
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// The first entry with this tag, if present.
    pub fn entry(&self, tag: u16) -> Option<&Entry> {
        self.entries.iter().find(|e| e.tag == tag)
    }

    /// Whether this IFD carries a tag at all — presence without reading the
    /// payload, which is all the opcode lists need here.
    pub fn has(&self, tag: u16) -> bool {
        self.entry(tag).is_some()
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Compression
// ─────────────────────────────────────────────────────────────────────────────

/// TIFF 6.0 `Compression`, narrowed to what PROJ-001 can and cannot read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compression {
    /// 1 — no compression. The only kind PROJ-001 unpacks.
    Uncompressed,
    /// 7 — JPEG (lossless SOF-3 in a DNG). Rejected cleanly here; reading it
    /// is PROJ-003's problem, not this library's today.
    Jpeg,
    /// Anything else, including vendor-private schemes (Pentax PEF is 65535).
    ///
    /// Held as `u32` because that is what the tag reader returns; TIFF writes
    /// `Compression` as a `SHORT`, but narrowing a value that came from the
    /// file just to fit an assumption is how a hostile value gets silently
    /// rewritten into a plausible one.
    Other(u32),
}

impl Compression {
    /// The raw TIFF code, whichever variant this is.
    pub fn code(self) -> u32 {
        match self {
            Compression::Uncompressed => 1,
            Compression::Jpeg => 7,
            Compression::Other(code) => code,
        }
    }

    fn from_code(code: u32) -> Compression {
        match code {
            1 => Compression::Uncompressed,
            7 => Compression::Jpeg,
            other => Compression::Other(other),
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Typed geometry — SPEC-004 acceptance criterion 1
// ─────────────────────────────────────────────────────────────────────────────
//
// A bare `[u32; N]` makes the caller remember an order the DNG spec defines
// but the type does not. These structs carry that order in their field names
// instead, so `sensor.active_area.top` cannot be confused with `.left` the
// way `active_area[0]` invites.

/// DNG `ActiveArea` (tag 50829, DNG 1.7 §Chapter 4): the rectangle of valid
/// pixels within the full sensor image, in the tag's own (top, left, bottom,
/// right) order. Also the type of each [`Sensor::masked_areas`] rectangle,
/// which `MaskedAreas` writes in the same order (`DEC-068` §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActiveArea {
    /// Top edge, in raw pixel rows.
    pub top: u32,
    /// Left edge, in raw pixel columns.
    pub left: u32,
    /// Bottom edge (exclusive), in raw pixel rows.
    pub bottom: u32,
    /// Right edge (exclusive), in raw pixel columns.
    pub right: u32,
}

/// The `ActiveArea` origin `(top, left)` in raw-plane coordinates — `(0, 0)` when
/// the tag is absent, matching [`crate::develop`]'s `resolve_geometry` ("absent
/// means the whole raw plane is active").
///
/// The one source of truth for the origin the colour develop path indexes the
/// CFA phase and the BlackLevel/WhiteLevel 2×2 slot from (`DEC-040`): in DNG both
/// patterns start at the `ActiveArea` origin, not the raw plane's top-left, so a
/// file with an odd `ActiveArea.top`/`.left` would otherwise be assigned the
/// wrong colour at every pixel. Used by [`crate::color::develop_color_into`]
/// (the level slot) and [`crate::demosaic::demosaic_into`] (the phase), so the
/// two call sites cannot drift. Panic-free: two field reads.
pub(crate) fn active_area_origin(sensor: &Sensor) -> (u32, u32) {
    match sensor.active_area {
        Some(a) => (a.top, a.left),
        None => (0, 0),
    }
}

/// DNG `DefaultCropOrigin` (tag 50719, DNG 1.7 §Chapter 4): the origin of the
/// final image area, in raw pixel coordinates relative to `ActiveArea`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DefaultCropOrigin {
    /// Horizontal offset.
    pub x: u32,
    /// Vertical offset.
    pub y: u32,
}

/// DNG `DefaultCropSize` (tag 50720, DNG 1.7 §Chapter 4): the width and
/// height of the final image area, in raw pixel units.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DefaultCropSize {
    /// Width, in raw pixel columns.
    pub width: u32,
    /// Height, in raw pixel rows.
    pub height: u32,
}

/// A signed TIFF rational (`SRATIONAL`, type 10) or fractional `RATIONAL`
/// (type 5) value, stored **verbatim** — numerator and denominator exactly as
/// the file wrote them, with no reduction and no float. `SPEC-026`.
///
/// This is the [`Cfa`] "store the DNG values verbatim" precedent applied to the
/// colour matrices: the DNG colour-metadata tags (`ColorMatrix1/2`,
/// `ForwardMatrix1/2`, `AsShotNeutral`) are exact terminating decimals stored
/// as `n/10000` or `n/1000000` (measured 2026-10-30), and the metadata oracle
/// compares them to `exiftool`'s full-precision decimal **exactly**, by
/// cross-multiplication — so reducing or converting to float here would be the
/// one lossy step the whole design exists to avoid. `den` may be any value the
/// file carries, **including zero**: these are not divided here (unlike
/// [`Container::uints`]'s integral `RATIONAL`), so `0/0`-type garbage is a
/// value this type holds and the oracle's cross-multiply then judges.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rational {
    /// The numerator, as written (`SLONG` for `SRATIONAL`; a `RATIONAL`'s
    /// `LONG` numerator narrowed to `i32`, which [`Container::rationals`]
    /// rejects as a typed error rather than wrapping if it exceeds `i32::MAX`).
    pub num: i32,
    /// The denominator, as written. Kept verbatim, zero included.
    pub den: i32,
}

/// One function of DNG `NoiseProfile` (tag 51041): the variance of a sample `x`
/// in `0.0..=1.0` is `scale * x + offset` (DNG 1.7.1.0 names them S and O).
///
/// Plain and `Copy`, with no `#[non_exhaustive]`, because the model is exactly
/// these two numbers and a caller must be able to build one (`DEC-110` item 2).
/// Used by `dng::write::WriteOptions::noise_profile` (feature `write`), and
/// read back as [`Sensor::noise_profile`] (`SPEC-132`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoiseFunction {
    /// The signal-dependent part, per unit of signal.
    pub scale: f64,
    /// The part that does not depend on the signal.
    pub offset: f64,
}

/// DNG `NoiseProfile` (tag 51041) as the file writes it: its noise functions in
/// file order, each value bit for bit (`SPEC-132`, `DEC-110` item 2).
///
/// A file writes either one function, which applies to every plane, or one per
/// plane colour. [`NoiseProfile::for_plane`] answers for either shape.
/// `#[non_exhaustive]` so later fields (for example which IFD it came from) are
/// additive.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct NoiseProfile {
    /// The functions in file order: one, or one per plane colour.
    pub functions: Vec<NoiseFunction>,
}

impl NoiseProfile {
    /// The noise function of plane colour `plane`: the only function when the
    /// profile has one (every plane shares it), else the `plane`-th, or `None`
    /// past the end.
    pub fn for_plane(&self, plane: usize) -> Option<NoiseFunction> {
        match self.functions.as_slice() {
            [only] => Some(*only),
            many => many.get(plane).copied(),
        }
    }

    /// A profile for the crate's own integration tests, which cannot write a
    /// `#[non_exhaustive]` literal. **Dev-only**, under `test-fixtures`, like
    /// [`Cfa::test_fixture`].
    #[cfg(feature = "test-fixtures")]
    #[doc(hidden)]
    pub fn test_fixture(functions: Vec<NoiseFunction>) -> NoiseProfile {
        NoiseProfile { functions }
    }
}

/// The colour-filter-array mosaic model of a Bayer plane (TIFF/EP + DNG 1.x
/// §Chapter 6): the `CFARepeatPatternDim` / `CFAPattern` / `CFAPlaneColor` /
/// `CFALayout` tags that describe how a single-sample plane encodes colour by
/// pixel position. `SPEC-024`.
///
/// This is the parsed mosaic *description*, not a decode — nothing here reads a
/// pixel, and no demosaic has run (that is `SPEC-025` onward). `pattern` and
/// `plane_color` hold the DNG colour-index bytes verbatim (0 = Red, 1 = Green,
/// 2 = Blue, …); there is deliberately no typed colour enum, so an unfamiliar
/// index round-trips rather than being dropped (a Non-Goal of this spec).
///
/// Present (`Some`) only on a CFA plane (`PhotometricInterpretation == 32803`)
/// that carries a readable `CFAPattern`; `None` for a monochrome `LinearRaw`
/// plane. See [`Container::sensor`] for the interpretation-class parse
/// (`DEC-012`).
///
/// **A parser-output view, sealed with `#[non_exhaustive]`** (`SPEC-042`,
/// `DEC-052`; the sweep `Sensor` began, `DEC-049`): [`Container::sensor`]
/// builds it and consumers read it, so a future field is additive, not
/// breaking. Outside this crate a `Cfa` cannot be built with a struct literal;
/// its public fields stay readable, assignable and matchable with `..`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Cfa {
    /// `CFARepeatPatternDim` (tag 33421): the repeating pattern's
    /// `[rows, columns]` — `[2, 2]` for a Bayer mosaic.
    pub repeat_dim: [u32; 2],
    /// `CFAPattern` (tag 33422): `repeat_dim[0] * repeat_dim[1]` colour
    /// indices in row-major order — e.g. `[0, 1, 1, 2]` for 2×2 RGGB.
    pub pattern: Vec<u8>,
    /// `CFAPlaneColor` (tag 50710): the colour each plane index maps to; the
    /// DNG default `[0, 1, 2]` (RGB) when the tag is absent.
    pub plane_color: Vec<u8>,
    /// `CFALayout` (tag 50711): the physical mosaic layout; the DNG default 1
    /// (rectangular) when the tag is absent.
    pub layout: u32,
}

impl Cfa {
    /// A 2×2 RGGB `Cfa` with the DNG-default plane colour and layout, for the
    /// crate's own integration tests and examples — **dev-only**, compiled in
    /// solely under the `test-fixtures` cargo feature (`SPEC-042`, `DEC-052`;
    /// the same shape as [`Sensor::test_fixture`]).
    ///
    /// `#[non_exhaustive]` stops the separate `tests/` crate from writing a
    /// `Cfa { .. }` literal, so fixtures start here and assign the public
    /// fields they exercise (`pattern`, `repeat_dim`, …). The published crate
    /// (default features) does not contain it.
    #[cfg(feature = "test-fixtures")]
    #[doc(hidden)]
    pub fn test_fixture() -> Cfa {
        Cfa {
            repeat_dim: [2, 2],
            pattern: vec![0, 1, 1, 2],
            plane_color: vec![0, 1, 2],
            layout: 1,
        }
    }
}

/// A non-negative [`Rational`] rounded to the nearest integer, an exact half
/// rounding up: `(2·num + den) / (2·den)` in `u64` (`SPEC-075`, `DEC-068` §1).
/// `None` for a zero or negative denominator, a negative numerator, or a
/// result past `u32::MAX`. A `RATIONAL` read through
/// [`Container::rationals`] is never negative, so in practice `None` means a
/// zero denominator.
pub(crate) fn round_rational(value: Rational) -> Option<u32> {
    let num = u64::try_from(value.num).ok()?;
    let den = u64::try_from(value.den).ok().filter(|&d| d != 0)?;
    let twice_num = num.checked_mul(2)?;
    let twice_den = den.checked_mul(2)?;
    let nearest = twice_num.checked_add(den)?.checked_div(twice_den)?;
    u32::try_from(nearest).ok()
}

// ─────────────────────────────────────────────────────────────────────────────
// The sensor summary
// ─────────────────────────────────────────────────────────────────────────────

/// What the sensor IFD says about the plane, read as tags.
///
/// This is the container's answer, not a decode: nothing here has looked at a
/// single pixel. It is exactly the field set `SPEC-003` acceptance criterion 6
/// requires be cross-checked against `exiftool`, and `src/bin/irr.rs`'s
/// `ifd` subcommand is what surfaces it (AGENTS.md §11, "ship the reader with
/// the field").
///
/// **A parser-output view, sealed with `#[non_exhaustive]`** (`SPEC-054`,
/// `DEC-049`): [`Container::sensor`] builds it and consumers read it, so new
/// fields (every future hardening field, like `opcode_list_2`) are additive,
/// not breaking. Outside this crate a `Sensor` cannot be built with a struct
/// literal or `..rest` update; its public fields stay readable and assignable.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Sensor {
    /// Index into [`Container::ifds`] of the IFD this came from.
    pub ifd_index: usize,
    /// `ImageWidth`.
    pub width: u32,
    /// `ImageLength`.
    pub height: u32,
    /// `BitsPerSample` — the first value; monochrome planes have exactly one.
    pub bits_per_sample: u32,
    /// `SamplesPerPixel` (1 for every file PROJ-001 targets).
    pub samples_per_pixel: u32,
    /// `PhotometricInterpretation` — 34892 by construction of the selection.
    pub photometric: u32,
    /// `Compression`.
    pub compression: Compression,
    /// `RowsPerStrip`, when present.
    pub rows_per_strip: Option<u32>,
    /// `StripOffsets` — read as a tag. Reading the strip is STAGE-002.
    pub strip_offsets: Vec<u32>,
    /// `StripByteCounts` — likewise a tag, and the layer-0 oracle's right-hand
    /// side (see [`Sensor::packed_bits`]).
    pub strip_byte_counts: Vec<u32>,
    /// `TileWidth` (TIFF 6.0 §15), when present (`SPEC-058`). Structural
    /// (`DEC-012`): a malformed value fails the read.
    pub tile_width: Option<u32>,
    /// `TileLength`, when present.
    pub tile_length: Option<u32>,
    /// `TileOffsets`, row-major tile order. Empty for a strip plane.
    pub tile_offsets: Vec<u32>,
    /// `TileByteCounts`. Empty for a strip plane.
    pub tile_byte_counts: Vec<u32>,
    /// DNG `BlackLevel`, when present.
    pub black_level: Option<u32>,
    /// DNG `WhiteLevel`, when present.
    pub white_level: Option<u32>,
    /// DNG `BlackLevelRepeatDim`, when present **and well-formed**.
    pub black_level_repeat_dim: Option<[u32; 2]>,
    /// DNG `ActiveArea`, when present. **Absent, not a zero rectangle** —
    /// the M Monochrom writes no `ActiveArea` at all, and this is `None`
    /// there, never `Some(ActiveArea { top: 0, .. })` (acceptance criterion
    /// 3).
    pub active_area: Option<ActiveArea>,
    /// DNG `MaskedAreas` (tag 50830): masked (optical-black) rectangles in raw-plane
    /// coordinates, verbatim and in file order (DEC-068 §3). Empty when absent or
    /// malformed. irradiance does not interpret or use them.
    pub masked_areas: Vec<ActiveArea>,
    /// DNG `DefaultCropOrigin`, when present.
    pub default_crop_origin: Option<DefaultCropOrigin>,
    /// DNG `DefaultCropSize`, when present.
    pub default_crop_size: Option<DefaultCropSize>,
    /// `Orientation`, read from IFD0 and falling back to the sensor IFD.
    ///
    /// Per-frame, never a camera constant: two frames from the same body
    /// differ (`docs/measured-q2m-dng.md`).
    pub orientation: Option<u32>,
    /// Presence of `OpcodeList1`/`2`/`3`: `true` when the tag entry exists,
    /// whether or not its payload could be read. The bytes of a readable list
    /// are in `opcode_list_1`/`_2`/`_3`; a present list whose payload could not
    /// be read leaves that field `None` and its tag in `malformed_tags`, and
    /// every develop then refuses with [`Error::UnreadableOpcodeList`]
    /// (`SPEC-056`, `DEC-053`; see [`crate::opcode::check_required_processing`]).
    pub opcode_lists: [bool; 3],
    /// `OpcodeList1`'s raw bytes (tag 51008 / `0xC740`), when present and
    /// readable. **Bytes only** — parsing them into
    /// `crate::opcode::Opcode::FixBadPixelsConstant` happens in
    /// `develop_into` (`SPEC-017`), the same "unread field" shape
    /// `opcode_list_3` below uses: this field has a reader in the same
    /// change that adds it. A malformed entry costs this field alone and is
    /// recorded in `malformed_tags` (`DEC-012`).
    pub opcode_list_1: Option<Vec<u8>>,
    /// `OpcodeList2`'s raw bytes (tag 51009 / `0xC741`), when present and
    /// readable (`SPEC-054`, `DEC-049`). No develop path applies this list;
    /// its reader is the required-processing check every public develop entry
    /// runs, which rejects a **mandatory** opcode here with
    /// [`Error::UnsupportedRequiredOpcode`] instead of silently dropping it.
    /// Same interpretation-class tolerance as `opcode_list_1`/`opcode_list_3`
    /// (`DEC-012`): a malformed entry costs this field alone and is recorded
    /// in `malformed_tags`.
    pub opcode_list_2: Option<Vec<u8>>,
    /// `OpcodeList3`'s raw bytes (tag 51022 / `0xC74E`), when present and
    /// readable. **Bytes only** — parsing them into `crate::opcode::WarpRect`
    /// happens in `develop_into` (`SPEC-018`), which is what satisfies the
    /// "unread field" rule (AGENTS.md §11): this field has a reader in the
    /// same change that adds it. A malformed entry (bad offset/length) costs
    /// this field alone — `SPEC-018` value, not `None` because the tag is
    /// absent — and is recorded in `malformed_tags`, same as any other
    /// optional interpretation tag (`DEC-012`).
    pub opcode_list_3: Option<Vec<u8>>,
    /// The CFA mosaic model ([`Cfa`]), when this is a Bayer-CFA plane
    /// (`PhotometricInterpretation == 32803`). `None` for a monochrome
    /// `LinearRaw` plane — colour-by-position is what a mosaic adds, and the
    /// Leica M Monochrom carries none. `SPEC-024`.
    ///
    /// Interpretation-class (`DEC-012`): a malformed CFA tag costs this field
    /// alone (→ `None`, its tag recorded in `malformed_tags`) and never fails
    /// the file, so the bit-exact mosaic plane (`SPEC-025`) reads regardless of
    /// CFA-metadata health. An absent `CFAPattern` is simply `None`, not
    /// malformed.
    pub color_filter: Option<Cfa>,
    /// DNG `ColorMatrix1` (tag 50721): the 9 SRATIONAL XYZ→camera entries for
    /// `CalibrationIlluminant1`, stored verbatim ([`Rational`]). Read from
    /// `IFD0` (measured), never applied here — `SPEC-026`, STAGE-008 applies
    /// it. Interpretation-class (`DEC-012`): a malformed tag costs this field
    /// alone and is recorded in `malformed_tags`.
    pub color_matrix_1: Option<Vec<Rational>>,
    /// DNG `ColorMatrix2` (tag 50722): the entries for `CalibrationIlluminant2`.
    pub color_matrix_2: Option<Vec<Rational>>,
    /// DNG `ForwardMatrix1` (tag 50964): the 9 SRATIONAL camera→XYZ(D50)
    /// entries for illuminant 1. **`None` on the Nikon D300S**, which writes no
    /// `ForwardMatrix` — the present/absent contrast `SPEC-026` AC4 exercises.
    pub forward_matrix_1: Option<Vec<Rational>>,
    /// DNG `ForwardMatrix2` (tag 50965): the entries for illuminant 2. Likewise
    /// `None` on the Nikon.
    pub forward_matrix_2: Option<Vec<Rational>>,
    /// DNG `AsShotNeutral` (tag 50728): the as-shot white balance, one
    /// positive RATIONAL per plane colour (3 on the corpus RGB Bayer files).
    /// Stored verbatim ([`Rational`]) — `uints()` would reject it, being
    /// non-integral.
    pub as_shot_neutral: Option<Vec<Rational>>,
    /// DNG `CalibrationIlluminant1` (tag 50778): the SHORT LightSource code the
    /// first colour matrix was characterised under. Read from `IFD0`.
    pub calibration_illuminant_1: Option<u32>,
    /// DNG `CalibrationIlluminant2` (tag 50779): the second illuminant's code.
    pub calibration_illuminant_2: Option<u32>,
    /// DNG `CameraCalibration1` (tag 50723): the 9 SRATIONAL per-camera
    /// calibration for illuminant 1, stored verbatim. The colour develop applies
    /// it when the two calibration signatures match (`SPEC-085`, `DEC-076` §2).
    /// Interpretation-class (`DEC-012`): a malformed tag costs this field alone
    /// and is recorded in `malformed_tags`.
    pub camera_calibration_1: Option<Vec<Rational>>,
    /// DNG `CameraCalibration2` (tag 50724): the calibration for illuminant 2.
    pub camera_calibration_2: Option<Vec<Rational>>,
    /// DNG `AnalogBalance` (tag 50727): one RATIONAL gain per plane colour,
    /// stored verbatim. Applied by the colour develop with no signature gate;
    /// absent means `(1, 1, 1)` (`DEC-076` §2).
    pub analog_balance: Option<Vec<Rational>>,
    /// DNG `CameraCalibrationSignature` (tag 50931): the bytes as written (ASCII
    /// or BYTE), cut at the first NUL. Any other field type is malformed
    /// (`DEC-012`).
    pub camera_calibration_signature: Option<Vec<u8>>,
    /// DNG `ProfileCalibrationSignature` (tag 50932): as
    /// `camera_calibration_signature`. When the two differ (an absent one
    /// counting as empty), the develop does not apply `CameraCalibration1/2`.
    pub profile_calibration_signature: Option<Vec<u8>>,
    /// DNG `BlackLevel` (tag 50714) as the **full per-channel array** — e.g.
    /// `[2047, 2047, 2047, 2048]` on the Canon, `[0]` on the Nikon. Empty when
    /// absent. `black_level` above keeps the first-value scalar the monochrome
    /// oracle and `develop` use; this is additive (`SPEC-026`), for the
    /// per-channel colour path STAGE-008 will consume.
    ///
    /// When the tag is `RATIONAL`, each value is rounded to the nearest integer,
    /// an exact half rounding up (`DEC-068` §1): the Pixel 7 Pro's
    /// `262172/256` (1024.109375) is 1024 here. `black_levels_exact` holds the
    /// fractions as written. `black_level` is always this array's first value.
    pub black_levels: Vec<u32>,
    /// DNG `BlackLevel` exactly as written, when the tag is `RATIONAL` (DEC-068 §1).
    /// `black_level` / `black_levels` hold these rounded to nearest. Empty when the
    /// tag is SHORT or LONG (then `black_levels` is already exact), absent, or
    /// malformed.
    pub black_levels_exact: Vec<Rational>,
    /// DNG `WhiteLevel` (tag 50717) as the full per-channel array (`[15000]`
    /// Canon, `[3808]` Nikon). Empty when absent; `white_level` above stays the
    /// first-value scalar.
    pub white_levels: Vec<u32>,
    /// DNG `DNGVersion` (tag 50706, IFD0), four BYTEs (`SPEC-086`, `DEC-077`
    /// §1). `None` when absent or malformed (a type other than BYTE or a count
    /// other than 4). Read for the backward version's default, and to choose
    /// how a Compression-7 plane codes a category-16 difference: below 1.1.0.0
    /// it carries 16 extra bits, and `None` follows T.81 (`SPEC-117`,
    /// `DEC-098`).
    pub dng_version: Option<[u8; 4]>,
    /// DNG `DNGBackwardVersion` (tag 50707, IFD0), four BYTEs (`DEC-077` §1).
    /// The develop refuses a file whose effective backward version is newer
    /// than 1.7.1.0, or whose tag is malformed ([`crate::Error::UnsupportedDngVersion`],
    /// [`crate::Error::UnsupportedTag`]).
    pub dng_backward_version: Option<[u8; 4]>,
    /// TIFF `SampleFormat` (tag 339), SHORT × `SamplesPerPixel` (`DEC-077`
    /// §1). The develop honours only all-1 (unsigned integer) and refuses any
    /// other value.
    pub sample_format: Option<Vec<u16>>,
    /// DNG `LinearizationTable` (tag 50712), SHORT × N (`DEC-077` §1). Stored,
    /// not applied: the develop refuses any file that carries one.
    pub linearization_table: Option<Vec<u16>>,
    /// DNG `BlackLevelDeltaH` (tag 50715), one value per column as `num / den`
    /// (`DEC-077` §1). A zero denominator is malformed. The develop honours
    /// only all-zero and refuses any other value.
    pub black_level_delta_h: Option<Vec<f64>>,
    /// DNG `BlackLevelDeltaV` (tag 50716), one value per row as `num / den`
    /// (`DEC-077` §1). Same rule as [`Sensor::black_level_delta_h`].
    pub black_level_delta_v: Option<Vec<f64>>,
    /// DNG `SubTileBlockSize` (tag 50974), `[rows, cols]` (`DEC-077` §1). The
    /// develop honours only `[1, 1]`.
    pub sub_tile_block_size: Option<[u32; 2]>,
    /// DNG `RowInterleaveFactor` (tag 50975), exactly one SHORT or LONG
    /// (`DEC-077` §1); any other shape is malformed. The develop honours only 1.
    pub row_interleave_factor: Option<u32>,
    /// DNG `ColumnInterleaveFactor` (tag 51157), exactly one SHORT or LONG
    /// (`DEC-077` §1); any other shape is malformed. The develop honours only 1.
    pub column_interleave_factor: Option<u32>,
    /// DNG `BaselineExposure` (tag 50730, `IFD0`), in stops, as written: the
    /// numerator and denominator are not reduced (`0/1000` stays `0/1000`) and
    /// any value is kept, negative denominators included (`SPEC-132`, `DEC-110`).
    ///
    /// **Reported, never applied**: no develop, tone or writer path reads it.
    /// `None` when absent (the DNG default is 0 EV, left to the caller) or
    /// malformed: a type other than SRATIONAL or RATIONAL, a count other than 1,
    /// a zero denominator or an unreadable payload, which also lists the tag in
    /// `malformed_tags`. [`Sensor::baseline_exposure_ev`] gives the total in stops.
    pub baseline_exposure: Option<Rational>,
    /// DNG `BaselineExposureOffset` (tag 51109, `IFD0`), in stops, as written.
    /// Same rules as [`Sensor::baseline_exposure`], and never applied.
    pub baseline_exposure_offset: Option<Rational>,
    /// DNG `NoiseProfile` (tag 51041), each value bit for bit (`SPEC-132`,
    /// `DEC-110`). Read from the sensor IFD, or from `IFD0` when the sensor IFD
    /// has no well-formed value.
    ///
    /// **Reported, never applied.** `None` when absent (the DNG default derives a
    /// profile from `BaselineNoise`; irradiance does not) or malformed: a type
    /// other than DOUBLE, a count other than 2 or `2 × ColorPlanes`, a value that
    /// is not finite, a scale not above 0, an offset below 0 (`-0.0` is kept), or
    /// an unreadable payload. The tag is listed in `malformed_tags` only when the
    /// value was lost, not when `IFD0` supplied it (`DEC-015`).
    pub noise_profile: Option<NoiseProfile>,
    /// Tags that are **present, shaped wrong, and therefore dropped** — not
    /// every tag any read of which ever errored.
    ///
    /// A shipping Pentax K-3 III Monochrome writes `BlackLevelRepeatDim` with
    /// `count = 1` where DNG requires 2 — `dnglab` itself warns about it. A
    /// malformed optional tag must not cost the file: it is dropped from its
    /// typed field, listed here, and the walk continues.
    ///
    /// **Recorded only when the field's value was actually lost** (`DEC-015`,
    /// `SPEC-009` AC4). `Orientation` is read from `IFD0` first and falls back
    /// to the sensor IFD when `IFD0` yields nothing; a well-formed value from
    /// either source means this field is *not* listed here, even if the
    /// OTHER source's read of the same tag errored. This is what keeps
    /// `DEC-014`'s oracle exemption sound: a tag named here is a tag whose
    /// value this reader genuinely does not have, never a tag it recovered
    /// from a second source.
    pub malformed_tags: Vec<u16>,
}

impl Sensor {
    /// A blank `Sensor` for the crate's own integration tests and examples —
    /// **dev-only**, compiled in solely under the `test-fixtures` cargo feature
    /// (`SPEC-054`, `DEC-049`; mirrors the `fuzzing` feature, `DEC-036`).
    ///
    /// `#[non_exhaustive]` stops the separate `tests/` crate from writing a
    /// `Sensor { .. }` literal, so fixtures start here and assign the public
    /// fields they exercise. Every field is a placeholder: a 0×0, 16-bit,
    /// one-sample, uncompressed `LinearRaw` plane with every optional tag
    /// absent. The published crate (default features) does not contain it.
    #[cfg(feature = "test-fixtures")]
    #[doc(hidden)]
    pub fn test_fixture() -> Sensor {
        Sensor {
            ifd_index: 0,
            width: 0,
            height: 0,
            bits_per_sample: 16,
            samples_per_pixel: 1,
            photometric: 34892,
            compression: Compression::Uncompressed,
            rows_per_strip: None,
            strip_offsets: Vec::new(),
            strip_byte_counts: Vec::new(),
            tile_width: None,
            tile_length: None,
            tile_offsets: Vec::new(),
            tile_byte_counts: Vec::new(),
            black_level: None,
            white_level: None,
            black_level_repeat_dim: None,
            active_area: None,
            masked_areas: Vec::new(),
            default_crop_origin: None,
            default_crop_size: None,
            orientation: None,
            opcode_lists: [false, false, false],
            opcode_list_1: None,
            opcode_list_2: None,
            opcode_list_3: None,
            color_filter: None,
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
            black_levels: Vec::new(),
            black_levels_exact: Vec::new(),
            white_levels: Vec::new(),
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
            malformed_tags: Vec::new(),
        }
    }

    /// `BaselineExposure + BaselineExposureOffset`, in stops (`SPEC-132`,
    /// `DEC-110` item 7). Each present term is `num / den` in `f64`; an absent
    /// or malformed term counts as `0.0`, the DNG default. Two divisions and one
    /// addition, no fused multiply-add, so the result is the same on every
    /// target (`DEC-033`).
    ///
    /// irradiance applies neither tag and does not return the multiplier `2^ev`,
    /// which would need a transcendental that is not bit-identical across
    /// targets. A caller that wants the file's starting exposure passes it to
    /// the tone mapper:
    ///
    /// ```
    /// # fn starting_exposure(sensor: &irradiance::ifd::Sensor, user_ev: f64) {
    /// let ev = sensor.baseline_exposure_ev() + user_ev;
    /// let mut options = irradiance::tone::ToneMapOptions::default();
    /// options.exposure = 2f64.powf(ev);
    /// # let _ = options;
    /// # }
    /// ```
    ///
    /// [`crate::tone::ToneMapOptions::exposure`] accepts `2^-24..=2^24`, so a
    /// total beyond ±24 stops is refused by the tone mapper with
    /// [`crate::Error::InvalidToneMapExposure`], not by this read.
    pub fn baseline_exposure_ev(&self) -> f64 {
        // Two IEEE divisions and one addition, in this order (DEC-033).
        let stops =
            |term: Option<Rational>| term.map_or(0.0, |r| f64::from(r.num) / f64::from(r.den));
        stops(self.baseline_exposure) + stops(self.baseline_exposure_offset)
    }

    /// Reject a plane this library cannot unpack, with the code in the error.
    ///
    /// Three of the seven corpus files are compressed (two JPEG, one Pentax
    /// PEF) and this is what makes their rejection *clean* — a typed error
    /// naming the compression, not a decode attempt and not a panic.
    pub fn require_uncompressed(&self) -> Result<(), Error> {
        match self.compression {
            Compression::Uncompressed => Ok(()),
            other => Err(Error::UnsupportedCompression {
                compression: other.code(),
            }),
        }
    }

    /// The layer-0 oracle: `width × height × bits_per_sample`, in **bits**.
    ///
    /// This is the UNPADDED product. Every uncompressed row starts on a byte
    /// (TIFF 6.0 §3, `DEC-097`), so it equals the strip bytes × 8 only when a
    /// row is whole bytes (`width × bits_per_sample % 8 == 0`, every held
    /// file); otherwise each row adds its padding bits. That equality is the
    /// check `AGENTS.md` §12 bar 3 calls free,
    /// because it needs no oracle tooling, no corpus and no network. Returned
    /// in bits, not bytes, so that this module states the invariant without
    /// pre-empting `DEC-008`'s two-path (`bits % 8`) rule, which is STAGE-002's
    /// to make.
    pub fn packed_bits(&self) -> Result<u64, Error> {
        u64::from(self.width)
            .checked_mul(u64::from(self.height))
            .and_then(|px| px.checked_mul(u64::from(self.bits_per_sample)))
            .ok_or(Error::ValueOverflow {
                tag: TAG_IMAGE_WIDTH,
            })
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// The container
// ─────────────────────────────────────────────────────────────────────────────

/// A parsed TIFF container: every IFD reachable from IFD0, flattened.
///
/// Borrows the input; nothing is copied out of it except the 12-byte entry
/// headers. `SPEC-003` scope: the walk and the tags, never the strip.
#[derive(Debug, Clone)]
pub struct Container<'a> {
    data: &'a [u8],
    byte_order: ByteOrder,
    ifd0_offset: u32,
    ifds: Vec<Ifd>,
}

/// The outcome of testing one IFD against the sensor-selection rule
/// (`NewSubfileType == 0 && PhotometricInterpretation == 34892 (LinearRaw) &&
/// SamplesPerPixel == 1`, see [`Container::is_sensor_ifd`]).
///
/// Not a `Result`: a malformed identifying tag is not an *error* to a caller
/// scanning every IFD for the plane, it is a **third possible answer**,
/// distinct from "no". Coercing it into [`SensorMatch::No`] would silently
/// hide a real plane behind a bad tag if the IFD in question is, in fact, the
/// sensor IFD — the obvious-looking fix `DEC-012` and `SPEC-004`'s FU-11 both
/// reject.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SensorMatch {
    /// This IFD matches the rule.
    Yes,
    /// This IFD does not match the rule — a confident negative.
    No,
    /// One of the three identifying tags could not be read. This IFD's
    /// identity is *unknown*, not "not the sensor". Carries the tag that
    /// failed.
    Unreadable(u16),
}

// ─────────────────────────────────────────────────────────────────────────────
// Previews — SPEC-062, DEC-057
// ─────────────────────────────────────────────────────────────────────────────

/// `JPEGInterchangeFormat` (TIFF 6.0 §22): an old-style JPEG preview's byte
/// offset. Only its presence is read, to refuse such a preview by name.
const TAG_JPEG_INTERCHANGE_FORMAT: u16 = 513;

/// `NewSubfileType` of a reduced-resolution image (TIFF 6.0 §8, bit 0 alone).
const NST_PREVIEW: u32 = 1;

/// `NewSubfileType` of a DNG alternate preview (DNG 1.2+, `0x10001`).
const NST_ALTERNATE_PREVIEW: u32 = 65537;

/// Which kind of preview an IFD is, from its exact `NewSubfileType`
/// (`DEC-057`). `#[non_exhaustive]` (`DEC-052`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PreviewKind {
    /// `NewSubfileType == 1`: a reduced-resolution copy of the main image.
    Primary,
    /// `NewSubfileType == 65537` (`0x10001`): a DNG alternate preview.
    Alternate,
}

/// One embedded preview, as [`Container::previews`] finds it (`SPEC-062`,
/// `DEC-057`).
///
/// `bytes` is borrowed from the input given to [`Container::parse`] — never
/// copied — and is exactly the preview's encoded data. irradiance never
/// decodes it, and never checks that it is a valid JPEG; the caller does.
/// `#[non_exhaustive]` (`DEC-052`): fields may be added in a 0.2.x release.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Preview<'a> {
    /// Index of this IFD in [`Container::ifds`].
    pub ifd_index: usize,
    /// Primary or alternate, from `NewSubfileType`.
    pub kind: PreviewKind,
    /// `ImageWidth`.
    pub width: u32,
    /// `ImageLength`.
    pub height: u32,
    /// `Compression`; absent means [`Compression::Uncompressed`] (TIFF 6.0's
    /// default, 1). `7` is baseline JPEG here, not the lossless SOF-3 a
    /// sensor plane uses.
    pub compression: Compression,
    /// `PhotometricInterpretation`, or `None` when the tag is absent.
    pub photometric: Option<u32>,
    /// `SamplesPerPixel`; absent means 1.
    pub samples_per_pixel: u32,
    /// The first `BitsPerSample` value, or `None` when the tag is absent.
    pub bits_per_sample: Option<u32>,
    /// File offset of `bytes[0]`.
    pub offset: u32,
    /// The preview's bytes: one slice of the caller's input.
    pub bytes: &'a [u8],
}

/// The iterator [`Container::previews`] returns: one `Result` per preview IFD,
/// in walk order. A bad preview is an `Err` item and iteration continues with
/// the next IFD; it never yields more items than there are IFDs. Allocates
/// nothing.
#[derive(Debug, Clone)]
pub struct Previews<'c, 'a> {
    container: &'c Container<'a>,
    next: usize,
}

impl<'a> Iterator for Previews<'_, 'a> {
    type Item = Result<Preview<'a>, Error>;

    fn next(&mut self) -> Option<Self::Item> {
        while let Some(ifd) = self.container.ifds.get(self.next) {
            let index = self.next;
            // `index < ifds.len() <= MAX_IFDS`, so this never saturates.
            self.next = index.saturating_add(1);
            match self.container.preview_kind(ifd) {
                Ok(None) => continue,
                Ok(Some(kind)) => return Some(self.container.preview_at(index, ifd, kind)),
                Err(e) => return Some(Err(e)),
            }
        }
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, Some(self.container.ifds.len().saturating_sub(self.next)))
    }
}

impl<'a> Container<'a> {
    /// Parse the header and walk every IFD reachable from IFD0.
    ///
    /// Depth-first: an IFD is recorded, then its `SubIFDs` are walked, then the
    /// chain continues. Fails with a typed [`Error`] on a bad header, a
    /// truncated read, a cycle, or a walk that exceeds [`MAX_IFD_DEPTH`] or
    /// [`MAX_IFDS`], or whose entry tables together declare more bytes than
    /// the file holds ([`Error::IfdTableBytesExceedFile`], `DEC-046`).
    pub fn parse(data: &'a [u8]) -> Result<Container<'a>, Error> {
        let mark: [u8; 2] = data
            .get(0..2)
            .ok_or(Error::Truncated { at: 0, len: 8 })?
            .try_into()
            .map_err(|_| Error::Truncated { at: 0, len: 8 })?;
        let byte_order = match &mark {
            b"II" => ByteOrder::Little,
            b"MM" => ByteOrder::Big,
            _ => return Err(Error::NotTiff { mark }),
        };

        let version = read_u16(data, 2, byte_order)?;
        if version != TIFF_VERSION {
            return Err(Error::UnsupportedTiffVersion { version });
        }
        let ifd0_offset = read_u32(data, 4, byte_order)?;

        let mut container = Container {
            data,
            byte_order,
            ifd0_offset,
            ifds: Vec::new(),
        };
        let mut visited: Vec<u32> = Vec::new();
        // DEC-046: running total of every walked IFD's entry-table bytes.
        let mut table_bytes: u64 = 0;
        container.walk_chain(ifd0_offset, 0, None, &mut visited, &mut table_bytes)?;
        Ok(container)
    }

    /// The container's byte order.
    pub fn byte_order(&self) -> ByteOrder {
        self.byte_order
    }

    /// Offset of IFD0, as the header declared it.
    pub fn ifd0_offset(&self) -> u32 {
        self.ifd0_offset
    }

    /// Every IFD walked, in depth-first order. IFD0 is first.
    pub fn ifds(&self) -> &[Ifd] {
        &self.ifds
    }

    /// IFD0 — present whenever [`Container::parse`] succeeded with a non-zero
    /// IFD0 offset.
    pub fn ifd0(&self) -> Option<&Ifd> {
        self.ifds.first()
    }

    // ── the walk ────────────────────────────────────────────────────────────

    /// Walk one IFD chain, recursing into each IFD's `SubIFDs`.
    ///
    /// Recursion is bounded by [`MAX_IFD_DEPTH`], so native stack depth is
    /// bounded too; the chain itself is iterative because chains are long and
    /// their length is attacker-chosen.
    fn walk_chain(
        &mut self,
        start: u32,
        depth: u32,
        parent: Option<usize>,
        visited: &mut Vec<u32>,
        table_bytes: &mut u64,
    ) -> Result<(), Error> {
        if depth > MAX_IFD_DEPTH {
            return Err(Error::IfdDepthExceeded {
                limit: MAX_IFD_DEPTH,
            });
        }

        let mut offset = start;
        while offset != 0 {
            // Cycle guard. `visited` spans the whole walk, not just this
            // chain, so a SubIFD pointing back at IFD0 is caught too.
            if visited.contains(&offset) {
                return Err(Error::CyclicIfd { offset });
            }
            visited.push(offset);

            if self.ifds.len() >= MAX_IFDS {
                return Err(Error::TooManyIfds { limit: MAX_IFDS });
            }

            let (entries, next) = self.read_ifd(offset, table_bytes)?;
            // Index this IFD will occupy — the parent link for its SubIFDs.
            let index = self.ifds.len();
            self.ifds.push(Ifd {
                offset,
                depth,
                parent,
                next,
                entries,
            });

            // Materialise the SubIFD offsets before recursing: the Vec ends
            // the borrow of `self.ifds`, which the recursive call mutates.
            let subs = self.sub_ifd_offsets_of_last()?;
            for sub in subs {
                self.walk_chain(
                    sub,
                    depth.saturating_add(1),
                    Some(index),
                    visited,
                    table_bytes,
                )?;
            }

            offset = next;
        }
        Ok(())
    }

    /// Read the entry table at `offset` and the chain pointer after it.
    ///
    /// `table_bytes` is the walk's running total of entry-table bytes
    /// (`DEC-046`); this IFD's `count × 12` is added to it, and the read is
    /// refused before anything is allocated if the total passes the file
    /// length.
    fn read_ifd(&self, offset: u32, table_bytes: &mut u64) -> Result<(Vec<Entry>, u32), Error> {
        let at = offset_to_usize(offset)?;
        let count = read_u16(self.data, at, self.byte_order)?;

        let entries_at = at.checked_add(2).ok_or(Error::Truncated { at, len: 2 })?;
        let table_len = usize::from(count)
            .checked_mul(ENTRY_SIZE)
            .ok_or(Error::Truncated {
                at: entries_at,
                len: ENTRY_SIZE,
            })?;
        let entries_end = entries_at.checked_add(table_len).ok_or(Error::Truncated {
            at: entries_at,
            len: table_len,
        })?;
        let table = self
            .data
            .get(entries_at..entries_end)
            .ok_or(Error::Truncated {
                at: entries_at,
                len: table_len,
            })?;

        // DEC-046 — the aggregate entry-table byte guard (pre-0.2.0 review
        // finding #1). Each table is already known to lie inside the file, but
        // tables at DISTINCT offsets may overlap the same bytes, so without
        // this a small file could make the walk parse millions of entries.
        // Well-formed tables are disjoint and so sum to at most the file
        // length; overlap only inflates the total. Checked after the bounds
        // check above (so a single over-long table still reports `Truncated`)
        // and before the allocation below (so an over-budget IFD allocates
        // nothing). An overflowing total saturates and is rejected too.
        let file_len = u64::try_from(self.data.len()).unwrap_or(u64::MAX);
        *table_bytes = u64::try_from(table_len)
            .ok()
            .and_then(|len| table_bytes.checked_add(len))
            .unwrap_or(u64::MAX);
        if *table_bytes > file_len {
            return Err(Error::IfdTableBytesExceedFile {
                declared: *table_bytes,
                file_len: self.data.len(),
            });
        }

        let mut entries = Vec::with_capacity(usize::from(count));
        // `as_chunks` rather than `chunks_exact`: it yields `&[u8; ENTRY_SIZE]`,
        // so the length is a type-level fact rather than a runtime one.
        for chunk in table.as_chunks::<ENTRY_SIZE>().0 {
            entries.push(Entry::parse(chunk, self.byte_order)?);
        }

        let next = read_u32(self.data, entries_end, self.byte_order)?;
        Ok((entries, next))
    }

    /// The `SubIFDs` offsets of the IFD just pushed, or an empty Vec.
    ///
    /// Reads `last()` rather than an index so there is no lookup that could
    /// fail and no unrelated error variant standing in for "impossible".
    ///
    /// See `DEC-012`: this is the **walk**-phase, and deliberately strict — a
    /// malformed `SubIFDs` entry is fatal to the whole container, unlike
    /// `array()`'s tag-level tolerance below.
    fn sub_ifd_offsets_of_last(&self) -> Result<Vec<u32>, Error> {
        match self.ifds.last().and_then(|ifd| ifd.entry(TAG_SUB_IFDS)) {
            None => Ok(Vec::new()),
            Some(entry) => self.uints(entry),
        }
    }

    // ── payloads ────────────────────────────────────────────────────────────

    /// The raw payload bytes of an entry.
    ///
    /// Inline when `count × sizeof(type) <= 4`, otherwise the bytes at the
    /// offset the entry carries — bounds-checked against the whole buffer.
    /// This is the one place the hostile product is computed, and it is
    /// computed in `u64` and `checked_mul`.
    pub fn payload<'s>(&'s self, entry: &'s Entry) -> Result<&'s [u8], Error> {
        let size = type_size(entry.field_type).ok_or(Error::UnexpectedFieldType {
            tag: entry.tag,
            field_type: entry.field_type,
        })?;
        let len_u64 = u64::from(entry.count)
            .checked_mul(size)
            .ok_or(Error::ValueOverflow { tag: entry.tag })?;
        let len = usize::try_from(len_u64).map_err(|_| Error::ValueOverflow { tag: entry.tag })?;

        if len <= 4 {
            // Fits in the entry itself (TIFF 6.0 §2, "Value/Offset").
            entry
                .value
                .get(..len)
                .ok_or(Error::ValueOverflow { tag: entry.tag })
        } else {
            let at = offset_to_usize(self.byte_order.u32(entry.value))?;
            let end = at.checked_add(len).ok_or(Error::Truncated { at, len })?;
            self.data.get(at..end).ok_or(Error::Truncated { at, len })
        }
    }

    /// An entry's values widened to `u32`.
    ///
    /// Handles `BYTE`, `SHORT`, `LONG`, `IFD`, `UNDEFINED` and `RATIONAL` —
    /// every DNG tag PROJ-001 reads. The signed types and `ASCII` remain
    /// unimplemented, still absent by design; asking for one here is a typed
    /// [`Error::UnexpectedFieldType`] rather than a silent zero. A `RATIONAL`
    /// whose shape is malformed (zero denominator, non-integral ratio) is
    /// [`Error::MalformedRationalValue`] — `SPEC-007`, `SPEC-004` FU-17.
    pub fn uints(&self, entry: &Entry) -> Result<Vec<u32>, Error> {
        // The field type is a property of the entry, so it is checked before
        // the buffer is touched: otherwise a RATIONAL that also happens to
        // point out of bounds reports `Truncated` and hides the real problem.
        //
        // RATIONAL's acceptance is gated PER-TAG, ahead of the general match
        // below — see [`is_structural_tag`] for why (`SPEC-007/FU-4`).
        if entry.field_type == TYPE_RATIONAL && is_structural_tag(entry.tag) {
            return Err(Error::UnexpectedFieldType {
                tag: entry.tag,
                field_type: entry.field_type,
            });
        }
        match entry.field_type {
            TYPE_BYTE | TYPE_UNDEFINED | TYPE_SHORT | TYPE_LONG | TYPE_IFD | TYPE_RATIONAL => {}
            other => {
                return Err(Error::UnexpectedFieldType {
                    tag: entry.tag,
                    field_type: other,
                })
            }
        }

        let count =
            usize::try_from(entry.count).map_err(|_| Error::ValueOverflow { tag: entry.tag })?;
        if count > MAX_TAG_VALUES {
            return Err(Error::TagTooLarge {
                tag: entry.tag,
                count: entry.count,
                limit: MAX_TAG_VALUES,
            });
        }

        let bytes = self.payload(entry)?;
        let mut out = Vec::with_capacity(count);
        match entry.field_type {
            TYPE_BYTE | TYPE_UNDEFINED => {
                for b in bytes {
                    out.push(u32::from(*b));
                }
            }
            TYPE_SHORT => {
                // `as_chunks` yields `&[u8; 2]`, so the `try_into` that could
                // never fail is gone rather than merely unreachable.
                for chunk in bytes.as_chunks::<2>().0 {
                    out.push(u32::from(self.byte_order.u16(*chunk)));
                }
            }
            TYPE_LONG | TYPE_IFD => {
                for chunk in bytes.as_chunks::<4>().0 {
                    out.push(self.byte_order.u32(*chunk));
                }
            }
            TYPE_RATIONAL => {
                // TIFF 6.0 §2: two LONGs, numerator then denominator. Reading
                // this correctly (rather than just refusing it) is what
                // closes `SPEC-004`'s FU-17 for the well-formed case.
                for chunk in bytes.as_chunks::<8>().0 {
                    // Destructured, not indexed: `as_chunks` makes the eight
                    // bytes a type-level fact, so the two `get(..)?` +
                    // `try_into()?` pairs that could never fail are gone.
                    let [n0, n1, n2, n3, d0, d1, d2, d3] = *chunk;
                    let num_bytes: [u8; 4] = [n0, n1, n2, n3];
                    let den_bytes: [u8; 4] = [d0, d1, d2, d3];
                    let numerator = self.byte_order.u32(num_bytes);
                    let denominator = self.byte_order.u32(den_bytes);
                    // `checked_div`/`checked_rem` both report zero
                    // denominator as `None`, so that shape and a
                    // non-integral ratio are the same malformed-value error.
                    match (
                        numerator.checked_div(denominator),
                        numerator.checked_rem(denominator),
                    ) {
                        (Some(value), Some(0)) => out.push(value),
                        _ => {
                            return Err(Error::MalformedRationalValue {
                                tag: entry.tag,
                                numerator,
                                denominator,
                            })
                        }
                    }
                }
            }
            // Unreachable given the guard above, and kept because the match
            // must stay total if a type is ever added to one arm and not the
            // other.
            other => {
                return Err(Error::UnexpectedFieldType {
                    tag: entry.tag,
                    field_type: other,
                })
            }
        }
        Ok(out)
    }

    /// An entry's values as signed/fractional [`Rational`]s — the reader the
    /// colour matrices need, parallel to [`Container::uints`] and leaving it
    /// untouched (`SPEC-026`).
    ///
    /// Accepts `SRATIONAL` (type 10, two `SLONG`s) and fractional `RATIONAL`
    /// (type 5, two `LONG`s). A `RATIONAL`'s unsigned `LONG` numerator or
    /// denominator is narrowed with `i32::try_from`; a value past `i32::MAX` is
    /// [`Error::RationalValueOutOfRange`], never a silent wrap. Any other field
    /// type is [`Error::UnexpectedFieldType`].
    ///
    /// Same bounds discipline as [`Container::uints`]/[`Container::payload`]:
    /// `count` is capped by [`MAX_TAG_VALUES`], the payload is read
    /// bounds-checked, and the 8-byte values are taken with `as_chunks::<8>` so
    /// the width is a type-level fact. Unlike `uints`, a **zero denominator is
    /// kept verbatim** — these values are never divided here, so `0/0` is a
    /// [`Rational`] this returns and the oracle's cross-multiply then judges; a
    /// malformed *shape* (wrong byte length / wrong type) is the `Err`.
    pub fn rationals(&self, entry: &Entry) -> Result<Vec<Rational>, Error> {
        // Type is a property of the entry, checked before the buffer is
        // touched — same ordering reason as `uints`.
        match entry.field_type {
            TYPE_SRATIONAL | TYPE_RATIONAL => {}
            other => {
                return Err(Error::UnexpectedFieldType {
                    tag: entry.tag,
                    field_type: other,
                })
            }
        }

        let count =
            usize::try_from(entry.count).map_err(|_| Error::ValueOverflow { tag: entry.tag })?;
        if count > MAX_TAG_VALUES {
            return Err(Error::TagTooLarge {
                tag: entry.tag,
                count: entry.count,
                limit: MAX_TAG_VALUES,
            });
        }

        let bytes = self.payload(entry)?;
        let mut out = Vec::with_capacity(count);
        for chunk in bytes.as_chunks::<8>().0 {
            // Destructured, not indexed: `as_chunks` makes the eight bytes a
            // type-level fact, so no fallible `get`/`try_into` is needed.
            let [n0, n1, n2, n3, d0, d1, d2, d3] = *chunk;
            let num_bytes: [u8; 4] = [n0, n1, n2, n3];
            let den_bytes: [u8; 4] = [d0, d1, d2, d3];
            let (num, den) = match entry.field_type {
                TYPE_SRATIONAL => (
                    self.byte_order.i32(num_bytes),
                    self.byte_order.i32(den_bytes),
                ),
                // TYPE_RATIONAL: unsigned LONGs, narrowed without wrapping.
                _ => {
                    let num_u = self.byte_order.u32(num_bytes);
                    let den_u = self.byte_order.u32(den_bytes);
                    let num = i32::try_from(num_u).map_err(|_| Error::RationalValueOutOfRange {
                        tag: entry.tag,
                        value: num_u,
                    })?;
                    let den = i32::try_from(den_u).map_err(|_| Error::RationalValueOutOfRange {
                        tag: entry.tag,
                        value: den_u,
                    })?;
                    (num, den)
                }
            };
            out.push(Rational { num, den });
        }
        Ok(out)
    }

    /// An entry's `DOUBLE` values, each built from its 8 bytes in the file's
    /// byte order with `f64::from_bits` (`SPEC-132`, `DEC-110` item 9). No
    /// float arithmetic happens here, so NaN payloads and signed zeros come
    /// back bit for bit.
    ///
    /// The type is checked before the payload is touched, the count is capped
    /// by [`MAX_TAG_VALUES`], and the payload is read through the
    /// bounds-checked [`Container::payload`]. Any other field type is
    /// [`Error::UnexpectedFieldType`].
    pub(crate) fn doubles(&self, entry: &Entry) -> Result<Vec<f64>, Error> {
        if entry.field_type != TYPE_DOUBLE {
            return Err(Error::UnexpectedFieldType {
                tag: entry.tag,
                field_type: entry.field_type,
            });
        }
        let count =
            usize::try_from(entry.count).map_err(|_| Error::ValueOverflow { tag: entry.tag })?;
        if count > MAX_TAG_VALUES {
            return Err(Error::TagTooLarge {
                tag: entry.tag,
                count: entry.count,
                limit: MAX_TAG_VALUES,
            });
        }
        let bytes = self.payload(entry)?;
        Ok(bytes
            .as_chunks::<8>()
            .0
            .iter()
            .map(|chunk| f64::from_bits(self.byte_order.u64(*chunk)))
            .collect())
    }

    /// First value of `tag` in `ifd`, or `None` when the tag is absent.
    ///
    /// A present tag with a count of zero is also `Ok(None)` here; the sensor
    /// reader uses its own count-aware read, which treats it as malformed
    /// (`DEC-078` §7).
    pub fn scalar(&self, ifd: &Ifd, tag: u16) -> Result<Option<u32>, Error> {
        match ifd.entry(tag) {
            None => Ok(None),
            Some(entry) => Ok(self.uints(entry)?.first().copied()),
        }
    }

    /// First value of `tag` in `ifd`, or [`Error::MissingTag`].
    pub fn required_scalar(&self, ifd: &Ifd, tag: u16) -> Result<u32, Error> {
        self.scalar(ifd, tag)?.ok_or(Error::MissingTag { tag })
    }

    /// The `i`-th value of `entry`, widened to `u32`, **without allocating**
    /// (`SPEC-062`, `DEC-057`): `Ok(None)` when `i` is past the entry's count.
    ///
    /// The allocation-free sibling of [`Container::uints`], with the same
    /// error variants for the same faults: the `MAX_TAG_VALUES` bound, the
    /// whole payload bounds-checked through [`Container::payload`], and
    /// [`Error::UnexpectedFieldType`] for a type it does not read. It reads
    /// `BYTE`, `UNDEFINED`, `SHORT`, `LONG` and `IFD`. `RATIONAL` is refused:
    /// every tag the preview path reads is structural, where `uints` refuses it
    /// too.
    pub(crate) fn uint_at(&self, entry: &Entry, i: usize) -> Result<Option<u32>, Error> {
        let size: usize = match entry.field_type {
            TYPE_BYTE | TYPE_UNDEFINED => 1,
            TYPE_SHORT => 2,
            TYPE_LONG | TYPE_IFD => 4,
            other => {
                return Err(Error::UnexpectedFieldType {
                    tag: entry.tag,
                    field_type: other,
                })
            }
        };
        let count =
            usize::try_from(entry.count).map_err(|_| Error::ValueOverflow { tag: entry.tag })?;
        if count > MAX_TAG_VALUES {
            return Err(Error::TagTooLarge {
                tag: entry.tag,
                count: entry.count,
                limit: MAX_TAG_VALUES,
            });
        }
        let bytes = self.payload(entry)?;
        let Some(start) = i.checked_mul(size) else {
            return Ok(None);
        };
        let Some(end) = start.checked_add(size) else {
            return Ok(None);
        };
        let Some(chunk) = bytes.get(start..end) else {
            return Ok(None);
        };
        Ok(match size {
            1 => chunk.first().map(|b| u32::from(*b)),
            2 => <[u8; 2]>::try_from(chunk)
                .ok()
                .map(|b| u32::from(self.byte_order.u16(b))),
            _ => <[u8; 4]>::try_from(chunk)
                .ok()
                .map(|b| self.byte_order.u32(b)),
        })
    }

    /// First value of `tag` in `ifd` through [`Container::uint_at`]: the
    /// allocation-free [`Container::scalar`]. `None` when the tag is absent or
    /// has no values.
    fn first_uint(&self, ifd: &Ifd, tag: u16) -> Result<Option<u32>, Error> {
        match ifd.entry(tag) {
            None => Ok(None),
            Some(entry) => self.uint_at(entry, 0),
        }
    }

    /// All values of `tag` in `ifd`, or an empty Vec when absent.
    pub fn values(&self, ifd: &Ifd, tag: u16) -> Result<Vec<u32>, Error> {
        match ifd.entry(tag) {
            None => Ok(Vec::new()),
            Some(entry) => self.uints(entry),
        }
    }

    /// A tag whose DNG shape is a fixed-length array.
    ///
    /// Present-but-wrong-length is **not** an error: the tag is dropped and its
    /// number is pushed to `malformed`. That is what keeps the Pentax's
    /// one-element `BlackLevelRepeatDim` from costing the whole file.
    ///
    /// See `DEC-012`: this is the **interpret**-phase tolerance — a malformed
    /// *optional* tag costs that tag alone, never the container.
    fn array<const N: usize>(
        &self,
        ifd: &Ifd,
        tag: u16,
        malformed: &mut Vec<u16>,
    ) -> Result<Option<[u32; N]>, Error> {
        let Some(entry) = ifd.entry(tag) else {
            return Ok(None);
        };
        let values = self.uints(entry)?;
        if values.len() != N {
            malformed.push(tag);
            return Ok(None);
        }
        let mut out = [0u32; N];
        for (slot, value) in out.iter_mut().zip(values.iter()) {
            *slot = *value;
        }
        Ok(Some(out))
    }

    /// `BlackLevel`'s values as `(rounded, exact)` (`SPEC-075`, `DEC-068` §1).
    ///
    /// SHORT and LONG read through [`Container::uints`], exact already, so
    /// `exact` is empty. A `RATIONAL` reads through [`Container::rationals`]
    /// and each value is rounded to nearest by [`round_rational`]; `exact`
    /// keeps the values as written. A zero denominator is
    /// [`Error::MalformedRationalValue`], so the caller costs the whole tag.
    ///
    /// The one fallback: a `RATIONAL` whose numerator or denominator exceeds
    /// `i32::MAX` cannot be held as a [`Rational`]. It takes the integral
    /// [`Container::uints`] read this tag had before `DEC-068`, so such a file
    /// reads exactly as it did, with `exact` empty.
    fn black_level_values(&self, entry: &Entry) -> Result<(Vec<u32>, Vec<Rational>), Error> {
        if entry.field_type != TYPE_RATIONAL {
            return Ok((self.uints(entry)?, Vec::new()));
        }
        let exact = match self.rationals(entry) {
            Ok(exact) => exact,
            Err(Error::RationalValueOutOfRange { .. }) => {
                return Ok((self.uints(entry)?, Vec::new()));
            }
            Err(other) => return Err(other),
        };
        let mut rounded = Vec::with_capacity(exact.len());
        for value in &exact {
            let Some(nearest) = round_rational(*value) else {
                return Err(Error::MalformedRationalValue {
                    tag: entry.tag,
                    numerator: u32::try_from(value.num).unwrap_or_default(),
                    denominator: u32::try_from(value.den).unwrap_or_default(),
                });
            };
            rounded.push(nearest);
        }
        Ok((rounded, exact))
    }

    /// `MaskedAreas` from `ifd`, verbatim and in file order (`SPEC-075`,
    /// `DEC-068` §3). Interpretation-class (`DEC-012`): absent is empty and
    /// not recorded; a malformed tag is empty and pushes
    /// [`TAG_MASKED_AREAS`] to `malformed` once. Malformed is a type other
    /// than SHORT or LONG, a count of 0 or not a multiple of 4, more than
    /// [`MAX_MASKED_AREAS`] rectangles, an empty rectangle (`top ≥ bottom` or
    /// `left ≥ right`), or one reaching past `width` or `height`. Never
    /// fails the read.
    ///
    /// The count is checked against the cap **before** any allocation, so the
    /// read allocates at most `4 × MAX_MASKED_AREAS` values.
    fn masked_areas(
        &self,
        ifd: &Ifd,
        width: u32,
        height: u32,
        malformed: &mut Vec<u16>,
    ) -> Vec<ActiveArea> {
        let Some(entry) = ifd.entry(TAG_MASKED_AREAS) else {
            return Vec::new();
        };
        match self.read_masked_areas(entry, width, height) {
            Some(areas) => areas,
            None => {
                malformed.push(TAG_MASKED_AREAS);
                Vec::new()
            }
        }
    }

    /// [`Container::masked_areas`]' read of a present entry: `None` when the
    /// tag is malformed in any of the ways listed there.
    fn read_masked_areas(&self, entry: &Entry, width: u32, height: u32) -> Option<Vec<ActiveArea>> {
        if !matches!(entry.field_type, TYPE_SHORT | TYPE_LONG) {
            return None;
        }
        let count = usize::try_from(entry.count).ok()?;
        let max_values = MAX_MASKED_AREAS.checked_mul(4)?;
        if count == 0 || count.checked_rem(4)? != 0 || count > max_values {
            return None;
        }
        let values = self.uints(entry).ok()?;
        let (rectangles, rest) = values.as_chunks::<4>();
        if !rest.is_empty() {
            return None;
        }
        let mut areas = Vec::with_capacity(rectangles.len());
        for &[top, left, bottom, right] in rectangles {
            if top >= bottom || left >= right || bottom > height || right > width {
                return None;
            }
            areas.push(ActiveArea {
                top,
                left,
                bottom,
                right,
            });
        }
        Some(areas)
    }

    /// A CFA byte-index tag (`CFAPattern`, `CFAPlaneColor`) as its raw DNG
    /// colour-index bytes, or `None` when absent (`SPEC-024`).
    ///
    /// These tags are `BYTE`/`UNDEFINED` (TIFF/EP + DNG 1.x); any other field
    /// type is a malformed tag, reported honestly as `Err` so the interpretation
    /// caller can cost the field (`DEC-012`), the same contract `array()` keeps.
    /// Delegates to [`Container::uints`] for the `MAX_TAG_VALUES` bound and the
    /// bounds-checked payload read; the narrowing to `u8` is lossless because
    /// `BYTE`/`UNDEFINED` values are `0..=255` by construction there.
    fn cfa_bytes(&self, ifd: &Ifd, tag: u16) -> Result<Option<Vec<u8>>, Error> {
        let Some(entry) = ifd.entry(tag) else {
            return Ok(None);
        };
        match entry.field_type {
            TYPE_BYTE | TYPE_UNDEFINED => {}
            other => {
                return Err(Error::UnexpectedFieldType {
                    tag: entry.tag,
                    field_type: other,
                })
            }
        }
        let bytes = self
            .uints(entry)?
            .into_iter()
            .map(|v| u8::try_from(v).unwrap_or_default())
            .collect();
        Ok(Some(bytes))
    }

    // ── previews (SPEC-062, DEC-057) ─────────────────────────────────────────

    /// Every embedded preview, as one zero-copy slice each (`SPEC-062`,
    /// `DEC-057`).
    ///
    /// An IFD is a preview **only** when its `NewSubfileType` is exactly `1`
    /// ([`PreviewKind::Primary`]) or `65537` ([`PreviewKind::Alternate`]). An
    /// absent `NewSubfileType` is `0`, the main image. Masks, depth maps and
    /// every other value are not previews, whatever their bits, and size is
    /// never used — so the sensor plane is never reported.
    ///
    /// Each item is a `Result`: a preview whose layout cannot be returned as
    /// one slice (tiled, `JPEGInterchangeFormat`, non-contiguous strips), whose
    /// strip table is missing or inconsistent, whose range is outside the
    /// input, or whose `NewSubfileType` cannot be read (`DEC-012`) is an `Err`
    /// item, and iteration continues with the next IFD: one broken thumbnail
    /// never hides a good full-size preview. Several strips are returned as one
    /// slice when each starts exactly where the previous one ends.
    ///
    /// Allocates nothing. irradiance does no I/O; the caller reads the file:
    ///
    /// ```no_run
    /// let data = std::fs::read("photo.dng")?;
    /// let container = irradiance::ifd::Container::parse(&data)?;
    /// for preview in container.previews() {
    ///     match preview {
    ///         Ok(p) => println!(
    ///             "IFD {}: {}x{} {:?}, {} bytes at offset {}",
    ///             p.ifd_index,
    ///             p.width,
    ///             p.height,
    ///             p.compression,
    ///             p.bytes.len(),
    ///             p.offset
    ///         ),
    ///         Err(e) => eprintln!("skipped a preview: {e}"),
    ///     }
    /// }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn previews(&self) -> Previews<'_, 'a> {
        Previews {
            container: self,
            next: 0,
        }
    }

    /// `Some(kind)` when `ifd`'s `NewSubfileType` is exactly 1 or 65537,
    /// `None` for any other value or when it is absent, and `Err` when it is
    /// present but unreadable — unknown is not no (`DEC-012`).
    fn preview_kind(&self, ifd: &Ifd) -> Result<Option<PreviewKind>, Error> {
        let nst = self.first_uint(ifd, TAG_NEW_SUBFILE_TYPE)?.unwrap_or(0);
        let kind = match nst {
            NST_PREVIEW => PreviewKind::Primary,
            NST_ALTERNATE_PREVIEW => PreviewKind::Alternate,
            _ => return Ok(None),
        };
        Ok(Some(kind))
    }

    /// The preview in `ifd` (already selected as `kind`), or the first reason
    /// it cannot be returned — checked in `SPEC-062` §4's order.
    fn preview_at(&self, index: usize, ifd: &Ifd, kind: PreviewKind) -> Result<Preview<'a>, Error> {
        // 1–2. Layouts that are not one strip table.
        if ifd.has(TAG_TILE_OFFSETS) {
            return Err(Error::UnsupportedPreviewLayout {
                ifd_index: index,
                layout: crate::UnsupportedPreview::Tiled,
            });
        }
        let offsets = ifd.entry(TAG_STRIP_OFFSETS);
        let counts = ifd.entry(TAG_STRIP_BYTE_COUNTS);
        if offsets.is_none() && ifd.has(TAG_JPEG_INTERCHANGE_FORMAT) {
            return Err(Error::UnsupportedPreviewLayout {
                ifd_index: index,
                layout: crate::UnsupportedPreview::JpegInterchangeFormat,
            });
        }

        // 3. A usable strip table: both tags, equal and non-zero counts.
        let count_of = |entry: Option<&Entry>| -> Result<usize, Error> {
            entry.map_or(Ok(0), |e| {
                usize::try_from(e.count).map_err(|_| Error::ValueOverflow { tag: e.tag })
            })
        };
        let n_offsets = count_of(offsets)?;
        let n_counts = count_of(counts)?;
        let invalid = Error::InvalidPreviewLayout {
            ifd_index: index,
            strip_offsets: n_offsets,
            strip_byte_counts: n_counts,
        };
        let (Some(offsets), Some(counts)) = (offsets, counts) else {
            return Err(invalid);
        };
        if n_offsets != n_counts || n_offsets == 0 {
            return Err(invalid);
        }

        // 4. Walk the strips: each must start exactly where the previous one
        // ends. In u64, so lengths summing past u32 cannot wrap into a short,
        // in-bounds range. The loop's bound is the entry count, which
        // `uint_at` caps at MAX_TAG_VALUES and checks against the input.
        let value = |entry: &Entry, i: usize| -> Result<u32, Error> {
            self.uint_at(entry, i)?
                .ok_or(Error::ValueOverflow { tag: entry.tag })
        };
        let start = value(offsets, 0)?;
        let first_end = u64::from(start)
            .checked_add(u64::from(value(counts, 0)?))
            .ok_or(Error::ValueOverflow {
                tag: TAG_STRIP_BYTE_COUNTS,
            })?;
        let mut end = first_end;
        for i in 1..n_offsets {
            if u64::from(value(offsets, i)?) != end {
                return Err(Error::UnsupportedPreviewLayout {
                    ifd_index: index,
                    layout: crate::UnsupportedPreview::NonContiguousStrips,
                });
            }
            end = end
                .checked_add(u64::from(value(counts, i)?))
                .ok_or(Error::ValueOverflow {
                    tag: TAG_STRIP_BYTE_COUNTS,
                })?;
        }
        let strips_end = end;
        let total = strips_end
            .checked_sub(u64::from(start))
            .ok_or(Error::ValueOverflow {
                tag: TAG_STRIP_BYTE_COUNTS,
            })?;

        // 5. The range, inside the input. The slice is taken from `self.data`
        // directly (not through `payload`), so it borrows the input for 'a.
        let slice_start = start;
        let at = offset_to_usize(slice_start)?;
        let len = usize::try_from(total).map_err(|_| Error::OffsetOutOfRange { offset: start })?;
        let stop = at.checked_add(len).ok_or(Error::Truncated { at, len })?;
        let data: &'a [u8] = self.data;
        let bytes = data.get(at..stop).ok_or(Error::Truncated { at, len })?;

        // 6. The tags a caller needs to hand the bytes to a decoder.
        let width = self
            .first_uint(ifd, TAG_IMAGE_WIDTH)?
            .ok_or(Error::MissingTag {
                tag: TAG_IMAGE_WIDTH,
            })?;
        let height = self
            .first_uint(ifd, TAG_IMAGE_LENGTH)?
            .ok_or(Error::MissingTag {
                tag: TAG_IMAGE_LENGTH,
            })?;
        let compression = self
            .first_uint(ifd, TAG_COMPRESSION)?
            .map_or(Compression::Uncompressed, Compression::from_code);

        Ok(Preview {
            ifd_index: index,
            kind,
            width,
            height,
            compression,
            photometric: self.first_uint(ifd, TAG_PHOTOMETRIC)?,
            samples_per_pixel: self.first_uint(ifd, TAG_SAMPLES_PER_PIXEL)?.unwrap_or(1),
            bits_per_sample: self.first_uint(ifd, TAG_BITS_PER_SAMPLE)?,
            offset: start,
            bytes,
        })
    }

    // ── sensor selection ────────────────────────────────────────────────────

    /// Whether this IFD is the full-resolution sensor plane.
    ///
    /// `NewSubfileType == 0 && PhotometricInterpretation ∈ { 34892 (LinearRaw),
    /// 32803 (CFA) } && SamplesPerPixel == 1` — **never by largest dimensions**.
    /// A Leica Q2
    /// Monochrom DNG carries `SubIFD2`, a full-resolution *JPEG preview* only
    /// 56 px narrower than the plane (8368 against 8424), so a size heuristic
    /// is one firmware revision away from silently returning the preview
    /// (`docs/measured-q2m-dng.md`).
    ///
    /// Both defaults are TIFF 6.0's and both are load-bearing: a Pentax `.PEF`
    /// puts its plane in IFD0 and writes **no** `NewSubfileType` at all, so
    /// absent-means-0 is what finds it.
    ///
    /// Returns [`SensorMatch`], not `Result<bool, Error>` — see FU-11 below
    /// for why a `?`-shaped answer here was the defect, not the fix.
    ///
    /// Each identifying tag is read **and evaluated** before the next one is
    /// even read (`SPEC-004` FU-20): a readable tag that already disqualifies
    /// the IFD returns `No` immediately, rather than reading the remaining
    /// tags and reporting `Unreadable` for an IFD that was never a candidate
    /// in the first place. Reading all three unconditionally, then combining,
    /// was the bug — an IFD with `NewSubfileType == 1` (a preview) is a
    /// confident `No` even when its `Photometric` also happens to be
    /// malformed.
    pub fn is_sensor_ifd(&self, ifd: &Ifd) -> SensorMatch {
        let subfile_type = match self.scalar(ifd, TAG_NEW_SUBFILE_TYPE) {
            Ok(v) => v.unwrap_or(0),
            Err(_) => return SensorMatch::Unreadable(TAG_NEW_SUBFILE_TYPE),
        };
        if subfile_type != 0 {
            return SensorMatch::No;
        }

        let photometric = match self.scalar(ifd, TAG_PHOTOMETRIC) {
            Ok(v) => v,
            Err(_) => return SensorMatch::Unreadable(TAG_PHOTOMETRIC),
        };
        // `SPEC-024`: the gate now admits a Bayer mosaic (`CFA`, 32803) beside
        // the monochrome `LinearRaw` (34892). A mosaic is still ONE sample per
        // pixel — colour is encoded by position — so the `SamplesPerPixel == 1`
        // and `NewSubfileType == 0` checks below are unchanged.
        match photometric {
            Some(PHOTOMETRIC_LINEAR_RAW) | Some(PHOTOMETRIC_CFA) => {}
            _ => return SensorMatch::No,
        }

        let samples = match self.scalar(ifd, TAG_SAMPLES_PER_PIXEL) {
            Ok(v) => v.unwrap_or(1),
            Err(_) => return SensorMatch::Unreadable(TAG_SAMPLES_PER_PIXEL),
        };
        if samples == 1 {
            SensorMatch::Yes
        } else {
            SensorMatch::No
        }
    }

    /// Every IFD's outcome against [`Container::is_sensor_ifd`]: the matching
    /// indices, and every `(index, tag)` whose identity could not be
    /// determined at all.
    ///
    /// **FU-11.** `is_sensor_ifd` used to be `Result<bool, Error>`, and
    /// `sensor_candidates`/`sensor_ifd`/`sensor` each `?`-propagated it over
    /// *every* IFD — so a malformed identifying tag on a thumbnail aborted
    /// the scan before it ever reached the real sensor plane elsewhere in the
    /// same file. This is the one place that scan happens now: a malformed
    /// candidate is skipped and recorded here, never allowed to abort the
    /// loop, and the record is what lets [`Container::sensor`] say *why* when
    /// nothing is found instead of returning a bare [`Error::NoSensorIfd`]
    /// indistinguishable from "this file has no raw plane at all".
    fn scan_sensor(&self) -> (Vec<usize>, Vec<(usize, u16)>) {
        let mut matches = Vec::new();
        let mut unreadable = Vec::new();
        for (index, ifd) in self.ifds.iter().enumerate() {
            match self.is_sensor_ifd(ifd) {
                SensorMatch::Yes => matches.push(index),
                SensorMatch::No => {}
                SensorMatch::Unreadable(tag) => unreadable.push((index, tag)),
            }
        }
        (matches, unreadable)
    }

    /// [`Error::NoSensorIfd`] when nothing was skipped; the more specific
    /// [`Error::NoSensorIfdCandidatesMalformed`] when at least one candidate's
    /// identity could not be determined (FU-11).
    fn no_sensor_ifd_error(unreadable: Vec<(usize, u16)>) -> Error {
        if unreadable.is_empty() {
            Error::NoSensorIfd
        } else {
            Error::NoSensorIfdCandidatesMalformed {
                candidates: unreadable,
            }
        }
    }

    /// Indices of every IFD matching [`Container::is_sensor_ifd`].
    ///
    /// Exposed so a test can assert there is exactly **one** — a selection rule
    /// that happens to pick the right IFD because it picks the first of several
    /// is not the rule doing the work. Infallible: a malformed candidate is
    /// recorded, not surfaced as an error, here (FU-11) — see
    /// [`Container::sensor`] for where that record turns into one.
    pub fn sensor_candidates(&self) -> Vec<usize> {
        self.scan_sensor().0
    }

    /// The sensor IFD, or an error explaining why none was found (FU-11).
    pub fn sensor_ifd(&self) -> Result<&Ifd, Error> {
        let (matches, unreadable) = self.scan_sensor();
        match matches.first() {
            Some(&index) => self.ifds.get(index).ok_or(Error::NoSensorIfd),
            None => Err(Self::no_sensor_ifd_error(unreadable)),
        }
    }

    /// `DEC-012`'s amendment, applied at the one place it was contradicted:
    /// an **interpretation** tag's malformed read costs that field alone, and
    /// must not be inherited by the composite accessor that invoked it.
    ///
    /// `scalar()`/`array()` (the leaf accessors) keep reporting a malformed
    /// tag honestly, as `Err` — this is what catches that `Err` for an
    /// interpretation-class call, records the tag, and continues, the same
    /// shape [`Container::scan_sensor`] already applies to `SensorMatch`
    /// per-IFD. `Ok(None)` (tag absent, or already recorded by `array()`'s own
    /// count check) passes through unchanged.
    fn cost_the_field<T>(
        result: Result<Option<T>, Error>,
        tag: u16,
        malformed: &mut Vec<u16>,
    ) -> Option<T> {
        match result {
            Ok(value) => value,
            Err(_) => {
                malformed.push(tag);
                None
            }
        }
    }

    /// An interpretation scalar that knows its shape (`SPEC-089`, `DEC-078`
    /// §7.1): `Ok(None)` when absent, and `Err` for a present tag whose count
    /// is zero or, when `exactly_one`, anything but 1 (`Orientation`,
    /// `CFALayout`, `CalibrationIlluminant1/2`). The error is only ever costed
    /// by [`Container::cost_the_field`], never surfaced. The public
    /// [`Container::scalar`] keeps its documented `Ok(None)` for count zero.
    fn shaped_scalar(&self, ifd: &Ifd, tag: u16, exactly_one: bool) -> Result<Option<u32>, Error> {
        let Some(entry) = ifd.entry(tag) else {
            return Ok(None);
        };
        let misshapen = if exactly_one {
            entry.count != 1
        } else {
            entry.count == 0
        };
        if misshapen {
            return Err(Error::ValueOverflow { tag });
        }
        self.scalar(ifd, tag)
    }

    /// A colour calibration tag's [`Rational`] values from `IFD0`, checked
    /// for shape (`SPEC-089`, `DEC-078` §7.1(b) and (c)): exactly `expected`
    /// values and no zero denominator, or the field is costed and recorded in
    /// `malformed`. `expected` is `None` only when ColorPlanes is too large
    /// to multiply, and then no count fits. An absent tag is `None` and is not
    /// recorded (`DEC-015`).
    fn ifd0_colour_rationals(
        &self,
        tag: u16,
        expected: Option<usize>,
        malformed: &mut Vec<u16>,
    ) -> Option<Vec<Rational>> {
        let entry = self.ifd0()?.entry(tag)?;
        let read = self.rationals(entry).and_then(|values| {
            let shaped = Some(values.len()) == expected && values.iter().all(|v| v.den != 0);
            if shaped {
                Ok(Some(values))
            } else {
                Err(Error::ValueOverflow { tag })
            }
        });
        Self::cost_the_field(read, tag, malformed)
    }

    /// `ifd`'s DNG `NoiseProfile` (`SPEC-132`, `DEC-110` item 5): `Ok(None)`
    /// when absent, `Err` when present and malformed. Well-formed is DOUBLE,
    /// a count of 2 or `2 × color_planes`, every value finite, each scale
    /// above 0 and each offset at least 0 (so `-0.0` passes, kept as written).
    /// The count is checked before the payload is read. The error is only
    /// ever costed by the caller, never surfaced.
    fn noise_profile_in(
        &self,
        ifd: &Ifd,
        color_planes: usize,
    ) -> Result<Option<NoiseProfile>, Error> {
        let Some(entry) = ifd.entry(TAG_NOISE_PROFILE) else {
            return Ok(None);
        };
        let misshapen = Error::ValueOverflow {
            tag: TAG_NOISE_PROFILE,
        };
        let count = usize::try_from(entry.count).map_err(|_| Error::ValueOverflow {
            tag: TAG_NOISE_PROFILE,
        })?;
        if count != 2 && Some(count) != color_planes.checked_mul(2) {
            return Err(misshapen);
        }
        let values = self.doubles(entry)?;
        // Every comparison with a NaN is false, so a NaN fails both bounds.
        let valid = |f: &NoiseFunction| {
            f.scale.is_finite() && f.scale > 0.0 && f.offset.is_finite() && f.offset >= 0.0
        };
        let functions: Vec<NoiseFunction> = values
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&[scale, offset]| NoiseFunction { scale, offset })
            .collect();
        // The count is even (checked above), so no value is left over.
        if !functions.iter().all(valid) {
            return Err(misshapen);
        }
        Ok(Some(NoiseProfile { functions }))
    }

    /// A colour tag's [`Rational`] values read from `IFD0`, or `None` when
    /// `IFD0` or the tag is absent (`SPEC-026`). Interpretation-class
    /// (`DEC-012`): a present-but-malformed tag costs that field alone and is
    /// recorded in `malformed`, never failing the file. An **absent** tag is
    /// `None` and is *not* recorded (`DEC-015`) — the Nikon `ForwardMatrix` case.
    fn ifd0_rationals(&self, tag: u16, malformed: &mut Vec<u16>) -> Option<Vec<Rational>> {
        let entry = self.ifd0()?.entry(tag)?;
        Self::cost_the_field(self.rationals(entry).map(Some), tag, malformed)
    }

    /// A calibration signature read from `IFD0`, or `None` when `IFD0` or the
    /// tag is absent (`SPEC-085`, `DEC-076` §1). Same interpretation-class
    /// contract as [`Container::ifd0_rationals`]: a present tag of any type but
    /// `ASCII`/`BYTE`, a count of zero (`DEC-078` §7.1(a)), or one whose
    /// payload cannot be read, costs the field.
    fn ifd0_signature(&self, tag: u16, malformed: &mut Vec<u16>) -> Option<Vec<u8>> {
        let entry = self.ifd0()?.entry(tag)?;
        // `DEC-078` §7.1(a): an empty signature tag is malformed, not "".
        let read = if entry.count == 0 {
            Err(Error::ValueOverflow { tag })
        } else {
            self.signature_bytes(entry).map(Some)
        };
        Self::cost_the_field(read, tag, malformed)
    }

    /// An `ASCII` or `BYTE` entry's bytes as written, cut at the first NUL
    /// (`SPEC-085`). Any other field type is [`Error::UnexpectedFieldType`];
    /// `count` is capped by [`MAX_TAG_VALUES`] and the payload is read through
    /// the bounds-checked [`Container::payload`], as [`Container::rationals`] does.
    fn signature_bytes(&self, entry: &Entry) -> Result<Vec<u8>, Error> {
        match entry.field_type {
            TYPE_ASCII | TYPE_BYTE => {}
            other => {
                return Err(Error::UnexpectedFieldType {
                    tag: entry.tag,
                    field_type: other,
                })
            }
        }
        let count =
            usize::try_from(entry.count).map_err(|_| Error::ValueOverflow { tag: entry.tag })?;
        if count > MAX_TAG_VALUES {
            return Err(Error::TagTooLarge {
                tag: entry.tag,
                count: entry.count,
                limit: MAX_TAG_VALUES,
            });
        }
        let bytes = self.payload(entry)?;
        // `split` always yields at least one piece: the bytes before the first
        // NUL, or all of them when there is none.
        let text = bytes.split(|&b| b == 0).next().unwrap_or_default();
        Ok(text.to_vec())
    }

    /// A DNG version tag (`DNGVersion` or `DNGBackwardVersion`) read from
    /// `IFD0` as its four BYTEs, or `None` when `IFD0` or the tag is absent
    /// (`SPEC-086`, `DEC-077` §1). Interpretation-class (`DEC-012`): a type
    /// other than BYTE, a count other than 4, or an unreadable payload costs
    /// the field and records the tag in `malformed`.
    fn ifd0_version(&self, tag: u16, malformed: &mut Vec<u16>) -> Option<[u8; 4]> {
        let entry = self.ifd0()?.entry(tag)?;
        let read = if entry.field_type == TYPE_BYTE && entry.count == 4 {
            self.payload(entry)
                .map(|bytes| <[u8; 4]>::try_from(bytes).ok())
        } else {
            Ok(None)
        };
        match read {
            Ok(Some(version)) => Some(version),
            _ => {
                malformed.push(tag);
                None
            }
        }
    }

    /// A SHORT-only tag's values, or `Ok(None)` when absent (`SPEC-086`,
    /// `DEC-077` §1: `SampleFormat` and `LinearizationTable`). Any other type
    /// is [`Error::UnexpectedFieldType`], and an empty tag is
    /// [`Error::ValueOverflow`], so the caller costs the field.
    fn short_values(&self, ifd: &Ifd, tag: u16) -> Result<Option<Vec<u16>>, Error> {
        let Some(entry) = ifd.entry(tag) else {
            return Ok(None);
        };
        if entry.field_type != TYPE_SHORT {
            return Err(Error::UnexpectedFieldType {
                tag,
                field_type: entry.field_type,
            });
        }
        let values: Vec<u16> = self
            .uints(entry)?
            .into_iter()
            .map(|v| u16::try_from(v).map_err(|_| Error::ValueOverflow { tag }))
            .collect::<Result<_, _>>()?;
        if values.is_empty() {
            return Err(Error::ValueOverflow { tag });
        }
        Ok(Some(values))
    }

    /// A tag DNG defines as exactly one SHORT or LONG, or `Ok(None)` when
    /// absent (`SPEC-086`, `DEC-077` §1: the two interleave factors). Any other
    /// type is [`Error::UnexpectedFieldType`] and a count other than 1 is
    /// [`Error::ValueOverflow`], so the caller costs the field. Unlike
    /// [`Container::scalar`], which keeps the first of any number of values,
    /// a count of 0 or 2 is malformed here, not absent or the first value.
    fn single_short_or_long(&self, ifd: &Ifd, tag: u16) -> Result<Option<u32>, Error> {
        let Some(entry) = ifd.entry(tag) else {
            return Ok(None);
        };
        if entry.field_type != TYPE_SHORT && entry.field_type != TYPE_LONG {
            return Err(Error::UnexpectedFieldType {
                tag,
                field_type: entry.field_type,
            });
        }
        if entry.count != 1 {
            return Err(Error::ValueOverflow { tag });
        }
        match self.uints(entry)?.as_slice() {
            [value] => Ok(Some(*value)),
            _ => Err(Error::ValueOverflow { tag }),
        }
    }

    /// A `BlackLevelDeltaH/V` tag's values as `num / den`, or `Ok(None)` when
    /// absent (`SPEC-086`, `DEC-077` §1). Read through
    /// [`Container::rationals`]; a zero denominator is
    /// [`Error::MalformedRationalValue`], and a count of zero (`DEC-078`
    /// §7.1(a)) is [`Error::ValueOverflow`], so the caller costs the field.
    fn black_level_deltas(&self, ifd: &Ifd, tag: u16) -> Result<Option<Vec<f64>>, Error> {
        let Some(entry) = ifd.entry(tag) else {
            return Ok(None);
        };
        if entry.count == 0 {
            return Err(Error::ValueOverflow { tag });
        }
        let mut out = Vec::new();
        for value in self.rationals(entry)? {
            if value.den == 0 {
                return Err(Error::MalformedRationalValue {
                    tag,
                    numerator: value.num.unsigned_abs(),
                    denominator: 0,
                });
            }
            out.push(f64::from(value.num) / f64::from(value.den));
        }
        Ok(Some(out))
    }

    /// A colour SHORT scalar (a DNG LightSource code) read from `IFD0`, or
    /// `None` (`SPEC-026`). Same interpretation-class contract as
    /// [`Container::ifd0_rationals`]: an absent tag is `None`, a malformed one
    /// costs the field. A `CalibrationIlluminant` is exactly one value, so a
    /// count other than 1 is malformed (`DEC-078` §7.1(b)).
    fn ifd0_scalar(&self, tag: u16, malformed: &mut Vec<u16>) -> Option<u32> {
        let ifd0 = self.ifd0()?;
        Self::cost_the_field(self.shaped_scalar(ifd0, tag, true), tag, malformed)
    }

    /// The CFA mosaic model ([`Cfa`]) of a Bayer plane, or `None` (`SPEC-024`).
    ///
    /// Interpretation-class throughout (`DEC-012`): every tag is read via
    /// [`Container::cost_the_field`], so a malformed CFA tag costs that field
    /// and is recorded in `malformed`, never failing the file. The mosaic is
    /// exposed only when `CFAPattern` itself reads — an **absent** pattern is
    /// simply "no CFA described here" (and, being absent, is not malformed),
    /// while a **malformed** one costs `TAG_CFA_PATTERN` and yields `None`. The
    /// two colour-less tags fall back to their DNG defaults: `CFAPlaneColor` to
    /// `[0, 1, 2]` (RGB), `CFALayout` to 1 (rectangular).
    ///
    /// Gated by the caller on `photometric == PHOTOMETRIC_CFA`, so a `LinearRaw`
    /// plane never reads a CFA tag and the monochrome path is byte-for-byte
    /// unchanged.
    fn parse_cfa(&self, ifd: &Ifd, malformed: &mut Vec<u16>) -> Option<Cfa> {
        // `CFAPattern` is the mosaic; without it there is nothing to expose.
        let pattern = Self::cost_the_field(
            self.cfa_bytes(ifd, TAG_CFA_PATTERN),
            TAG_CFA_PATTERN,
            malformed,
        )?;
        let repeat_dim = Self::cost_the_field(
            self.array::<2>(ifd, TAG_CFA_REPEAT_PATTERN_DIM, malformed),
            TAG_CFA_REPEAT_PATTERN_DIM,
            malformed,
        )
        .unwrap_or([0, 0]);
        // `DEC-078` §7.1(a): an empty `CFAPlaneColor` is malformed (it would
        // otherwise read as zero planes), and `CFALayout` is exactly one value.
        let plane_color = Self::cost_the_field(
            self.cfa_bytes(ifd, TAG_CFA_PLANE_COLOR)
                .and_then(|read| match read {
                    Some(bytes) if bytes.is_empty() => Err(Error::ValueOverflow {
                        tag: TAG_CFA_PLANE_COLOR,
                    }),
                    other => Ok(other),
                }),
            TAG_CFA_PLANE_COLOR,
            malformed,
        )
        .unwrap_or_else(|| vec![0, 1, 2]);
        let layout = Self::cost_the_field(
            self.shaped_scalar(ifd, TAG_CFA_LAYOUT, true),
            TAG_CFA_LAYOUT,
            malformed,
        )
        .unwrap_or(1);
        Some(Cfa {
            repeat_dim,
            pattern,
            plane_color,
            layout,
        })
    }

    /// The sensor plane's tags, as [`Sensor`].
    ///
    /// Reads tags only — this never touches `StripOffsets`' target, and it
    /// succeeds on compressed files too, so their tags are readable and their
    /// rejection is a separate, explicit [`Sensor::require_uncompressed`].
    ///
    /// `DEC-012`: fields below are commented **structural** (a malformed read
    /// propagates via `?` and fails the whole file — "what exists" is the
    /// plane) or **interpretation** (a malformed read costs that field alone,
    /// via `Container::cost_the_field`, and the file still reads).
    pub fn sensor(&self) -> Result<Sensor, Error> {
        let (matches, unreadable) = self.scan_sensor();
        let ifd_index = *matches
            .first()
            .ok_or_else(|| Self::no_sensor_ifd_error(unreadable))?;
        let ifd = self.ifds.get(ifd_index).ok_or(Error::NoSensorIfd)?;

        let mut malformed: Vec<u16> = Vec::new();

        // Interpretation: Orientation. `SPEC-004` FU-16 — sensor() used to
        // read this from IFD0 with a bare `?`, so a malformed tag on a
        // NON-SENSOR IFD discarded an already-located plane. IFD0 is tried
        // first (every DNG measured carries it there); the sensor IFD is the
        // fallback when IFD0 doesn't yield a value.
        //
        // `SPEC-008/FU-1,FU-2`: the field is costed **at most once**, and
        // only when no valid value was found anywhere. The old code got two
        // cases wrong: (1) the plane IS IFD0 (the Pentax `.PEF` corpus
        // shape) — there is only ONE entry to read, not two, so a malformed
        // read must not be recorded twice; (2) IFD0's entry is malformed but
        // the sensor IFD's OWN entry is well-formed — the field was
        // recovered, not dropped, so it must not be recorded malformed at
        // all. `ifd_index == 0` is exactly "the plane is IFD0": `ifd0()` is
        // always `self.ifds[0]`, so a distinct sensor-IFD read only exists
        // when the sensor plane is some other index.
        //
        // `SPEC-089` (`DEC-078` §7.1): both reads are shape-aware, so an empty
        // or multi-valued entry is an `Err` here and takes the same recovery.
        let ifd0_read = self
            .ifd0()
            .map(|ifd0| self.shaped_scalar(ifd0, TAG_ORIENTATION, true));
        let plane_is_ifd0 = ifd_index == 0;
        let sensor_read = if plane_is_ifd0 {
            None
        } else {
            Some(self.shaped_scalar(ifd, TAG_ORIENTATION, true))
        };
        let orientation = match &ifd0_read {
            Some(Ok(Some(value))) => Some(*value),
            _ => match &sensor_read {
                Some(Ok(value)) => *value,
                _ => None,
            },
        };
        if orientation.is_none()
            && (matches!(ifd0_read, Some(Err(_))) || matches!(sensor_read, Some(Err(_))))
        {
            malformed.push(TAG_ORIENTATION);
        }

        // Interpretation: BlackLevel, WhiteLevel. BlackLevel is read once,
        // through `black_level_values` (`SPEC-075`, `DEC-068` §1), and the
        // scalar is the first value of that same read, so `black_level` and
        // `black_levels` cannot disagree. A malformed tag is costed once here
        // and leaves all three fields at their absent values.
        // A count of zero is malformed, not absent (`DEC-078` §7.1(a)).
        let black_read = match ifd.entry(TAG_BLACK_LEVEL) {
            None => Ok(None),
            Some(entry) if entry.count == 0 => Err(Error::ValueOverflow {
                tag: TAG_BLACK_LEVEL,
            }),
            Some(entry) => self.black_level_values(entry).map(Some),
        };
        let (black_level, black_levels, black_levels_exact) =
            match Self::cost_the_field(black_read, TAG_BLACK_LEVEL, &mut malformed) {
                Some((rounded, exact)) => (rounded.first().copied(), rounded, exact),
                None => (None, Vec::new(), Vec::new()),
            };
        let white_level = Self::cost_the_field(
            self.shaped_scalar(ifd, TAG_WHITE_LEVEL, false),
            TAG_WHITE_LEVEL,
            &mut malformed,
        );

        // Interpretation: BlackLevelRepeatDim, ActiveArea, DefaultCropOrigin,
        // DefaultCropSize. `array()` already records a wrong-length payload
        // itself; `cost_the_field` additionally catches a genuine read
        // failure (wrong field type, malformed RATIONAL shape) that `array()`
        // still reports honestly as `Err` — `SPEC-004` FU-17.
        let black_level_repeat_dim = Self::cost_the_field(
            self.array::<2>(ifd, TAG_BLACK_LEVEL_REPEAT_DIM, &mut malformed),
            TAG_BLACK_LEVEL_REPEAT_DIM,
            &mut malformed,
        );
        let active_area = Self::cost_the_field(
            self.array::<4>(ifd, TAG_ACTIVE_AREA, &mut malformed),
            TAG_ACTIVE_AREA,
            &mut malformed,
        )
        .map(|[top, left, bottom, right]| ActiveArea {
            top,
            left,
            bottom,
            right,
        });
        let default_crop_origin = Self::cost_the_field(
            self.array::<2>(ifd, TAG_DEFAULT_CROP_ORIGIN, &mut malformed),
            TAG_DEFAULT_CROP_ORIGIN,
            &mut malformed,
        )
        .map(|[x, y]| DefaultCropOrigin { x, y });
        let default_crop_size = Self::cost_the_field(
            self.array::<2>(ifd, TAG_DEFAULT_CROP_SIZE, &mut malformed),
            TAG_DEFAULT_CROP_SIZE,
            &mut malformed,
        )
        .map(|[width, height]| DefaultCropSize { width, height });

        // Interpretation: OpcodeList1's raw bytes (`SPEC-017`). Same shape as
        // OpcodeList3 below: absent tag is `Ok(None)`, never malformed; a
        // present-but-unreadable entry costs this field alone.
        let opcode_list_1 = Self::cost_the_field(
            match ifd.entry(TAG_OPCODE_LIST_1) {
                None => Ok(None),
                Some(entry) => self.payload(entry).map(|bytes| Some(bytes.to_vec())),
            },
            TAG_OPCODE_LIST_1,
            &mut malformed,
        );

        // Interpretation: OpcodeList2's raw bytes (`SPEC-054`, `DEC-049`). Same
        // shape as lists 1 and 3: kept so the required-processing check can see
        // a mandatory opcode no path applies, instead of dropping it on read.
        let opcode_list_2 = Self::cost_the_field(
            match ifd.entry(TAG_OPCODE_LIST_2) {
                None => Ok(None),
                Some(entry) => self.payload(entry).map(|bytes| Some(bytes.to_vec())),
            },
            TAG_OPCODE_LIST_2,
            &mut malformed,
        );

        // Interpretation: OpcodeList3's raw bytes (`SPEC-018`). Absent tag is
        // `Ok(None)`, never malformed; a present-but-unreadable entry (bad
        // offset/length from `payload`) costs this field alone.
        let opcode_list_3 = Self::cost_the_field(
            match ifd.entry(TAG_OPCODE_LIST_3) {
                None => Ok(None),
                Some(entry) => self.payload(entry).map(|bytes| Some(bytes.to_vec())),
            },
            TAG_OPCODE_LIST_3,
            &mut malformed,
        );

        // Structural: Photometric — part of the identifying trio, so a malformed
        // read fails the file. Read once here and reused for the struct field
        // and the CFA gate below; the same equivalent-mutant reasoning as
        // `samples_per_pixel` applies (it was already read cleanly by the scan
        // that selected this IFD).
        let photometric = self.required_scalar(ifd, TAG_PHOTOMETRIC)?;
        // Structural: SamplesPerPixel, read here because ColorPlanes below
        // needs it; see the struct field for why no softening test exists.
        let samples_per_pixel = self.scalar(ifd, TAG_SAMPLES_PER_PIXEL)?.unwrap_or(1);

        // Interpretation: the CFA mosaic model (`SPEC-024`). Gated on a CFA
        // plane so a `LinearRaw` plane never reads a CFA tag and the monochrome
        // path stays byte-for-byte unchanged. A malformed CFA tag costs its
        // field and is recorded, never failing the file (`DEC-012`); the
        // bit-exact plane (`SPEC-025`) reads regardless.
        let color_filter = if photometric == PHOTOMETRIC_CFA {
            self.parse_cfa(ifd, &mut malformed)
        } else {
            None
        };

        // Interpretation: the DNG colour metadata (`SPEC-026`). The matrices,
        // illuminants and AsShotNeutral live in `IFD0` (measured 2026-10-30),
        // NOT this sensor sub-IFD — reading them from `ifd` would return `None`
        // everywhere and fail AC1. Each is interpretation-class (`DEC-012`): a
        // malformed tag costs that field alone, an absent one is simply `None`.
        //
        // `SPEC-089` (`DEC-078` §7.1(b), (c)): the calibration matrices and
        // `AnalogBalance` have a fixed count in ColorPlanes and must have no
        // zero denominator. ColorPlanes is the `CFAPlaneColor` count on a CFA
        // plane (its `[0, 1, 2]` default, so 3, when absent or malformed, and
        // 3 when the mosaic itself did not read), `SamplesPerPixel` otherwise.
        let color_planes = match &color_filter {
            Some(cfa) => cfa.plane_color.len(),
            None if photometric == PHOTOMETRIC_CFA => 3,
            None => usize::try_from(samples_per_pixel).unwrap_or(usize::MAX),
        };
        let matrix_len = color_planes.checked_mul(3);
        let calibration_len = color_planes.checked_mul(color_planes);
        let color_matrix_1 =
            self.ifd0_colour_rationals(TAG_COLOR_MATRIX_1, matrix_len, &mut malformed);
        let color_matrix_2 =
            self.ifd0_colour_rationals(TAG_COLOR_MATRIX_2, matrix_len, &mut malformed);
        let forward_matrix_1 =
            self.ifd0_colour_rationals(TAG_FORWARD_MATRIX_1, matrix_len, &mut malformed);
        let forward_matrix_2 =
            self.ifd0_colour_rationals(TAG_FORWARD_MATRIX_2, matrix_len, &mut malformed);
        // `AsShotNeutral` keeps its own refusal (`DEC-078` §2), so its read
        // is unchanged.
        let as_shot_neutral = self.ifd0_rationals(TAG_AS_SHOT_NEUTRAL, &mut malformed);
        let calibration_illuminant_1 =
            self.ifd0_scalar(TAG_CALIBRATION_ILLUMINANT_1, &mut malformed);
        let calibration_illuminant_2 =
            self.ifd0_scalar(TAG_CALIBRATION_ILLUMINANT_2, &mut malformed);
        // `SPEC-085` (`DEC-076` §1): the calibration the colour develop applies,
        // from `IFD0` with the same interpretation-class contract.
        let camera_calibration_1 =
            self.ifd0_colour_rationals(TAG_CAMERA_CALIBRATION_1, calibration_len, &mut malformed);
        let camera_calibration_2 =
            self.ifd0_colour_rationals(TAG_CAMERA_CALIBRATION_2, calibration_len, &mut malformed);
        let analog_balance =
            self.ifd0_colour_rationals(TAG_ANALOG_BALANCE, Some(color_planes), &mut malformed);
        let camera_calibration_signature =
            self.ifd0_signature(TAG_CAMERA_CALIBRATION_SIGNATURE, &mut malformed);
        let profile_calibration_signature =
            self.ifd0_signature(TAG_PROFILE_CALIBRATION_SIGNATURE, &mut malformed);

        // Interpretation: BaselineExposure and BaselineExposureOffset
        // (`SPEC-132`, `DEC-110` items 3 and 5), from `IFD0` only, through the
        // same shape rule as the colour rationals: exactly one SRATIONAL or
        // RATIONAL with a non-zero denominator, kept as written.
        let baseline_exposure = self
            .ifd0_colour_rationals(TAG_BASELINE_EXPOSURE, Some(1), &mut malformed)
            .and_then(|values| values.first().copied());
        let baseline_exposure_offset = self
            .ifd0_colour_rationals(TAG_BASELINE_EXPOSURE_OFFSET, Some(1), &mut malformed)
            .and_then(|values| values.first().copied());

        // Interpretation: NoiseProfile (`DEC-110` items 3 and 5). The sensor
        // IFD first, where DNG places it; `IFD0` when the sensor IFD gives no
        // well-formed value (the Pixel 3a writes it only there). One read when
        // the plane is `IFD0`. Recorded once, and only when the value was lost
        // (`DEC-015`), the `Orientation` rule above with the order reversed.
        let sensor_noise = self.noise_profile_in(ifd, color_planes);
        let ifd0_noise = if plane_is_ifd0 {
            None
        } else {
            self.ifd0()
                .map(|ifd0| self.noise_profile_in(ifd0, color_planes))
        };
        let noise_lost = |value: &Option<NoiseProfile>| {
            value.is_none() && (sensor_noise.is_err() || matches!(ifd0_noise, Some(Err(_))))
        };
        let noise_profile = match (&sensor_noise, &ifd0_noise) {
            (Ok(Some(profile)), _) => Some(profile.clone()),
            (_, Some(Ok(value))) => value.clone(),
            _ => None,
        };
        if noise_lost(&noise_profile) {
            malformed.push(TAG_NOISE_PROFILE);
        }

        // Interpretation: the FULL per-channel WhiteLevel array, from THIS
        // sensor IFD (the levels are `[SubIFD]`, measured). The scalar
        // `white_level` above already costs the field if the tag is
        // malformed; `unwrap_or_default` here keeps this additive read from
        // costing it a SECOND time (and from failing the file), yielding an
        // empty array for a malformed or absent tag. The BlackLevel array was
        // read above with its scalar.
        let white_levels = self.values(ifd, TAG_WHITE_LEVEL).unwrap_or_default();

        // Structural: ImageWidth, ImageLength — "what exists" is the plane's
        // dimensions. Read here, after Photometric as before, because
        // `MaskedAreas` is checked against them.
        let width = self.required_scalar(ifd, TAG_IMAGE_WIDTH)?;
        let height = self.required_scalar(ifd, TAG_IMAGE_LENGTH)?;

        // Interpretation: MaskedAreas (`SPEC-075`, `DEC-068` §3), passed
        // through verbatim. A malformed tag costs this field alone.
        let masked_areas = self.masked_areas(ifd, width, height, &mut malformed);

        // Interpretation: the DNG version pair from `IFD0` and the tags that
        // change what the samples mean from this sensor IFD (`SPEC-086`,
        // `DEC-077` §1). Each is read under `DEC-012`: absent is `None`, a
        // malformed one is `None` and recorded. The develop then refuses a
        // value it does not honour, or a malformed one, before writing
        // (`opcode::check_required_processing`). The plane read here is
        // unaffected, except that `DNGVersion` also selects the category-16
        // convention of a Compression-7 plane when it is decoded (`SPEC-117`,
        // `DEC-098`).
        let dng_version = self.ifd0_version(TAG_DNG_VERSION, &mut malformed);
        let dng_backward_version = self.ifd0_version(TAG_DNG_BACKWARD_VERSION, &mut malformed);
        let sample_format = Self::cost_the_field(
            self.short_values(ifd, TAG_SAMPLE_FORMAT),
            TAG_SAMPLE_FORMAT,
            &mut malformed,
        );
        let linearization_table = Self::cost_the_field(
            self.short_values(ifd, TAG_LINEARIZATION_TABLE),
            TAG_LINEARIZATION_TABLE,
            &mut malformed,
        );
        let black_level_delta_h = Self::cost_the_field(
            self.black_level_deltas(ifd, TAG_BLACK_LEVEL_DELTA_H),
            TAG_BLACK_LEVEL_DELTA_H,
            &mut malformed,
        );
        let black_level_delta_v = Self::cost_the_field(
            self.black_level_deltas(ifd, TAG_BLACK_LEVEL_DELTA_V),
            TAG_BLACK_LEVEL_DELTA_V,
            &mut malformed,
        );
        let sub_tile_block_size = Self::cost_the_field(
            self.array::<2>(ifd, TAG_SUB_TILE_BLOCK_SIZE, &mut malformed),
            TAG_SUB_TILE_BLOCK_SIZE,
            &mut malformed,
        );
        let row_interleave_factor = Self::cost_the_field(
            self.single_short_or_long(ifd, TAG_ROW_INTERLEAVE_FACTOR),
            TAG_ROW_INTERLEAVE_FACTOR,
            &mut malformed,
        );
        let column_interleave_factor = Self::cost_the_field(
            self.single_short_or_long(ifd, TAG_COLUMN_INTERLEAVE_FACTOR),
            TAG_COLUMN_INTERLEAVE_FACTOR,
            &mut malformed,
        );

        Ok(Sensor {
            ifd_index,
            // Structural: ImageWidth, ImageLength (read above), BitsPerSample.
            width,
            height,
            bits_per_sample: self.required_scalar(ifd, TAG_BITS_PER_SAMPLE)?,
            // Structural: SamplesPerPixel — part of the identifying trio.
            //
            // `SPEC-008`: no softening test is written for this read. It is
            // a RE-READ of a tag `is_sensor_ifd` already read successfully
            // to select THIS `ifd` as the candidate in the first place — a
            // mutant that tolerates a bad read here can never fire, because
            // the value it would tolerate was already read once, without
            // error, by the scan that chose this IFD. Equivalent mutant,
            // unkillable by construction; do not manufacture coverage for it.
            samples_per_pixel,
            // Structural: Photometric — part of the identifying trio. Read
            // once above (reused for the CFA gate); same equivalent-mutant
            // reasoning as `samples_per_pixel`.
            photometric,
            // Structural: Compression. TIFF 6.0 defaults to 1 (uncompressed)
            // when absent.
            compression: Compression::from_code(self.scalar(ifd, TAG_COMPRESSION)?.unwrap_or(1)),
            // Structural: RowsPerStrip — maps strips to rows; without it a
            // multi-strip plane cannot be assembled honestly. Inferable on a
            // single-strip file, and every corpus file is single-strip, so
            // this classification is untested by real data (`DEC-012`'s
            // amendment; do not soften this without re-reading it).
            rows_per_strip: self.scalar(ifd, TAG_ROWS_PER_STRIP)?,
            // Structural: StripOffsets, StripByteCounts.
            strip_offsets: self.values(ifd, TAG_STRIP_OFFSETS)?,
            strip_byte_counts: self.values(ifd, TAG_STRIP_BYTE_COUNTS)?,
            // Structural: the four TIFF 6.0 §15 tile tags (`SPEC-058`). They
            // locate a tiled plane's bytes exactly as the strip tags locate a
            // strip plane's, so a malformed one fails the read (`DEC-012`).
            // SHORT or LONG, like the strip tags.
            tile_width: self.scalar(ifd, TAG_TILE_WIDTH)?,
            tile_length: self.scalar(ifd, TAG_TILE_LENGTH)?,
            tile_offsets: self.values(ifd, TAG_TILE_OFFSETS)?,
            tile_byte_counts: self.values(ifd, TAG_TILE_BYTE_COUNTS)?,
            black_level,
            white_level,
            black_level_repeat_dim,
            active_area,
            masked_areas,
            default_crop_origin,
            default_crop_size,
            orientation,
            opcode_lists: [
                ifd.has(TAG_OPCODE_LIST_1),
                ifd.has(TAG_OPCODE_LIST_2),
                ifd.has(TAG_OPCODE_LIST_3),
            ],
            opcode_list_1,
            opcode_list_2,
            opcode_list_3,
            color_filter,
            color_matrix_1,
            color_matrix_2,
            forward_matrix_1,
            forward_matrix_2,
            as_shot_neutral,
            calibration_illuminant_1,
            calibration_illuminant_2,
            camera_calibration_1,
            camera_calibration_2,
            analog_balance,
            camera_calibration_signature,
            profile_calibration_signature,
            black_levels,
            black_levels_exact,
            white_levels,
            dng_version,
            dng_backward_version,
            sample_format,
            linearization_table,
            black_level_delta_h,
            black_level_delta_v,
            sub_tile_block_size,
            row_interleave_factor,
            column_interleave_factor,
            baseline_exposure,
            baseline_exposure_offset,
            noise_profile,
            malformed_tags: malformed,
        })
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Unit tests
// ─────────────────────────────────────────────────────────────────────────────

#[cfg(test)]
#[allow(
    // Test code is not a parse/decode path exercised on untrusted input
    // (AGENTS.md §11, guidance/toolchain-brief.md). Same five lints, same
    // sanctioned exception as `src/lib.rs`'s own test module. `just
    // lint-no-allow` runs `--lib`, where this module does not exist.
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::*;

    /// A minimal byte-level TIFF builder, deliberately independent of
    /// `tests/support/tiff.rs`: these are the unit tests of the reader, and a
    /// shared builder would let one bug hide the other.
    struct Build {
        big: bool,
        out: Vec<u8>,
    }

    impl Build {
        fn new(big: bool, ifd0: u32) -> Build {
            let mut b = Build {
                big,
                out: Vec::new(),
            };
            b.out.extend_from_slice(if big { b"MM" } else { b"II" });
            let v = b.u16_bytes(42);
            b.out.extend_from_slice(&v);
            let o = b.u32_bytes(ifd0);
            b.out.extend_from_slice(&o);
            b
        }
        fn u16_bytes(&self, v: u16) -> [u8; 2] {
            if self.big {
                v.to_be_bytes()
            } else {
                v.to_le_bytes()
            }
        }
        fn u32_bytes(&self, v: u32) -> [u8; 4] {
            if self.big {
                v.to_be_bytes()
            } else {
                v.to_le_bytes()
            }
        }
        /// Write an IFD at `at`. Entries are `(tag, type, count, value word)`.
        fn ifd(mut self, at: u32, entries: &[(u16, u16, u32, u32)], next: u32) -> Build {
            let mut block = Vec::new();
            block.extend_from_slice(&self.u16_bytes(entries.len() as u16));
            for (tag, ty, count, value) in entries {
                block.extend_from_slice(&self.u16_bytes(*tag));
                block.extend_from_slice(&self.u16_bytes(*ty));
                block.extend_from_slice(&self.u32_bytes(*count));
                block.extend_from_slice(&self.u32_bytes(*value));
            }
            block.extend_from_slice(&self.u32_bytes(next));
            let at = at as usize;
            if self.out.len() < at + block.len() {
                self.out.resize(at + block.len(), 0);
            }
            self.out[at..at + block.len()].copy_from_slice(&block);
            self
        }
        fn done(self) -> Vec<u8> {
            self.out
        }
        /// A SHORT value packs at the START of the 4-byte field, so it sits in
        /// the high half on a big-endian file.
        fn short_word(&self, v: u16) -> u32 {
            if self.big {
                u32::from(v) << 16
            } else {
                u32::from(v)
            }
        }
        /// Pack up to four BYTE values into the 4-byte value word so the parser
        /// reads them back as `bytes` in order, whatever the byte order — the
        /// inline-BYTE shape `CFAPattern` / `CFAPlaneColor` use. (For a count
        /// below 4, `payload` ignores the trailing bytes.)
        fn bytes_word(&self, bytes: [u8; 4]) -> u32 {
            if self.big {
                u32::from_be_bytes(bytes)
            } else {
                u32::from_le_bytes(bytes)
            }
        }
        /// Pack two SHORTs into the value word (the `CFARepeatPatternDim`
        /// shape), byte-order-correct the way [`Build::short_word`] is for one.
        fn two_shorts_word(&self, a: u16, b: u16) -> u32 {
            let [a0, a1] = self.u16_bytes(a);
            let [b0, b1] = self.u16_bytes(b);
            self.bytes_word([a0, a1, b0, b1])
        }
        /// Write raw bytes at `at`, growing the buffer — the external payload
        /// block an `SRATIONAL`/`RATIONAL` array (8+ bytes, never inline) or a
        /// multi-value `LONG` array needs (`SPEC-026`).
        fn data_at(mut self, at: u32, bytes: &[u8]) -> Build {
            let at = at as usize;
            if self.out.len() < at + bytes.len() {
                self.out.resize(at + bytes.len(), 0);
            }
            self.out[at..at + bytes.len()].copy_from_slice(bytes);
            self
        }
        /// `SRATIONAL` payload bytes for `(num, den)` pairs, byte-order-correct.
        fn srational_bytes(&self, pairs: &[(i32, i32)]) -> Vec<u8> {
            let mut v = Vec::new();
            for (n, d) in pairs {
                v.extend_from_slice(&if self.big {
                    n.to_be_bytes()
                } else {
                    n.to_le_bytes()
                });
                v.extend_from_slice(&if self.big {
                    d.to_be_bytes()
                } else {
                    d.to_le_bytes()
                });
            }
            v
        }
        /// `RATIONAL` (unsigned) payload bytes for `(num, den)` pairs.
        fn rational_bytes(&self, pairs: &[(u32, u32)]) -> Vec<u8> {
            let mut v = Vec::new();
            for (n, d) in pairs {
                v.extend_from_slice(&self.u32_bytes(*n));
                v.extend_from_slice(&self.u32_bytes(*d));
            }
            v
        }
        /// `LONG` payload bytes for a value array (external when > 1 value).
        fn longs_bytes(&self, values: &[u32]) -> Vec<u8> {
            let mut v = Vec::new();
            for value in values {
                v.extend_from_slice(&self.u32_bytes(*value));
            }
            v
        }
    }

    /// The entries of a valid 4x2, 14-bit, single-sample LinearRaw plane.
    fn sensor(b: &Build) -> Vec<(u16, u16, u32, u32)> {
        vec![
            (TAG_NEW_SUBFILE_TYPE, TYPE_LONG, 1, 0),
            (TAG_IMAGE_WIDTH, TYPE_LONG, 1, 4),
            (TAG_IMAGE_LENGTH, TYPE_LONG, 1, 2),
            (TAG_BITS_PER_SAMPLE, TYPE_SHORT, 1, b.short_word(14)),
            (TAG_COMPRESSION, TYPE_SHORT, 1, b.short_word(1)),
            (
                TAG_PHOTOMETRIC,
                TYPE_SHORT,
                1,
                b.short_word(PHOTOMETRIC_LINEAR_RAW as u16),
            ),
            (TAG_SAMPLES_PER_PIXEL, TYPE_SHORT, 1, b.short_word(1)),
            (TAG_STRIP_OFFSETS, TYPE_LONG, 1, 512),
            (TAG_STRIP_BYTE_COUNTS, TYPE_LONG, 1, 14),
        ]
    }

    /// The entries of a valid 2×2-RGGB CFA plane: the `sensor(&b)` LinearRaw
    /// plane with the photometric switched to CFA (32803) and the four CFA
    /// tags added. Every CFA tag's payload is ≤ 4 bytes, so each packs inline
    /// in the value word — no external data block is needed.
    fn cfa_sensor(b: &Build) -> Vec<(u16, u16, u32, u32)> {
        let mut entries = sensor(b);
        for e in &mut entries {
            if e.0 == TAG_PHOTOMETRIC {
                e.3 = b.short_word(PHOTOMETRIC_CFA as u16);
            }
        }
        entries.extend_from_slice(&[
            (
                TAG_CFA_REPEAT_PATTERN_DIM,
                TYPE_SHORT,
                2,
                b.two_shorts_word(2, 2),
            ),
            (TAG_CFA_PATTERN, TYPE_BYTE, 4, b.bytes_word([0, 1, 1, 2])),
            (
                TAG_CFA_PLANE_COLOR,
                TYPE_BYTE,
                3,
                b.bytes_word([0, 1, 2, 0]),
            ),
            (TAG_CFA_LAYOUT, TYPE_SHORT, 1, b.short_word(1)),
        ]);
        entries
    }

    // ── CFA mosaic (SPEC-024) ─────────────────────────────────────────────────

    #[test]
    fn a_cfa_ifd_is_selected_as_the_sensor_plane() {
        let b = Build::new(false, 8);
        let entries = cfa_sensor(&b);
        let data = b.ifd(8, &entries, 0).done();
        let c = Container::parse(&data).unwrap();
        assert_eq!(c.sensor_candidates().len(), 1);
        assert!(c.sensor().is_ok());
    }

    #[test]
    fn a_cfa_plane_exposes_its_mosaic_model() {
        let b = Build::new(false, 8);
        let entries = cfa_sensor(&b);
        let data = b.ifd(8, &entries, 0).done();
        let c = Container::parse(&data).unwrap();
        let s = c.sensor().unwrap();
        assert_eq!(
            s.color_filter,
            Some(Cfa {
                repeat_dim: [2, 2],
                pattern: vec![0, 1, 1, 2],
                plane_color: vec![0, 1, 2],
                layout: 1,
            })
        );
        // A well-formed CFA costs nothing.
        assert!(s.malformed_tags.is_empty());
    }

    #[test]
    fn a_cfa_mosaic_model_is_byte_order_agnostic() {
        // Build the same plane in II and MM; a byte-order bug in the CFA reads
        // would show up as a different pattern/repeat_dim out of one of them.
        let mut seen = Vec::new();
        for big in [false, true] {
            let b = Build::new(big, 8);
            let entries = cfa_sensor(&b);
            let data = b.ifd(8, &entries, 0).done();
            let c = Container::parse(&data).unwrap();
            seen.push(c.sensor().unwrap().color_filter);
        }
        assert_eq!(seen[0], seen[1]);
        assert_eq!(
            seen[0],
            Some(Cfa {
                repeat_dim: [2, 2],
                pattern: vec![0, 1, 1, 2],
                plane_color: vec![0, 1, 2],
                layout: 1,
            })
        );
    }

    #[test]
    fn a_monochrome_plane_has_no_color_filter() {
        // The existing LinearRaw `sensor(&b)` plane — no CFA tags are even read.
        let b = Build::new(false, 8);
        let entries = sensor(&b);
        let data = b.ifd(8, &entries, 0).done();
        let c = Container::parse(&data).unwrap();
        let s = c.sensor().unwrap();
        assert_eq!(s.color_filter, None);
        assert!(!s.malformed_tags.contains(&TAG_CFA_PATTERN));
        assert!(!s.malformed_tags.contains(&TAG_CFA_REPEAT_PATTERN_DIM));
    }

    #[test]
    fn a_cfa_plane_with_more_than_one_sample_is_not_selected() {
        // A mosaic is one sample per pixel; two samples is not a CFA plane this
        // gate accepts, CFA photometric or not.
        let b = Build::new(false, 8);
        let mut entries = cfa_sensor(&b);
        for e in &mut entries {
            if e.0 == TAG_SAMPLES_PER_PIXEL {
                e.3 = b.short_word(2);
            }
        }
        let data = b.ifd(8, &entries, 0).done();
        let c = Container::parse(&data).unwrap();
        assert!(matches!(c.sensor(), Err(Error::NoSensorIfd)));
    }

    #[test]
    fn a_malformed_cfa_pattern_costs_the_field_not_the_file() {
        // `CFAPattern` typed as ASCII (2) — not BYTE/UNDEFINED, so the CFA parse
        // reads it as malformed rather than a mosaic. The file still reads.
        let b = Build::new(false, 8);
        let mut entries = cfa_sensor(&b);
        for e in &mut entries {
            if e.0 == TAG_CFA_PATTERN {
                e.1 = 2; // TYPE_ASCII — unsupported for a CFA byte index
            }
        }
        let data = b.ifd(8, &entries, 0).done();
        let c = Container::parse(&data).unwrap();
        let s = c.sensor().unwrap();
        assert_eq!(s.color_filter, None);
        assert!(s.malformed_tags.contains(&TAG_CFA_PATTERN));
    }

    #[test]
    fn absent_cfa_tags_on_a_cfa_plane_are_not_malformed() {
        // A CFA photometric plane carrying NONE of the four CFA tags: absent is
        // not malformed, so nothing is recorded and there is no CFA to expose.
        let b = Build::new(false, 8);
        let mut entries = sensor(&b);
        for e in &mut entries {
            if e.0 == TAG_PHOTOMETRIC {
                e.3 = b.short_word(PHOTOMETRIC_CFA as u16);
            }
        }
        let data = b.ifd(8, &entries, 0).done();
        let c = Container::parse(&data).unwrap();
        let s = c.sensor().unwrap();
        assert_eq!(s.color_filter, None);
        for tag in [
            TAG_CFA_REPEAT_PATTERN_DIM,
            TAG_CFA_PATTERN,
            TAG_CFA_PLANE_COLOR,
            TAG_CFA_LAYOUT,
        ] {
            assert!(!s.malformed_tags.contains(&tag));
        }
    }

    // ── colour metadata (SPEC-026) ────────────────────────────────────────────
    //
    // These unit tests put the colour tags in IFD0 where IFD0 *is* the sensor
    // plane (the Pentax `.PEF` shape: one IFD, no SubIFDs) — `ifd0()` and the
    // sensor IFD are then the same directory, which is all the reader needs to
    // exercise. The real corpus files carry the matrices in IFD0 and the plane
    // in a SubIFD; that split is the live oracle's job (`colour_metadata_oracle`).

    /// ColorMatrix1 = the Canon's own first row, as the SRATIONAL n/10000 the
    /// DNG stores. The expectation is the value **verbatim** — signed
    /// numerators, the denominator unreduced — not a float.
    const CM1: &[(i32, i32)] = &[
        (7234, 10000),
        (-1413, 10000),
        (-600, 10000),
        (-3631, 10000),
        (11150, 10000),
        (2850, 10000),
        (-382, 10000),
        (1335, 10000),
        (6437, 10000),
    ];

    #[test]
    fn srational_matrix_reads_signed_and_fractional_verbatim() {
        // Both byte orders: a signed-read byte-order bug would surface as a
        // different (or wildly wrong) numerator out of one of them.
        for big in [false, true] {
            let b = Build::new(big, 8);
            let block = b.srational_bytes(CM1);
            // A 3-plane CFA plane: a 9-entry ColorMatrix is 3 × ColorPlanes
            // there, where a 1-sample LinearRaw plane would want 3 entries
            // (`DEC-078` §7.1(b), `SPEC-089`).
            let mut entries = cfa_sensor(&b);
            entries.push((TAG_COLOR_MATRIX_1, TYPE_SRATIONAL, 9, 300));
            let data = b.ifd(8, &entries, 0).data_at(300, &block).done();

            let s = Container::parse(&data).unwrap().sensor().unwrap();
            let expected: Vec<Rational> = CM1
                .iter()
                .map(|&(num, den)| Rational { num, den })
                .collect();
            assert_eq!(s.color_matrix_1, Some(expected));
            // `uints()` (integer-only) must refuse this very entry — the reason
            // a separate reader exists at all.
            let entry = Container::parse(&data)
                .unwrap()
                .ifd0()
                .unwrap()
                .entry(TAG_COLOR_MATRIX_1)
                .copied()
                .unwrap();
            assert!(matches!(
                Container::parse(&data).unwrap().uints(&entry),
                Err(Error::UnexpectedFieldType { field_type: 10, .. })
            ));
            assert!(s.malformed_tags.is_empty());
        }
    }

    #[test]
    fn rational_as_shot_neutral_reads_without_integer_division() {
        // AsShotNeutral is unsigned RATIONAL, and NON-integral — 606276/1000000
        // is exactly the kind of value `uints()` rejects as
        // `MalformedRationalValue`. `rationals()` keeps it verbatim.
        let asn: &[(u32, u32)] = &[(606276, 1000000), (1000000, 1000000), (461885, 1000000)];
        let b = Build::new(false, 8);
        let block = b.rational_bytes(asn);
        let mut entries = sensor(&b);
        entries.push((TAG_AS_SHOT_NEUTRAL, TYPE_RATIONAL, 3, 300));
        let data = b.ifd(8, &entries, 0).data_at(300, &block).done();

        let c = Container::parse(&data).unwrap();
        let s = c.sensor().unwrap();
        assert_eq!(
            s.as_shot_neutral,
            Some(vec![
                Rational {
                    num: 606276,
                    den: 1000000
                },
                Rational {
                    num: 1000000,
                    den: 1000000
                },
                Rational {
                    num: 461885,
                    den: 1000000
                },
            ])
        );
        // The contrast, on the SAME entry: integer division would have rejected
        // it outright.
        let entry = c.ifd0().unwrap().entry(TAG_AS_SHOT_NEUTRAL).unwrap();
        assert!(matches!(
            c.uints(entry),
            Err(Error::MalformedRationalValue { .. })
        ));
        assert!(c.rationals(entry).is_ok());
        assert!(s.malformed_tags.is_empty());
    }

    #[test]
    fn a_malformed_color_matrix_costs_the_field_not_the_file() {
        // ColorMatrix1 present but typed LONG (4), not SRATIONAL/RATIONAL —
        // `rationals()` rejects the type, so the field is dropped and recorded,
        // and the file still reads with every other field intact (`DEC-012`).
        let b = Build::new(false, 8);
        let block = b.longs_bytes(&[1, 2, 3, 4, 5, 6, 7, 8, 9]);
        let mut entries = sensor(&b);
        entries.push((TAG_COLOR_MATRIX_1, TYPE_LONG, 9, 300));
        let data = b.ifd(8, &entries, 0).data_at(300, &block).done();

        let s = Container::parse(&data).unwrap().sensor().unwrap();
        assert_eq!(s.color_matrix_1, None);
        assert!(s.malformed_tags.contains(&TAG_COLOR_MATRIX_1));
        // The file did not error, and an unrelated field is intact.
        assert_eq!(s.width, 4);
    }

    // ── calibration (SPEC-085 AC1, DEC-076 §1) ──────────────────────────────

    /// A diagonal calibration as `n/10000` SRATIONALs (the Pixel 4a's shape).
    const CC1: &[(i32, i32)] = &[
        (10235, 10000),
        (0, 10000),
        (0, 10000),
        (0, 10000),
        (10000, 10000),
        (0, 10000),
        (0, 10000),
        (0, 10000),
        (9555, 10000),
    ];
    /// A non-diagonal calibration, signed entries included.
    const CC2: &[(i32, i32)] = &[
        (10340, 10000),
        (-120, 10000),
        (0, 10000),
        (35, 10000),
        (10000, 10000),
        (0, 10000),
        (0, 10000),
        (-7, 10000),
        (9764, 10000),
    ];
    const AB: &[(u32, u32)] = &[(11, 10), (1, 1), (9, 10)];

    // ── SPEC-132: `Container::doubles` (DEC-110 item 9) ─────────────────────

    /// A container whose IFD0 (at 8) holds one entry `(51041, field_type,
    /// count, 100)`, with `payload` at offset 100.
    fn doubles_container(big: bool, field_type: u16, count: u32, payload: &[u8]) -> Vec<u8> {
        Build::new(big, 8)
            .ifd(8, &[(TAG_NOISE_PROFILE, field_type, count, 100)], 0)
            .data_at(100, payload)
            .done()
    }

    fn read_doubles(data: &[u8]) -> Result<Vec<f64>, Error> {
        let c = Container::parse(data).unwrap();
        let entry = c.ifd0().unwrap().entry(TAG_NOISE_PROFILE).unwrap();
        c.doubles(entry)
    }

    #[test]
    fn doubles_reads_both_byte_orders() {
        let values = [
            2.5e-4,
            -0.0,
            f64::from_bits(1),
            f64::from_bits(0x7ff8_0000_0000_0001),
        ];
        for big in [false, true] {
            let payload: Vec<u8> = values
                .iter()
                .flat_map(|v| {
                    if big {
                        v.to_bits().to_be_bytes()
                    } else {
                        v.to_bits().to_le_bytes()
                    }
                })
                .collect();
            let data = doubles_container(big, TYPE_DOUBLE, 4, &payload);
            let got: Vec<u64> = read_doubles(&data)
                .unwrap()
                .iter()
                .map(|v| v.to_bits())
                .collect();
            let want: Vec<u64> = values.iter().map(|v| v.to_bits()).collect();
            assert_eq!(got, want, "big-endian: {big}");
        }
    }

    #[test]
    fn doubles_rejects_other_types_before_the_payload() {
        // The payload is NOT written, so a reader that touched it first would
        // report `Truncated`; the type check must answer first.
        for field_type in [TYPE_RATIONAL, TYPE_SRATIONAL, 11, TYPE_LONG] {
            let data = Build::new(false, 8)
                .ifd(8, &[(TAG_NOISE_PROFILE, field_type, 2, 0xFFFF_FF00)], 0)
                .done();
            let got = read_doubles(&data);
            assert!(
                matches!(
                    got,
                    Err(Error::UnexpectedFieldType { tag: TAG_NOISE_PROFILE, field_type: t })
                        if t == field_type
                ),
                "type {field_type}: {got:?}"
            );
        }
    }

    #[test]
    fn doubles_caps_the_count() {
        let count = u32::try_from(MAX_TAG_VALUES + 1).unwrap();
        let data = doubles_container(false, TYPE_DOUBLE, count, &[0; 16]);
        let got = read_doubles(&data);
        assert!(
            matches!(
                got,
                Err(Error::TagTooLarge { tag: TAG_NOISE_PROFILE, count: c, limit: MAX_TAG_VALUES })
                    if c == count
            ),
            "{got:?}"
        );
    }

    #[test]
    fn doubles_rejects_a_short_payload() {
        // Two doubles need 16 bytes at 100; the file ends 12 bytes in.
        let data = doubles_container(false, TYPE_DOUBLE, 2, &[0; 12]);
        assert!(
            matches!(
                read_doubles(&data),
                Err(Error::Truncated { at: 100, len: 16 })
            ),
            "{:?}",
            read_doubles(&data)
        );
    }

    fn rationals_of(pairs: &[(i32, i32)]) -> Vec<Rational> {
        pairs
            .iter()
            .map(|&(num, den)| Rational { num, den })
            .collect()
    }

    #[test]
    fn the_five_calibration_tags_read_on_a_writer_fixture() {
        // Both byte orders. The camera signature is ASCII and the profile
        // signature BYTE, both external and NUL-terminated, so both field types
        // and the NUL cut are exercised on the same file.
        for big in [false, true] {
            let b = Build::new(big, 8);
            // A 3-plane CFA plane, so 9 and 3 entries are the DNG counts
            // (`DEC-078` §7.1(b), `SPEC-089`).
            let mut entries = cfa_sensor(&b);
            entries.push((TAG_CAMERA_CALIBRATION_1, TYPE_SRATIONAL, 9, 400));
            entries.push((TAG_CAMERA_CALIBRATION_2, TYPE_SRATIONAL, 9, 480));
            entries.push((TAG_ANALOG_BALANCE, TYPE_RATIONAL, 3, 560));
            entries.push((TAG_CAMERA_CALIBRATION_SIGNATURE, TYPE_ASCII, 10, 600));
            entries.push((TAG_PROFILE_CALIBRATION_SIGNATURE, TYPE_BYTE, 10, 620));
            let cc1 = b.srational_bytes(CC1);
            let cc2 = b.srational_bytes(CC2);
            let ab = b.rational_bytes(AB);
            let data = b
                .ifd(8, &entries, 0)
                .data_at(400, &cc1)
                .data_at(480, &cc2)
                .data_at(560, &ab)
                .data_at(600, b"com.adobe\0")
                .data_at(620, b"com.adobe\0")
                .done();

            let s = Container::parse(&data).unwrap().sensor().unwrap();
            assert_eq!(s.camera_calibration_1, Some(rationals_of(CC1)));
            assert_eq!(s.camera_calibration_2, Some(rationals_of(CC2)));
            assert_eq!(
                s.analog_balance,
                Some(vec![
                    Rational { num: 11, den: 10 },
                    Rational { num: 1, den: 1 },
                    Rational { num: 9, den: 10 },
                ])
            );
            assert_eq!(
                s.camera_calibration_signature.as_deref(),
                Some(&b"com.adobe"[..])
            );
            assert_eq!(
                s.profile_calibration_signature.as_deref(),
                Some(&b"com.adobe"[..])
            );
            assert!(s.malformed_tags.is_empty(), "{:?}", s.malformed_tags);
        }
    }

    #[test]
    fn a_signature_is_cut_at_its_first_nul_inline_or_without_one() {
        // Inline (count 3 ≤ 4 bytes): "ab\0" reads "ab". A BYTE signature with
        // no NUL at all reads whole, and bytes after an embedded NUL are dropped.
        let b = Build::new(false, 8);
        let mut entries = sensor(&b);
        entries.push((
            TAG_CAMERA_CALIBRATION_SIGNATURE,
            TYPE_ASCII,
            3,
            b.bytes_word([b'a', b'b', 0, 0]),
        ));
        entries.push((TAG_PROFILE_CALIBRATION_SIGNATURE, TYPE_BYTE, 6, 600));
        let data = b.ifd(8, &entries, 0).data_at(600, b"xy\0zzz").done();
        let s = Container::parse(&data).unwrap().sensor().unwrap();
        assert_eq!(s.camera_calibration_signature.as_deref(), Some(&b"ab"[..]));
        assert_eq!(s.profile_calibration_signature.as_deref(), Some(&b"xy"[..]));

        let b = Build::new(true, 8);
        let mut entries = sensor(&b);
        entries.push((
            TAG_CAMERA_CALIBRATION_SIGNATURE,
            TYPE_BYTE,
            4,
            b.bytes_word(*b"wxyz"),
        ));
        let data = b.ifd(8, &entries, 0).done();
        let s = Container::parse(&data).unwrap().sensor().unwrap();
        assert_eq!(
            s.camera_calibration_signature.as_deref(),
            Some(&b"wxyz"[..])
        );
        assert_eq!(s.profile_calibration_signature, None);
        assert!(s.malformed_tags.is_empty());
    }

    #[test]
    fn a_wrong_typed_calibration_tag_costs_its_field_not_the_file() {
        // Each tag present with a type it may not have: the calibrations and
        // AnalogBalance as LONG, the signatures as SHORT and as UNDEFINED. Every
        // one is `None` and recorded, and the file still reads (`DEC-012`).
        let b = Build::new(false, 8);
        let mut entries = sensor(&b);
        entries.push((TAG_CAMERA_CALIBRATION_1, TYPE_LONG, 9, 400));
        entries.push((TAG_CAMERA_CALIBRATION_2, TYPE_SHORT, 9, 440));
        entries.push((TAG_ANALOG_BALANCE, TYPE_LONG, 3, 480));
        entries.push((
            TAG_CAMERA_CALIBRATION_SIGNATURE,
            TYPE_SHORT,
            2,
            b.two_shorts_word(97, 98),
        ));
        entries.push((
            TAG_PROFILE_CALIBRATION_SIGNATURE,
            TYPE_UNDEFINED,
            2,
            b.bytes_word([b'a', b'b', 0, 0]),
        ));
        let longs = b.longs_bytes(&[1, 2, 3, 4, 5, 6, 7, 8, 9]);
        let data = b
            .ifd(8, &entries, 0)
            .data_at(400, &longs)
            .data_at(440, &longs)
            .data_at(480, &longs)
            .done();
        let s = Container::parse(&data).unwrap().sensor().unwrap();
        assert_eq!(s.camera_calibration_1, None);
        assert_eq!(s.camera_calibration_2, None);
        assert_eq!(s.analog_balance, None);
        assert_eq!(s.camera_calibration_signature, None);
        assert_eq!(s.profile_calibration_signature, None);
        for tag in [
            TAG_CAMERA_CALIBRATION_1,
            TAG_CAMERA_CALIBRATION_2,
            TAG_ANALOG_BALANCE,
            TAG_CAMERA_CALIBRATION_SIGNATURE,
            TAG_PROFILE_CALIBRATION_SIGNATURE,
        ] {
            assert!(s.malformed_tags.contains(&tag), "{tag} not recorded");
        }
        assert_eq!(s.width, 4);
    }

    #[test]
    fn absent_calibration_tags_are_none_not_malformed() {
        let b = Build::new(false, 8);
        let entries = sensor(&b);
        let data = b.ifd(8, &entries, 0).done();
        let s = Container::parse(&data).unwrap().sensor().unwrap();
        assert_eq!(s.camera_calibration_1, None);
        assert_eq!(s.camera_calibration_2, None);
        assert_eq!(s.analog_balance, None);
        assert_eq!(s.camera_calibration_signature, None);
        assert_eq!(s.profile_calibration_signature, None);
        assert!(s.malformed_tags.is_empty());
    }

    #[test]
    fn an_absent_forward_matrix_is_none_not_malformed() {
        // The plain LinearRaw plane carries no ForwardMatrix: absent reads
        // `None`, and an absent tag is NEVER recorded malformed (`DEC-015`).
        let b = Build::new(false, 8);
        let entries = sensor(&b);
        let data = b.ifd(8, &entries, 0).done();

        let s = Container::parse(&data).unwrap().sensor().unwrap();
        assert_eq!(s.forward_matrix_1, None);
        assert_eq!(s.forward_matrix_2, None);
        assert!(!s.malformed_tags.contains(&TAG_FORWARD_MATRIX_1));
        assert!(!s.malformed_tags.contains(&TAG_FORWARD_MATRIX_2));
    }

    #[test]
    fn per_channel_black_level_keeps_every_value() {
        // BlackLevel = four values (the Canon's shape). `black_levels` keeps
        // all four; the scalar `black_level` stays the first, unchanged.
        let b = Build::new(false, 8);
        let block = b.longs_bytes(&[2047, 2047, 2047, 2048]);
        let mut entries = sensor(&b);
        entries.push((TAG_BLACK_LEVEL, TYPE_LONG, 4, 300));
        let data = b.ifd(8, &entries, 0).data_at(300, &block).done();

        let s = Container::parse(&data).unwrap().sensor().unwrap();
        assert_eq!(s.black_levels, vec![2047, 2047, 2047, 2048]);
        assert_eq!(s.black_level, Some(2047));
        assert!(s.malformed_tags.is_empty());
    }

    // ── header ──────────────────────────────────────────────────────────────

    #[test]
    fn header_reads_both_byte_orders() {
        for big in [false, true] {
            let b = Build::new(big, 8);
            let entries = sensor(&b);
            let data = b.ifd(8, &entries, 0).done();
            let c = Container::parse(&data).unwrap();
            assert_eq!(
                c.byte_order(),
                if big {
                    ByteOrder::Big
                } else {
                    ByteOrder::Little
                }
            );
            assert_eq!(c.ifd0_offset(), 8);
            let s = c.sensor().unwrap();
            // The same plane must come out of MM and II alike; a byte-order
            // bug shows up here as 1024 instead of 4.
            assert_eq!((s.width, s.height, s.bits_per_sample), (4, 2, 14));
        }
    }

    #[test]
    fn empty_input_is_truncated_not_a_panic() {
        assert!(matches!(
            Container::parse(&[]),
            Err(Error::Truncated { .. })
        ));
    }

    #[test]
    fn a_non_tiff_mark_is_rejected() {
        assert!(matches!(
            Container::parse(b"XX\x2a\x00\x08\x00\x00\x00"),
            Err(Error::NotTiff { .. })
        ));
    }

    #[test]
    fn a_wrong_version_word_is_rejected() {
        assert!(matches!(
            Container::parse(b"II\x2b\x00\x08\x00\x00\x00"),
            Err(Error::UnsupportedTiffVersion { version: 43 })
        ));
    }

    #[test]
    fn an_ifd0_offset_of_zero_yields_no_ifds() {
        let data = Build::new(false, 0).done();
        let c = Container::parse(&data).unwrap();
        assert!(c.ifds().is_empty());
        assert!(c.ifd0().is_none());
        assert!(matches!(c.sensor(), Err(Error::NoSensorIfd)));
    }

    // ── bounds ──────────────────────────────────────────────────────────────

    #[test]
    fn an_ifd_offset_past_eof_is_truncated() {
        let data = Build::new(false, 0xFFFF_0000).done();
        assert!(matches!(
            Container::parse(&data),
            Err(Error::Truncated { .. })
        ));
    }

    #[test]
    fn an_entry_count_past_eof_is_truncated() {
        let mut data = Build::new(false, 8)
            .ifd(8, &[(TAG_IMAGE_WIDTH, TYPE_LONG, 1, 4)], 0)
            .done();
        data[8..10].copy_from_slice(&1000u16.to_le_bytes());
        assert!(matches!(
            Container::parse(&data),
            Err(Error::Truncated { .. })
        ));
    }

    #[test]
    fn a_payload_offset_past_eof_is_truncated() {
        let data = Build::new(false, 8)
            .ifd(8, &[(TAG_STRIP_OFFSETS, TYPE_LONG, 64, 0xFFFF_FF00)], 0)
            .done();
        // The walk itself succeeds — the entry table is intact.
        let c = Container::parse(&data).unwrap();
        let ifd = c.ifd0().unwrap();
        let entry = ifd.entry(TAG_STRIP_OFFSETS).unwrap();
        assert!(matches!(c.payload(entry), Err(Error::Truncated { .. })));
    }

    #[test]
    fn a_count_that_overflows_the_size_product_is_typed() {
        // u32::MAX LONGs is 16 GiB; the product must be computed in a width
        // that cannot wrap, and rejected rather than truncated.
        let data = Build::new(false, 8)
            .ifd(8, &[(TAG_STRIP_OFFSETS, TYPE_LONG, u32::MAX, 64)], 0)
            .done();
        let c = Container::parse(&data).unwrap();
        let entry = c.ifd0().unwrap().entry(TAG_STRIP_OFFSETS).unwrap();
        assert!(matches!(c.payload(entry), Err(Error::Truncated { .. })));
        assert!(matches!(c.uints(entry), Err(Error::TagTooLarge { .. })));
    }

    #[test]
    fn an_inline_value_is_read_from_the_entry_not_the_file() {
        let data = Build::new(false, 8)
            .ifd(8, &[(TAG_IMAGE_WIDTH, TYPE_LONG, 1, 0xDEAD_BEEF)], 0)
            .done();
        let c = Container::parse(&data).unwrap();
        let entry = c.ifd0().unwrap().entry(TAG_IMAGE_WIDTH).unwrap();
        assert_eq!(c.payload(entry).unwrap().len(), 4);
        assert_eq!(c.uints(entry).unwrap(), vec![0xDEAD_BEEFu32]);
    }

    #[test]
    fn an_unknown_field_type_costs_the_entry_not_the_file() {
        let data = Build::new(false, 8)
            .ifd(8, &[(60000, 250, 4, 400)], 0)
            .done();
        let c = Container::parse(&data).unwrap();
        let entry = c.ifd0().unwrap().entry(60000).unwrap();
        assert_eq!(entry.byte_len(), None);
        assert!(matches!(
            c.payload(entry),
            Err(Error::UnexpectedFieldType {
                field_type: 250,
                ..
            })
        ));
    }

    #[test]
    fn a_readable_type_this_module_does_not_widen_is_typed() {
        // SRATIONAL (10) has a known size, so `payload` works; `uints` is
        // what refuses, naming the type. `SPEC-007` reads plain RATIONAL (5)
        // — see `rational_default_crop_size_reads_or_costs_the_field` — but
        // the signed types and ASCII remain unimplemented.
        let data = Build::new(false, 8)
            .ifd(8, &[(TAG_BLACK_LEVEL, 10, 1, 200)], 0)
            .done();
        let c = Container::parse(&data).unwrap();
        let entry = c.ifd0().unwrap().entry(TAG_BLACK_LEVEL).unwrap();
        assert_eq!(entry.byte_len(), Some(8));
        assert!(matches!(
            c.uints(entry),
            Err(Error::UnexpectedFieldType { field_type: 10, .. })
        ));
    }

    // ── the guards ──────────────────────────────────────────────────────────

    #[test]
    fn a_self_referential_subifd_terminates() {
        let data = Build::new(false, 8)
            .ifd(8, &[(TAG_SUB_IFDS, TYPE_LONG, 1, 8)], 0)
            .done();
        assert!(matches!(
            Container::parse(&data),
            Err(Error::CyclicIfd { offset: 8 })
        ));
    }

    #[test]
    fn a_two_hop_subifd_cycle_terminates() {
        let data = Build::new(false, 8)
            .ifd(8, &[(TAG_SUB_IFDS, TYPE_LONG, 1, 200)], 0)
            .ifd(200, &[(TAG_SUB_IFDS, TYPE_LONG, 1, 8)], 0)
            .done();
        assert!(matches!(
            Container::parse(&data),
            Err(Error::CyclicIfd { offset: 8 })
        ));
    }

    #[test]
    fn a_chain_that_points_at_itself_terminates() {
        let data = Build::new(false, 8)
            .ifd(8, &[(TAG_IMAGE_WIDTH, TYPE_LONG, 1, 4)], 8)
            .done();
        assert!(matches!(
            Container::parse(&data),
            Err(Error::CyclicIfd { offset: 8 })
        ));
    }

    #[test]
    fn nesting_past_the_depth_limit_terminates() {
        let mut b = Build::new(false, 8);
        // One more level than MAX_IFD_DEPTH allows, each at a distinct offset
        // so the CYCLE guard cannot be what stops it — the depth guard must.
        for i in 0..=(MAX_IFD_DEPTH + 1) {
            let at = 8 + i * 40;
            b = b.ifd(at, &[(TAG_SUB_IFDS, TYPE_LONG, 1, at + 40)], 0);
        }
        let data = b.done();
        assert!(matches!(
            Container::parse(&data),
            Err(Error::IfdDepthExceeded {
                limit: MAX_IFD_DEPTH
            })
        ));
    }

    #[test]
    fn a_long_chain_stops_at_the_ifd_limit() {
        let mut b = Build::new(false, 8);
        let n = MAX_IFDS as u32 + 2;
        for i in 0..n {
            let at = 8 + i * 20;
            b = b.ifd(at, &[], at + 20);
        }
        let data = b.done();
        assert!(matches!(
            Container::parse(&data),
            Err(Error::TooManyIfds { limit: MAX_IFDS })
        ));
    }

    // ── selection ───────────────────────────────────────────────────────────

    #[test]
    fn the_sensor_is_chosen_by_rule_not_by_size() {
        // IFD0 is a 9999-wide reduced-resolution preview; the SubIFD is a
        // 4-wide LinearRaw plane. Largest-dimensions picks the preview, which
        // is the bug this rule exists to prevent.
        let b = Build::new(false, 8);
        let plane = sensor(&b);
        let data = b
            .ifd(
                8,
                &[
                    (TAG_NEW_SUBFILE_TYPE, TYPE_LONG, 1, 1),
                    (TAG_IMAGE_WIDTH, TYPE_LONG, 1, 9999),
                    (TAG_IMAGE_LENGTH, TYPE_LONG, 1, 9999),
                    (TAG_PHOTOMETRIC, TYPE_SHORT, 1, 6),
                    (TAG_SAMPLES_PER_PIXEL, TYPE_SHORT, 1, 3),
                    (TAG_SUB_IFDS, TYPE_LONG, 1, 200),
                ],
                0,
            )
            .ifd(200, &plane, 0)
            .done();
        let c = Container::parse(&data).unwrap();
        assert_eq!(c.sensor_candidates(), vec![1]);
        let s = c.sensor().unwrap();
        assert_eq!(s.width, 4);
        assert_eq!(s.ifd_index, 1);
    }

    #[test]
    fn an_absent_new_subfile_type_defaults_to_zero() {
        // A Pentax .PEF writes no NewSubfileType and puts the plane in IFD0.
        // TIFF 6.0's default of 0 is what finds it.
        let b = Build::new(false, 8);
        let mut entries = sensor(&b);
        entries.retain(|(tag, ..)| *tag != TAG_NEW_SUBFILE_TYPE);
        let data = b.ifd(8, &entries, 0).done();
        let c = Container::parse(&data).unwrap();
        assert_eq!(c.sensor().unwrap().ifd_index, 0);
    }

    #[test]
    fn a_reduced_resolution_linear_raw_ifd_is_not_the_sensor() {
        let b = Build::new(false, 8);
        let mut entries = sensor(&b);
        for e in entries.iter_mut() {
            if e.0 == TAG_NEW_SUBFILE_TYPE {
                e.3 = 1;
            }
        }
        let data = b.ifd(8, &entries, 0).done();
        let c = Container::parse(&data).unwrap();
        assert!(matches!(c.sensor(), Err(Error::NoSensorIfd)));
    }

    #[test]
    fn candidates_malformed_names_only_candidates() {
        // SPEC-004/FU-20: `is_sensor_ifd` used to read all three identifying
        // tags before combining them, so an IFD with a READABLE, disqualifying
        // `NewSubfileType == 1` (a preview) still reported `Unreadable` if its
        // `Photometric` also happened to be malformed — even though it was
        // never a real candidate. Two IFDs: index 0 is disqualified by a
        // readable tag and must never be named; index 1 has no disqualifying
        // tag and a genuinely unreadable `Photometric`, so it must be the
        // only entry in `candidates`.
        let b = Build::new(false, 8);
        let data = b
            .ifd(
                8,
                &[
                    (TAG_NEW_SUBFILE_TYPE, TYPE_LONG, 1, 1),
                    (TAG_PHOTOMETRIC, 250, 1, 0),
                ],
                200,
            )
            .ifd(200, &[(TAG_PHOTOMETRIC, 250, 1, 0)], 0)
            .done();
        let c = Container::parse(&data).unwrap();
        match c.sensor() {
            Err(Error::NoSensorIfdCandidatesMalformed { candidates }) => {
                assert_eq!(candidates, vec![(1, TAG_PHOTOMETRIC)]);
            }
            other => panic!("expected NoSensorIfdCandidatesMalformed naming only the real candidate, got {other:?}"),
        }
    }

    // ── the sensor summary ──────────────────────────────────────────────────

    #[test]
    fn compression_is_reported_and_the_unsupported_ones_are_refused() {
        for (code, expect) in [
            (1u32, Compression::Uncompressed),
            (7, Compression::Jpeg),
            (65535, Compression::Other(65535)),
        ] {
            let b = Build::new(false, 8);
            let mut entries = sensor(&b);
            for e in entries.iter_mut() {
                if e.0 == TAG_COMPRESSION {
                    e.3 = code;
                }
            }
            let data = b.ifd(8, &entries, 0).done();
            let c = Container::parse(&data).unwrap();
            let s = c.sensor().unwrap();
            assert_eq!(s.compression, expect);
            assert_eq!(s.compression.code(), code);
            if code == 1 {
                assert!(s.require_uncompressed().is_ok());
            } else {
                assert!(matches!(
                    s.require_uncompressed(),
                    Err(Error::UnsupportedCompression { compression }) if compression == code
                ));
            }
        }
    }

    #[test]
    fn the_layer0_packing_arithmetic_closes() {
        let b = Build::new(false, 8);
        let entries = sensor(&b);
        let data = b.ifd(8, &entries, 0).done();
        let s = Container::parse(&data).unwrap().sensor().unwrap();
        // 4 x 2 x 14 bits = 112 bits = 14 bytes == StripByteCounts.
        assert_eq!(s.packed_bits().unwrap(), 112);
        assert_eq!(s.strip_byte_counts, vec![14]);
        assert_eq!(
            s.packed_bits().unwrap(),
            u64::from(s.strip_byte_counts[0]) * 8
        );
    }

    #[test]
    fn a_missing_required_tag_names_itself() {
        let b = Build::new(false, 8);
        let mut entries = sensor(&b);
        entries.retain(|(tag, ..)| *tag != TAG_IMAGE_WIDTH);
        let data = b.ifd(8, &entries, 0).done();
        let c = Container::parse(&data).unwrap();
        assert!(matches!(
            c.sensor(),
            Err(Error::MissingTag {
                tag: TAG_IMAGE_WIDTH
            })
        ));
    }

    #[test]
    fn malformed_tag_costs_only_that_tag() {
        // BlackLevelRepeatDim with count 1 where DNG requires 2 — the Pentax
        // K-3 III Monochrome's real defect, in miniature. DEC-012.
        let b = Build::new(false, 8);
        let mut entries = sensor(&b);
        let word = b.short_word(1);
        entries.push((TAG_BLACK_LEVEL_REPEAT_DIM, TYPE_SHORT, 1, word));
        let data = b.ifd(8, &entries, 0).done();
        let s = Container::parse(&data).unwrap().sensor().unwrap();
        assert_eq!(s.black_level_repeat_dim, None);
        assert_eq!(s.malformed_tags, vec![TAG_BLACK_LEVEL_REPEAT_DIM]);
        // and the rest of the plane still read
        assert_eq!(s.width, 4);
    }

    #[test]
    fn malformed_interpretation_tag_costs_only_the_field() {
        // BlackLevel with a field type TIFF does not define at all — not a
        // count mismatch, the broader class `DEC-012`'s amendment and
        // `SPEC-004`/FU-17 are about. An interpretation tag's read failure of
        // ANY kind costs that field, never the file.
        let b = Build::new(false, 8);
        let mut entries = sensor(&b);
        entries.push((TAG_BLACK_LEVEL, 250, 1, 0));
        let data = b.ifd(8, &entries, 0).done();
        let s = Container::parse(&data).unwrap().sensor().unwrap();
        assert_eq!(s.black_level, None);
        assert_eq!(s.malformed_tags, vec![TAG_BLACK_LEVEL]);
        // and the rest of the plane still read
        assert_eq!(s.width, 4);
    }

    #[test]
    fn malformed_structural_tag_is_still_fatal() {
        // The other direction of the same boundary: RowsPerStrip stays
        // structural under `DEC-012`'s amendment, so the SAME kind of
        // malformed-field-type read that costs BlackLevel above must fail
        // the whole file here. Every corpus file is single-strip, so this
        // classification is untested by real data — this fixture is the
        // only evidence for it; do not soften it on the strength of a green
        // corpus (HANDOFF-017).
        let b = Build::new(false, 8);
        let mut entries = sensor(&b);
        entries.push((TAG_ROWS_PER_STRIP, 250, 1, 0));
        let data = b.ifd(8, &entries, 0).done();
        let c = Container::parse(&data).unwrap();
        assert!(matches!(
            c.sensor(),
            Err(Error::UnexpectedFieldType {
                tag: TAG_ROWS_PER_STRIP,
                field_type: 250,
            })
        ));
    }

    // `SPEC-008`: `RowsPerStrip` was the ONLY structural tag with a
    // softening-fails test (`malformed_structural_tag_is_still_fatal` above).
    // Measured before this spec: softening `Compression`, `StripOffsets`,
    // `StripByteCounts` or `BitsPerSample` to tolerant left the full 58-test
    // suite green. `Compression` is the dangerous one — softened, it
    // defaults to 1 (uncompressed), `require_uncompressed()` passes, and
    // STAGE-002 would read JPEG bytes as raw samples. All four go through
    // `uints()` and propagate with `?` the same as `RowsPerStrip`
    // (`required_scalar()` for `BitsPerSample`, `scalar()?` for
    // `Compression`, `values()` for `StripOffsets`/`StripByteCounts`), so
    // the same fixture shape pins all four the same way.
    //
    // `SamplesPerPixel` and `Photometric` are deliberately NOT here — see the
    // comment on `Sensor::samples_per_pixel`'s construction in `sensor()`:
    // they are equivalent mutants, unkillable by construction.

    #[test]
    fn structural_compression_bad_type_is_fatal() {
        let b = Build::new(false, 8);
        let mut entries = sensor(&b);
        entries.retain(|(tag, ..)| *tag != TAG_COMPRESSION);
        entries.push((TAG_COMPRESSION, 250, 1, 0));
        let data = b.ifd(8, &entries, 0).done();
        let c = Container::parse(&data).unwrap();
        assert!(matches!(
            c.sensor(),
            Err(Error::UnexpectedFieldType {
                tag: TAG_COMPRESSION,
                field_type: 250,
            })
        ));
    }

    #[test]
    fn structural_strip_offsets_bad_type_is_fatal() {
        let b = Build::new(false, 8);
        let mut entries = sensor(&b);
        entries.retain(|(tag, ..)| *tag != TAG_STRIP_OFFSETS);
        entries.push((TAG_STRIP_OFFSETS, 250, 1, 0));
        let data = b.ifd(8, &entries, 0).done();
        let c = Container::parse(&data).unwrap();
        assert!(matches!(
            c.sensor(),
            Err(Error::UnexpectedFieldType {
                tag: TAG_STRIP_OFFSETS,
                field_type: 250,
            })
        ));
    }

    #[test]
    fn structural_strip_byte_counts_bad_type_is_fatal() {
        let b = Build::new(false, 8);
        let mut entries = sensor(&b);
        entries.retain(|(tag, ..)| *tag != TAG_STRIP_BYTE_COUNTS);
        entries.push((TAG_STRIP_BYTE_COUNTS, 250, 1, 0));
        let data = b.ifd(8, &entries, 0).done();
        let c = Container::parse(&data).unwrap();
        assert!(matches!(
            c.sensor(),
            Err(Error::UnexpectedFieldType {
                tag: TAG_STRIP_BYTE_COUNTS,
                field_type: 250,
            })
        ));
    }

    #[test]
    fn structural_bits_per_sample_bad_type_is_fatal() {
        let b = Build::new(false, 8);
        let mut entries = sensor(&b);
        entries.retain(|(tag, ..)| *tag != TAG_BITS_PER_SAMPLE);
        entries.push((TAG_BITS_PER_SAMPLE, 250, 1, 0));
        let data = b.ifd(8, &entries, 0).done();
        let c = Container::parse(&data).unwrap();
        assert!(matches!(
            c.sensor(),
            Err(Error::UnexpectedFieldType {
                tag: TAG_BITS_PER_SAMPLE,
                field_type: 250,
            })
        ));
    }

    #[test]
    fn a_well_formed_fixed_length_tag_is_reported() {
        let b = Build::new(false, 8);
        let mut entries = sensor(&b);
        entries.push((TAG_ACTIVE_AREA, TYPE_LONG, 4, 600));
        let mut data = b.ifd(8, &entries, 0).done();
        data.resize(616, 0);
        for (i, v) in [0u32, 0, 2, 4].iter().enumerate() {
            let at = 600 + i * 4;
            data[at..at + 4].copy_from_slice(&v.to_le_bytes());
        }
        let s = Container::parse(&data).unwrap().sensor().unwrap();
        assert_eq!(
            s.active_area,
            Some(ActiveArea {
                top: 0,
                left: 0,
                bottom: 2,
                right: 4
            })
        );
        assert!(s.malformed_tags.is_empty());
    }

    /// Write `values` as consecutive RATIONAL (numerator, denominator) pairs
    /// starting at byte offset `at`, resizing `data` to fit.
    fn write_rationals(data: &mut Vec<u8>, at: usize, values: &[(u32, u32)]) {
        let end = at + values.len() * 8;
        if data.len() < end {
            data.resize(end, 0);
        }
        for (i, (num, den)) in values.iter().enumerate() {
            let pair_at = at + i * 8;
            data[pair_at..pair_at + 4].copy_from_slice(&num.to_le_bytes());
            data[pair_at + 4..pair_at + 8].copy_from_slice(&den.to_le_bytes());
        }
    }

    #[test]
    fn rational_default_crop_size_reads_or_costs_the_field() {
        // SPEC-004/FU-17: DNG permits DefaultCropSize as RATIONAL, and
        // TYPE_RATIONAL was not read at all before SPEC-007. Both directions
        // of the boundary, one fixture family: an exact integral RATIONAL
        // reads correctly; a zero denominator costs the field alone — the
        // file still reads.
        let good = {
            let b = Build::new(false, 8);
            let mut entries = sensor(&b);
            entries.push((TAG_DEFAULT_CROP_SIZE, TYPE_RATIONAL, 2, 600));
            let mut data = b.ifd(8, &entries, 0).done();
            // The Q2 Monochrom's real crop size (docs/measured-q2m-dng.md),
            // read as RATIONAL rather than the LONG every corpus file uses.
            write_rationals(&mut data, 600, &[(8368, 1), (5584, 1)]);
            data
        };
        let s = Container::parse(&good).unwrap().sensor().unwrap();
        assert_eq!(
            s.default_crop_size,
            Some(DefaultCropSize {
                width: 8368,
                height: 5584
            })
        );
        assert!(s.malformed_tags.is_empty());

        let malformed = {
            let b = Build::new(false, 8);
            let mut entries = sensor(&b);
            entries.push((TAG_DEFAULT_CROP_SIZE, TYPE_RATIONAL, 2, 600));
            let mut data = b.ifd(8, &entries, 0).done();
            // Zero denominator — a malformed SHAPE, not a missing structure.
            write_rationals(&mut data, 600, &[(5, 0), (5, 1)]);
            data
        };
        let s = Container::parse(&malformed).unwrap().sensor().unwrap();
        assert_eq!(s.default_crop_size, None);
        assert_eq!(s.malformed_tags, vec![TAG_DEFAULT_CROP_SIZE]);
        // and the rest of the plane still read
        assert_eq!(s.width, 4);
    }

    #[test]
    fn a_non_integral_rational_also_costs_the_field() {
        // The other malformed shape criterion 3 names: denominator nonzero
        // but the ratio is not a whole number (5/2, not 2 or 3).
        let b = Build::new(false, 8);
        let mut entries = sensor(&b);
        entries.push((TAG_DEFAULT_CROP_SIZE, TYPE_RATIONAL, 2, 600));
        let mut data = b.ifd(8, &entries, 0).done();
        write_rationals(&mut data, 600, &[(5, 2), (5, 1)]);
        let s = Container::parse(&data).unwrap().sensor().unwrap();
        assert_eq!(s.default_crop_size, None);
        assert_eq!(s.malformed_tags, vec![TAG_DEFAULT_CROP_SIZE]);
    }

    #[test]
    fn rational_denominator_is_actually_divided() {
        // `SPEC-008`/FU-5: every well-formed RATIONAL fixture before this one
        // used denominator 1 (see `rational_default_crop_size_reads_or_costs_the_field`
        // above: `(8368, 1), (5584, 1)`), so a mutant that pushed the
        // numerator and never divided would still pass all 58 tests.
        // 16736/2 = 8368 pins the division: if a mutant returned the
        // numerator unchanged, this asserts 16736, not 8368, and fails.
        let b = Build::new(false, 8);
        let mut entries = sensor(&b);
        entries.push((TAG_DEFAULT_CROP_SIZE, TYPE_RATIONAL, 2, 600));
        let mut data = b.ifd(8, &entries, 0).done();
        write_rationals(&mut data, 600, &[(16736, 2), (5584, 1)]);
        let s = Container::parse(&data).unwrap().sensor().unwrap();
        assert_eq!(
            s.default_crop_size,
            Some(DefaultCropSize {
                width: 8368,
                height: 5584
            })
        );
        assert!(s.malformed_tags.is_empty());
    }

    #[test]
    fn subifds_rational_is_rejected() {
        // `SPEC-007`/FU-4: `uints()`'s RATIONAL widening was GLOBAL, so a
        // `SubIFDs` entry encoded as RATIONAL 400/2 (= 200, a valid-looking —
        // and here, actually correct — offset) walked the SubIFD instead of
        // failing the container, where `main` returned
        // `Err(UnexpectedFieldType)`. `DEC-012` names `SubIFDs` structural;
        // the acceptance must be per-tag, not global — `is_structural_tag`.
        let b = Build::new(false, 8);
        let plane = sensor(&b);
        let mut data = b
            .ifd(
                8,
                &[
                    (TAG_NEW_SUBFILE_TYPE, TYPE_LONG, 1, 1),
                    (TAG_SUB_IFDS, TYPE_RATIONAL, 1, 600),
                ],
                0,
            )
            .ifd(200, &plane, 0)
            .done();
        write_rationals(&mut data, 600, &[(400, 2)]);
        assert!(matches!(
            Container::parse(&data),
            Err(Error::UnexpectedFieldType {
                tag: TAG_SUB_IFDS,
                field_type: TYPE_RATIONAL,
            })
        ));
    }

    #[test]
    fn opcode_list_presence_is_reported_without_decoding_them() {
        let b = Build::new(false, 8);
        let mut entries = sensor(&b);
        entries.push((TAG_OPCODE_LIST_1, TYPE_UNDEFINED, 4, 0));
        entries.push((TAG_OPCODE_LIST_3, TYPE_UNDEFINED, 4, 0));
        let data = b.ifd(8, &entries, 0).done();
        let s = Container::parse(&data).unwrap().sensor().unwrap();
        assert_eq!(s.opcode_lists, [true, false, true]);
    }

    #[test]
    fn opcode_list_2_bytes_are_kept_when_readable() {
        // SPEC-054 / DEC-049: list 2 is no longer dropped on read.
        let b = Build::new(false, 8);
        let mut entries = sensor(&b);
        entries.push((TAG_OPCODE_LIST_2, TYPE_UNDEFINED, 4, 0x0102_0304));
        let data = b.ifd(8, &entries, 0).done();
        let s = Container::parse(&data).unwrap().sensor().unwrap();
        assert_eq!(s.opcode_lists, [false, true, false]);
        assert_eq!(s.opcode_list_2.as_deref().map(<[u8]>::len), Some(4));
        assert!(s.malformed_tags.is_empty());
    }

    #[test]
    fn malformed_opcode_list_2_costs_the_field_alone() {
        // DEC-012 parity with lists 1 and 3: a present-but-unreadable entry
        // (payload past EOF) is `None` + recorded, and the plane survives.
        let b = Build::new(false, 8);
        let mut entries = sensor(&b);
        entries.push((TAG_OPCODE_LIST_2, TYPE_UNDEFINED, 64, 0x7fff_0000));
        let data = b.ifd(8, &entries, 0).done();
        let s = Container::parse(&data).unwrap().sensor().unwrap();
        assert_eq!(s.opcode_lists, [false, true, false]);
        assert_eq!(s.opcode_list_2, None);
        assert_eq!(s.malformed_tags, vec![TAG_OPCODE_LIST_2]);
    }

    #[test]
    fn orientation_comes_from_ifd0_when_the_plane_is_a_subifd() {
        let b = Build::new(false, 8);
        let plane = sensor(&b);
        let word = b.short_word(6);
        let data = b
            .ifd(
                8,
                &[
                    (TAG_NEW_SUBFILE_TYPE, TYPE_LONG, 1, 1),
                    (TAG_ORIENTATION, TYPE_SHORT, 1, word),
                    (TAG_SUB_IFDS, TYPE_LONG, 1, 200),
                ],
                0,
            )
            .ifd(200, &plane, 0)
            .done();
        let s = Container::parse(&data).unwrap().sensor().unwrap();
        assert_eq!(s.orientation, Some(6));
    }

    #[test]
    fn malformed_orientation_on_ifd0_keeps_the_plane() {
        // SPEC-004/FU-16: sensor() used to read Orientation from IFD0 with a
        // bare `?`, so a malformed tag on a NON-SENSOR IFD discarded an
        // already-located plane. DEC-012: Orientation is interpretation-class
        // — malformed costs the field, never the plane.
        let b = Build::new(false, 8);
        let plane = sensor(&b);
        let data = b
            .ifd(
                8,
                &[
                    (TAG_NEW_SUBFILE_TYPE, TYPE_LONG, 1, 1),
                    (TAG_ORIENTATION, 250, 1, 0), // unreadable field type
                    (TAG_SUB_IFDS, TYPE_LONG, 1, 200),
                ],
                0,
            )
            .ifd(200, &plane, 0)
            .done();
        let c = Container::parse(&data).unwrap();
        assert_eq!(c.sensor_candidates(), vec![1]);
        let s = c.sensor().unwrap();
        assert_eq!(s.orientation, None);
        assert_eq!(s.malformed_tags, vec![TAG_ORIENTATION]);
        // and the plane is still located and read
        assert_eq!(s.width, 4);
    }

    #[test]
    fn orientation_costed_once_when_plane_is_ifd0() {
        // `SPEC-008`/FU-1: the Pentax `.PEF` corpus shape — the plane IS
        // IFD0, so there is only ONE `Orientation` entry to read, not two
        // (an "IFD0 first" try followed by a "sensor IFD" fallback that
        // happens to be the SAME entry). Before this fix the fallback
        // re-read the identical malformed entry and pushed `TAG_ORIENTATION`
        // a second time: `malformed_tags == [274, 274]`.
        let b = Build::new(false, 8);
        let mut entries = sensor(&b);
        entries.push((TAG_ORIENTATION, 250, 1, 0)); // unreadable field type
        let data = b.ifd(8, &entries, 0).done();
        let c = Container::parse(&data).unwrap();
        assert_eq!(c.sensor_candidates(), vec![0]);
        let s = c.sensor().unwrap();
        assert_eq!(s.orientation, None);
        assert_eq!(s.malformed_tags, vec![TAG_ORIENTATION]);
        // and the plane is still located and read
        assert_eq!(s.width, 4);
    }

    #[test]
    fn wellformed_orientation_is_not_recorded_malformed() {
        // `SPEC-008`/FU-2: IFD0's `Orientation` is malformed, but the sensor
        // IFD (a DIFFERENT ifd — a SubIFD, unlike the fixture above) carries
        // its OWN well-formed `Orientation`. The field is recovered, not
        // dropped: `orientation` must read `Some(6)` and `malformed_tags`
        // must NOT carry `TAG_ORIENTATION` — before this fix it did, even
        // though a good value was found and used.
        let b = Build::new(false, 8);
        let mut plane = sensor(&b);
        let word = b.short_word(6);
        plane.push((TAG_ORIENTATION, TYPE_SHORT, 1, word));
        let data = b
            .ifd(
                8,
                &[
                    (TAG_NEW_SUBFILE_TYPE, TYPE_LONG, 1, 1),
                    (TAG_ORIENTATION, 250, 1, 0), // malformed, on IFD0
                    (TAG_SUB_IFDS, TYPE_LONG, 1, 200),
                ],
                0,
            )
            .ifd(200, &plane, 0)
            .done();
        let c = Container::parse(&data).unwrap();
        // `SPEC-009`/AC5: this test's whole premise is that the SENSOR PLANE
        // is the SubIFD at index 1, not IFD0 — IFD0's `NewSubfileType = 1`
        // disqualifies it as a candidate. Unasserted, that premise could
        // silently rot (e.g. if `NewSubfileType`'s value stopped disqualifying
        // IFD0) and this test would still pass for the wrong reason: IFD0's
        // own malformed `Orientation` would then BE the plane's read, with no
        // recovery happening at all.
        assert_eq!(c.sensor_candidates(), vec![1]);
        let s = c.sensor().unwrap();
        assert_eq!(s.orientation, Some(6));
        assert!(s.malformed_tags.is_empty());
    }

    #[test]
    fn subifd_offsets_are_walked_in_order_and_recorded_with_their_parent() {
        let b = Build::new(false, 8);
        let plane = sensor(&b);
        let mut data = b
            .ifd(
                8,
                &[
                    (TAG_NEW_SUBFILE_TYPE, TYPE_LONG, 1, 1),
                    (TAG_SUB_IFDS, TYPE_LONG, 2, 600),
                ],
                0,
            )
            .ifd(200, &plane, 0)
            .ifd(400, &[(TAG_IMAGE_WIDTH, TYPE_LONG, 1, 7)], 0)
            .done();
        data.resize(608, 0);
        data[600..604].copy_from_slice(&200u32.to_le_bytes());
        data[604..608].copy_from_slice(&400u32.to_le_bytes());
        let c = Container::parse(&data).unwrap();
        assert_eq!(c.ifds().len(), 3);
        assert_eq!(c.ifds()[1].offset(), 200);
        assert_eq!(c.ifds()[1].depth(), 1);
        assert_eq!(c.ifds()[1].parent(), Some(0));
        assert_eq!(c.ifds()[2].offset(), 400);
    }

    #[test]
    fn every_error_variant_this_module_returns_displays_something() {
        // Display is the only surface a consumer has for these; an empty one
        // is a silent error (constraint: errors carry their context).
        let errors = [
            Error::Truncated { at: 1, len: 2 },
            Error::NotTiff { mark: *b"XX" },
            Error::UnsupportedTiffVersion { version: 43 },
            Error::CyclicIfd { offset: 8 },
            Error::IfdDepthExceeded { limit: 8 },
            Error::TooManyIfds { limit: 512 },
            Error::UnexpectedFieldType {
                tag: 1,
                field_type: 250,
            },
            Error::ValueOverflow { tag: 1 },
            Error::MalformedRationalValue {
                tag: 1,
                numerator: 5,
                denominator: 0,
            },
            Error::TagTooLarge {
                tag: 1,
                count: 2,
                limit: 3,
            },
            Error::MissingTag { tag: 256 },
            Error::OffsetOutOfRange { offset: 9 },
            Error::NoSensorIfd,
            Error::NoSensorIfdCandidatesMalformed {
                candidates: vec![(0, TAG_PHOTOMETRIC)],
            },
            Error::UnsupportedCompression { compression: 7 },
        ];
        for e in &errors {
            assert!(!e.to_string().is_empty(), "{e:?} has an empty Display");
        }
    }

    #[test]
    fn every_structural_tag_rejects_a_rational() {
        // `SPEC-009` AC1/AC2 — `DEC-012`'s amended Structure row, written out
        // HERE independently of `is_structural_tag()`. `SPEC-008` measured
        // that exactly one of the eleven (`TAG_SUB_IFDS`) was enforced by any
        // test: deleting the other ten from `is_structural_tag()` left 66/66
        // (now 96/96) green. `AGENTS.md` §16 rule 1: this list must NOT be
        // derived by iterating `is_structural_tag()` — that would make
        // deleting a tag delete its own coverage, which is the exact defect
        // this test exists to close.
        //
        // Fourteen tags are `sensor()`-plane entries (`sensor()`'s uints() call is
        // interpret-phase); `TAG_SUB_IFDS` is walk-phase — its `uints()` call
        // happens INSIDE `Container::parse` itself, before there is ever a
        // `Container` to read an `Entry` back out of — so it is checked
        // separately below, against `Container::parse`'s own error.
        const STRUCTURAL_TAGS: [u16; 15] = [
            TAG_NEW_SUBFILE_TYPE,
            TAG_IMAGE_WIDTH,
            TAG_IMAGE_LENGTH,
            TAG_BITS_PER_SAMPLE,
            TAG_COMPRESSION,
            TAG_PHOTOMETRIC,
            TAG_STRIP_OFFSETS,
            TAG_SAMPLES_PER_PIXEL,
            TAG_ROWS_PER_STRIP,
            TAG_STRIP_BYTE_COUNTS,
            TAG_TILE_WIDTH,
            TAG_TILE_LENGTH,
            TAG_TILE_OFFSETS,
            TAG_TILE_BYTE_COUNTS,
            TAG_SUB_IFDS,
        ];

        for &tag in &STRUCTURAL_TAGS {
            if tag == TAG_SUB_IFDS {
                let b = Build::new(false, 8);
                let plane = sensor(&b);
                let mut data = b
                    .ifd(
                        8,
                        &[
                            (TAG_NEW_SUBFILE_TYPE, TYPE_LONG, 1, 1),
                            (TAG_SUB_IFDS, TYPE_RATIONAL, 1, 600),
                        ],
                        0,
                    )
                    .ifd(200, &plane, 0)
                    .done();
                // A valid-looking offset (400/2 = 200, the real plane's
                // offset) — exactly `SPEC-007/FU-4`'s measured hazard: a
                // RATIONAL `SubIFDs` that decodes to a plausible value.
                write_rationals(&mut data, 600, &[(400, 2)]);
                assert!(
                    matches!(
                        Container::parse(&data),
                        Err(Error::UnexpectedFieldType {
                            tag: TAG_SUB_IFDS,
                            field_type: TYPE_RATIONAL,
                        })
                    ),
                    "TAG_SUB_IFDS did not reject a RATIONAL entry"
                );
                continue;
            }

            let b = Build::new(false, 8);
            let mut entries = sensor(&b);
            let mut replaced = false;
            for e in entries.iter_mut() {
                if e.0 == tag {
                    *e = (tag, TYPE_RATIONAL, 1, 600);
                    replaced = true;
                    break;
                }
            }
            if !replaced {
                // `TAG_ROWS_PER_STRIP` is optional and absent from `sensor()`'s
                // baseline entries — add it rather than replace it.
                entries.push((tag, TYPE_RATIONAL, 1, 600));
            }
            let mut data = b.ifd(8, &entries, 0).done();
            write_rationals(&mut data, 600, &[(2, 2)]);

            let c = Container::parse(&data).unwrap();
            let entry = c.ifd0().unwrap().entry(tag).unwrap();
            let result = c.uints(entry);
            assert!(
                matches!(
                    result,
                    Err(Error::UnexpectedFieldType { tag: t, field_type: TYPE_RATIONAL }) if t == tag
                ),
                "tag {tag} did not reject a RATIONAL entry via uints(): {result:?}"
            );
        }
    }

    #[test]
    fn an_interpretation_tag_still_accepts_a_rational() {
        // `SPEC-009` AC2's other direction. A test that only proves rejection
        // would also pass if `uints()` rejected RATIONAL universally — which
        // would silently undo `SPEC-007`'s widening. `TAG_BLACK_LEVEL` is
        // `DEC-012` Interpretation class and is not in `is_structural_tag()`.
        let b = Build::new(false, 8);
        let mut entries = sensor(&b);
        entries.push((TAG_BLACK_LEVEL, TYPE_RATIONAL, 1, 600));
        let mut data = b.ifd(8, &entries, 0).done();
        write_rationals(&mut data, 600, &[(510, 2)]);
        let c = Container::parse(&data).unwrap();
        let entry = c.ifd0().unwrap().entry(TAG_BLACK_LEVEL).unwrap();
        assert_eq!(c.uints(entry).unwrap(), vec![255]);
    }

    #[test]
    fn orientation_malformed_on_both_ifds_is_costed_once() {
        // `SPEC-009` AC3 / `SPEC-008` FU-2: a malformed `Orientation` on BOTH
        // `IFD0` and the SubIFD plane — the one path `SPEC-008/FU-1`'s fix
        // never had a fixture for. Measured (`SPEC-009` Implementation
        // Context): splitting the combined `malformed.push` into one push per
        // erroring read reproduces `SPEC-007/FU-1`'s exact `[274, 274]` defect
        // and leaves all 96 tests green, because every existing fixture has
        // at most ONE of the two reads error. `malformed_tags` must carry
        // `TAG_ORIENTATION` exactly ONCE.
        let b = Build::new(false, 8);
        let mut plane = sensor(&b);
        plane.push((TAG_ORIENTATION, 250, 1, 0)); // malformed, on the SubIFD plane too
        let data = b
            .ifd(
                8,
                &[
                    (TAG_NEW_SUBFILE_TYPE, TYPE_LONG, 1, 1),
                    (TAG_ORIENTATION, 250, 1, 0), // malformed, on IFD0
                    (TAG_SUB_IFDS, TYPE_LONG, 1, 200),
                ],
                0,
            )
            .ifd(200, &plane, 0)
            .done();
        let c = Container::parse(&data).unwrap();
        assert_eq!(c.sensor_candidates(), vec![1]);
        let s = c.sensor().unwrap();
        assert_eq!(s.orientation, None);
        assert_eq!(s.malformed_tags, vec![TAG_ORIENTATION]);
        // and the plane is still located and read
        assert_eq!(s.width, 4);
    }

    #[test]
    fn a_malformed_sensor_orientation_with_a_good_ifd0_value_is_silently_dropped() {
        // `SPEC-009` AC4 / `SPEC-008` FU-3, decided by `DEC-015`: a
        // well-formed `IFD0` `Orientation` with an ERRORING sensor-IFD read
        // yields `Some(v)` and an EMPTY `malformed_tags` — Option B, "a value
        // found means silence". `malformed_tags` names a field whose value
        // was actually lost, not every tag any read of which ever errored;
        // that is what keeps `DEC-014`'s oracle exemption sound (recording
        // this tag would make the live oracle stop checking `Orientation` on
        // a file where our reader actually HAS a value for it).
        let b = Build::new(false, 8);
        let mut plane = sensor(&b);
        plane.push((TAG_ORIENTATION, 250, 1, 0)); // malformed, on the SubIFD plane
        let word = b.short_word(6);
        let data = b
            .ifd(
                8,
                &[
                    (TAG_NEW_SUBFILE_TYPE, TYPE_LONG, 1, 1),
                    (TAG_ORIENTATION, TYPE_SHORT, 1, word), // well-formed, on IFD0
                    (TAG_SUB_IFDS, TYPE_LONG, 1, 200),
                ],
                0,
            )
            .ifd(200, &plane, 0)
            .done();
        let c = Container::parse(&data).unwrap();
        assert_eq!(c.sensor_candidates(), vec![1]);
        let s = c.sensor().unwrap();
        assert_eq!(s.orientation, Some(6));
        assert!(s.malformed_tags.is_empty());
    }
}
