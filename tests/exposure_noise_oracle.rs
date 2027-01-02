//! `SPEC-132` — the exiftool oracle for `Sensor::baseline_exposure` and
//! `Sensor::noise_profile` (`DEC-110`), and its red-proof.
//!
//! - `BaselineExposure` is compared as the **rational exiftool prints in
//!   `-v2`**, numerator and denominator as written. exiftool's `-n` decimal is
//!   rounded (the K-3 III's `-0.5062408447` for `-33177/65536`), so a decimal
//!   comparison would be the wrong oracle.
//! - `NoiseProfile` is compared count first, then value by value: each `f64`
//!   formatted `{:.14e}` against exiftool's `-n` token parsed to `f64` and
//!   formatted the same way (exiftool prints 15 significant digits). The
//!   exiftool group compared is the one the reader used: the sensor IFD's
//!   (`SubIFD`) when it has the tag, else `IFD0`'s.
//!
//! Tiers, as in `tests/colour_metadata_oracle.rs`:
//! - **Tier A** needs no tool and no corpus: it replays the committed sample of
//!   exiftool's real output (`tests/oracle-fixtures/exiftool-exposure-noise.txt`,
//!   one line per manifest DNG: path, `num/den` or `-`, the `IFD0` profile
//!   tokens or `-`, the `SubIFD` profile tokens or `-`) through the SAME parse
//!   and comparator a live run uses, against `Sensor`s built by hand from
//!   SPEC-132's probed table, and shows six mutations each go red.
//! - **Tier B** shells out to exiftool over the 13 manifest DNGs and skips
//!   loudly, naming the tool or the file, when either is absent.

#[path = "support/corpus.rs"]
mod corpus;
#[path = "support/tools.rs"]
mod tools;

use std::path::{Path, PathBuf};

use corpus::{CorpusRoot, Manifest};
use irradiance::ifd::{Container, NoiseFunction, NoiseProfile, Rational, Sensor};
use tools::ToolError;

/// The 13 DNGs of `tests/corpus/manifest.toml` (the PEF is not a DNG), in
/// manifest order, which is also the committed fixture's order.
const DNGS: [&str; 13] = [
    "LEICA-Q2-MONO/L1021223.DNG",
    "LEICA-Q2-MONO/L1026016.DNG",
    "LEICA-Q2-MONO/L1026192.DNG",
    "LEICA-M-MONOCHROM/L1000622.DNG",
    "LEICA-M-MONOCHROM-TYP246/M2462362.DNG",
    "PENTAX-K3III-MONO/K3III.DNG",
    "CANON-EOS-5D-MARK-III/5G4A9394.DNG",
    "NIKON-D300S/_DSC4615.DNG",
    "GOOGLE-PIXEL-4A/PXL_20201121_100251397.dng",
    "GOOGLE-PIXEL-3A/IMG_20190918_164153.dng",
    "GOOGLE-PIXEL-7-PRO/PXL_20221204_063131635.dng",
    "LEICA-M10/f5381888.dng",
    "LEICA-Q2/L1000750.DNG",
];

const PIXEL_3A: &str = "GOOGLE-PIXEL-3A/IMG_20190918_164153.dng";

const FIXTURE: &str = include_str!("oracle-fixtures/exiftool-exposure-noise.txt");

// ─────────────────────────────────────────────────────────────────────────────
// The tool reading
// ─────────────────────────────────────────────────────────────────────────────

/// What exiftool says about one file. `None` is exiftool's absent tag.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Reading {
    /// `IFD0` `BaselineExposure` as the `(num, den)` of `-v2`.
    exposure: Option<(i64, i64)>,
    /// `IFD0:NoiseProfile`'s `-n` tokens.
    ifd0_noise: Option<Vec<String>>,
    /// `SubIFD:NoiseProfile`'s `-n` tokens.
    sensor_noise: Option<Vec<String>>,
}

impl Reading {
    /// The profile the reader takes: the sensor IFD's, else `IFD0`'s.
    fn noise(&self) -> Option<&Vec<String>> {
        self.sensor_noise.as_ref().or(self.ifd0_noise.as_ref())
    }
}

fn parse_error(message: String) -> ToolError {
    ToolError::Parse {
        tool: "exiftool",
        message,
    }
}

