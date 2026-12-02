//! `SPEC-116` — an uncompressed sub-byte row starts on a byte (`DEC-097`).
//!
//! TIFF 6.0 (1992), Section 3, Compression = 1: samples are packed as tightly
//! as possible into bytes, leaving unused bits only at the end of a row. A
//! 12- or 14-bit row whose `width × bits` is not a multiple of 8 therefore ends
//! on a padded byte, and the next row starts on a fresh one. The continuous
//! strip form (one bitstream per strip, padded once at its end) is never valid.
//!
//! Tier A. Every strip below is a `const` byte array copied from SPEC-116's
//! Context, where it was packed by hand from bit strings: each sample written
//! MSB-first in `bits` binary digits, each row zero-padded to a multiple of 8,
//! the rows concatenated. No packer in this crate or its tests built any of
//! them, and every expected sample was picked before the bytes were written, so
//! the oracle never runs the code under test (AGENTS.md §16 rule 5). The bytes
//! are wrapped in a minimal one-IFD `LinearRaw` DNG with the tier-A TIFF
//! support, as `tests/plane_units.rs`'s `Dng` does.

#[path = "support/tiff.rs"]
mod tiff;

use std::num::NonZeroU32;

use irradiance::ifd::{ByteOrder, Container, TAG_ROWS_PER_STRIP};
use irradiance::plane::{units, unpack_into, unpack_unit_into, validate};
use irradiance::Error;
use tiff::Order;

// ─────────────────────────────────────────────────────────────────────────────
// The fixtures (SPEC-116 Context, "The bytes")
// ─────────────────────────────────────────────────────────────────────────────

/// P strip 0, and P4 strip 0: 14-bit, 5 samples a row (70 bits, 9 bytes, 2
/// unused bits a row).
#[rustfmt::skip]
const P_STRIP_0: [u8; 18] = [
    0x00, 0x04, 0x00, 0x20, 0x00, 0xC0, 0x04, 0x00, 0x14, // row 0: 1 2 3 4 5
    0xFF, 0xFE, 0x00, 0x05, 0x55, 0x4A, 0xAA, 0x04, 0x00, // row 1: 16383 8192 5461 2730 256
];

/// P4 strip 1.
#[rustfmt::skip]
const P4_STRIP_1: [u8; 18] = [
    0x00, 0x24, 0x00, 0x80, 0x01, 0xC0, 0x06, 0x00, 0x14, // row 2: 9 8 7 6 5
    0x40, 0x00, 0x00, 0x1C, 0x00, 0x00, 0x03, 0xAA, 0xA8, // row 3: 4096 1 12288 3 10922
];

/// Q strip 0: 12-bit, 3 samples a row (36 bits, 5 bytes, 4 unused bits a row).
#[rustfmt::skip]
const Q_STRIP_0: [u8; 20] = [
    0x12, 0x34, 0x56, 0x78, 0x90, // row 0: 0x123 0x456 0x789 (291 1110 1929)
    0xAB, 0xCD, 0xEF, 0x00, 0x10, // row 1: 2748 3567 1
    0xFF, 0xF8, 0x00, 0x7F, 0xF0, // row 2: 4095 2048 2047
    0x01, 0x00, 0x20, 0x03, 0x00, // row 3: 16 32 48
];

/// R strip 0: Q's rows 0 and 1.
#[rustfmt::skip]
const R_STRIP_0: [u8; 10] = [
    0x12, 0x34, 0x56, 0x78, 0x90, // row 0: 291 1110 1929
    0xAB, 0xCD, 0xEF, 0x00, 0x10, // row 1: 2748 3567 1
];

/// R strip 1: Q's rows 2 and 3.
#[rustfmt::skip]
const R_STRIP_1: [u8; 10] = [
    0xFF, 0xF8, 0x00, 0x7F, 0xF0, // row 2: 4095 2048 2047
    0x01, 0x00, 0x20, 0x03, 0x00, // row 3: 16 32 48
];

