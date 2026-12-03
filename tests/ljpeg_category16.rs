//! `SPEC-117` — a pre-1.1 DNG's lossless-JPEG category-16 code decodes by its
//! own convention (`DEC-098`).
//!
//! ITU-T T.81 H.1.2.2 says a lossless difference of category `SSSS` 16 carries
//! no extra bits: the difference is 32768. Adobe's encoder before DNG 1.1 wrote
//! 16 extra bits after the code anyway, and Adobe's DNG SDK still reads them
//! when IFD0's `DNGVersion` is below 1.1.0.0. irradiance now does the same: a
//! Compression-7 plane in a DNG before 1.1 reads 16 extra bits and `EXTEND`s
//! them, on strips and tiles; every other input (a DNG 1.1 or later, or one
//! with no or a malformed `DNGVersion`) follows T.81 as before.
//!
//! Tier A. Every stream below is a `const` byte array copied from SPEC-117's
//! Context, where it was encoded by hand: each difference's category and extra
//! bits written from T.81 F.1.2.1 (Table F.1), each code from the DHT given by
//! Annex C's canonical assignment, the legacy streams adding
//! `0111111111111111` after each category-16 code, then padded with 1-bits and
//! `0xFF`-stuffed (F.1.2.3). No encoder in this crate or its tests built any of
//! them, and every expected sample was worked before any decoder ran, so the
//! oracle never runs the code under test (AGENTS.md §16 rule 5). Adobe
//! `dng_validate` 1.7.1 agreed with every expected value at design; it is a
//! local cross-check only, never part of a test.
//!
//! **The frame (all streams but T):** SOF-3, P = 16, X = 4, Y = 2, Nf = 1,
//! predictor 1, Pt = 0, no restart interval.
//!
//! **Table A** (`BITS` L2 = 1, L3 = 5; `HUFFVAL` 16 1 2 3 7 15): `16 → 00`,
//! `1 → 010`, `2 → 011`, `3 → 100`, `7 → 101`, `15 → 110`; `111` unused.
//!
//! **Table B** (`BITS` L2 = 2, L3 = 3, L4 = 1, L5 = 1; `HUFFVAL` 16 14 1 2 3 7
//! 15): `16 → 00`, `14 → 01`, `1 → 100`, `2 → 101`, `3 → 110`, `7 → 1110`,
//! `15 → 11110`; `11111` unused.

#[path = "support/tiff.rs"]
mod tiff;

use std::num::NonZeroU32;

use irradiance::ifd::{ByteOrder, Container, TAG_DNG_VERSION};
use irradiance::plane::{units, unpack_into, unpack_unit_into};
use irradiance::Error;
use tiff::Order;

// ─────────────────────────────────────────────────────────────────────────────
// The streams (SPEC-117 Context, "The streams"), FF D8 to FF D9
// ─────────────────────────────────────────────────────────────────────────────

/// A-T81: table A, T.81. The samples C, `0 5 32773 32770 / 32768 100 101
/// 65535`, have the differences (mod 2^16) 32768, +5, 32768, −3 / 32768,
/// −32668, +1, −102, so the entropy bits are `00 100101 00 01100 / 00
/// 110000000001100011 0101 1010011001` and seven pad 1s.
#[rustfmt::skip]
const A_T81: [u8; 62] = [
    0xFF, 0xD8,
    0xFF, 0xC3, 0x00, 0x0B, 0x10, 0x00, 0x02, 0x00, 0x04, 0x01, 0x01, 0x11, 0x00,
    0xFF, 0xC4, 0x00, 0x19, 0x00,
    0x00, 0x01, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x10, 0x01, 0x02, 0x03, 0x07, 0x0F,
    0xFF, 0xDA, 0x00, 0x08, 0x01, 0x01, 0x00, 0x01, 0x00, 0x00,
    0x25, 0x18, 0x60, 0x0C, 0x6B, 0x4C, 0xFF, 0x00,
    0xFF, 0xD9,
];

