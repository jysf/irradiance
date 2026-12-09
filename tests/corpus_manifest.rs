//! `SPEC-002` — the corpus manifest reader, and the skip that has to be seen.
//!
//! Three of these tests run anywhere. The fourth
//! (`corpus_files_match_their_pinned_sha256`) needs tier-B files, which are
//! never committed (`DEC-003`), so it skips per-entry when they are absent —
//! and `just test` prints the corpus-status lines that make the skip visible
//! before this suite runs. See `examples/corpus-status.rs` for why the
//! loudness cannot live in here.

#[path = "support/corpus.rs"]
mod corpus;

use corpus::{is_local_only, sha256, CorpusFile, CorpusRoot, LocalPins, Manifest, Status};
use std::path::{Path, PathBuf};

/// Entry count is asserted against a literal so that adding a manifest entry
/// without looking at this file is a *failure*, not a silent no-op.
///
/// `7 → 9` (SPEC-027): the two uncompressed Bayer DNGs — Canon 5D-III
/// (single-strip) and Nikon D300S (12-strip) — are now registered here.
///
/// `12 → 14` (SPEC-097): the colour Leica M10 and M11, promoted from
/// `[[available]]` once a precision below `BitsPerSample` decodes (`DEC-085`).
///
/// `14 → 17` (SPEC-098): the colour Leica Q2, Q3 and SL3, promoted once the
/// colour entries apply their mandatory `FixBadPixelsConstant` (`DEC-086`).
///
/// `17 → 14 + 3` (PATCH-008): the M11, Q3 and SL3 (`-PB`, no stated licence)
/// moved to the local pin file, which `Manifest::load` merges when present.
const MANIFEST_ENTRIES: usize = 14;
const LOCAL_ENTRIES: usize = 3;

