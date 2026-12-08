//! `SPEC-013` — the bit-exact plane oracle against `dnglab analyze
//! --raw-checksum`, and its red-proof. `DEC-017` records the red-proof's
//! mechanism.
//!
//! `SPEC-012`'s unpacker already matches `dnglab`'s checksum on all four
//! decodable corpus files, verified twice outside this repo
//! (`docs/oracle-contract.md`). This file makes that a fact the repo asserts
//! on every run, in three tiers:
//!
//! - **Tier A** (`md5_matches_the_rfc_1321_test_vectors`,
//!   `a_mismatch_names_the_first_differing_sample`,
//!   `dnglab_raw_pixel_pgm_parses`, `compressed_files_are_skipped_by_name`,
//!   `hand_built_fixtures_plane_matches_its_known_md5`) run everywhere, no
//!   corpus, no tools — `AC5`, and the only half CI ever sees (`DEC-003`).
//! - **Tier B** (`plane_md5_matches_the_pinned_raw_checksum`) needs the real
//!   corpus and skips loudly, per-entry, when absent. Since `SPEC-044` it also
//!   hashes the two held `Compression 7` (lossless-JPEG) DNGs
//!   (`DECODABLE_COMPRESSED`), whose red-proof mutates `src/ljpeg.rs`
//!   (`ljpeg_decode_fault_turns_compression7_oracle_red`).
//! - **The red-proof** (`an_injected_unpacker_fault_turns_the_oracle_red`,
//!   `the_honest_tree_is_the_negative_control`) needs the real corpus too, but
//!   is its own category: it does not merely READ the unpacker, it rebuilds a
//!   MUTATED copy of it and proves the mutation changes the plane MD5. See
//!   "The red-proof" below for why that needs a real, separate compilation
//!   rather than an in-process trick.
//!
//! ## ⚠⚠ The one sentence this file exists for
//!
//! A red-proof must assert that the injected fault changed the file, AND
//! compiled, AND **changed the OUTPUT** — control digest ≠ mutant digest —
//! **before** concluding anything about what it caught. `SPEC-013`'s design
//! probe injected `remaining.min(bits_left)` → `remaining.min(bits_left).max(1)`
//! into `BitReader::read`: the file changed, it compiled, and the plane
//! digest came back **byte-identical** to the honest one — `.max(1)` differs
//! only when the min is zero, which never happens in this module, so it was a
//! semantic no-op that satisfied every check this repo's rules require. The
//! fault this file injects instead (`inject_chunk_extraction_fault`, below)
//! is chosen so it does NOT have that property, and
//! `an_injected_unpacker_fault_turns_the_oracle_red` asserts
//! `mutant_digest != honest_digest` directly, every run, rather than trusting
//! that any given mutation must be real.
//!
//! ⚠ **A first attempt at this fault was measured and rejected.** Starting
//! `BitReader`'s cursor at bit 1 instead of bit 0 changed the file and
//! compiled, but the strip is packed with **zero slack** (the layer-0
//! invariant: `width * height * bits == StripByteCounts * 8`, exactly), so a
//! CONSTANT shift to the total bit budget consumes one bit more than the
//! buffer holds by the very last sample — measured to produce
//! `Error::Truncated` at the final read, not a wrong digest, on this file.
//! The fault below instead swaps which end of a partial byte's remaining
//! bits gets kept as the sample value — it changes VALUES, never the total
//! bits consumed, so it cannot hit that boundary.
//!
//! ## The red-proof's mechanism (`DEC-017`)
//!
//! Rust has no way to swap `unpack_into`'s behaviour at runtime — proving a
//! fault in it requires a real, separate compilation, the same reason
//! `scripts/lint-red-proof.sh` (`DEC-006`/`DEC-009`) copies the crate to a
//! temp dir rather than mutating a struct in memory. This file does the same
//! thing for a *decode* fault instead of a *lint* fault: copy `Cargo.toml`,
//! `Cargo.lock` and `src/` to a temp dir, inject one line into the copy's
//! `src/plane.rs`, drop in a small synthesized probe binary that runs the
//! copy's own `unpack_into` against a real corpus file and prints the plane's
//! MD5, `cargo build --release` it (release, not debug — a 47-megapixel
//! decode in debug is the timeout the design probe hit twice), and run it.
//! The working tree's `src/plane.rs` is never touched.

#[path = "support/corpus.rs"]
mod corpus;
#[path = "support/dng_writer.rs"]
mod dng_writer;
#[path = "support/md5.rs"]
mod md5;
#[path = "support/tiff.rs"]
mod tiff;

use std::path::{Path, PathBuf};

use corpus::{CorpusRoot, Manifest};
use irradiance::ifd::Container;
use irradiance::plane::unpack_into;

// ─────────────────────────────────────────────────────────────────────────────
// AC2 — every corpus file, accounted for by name
// ─────────────────────────────────────────────────────────────────────────────

/// The two Bayer (CFA) corpus files. Named constants because `DECODABLE` below
/// and the byte-aligned red-proof both key on them. Registered in the manifest
/// by SPEC-027, so — like every monochrome entry — their expected checksum is
/// read from `entry.oracle.raw_checksum`, never a hard-coded literal here.
const CANON_BAYER: &str = "CANON-EOS-5D-MARK-III/5G4A9394.DNG";
const NIKON_BAYER: &str = "NIKON-D300S/_DSC4615.DNG";

/// `SPEC-098`: the colour Leica Q2 (CC0), one uncompressed 14-bit strip.
const LEICA_Q2_COLOUR: &str = "LEICA-Q2/L1000750.DNG";

/// The seven uncompressed files this oracle decodes and hashes: four
/// monochrome LinearRaw planes, the two Bayer mosaics, and (`SPEC-098`) the
/// colour Leica Q2. SPEC-025 proved the two mosaics bit-exact against
/// `dnglab analyze --raw-checksum`; SPEC-027 folds them onto the
/// manifest-driven `plane_md5_matches_the_pinned_raw_checksum` so they are
/// sourced exactly like the mono entries (no bespoke direct-path test).
const DECODABLE: [&str; 7] = [
    "LEICA-Q2-MONO/L1021223.DNG",
    "LEICA-Q2-MONO/L1026016.DNG",
    "LEICA-Q2-MONO/L1026192.DNG",
    "LEICA-M-MONOCHROM/L1000622.DNG",
    CANON_BAYER,
    NIKON_BAYER,
    LEICA_Q2_COLOUR,
];

/// The reference frame for the red-proof: the same file every other spec in
/// this repo treats as "the" Q2M frame, 14-bit — the sub-byte `BitReader`
/// path the injected fault targets — and the smallest of the three Q2M files.
const REFERENCE_FILE: &str = "LEICA-Q2-MONO/L1021223.DNG";

/// The two held DNG `Compression 7` (lossless-JPEG SOF-3) files, decoded
/// through `plane::unpack_into`'s SPEC-043 route into the two-component
/// (`Nf=2`) column-interleave decoder (SPEC-046 / `DEC-037`). The Pentax needs
/// `ljpeg::parse_headers` to skip its APP0 segment (`DEC-039`). Kept apart from
/// `DECODABLE` because they are compressed: the partition test asserts every
/// `DECODABLE` entry is `require_uncompressed().is_ok()`, and these are not.
/// Their expected digests come from the manifest like every other entry.
const TYP246_LJPEG: &str = "LEICA-M-MONOCHROM-TYP246/M2462362.DNG";
const K3III_LJPEG: &str = "PENTAX-K3III-MONO/K3III.DNG";
/// `SPEC-058`: the three TILED Compression-7 Pixel phone DNGs (192 tiles of
/// 256x256, Nf=2, clipped edge tiles), decoded through the tile window
/// (`DEC-056`). Compressed, so they ride `DECODABLE_COMPRESSED`, its oracle
/// loop, its partition check and its red-proofs.
const PIXEL_TILED: [&str; 3] = [
    "GOOGLE-PIXEL-4A/PXL_20201121_100251397.dng",
    "GOOGLE-PIXEL-3A/IMG_20190918_164153.dng",
    "GOOGLE-PIXEL-7-PRO/PXL_20221204_063131635.dng",
];
/// `SPEC-097`: the colour Leica M10 (CC0) and M11 (local only, never
/// committed). One Compression-7 strip each, SOF-3 P=14 Nf=2 in a
/// `BitsPerSample` of 16, which `DEC-085` accepts. Both are `Nf=2`, so the
/// existing red-proof `ljpeg_decode_fault_turns_compression7_oracle_red`
/// covers them with no new code.
const LEICA_COLOUR: [&str; 2] = ["LEICA-M10/f5381888.dng", "LEICA-M11-PB/leica_m11_01.dng"];
/// `SPEC-098`: the colour Leica Q3 and SL3 (both local only, never
/// committed). One Compression-7 strip each, SOF-3 P=14 Nf=2 in a
/// `BitsPerSample` of 14 (not 16, so apart from `LEICA_COLOUR`), and each
/// carries a mandatory `FixBadPixelsConstant` and `WarpRectilinear`. Both are
/// `Nf=2`, so `ljpeg_decode_fault_turns_compression7_oracle_red` covers them.
const LEICA_OPCODE: [&str; 2] = [
    "LEICA-Q3-PB/leica_q3_01.dng",
    "LEICA-SL3-PB/leica_sl3_01.dng",
];
const DECODABLE_COMPRESSED: [&str; 9] = [
    TYP246_LJPEG,
    K3III_LJPEG,
    PIXEL_TILED[0],
    PIXEL_TILED[1],
    PIXEL_TILED[2],
    LEICA_COLOUR[0],
    LEICA_COLOUR[1],
    LEICA_OPCODE[0],
    LEICA_OPCODE[1],
];