/// `num/den` with optional signs, as `-v2` prints inside its parentheses.
fn parse_rational(text: &str) -> Result<(i64, i64), ToolError> {
    let (num, den) = text
        .split_once('/')
        .ok_or_else(|| parse_error(format!("{text:?} is not num/den")))?;
    let num = num
        .parse::<i64>()
        .map_err(|e| parse_error(format!("numerator {num:?}: {e}")))?;
    let den = den
        .parse::<i64>()
        .map_err(|e| parse_error(format!("denominator {den:?}: {e}")))?;
    Ok((num, den))
}

/// A profile column: `-`, or space-separated tokens.
fn parse_tokens(column: &str) -> Option<Vec<String>> {
    match column.trim() {
        "-" | "" => None,
        text => Some(text.split_whitespace().map(str::to_string).collect()),
    }
}

/// One fixture line: the manifest path and the reading.
fn parse_line(line: &str) -> Result<(String, Reading), ToolError> {
    let cols: Vec<&str> = line.split('\t').collect();
    let [path, exposure, ifd0, sensor] = cols[..] else {
        return Err(parse_error(format!(
            "expected 4 tab-separated columns, got {}: {line:?}",
            cols.len()
        )));
    };
    let exposure = match exposure.trim() {
        "-" => None,
        text => Some(parse_rational(text)?),
    };
    Ok((
        path.to_string(),
        Reading {
            exposure,
            ifd0_noise: parse_tokens(ifd0),
            sensor_noise: parse_tokens(sensor),
        },
    ))
}

/// The committed fixture, path by path.
fn fixture() -> Vec<(String, Reading)> {
    FIXTURE
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| parse_line(l).unwrap_or_else(|e| panic!("committed fixture: {e}")))
        .collect()
}

/// The `IFD0` `BaselineExposure` rational from `exiftool -v2` output: the one
/// line `  | NN) BaselineExposure = <decimal> (<num>/<den>)`. A nested IFD's
/// line has two or more `|`, so it does not match. `None` when absent.
fn exposure_from_v2(stdout: &str) -> Result<Option<(i64, i64)>, ToolError> {
    let mut found = None;
    for line in stdout.lines() {
        let Some(rest) = line.strip_prefix("  | ") else {
            continue;
        };
        let Some((index, rest)) = rest.split_once(") ") else {
            continue;
        };
        if index.is_empty() || !index.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let Some(value) = rest.strip_prefix("BaselineExposure = ") else {
            continue;
        };
        let inner = value
            .rsplit_once('(')
            .and_then(|(_, r)| r.strip_suffix(')'))
            .ok_or_else(|| parse_error(format!("no (num/den) in {line:?}")))?;
        if found.is_some() {
            return Err(parse_error("two IFD0 BaselineExposure lines".to_string()));
        }
        found = Some(parse_rational(inner)?);
    }
    Ok(found)
}

/// Shell out: `exiftool -v2` for the rational, `exiftool -T -n` for both
/// profile groups. The same columns the committed fixture holds.
fn live_reading(path: &Path) -> Result<Reading, ToolError> {
    let verbose = tools::run_tool("exiftool", &["-v2".to_string()], path)?;
    let exposure = exposure_from_v2(&String::from_utf8_lossy(&verbose.stdout))?;
    let args: Vec<String> = ["-T", "-n", "-IFD0:NoiseProfile", "-SubIFD:NoiseProfile"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let profile = tools::run_tool("exiftool", &args, path)?;
    let text = String::from_utf8_lossy(&profile.stdout);
    let line = text.lines().next().unwrap_or("");
    let cols: Vec<&str> = line.split('\t').collect();
    let [ifd0, sensor] = cols[..] else {
        return Err(parse_error(format!(
            "expected 2 profile columns, got {}: {line:?}",
            cols.len()
        )));
    };
    Ok(Reading {
        exposure,
        ifd0_noise: parse_tokens(ifd0),
        sensor_noise: parse_tokens(sensor),
    })
}

// ─────────────────────────────────────────────────────────────────────────────
// The exact comparator
// ─────────────────────────────────────────────────────────────────────────────

/// One disagreement, naming the file and the field.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Mismatch {
    file: String,
    field: &'static str,
    ours: String,
    theirs: String,
}

impl std::fmt::Display for Mismatch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}: {}: ours={}, theirs={}",
            self.file, self.field, self.ours, self.theirs
        )
    }
}