// ─────────────────────────────────────────────────────────────────────────────
// 1. the reader exists and reads all 17 manifest entries
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn corpus_manifest_parses() {
    let m = Manifest::load().expect("tests/corpus/manifest.toml must parse");

    assert_eq!(
        m.files.len(),
        MANIFEST_ENTRIES + if m.local { LOCAL_ENTRIES } else { 0 },
        "manifest entry count changed — update MANIFEST_ENTRIES and check whoever \
         consumes the new entry"
    );

    for f in &m.files {
        // Every field this spec promises to expose, on every entry.
        assert!(!f.path.is_empty(), "entry has an empty path");
        assert!(
            !f.path.starts_with('/'),
            "{}: manifest paths are relative to $IRRADIANCE_CORPUS_DIR (DEC-003)",
            f.path
        );
        assert_eq!(
            f.sha256.len(),
            64,
            "{}: sha256 must be 64 hex chars",
            f.path
        );
        assert!(
            f.sha256.bytes().all(|b| b.is_ascii_hexdigit()),
            "{}: sha256 is not hex",
            f.path
        );
        assert!(f.bytes > 0, "{}: bytes must be positive", f.path);
        assert_eq!(
            f.tier, "b",
            "{}: only tier B lives in this manifest",
            f.path
        );
        // DEC-003: licence provenance has no second chance. The reader is what
        // makes "EVERY entry MUST carry licence and source" mechanical.
        assert!(!f.licence.is_empty(), "{}: missing licence", f.path);
        assert!(!f.source.is_empty(), "{}: missing source", f.path);
        assert!(
            !f.oracle.raw_checksum.is_empty(),
            "{}: missing oracle.raw_checksum — nothing pins this file's ground truth",
            f.path
        );
    }

    // The reference frame, spot-checked against DEC-003 / docs/measured-q2m-dng.md.
    let reference = m
        .get("LEICA-Q2-MONO/L1021223.DNG")
        .expect("the reference frame must be in the manifest");
    assert_eq!(
        reference.sha256,
        "5957a4ca64b87b81309a4b77cb86a595e150f169125016f3803f08b9f893b14d"
    );
    assert_eq!(reference.bytes, 85_796_864);
    assert_eq!(
        reference.oracle.raw_checksum,
        "cb653b5bec24d166eef2fd258ee61ac4"
    );
    assert_eq!(reference.oracle.strip_bytes, Some(83_026_944));
    assert_eq!(reference.oracle.pgm_bytes, Some(94_887_955));

    // Layer-0 arithmetic, free and corpus-independent (AGENTS.md §12 bar 3):
    // 8424 x 5632 x 14 bits must be exactly StripByteCounts.
    assert_eq!(8424u64 * 5632 * 14 / 8, 83_026_944);

    // The 16-bit M Monochrom closes the same way: 5216 x 3472 x 16 bits.
    let m_mono = m
        .get("LEICA-M-MONOCHROM/L1000622.DNG")
        .expect("the CC0 M Monochrom frame must be in the manifest");
    assert_eq!(m_mono.licence, "CC0-1.0");
    assert_eq!(m_mono.oracle.strip_bytes, Some(36_219_904));
    assert_eq!(5216u64 * 3472 * 16 / 8, 36_219_904);

    // The two JPEG-compressed entries pin an oracle checksum but no layer-0
    // arithmetic — optional-by-design, not accidentally absent.
    let pef = m
        .get("PENTAX-K3III-MONO/K3III.PEF")
        .expect("the Pentax PEF must be in the manifest");
    assert_eq!(pef.oracle.strip_bytes, None);
    assert!(!pef.oracle.raw_checksum.is_empty());

    // SPEC-027: the two Bayer (CFA) files. CC0-1.0 from raw.pixls.us, their
    // `raw_checksum` pinned against dnglab 0.7.2. `pgm_bytes`/`strip_bytes` are
    // omitted by design (the oracle keys on raw_checksum; the 12-strip Nikon has
    // no single layer-0 strip figure) — asserted here so "omitted" stays a
    // decision, not an accident.
    let canon = m
        .get("CANON-EOS-5D-MARK-III/5G4A9394.DNG")
        .expect("the Canon 5D-III Bayer DNG must be in the manifest");
    assert_eq!(canon.licence, "CC0-1.0");
    assert_eq!(canon.bytes, 48_382_640);
    assert_eq!(
        canon.oracle.raw_checksum,
        "a18235d6abced4df9948b6fbe91aba7c"
    );
    assert_eq!(canon.oracle.strip_bytes, None);
    assert_eq!(canon.oracle.pgm_bytes, None);

    let nikon = m
        .get("NIKON-D300S/_DSC4615.DNG")
        .expect("the Nikon D300S Bayer DNG must be in the manifest");
    assert_eq!(nikon.licence, "CC0-1.0");
    assert_eq!(nikon.bytes, 37_562_890);
    assert_eq!(
        nikon.oracle.raw_checksum,
        "b8e8025d370cc2e97f675e63a0e6bbdb"
    );
    assert_eq!(nikon.oracle.strip_bytes, None);
}

