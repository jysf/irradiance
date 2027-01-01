//! `SPEC-103` tier B and tool-gated — the DNG writer's full colour-tag set
//! (`DEC-109`) on the ten held colour DNGs (`$IRRADIANCE_CORPUS_DIR`; each
//! file skips loudly, by name, when absent) and through two outside readers.
//!
//! - AC7: every file at every framing keeps every colour tag it carries, and
//!   develops like its source, `DEC-109` item 6's one exception included.
//! - AC8: Adobe `dng_validate` 1.7.1 (`$IRRADIANCE_DNG_VALIDATE`, local only)
//!   at `DEC-090` item 6's bar.
//! - AC9: exiftool reads the ten tags back.
//!
//! The three `-PB` files are reached through the manifest and stay local
//! (`PATCH-008`): every check compares an output with its source at run time,
//! and their messages say only "equal" or "differs". Every written file goes
//! to the OS temp dir and is deleted.

#[path = "support/dng_write_cfa.rs"]
mod cfa;
#[path = "support/corpus.rs"]
mod corpus;
#[path = "support/dng_write_oracle.rs"]
mod dng_write_oracle;
#[path = "support/held_colour.rs"]
mod held_colour;
#[path = "support/tools.rs"]
mod tools;
#[path = "support/writer_tools.rs"]
mod writer_tools;

use dng_write_oracle::{cfa_options_from_sensor, check_round_trip, cut, expected, read_back};
use held_colour::{meets_the_bar, source, validate, FILES, PIXEL_7_PRO};
use irradiance::color::develop_color_into_threaded;
use irradiance::develop::output_dimensions;
use irradiance::dng::write::{write_to_vec, Framing};
use irradiance::ifd::{ActiveArea, DefaultCropOrigin, DefaultCropSize, Rational, Sensor};
use writer_tools::{dng_validate_for, temp_file};

const CANON_5D3: &str = "CANON-EOS-5D-MARK-III/5G4A9394.DNG";
const MODEL: &str = "irradiance SPEC-103 corpus";
const BUDGET: usize = 1 << 28;
/// The develop is byte-identical at any thread count.
const THREADS: usize = 4;

// ─────────────────────────────────────────────────────────────────────────────
// Comparing two develops
// ─────────────────────────────────────────────────────────────────────────────

struct Image {
    width: usize,
    height: usize,
    rgb: Vec<u16>,
}

/// `develop_color_into`'s image. Every held file develops, so a refusal fails.
fn develop(name: &str, sensor: &Sensor, plane: &[u16]) -> Image {
    let (w, h) = output_dimensions(sensor).unwrap_or_else(|e| panic!("{name}: {:?}", e.kind()));
    let (width, height) = (w as usize, h as usize);
    let mut rgb = vec![0u16; width * height * 3];
    develop_color_into_threaded(sensor, plane, &mut rgb, THREADS)
        .unwrap_or_else(|e| panic!("{name}: develop: {:?}", e.kind()));
    Image { width, height, rgb }
}

/// How many rows and columns at each edge `DEC-109` item 6 lets differ, and
/// only when the cut removed stored pixels at `FullActiveArea`.
const EDGE: usize = 3;

/// The pixels that differ: how many, and the largest distance of one from its
/// nearest edge (0 is the outermost row or column). `None` when equal.
fn difference(got: &Image, want: &Image) -> Option<(usize, usize)> {
    assert!(
        (got.width, got.height) == (want.width, want.height),
        "the two develops have different sizes"
    );
    if got.rgb == want.rgb {
        return None;
    }
    let pixels = got
        .rgb
        .as_chunks::<3>()
        .0
        .iter()
        .zip(want.rgb.as_chunks::<3>().0);
    let distances = pixels
        .enumerate()
        .filter(|(_, (a, b))| a != b)
        .map(|(i, _)| {
            let (x, y) = (i % got.width, i / got.width);
            x.min(y).min(got.width - 1 - x).min(got.height - 1 - y)
        });
    Some(distances.fold((0, 0), |(n, far), d| (n + 1, far.max(d))))
}