/// R strip 2, the partial final strip: one row.
#[rustfmt::skip]
const R_STRIP_2: [u8; 5] = [
    0x0F, 0x0F, 0x0F, 0x5A, 0x50, // row 4: 240 3855 1445
];

/// P in the continuous form (the old reading): one bitstream for the strip.
/// The same 18 bytes as the padded form, so the size cannot tell them apart.
const P_CONTINUOUS: [u8; 18] = [
    0x00, 0x04, 0x00, 0x20, 0x00, 0xC0, 0x04, 0x00, 0x17, 0xFF, 0xF8, 0x00, 0x15, 0x55, 0x2A, 0xA8,
    0x10, 0x00,
];

/// Q in the continuous form: 144 bits, 18 bytes.
const Q_CONTINUOUS: [u8; 18] = [
    0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC, 0xDE, 0xF0, 0x01, 0xFF, 0xF8, 0x00, 0x7F, 0xF0, 0x10, 0x02,
    0x00, 0x30,
];

/// R strips 0 and 1 in the continuous form: 72 bits, 9 bytes each.
const R_CONTINUOUS_0: [u8; 9] = [0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC, 0xDE, 0xF0, 0x01];
const R_CONTINUOUS_1: [u8; 9] = [0xFF, 0xF8, 0x00, 0x7F, 0xF0, 0x10, 0x02, 0x00, 0x30];

// The expected samples, row-major (SPEC-116 Context, "The expected samples").

const P_SAMPLES: [u16; 10] = [1, 2, 3, 4, 5, 16383, 8192, 5461, 2730, 256];

const P4_SAMPLES: [u16; 20] = [
    1, 2, 3, 4, 5, 16383, 8192, 5461, 2730, 256, 9, 8, 7, 6, 5, 4096, 1, 12288, 3, 10922,
];

const Q_SAMPLES: [u16; 12] = [291, 1110, 1929, 2748, 3567, 1, 4095, 2048, 2047, 16, 32, 48];

const R_SAMPLES: [u16; 15] = [
    291, 1110, 1929, 2748, 3567, 1, 4095, 2048, 2047, 16, 32, 48, 240, 3855, 1445,
];

/// Continuous P read by TIFF's per-row rule, as Adobe `dng_validate` 1.7.1
/// reads it (a local cross-check at design, never run here).
const P_CONTINUOUS_READ_BY_ROWS: [u16; 10] = [1, 2, 3, 4, 5, 16382, 1, 5460, 10920, 1024];

// ─────────────────────────────────────────────────────────────────────────────
// The wrapper: a minimal one-IFD LinearRaw DNG around the strips
// ─────────────────────────────────────────────────────────────────────────────

/// Where the out-of-line strip arrays go.
const ARRAYS_AT: u32 = 256;
/// Where the strip payload starts.
const PAYLOAD_BASE: u32 = 1024;

