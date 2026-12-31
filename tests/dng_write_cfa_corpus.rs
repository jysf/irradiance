//! `SPEC-102` tier B and tool-gated — the DNG writer's CFA plane on the ten
//! held colour DNGs (`$IRRADIANCE_CORPUS_DIR`; each file skips loudly, by
//! name, when absent) and through three outside readers.
//!
//! - AC8: every file at every framing reads back as its source, and at
//!   full-sensor framing demosaics exactly like it.
//! - AC9: Adobe `dng_validate` 1.7.1 (`$IRRADIANCE_DNG_VALIDATE`, local only)
//!   at `DEC-090` item 6's bar: `StandardCrop` clean, the two whole-area
//!   framings exactly the four crop-padding warnings, never an error.
//! - AC10: exiftool reads the CFA tags; dnglab's raw checksum matches.
//!
//! The three `-PB` files are reached through [`Manifest::entry`] and stay
//! local (`PATCH-008`): every check here compares an output with its source at
//! run time, and no value read from those files is written down. Every written
//! file goes to the OS temp dir and is deleted.

#[path = "support/dng_write_cfa.rs"]
mod cfa;
#[path = "support/corpus.rs"]
mod corpus;
#[path = "support/dng_write_oracle.rs"]
mod dng_write_oracle;
#[path = "support/tools.rs"]
mod tools;
#[path = "support/writer_tools.rs"]
mod writer_tools;

use std::path::{Path, PathBuf};

use corpus::{CorpusRoot, Manifest};
use dng_write_oracle::{cfa_options_from_sensor, check_round_trip, expected, read_back};
use irradiance::demosaic::demosaic_into;
use irradiance::dng::write::{write_to_vec, Framing};
use irradiance::ifd::{Rational, Sensor};
use writer_tools::{
    complaints, dng_validate_for, dnglab_raw_checksum, run_validate, run_validate_any, temp_file,
};

