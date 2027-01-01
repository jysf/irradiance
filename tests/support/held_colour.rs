//! What the CFA writer's two corpus tests share (`SPEC-102`'s
//! `tests/dng_write_cfa_corpus.rs`, `SPEC-103`'s
//! `tests/dng_write_colour_corpus.rs`): the ten held colour DNGs and
//! `DEC-090` item 6's `dng_validate` bar.
//!
//! The including test must also declare `mod corpus`, `mod dng_write_oracle`,
//! `mod tools` and `mod writer_tools`.
#![allow(dead_code)]

use std::path::{Path, PathBuf};

use irradiance::ifd::Sensor;

use crate::corpus::{CorpusRoot, Manifest};
use crate::dng_write_oracle::read_back;
use crate::writer_tools::{complaints, run_validate, temp_file};

/// The ten held colour DNGs (`SPEC-102`, Inputs).
pub const FILES: [&str; 10] = [
    "CANON-EOS-5D-MARK-III/5G4A9394.DNG",
    "NIKON-D300S/_DSC4615.DNG",
    "GOOGLE-PIXEL-3A/IMG_20190918_164153.dng",
    "GOOGLE-PIXEL-4A/PXL_20201121_100251397.dng",
    PIXEL_7_PRO,
    "LEICA-M10/f5381888.dng",
    "LEICA-Q2/L1000750.DNG",
    "LEICA-M11-PB/leica_m11_01.dng",
    "LEICA-Q3-PB/leica_q3_01.dng",
    "LEICA-SL3-PB/leica_sl3_01.dng",
];
/// The held file whose `RATIONAL` `BlackLevel` holds true fractions.
pub const PIXEL_7_PRO: &str = "GOOGLE-PIXEL-7-PRO/PXL_20221204_063131635.dng";

/// The held file's path, sensor and plane, or `None` after a SKIP line.
pub fn source(path: &str) -> Option<(PathBuf, Sensor, Vec<u16>)> {
    let manifest = Manifest::load().expect("the corpus manifest parses");
    let file_path = manifest.entry(path)?.require(&CorpusRoot::resolve())?;
    let bytes = std::fs::read(&file_path).unwrap_or_else(|e| panic!("{path}: read: {e}"));
    let (sensor, plane) = read_back(&bytes).unwrap_or_else(|e| panic!("{path}: {e}"));
    Some((file_path, sensor, plane))
}

/// What a whole-area framing must give, and nothing else: its default crop is
/// the whole active area, and Adobe's demosaic wants two photosites around it.
pub fn padding_warnings() -> Vec<String> {
    ["left", "top", "right", "bottom"]
        .iter()
        .map(|edge| {
            format!(
                "*** Warning: Too little padding on {edge} edge of CFA image \
                 (possible interpolation artifacts) ***"
            )
        })
        .collect()
}

/// The complaint lines of `file`, sorted, so their order is not asserted.
pub fn validate(bin: &Path, file: &[u8], label: &str) -> Vec<String> {
    let tmp = temp_file(file, label);
    let text = run_validate(bin, &[], &tmp);
    let _ = std::fs::remove_file(&tmp);
    complaint_lines(&text, label)
}

pub fn complaint_lines(text: &str, label: &str) -> Vec<String> {
    // Without this, a run that validated nothing would look clean.
    assert!(text.contains("Validating"), "{label}: {text}");
    let mut lines: Vec<String> = complaints(text)
        .into_iter()
        .map(|l| l.trim().to_owned())
        .collect();
    lines.sort();
    lines
}

/// `Ok` when `complaints` are exactly the bar's for the framing.
pub fn meets_the_bar(complaints: &[String], whole_area: bool) -> Result<(), String> {
    let mut want = if whole_area {
        padding_warnings()
    } else {
        Vec::new()
    };
    want.sort();
    if complaints == want {
        Ok(())
    } else {
        Err(format!("got {complaints:#?}, want {want:#?}"))
    }
}