/// A monochrome uncompressed DNG: `width × height` at `bits`, the given strips
/// laid end to end from [`PAYLOAD_BASE`], `RowsPerStrip` written when given.
fn dng(
    order: Order,
    (width, height): (u32, u32),
    bits: u16,
    rows_per_strip: Option<u32>,
    strips: &[&[u8]],
) -> Vec<u8> {
    let mut offsets = Vec::new();
    let mut counts = Vec::new();
    let mut payload = Vec::new();
    for strip in strips {
        offsets.push(PAYLOAD_BASE + payload.len() as u32);
        counts.push(strip.len() as u32);
        payload.extend_from_slice(strip);
    }
    let mut entries = vec![
        tiff::long(tiff::NEW_SUBFILE_TYPE, 0),
        tiff::long(tiff::IMAGE_WIDTH, width),
        tiff::long(tiff::IMAGE_LENGTH, height),
        tiff::short(tiff::BITS_PER_SAMPLE, bits, order),
        tiff::short(tiff::COMPRESSION, 1, order),
        tiff::short(tiff::PHOTOMETRIC, tiff::LINEAR_RAW, order),
        tiff::short(tiff::SAMPLES_PER_PIXEL, 1, order),
    ];
    if let Some(rows) = rows_per_strip {
        entries.push(tiff::long(TAG_ROWS_PER_STRIP, rows));
    }
    let counts_at = ARRAYS_AT + 4 * offsets.len() as u32;
    for (tag, vals, at) in [
        (tiff::STRIP_OFFSETS, &offsets, ARRAYS_AT),
        (tiff::STRIP_BYTE_COUNTS, &counts, counts_at),
    ] {
        match vals.len() {
            1 => entries.push(tiff::long(tag, vals[0])),
            n => entries.push(tiff::at_offset(tag, 4, n as u32, at)),
        }
    }
    entries.sort_by_key(|e| e.tag);
    let mut data = tiff::tiff(order, 8, &[tiff::Ifd::new(8, entries, 0)]);
    for (vals, at) in [(&offsets, ARRAYS_AT), (&counts, counts_at)] {
        if vals.len() > 1 {
            let at = at as usize;
            data.resize(data.len().max(at + 4 * vals.len()), 0);
            for (i, v) in vals.iter().enumerate() {
                let bytes = match order {
                    Order::Little => v.to_le_bytes(),
                    Order::Big => v.to_be_bytes(),
                };
                data[at + 4 * i..at + 4 * i + 4].copy_from_slice(&bytes);
            }
        }
    }
    assert!(
        data.len() <= PAYLOAD_BASE as usize,
        "the IFD overran the payload"
    );
    data.resize(PAYLOAD_BASE as usize, 0);
    data.extend_from_slice(&payload);
    data
}

fn byte_order(order: Order) -> ByteOrder {
    match order {
        Order::Little => ByteOrder::Little,
        Order::Big => ByteOrder::Big,
    }
}

/// The sub-byte path ignores the TIFF byte order (`DEC-008`), so every
/// fixture is checked under both.
const ORDERS: [Order; 2] = [Order::Little, Order::Big];

/// The band sizes every fixture is decoded at through `units`.
const BANDS: [u32; 3] = [1, 2, u32::MAX];

/// Decode `file` through all three entry points and assert each gives
/// `expected`: `validate`, `unpack_into`, and `units` at every band of
/// [`BANDS`] with `unpack_unit_into` on each unit in reverse order.
fn assert_decodes(name: &str, file: &[u8], order: Order, expected: &[u16]) {
    let container = Container::parse(file).expect("the fixture parses");
    let sensor = container.sensor().expect("the fixture has a sensor IFD");
    let bo = byte_order(order);

    let n = validate(&sensor, bo, file, usize::MAX);
    assert!(
        matches!(n, Ok(n) if n == expected.len()),
        "{name} ({order:?}): validate gave {n:?}, want Ok({})",
        expected.len()
    );

    let mut whole = vec![0xBEEF_u16; expected.len()];
    let r = unpack_into(&sensor, bo, file, &mut whole);
    assert!(r.is_ok(), "{name} ({order:?}): unpack_into gave {r:?}");
    assert_eq!(whole, expected, "{name} ({order:?}): unpack_into");

    for band in BANDS {
        let max = NonZeroU32::new(band).expect("non-zero");
        let list: Vec<_> = units(&sensor, file, max)
            .unwrap_or_else(|e| panic!("{name} ({order:?}) band {band}: units gave {e:?}"))
            .collect();
        let mut plane = vec![0xBEEF_u16; expected.len()];
        for unit in list.iter().rev() {
            let at = unit.row_start as usize * sensor.width as usize;
            let len = unit.samples(sensor.width).expect("the band fits");
            let r = unpack_unit_into(&sensor, bo, file, unit, &mut plane[at..at + len]);
            assert!(
                r.is_ok(),
                "{name} ({order:?}) band {band}: unit {unit:?} gave {r:?}"
            );
        }
        assert_eq!(plane, expected, "{name} ({order:?}) band {band}: units");
    }
}