/// The ten held colour DNGs (`SPEC-102`, Inputs).
const FILES: [&str; 10] = [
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
const PIXEL_7_PRO: &str = "GOOGLE-PIXEL-7-PRO/PXL_20221204_063131635.dng";

const MODEL: &str = "irradiance SPEC-102 corpus";
const BUDGET: usize = 1 << 28;

/// The held file's path, sensor and plane, or `None` after a SKIP line.
fn source(path: &str) -> Option<(PathBuf, Sensor, Vec<u16>)> {
    let manifest = Manifest::load().expect("the corpus manifest parses");
    let file_path = manifest.entry(path)?.require(&CorpusRoot::resolve())?;
    let bytes = std::fs::read(&file_path).unwrap_or_else(|e| panic!("{path}: read: {e}"));
    let (sensor, plane) = read_back(&bytes).unwrap_or_else(|e| panic!("{path}: {e}"));
    Some((file_path, sensor, plane))
}

fn rewrap(path: &str, sensor: &Sensor, plane: &[u16], framing: Framing) -> Vec<u8> {
    let o = cfa_options_from_sensor(sensor, framing, MODEL);
    write_to_vec(plane, sensor.width, sensor.height, &o, BUDGET)
        .unwrap_or_else(|e| panic!("{path} {framing:?}: write: {e}"))
}

/// `demosaic_into`'s image, or its refusal's `Debug`.
fn demosaic(sensor: &Sensor, plane: &[u16]) -> Result<Vec<u16>, String> {
    let mut rgb = vec![0u16; plane.len() * 3];
    demosaic_into(sensor, plane, &mut rgb).map_err(|e| format!("{e:?}"))?;
    Ok(rgb)
}

// ─────────────────────────────────────────────────────────────────────────────
// AC8
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn ac8_held_colour_files_round_trip_at_every_framing() {
    for path in FILES {
        let Some((_, sensor, plane)) = source(path) else {
            continue; // SKIP announced by name
        };
        assert!(sensor.color_filter.is_some(), "{path}: a CFA source");
        assert!(sensor.color_matrix_1.is_some() && sensor.as_shot_neutral.is_some());
        for framing in cfa::FRAMINGS {
            let o = cfa_options_from_sensor(&sensor, framing, MODEL);
            let file = rewrap(path, &sensor, &plane, framing);
            let want = expected(&plane, sensor.width, sensor.height, &o);
            if let Err(bad) = check_round_trip(&file, &want) {
                panic!("{path} {framing:?}: {bad:#?}");
            }
            // The same facts against the source's own fields, not the options.
            let (back, back_plane) = read_back(&file).unwrap();
            let same = back.black_levels == sensor.black_levels
                && back.black_levels_exact == sensor.black_levels_exact
                && back.color_filter == sensor.color_filter
                && back.color_matrix_1 == sensor.color_matrix_1
                && back.as_shot_neutral == sensor.as_shot_neutral
                && back.opcode_list_1 == sensor.opcode_list_1
                && back.opcode_list_2 == sensor.opcode_list_2
                && back.opcode_list_3 == sensor.opcode_list_3;
            assert!(same, "{path} {framing:?}: a tag differs from the source's");
            if path == PIXEL_7_PRO {
                let r = |num| Rational { num, den: 256 };
                assert_eq!(
                    back.black_levels_exact,
                    [r(262_172), r(262_224), r(262_223), r(262_178)],
                    "{path} {framing:?}"
                );
            }
            if framing == Framing::FullSensor {
                let (got, want) = (demosaic(&back, &back_plane), demosaic(&sensor, &plane));
                // Not assert_eq!: two 60-megapixel images are no message.
                assert!(got == want, "{path}: demosaics unlike its source");
                let outcome = want.as_ref().map_or_else(String::as_str, |_| "equal");
                println!("{path}: demosaic {outcome}");
            }
            println!("RAN AC8 {path} {framing:?}");
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// AC9 — dng_validate at DEC-090 item 6's bar
// ─────────────────────────────────────────────────────────────────────────────

/// What a whole-area framing must give, and nothing else: its default crop is
/// the whole active area, and Adobe's demosaic wants two photosites around it.
fn padding_warnings() -> Vec<String> {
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
fn validate(bin: &Path, file: &[u8], label: &str) -> Vec<String> {
    let tmp = temp_file(file, label);
    let text = run_validate(bin, &[], &tmp);
    let _ = std::fs::remove_file(&tmp);
    complaint_lines(&text, label)
}

fn complaint_lines(text: &str, label: &str) -> Vec<String> {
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
fn meets_the_bar(complaints: &[String], whole_area: bool) -> Result<(), String> {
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

#[test]
fn ac9_dng_validate_accepts_cfa_outputs_at_the_bar() {
    let Some(bin) = dng_validate_for("ac9_dng_validate_accepts_cfa_outputs_at_the_bar") else {
        return;
    };
    // The three pins; C2 is also the red-proof's negative control.
    for pin in cfa::pins() {
        let got = validate(&bin, &cfa::write_pin(&pin), pin.name);
        meets_the_bar(&got, pin.whole_area).unwrap_or_else(|e| panic!("{}: {e}", pin.name));
        println!("AC9 {}: {} complaint(s), at the bar", pin.name, got.len());
    }

    // Red-proof, on patched copies of C2, which the loop just found clean.
    let c2 = cfa::write_pin(&cfa::pins()[1]);
    let tmp = temp_file(&cfa::without_tag(&c2, 50721), "C2-no-matrix");
    let (text, status) = run_validate_any(&bin, &[], &tmp);
    let _ = std::fs::remove_file(&tmp);
    assert!(!status.success(), "an invalid file exits nonzero: {text}");
    let no_matrix = complaint_lines(&text, "C2-no-matrix");
    assert!(
        no_matrix
            .iter()
            .any(|l| l.contains("Error") && l.contains("ColorMatrix1")),
        "{no_matrix:#?}"
    );
    assert!(meets_the_bar(&no_matrix, false).is_err() && meets_the_bar(&no_matrix, true).is_err());
    let whole = [[0u32, 0], [14, 10]].map(|v| v.map(u32::to_le_bytes).concat());
    let uncropped = cfa::with_value(&c2, 50719, &whole[0]);
    let uncropped = cfa::with_value(&uncropped, 50720, &whole[1]);
    let uncropped = validate(&bin, &uncropped, "C2-whole-crop");
    assert_eq!(meets_the_bar(&uncropped, true), Ok(()));
    assert!(meets_the_bar(&uncropped, false).is_err());
    // The whole-area bar is exact: one warning more than the four, or fewer,
    // fails it. C1 without AsShotNeutral draws a fifth.
    let c1 = cfa::write_pin(&cfa::pins()[0]);
    let fifth = validate(&bin, &cfa::without_tag(&c1, 50728), "C1-no-neutral");
    assert_eq!(fifth.len(), 5, "{fifth:#?}");
    assert!(fifth.iter().all(|l| l.contains("Warning")));
    assert!(fifth.iter().any(|l| l.contains("AsShotNeutral")));
    assert!(meets_the_bar(&fifth, true).is_err() && meets_the_bar(&[], true).is_err());

    for path in FILES {
        let Some((_, sensor, plane)) = source(path) else {
            continue;
        };
        for framing in cfa::FRAMINGS {
            let file = rewrap(path, &sensor, &plane, framing);
            let got = validate(&bin, &file, "ac9-held");
            meets_the_bar(&got, framing != Framing::StandardCrop)
                .unwrap_or_else(|e| panic!("{path} {framing:?}: {e}"));
            println!(
                "RAN AC9 {path} {framing:?}: {} complaint(s), at the bar",
                got.len()
            );
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// AC10 — exiftool and dnglab
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn ac10_exiftool_reads_the_cfa_tags() {
    if !tools::exiftool_available() {
        eprintln!("SKIP ac10_exiftool_reads_the_cfa_tags: exiftool is not on PATH");
        return;
    }
    let tmp = temp_file(&cfa::write_pin(&cfa::pins()[1]), "C2-exiftool");
    let args: Vec<String> = [
        "-n",
        "-s3",
        "-f",
        "-IFD0:CFARepeatPatternDim",
        "-IFD0:CFAPattern2",
        "-IFD0:CFAPlaneColor",
        "-IFD0:CFALayout",
        "-IFD0:ColorMatrix1",
        "-IFD0:AsShotNeutral",
        "-IFD0:BlackLevel",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let out = tools::run_tool("exiftool", &args, &tmp).expect("exiftool");
    let _ = std::fs::remove_file(&tmp);
    let text = String::from_utf8_lossy(&out.stdout);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 7, "{text:?}");
    let words = |line: &str| -> Vec<String> { line.split([' ', ',']).map(str::to_owned).collect() };
    assert_eq!(words(lines[0]), ["2", "2"], "CFARepeatPatternDim");
    assert_eq!(words(lines[1]), ["2", "1", "1", "0"], "CFAPattern2");
    assert_eq!(words(lines[2]), ["0", "1", "2"], "CFAPlaneColor");
    assert_eq!(lines[3], "1", "CFALayout");
    let decimals = |line: &str, want: &[Rational], name: &str| {
        let got: Vec<f64> = words(line).iter().map(|w| w.parse().unwrap()).collect();
        assert_eq!(got.len(), want.len(), "{name}: {line}");
        for (g, w) in got.iter().zip(want) {
            let w = f64::from(w.num) / f64::from(w.den);
            assert!((g - w).abs() < 1e-6, "{name}: {g} against {w}");
        }
    };
    decimals(lines[4], &cfa::COLOR_MATRIX_1, "ColorMatrix1");
    decimals(lines[5], &cfa::AS_SHOT_NEUTRAL, "AsShotNeutral");
    decimals(lines[6], &cfa::BLACK_EXACT, "BlackLevel");
}

#[test]
fn ac10_dnglab_raw_checksums_match() {
    if !tools::dnglab_available() {
        eprintln!("SKIP ac10_dnglab_raw_checksums_match: dnglab is not on PATH");
        return;
    }
    for path in FILES {
        let Some((file_path, sensor, plane)) = source(path) else {
            continue;
        };
        // dnglab reads the source itself: the reference never passes through
        // irradiance.
        let want = match dnglab_raw_checksum(&file_path) {
            Ok(want) => want,
            Err(_) => {
                eprintln!("SKIP ac10 {path}: dnglab cannot read the source");
                continue;
            }
        };
        let file = rewrap(path, &sensor, &plane, Framing::FullSensor);
        let tmp = temp_file(&file, "ac10-dnglab");
        let got = dnglab_raw_checksum(&tmp);
        let _ = std::fs::remove_file(&tmp);
        let got = got.unwrap_or_else(|e| panic!("{path}: {e}"));
        assert!(got == want, "{path}: dnglab's raw checksums differ");
        println!("RAN AC10 dnglab {path}: equal");
    }
}