/// A-LEGACY: A-T81's samples under table A, each category-16 code `00`
/// followed by the 16 bits `0111111111111111` (`0x7FFF`, which `EXTEND`s to
/// −32768, the difference 32768 mod 2^16).
#[rustfmt::skip]
const A_LEGACY: [u8; 71] = [
    0xFF, 0xD8,
    0xFF, 0xC3, 0x00, 0x0B, 0x10, 0x00, 0x02, 0x00, 0x04, 0x01, 0x01, 0x11, 0x00,
    0xFF, 0xC4, 0x00, 0x19, 0x00,
    0x00, 0x01, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x10, 0x01, 0x02, 0x03, 0x07, 0x0F,
    0xFF, 0xDA, 0x00, 0x08, 0x01, 0x01, 0x00, 0x01, 0x00, 0x00,
    0x1F, 0xFF, 0x00, 0xE5, 0x1F, 0xFF, 0x00, 0xD8, 0x3F, 0xFF, 0x00, 0xE0, 0x0C, 0x6B, 0x4C,
    0xFF, 0x00,
    0xFF, 0xD9,
];

/// B-T81: the samples C under table B, T.81.
#[rustfmt::skip]
const B_T81: [u8; 62] = [
    0xFF, 0xD8,
    0xFF, 0xC3, 0x00, 0x0B, 0x10, 0x00, 0x02, 0x00, 0x04, 0x01, 0x01, 0x11, 0x00,
    0xFF, 0xC4, 0x00, 0x1A, 0x00,
    0x00, 0x02, 0x03, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x10, 0x0E, 0x01, 0x02, 0x03, 0x07, 0x0F,
    0xFF, 0xDA, 0x00, 0x08, 0x01, 0x01, 0x00, 0x01, 0x00, 0x00,
    0x35, 0x28, 0x78, 0x03, 0x1C, 0xF1, 0x9F,
    0xFF, 0xD9,
];

/// B-LEGACY: the samples C under table B, each category-16 code followed by
/// `0x7FFF`. Read by T.81 the 16 legacy bits are table B's category-14 code
/// `01` plus 14 extra bits, a difference of +16383, which is `main`'s silent
/// misreading `0 16383 16388 49156 / 16383 16380 49148 65531`.
#[rustfmt::skip]
const B_LEGACY: [u8; 71] = [
    0xFF, 0xD8,
    0xFF, 0xC3, 0x00, 0x0B, 0x10, 0x00, 0x02, 0x00, 0x04, 0x01, 0x01, 0x11, 0x00,
    0xFF, 0xC4, 0x00, 0x1A, 0x00,
    0x00, 0x02, 0x03, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x10, 0x0E, 0x01, 0x02, 0x03, 0x07, 0x0F,
    0xFF, 0xDA, 0x00, 0x08, 0x01, 0x01, 0x00, 0x01, 0x00, 0x00,
    0x1F, 0xFF, 0x00, 0xF5, 0x1F, 0xFF, 0x00, 0xE8, 0x3F, 0xFF, 0x00, 0xF8, 0x03, 0x1C, 0xF1,
    0x9F,
    0xFF, 0xD9,
];

/// X (payloads): every sample of category 16 under table A, each code `00`
/// followed by a different payload: `0000 8000 FFFF 1234 / 7FFF ABCD 4000
/// C000`. By `EXTEND(V, 16)` the differences are −65535, +32768, +65535,
/// −60875 / −32768, +43981, −49151, +49152.
#[rustfmt::skip]
const X_PAYLOADS: [u8; 74] = [
    0xFF, 0xD8,
    0xFF, 0xC3, 0x00, 0x0B, 0x10, 0x00, 0x02, 0x00, 0x04, 0x01, 0x01, 0x11, 0x00,
    0xFF, 0xC4, 0x00, 0x19, 0x00,
    0x00, 0x01, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x10, 0x01, 0x02, 0x03, 0x07, 0x0F,
    0xFF, 0xDA, 0x00, 0x08, 0x01, 0x01, 0x00, 0x01, 0x00, 0x00,
    0x00, 0x00, 0x08, 0x00, 0x03, 0xFF, 0x00, 0xFC, 0x12, 0x34, 0x1F, 0xFF, 0x00, 0xCA, 0xBC,
    0xD1, 0x00, 0x00, 0xC0, 0x00,
    0xFF, 0xD9,
];

/// T (truncated): a 1 × 1 frame under table A whose one category-16 code `00`
/// is followed by only 8 payload bits `01111111`, then 1-bit padding and EOI.
#[rustfmt::skip]
const T_TRUNCATED: [u8; 57] = [
    0xFF, 0xD8,
    0xFF, 0xC3, 0x00, 0x0B, 0x10, 0x00, 0x01, 0x00, 0x01, 0x01, 0x01, 0x11, 0x00,
    0xFF, 0xC4, 0x00, 0x19, 0x00,
    0x00, 0x01, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x10, 0x01, 0x02, 0x03, 0x07, 0x0F,
    0xFF, 0xDA, 0x00, 0x08, 0x01, 0x01, 0x00, 0x01, 0x00, 0x00,
    0x1F, 0xFF, 0x00,
    0xFF, 0xD9,
];