/// A value as the comparison formats it: 15 significant digits.
fn digits(value: f64) -> String {
    format!("{value:.14e}")
}

fn diff(file: &str, sensor: &Sensor, reading: &Reading) -> Vec<Mismatch> {
    let mut out = Vec::new();
    let mut push = |field: &'static str, ours: String, theirs: String| {
        out.push(Mismatch {
            file: file.to_string(),
            field,
            ours,
            theirs,
        });
    };

    // The rational, integers as written: 25/100 is not 1/4.
    let ours = sensor
        .baseline_exposure
        .map(|r| (i64::from(r.num), i64::from(r.den)));
    if ours != reading.exposure {
        push(
            "baseline_exposure",
            format!("{ours:?}"),
            format!("{:?}", reading.exposure),
        );
    }

    let ours: Option<Vec<f64>> = sensor.noise_profile.as_ref().map(|p| {
        p.functions
            .iter()
            .flat_map(|f| [f.scale, f.offset])
            .collect()
    });
    match (ours, reading.noise()) {
        (None, None) => {}
        (Some(ours), Some(theirs)) => {
            if ours.len() != theirs.len() {
                push(
                    "noise_profile count",
                    ours.len().to_string(),
                    theirs.len().to_string(),
                );
            } else {
                for (i, (value, token)) in ours.iter().zip(theirs).enumerate() {
                    let theirs = match token.parse::<f64>() {
                        Ok(v) => digits(v),
                        Err(_) => format!("unparseable {token:?}"),
                    };
                    if digits(*value) != theirs {
                        push(
                            "noise_profile value",
                            format!("[{i}] {}", digits(*value)),
                            format!("[{i}] {theirs}"),
                        );
                    }
                }
            }
        }
        (ours, theirs) => push(
            "noise_profile presence",
            format!("{}", ours.is_some()),
            format!("{}", theirs.is_some()),
        ),
    }
    out
}

fn report(mismatches: &[Mismatch]) -> String {
    mismatches
        .iter()
        .map(|m| format!("  {m}"))
        .collect::<Vec<_>>()
        .join("\n")
}

// ─────────────────────────────────────────────────────────────────────────────
// Tier A — the committed sample and the red-proof (AC12)
// ─────────────────────────────────────────────────────────────────────────────

fn nf(scale: f64, offset: f64) -> NoiseFunction {
    NoiseFunction { scale, offset }
}

/// The `Sensor` fields SPEC-132's probed table gives for `file`, built by
/// hand, so the control is an independent reading of the committed line.
fn probed_sensor(file: &str) -> Sensor {
    let mut s = Sensor::test_fixture();
    let exposure = |num, den| Some(Rational { num, den });
    s.baseline_exposure = match file {
        "PENTAX-K3III-MONO/K3III.DNG" => exposure(-33177, 65536),
        "LEICA-M-MONOCHROM/L1000622.DNG" => exposure(0, 1000),
        "LEICA-M-MONOCHROM-TYP246/M2462362.DNG" => exposure(0, 1),
        "CANON-EOS-5D-MARK-III/5G4A9394.DNG" => exposure(25, 100),
        "NIKON-D300S/_DSC4615.DNG" => None,
        "GOOGLE-PIXEL-4A/PXL_20201121_100251397.dng" => exposure(90, 100),
        "GOOGLE-PIXEL-3A/IMG_20190918_164153.dng" => exposure(34, 100),
        "GOOGLE-PIXEL-7-PRO/PXL_20221204_063131635.dng" => exposure(58, 100),
        "LEICA-M10/f5381888.dng" => exposure(-78, 100),
        _ => exposure(0, 100),
    };
    let functions = match file {
        "CANON-EOS-5D-MARK-III/5G4A9394.DNG" => {
            vec![nf(2.81300068665599e-05, 2.74918515664704e-07)]
        }
        "GOOGLE-PIXEL-3A/IMG_20190918_164153.dng" => vec![
            nf(4.77774046885315e-05, 1.07678658878285e-07),
            nf(4.54248693131376e-05, 2.29002992568894e-07),
            nf(4.77774046885315e-05, 1.07678658878285e-07),
        ],
        "GOOGLE-PIXEL-4A/PXL_20201121_100251397.dng" => vec![
            nf(6.57497075735591e-05, 1.48181896975075e-07),
            nf(3.10137511405628e-05, 1.56352157887341e-07),
            nf(6.57497075735591e-05, 1.48181896975075e-07),
        ],
        "GOOGLE-PIXEL-7-PRO/PXL_20221204_063131635.dng" => vec![
            nf(0.000172284315340221, 4.84670295008982e-07),
            nf(9.16690405574627e-05, 2.48301915917182e-07),
            nf(0.000155754649313167, 4.26198596414906e-07),
        ],
        _ => Vec::new(),
    };
    s.noise_profile = (!functions.is_empty()).then(|| NoiseProfile::test_fixture(functions));
    s
}