/// The develop comparison of AC7: whether `got`, a re-wrap at `framing`,
/// develops like `want`, its source. Only a `FullActiveArea` cut that removed
/// stored pixels (`cut_removed`) may differ, and only in the outermost
/// [`EDGE`] rows and columns. `Ok` and `Err` both describe the difference.
fn develops_alike(
    got: &Image,
    want: &Image,
    framing: Framing,
    cut_removed: bool,
) -> Result<String, String> {
    let Some((pixels, farthest)) = difference(got, want) else {
        return Ok("equal".to_owned());
    };
    let text = format!(
        "differs in {pixels} of {} pixels, at most {farthest} in from an edge",
        got.width * got.height
    );
    let allowed = if framing == Framing::FullActiveArea && cut_removed {
        EDGE
    } else {
        0
    };
    if farthest < allowed {
        Ok(text)
    } else {
        Err(text)
    }
}

/// What may be printed about `path`: nothing measured on a `-PB` file.
fn say(path: &str, text: &str) -> String {
    if !path.contains("-PB/") || text == "equal" {
        text.to_owned()
    } else {
        "differs".to_owned()
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// AC7
// ─────────────────────────────────────────────────────────────────────────────

fn rewrap(path: &str, sensor: &Sensor, plane: &[u16], framing: Framing) -> Vec<u8> {
    let o = cfa_options_from_sensor(sensor, framing, MODEL);
    write_to_vec(plane, sensor.width, sensor.height, &o, BUDGET)
        .unwrap_or_else(|e| panic!("{path} {framing:?}: write: {}", say(path, &e.to_string())))
}

fn active_or_whole(sensor: &Sensor) -> ActiveArea {
    sensor.active_area.unwrap_or(ActiveArea {
        top: 0,
        left: 0,
        bottom: sensor.height,
        right: sensor.width,
    })
}

/// `sensor` with the whole active area as its default crop.
fn with_whole_crop(sensor: &Sensor) -> Sensor {
    let a = active_or_whole(sensor);
    let mut s = sensor.clone();
    s.default_crop_origin = Some(DefaultCropOrigin { x: 0, y: 0 });
    s.default_crop_size = Some(DefaultCropSize {
        width: a.right - a.left,
        height: a.bottom - a.top,
    });
    s
}

/// `sensor` as if its stored plane were the active area alone.
fn without_margin(sensor: &Sensor) -> Sensor {
    let a = active_or_whole(sensor);
    let mut s = sensor.clone();
    (s.width, s.height) = (a.right - a.left, a.bottom - a.top);
    s.active_area = None;
    s.masked_areas = Vec::new();
    s
}

/// The names of the colour fields `back` does not hold as `source` does.
fn colour_fields_that_differ(back: &Sensor, source: &Sensor) -> Vec<&'static str> {
    let mut bad = Vec::new();
    macro_rules! same {
        ($($field:ident),* $(,)?) => {
            $(if back.$field != source.$field {
                bad.push(stringify!($field));
            })*
        };
    }
    same!(
        color_filter,
        color_matrix_1,
        color_matrix_2,
        camera_calibration_1,
        camera_calibration_2,
        analog_balance,
        as_shot_neutral,
        calibration_illuminant_1,
        calibration_illuminant_2,
        camera_calibration_signature,
        profile_calibration_signature,
        forward_matrix_1,
        forward_matrix_2,
    );
    bad
}

fn held_file_develops_like_its_source(path: &str) {
    let Some((_, sensor, plane)) = source(path) else {
        return; // SKIP announced by name
    };
    let active = active_or_whole(&sensor);
    let cut_removed =
        (active.bottom - active.top, active.right - active.left) != (sensor.height, sensor.width);
    let whole_source = develop(path, &with_whole_crop(&sensor), &plane);

    for framing in cfa::FRAMINGS {
        let name = format!("{path} {framing:?}");
        let o = cfa_options_from_sensor(&sensor, framing, MODEL);
        let file = rewrap(path, &sensor, &plane, framing);
        let want = expected(&plane, sensor.width, sensor.height, &o);
        if let Err(bad) = check_round_trip(&file, &want) {
            panic!("{name}: {}", say(path, &format!("{bad:#?}")));
        }
        let (back, back_plane) = read_back(&file).unwrap();
        // Against the source's own fields, not the options.
        let bad = colour_fields_that_differ(&back, &sensor);
        assert!(bad.is_empty(), "{name}: {bad:?} unlike the source's");

        let got = develop(&name, &back, &back_plane);
        let verdict = match framing {
            Framing::StandardCrop => {
                develops_alike(&got, &develop(&name, &sensor, &plane), framing, cut_removed)
            }
            _ => develops_alike(&got, &whole_source, framing, cut_removed),
        };
        let text = verdict.unwrap_or_else(|e| panic!("{name}: {}", say(path, &e)));
        if framing == Framing::FullActiveArea {
            // The reference with the same margin missing: no exception here.
            let cut_sensor = without_margin(&with_whole_crop(&sensor));
            let cut_plane = cut(&plane, sensor.width, active);
            let cut_source = develop(&name, &cut_sensor, &cut_plane);
            assert!(
                got.rgb == cut_source.rgb,
                "{name}: develops unlike its source with the plane cut"
            );
        }
        println!("RAN AC7 {name}: {}", say(path, &text));
    }
}

/// One test per held file, so that they run in parallel.
macro_rules! held_files {
    ($($name:ident: $path:expr,)*) => {
        $(#[test]
        fn $name() {
            held_file_develops_like_its_source($path);
        })*

        /// The list above is exactly the ten held files.
        #[test]
        fn ac7_every_held_file_has_a_test() {
            assert_eq!([$($path),*], FILES);
        }
    };
}

held_files! {
    ac7_canon_5d_mark_iii: CANON_5D3,
    ac7_nikon_d300s: "NIKON-D300S/_DSC4615.DNG",
    ac7_pixel_3a: "GOOGLE-PIXEL-3A/IMG_20190918_164153.dng",
    ac7_pixel_4a: "GOOGLE-PIXEL-4A/PXL_20201121_100251397.dng",
    ac7_pixel_7_pro: PIXEL_7_PRO,
    ac7_leica_m10: "LEICA-M10/f5381888.dng",
    ac7_leica_q2: "LEICA-Q2/L1000750.DNG",
    ac7_leica_m11: "LEICA-M11-PB/leica_m11_01.dng",
    ac7_leica_q3: "LEICA-Q3-PB/leica_q3_01.dng",
    ac7_leica_sl3: "LEICA-SL3-PB/leica_sl3_01.dng",
}

/// The written file without `ColorMatrix2` does not develop like its source,
/// which the same file with it does.
#[test]
fn ac7_red_proof_without_color_matrix_2() {
    let Some((_, sensor, plane)) = source(CANON_5D3) else {
        return;
    };
    let framing = Framing::StandardCrop;
    let want = develop(CANON_5D3, &sensor, &plane);
    let file = rewrap(CANON_5D3, &sensor, &plane, framing);
    let outcome = |file: &[u8]| {
        let (back, back_plane) = read_back(file).unwrap();
        develops_alike(
            &develop(CANON_5D3, &back, &back_plane),
            &want,
            framing,
            true,
        )
    };
    assert_eq!(outcome(&file), Ok("equal".to_owned()), "negative control");
    let bad = outcome(&cfa::without_tag(&file, 50722));
    println!("RAN AC7 red-proof, no ColorMatrix2: {bad:?}");
    assert!(bad.is_err());
}

/// The comparison itself: one sample off by 1, at each edge in turn. Exactly 3
/// in from an edge fails everywhere; 2 in passes only where `DEC-109` item 6
/// allows it.
#[test]
fn ac7_edge_comparison_red_proof() {
    let image = || Image {
        width: 20,
        height: 14,
        rgb: (0..20 * 14 * 3).map(|i| i * 7).collect(),
    };
    let want = image();
    for framing in cfa::FRAMINGS {
        for cut_removed in [false, true] {
            let outcome = |x: usize, y: usize, channel: usize| {
                let mut got = image();
                got.rgb[(y * got.width + x) * 3 + channel] += 1;
                develops_alike(&got, &want, framing, cut_removed).is_ok()
            };
            let allowed = framing == Framing::FullActiveArea && cut_removed;
            for channel in 0..3 {
                for d in 0..=EDGE {
                    for (x, y) in [(d, 7), (19 - d, 7), (10, d), (10, 13 - d)] {
                        assert_eq!(
                            outcome(x, y, channel),
                            allowed && d < 3,
                            "{framing:?} cut {cut_removed}: ({x}, {y}), {d} in"
                        );
                    }
                }
                assert!(!outcome(10, 7, channel), "{framing:?}: the centre");
            }
            let same = develops_alike(&image(), &want, framing, cut_removed);
            assert_eq!(same, Ok("equal".to_owned()));
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// AC8 — dng_validate at DEC-090 item 6's bar
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn ac8_dng_validate_accepts_colour_outputs_at_the_bar() {
    let Some(bin) = dng_validate_for("ac8_dng_validate_accepts_colour_outputs_at_the_bar") else {
        return;
    };
    for pin in cfa::colour_pins() {
        let got = validate(&bin, &cfa::write_pin(&pin), pin.name);
        meets_the_bar(&got, pin.whole_area).unwrap_or_else(|e| panic!("{}: {e}", pin.name));
        println!("AC8 {}: {} complaint(s), at the bar", pin.name, got.len());
    }
    // Red-proof on D2, which the loop just found clean: without one illuminant
    // its ColorMatrix2 draws the pair warning, and no bar allows that.
    let d2 = cfa::write_pin(&cfa::colour_pins()[1]);
    let alone = validate(&bin, &cfa::without_tag(&d2, 50779), "D2-one-illuminant");
    assert!(
        alone.iter().any(|l| l.contains("CalibrationIlluminant")),
        "{alone:#?}"
    );
    assert!(meets_the_bar(&alone, false).is_err() && meets_the_bar(&alone, true).is_err());

    for path in FILES {
        let Some((_, sensor, plane)) = source(path) else {
            continue;
        };
        for framing in cfa::FRAMINGS {
            let file = rewrap(path, &sensor, &plane, framing);
            let got = validate(&bin, &file, "ac8-held");
            meets_the_bar(&got, framing != Framing::StandardCrop)
                .unwrap_or_else(|e| panic!("{path} {framing:?}: {}", say(path, &e)));
            println!("RAN AC8 {path} {framing:?}: at the bar");
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// AC9 — exiftool
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn ac9_exiftool_reads_the_colour_tags() {
    if !tools::exiftool_available() {
        eprintln!("SKIP ac9_exiftool_reads_the_colour_tags: exiftool is not on PATH");
        return;
    }
    let tmp = temp_file(&cfa::write_pin(&cfa::colour_pins()[0]), "D1-exiftool");
    let args: Vec<String> = [
        "-n",
        "-s3",
        "-f",
        "-IFD0:ColorMatrix2",
        "-IFD0:CameraCalibration1",
        "-IFD0:CameraCalibration2",
        "-IFD0:AnalogBalance",
        "-IFD0:ForwardMatrix1",
        "-IFD0:ForwardMatrix2",
        "-IFD0:CalibrationIlluminant1",
        "-IFD0:CalibrationIlluminant2",
        "-IFD0:CameraCalibrationSig",
        "-IFD0:ProfileCalibrationSig",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let out = tools::run_tool("exiftool", &args, &tmp).expect("exiftool");
    let _ = std::fs::remove_file(&tmp);
    let text = String::from_utf8_lossy(&out.stdout);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 10, "{text:?}");
    let lists: [(&str, &[Rational]); 6] = [
        ("ColorMatrix2", &cfa::COLOR_MATRIX_2),
        ("CameraCalibration1", &cfa::CAMERA_CALIBRATION_1),
        ("CameraCalibration2", &cfa::CAMERA_CALIBRATION_2),
        ("AnalogBalance", &cfa::ANALOG_BALANCE),
        ("ForwardMatrix1", &cfa::FORWARD_MATRIX_1),
        ("ForwardMatrix2", &cfa::FORWARD_MATRIX_2),
    ];
    for (line, (name, want)) in lines.iter().zip(lists) {
        let got: Vec<f64> = line
            .split(' ')
            .map(|w| w.parse().unwrap_or_else(|e| panic!("{name}: {line}: {e}")))
            .collect();
        assert_eq!(got.len(), want.len(), "{name}: {line}");
        for (g, w) in got.iter().zip(want) {
            let w = f64::from(w.num) / f64::from(w.den);
            assert!((g - w).abs() < 1e-6, "{name}: {g} against {w}");
        }
    }
    assert_eq!(lines[6..], ["17", "21", "com.example", "com.example"]);
    println!("RAN AC9 exiftool: ten tags");
}