/// RST-LEGACY (added at the SPEC-117 ship, verify note N-3): table A with a
/// restart interval of 4 MCUs, one row (`DRI` `FF DD 00 04 00 04` before the
/// SOS, whole rows per DEC-096). Both rows hold `0 5 32773 32770`, and each
/// row starts an interval, so each predicts its first sample from 2^15: the
/// differences are 32768, +5, 32768, −3 in both. Legacy row bits: `00
/// 0111111111111111 100 101 00 0111111111111111 011 00` (47 bits) and one
/// pad 1, so `1F FF 00 E5 1F FF 00 D9`, then `RST0` and the same row again.
#[rustfmt::skip]
const RST_LEGACY: [u8; 78] = [
    0xFF, 0xD8,
    0xFF, 0xC3, 0x00, 0x0B, 0x10, 0x00, 0x02, 0x00, 0x04, 0x01, 0x01, 0x11, 0x00,
    0xFF, 0xC4, 0x00, 0x19, 0x00,
    0x00, 0x01, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x10, 0x01, 0x02, 0x03, 0x07, 0x0F,
    0xFF, 0xDD, 0x00, 0x04, 0x00, 0x04,
    0xFF, 0xDA, 0x00, 0x08, 0x01, 0x01, 0x00, 0x01, 0x00, 0x00,
    0x1F, 0xFF, 0x00, 0xE5, 0x1F, 0xFF, 0x00, 0xD9,
    0xFF, 0xD0,
    0x1F, 0xFF, 0x00, 0xE5, 0x1F, 0xFF, 0x00, 0xD9,
    0xFF, 0xD9,
];

/// RST-T81: RST-LEGACY's samples and restart interval by T.81. Row bits: `00
/// 100101 00 01100` (15 bits) and one pad 1, so `25 19` per row.
#[rustfmt::skip]
const RST_T81: [u8; 66] = [
    0xFF, 0xD8,
    0xFF, 0xC3, 0x00, 0x0B, 0x10, 0x00, 0x02, 0x00, 0x04, 0x01, 0x01, 0x11, 0x00,
    0xFF, 0xC4, 0x00, 0x19, 0x00,
    0x00, 0x01, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x10, 0x01, 0x02, 0x03, 0x07, 0x0F,
    0xFF, 0xDD, 0x00, 0x04, 0x00, 0x04,
    0xFF, 0xDA, 0x00, 0x08, 0x01, 0x01, 0x00, 0x01, 0x00, 0x00,
    0x25, 0x19,
    0xFF, 0xD0,
    0x25, 0x19,
    0xFF, 0xD9,
];

/// The samples RST-LEGACY and RST-T81 code.
const R: [u16; 8] = [0, 5, 32773, 32770, 0, 5, 32773, 32770];

/// The samples C every stream but X, T and the restart streams codes.
const C: [u16; 8] = [0, 5, 32773, 32770, 32768, 100, 101, 65535];

/// X's samples, from the predictions of the frame (2^15 first, `Ra` along a
/// row, `Rb` for row 1's first sample): 32768 − 65535, then + 32768, + 65535,
/// − 60875 / 32769 − 32768, + 43981, − 49151, + 49152, each mod 2^16.
const X_SAMPLES: [u16; 8] = [32769, 1, 0, 4661, 1, 43982, 60367, 43983];

/// B-LEGACY read by T.81 (worked by hand at design): the 16 legacy bits are a
/// category-14 code plus 14 extra bits, +16383, one sample late each time.
const B_LEGACY_READ_BY_T81: [u16; 8] = [0, 16383, 16388, 49156, 16383, 16380, 49148, 65531];

// ─────────────────────────────────────────────────────────────────────────────
// The DNG wrapper
// ─────────────────────────────────────────────────────────────────────────────

/// What the fixture's IFD0 says about `DNGVersion` (tag 50706).
#[derive(Debug, Clone, Copy)]
enum Version {
    /// No `DNGVersion` tag.
    Absent,
    /// Four BYTEs, the well-formed shape.
    Bytes([u8; 4]),
    /// Type SHORT (malformed: the tag is four BYTEs). Its value is 0x0100, so
    /// a reader that took it anyway would see something below 1.1.
    Short,
    /// Type BYTE but count 3 (malformed), the bytes `1 0 0`.
    Count3,
}