/// The corpus files this oracle does NOT decode, and why — named here rather
/// than left as "whatever `DECODABLE` doesn't mention", so an entry that falls
/// through every list fails `compressed_files_are_skipped_by_name` instead of
/// silently vanishing (AC2: "skipped by name with a stated reason, not
/// silently"). SPEC-044 moved the two Compression-7 DNGs out to
/// `DECODABLE_COMPRESSED`; only the vendor PEF remains.
const SKIPPED_COMPRESSED: [(&str, &str); 1] = [(
    "PENTAX-K3III-MONO/K3III.PEF",
    "Compression 65535 (vendor PEF) - a different container entirely",
)];

#[test]
fn compressed_files_are_skipped_by_name() {
    let manifest = Manifest::load().expect("tests/corpus/manifest.toml must parse");

    // PATCH-008: the -PB entries count only when the local pin file is merged.
    assert_eq!(
        DECODABLE.len() + manifest.expected_count(&DECODABLE_COMPRESSED) + SKIPPED_COMPRESSED.len(),
        manifest.files.len(),
        "DECODABLE ({}) + DECODABLE_COMPRESSED ({}) + SKIPPED_COMPRESSED ({}) must account \
         for every [[file]] in the manifest ({}) -- an entry that falls through every list is \
         a silent skip",
        DECODABLE.len(),
        DECODABLE_COMPRESSED.len(),
        SKIPPED_COMPRESSED.len(),
        manifest.files.len()
    );

    for path in DECODABLE {
        assert!(
            manifest.get(path).is_some(),
            "{path} is in DECODABLE but not in the manifest"
        );
        assert!(
            !SKIPPED_COMPRESSED.iter().any(|(p, _)| *p == path),
            "{path} is in both DECODABLE and SKIPPED_COMPRESSED"
        );
        assert!(
            !DECODABLE_COMPRESSED.contains(&path),
            "{path} is in both DECODABLE and DECODABLE_COMPRESSED"
        );
    }
    for path in DECODABLE_COMPRESSED {
        assert!(
            manifest.holds(path),
            "{path} is in DECODABLE_COMPRESSED but not in the manifest"
        );
        assert!(
            !SKIPPED_COMPRESSED.iter().any(|(p, _)| *p == path),
            "{path} is in both DECODABLE_COMPRESSED and SKIPPED_COMPRESSED"
        );
    }
    for (path, reason) in SKIPPED_COMPRESSED {
        assert!(
            manifest.get(path).is_some(),
            "{path} is in SKIPPED_COMPRESSED but not in the manifest"
        );
        assert!(!reason.trim().is_empty(), "{path} has an empty skip reason");
    }

    // `SPEC-013/FU-2`: everything above proves the two lists COVER the manifest.
    // None of it proves the split is TRUE. Verify measured the consequence:
    // moving a decodable file into SKIPPED_COMPRESSED with a fabricated reason
    // drops oracle coverage 4 -> 3 and the suite stays green, because the only
    // thing asserted about a reason is that it is non-empty.
    //
    // So assert the PARTITION against the files themselves. Corpus-gated by
    // necessity -- the claim is about real bytes -- while every assertion above
    // stays corpus-free.
    let root = CorpusRoot::resolve();
    let mut checked = 0usize;
    for path in DECODABLE {
        let entry = manifest.get(path).expect("in manifest");
        let Some(p) = entry.require(&root) else {
            continue;
        };
        let bytes = std::fs::read(&p).expect("read corpus file");
        let sensor = Container::parse(&bytes)
            .expect("parses")
            .sensor()
            .expect("has a sensor plane");
        assert!(
            sensor.require_uncompressed().is_ok(),
            "{path} is in DECODABLE but its Compression is {:?} -- the list is a claim about \
             the file and this one is false",
            sensor.compression
        );
        checked += 1;
    }
    // SPEC-044: the Compression-7 entries are compressed (so not `DECODABLE`)
    // yet DO decode -- both halves asserted against the real bytes.
    for path in DECODABLE_COMPRESSED {
        let Some(entry) = manifest.entry(path) else {
            continue; // a -PB file, and the local pin file is absent
        };
        let Some(p) = entry.require(&root) else {
            continue;
        };
        let bytes = std::fs::read(&p).expect("read corpus file");
        let container = Container::parse(&bytes).expect("parses");
        let sensor = container.sensor().expect("has a sensor plane");
        assert!(
            sensor.require_uncompressed().is_err(),
            "{path} is in DECODABLE_COMPRESSED but it is UNCOMPRESSED -- it belongs in DECODABLE"
        );
        let pixel_count = usize::try_from(u64::from(sensor.width) * u64::from(sensor.height))
            .expect("plane fits this host");
        let mut plane = vec![0u16; pixel_count];
        unpack_into(&sensor, container.byte_order(), &bytes, &mut plane).unwrap_or_else(|e| {
            panic!("{path} is in DECODABLE_COMPRESSED but unpack_into failed: {e}")
        });
        checked += 1;
    }
    for (path, _) in SKIPPED_COMPRESSED {
        let entry = manifest.get(path).expect("in manifest");
        let Some(p) = entry.require(&root) else {
            continue;
        };
        let bytes = std::fs::read(&p).expect("read corpus file");
        let sensor = Container::parse(&bytes)
            .expect("parses")
            .sensor()
            .expect("has a sensor plane");
        assert!(
            sensor.require_uncompressed().is_err(),
            "{path} is in SKIPPED_COMPRESSED but it is UNCOMPRESSED -- it would decode, and \
             excluding it silently drops oracle coverage"
        );
        checked += 1;
    }
    if checked > 0 {
        assert_eq!(
            checked,
            manifest.files.len(),
            "the corpus is present, so every manifest entry must have been classified against \
             its real Compression tag; only {checked} of {} were",
            manifest.files.len()
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// AC1 -- MD5 from RFC 1321, proven against its own published test vectors
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn md5_matches_the_rfc_1321_test_vectors() {
    // RFC 1321 Appendix A.5 "Test suite" -- all seven vectors, verbatim.
    let vectors: [(&str, &str); 7] = [
        ("", "d41d8cd98f00b204e9800998ecf8427e"),
        ("a", "0cc175b9c0f1b6a831c399e269772661"),
        ("abc", "900150983cd24fb0d6963f7d28e17f72"),
        ("message digest", "f96b697d7cb7938d525a2f31aaf161d0"),
        (
            "abcdefghijklmnopqrstuvwxyz",
            "c3fcd3d76192e4007dfb496cca67e13b",
        ),
        (
            "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789",
            "d174ab98d277d9f5a5611c2c9f419d9f",
        ),
        (
            "12345678901234567890123456789012345678901234567890123456789012345678901234567890",
            "57edf4a22be3c955ac49da2e2107b67a",
        ),
    ];

    for (input, expected) in vectors {
        let actual = md5::to_hex(&md5::hash(input.as_bytes()));
        assert_eq!(actual, expected, "MD5({input:?})");
    }
}

#[test]
fn md5_streaming_matches_one_shot() {
    // Mirrors `sha256_streaming_matches_one_shot`'s discipline: a hasher fed
    // in two pieces must equal the same input fed in one, split across a
    // block boundary (`BLOCK` = 64) so the buffered-tail path is exercised.
    let data: Vec<u8> = (0u32..5000).map(|i| (i % 256) as u8).collect();
    let one_shot = md5::hash(&data);

    let mut streamed = md5::Md5::new();
    streamed.update(&data[..4999]);
    streamed.update(&data[4999..]);
    let streamed = streamed.finish();

    assert_eq!(one_shot, streamed);
}

// ─────────────────────────────────────────────────────────────────────────────
// AC3 -- a mismatch is locatable: the pure locator, tier A
// ─────────────────────────────────────────────────────────────────────────────

/// Where two planes first disagree, and by how much. MD5 says "different",
/// never "where" (`docs/oracle-contract.md`) -- this is the "where".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SampleMismatch {
    index: usize,
    ours: u16,
    reference: u16,
}

/// The first index at which `ours` and `reference` disagree, or `None` if
/// every sample they share in common agrees. A length mismatch is not
/// reported here -- our decoded plane and dnglab's `--raw-pixel` plane are
/// always the same declared `width x height` whenever both parse at all
/// (`dnglab_reference_plane` checks that separately), so this function's
/// only job is locating a SAMPLE disagreement between two same-shaped planes.
fn locate_first_difference(ours: &[u16], reference: &[u16]) -> Option<SampleMismatch> {
    ours.iter()
        .zip(reference.iter())
        .enumerate()
        .find_map(|(index, (&o, &r))| {
            (o != r).then_some(SampleMismatch {
                index,
                ours: o,
                reference: r,
            })
        })
}

#[test]
fn a_mismatch_names_the_first_differing_sample() {
    let identical = [1u16, 2, 3, 4, 5];
    assert_eq!(locate_first_difference(&identical, &identical), None);

    let a = [1u16, 2, 3, 4, 5];
    let b = [1u16, 2, 30, 4, 5];
    assert_eq!(
        locate_first_difference(&a, &b),
        Some(SampleMismatch {
            index: 2,
            ours: 3,
            reference: 30
        })
    );

    // The very first sample -- no off-by-one hiding a difference at index 0.
    let c = [9u16, 2, 3];
    let d = [1u16, 2, 3];
    assert_eq!(
        locate_first_difference(&c, &d),
        Some(SampleMismatch {
            index: 0,
            ours: 9,
            reference: 1
        })
    );

    // Only the FIRST difference is reported, even with several later ones.
    let e = [1u16, 2, 3, 4];
    let f = [1u16, 20, 3, 40];
    assert_eq!(
        locate_first_difference(&e, &f),
        Some(SampleMismatch {
            index: 1,
            ours: 2,
            reference: 20
        })
    );

    let empty: [u16; 0] = [];
    assert_eq!(locate_first_difference(&empty, &empty), None);
}

// ─────────────────────────────────────────────────────────────────────────────
// AC3 -- the reference route: parsing `dnglab analyze --raw-pixel`'s PGM
// ─────────────────────────────────────────────────────────────────────────────

/// Parse dnglab's `--raw-pixel` output: a `P5 <w> <h> <maxval>\n` header
/// followed by `w * h` **big-endian** `u16` samples (the PNM spec mandates
/// big-endian for `maxval > 255`; `docs/oracle-contract.md`'s endianness
/// proof is why this reads big-endian while `raw_checksum` is native LE --
/// they are the same plane, two different serializations of it).
fn parse_raw_pixel_pgm(stdout: &[u8]) -> Result<(u32, u32, Vec<u16>), String> {
    let header_end = stdout
        .iter()
        .position(|&b| b == b'\n')
        .ok_or_else(|| "no newline in output -- not a PGM header".to_string())?;
    let header = std::str::from_utf8(&stdout[..header_end])
        .map_err(|e| format!("PGM header is not UTF-8: {e}"))?;

    let mut fields = header.split_whitespace();
    let magic = fields
        .next()
        .ok_or_else(|| "empty PGM header".to_string())?;
    if magic != "P5" {
        return Err(format!("expected P5 magic, got {magic:?}"));
    }
    let width: u32 = fields
        .next()
        .ok_or_else(|| "PGM header missing width".to_string())?
        .parse()
        .map_err(|e| format!("PGM width does not parse: {e}"))?;
    let height: u32 = fields
        .next()
        .ok_or_else(|| "PGM header missing height".to_string())?
        .parse()
        .map_err(|e| format!("PGM height does not parse: {e}"))?;
    let maxval: u32 = fields
        .next()
        .ok_or_else(|| "PGM header missing maxval".to_string())?
        .parse()
        .map_err(|e| format!("PGM maxval does not parse: {e}"))?;
    if maxval <= 255 {
        return Err(format!(
            "PGM maxval {maxval} <= 255 -- payload would be 8-bit, not the 16-bit plane this \
             oracle expects"
        ));
    }

    let payload = &stdout[header_end + 1..];
    let pixel_count = usize::try_from(u64::from(width).saturating_mul(u64::from(height)))
        .map_err(|_| "width * height overflows this host's usize".to_string())?;
    let expected_bytes = pixel_count
        .checked_mul(2)
        .ok_or_else(|| "pixel_count * 2 overflows this host's usize".to_string())?;
    if payload.len() != expected_bytes {
        return Err(format!(
            "PGM payload is {} bytes, expected {expected_bytes} ({width}x{height}x2)",
            payload.len()
        ));
    }

    let (chunks, _remainder) = payload.as_chunks::<2>();
    let samples = chunks.iter().map(|c| u16::from_be_bytes(*c)).collect();
    Ok((width, height, samples))
}

#[test]
fn dnglab_raw_pixel_pgm_parses() {
    // The exact endianness proof from `docs/oracle-contract.md`: file bytes
    // `02 EA` read big-endian are 746 -- `L1021223.DNG`'s real first sample.
    let mut stdout = b"P5 2 1 65535\n".to_vec();
    stdout.extend_from_slice(&[0x02, 0xEA, 0x00, 0x64]);

    let (width, height, samples) = parse_raw_pixel_pgm(&stdout).expect("parses");
    assert_eq!((width, height), (2, 1));
    assert_eq!(samples, vec![746, 100]);
}

#[test]
fn dnglab_raw_pixel_pgm_rejects_malformed_input() {
    assert!(
        parse_raw_pixel_pgm(b"P6 2 1 65535\nxxxx").is_err(),
        "wrong magic"
    );
    assert!(
        parse_raw_pixel_pgm(b"not a header at all").is_err(),
        "no newline"
    );
    assert!(
        parse_raw_pixel_pgm(b"P5 2 1 255\n\x01\x02").is_err(),
        "maxval <= 255 must be rejected, not silently treated as 16-bit"
    );
    assert!(
        parse_raw_pixel_pgm(b"P5 2 1 65535\n\x00\x01").is_err(),
        "payload short by one sample must be rejected, not silently truncated"
    );
}

/// Fetch dnglab's own plane for `file_path` and check its declared shape
/// against `(width, height)`. Best-effort: used only as a diagnostic when
/// `plane_md5_matches_the_pinned_raw_checksum` finds a real mismatch (which
/// this oracle has never yet observed) -- if dnglab is not on `PATH` or its
/// output does not parse, the caller still fails the test on the MD5
/// mismatch itself, just without a locator attached.
fn dnglab_reference_plane(file_path: &Path, width: u32, height: u32) -> Result<Vec<u16>, String> {
    let output = std::process::Command::new("dnglab")
        .args(["analyze", "--raw-pixel"])
        .arg(file_path)
        .output()
        .map_err(|e| format!("dnglab: could not run ({e}) -- is it on PATH?"))?;
    if !output.status.success() {
        return Err(format!(
            "dnglab exited {:?}: {}",
            output.status.code(),
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let (pgm_width, pgm_height, samples) = parse_raw_pixel_pgm(&output.stdout)?;
    if (pgm_width, pgm_height) != (width, height) {
        return Err(format!(
            "dnglab's plane is {pgm_width}x{pgm_height}, ours is {width}x{height}"
        ));
    }
    Ok(samples)
}

// ─────────────────────────────────────────────────────────────────────────────
// AC5 -- a hand-built fixture whose plane AND digest are both known, tier A
// ─────────────────────────────────────────────────────────────────────────────

/// `L1021223.DNG`'s real strip head (`DEC-008`/`SPEC-012`'s
/// `## Implementation Context`, also `tests/plane_unpack.rs::Q2M_STRIP_HEAD`)
/// -- 14-bit MSB-first, decoding to `[746, 725, 711, 752, 646, 705, 772,
/// 686]`. Reused here (not re-derived) because it is already independently
/// measured two ways: by hand, and against `dnglab --raw-pixel`'s own plane.
const FIXTURE_STRIP: [u8; 14] = [
    0x0b, 0xa8, 0x2d, 0x50, 0xb1, 0xc2, 0xf0, 0x0a, 0x18, 0x2c, 0x10, 0xc1, 0x02, 0xae,
];

/// The MD5 of `[746, 725, 711, 752, 646, 705, 772, 686]` as eight native-LE
/// `u16`s -- computed independently with Python's `hashlib.md5` at design
/// time (not with this file's own MD5, which would make the check circular),
/// over the exact byte sequence
/// `ea 02 d5 02 c7 02 f0 02 86 02 c1 02 04 03 ae 02`.
const FIXTURE_PLANE_MD5: &str = "d1d83299c631541fac68da1051b19a23";

/// A minimal 4x2, 14-bit sensor-only TIFF (IFD0 IS the sensor plane) with
/// [`FIXTURE_STRIP`] planted at a chosen offset -- the same construction
/// `tests/plane_unpack.rs::Fixture` uses, trimmed to the one shape AC5 needs.
fn hand_built_fixture() -> Vec<u8> {
    const STRIP_OFFSET: u32 = 512;
    let entries = vec![
        tiff::long(tiff::NEW_SUBFILE_TYPE, 0),
        tiff::long(tiff::IMAGE_WIDTH, 4),
        tiff::long(tiff::IMAGE_LENGTH, 2),
        tiff::short(tiff::BITS_PER_SAMPLE, 14, tiff::Order::Little),
        tiff::short(tiff::COMPRESSION, 1, tiff::Order::Little),
        tiff::short(tiff::PHOTOMETRIC, tiff::LINEAR_RAW, tiff::Order::Little),
        tiff::short(tiff::SAMPLES_PER_PIXEL, 1, tiff::Order::Little),
        tiff::long(tiff::STRIP_OFFSETS, STRIP_OFFSET),
        tiff::long(
            tiff::STRIP_BYTE_COUNTS,
            u32::try_from(FIXTURE_STRIP.len()).expect("14 fits u32"),
        ),
    ];
    let mut data = tiff::tiff(tiff::Order::Little, 8, &[tiff::Ifd::new(8, entries, 0)]);

    let at = STRIP_OFFSET as usize;
    let end = at + FIXTURE_STRIP.len();
    if data.len() < end {
        data.resize(end, 0);
    }
    data[at..end].copy_from_slice(&FIXTURE_STRIP);
    data
}

#[test]
fn hand_built_fixtures_plane_matches_its_known_md5() {
    let data = hand_built_fixture();
    let container = Container::parse(&data).expect("hand-built fixture parses");
    let sensor = container
        .sensor()
        .expect("hand-built fixture has a sensor plane");
    let mut plane = [0u16; 8];
    unpack_into(&sensor, container.byte_order(), &data, &mut plane).expect("unpack");

    assert_eq!(
        plane,
        [746, 725, 711, 752, 646, 705, 772, 686],
        "the hand-built fixture's plane must match its known, independently-measured values"
    );

    let digest = md5::to_hex(&plane_md5(&plane));
    assert_eq!(
        digest, FIXTURE_PLANE_MD5,
        "the hand-built fixture's plane MD5 must match the value computed independently \
         (Python hashlib.md5) at design time"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// Shared: hash a decoded plane the way `dnglab analyze --raw-checksum` does
// ─────────────────────────────────────────────────────────────────────────────

/// `docs/oracle-contract.md`: "MD5 of the uncropped u16 plane, native
/// little-endian". Streamed sample-by-sample rather than serialized into a
/// second ~95 MB buffer first -- `DEC-016` already puts one caller-owned
/// plane buffer on the peak-RSS budget; this does not add a second.
fn plane_md5(plane: &[u16]) -> [u8; 16] {
    let mut hasher = md5::Md5::new();
    for sample in plane {
        hasher.update(&sample.to_le_bytes());
    }
    hasher.finish()
}

/// Read, parse, and unpack one corpus file's plane, then hash it. Shared by
/// the tier-B oracle test and the red-proof's in-process honest side.
fn decode_and_hash(file_path: &Path) -> Result<(u32, u32, Vec<u16>, String), String> {
    let bytes = std::fs::read(file_path).map_err(|e| format!("read: {e}"))?;
    let container = Container::parse(&bytes).map_err(|e| format!("parse: {e}"))?;
    let sensor = container.sensor().map_err(|e| format!("sensor: {e}"))?;
    let pixel_count = usize::try_from(u64::from(sensor.width) * u64::from(sensor.height))
        .map_err(|_| "plane too large for this host".to_string())?;
    let mut plane = vec![0u16; pixel_count];
    unpack_into(&sensor, container.byte_order(), &bytes, &mut plane)
        .map_err(|e| format!("unpack: {e}"))?;
    let digest = md5::to_hex(&plane_md5(&plane));
    Ok((sensor.width, sensor.height, plane, digest))
}

// ─────────────────────────────────────────────────────────────────────────────
// AC2 -- the live oracle: all four decodable files against the pinned digest
// ─────────────────────────────────────────────────────────────────────────────

fn assert_plane_matches(label: &str, file_path: &Path, expected_hex: &str) {
    let (width, height, plane, actual_hex) =
        decode_and_hash(file_path).unwrap_or_else(|e| panic!("{label}: {e}"));

    if actual_hex == expected_hex {
        return;
    }

    // AC3: a mismatch must be locatable, not just "digests differ". This
    // branch has never fired against an honest corpus file -- it exists for
    // SPEC-014, which will debug a 47-megapixel plane against this oracle.
    let locator = match dnglab_reference_plane(file_path, width, height) {
        Ok(reference) => match locate_first_difference(&plane, &reference) {
            Some(m) => format!(
                "first differing sample at index {}: ours={} dnglab={}",
                m.index, m.ours, m.reference
            ),
            None => "dnglab's plane agreed with ours sample-for-sample; the digests still \
                     differ, which should not be possible -- investigate the hasher itself"
                .to_string(),
        },
        Err(e) => format!("could not localize via dnglab: {e}"),
    };

    panic!(
        "{label}: plane MD5 mismatch\n  expected (manifest): {expected_hex}\n  actual:              \
         {actual_hex}\n  locator: {locator}"
    );
}

#[test]
fn plane_md5_matches_the_pinned_raw_checksum() {
    let manifest = Manifest::load().expect("tests/corpus/manifest.toml must parse");
    let root = CorpusRoot::resolve();

    // SPEC-044: the two Compression-7 files ride the same loop -- same digest
    // shape, same manifest-sourced `raw_checksum`, same mismatch locator.
    for path in DECODABLE.iter().chain(DECODABLE_COMPRESSED.iter()) {
        let Some(entry) = manifest.entry(path) else {
            continue; // a -PB file, and the local pin file is absent
        };
        let Some(file_path) = entry.require(&root) else {
            continue; // SKIP already announced by CorpusFile::require
        };
        assert_plane_matches(path, &file_path, &entry.oracle.raw_checksum);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// AC4 -- the red-proof, and its negative control
// ─────────────────────────────────────────────────────────────────────────────

/// A directory removed on drop, even if the test panics first -- mirrors
/// `scripts/lint-red-proof.sh`'s `trap cleanup EXIT`.
struct TempDir(PathBuf);

impl TempDir {
    fn new(label: &str) -> TempDir {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "irradiance-plane-oracle-{label}-{}-{nanos}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir)
            .unwrap_or_else(|e| panic!("create temp dir {}: {e}", dir.display()));
        TempDir(dir)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn copy_dir_recursive(src: &Path, dst: &Path) {
    std::fs::create_dir_all(dst).unwrap_or_else(|e| panic!("mkdir {}: {e}", dst.display()));
    for entry in
        std::fs::read_dir(src).unwrap_or_else(|e| panic!("read_dir {}: {e}", src.display()))
    {
        let entry = entry.expect("dir entry");
        let target = dst.join(entry.file_name());
        let file_type = entry.file_type().expect("file_type");
        if file_type.is_dir() {
            copy_dir_recursive(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target)
                .unwrap_or_else(|e| panic!("copy {}: {e}", target.display()));
        }
    }
}

/// The ONE injected fault this red-proof exists to catch, and the reason it
/// is not the design probe's `.max(1)` or this file's own first attempt (see
/// the module doc comment). Since `SPEC-069` (`DEC-064` §2) the 14-bit path
/// decodes whole 7-byte groups of 4 samples, and `BitReader` reads only the
/// tail; every held 14-bit plane and this file's hand-built fixture decode
/// entirely through groups, so a fault inside `BitReader::read` would now be a
/// no-op. This swaps the 14-bit group's first two shifts, 42 and 28, so samples
/// 0 and 1 of every group trade places -- same total bits consumed either way,
/// so it corrupts values throughout the plane without ever touching the
/// buffer's length.
fn inject_chunk_extraction_fault(plane_rs: &Path) {
    let src = std::fs::read_to_string(plane_rs)
        .unwrap_or_else(|e| panic!("read {}: {e}", plane_rs.display()));

    let needle = "(v.checked_shr(42), v.checked_shr(28))";
    let occurrences = src.matches(needle).count();
    assert_eq!(
        occurrences, 1,
        "expected exactly one `{needle}` in src/plane.rs (the first two shifts of \
         unpack_groups14, the 14-bit group kernel, DEC-064); found {occurrences} -- the \
         injection point moved, update this test"
    );

    let mutated = src.replacen(
        needle,
        "(v.checked_shr(28), v.checked_shr(42)) /* RED-PROOF INJECTION -- tests/plane_oracle.rs, never in the real tree */",
        1,
    );
    std::fs::write(plane_rs, mutated)
        .unwrap_or_else(|e| panic!("write mutated {}: {e}", plane_rs.display()));
}

/// The probe's `main()`, spliced together with [`MD5_SOURCE`] (the exact
/// content of `tests/support/md5.rs`) into one `.rs` file dropped into the
/// staged copy's `src/bin/`. Runs the copy's OWN `irradiance::plane::unpack_into`
/// -- mutated or not, depending on which copy this is -- against a real file
/// and prints the plane's MD5.
const MD5_SOURCE: &str = include_str!("support/md5.rs");

const PROBE_MAIN: &str = r#"
fn main() {
    let path = std::env::args().nth(1).expect("usage: plane_oracle_probe <file>");
    let data = std::fs::read(&path).unwrap_or_else(|e| panic!("read {path}: {e}"));
    let container = irradiance::ifd::Container::parse(&data)
        .unwrap_or_else(|e| panic!("parse {path}: {e}"));
    let sensor = container.sensor().unwrap_or_else(|e| panic!("sensor {path}: {e}"));
    let pixel_count = usize::try_from(u64::from(sensor.width) * u64::from(sensor.height))
        .unwrap_or_else(|_| panic!("plane too large for this host"));
    let mut plane = vec![0u16; pixel_count];
    irradiance::plane::unpack_into(&sensor, container.byte_order(), &data, &mut plane)
        .unwrap_or_else(|e| panic!("unpack {path}: {e}"));

    let mut hasher = md5_probe::Md5::new();
    for sample in &plane {
        hasher.update(&sample.to_le_bytes());
    }
    println!("{}", md5_probe::to_hex(&hasher.finish()));
}
"#;

fn probe_source() -> String {
    format!("mod md5_probe {{\n{MD5_SOURCE}\n}}\n\n{PROBE_MAIN}")
}

/// Copy the crate to `dest`, optionally injecting a fault into the copy's
/// `src/plane.rs` (`inject`, when `Some` — one of the `inject_*` fns below),
/// and drop in the synthesized probe binary as a second, explicit `[[bin]]`
/// target. SPEC-013 only ever mutated the sub-byte `BitReader`; SPEC-025 reuses
/// this same machinery with a byte-aligned injector, so the injector is a
/// parameter rather than a fixed call.
fn stage_probe_crate(dest: &Path, inject: Option<fn(&Path)>) {
    stage_probe_crate_into(dest, "src/plane.rs", inject);
}

/// [`stage_probe_crate`] with the injection target named: SPEC-044's red-proof
/// mutates `src/ljpeg.rs` (the SOF-3 decode), which the `src/plane.rs`
/// injectors above never reach.
fn stage_probe_crate_into(dest: &Path, target: &str, inject: Option<fn(&Path)>) {
    let repo_root = corpus::crate_root();

    std::fs::create_dir_all(dest.join("src/bin")).expect("mkdir src/bin");
    std::fs::copy(repo_root.join("Cargo.toml"), dest.join("Cargo.toml")).expect("copy Cargo.toml");
    let lock = repo_root.join("Cargo.lock");
    if lock.is_file() {
        std::fs::copy(&lock, dest.join("Cargo.lock")).expect("copy Cargo.lock");
    }
    copy_dir_recursive(&repo_root.join("src"), &dest.join("src"));

    if let Some(inject) = inject {
        inject(&dest.join(target));
    }

    std::fs::write(dest.join("src/bin/plane_oracle_probe.rs"), probe_source())
        .expect("write probe binary source");

    // Explicit `[[bin]]` rather than relying on autobins discovery, so this
    // does not silently stop working if `autobins` is ever turned off.
    let mut cargo_toml =
        std::fs::read_to_string(dest.join("Cargo.toml")).expect("read staged Cargo.toml");
    cargo_toml.push_str(
        "\n[[bin]]\nname = \"plane_oracle_probe\"\npath = \"src/bin/plane_oracle_probe.rs\"\n",
    );
    std::fs::write(dest.join("Cargo.toml"), cargo_toml)
        .expect("append [[bin]] to staged Cargo.toml");
}

/// Build the staged crate in **release** mode (debug makes a 47-megapixel
/// decode slow enough to risk a tool-call timeout -- measured: the design
/// probe was killed by exactly this, twice) and run the probe against
/// `file`, returning its printed MD5 hex digest.
fn build_and_run_probe(dir: &Path, file: &Path) -> String {
    let build = std::process::Command::new("cargo")
        .args([
            "build",
            "--release",
            "--bin",
            "plane_oracle_probe",
            "--quiet",
        ])
        // Isolate the staged crate's build in its own `target/` (SPEC-056): an
        // inherited CARGO_TARGET_DIR would put the probe elsewhere, and would
        // build a mutated staged crate into the caller's shared target dir.
        .env_remove("CARGO_TARGET_DIR")
        .current_dir(dir)
        .output()
        .expect("spawn cargo build");
    assert!(
        build.status.success(),
        "cargo build --release failed in {}:\n{}",
        dir.display(),
        String::from_utf8_lossy(&build.stderr)
    );

    let bin = dir.join("target/release/plane_oracle_probe");
    let run = std::process::Command::new(&bin)
        .arg(file)
        .output()
        .unwrap_or_else(|e| panic!("spawn {}: {e}", bin.display()));
    assert!(
        run.status.success(),
        "plane_oracle_probe failed on {}:\n{}",
        file.display(),
        String::from_utf8_lossy(&run.stderr)
    );
    String::from_utf8(run.stdout)
        .expect("probe stdout is not UTF-8")
        .trim()
        .to_string()
}

#[test]
fn an_injected_fault_turns_the_fixture_oracle_red_without_a_corpus() {
    // `SPEC-013/FU-1`. The corpus-gated red-proof below is the real one, and it
    // is also the ONLY proof that this oracle can fail — so on a machine with no
    // corpus (which is every CI runner, `DEC-003`) it skips, and the half CI
    // runs contains no evidence that the oracle is capable of going red.
    //
    // Verify measured the accurate version of that, and it is narrower than
    // "CI has no protection": CI's tier-A half DOES catch a broken unpacker —
    // injecting this same fault into the real `src/plane.rs` with no corpus
    // turns `hand_built_fixtures_plane_matches_its_known_md5` red. What CI
    // lacked was not protection but **proof of that protection**.
    //
    // This closes it with no corpus and no tools: the same mutated-copy
    // apparatus, driven against the hand-built fixture already in this file.
    let data = hand_built_fixture();
    let dir = TempDir::new("mutant-fixture");
    let fixture_path = dir.0.join("fixture.tiff");
    std::fs::create_dir_all(&dir.0).expect("temp dir");
    std::fs::write(&fixture_path, &data).expect("write fixture");

    stage_probe_crate(&dir.0, Some(inject_chunk_extraction_fault));
    let mutant_digest = build_and_run_probe(&dir.0, &fixture_path);

    // The third clause, on the half CI can see: assert the OUTPUT changed.
    assert_ne!(
        mutant_digest, FIXTURE_PLANE_MD5,
        "the injected fault did NOT change the hand-built fixture's plane MD5 -- it is a \
         semantic no-op, and this red-proof has caught NOTHING"
    );

    eprintln!(
        "RED-PROOF (hand-built fixture, no corpus): honest={FIXTURE_PLANE_MD5} \
         mutant={mutant_digest} -- the injected fault turned the oracle red"
    );
}

#[test]
fn the_fixture_oracle_control_is_green_without_a_corpus() {
    // `SPEC-013/FU-1`'s negative control. Without this, a red above could be
    // the copy-and-rebuild apparatus rather than the injection -- the same
    // distinction `lint-red-proof.sh` exists for (`DEC-009`).
    let data = hand_built_fixture();
    let dir = TempDir::new("control-fixture");
    let fixture_path = dir.0.join("fixture.tiff");
    std::fs::create_dir_all(&dir.0).expect("temp dir");
    std::fs::write(&fixture_path, &data).expect("write fixture");

    stage_probe_crate(&dir.0, None);
    let apparatus_digest = build_and_run_probe(&dir.0, &fixture_path);

    assert_eq!(
        apparatus_digest, FIXTURE_PLANE_MD5,
        "the UNMUTATED copy-and-rebuild apparatus must reproduce the fixture's known digest"
    );
}

#[test]
fn an_injected_unpacker_fault_turns_the_oracle_red() {
    let manifest = Manifest::load().expect("tests/corpus/manifest.toml must parse");
    let root = CorpusRoot::resolve();
    let entry = manifest
        .get(REFERENCE_FILE)
        .unwrap_or_else(|| panic!("{REFERENCE_FILE} must be in the manifest"));
    let Some(file_path) = entry.require(&root) else {
        return; // SKIP already announced by CorpusFile::require
    };

    // The honest digest, computed IN-PROCESS via the real, UNMUTATED
    // unpack_into already linked into this test binary -- recomputed here
    // (not merely read from the manifest) so this test does not depend on
    // `plane_md5_matches_the_pinned_raw_checksum` having run first.
    let (_, _, _, honest_digest) =
        decode_and_hash(&file_path).unwrap_or_else(|e| panic!("{REFERENCE_FILE}: {e}"));
    assert_eq!(
        honest_digest, entry.oracle.raw_checksum,
        "the honest tree must match the pinned raw_checksum before this red-proof means anything"
    );

    let dir = TempDir::new("mutant");
    stage_probe_crate(&dir.0, Some(inject_chunk_extraction_fault));
    let mutant_digest = build_and_run_probe(&dir.0, &file_path);

    // The one sentence this spec exists for: assert the OUTPUT changed
    // before concluding anything about what the test caught.
    assert_ne!(
        mutant_digest, honest_digest,
        "the injected chunk-extraction fault did NOT change the plane MD5 -- it is a semantic no-op \
         like the design probe's `.max(1)`, not a real fault. This red-proof has caught \
         NOTHING; do not conclude it works."
    );

    eprintln!(
        "RED-PROOF ({REFERENCE_FILE}): honest={honest_digest} mutant={mutant_digest} -- the \
         injected fault turned the oracle red"
    );
}

#[test]
fn the_honest_tree_is_the_negative_control() {
    let manifest = Manifest::load().expect("tests/corpus/manifest.toml must parse");
    let root = CorpusRoot::resolve();
    let entry = manifest
        .get(REFERENCE_FILE)
        .unwrap_or_else(|| panic!("{REFERENCE_FILE} must be in the manifest"));
    let Some(file_path) = entry.require(&root) else {
        return; // SKIP already announced by CorpusFile::require
    };

    let dir = TempDir::new("control");
    stage_probe_crate(&dir.0, None);
    let apparatus_digest = build_and_run_probe(&dir.0, &file_path);

    // If this fails, a red result from the mutation test above is
    // attributable to the copy-and-rebuild apparatus itself, not the
    // injection -- exactly the distinction `lint-red-proof.sh`'s control run
    // exists for (`DEC-009`).
    assert_eq!(
        apparatus_digest, entry.oracle.raw_checksum,
        "the UNMUTATED copy-and-rebuild apparatus must reproduce the pinned digest"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// SPEC-025 — the Bayer mosaic oracle's byte-aligned red-proof (manifest-folded)
// ─────────────────────────────────────────────────────────────────────────────
//
// STAGE-006's capstone. The mosaic is still a single sensor plane, so PROJ-001's
// layer-0 contract — the unpacked plane's MD5 equals `dnglab analyze
// --raw-checksum` — transfers to a Bayer file unchanged (the checksum is over
// the raw mosaic bytes, independent of demosaic).
//
// **SPEC-027 folded the Bayer plane claim onto the manifest.** `CANON_BAYER` and
// `NIKON_BAYER` are now in `DECODABLE`, so `plane_md5_matches_the_pinned_raw_checksum`
// hashes both and compares against each one's manifest `raw_checksum`, exactly
// like the four mono entries — and `compressed_files_are_skipped_by_name`'s
// partition is now `DECODABLE (6) + SKIPPED_COMPRESSED (3) == 9` (SPEC-044 later moved
// the two Compression-7 DNGs to `DECODABLE_COMPRESSED`: 6 + 2 + 1). The bespoke
// direct-path Bayer oracle test and the hard-coded
// `CANON_RAW_CHECKSUM`/`NIKON_RAW_CHECKSUM` constants it used are gone: nothing
// here pins a Bayer checksum as a literal any more.
//
// What stays Bayer-specific is the RED-PROOF, for one reason: the mono red-proof
// above injects a sub-byte `BitReader` fault that a 16-bit plane never reaches.
// Both Bayer files are 16-bit, so their red-proof swaps the byte order in
// `unpack_byte_aligned` instead — the exact swap DEC-029 moved onto this oracle
// (SPEC-028 assembled the Nikon's 12 strips; the removed `SampleExceedsWhiteLevel`
// assertion used to be what caught a byte-swapped, wildly out-of-range sample, so
// this oracle is now the only guard left). Its reference file (the 12-strip
// Nikon) and expected checksum are sourced from the manifest, like every other
// decodable entry.

/// The Bayer red-proof's fault: swap the two byte-order arms of
/// `unpack_byte_aligned`'s 16-bit branch (`src/plane.rs:211–212`), so a
/// little-endian container is read big-endian and vice versa. `from_le_bytes`
/// and `from_be_bytes` each occur exactly once in `src/plane.rs` (asserted),
/// and the swap goes through a placeholder so the two replacements cannot
/// collide. Every 16-bit sample is byte-swapped — values change throughout, the
/// buffer length never does (the same discipline as `inject_chunk_extraction_fault`)
/// — and it is the exact byte-swap DEC-029 says this oracle now guards.
fn inject_byte_order_swap_fault(plane_rs: &Path) {
    let src = std::fs::read_to_string(plane_rs)
        .unwrap_or_else(|e| panic!("read {}: {e}", plane_rs.display()));

    const LE: &str = "u16::from_le_bytes(*chunk)";
    const BE: &str = "u16::from_be_bytes(*chunk)";
    const PLACEHOLDER: &str = "u16::RED_PROOF_BYTE_ORDER_SWAP(*chunk)";

    for (needle, what) in [(LE, "from_le_bytes"), (BE, "from_be_bytes")] {
        let occurrences = src.matches(needle).count();
        assert_eq!(
            occurrences, 1,
            "expected exactly one `{needle}` ({what}) in src/plane.rs \
             (unpack_byte_aligned's 16-bit branch); found {occurrences} -- the injection \
             point moved, update this test"
        );
    }

    // LE -> PLACEHOLDER, BE -> LE, PLACEHOLDER -> BE: a clean swap of the two
    // arms. PLACEHOLDER is never written to disk; it only keeps step two from
    // re-touching the arm step one just changed.
    let mutated = src
        .replacen(LE, PLACEHOLDER, 1)
        .replacen(BE, LE, 1)
        .replacen(PLACEHOLDER, BE, 1);
    assert!(
        mutated != src && !mutated.contains(PLACEHOLDER),
        "the byte-order swap did not rewrite src/plane.rs as expected"
    );
    std::fs::write(plane_rs, mutated)
        .unwrap_or_else(|e| panic!("write mutated {}: {e}", plane_rs.display()));
}

#[test]
fn a_byte_order_swap_turns_the_bayer_oracle_red() {
    // AC2 — a byte-order swap injected into unpack_byte_aligned turns the Bayer
    // plane's MD5 red. The Nikon (12-strip) is the reference, so this also
    // exercises SPEC-028's multi-strip assembly inside the staged copy. Its
    // reference file and expected checksum come from the manifest (SPEC-027),
    // like every other decodable entry.
    let manifest = Manifest::load().expect("tests/corpus/manifest.toml must parse");
    let root = CorpusRoot::resolve();
    let entry = manifest
        .get(NIKON_BAYER)
        .unwrap_or_else(|| panic!("{NIKON_BAYER} must be in the manifest"));
    let Some(file_path) = entry.require(&root) else {
        return; // SKIP already announced by CorpusFile::require
    };

    // The honest digest, computed IN-PROCESS via the real, UNMUTATED
    // unpack_into already linked into this binary -- recomputed here (not merely
    // read from the manifest) so this test does not depend on
    // `plane_md5_matches_the_pinned_raw_checksum` having run first.
    let (_, _, _, honest_digest) =
        decode_and_hash(&file_path).unwrap_or_else(|e| panic!("{NIKON_BAYER}: {e}"));
    assert_eq!(
        honest_digest, entry.oracle.raw_checksum,
        "the honest tree must match the pinned Nikon raw-checksum before this red-proof \
         means anything"
    );

    let dir = TempDir::new("bayer-mutant");
    stage_probe_crate(&dir.0, Some(inject_byte_order_swap_fault));
    let mutant_digest = build_and_run_probe(&dir.0, &file_path);

    // The one sentence this spec exists for: assert the OUTPUT changed before
    // concluding anything about what the test caught.
    assert_ne!(
        mutant_digest, honest_digest,
        "the injected byte-order swap did NOT change the Bayer plane MD5 -- it is a semantic \
         no-op, not a real fault, and this red-proof has caught NOTHING. (This is the guard \
         DEC-029 moved onto the oracle; it must be able to go red.)"
    );

    eprintln!(
        "BAYER RED-PROOF ({NIKON_BAYER}, byte-aligned path): honest={honest_digest} \
         mutant={mutant_digest} -- the byte-order swap turned the oracle red"
    );
}

#[test]
fn the_bayer_red_proof_control_is_green() {
    // AC2's negative control: without it, a red above could be the
    // copy-and-rebuild apparatus rather than the injection -- the distinction
    // `lint-red-proof.sh` exists for (DEC-009). Reference + checksum via the
    // manifest (SPEC-027).
    let manifest = Manifest::load().expect("tests/corpus/manifest.toml must parse");
    let root = CorpusRoot::resolve();
    let entry = manifest
        .get(NIKON_BAYER)
        .unwrap_or_else(|| panic!("{NIKON_BAYER} must be in the manifest"));
    let Some(file_path) = entry.require(&root) else {
        return; // SKIP already announced by CorpusFile::require
    };

    let dir = TempDir::new("bayer-control");
    stage_probe_crate(&dir.0, None);
    let apparatus_digest = build_and_run_probe(&dir.0, &file_path);

    assert_eq!(
        apparatus_digest, entry.oracle.raw_checksum,
        "the UNMUTATED copy-and-rebuild apparatus must reproduce the pinned Nikon checksum"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// SPEC-044 — the Compression-7 (lossless-JPEG) oracle's red-proof
// ─────────────────────────────────────────────────────────────────────────────
//
// The two held Compression-7 DNGs are hashed by
// `plane_md5_matches_the_pinned_raw_checksum` (via `DECODABLE_COMPRESSED`). None
// of the `src/plane.rs` injectors above reach their decode: it runs in
// `src/ljpeg.rs`. And SPEC-046's tier-A round-trip red-proof cannot stand in --
// its encoder shares the decoder's interleave convention
// (`shared-path-oracle-tautology`). So this red-proof mutates the staged copy's
// `src/ljpeg.rs` and runs the real files through it.

/// The Compression-7 red-proof's fault: a per-component predictor neighbour.
/// In a two-component column-interleave scan, component `k`'s left neighbour
/// `Ra` is its OWN previous sample, two output columns back. This makes both
/// `Ra` reads in `predict_component` take ONE column back -- the adjacent,
/// OTHER component's sample -- the classic mistake of predicting the
/// interleaved plane as if it were one component. Values change wherever the
/// two column phases differ; the entropy bits consumed never change, so it
/// cannot turn into a `Truncated` error instead of a wrong digest.
fn inject_two_component_neighbour_fault(ljpeg_rs: &Path) {
    let src = std::fs::read_to_string(ljpeg_rs)
        .unwrap_or_else(|e| panic!("read {}: {e}", ljpeg_rs.display()));

    let needle = "neighbour(out, slot, 2)";
    let occurrences = src.matches(needle).count();
    assert_eq!(
        occurrences, 2,
        "expected exactly two `{needle}` in src/ljpeg.rs (predict_component's same-component \
         Ra reads); found {occurrences} -- the injection point moved, update this test"
    );

    let mutated = src.replace(
        needle,
        "neighbour(out, slot, 1) /* RED-PROOF INJECTION -- tests/plane_oracle.rs, never in the real tree */",
    );
    std::fs::write(ljpeg_rs, mutated)
        .unwrap_or_else(|e| panic!("write mutated {}: {e}", ljpeg_rs.display()));
}

/// The held Compression-7 files present in this corpus, with their manifest
/// `raw_checksum`. Empty (each absence announced by `CorpusFile::require`)
/// when there is no corpus.
fn present_compression7_files() -> Vec<(&'static str, PathBuf, String)> {
    let manifest = Manifest::load().expect("tests/corpus/manifest.toml must parse");
    let root = CorpusRoot::resolve();
    DECODABLE_COMPRESSED
        .iter()
        .filter_map(|path| {
            let entry = manifest.entry(path)?;
            entry
                .require(&root)
                .map(|p| (*path, p, entry.oracle.raw_checksum.clone()))
        })
        .collect()
}

#[test]
fn ljpeg_decode_fault_turns_compression7_oracle_red() {
    let files = present_compression7_files();
    if files.is_empty() {
        return; // SKIP already announced by CorpusFile::require
    }

    let dir = TempDir::new("ljpeg-mutant");
    stage_probe_crate_into(
        &dir.0,
        "src/ljpeg.rs",
        Some(inject_two_component_neighbour_fault),
    );

    // Both byte orders when both are present: Typ 246 is big-endian, K3III
    // little-endian (and carries the APP0 DEC-039 skips).
    for (path, file_path, pinned) in files {
        // The honest digest, IN-PROCESS via the real, UNMUTATED decoder linked
        // into this binary -- so this test does not depend on the oracle test
        // having run first.
        let (_, _, _, honest_digest) =
            decode_and_hash(&file_path).unwrap_or_else(|e| panic!("{path}: {e}"));
        assert_eq!(
            honest_digest, pinned,
            "{path}: the honest tree must match the pinned raw_checksum before this red-proof \
             means anything"
        );

        let mutant_digest = build_and_run_probe(&dir.0, &file_path);
        // Assert the OUTPUT changed before concluding anything.
        assert_ne!(
            mutant_digest, honest_digest,
            "{path}: the injected two-component neighbour fault did NOT change the plane MD5 -- \
             it is a semantic no-op, and this red-proof has caught NOTHING"
        );
        eprintln!(
            "LJPEG RED-PROOF ({path}): honest={honest_digest} mutant={mutant_digest} -- the \
             injected two-component fault turned the Compression-7 oracle red"
        );
    }
}

#[test]
fn the_ljpeg_red_proof_control_is_green() {
    // The negative control: the UNMUTATED staged copy must reproduce each pinned
    // digest, or a red above could be the copy-and-rebuild apparatus rather
    // than the injection (DEC-009).
    let files = present_compression7_files();
    if files.is_empty() {
        return; // SKIP already announced by CorpusFile::require
    }

    let dir = TempDir::new("ljpeg-control");
    stage_probe_crate_into(&dir.0, "src/ljpeg.rs", None);
    for (path, file_path, pinned) in files {
        let apparatus_digest = build_and_run_probe(&dir.0, &file_path);
        assert_eq!(
            apparatus_digest, pinned,
            "{path}: the UNMUTATED copy-and-rebuild apparatus must reproduce the pinned digest"
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// SPEC-058 -- the tile-window red-proof (AC7)
// ─────────────────────────────────────────────────────────────────────────────
//
// A tiled Compression-7 plane decodes each full-size edge tile through a
// clipped window (`DEC-056`): columns right of the plane have their difference
// read and dropped. This mutates that ONE clip decision, `Window::is_visible`,
// so the window keeps one column too many. On an interior tile nothing changes
// (no column reaches the bound); on a right-edge tile the extra column lands on
// the first sample of the NEXT plane row, which an earlier tile already wrote --
// a wrong plane, not a decode error. The tier-A fixture runs everywhere; the
// Pixel files join when the corpus is present.

/// Make `Window::is_visible` admit one extra column.
fn inject_window_clip_fault(ljpeg_rs: &Path) {
    let src = std::fs::read_to_string(ljpeg_rs)
        .unwrap_or_else(|e| panic!("read {}: {e}", ljpeg_rs.display()));
    let needle = "col < self.visible_width";
    let occurrences = src.matches(needle).count();
    assert_eq!(
        occurrences, 1,
        "expected exactly one `{needle}` in src/ljpeg.rs (Window::is_visible); found \
         {occurrences} -- the injection point moved, update this test"
    );
    let mutated = src.replace(
        needle,
        "col <= self.visible_width /* RED-PROOF INJECTION -- tests/plane_oracle.rs, never in the real tree */",
    );
    std::fs::write(ljpeg_rs, mutated)
        .unwrap_or_else(|e| panic!("write mutated {}: {e}", ljpeg_rs.display()));
}

/// A tier-A tiled Compression-7 DNG written by the SPEC-057 writer: a 21x13
/// Bayer plane in 8x4 tiles (3 x 4 = 12 tiles), each a full-size two-component
/// (Nf=2) SOF-3 frame, so the right column of tiles shows 5 of 8 columns (odd,
/// under Nf=2) and the bottom row 1 of 4 rows. Returns the file path and the
/// MD5 of the input plane as little-endian u16 -- the digest an honest decode
/// must reproduce.
fn tiled_window_fixture(dir: &Path) -> (PathBuf, String) {
    use dng_writer::{
        write_dng, DngDescription, DngMeta, IfdLayout, Organisation, Payload, PlaneKind,
    };
    let (width, height, tile_width, tile_length) = (21u32, 13u32, 8u32, 4u32);
    let plane: Vec<u16> = (0..width * height)
        .map(|i| ((i.wrapping_mul(2_654_435_761) >> 7) & 0xFFFF) as u16)
        .collect();
    let mut chunks = Vec::new();
    for ty in 0..height.div_ceil(tile_length) {
        for tx in 0..width.div_ceil(tile_width) {
            let mut tile = Vec::new();
            for r in 0..tile_length {
                for c in 0..tile_width {
                    let (x, y) = (tx * tile_width + c, ty * tile_length + r);
                    tile.push(if x < width && y < height {
                        plane[(y * width + x) as usize]
                    } else {
                        0xBEEF
                    });
                }
            }
            chunks.push(tiff::lj92_strip_components(
                &tile,
                tile_width as usize,
                tile_length as usize,
                16,
                2,
                0x11,
            ));
        }
    }
    let d = DngDescription {
        order: tiff::Order::Little,
        layout: IfdLayout::PreviewIfd0WithSensorSubIfd,
        width,
        height,
        bits_per_sample: 16,
        kind: PlaneKind::Cfa {
            repeat_dim: [2, 2],
            pattern: vec![0, 1, 1, 2],
            plane_color: vec![0, 1, 2],
        },
        organisation: Organisation::Tiles {
            tile_width,
            tile_length,
            edge_fill: 0xBEEF,
        },
        payload: Payload::Encoded {
            compression: 7,
            chunks,
        },
        meta: DngMeta::default(),
        opcode_lists: [None, None, None],
        extra_tags: Vec::new(),
        fault: None,
    };
    let bytes = write_dng(&d).expect("writer accepts the tiled fixture");
    let path = dir.join("tiled-window-fixture.dng");
    std::fs::write(&path, bytes).unwrap_or_else(|e| panic!("write {}: {e}", path.display()));
    (path, md5::to_hex(&plane_md5(&plane)))
}

#[test]
fn window_clip_red_proof() {
    let fixture_dir = TempDir::new("window-fixture");
    let (fixture, fixture_digest) = tiled_window_fixture(&fixture_dir.0);
    let mut targets: Vec<(String, PathBuf, String)> =
        vec![("tier-A tiled fixture".to_string(), fixture, fixture_digest)];
    targets.extend(
        present_compression7_files()
            .into_iter()
            .filter(|(path, _, _)| PIXEL_TILED.contains(path))
            .map(|(path, p, pinned)| (path.to_string(), p, pinned)),
    );

    // Negative control 1 (DEC-009): the real, UNMUTATED decoder linked into
    // this binary reproduces every expected digest.
    for (label, path, expected) in &targets {
        let (_, _, _, honest) = decode_and_hash(path).unwrap_or_else(|e| panic!("{label}: {e}"));
        assert_eq!(
            &honest, expected,
            "{label}: the honest tree must match before this red-proof means anything"
        );
    }

    // Negative control 2: the UNMUTATED copy-and-rebuild apparatus reproduces
    // them too, so a red below is the injection, not the apparatus.
    let control = TempDir::new("window-control");
    stage_probe_crate_into(&control.0, "src/ljpeg.rs", None);
    for (label, path, expected) in &targets {
        assert_eq!(
            &build_and_run_probe(&control.0, path),
            expected,
            "{label}: the UNMUTATED apparatus must reproduce the expected digest"
        );
    }

    // The red-proof: one extra visible column at the right edge.
    let mutant = TempDir::new("window-mutant");
    stage_probe_crate_into(&mutant.0, "src/ljpeg.rs", Some(inject_window_clip_fault));
    for (label, path, expected) in &targets {
        let mutant_digest = build_and_run_probe(&mutant.0, path);
        assert_ne!(
            &mutant_digest, expected,
            "{label}: the injected window-clip fault did NOT change the plane MD5 -- this \
             red-proof has caught NOTHING"
        );
        eprintln!(
            "WINDOW RED-PROOF ({label}): honest={expected} mutant={mutant_digest} -- one extra \
             visible column turned the tiled oracle red"
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// SPEC-045 -- plane-level determinism for the held Compression-7 files
// ─────────────────────────────────────────────────────────────────────────────
//
// SPEC-044 already pins the develop-level byte-identity of a held
// Compression-7 file (`tests/develop_oracle.rs`); this is the PLANE-level
// counterpart, one layer down, on the decoder's own output.
//
// The cross-platform basis is by construction, not by luck: the whole
// Compression-7 route (`plane::unpack_into` -> `ljpeg::decode_into`) is
// integer-only -- Huffman decode, `EXTEND`, the seven predictors and the
// two-component de-interleave are `u16`/`i32` arithmetic with `u16` modular
// wrap (`DEC-018`), and there is no floating point, no hashing of addresses,
// no threading, and no platform-dependent type on the path. The same bytes
// therefore yield the same plane on macOS and Linux; the pinned `dnglab`
// digest (`raw_checksum`, asserted below and by
// `plane_md5_matches_the_pinned_raw_checksum`) is the cross-implementation
// ground truth that CI on Linux and a local run on macOS both have to hit.

#[test]
fn compression7_plane_is_byte_identical_across_two_decodes() {
    let files = present_compression7_files();
    if files.is_empty() {
        return; // SKIP already announced by CorpusFile::require
    }
    for (path, file_path, pinned) in files {
        let bytes = std::fs::read(&file_path).unwrap_or_else(|e| panic!("{path}: read: {e}"));
        let container = Container::parse(&bytes).unwrap_or_else(|e| panic!("{path}: {e}"));
        let sensor = container.sensor().unwrap_or_else(|e| panic!("{path}: {e}"));
        let pixels = usize::try_from(u64::from(sensor.width) * u64::from(sensor.height))
            .expect("plane fits this host");

        // Two INDEPENDENT decodes into separately-allocated buffers, the second
        // pre-filled with a different pattern, so an output that depended on a
        // buffer's prior contents (an unwritten sample) could not agree by
        // accident.
        let mut first = vec![0u16; pixels];
        unpack_into(&sensor, container.byte_order(), &bytes, &mut first)
            .unwrap_or_else(|e| panic!("{path}: first decode: {e}"));
        let mut second = vec![0xFFFFu16; pixels];
        unpack_into(&sensor, container.byte_order(), &bytes, &mut second)
            .unwrap_or_else(|e| panic!("{path}: second decode: {e}"));

        assert!(
            first == second,
            "{path}: two decodes of the same Compression-7 plane are not byte-identical"
        );
        let digest = md5::to_hex(&plane_md5(&first));
        assert_eq!(
            digest, pinned,
            "{path}: the deterministic plane must also be the pinned dnglab digest"
        );
        eprintln!("COMPRESSION-7 PLANE ({path}): two decodes byte-identical, md5 {digest}");
    }
}