#[test]
fn corpus_root_defaults_and_is_overridable() {
    // Default: the gitignored repo-local directory, resolved from the crate
    // root so the cwd cannot change the answer.
    let explicit = CorpusRoot::at("/nowhere/in/particular");
    assert_eq!(explicit.path, PathBuf::from("/nowhere/in/particular"));

    let m = Manifest::load().expect("manifest must parse");
    let f = &m.files[0];
    assert_eq!(
        f.resolve(&explicit),
        Path::new("/nowhere/in/particular").join(&f.path),
        "entry paths resolve under the root, component-wise"
    );

    // Whatever the environment says, the resolved root is absolute and the
    // default lands on tests/corpus/tier-b (DEC-003).
    let resolved = CorpusRoot::resolve();
    if !resolved.from_env {
        assert!(
            resolved.path.ends_with("tests/corpus/tier-b"),
            "default root must be tests/corpus/tier-b, got {}",
            resolved.path.display()
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 2. sha256 mismatch is caught — the red-proof, with its negative control
// ─────────────────────────────────────────────────────────────────────────────

/// A synthetic one-entry manifest over `bytes` of content, pinning `sha`.
fn synthetic_manifest(sha: &str, bytes: u64) -> String {
    format!(
        r#"
[[file]]
path        = "SYNTHETIC/planted.bin"
tier        = "b"
bytes       = {bytes}
sha256      = "{sha}"
licence     = "own-work"
source      = "planted by corpus_hash_mismatch_fails"

  [file.oracle]
  raw_checksum = "00000000000000000000000000000000"
"#
    )
}

/// A temp directory that removes itself, so a failing test cannot leave
/// fixtures behind.
struct TempRoot(PathBuf);

impl TempRoot {
    fn new(tag: &str) -> TempRoot {
        let dir =
            std::env::temp_dir().join(format!("irradiance-spec002-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("SYNTHETIC")).expect("create temp corpus root");
        TempRoot(dir)
    }

    fn plant(&self, content: &[u8]) {
        std::fs::write(self.0.join("SYNTHETIC").join("planted.bin"), content)
            .expect("plant fixture");
    }

    fn root(&self) -> CorpusRoot {
        CorpusRoot::at(&self.0)
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn only_entry(text: &str) -> CorpusFile {
    let m = Manifest::parse(text).expect("synthetic manifest must parse");
    assert_eq!(m.files.len(), 1);
    m.files.into_iter().next().expect("one entry")
}

#[test]
fn corpus_hash_mismatch_fails() {
    let good = b"irradiance corpus fixture: the bytes the manifest pins\n";
    let good_sha = sha256::to_hex(&sha256::hash(good));

    // A single flipped byte — SAME LENGTH, so the size check cannot be what
    // catches it. This is a red-proof of the sha256 comparison itself.
    let mut corrupt = good.to_vec();
    corrupt[0] ^= 0x01;
    assert_eq!(corrupt.len(), good.len());

    let tmp = TempRoot::new("hash");
    let entry = only_entry(&synthetic_manifest(&good_sha, good.len() as u64));

    // ── negative control: the honest file must PASS. Without this, a red
    //    proves only that verify() returns Err, not that it discriminates
    //    (the DEC-009 lesson, applied to a second oracle).
    tmp.plant(good);
    entry
        .verify(&tmp.root())
        .expect("an intact file must verify clean — otherwise the red below proves nothing");

    // ── the red: corrupt bytes must be rejected, naming the file.
    tmp.plant(&corrupt);
    let err = entry
        .verify(&tmp.root())
        .expect_err("a corrupted file must NOT verify");

    assert!(
        err.contains("SYNTHETIC/planted.bin"),
        "the failure must name the file; got: {err}"
    );
    assert!(
        err.contains("sha256 mismatch"),
        "the failure must say what mismatched; got: {err}"
    );
    assert!(
        err.contains(&good_sha),
        "the failure must quote the expected digest; got: {err}"
    );
}

#[test]
fn corpus_truncation_fails_by_size() {
    let good = b"irradiance corpus fixture: the bytes the manifest pins\n";
    let good_sha = sha256::to_hex(&sha256::hash(good));

    let tmp = TempRoot::new("trunc");
    let entry = only_entry(&synthetic_manifest(&good_sha, good.len() as u64));

    tmp.plant(&good[..good.len() - 5]);
    let err = entry
        .verify(&tmp.root())
        .expect_err("a truncated file must NOT verify");
    assert!(err.contains("SYNTHETIC/planted.bin"), "got: {err}");
    assert!(err.contains("size mismatch"), "got: {err}");
}

#[test]
fn corpus_absent_file_is_missing_not_an_error() {
    let tmp = TempRoot::new("absent");
    let entry = only_entry(&synthetic_manifest(&"0".repeat(64), 1));

    // Nothing planted: absence is a SKIP, not a failure.
    assert_eq!(entry.status(&tmp.root()), Status::Missing);
    assert!(entry.require(&tmp.root()).is_none());
}

#[test]
fn manifest_rejects_entries_missing_provenance() {
    // DEC-003's "EVERY entry MUST carry licence and source" is enforced by the
    // reader, not by remembering.
    let no_licence = r#"
[[file]]
path   = "SYNTHETIC/x.bin"
tier   = "b"
bytes  = 1
sha256 = "0000000000000000000000000000000000000000000000000000000000000000"
source = "somewhere"

  [file.oracle]
  raw_checksum = "00"
"#;
    let err = Manifest::parse(no_licence).expect_err("an entry with no licence must be rejected");
    assert!(err.contains("licence"), "got: {err}");
    assert!(
        err.contains("SYNTHETIC/x.bin"),
        "the error must name the entry; got: {err}"
    );

    let bad_sha = r#"
[[file]]
path    = "SYNTHETIC/x.bin"
tier    = "b"
bytes   = 1
sha256  = "deadbeef"
licence = "own-work"
source  = "somewhere"

  [file.oracle]
  raw_checksum = "00"
"#;
    let err = Manifest::parse(bad_sha).expect_err("a short sha256 must be rejected");
    assert!(err.contains("sha256"), "got: {err}");
}

// ─────────────────────────────────────────────────────────────────────────────
// 3. the hash function itself, proven against NIST vectors
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn sha256_matches_published_vectors() {
    // FIPS 180-4 / NIST CSRC example vectors.
    let cases: [(&[u8], &str); 3] = [
        (
            b"",
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        ),
        (
            b"abc",
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        ),
        (
            b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq",
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",
        ),
    ];
    for (input, expected) in cases {
        assert_eq!(
            sha256::to_hex(&sha256::hash(input)),
            expected,
            "SHA-256 of {:?} is wrong",
            String::from_utf8_lossy(input)
        );
    }

    // One million 'a' — exercises the multi-block path the corpus files use.
    let million = vec![b'a'; 1_000_000];
    assert_eq!(
        sha256::to_hex(&sha256::hash(&million)),
        "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
    );
}

#[test]
fn sha256_streaming_matches_one_shot() {
    // The corpus path hashes in 1 MiB chunks; any split must agree with the
    // one-shot digest, including splits that straddle the 64-byte block.
    let data: Vec<u8> = (0..5000u32).map(|i| (i % 251) as u8).collect();
    let one_shot = sha256::hash(&data);

    for split in [1usize, 63, 64, 65, 127, 128, 1000, 4999] {
        let mut h = sha256::Sha256::new();
        let (a, b) = data.split_at(split);
        h.update(a);
        h.update(b);
        assert_eq!(h.finish(), one_shot, "split at {split} changed the digest");
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 4. the tier-B test: verify what is present, skip what is not
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn corpus_files_match_their_pinned_sha256() {
    let m = Manifest::load().expect("manifest must parse");
    let root = CorpusRoot::resolve();

    let mut verified = 0usize;
    for f in &m.files {
        // `require` returns None for an absent file: that is the skip. It is
        // silent here on purpose — `cargo test` captures stdout/stderr of a
        // passing test. `just test` printed the corpus-status lines already.
        if f.require(&root).is_none() {
            continue;
        }
        if let Err(e) = f.verify(&root) {
            panic!("{e}");
        }
        verified += 1;
    }

    // Not an assertion on `verified > 0`: zero present files is the normal,
    // correct state on CI (DEC-003). The visible record of which files were
    // skipped is corpus-status, not this test.
    eprintln!("verified {verified}/{} corpus file(s)", m.files.len());
}

// ─────────────────────────────────────────────────────────────────────────────
// SPEC-062 — the optional [[file.preview]] pins
// ─────────────────────────────────────────────────────────────────────────────

/// Every DNG entry carries its exiftool preview pins; the PEF (a vendor
/// container, not a DNG preview source) carries none. 21 in all — the count
/// the SPEC-062 probe found — plus SPEC-097's 7 on the colour Leica M10 (3)
/// and M11 (4), plus SPEC-098's 9 on the colour Leica Q2, Q3 and SL3 (3 each):
/// 37.
#[test]
fn manifest_preview_pins_parse() {
    let m = Manifest::load().expect("manifest must parse with [[file.preview]] arrays");
    let mut total = 0usize;
    for f in &m.files {
        if f.path.ends_with(".PEF") {
            assert!(f.previews.is_none(), "{}: the PEF is left unpinned", f.path);
            continue;
        }
        let pins = f
            .previews
            .as_ref()
            .unwrap_or_else(|| panic!("{}: every DNG entry is pinned", f.path));
        assert!(!pins.is_empty(), "{}: empty preview pin list", f.path);
        total += pins.len();
    }
    // PATCH-008: the M11's 4 and the Q3's and SL3's 3 each are the local pin
    // file's, 27 + 10.
    assert_eq!(total, if m.local { 37 } else { 27 });

    // Spot check against the spec's probe table: the Q2M reference frame.
    let q2m = m
        .get("LEICA-Q2-MONO/L1021223.DNG")
        .expect("reference frame");
    let shape: Vec<(usize, u32, u32, u32, u32)> = q2m
        .previews
        .as_ref()
        .expect("pinned")
        .iter()
        .map(|p| (p.ifd_index, p.width, p.height, p.compression, p.photometric))
        .collect();
    assert_eq!(
        shape,
        vec![
            (0, 720, 480, 7, 6),
            (2, 1620, 1080, 7, 6),
            (3, 8368, 5584, 7, 6)
        ]
    );
}

fn manifest_with_preview(pin: &str) -> String {
    format!(
        r#"
[[file]]
path    = "SYNTHETIC/x.dng"
tier    = "b"
bytes   = 1
sha256  = "0000000000000000000000000000000000000000000000000000000000000000"
licence = "own-work"
source  = "somewhere"

  [file.oracle]
  raw_checksum = "00"

  [[file.preview]]
{pin}
"#
    )
}

#[test]
fn manifest_rejects_a_malformed_preview_pin() {
    let good = r#"  ifd_index = 0
  kind = "primary"
  width = 2
  height = 2
  compression = 1
  photometric = 2
  offset = 100
  length = 12"#;
    let m = Manifest::parse(&manifest_with_preview(good)).expect("a complete pin parses");
    assert_eq!(m.files[0].previews.as_ref().map(Vec::len), Some(1));

    // A missing field is rejected, naming the entry, the pin and the key.
    let no_length = good.replace("  length = 12", "");
    let err = Manifest::parse(&manifest_with_preview(&no_length))
        .expect_err("a pin with no length must be rejected");
    assert!(err.contains("SYNTHETIC/x.dng"), "got: {err}");
    assert!(err.contains("[[file.preview]] #1"), "got: {err}");
    assert!(err.contains("length"), "got: {err}");

    // An unknown kind is rejected by name.
    let bad_kind = good.replace("\"primary\"", "\"thumbnail\"");
    let err = Manifest::parse(&manifest_with_preview(&bad_kind))
        .expect_err("an unknown kind must be rejected");
    assert!(
        err.contains("kind") && err.contains("thumbnail"),
        "got: {err}"
    );

    // A negative offset is rejected.
    let negative = good.replace("offset = 100", "offset = -1");
    let err = Manifest::parse(&manifest_with_preview(&negative))
        .expect_err("a negative offset must be rejected");
    assert!(err.contains("offset"), "got: {err}");
}

// ─────────────────────────────────────────────────────────────────────────────
// SPEC-084 AC1 — the pre-flight states only what it checked. Tier A: the
// summary is a pure function of the counts and the two tool probes, so this
// needs neither a corpus nor either tool.
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn the_preflight_does_not_promise_what_it_cannot_see() {
    const PROMISE: &str = "no tier-B test will skip";
    let total = 9usize;
    for missing in [0usize, 1] {
        for exiftool in [false, true] {
            for dnglab in [false, true] {
                let present = total - missing;
                let lines = corpus::preflight_summary(
                    present,
                    total,
                    exiftool,
                    dnglab,
                    corpus::CORPUS_DIR_ENV,
                );
                let case =
                    format!("missing={missing} exiftool={exiftool} dnglab={dnglab}: {lines:?}");

                let promised = lines.iter().any(|l| l.contains(PROMISE));
                let honest = missing == 0 && exiftool && dnglab;
                assert_eq!(
                    promised, honest,
                    "the promise must appear exactly when nothing can skip — {case}"
                );

                for (tool, on_path) in [("exiftool", exiftool), ("dnglab", dnglab)] {
                    let named = lines.iter().any(|l| {
                        l.contains(tool) && l.contains("not on PATH") && l.contains("SKIP")
                    });
                    assert_eq!(
                        named, !on_path,
                        "{tool} must be named in a SKIP line exactly when it is absent — {case}"
                    );
                }

                let missing_line = lines
                    .iter()
                    .any(|l| l.contains("MISSING") && l.contains(corpus::CORPUS_DIR_ENV));
                assert_eq!(
                    missing_line,
                    missing > 0,
                    "a missing corpus file keeps the MISSING line naming the env var — {case}"
                );
            }
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// PATCH-008 — the local pin file: the -PB files' entries and pins
// ─────────────────────────────────────────────────────────────────────────────

/// A synthetic local-only path. Every value below is made up; the path is
/// spelt once, here, so no `-PB` name sits beside them (`scripts/pb-guard.py`).
const SYNTHETIC: &str = "SYNTHETIC-PB/plant.dng";

/// A synthetic pin file: one `[[file]]` entry for `path`, and one pin table.
fn synthetic_pins(path: &str) -> String {
    format!(
        r#"schema = 1

[[file]]
path            = "{path}"
tier            = "b"
bytes           = 12
sha256          = "{sha}"
licence         = "personal-evaluation-only"
source          = "a test"

  [file.oracle]
  raw_checksum  = "{md5}"

[pins."{path}".colour]
developed = [6, 4]
digest = "0x0123_4567_89ab_cdef"
digests = ["0x1", "fedcba9876543210"]
flag = true
sets = [
    [0.30000000000000004, -0.1, 1e-300, 0.0],
    [1.0, 2.0, 3.0, 4.0],
    [-0.0, 5e-324, 1.7976931348623157e308, 0.5],
]
"#,
        sha = "ab".repeat(32),
        md5 = "cd".repeat(16),
    )
}

#[test]
fn patch008_the_committed_manifest_holds_no_local_only_entry() {
    let m = Manifest::load_committed().expect("the committed manifest parses");
    assert!(!m.local);
    assert_eq!(m.files.len(), MANIFEST_ENTRIES);
    for f in &m.files {
        assert!(
            !is_local_only(&f.path),
            "{}: a -PB entry is committed",
            f.path
        );
    }
    assert!(is_local_only(SYNTHETIC) && !is_local_only("LEICA-Q2/L1000750.DNG"));
    // And the committed text names no -PB path in a [[file]] entry at all.
    let text = std::fs::read_to_string(corpus::crate_root().join(corpus::MANIFEST_SUBPATH))
        .expect("read the manifest");
    let planted = text.replacen(
        "path            = \"LEICA-Q2/L1000750.DNG\"",
        &format!("path            = \"{SYNTHETIC}\""),
        1,
    );
    assert_ne!(planted, text, "the plant changed the text");
    let parsed = Manifest::parse(&planted).expect("the planted text still parses");
    let err = parsed
        .refuse_local_only()
        .expect_err("a committed -PB entry is refused");
    assert!(
        err.contains(SYNTHETIC) && err.contains("committed manifest"),
        "{err}"
    );
    m.refuse_local_only()
        .expect("the real committed manifest passes");
}

#[test]
fn patch008_a_pin_file_merges_its_local_only_entries() {
    let pins = LocalPins::parse(&synthetic_pins(SYNTHETIC), PathBuf::from("pins.toml"))
        .expect("the synthetic pin file parses");
    let mut m = Manifest::load_committed().expect("the committed manifest parses");
    // Absent: the local-only file is skipped by name, and lists that name it
    // still agree with the manifest.
    assert!(m.entry(SYNTHETIC).is_none());
    assert!(m.holds(SYNTHETIC));
    assert_eq!(m.expected_count(&[SYNTHETIC, "LEICA-Q2/L1000750.DNG"]), 1);
    // Merged: it is an ordinary entry.
    m.merge(&pins).expect("a local-only entry merges");
    assert!(m.local);
    assert_eq!(m.files.len(), MANIFEST_ENTRIES + 1);
    let f = m.entry(SYNTHETIC).expect("merged");
    assert_eq!((f.bytes, f.sha256.as_str()), (12, "ab".repeat(32).as_str()));
    assert_eq!(m.expected_count(&[SYNTHETIC, "LEICA-Q2/L1000750.DNG"]), 2);
    // Twice is refused.
    let err = m.merge(&pins).expect_err("a second merge lists it twice");
    assert!(err.contains("listed twice"), "{err}");
}

#[test]
fn patch008_a_pin_file_may_hold_only_local_only_entries() {
    let pins = LocalPins::parse(
        &synthetic_pins("LEICA-Q2/L1000750.DNG"),
        PathBuf::from("pins.toml"),
    )
    .expect("parses");
    let mut m = Manifest::load_committed().expect("the committed manifest parses");
    let err = m
        .merge(&pins)
        .expect_err("a committed path in the pin file");
    assert!(
        err.contains("LEICA-Q2/L1000750.DNG") && err.contains("not a local-only"),
        "{err}"
    );
    // And a pin file without `schema = 1` is refused.
    let err = LocalPins::parse(
        &synthetic_pins(SYNTHETIC).replacen("schema = 1", "schema = 2", 1),
        PathBuf::from("pins.toml"),
    )
    .expect_err("schema 2");
    assert!(err.contains("schema"), "{err}");
}

#[test]
fn patch008_pin_tables_read_values_exactly() {
    let pins =
        LocalPins::parse(&synthetic_pins(SYNTHETIC), PathBuf::from("pins.toml")).expect("parses");
    let t = pins.section(SYNTHETIC, "colour");
    assert_eq!(t.ints("developed"), vec![6, 4]);
    assert_eq!(t.hex("digest"), 0x0123_4567_89ab_cdef);
    assert_eq!(t.hexes("digests"), vec![1, 0xfedc_ba98_7654_3210]);
    assert!(t.bool("flag"));
    // Floats come back bit for bit, the awkward ones included.
    let sets = t.sets("sets");
    let want: [[f64; 4]; 3] = [
        [0.1 + 0.2, -0.1, 1e-300, 0.0],
        [1.0, 2.0, 3.0, 4.0],
        [-0.0, f64::from_bits(1), f64::MAX, 0.5],
    ];
    for (got, want) in sets.iter().flatten().zip(want.iter().flatten()) {
        assert_eq!(got.to_bits(), want.to_bits(), "{got} != {want}");
    }
}

#[test]
#[should_panic(expected = "no [pins.\"SYNTHETIC-PB/plant.dng\".missing] table")]
fn patch008_a_missing_pin_table_names_itself() {
    let pins =
        LocalPins::parse(&synthetic_pins(SYNTHETIC), PathBuf::from("pins.toml")).expect("parses");
    let _ = pins.section(SYNTHETIC, "missing");
}

#[test]
#[should_panic(expected = "NOT/THERE.dng is not a [[file]] manifest entry")]
fn patch008_a_missing_committed_entry_still_panics() {
    let m = Manifest::load_committed().expect("the committed manifest parses");
    let _ = m.entry("NOT/THERE.dng");
}