/// The `(row_start, row_count)` of every unit at `band`.
fn unit_rows(file: &[u8], band: u32) -> Vec<(u32, u32)> {
    let container = Container::parse(file).expect("the fixture parses");
    let sensor = container.sensor().expect("the fixture has a sensor IFD");
    let max = NonZeroU32::new(band).expect("non-zero");
    units(&sensor, file, max)
        .expect("units")
        .map(|u| (u.row_start, u.row_count))
        .collect()
}

/// Assert all three entry points refuse `file` with exactly
/// `PackedSizeMismatch { expected_bits, strip_bits }`, and that a
/// sentinel-filled `dst` is left unchanged.
fn assert_refused(name: &str, file: &[u8], order: Order, expected_bits: u64, strip_bits: u64) {
    let container = Container::parse(file).expect("the fixture parses");
    let sensor = container.sensor().expect("the fixture has a sensor IFD");
    let bo = byte_order(order);
    let is_it = |e: &Error| {
        matches!(
            e,
            Error::PackedSizeMismatch { expected_bits: x, strip_bits: s }
                if *x == expected_bits && *s == strip_bits
        )
    };

    let v = validate(&sensor, bo, file, usize::MAX);
    assert!(
        matches!(&v, Err(e) if is_it(e)),
        "{name} ({order:?}): validate gave {v:?}, want PackedSizeMismatch {{ {expected_bits}, {strip_bits} }}"
    );

    let n = (sensor.width * sensor.height) as usize;
    let mut dst = vec![0xBEEF_u16; n];
    let r = unpack_into(&sensor, bo, file, &mut dst);
    assert!(
        matches!(&r, Err(e) if is_it(e)),
        "{name} ({order:?}): unpack_into gave {r:?}, want PackedSizeMismatch {{ {expected_bits}, {strip_bits} }}"
    );
    assert!(
        dst.iter().all(|&s| s == 0xBEEF),
        "{name} ({order:?}): a refused unpack_into wrote into dst"
    );

    let u = units(&sensor, file, NonZeroU32::MIN).map(|it| it.count());
    assert!(
        matches!(&u, Err(e) if is_it(e)),
        "{name} ({order:?}): units gave {u:?}, want PackedSizeMismatch {{ {expected_bits}, {strip_bits} }}"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// The tests
// ─────────────────────────────────────────────────────────────────────────────

/// AC1: P and P4, the only shapes where the padded and continuous forms have
/// the same size, so the continuous reading gave silently wrong pixels (P row 1
/// `4095 14336 1365 4778 8256`, P4 row 3 `1024 0 7168 0 15018`). At band 1, P's
/// unit 1 starts at byte 9, where a floor row stride would start at 8.
#[test]
fn packed_rows_pad_to_a_byte_silent_case() {
    for order in ORDERS {
        let p = dng(order, (5, 2), 14, None, &[&P_STRIP_0]);
        assert_decodes("P", &p, order, &P_SAMPLES);

        let p4 = dng(order, (5, 4), 14, Some(2), &[&P_STRIP_0, &P4_STRIP_1]);
        assert_decodes("P4", &p4, order, &P4_SAMPLES);
    }
}

/// AC2: Q, a 12-bit 3 × 4 strip of 20 bytes (4 rows × 5). The continuous size
/// rule wanted 18 and refused it as `PackedSizeMismatch { 144, 160 }`.
#[test]
fn packed_rows_pad_to_a_byte_size_case() {
    for order in ORDERS {
        let q = dng(order, (3, 4), 12, None, &[&Q_STRIP_0]);
        assert_decodes("Q", &q, order, &Q_SAMPLES);
    }
}

/// AC3: R, `RowsPerStrip` 2 over 5 rows, so the final strip holds one row and
/// is 5 bytes (its own rows, not `RowsPerStrip`, times the 5-byte row).
#[test]
fn packed_rows_pad_to_a_byte_partial_final_strip() {
    for order in ORDERS {
        let r = dng(
            order,
            (3, 5),
            12,
            Some(2),
            &[&R_STRIP_0, &R_STRIP_1, &R_STRIP_2],
        );
        assert_decodes("R", &r, order, &R_SAMPLES);

        // Every uncompressed strip splits into bands; a band never crosses a
        // strip.
        assert_eq!(
            unit_rows(&r, 1),
            [(0, 1), (1, 1), (2, 1), (3, 1), (4, 1)],
            "R ({order:?}) band 1"
        );
        assert_eq!(
            unit_rows(&r, 2),
            [(0, 2), (2, 2), (4, 1)],
            "R ({order:?}) band 2"
        );
        assert_eq!(
            unit_rows(&r, u32::MAX),
            [(0, 2), (2, 2), (4, 1)],
            "R ({order:?}) band MAX: the three strips"
        );
    }
}

/// AC4 (`DEC-097`): the continuous strip form is never valid. Where its size
/// differs from the padded size it is refused, with the padded size as
/// `expected_bits`; where the sizes are equal it cannot be detected and is read
/// by TIFF's per-row rule, as Adobe's SDK reads it.
#[test]
fn the_continuous_strip_form_is_never_valid() {
    for order in ORDERS {
        let q = dng(order, (3, 4), 12, None, &[&Q_CONTINUOUS]);
        assert_refused("continuous Q", &q, order, 160, 144);

        let r = dng(
            order,
            (3, 5),
            12,
            Some(2),
            &[&R_CONTINUOUS_0, &R_CONTINUOUS_1, &R_STRIP_2],
        );
        assert_refused("continuous R", &r, order, 80, 72);

        let p = dng(order, (5, 2), 14, None, &[&P_CONTINUOUS]);
        let container = Container::parse(&p).expect("the fixture parses");
        let sensor = container.sensor().expect("the fixture has a sensor IFD");
        let mut dst = vec![0u16; 10];
        let res = unpack_into(&sensor, byte_order(order), &p, &mut dst);
        assert!(res.is_ok(), "continuous P ({order:?}): {res:?}");
        assert_eq!(
            dst, P_CONTINUOUS_READ_BY_ROWS,
            "continuous P ({order:?}): DEC-097 says the continuous form is never valid and, \
             when its size equals the padded size, undetectable, so it is read by TIFF's \
             per-row rule"
        );
    }
}

/// AC6: `PackedSizeMismatch` reports the padded size, in the per-strip check
/// (continuous Q) and in the plane undershoot (fixture U: R's two padded strips
/// under `ImageLength` 5, covering 4 of 5 rows of 5 bytes).
#[test]
fn packed_size_mismatch_reports_the_padded_size() {
    let q = dng(Order::Little, (3, 4), 12, None, &[&Q_CONTINUOUS]);
    let container = Container::parse(&q).expect("the fixture parses");
    let sensor = container.sensor().expect("the fixture has a sensor IFD");
    let err =
        validate(&sensor, ByteOrder::Little, &q, usize::MAX).expect_err("continuous Q is refused");
    assert!(
        matches!(
            err,
            Error::PackedSizeMismatch {
                expected_bits: 160,
                strip_bits: 144
            }
        ),
        "continuous Q: {err:?}"
    );
    let shown = err.to_string();
    assert!(
        shown.contains("160") && shown.contains("144"),
        "the message names both sizes: {shown}"
    );

    // U: the plane undershoot, both sides padded (5 rows × 5 bytes × 8 = 200
    // wanted, 4 rows × 5 bytes × 8 = 160 covered).
    for order in ORDERS {
        let u = dng(order, (3, 5), 12, Some(2), &[&R_STRIP_0, &R_STRIP_1]);
        let container = Container::parse(&u).expect("the fixture parses");
        let sensor = container.sensor().expect("the fixture has a sensor IFD");
        let err = validate(&sensor, byte_order(order), &u, usize::MAX);
        assert!(
            matches!(
                err,
                Err(Error::PackedSizeMismatch {
                    expected_bits: 200,
                    strip_bits: 160
                })
            ),
            "U ({order:?}): {err:?}"
        );
    }
}