fn fixture_reading(file: &str) -> Reading {
    fixture()
        .into_iter()
        .find(|(path, _)| path == file)
        .unwrap_or_else(|| panic!("{file} is not in the committed fixture"))
        .1
}

#[test]
fn exposure_noise_fixture_control_matches() {
    let lines = fixture();
    let paths: Vec<&str> = lines.iter().map(|(p, _)| p.as_str()).collect();
    assert_eq!(
        paths, DNGS,
        "the fixture holds one line per manifest DNG, in order"
    );
    for (file, reading) in &lines {
        let mismatches = diff(file, &probed_sensor(file), reading);
        assert!(
            mismatches.is_empty(),
            "control went red:\n{}",
            report(&mismatches)
        );
    }
}

/// `f` applied to a clone of `s`.
fn mutated(s: &Sensor, f: impl FnOnce(&mut Sensor)) -> Sensor {
    let mut s = s.clone();
    f(&mut s);
    s
}

#[test]
fn exposure_noise_comparator_goes_red() {
    let k3 = "PENTAX-K3III-MONO/K3III.DNG";
    let canon = "CANON-EOS-5D-MARK-III/5G4A9394.DNG";
    let nikon = "NIKON-D300S/_DSC4615.DNG";
    let p7 = "GOOGLE-PIXEL-7-PRO/PXL_20221204_063131635.dng";

    let changed_digit = {
        let mut r = fixture_reading(canon);
        let tokens = r
            .sensor_noise
            .as_mut()
            .expect("the Canon has a SubIFD profile");
        assert_eq!(tokens[0], "2.81300068665599e-05");
        tokens[0] = "2.81300068665598e-05".to_string();
        r
    };

    let cases: Vec<(&str, &str, &str, Sensor, Reading)> = vec![
        (
            "a denominator off by one",
            k3,
            "baseline_exposure",
            mutated(&probed_sensor(k3), |s| {
                s.baseline_exposure = Some(Rational {
                    num: -33177,
                    den: 65537,
                })
            }),
            fixture_reading(k3),
        ),
        (
            "a reduced rational, 25/100 as 1/4",
            canon,
            "baseline_exposure",
            mutated(&probed_sensor(canon), |s| {
                s.baseline_exposure = Some(Rational { num: 1, den: 4 })
            }),
            fixture_reading(canon),
        ),
        (
            "one noise value's 15th digit changed",
            canon,
            "noise_profile value",
            probed_sensor(canon),
            changed_digit,
        ),
        (
            "scale and offset swapped",
            p7,
            "noise_profile value",
            mutated(&probed_sensor(p7), |s| {
                let functions = s
                    .noise_profile
                    .as_ref()
                    .map(|p| p.functions.iter().map(|f| nf(f.offset, f.scale)).collect())
                    .unwrap_or_default();
                s.noise_profile = Some(NoiseProfile::test_fixture(functions));
            }),
            fixture_reading(p7),
        ),
        (
            "a present exposure made absent",
            canon,
            "baseline_exposure",
            mutated(&probed_sensor(canon), |s| s.baseline_exposure = None),
            fixture_reading(canon),
        ),
        (
            "an absent exposure made present",
            nikon,
            "baseline_exposure",
            mutated(&probed_sensor(nikon), |s| {
                s.baseline_exposure = Some(Rational { num: 0, den: 1 })
            }),
            fixture_reading(nikon),
        ),
        (
            "a present profile made absent",
            p7,
            "noise_profile presence",
            mutated(&probed_sensor(p7), |s| s.noise_profile = None),
            fixture_reading(p7),
        ),
        (
            "an absent profile made present",
            k3,
            "noise_profile presence",
            mutated(&probed_sensor(k3), |s| {
                s.noise_profile = Some(NoiseProfile::test_fixture(vec![nf(1.0e-5, 1.0e-7)]))
            }),
            fixture_reading(k3),
        ),
    ];
    for (mutation, file, field, sensor, reading) in cases {
        let mismatches = diff(file, &sensor, &reading);
        assert!(
            mismatches
                .iter()
                .any(|m| m.file == file && m.field == field),
            "{mutation}: expected a mismatch naming {file} and {field}, got:\n{}",
            report(&mismatches)
        );
    }
}

