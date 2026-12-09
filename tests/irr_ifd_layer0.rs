//! `PATCH-010` finding 6 — the `irr ifd` layer-0 diagnostic.
//!
//! The line compared the whole plane's UNPADDED bit count with the FIRST
//! strip's byte count, so a multi-strip plane, or a 12- or 14-bit plane whose
//! rows are padded to whole bytes (`DEC-097`), printed "differs" although it
//! decodes (the held Pentax K-3 III DNG did). It now asks the library's own
//! strip-layout validation, and says "not applicable" for compressed and tiled
//! planes, which that arithmetic does not describe.
//!
//! Only the padded-plane and wrong-strip tests prove the arithmetic: the
//! byte-aligned, compressed and tiled tests also fail from the new wording
//! alone, so they guard the output text and the not-applicable branches.
//!
//! Tier A: every file is built here, none from the corpus.

#[path = "support/dng_writer.rs"]
mod dng_writer;
#[path = "support/tiff.rs"]
mod tiff;

use dng_writer::{
    write_dng, DngDescription, DngMeta, IfdLayout, Organisation, Payload, PlaneKind, RawTag, TagIfd,
};
use tiff::Order;

const TAG_STRIP_BYTE_COUNTS: u16 = 279;
const TYPE_LONG: u16 = 4;

/// An uncompressed mono plane: `bits` per sample, strips of `rows_per_strip`.
fn description(width: u32, height: u32, bits: u32, rows_per_strip: u32) -> DngDescription {
    let modulo = 1u32 << bits;
    let samples = (0..width * height).map(|i| (i % modulo) as u16).collect();
    DngDescription {
        order: Order::Little,
        layout: IfdLayout::SensorInIfd0,
        width,
        height,
        bits_per_sample: bits,
        kind: PlaneKind::LinearRaw,
        organisation: Organisation::Strips { rows_per_strip },
        payload: Payload::Samples(samples),
        meta: DngMeta::default(),
        opcode_lists: [None, None, None],
        extra_tags: Vec::new(),
        fault: None,
    }
}

/// The 12-bit, 3-wide, 5-row plane with its rows padded to 5 bytes (`DEC-097`)
/// in strips of two rows: strips of 2, 2 and 1 rows, 10, 10 and 5 bytes. The
/// writer's sample packer refuses a row that is not whole bytes, so the strips
/// are written pre-encoded (Compression 1, verbatim).
fn padded_12_bit_plane() -> DngDescription {
    let mut d = description(3, 5, 12, 2);
    d.payload = Payload::Encoded {
        compression: 1,
        chunks: vec![vec![0x11; 10], vec![0x22; 10], vec![0x33; 5]],
    };
    d
}

/// Run `irr ifd` on `dng` and return the `layer0` line.
fn layer0_line(dng: &[u8]) -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let path = std::env::temp_dir().join(format!(
        "irradiance-irr-ifd-{}-{nanos}.dng",
        std::process::id()
    ));
    std::fs::write(&path, dng).expect("write temp DNG");
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_irr"))
        .arg("ifd")
        .arg(&path)
        .output()
        .expect("spawn irr ifd");
    let _ = std::fs::remove_file(&path);
    assert!(
        output.status.success(),
        "irr ifd failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .find(|line| line.starts_with("layer0"))
        .unwrap_or_else(|| panic!("no layer0 line"))
        .to_string()
}

// `irr` is behind the `irr` feature (SPEC-055, DEC-048); the self
// dev-dependency turns it on for every test build, and the ignore is a visible
// skip should that ever change.
macro_rules! irr_test {
    ($(#[$meta:meta])* fn $name:ident() $body:block) => {
        $(#[$meta])*
        #[test]
        #[cfg_attr(
            not(feature = "irr"),
            ignore = "needs the internal irr binary: run with --features irr (just test does)"
        )]
        fn $name() $body
    };
}

irr_test! {
    /// 12-bit, 3 wide: a row is 36 bits, padded to 5 bytes. Five rows in strips
    /// of two make strips of 2, 2 and 1 rows (a partial final strip), 10, 10
    /// and 5 bytes. The unpadded plane is 180 bits, the first strip 80.
    fn padded_multi_strip_plane_closes() {
        let dng = write_dng(&padded_12_bit_plane()).expect("write");
        let line = layer0_line(&dng);
        assert!(line.contains("CLOSES"), "{line}");
        assert!(!line.contains("differs"), "{line}");
    }
}

irr_test! {
    /// Control for the one above: the same plane with the LAST strip's byte
    /// count one short is a real mismatch, and the first strip is still right,
    /// so a first-strip-only comparison cannot see it.
    fn a_wrong_later_strip_byte_count_differs() {
        let good = write_dng(&padded_12_bit_plane()).expect("write");
        let mut bad = padded_12_bit_plane();
        let counts: [u32; 3] = [10, 10, 4];
        bad.extra_tags.push(RawTag {
            ifd: TagIfd::Sensor,
            tag: TAG_STRIP_BYTE_COUNTS,
            field_type: TYPE_LONG,
            count: 3,
            bytes: counts.iter().flat_map(|c| c.to_le_bytes()).collect(),
        });
        let line = layer0_line(&write_dng(&bad).expect("write"));
        assert!(line.contains("differs"), "{line}");
        assert!(!line.contains("CLOSES"), "{line}");
        // The honest file is not that line.
        assert!(layer0_line(&good).contains("CLOSES"));
    }
}

irr_test! {
    /// 16-bit rows are whole bytes: the plane the old comparison could close
    /// (one strip) still closes, and with several strips now does too.
    fn byte_aligned_planes_close_in_one_or_many_strips() {
        for rows_per_strip in [4, 3, 1] {
            let dng = write_dng(&description(5, 4, 16, rows_per_strip)).expect("write");
            let line = layer0_line(&dng);
            assert!(line.contains("CLOSES"), "rows/strip {rows_per_strip}: {line}");
        }
    }
}

irr_test! {
    /// Compressed strips are not a bit count: not applicable, never "differs".
    fn compressed_planes_are_not_applicable() {
        let mut d = description(4, 4, 12, 4);
        d.payload = Payload::Encoded {
            compression: 7,
            chunks: vec![vec![0xFF, 0xD8, 0xFF, 0xD9]],
        };
        let line = layer0_line(&write_dng(&d).expect("write"));
        assert!(line.contains("not applicable"), "{line}");
        assert!(line.contains("compressed"), "{line}");
        assert!(!line.contains("differs") && !line.contains("CLOSES"), "{line}");
    }
}

irr_test! {
    /// Tiles have no strip byte counts to close against.
    fn tiled_planes_are_not_applicable() {
        let mut d = description(16, 16, 16, 16);
        d.organisation = Organisation::Tiles {
            tile_width: 16,
            tile_length: 16,
            edge_fill: 0,
        };
        let line = layer0_line(&write_dng(&d).expect("write"));
        assert!(line.contains("not applicable"), "{line}");
        assert!(line.contains("tiled"), "{line}");
        assert!(!line.contains("differs") && !line.contains("CLOSES"), "{line}");
    }
}