const V1_0: Version = Version::Bytes([1, 0, 0, 0]);
const V1_1: Version = Version::Bytes([1, 1, 0, 0]);
const V1_4: Version = Version::Bytes([1, 4, 0, 0]);

/// Where the stream sits in the file: clear of the 8-byte header and IFD0.
const STREAM_AT: u32 = 256;

const TILE_WIDTH: u16 = 322;
const TILE_LENGTH: u16 = 323;
const TILE_OFFSETS: u16 = 324;
const TILE_BYTE_COUNTS: u16 = 325;

/// A one-IFD monochrome `LinearRaw` DNG whose Compression-7 plane is `stream`,
/// as the single strip or, when `tiled`, the single tile covering the plane.
fn dng(
    order: Order,
    (width, height): (u32, u32),
    stream: &[u8],
    version: Version,
    tiled: bool,
) -> Vec<u8> {
    let mut entries = tiff::compression7_entries(order, width, height, 16);
    let len = stream.len() as u32;
    if tiled {
        entries.extend([
            tiff::long(TILE_WIDTH, width),
            tiff::long(TILE_LENGTH, height),
            tiff::long(TILE_OFFSETS, STREAM_AT),
            tiff::long(TILE_BYTE_COUNTS, len),
        ]);
    } else {
        entries.extend([
            tiff::long(tiff::STRIP_OFFSETS, STREAM_AT),
            tiff::long(tiff::STRIP_BYTE_COUNTS, len),
        ]);
    }
    match version {
        Version::Absent => {}
        Version::Bytes(v) => entries.push(tiff::inline_bytes(TAG_DNG_VERSION, v, 4, order)),
        Version::Short => entries.push(tiff::short(TAG_DNG_VERSION, 0x0100, order)),
        Version::Count3 => {
            entries.push(tiff::inline_bytes(TAG_DNG_VERSION, [1, 0, 0, 0], 3, order))
        }
    }
    entries.sort_by_key(|e| e.tag); // TIFF 6.0 §2: ascending tag order
    let mut data = tiff::tiff(order, 8, &[tiff::Ifd::new(8, entries, 0)]);
    assert!(
        data.len() <= STREAM_AT as usize,
        "the IFD overran the stream"
    );
    data.resize(STREAM_AT as usize, 0);
    data.extend_from_slice(stream);
    data
}

/// The 4 × 2 frame every stream but T codes.
const FRAME: (u32, u32) = (4, 2);

fn byte_order(order: Order) -> ByteOrder {
    match order {
        Order::Little => ByteOrder::Little,
        Order::Big => ByteOrder::Big,
    }
}

/// Every DNG case runs in both byte orders.
const ORDERS: [Order; 2] = [Order::Little, Order::Big];

/// The band sizes every fixture is decoded at through `units`.
const BANDS: [u32; 2] = [1, u32::MAX];

/// Decode `file` through `unpack_into`, and through `units` at every band of
/// [`BANDS`] with `unpack_unit_into` on each unit, collecting each outcome.
/// A `units` outcome is the first unit error, or the assembled plane.
fn decode_all(file: &[u8], order: Order) -> Vec<(String, Result<Vec<u16>, Error>)> {
    let container = Container::parse(file).expect("the fixture parses");
    let sensor = container.sensor().expect("the fixture has a sensor IFD");
    let bo = byte_order(order);
    let n = sensor.width as usize * sensor.height as usize;
    let mut out = Vec::new();

    let mut whole = vec![0xBEEF_u16; n];
    let r = unpack_into(&sensor, bo, file, &mut whole).map(|()| whole);
    out.push(("unpack_into".to_owned(), r));

    for band in BANDS {
        let max = NonZeroU32::new(band).expect("non-zero");
        let list: Vec<_> = match units(&sensor, file, max) {
            Ok(it) => it.collect(),
            Err(e) => {
                out.push((format!("units band {band}"), Err(e)));
                continue;
            }
        };
        let mut plane = vec![0xBEEF_u16; n];
        let mut r = Ok(());
        for unit in &list {
            let at = unit.row_start as usize * sensor.width as usize;
            let len = unit.samples(sensor.width).expect("the band fits");
            r = unpack_unit_into(&sensor, bo, file, unit, &mut plane[at..at + len]);
            if r.is_err() {
                break;
            }
        }
        out.push((format!("units band {band}"), r.map(|()| plane)));
    }
    out
}