#[test]
fn v2_parse_takes_the_ifd0_line_only() {
    let stdout = "  + [IFD0 directory with 3 entries]\n\
                  \x20 | 27) BaselineExposure = -0.5062408447 (-33177/65536)\n\
                  \x20 | | 12) BaselineExposure = 1 (1/1)\n";
    assert_eq!(
        exposure_from_v2(stdout).expect("parses"),
        Some((-33177, 65536))
    );
    assert_eq!(exposure_from_v2("  | 3) Make = X\n").expect("parses"), None);
}

// ─────────────────────────────────────────────────────────────────────────────
// Tier B — the live tool over the manifest DNGs (AC11)
// ─────────────────────────────────────────────────────────────────────────────

/// Read one manifest file's sensor, or `None` (skip already announced by
/// `CorpusFile::require`) when it is absent.
fn sensor_at(root: &CorpusRoot, manifest_path: &str) -> Option<(PathBuf, Sensor)> {
    let manifest = Manifest::load().expect("tests/corpus/manifest.toml must parse");
    let entry = manifest
        .get(manifest_path)
        .unwrap_or_else(|| panic!("{manifest_path} must be in the manifest"));
    let path = entry.require(root)?;
    let data = std::fs::read(&path).expect("read corpus file");
    let sensor = Container::parse(&data)
        .unwrap_or_else(|e| panic!("{manifest_path}: container did not parse: {e}"))
        .sensor()
        .unwrap_or_else(|e| panic!("{manifest_path}: no sensor plane: {e}"));
    Some((path, sensor))
}

#[test]
fn exposure_and_noise_match_exiftool_on_every_manifest_dng() {
    if !tools::exiftool_available() {
        eprintln!(
            "SKIP exposure_and_noise_match_exiftool_on_every_manifest_dng — exiftool not on PATH"
        );
        return;
    }
    let root = CorpusRoot::resolve();
    let mut checked = 0;
    for file in DNGS {
        let Some((path, sensor)) = sensor_at(&root, file) else {
            continue;
        };
        let reading =
            live_reading(&path).unwrap_or_else(|e| panic!("{file}: exiftool failed: {e}"));
        let mismatches = diff(file, &sensor, &reading);
        assert!(
            mismatches.is_empty(),
            "{file}: disagrees with exiftool:\n{}",
            report(&mismatches)
        );
        checked += 1;
    }
    eprintln!(
        "exposure_and_noise_match_exiftool_on_every_manifest_dng: {checked}/{} DNGs present",
        DNGS.len()
    );
}

#[test]
fn pixel_3a_noise_profile_comes_from_ifd0() {
    if !tools::exiftool_available() {
        eprintln!("SKIP pixel_3a_noise_profile_comes_from_ifd0 — exiftool not on PATH");
        return;
    }
    let root = CorpusRoot::resolve();
    let Some((path, sensor)) = sensor_at(&root, PIXEL_3A) else {
        return;
    };
    let reading =
        live_reading(&path).unwrap_or_else(|e| panic!("{PIXEL_3A}: exiftool failed: {e}"));
    assert_eq!(
        reading.sensor_noise, None,
        "exiftool: no SubIFD NoiseProfile"
    );
    assert!(
        reading.ifd0_noise.is_some(),
        "exiftool: an IFD0 NoiseProfile"
    );
    assert!(sensor.noise_profile.is_some(), "the field comes from IFD0");
    let mismatches = diff(PIXEL_3A, &sensor, &reading);
    assert!(mismatches.is_empty(), "{}", report(&mismatches));
    assert!(
        sensor.malformed_tags.is_empty(),
        "{:?}",
        sensor.malformed_tags
    );
}