/// Every entry point decodes `file` to exactly `expected`.
fn assert_decodes(name: &str, file: &[u8], order: Order, expected: &[u16]) {
    for (path, r) in decode_all(file, order) {
        match r {
            Ok(plane) => assert_eq!(plane, expected, "{name} ({order:?}): {path}"),
            Err(e) => panic!("{name} ({order:?}): {path} gave Err({e:?}), want {expected:?}"),
        }
    }
}

/// Every entry point refuses `file` with an error `is_it` accepts.
fn assert_fails(name: &str, file: &[u8], order: Order, want: &str, is_it: fn(&Error) -> bool) {
    for (path, r) in decode_all(file, order) {
        assert!(
            matches!(&r, Err(e) if is_it(e)),
            "{name} ({order:?}): {path} gave {r:?}, want {want}"
        );
    }
}

fn is_unexpected_eoi(e: &Error) -> bool {
    matches!(e, Error::LjpegUnexpectedMarker { marker: 0xD9 })
}

fn is_invalid_huffman_table(e: &Error) -> bool {
    matches!(e, Error::LjpegInvalidHuffmanTable)
}

// ─────────────────────────────────────────────────────────────────────────────
// The tests
// ─────────────────────────────────────────────────────────────────────────────

/// AC1. B-LEGACY and A-LEGACY, each the single strip of a DNG 1.0.0.0, decode
/// to C. On `main` B-LEGACY gives index 1 = 16383 (want 5) and A-LEGACY is
/// `LjpegInvalidHuffmanTable` (it meets table A's unused all-ones code).
#[test]
fn legacy_category16_decodes_in_a_dng_1_0_strip() {
    for order in ORDERS {
        let b = dng(order, FRAME, &B_LEGACY, V1_0, false);
        assert_decodes("B-LEGACY strip, DNG 1.0", &b, order, &C);
        let a = dng(order, FRAME, &A_LEGACY, V1_0, false);
        assert_decodes("A-LEGACY strip, DNG 1.0", &a, order, &C);
    }
}

/// AC1's X. The 16 bits are decoded by `EXTEND(V, 16)`, not skipped: a reader
/// that skipped them would give 32768 at index 0, and one that took `V`
/// without `EXTEND` would give 32768 + 0. On `main` index 0 is 0.
#[test]
fn legacy_category16_decodes_all_16_payload_bits() {
    for order in ORDERS {
        let x = dng(order, FRAME, &X_PAYLOADS, V1_0, false);
        assert_decodes("X strip, DNG 1.0", &x, order, &X_SAMPLES);
    }
}

/// AC2. B-LEGACY and X as one 4 × 2 tile of a DNG 1.0.0.0 decode as the
/// strips do. On `main`, as the strips.
#[test]
fn legacy_category16_decodes_in_a_dng_1_0_tile() {
    for order in ORDERS {
        let b = dng(order, FRAME, &B_LEGACY, V1_0, true);
        assert_decodes("B-LEGACY tile, DNG 1.0", &b, order, &C);
        let x = dng(order, FRAME, &X_PAYLOADS, V1_0, true);
        assert_decodes("X tile, DNG 1.0", &x, order, &X_SAMPLES);
    }
}

/// AC3. From DNG 1.1.0.0 a category-16 code carries no extra bits (T.81):
/// A-T81 and B-T81 at 1.1 and 1.4 decode to C, B-LEGACY at 1.1 is read by
/// T.81, and A-LEGACY at 1.1 meets table A's unused code. Green on `main`.
#[test]
fn category16_follows_t81_from_dng_1_1() {
    for order in ORDERS {
        for version in [V1_1, V1_4] {
            for tiled in [false, true] {
                let a = dng(order, FRAME, &A_T81, version, tiled);
                assert_decodes(&format!("A-T81 {version:?} tiled {tiled}"), &a, order, &C);
                let b = dng(order, FRAME, &B_T81, version, tiled);
                assert_decodes(&format!("B-T81 {version:?} tiled {tiled}"), &b, order, &C);
            }
        }
        let b = dng(order, FRAME, &B_LEGACY, V1_1, false);
        assert_decodes("B-LEGACY, DNG 1.1", &b, order, &B_LEGACY_READ_BY_T81);
        let a = dng(order, FRAME, &A_LEGACY, V1_1, false);
        assert_fails(
            "A-LEGACY, DNG 1.1",
            &a,
            order,
            "LjpegInvalidHuffmanTable",
            is_invalid_huffman_table,
        );
    }
}

/// AC4. No `DNGVersion`, or a malformed one (type SHORT, or count 3), follows
/// T.81. Each malformed shape would read as below 1.1 if it were taken, so a
/// reader that took it would fail here. Green on `main`.
#[test]
fn versionless_category16_follows_t81() {
    for order in ORDERS {
        for version in [Version::Absent, Version::Short, Version::Count3] {
            let a = dng(order, FRAME, &A_T81, version, false);
            assert_decodes(&format!("A-T81 {version:?}"), &a, order, &C);
            let b = dng(order, FRAME, &B_T81, version, false);
            assert_decodes(&format!("B-T81 {version:?}"), &b, order, &C);
        }
        let b = dng(order, FRAME, &B_LEGACY, Version::Absent, false);
        assert_decodes("B-LEGACY, no version", &b, order, &B_LEGACY_READ_BY_T81);
    }
}

/// AC5. The version is compared as a version: 1.0.255.255 and 0.9.0.0 are
/// below 1.1.0.0, so B-LEGACY decodes to C. On `main` both give the T.81
/// misreading.
#[test]
fn dng_version_compares_as_a_version() {
    for order in ORDERS {
        for v in [[1, 0, 255, 255], [0, 9, 0, 0]] {
            let b = dng(order, FRAME, &B_LEGACY, Version::Bytes(v), false);
            assert_decodes(&format!("B-LEGACY, DNG {v:?}"), &b, order, &C);
        }
    }
}

/// AC6. T's category-16 code is followed by only 8 of its 16 payload bits
/// before EOI: a typed error, as for any other truncated category. (Adobe's
/// SDK pads the missing bits; irradiance keeps its own truncation rule.) On
/// `main` it is `Ok` with sample 0.
#[test]
fn a_truncated_legacy_payload_is_a_typed_error() {
    for order in ORDERS {
        let t = dng(order, (1, 1), &T_TRUNCATED, V1_0, false);
        assert_fails(
            "T, DNG 1.0",
            &t,
            order,
            "LjpegUnexpectedMarker { marker: 0xD9 }",
            is_unexpected_eoi,
        );
    }
}

/// AC7. A T.81 stream labelled DNG 1.0 is read by the legacy rule, as the SDK
/// reads it (Q4: the label is trusted). Worked by hand: A-T81's first code
/// `00` takes the next 16 bits `1001010001100001` (0x9461, +37985) as its
/// payload, and the misread stream runs into EOI. On `main` it is `Ok` with C.
///
/// B-T81 too (added at the SPEC-117 ship, verify note N-3), worked by hand:
/// its first code `00` takes `1101010010100001` (0xD4A1, +54433), giving
/// 21665; then `1110` (7) with `0000000` (−127), 21538; then `01` (14) with
/// `10001110011110` (+9118), 30656; then `00` (16), whose 16 payload bits run
/// into EOI after 9. Adobe `dng_validate` gives the same three samples, then
/// pads.
#[test]
fn a_t81_stream_labelled_dng_1_0_is_read_by_the_legacy_rule() {
    for order in ORDERS {
        for (name, stream) in [("A-T81", &A_T81), ("B-T81", &B_T81)] {
            let file = dng(order, FRAME, stream, V1_0, false);
            assert_fails(
                &format!("{name}, DNG 1.0"),
                &file,
                order,
                "LjpegUnexpectedMarker { marker: 0xD9 }",
                is_unexpected_eoi,
            );
        }
    }
}

/// A restart interval under the legacy convention (added at the SPEC-117
/// ship, verify note N-3). RST-LEGACY in a DNG 1.0 decodes to R: the reader
/// keeps the convention across `RST0`, and each interval's first category-16
/// code reads its 16 bits. RST-T81 in a DNG 1.1 is the T.81 control. Adobe
/// `dng_validate` gives R for both.
#[test]
fn a_legacy_restart_interval_decodes_in_a_dng_1_0_strip() {
    for order in ORDERS {
        let legacy = dng(order, FRAME, &RST_LEGACY, V1_0, false);
        assert_decodes("RST-LEGACY strip, DNG 1.0", &legacy, order, &R);
        let t81 = dng(order, FRAME, &RST_T81, V1_1, false);
        assert_decodes("RST-T81 strip, DNG 1.1", &t81, order, &R);
    }
}
