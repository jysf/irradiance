//! `SPEC-104` tier B and tool-gated — the DNG writer's raw-image tags
//! (`DEC-111`) on the ten held colour and four held mono DNGs
//! (`$IRRADIANCE_CORPUS_DIR`; each file skips loudly, by name, when absent)
//! and through two outside readers.
//!
//! - AC7: every file at every framing keeps every one of the nine tags it
//!   carries, number for number.
//! - AC8: Adobe `dng_validate` 1.7.1 (`$IRRADIANCE_DNG_VALIDATE`, local only)
//!   at `DEC-090` item 6's bar, on the same outputs and on E1 to E3.
//! - AC9: exiftool reads the tags back.
//!
//! The three `-PB` files are reached through the manifest and stay local
//! (`PATCH-008`): every check compares an output with its source at run time,
//! and their messages say only "equal" or "differs", never which tags they
//! carry. Every written file goes to the OS temp dir and is deleted.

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

use dng_write_oracle::{
    cfa_options_from_sensor, check_round_trip, expected, options_from_sensor, read_raw_tags,
    read_written_raw_tags, OwnedRawTags, RawTags,
};
use held_colour::{meets_the_bar, source, validate, FILES, PIXEL_7_PRO};
use irradiance::dng::write::{write_to_vec, Framing, WriteOptions};
use irradiance::ifd::{Container, Sensor};
use writer_tools::{dng_validate_for, temp_file};

const MODEL: &str = "irradiance SPEC-104 corpus";
const BUDGET: usize = 1 << 28;
const CANON_5D3: &str = "CANON-EOS-5D-MARK-III/5G4A9394.DNG";

/// The four held mono DNGs (`FILES` in `tests/dng_write_corpus.rs`).
const MONO_FILES: [&str; 4] = [
    "LEICA-Q2-MONO/L1021223.DNG",
    "PENTAX-K3III-MONO/K3III.DNG",
    "LEICA-M-MONOCHROM/L1000622.DNG",
    "LEICA-M-MONOCHROM-TYP246/M2462362.DNG",
];

/// What may be printed about `path`: nothing measured on a `-PB` file.
fn say(path: &str, text: &str) -> String {
    if path.contains("-PB/") {
        "differs".to_owned()
    } else {
        text.to_owned()
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// AC7 and AC8 on the held files
// ─────────────────────────────────────────────────────────────────────────────

/// The source's nine tags, each from its raw IFD, else from its IFD0.
fn source_tags(path: &str, bytes: &[u8]) -> RawTags {
    let container = Container::parse(bytes).expect("a held file parses");
    let ifds = [
        container.sensor_ifd().expect("a held file has a raw IFD"),
        container.ifd0().expect("a held file has an IFD0"),
    ];
    read_raw_tags(&container, &ifds).unwrap_or_else(|e| panic!("{path}: {}", say(path, &e)))
}

/// The writer's options for re-writing the source with everything it carries.
fn options<'a>(sensor: &'a Sensor, tags: &'a OwnedRawTags, framing: Framing) -> WriteOptions<'a> {
    let mut o = if sensor.color_filter.is_some() {
        cfa_options_from_sensor(sensor, framing, MODEL)
    } else {
        options_from_sensor(sensor, framing, MODEL)
    };
    tags.set(&mut o);
    o
}

/// AC7 and AC8 for one file, which carries exactly the tags `carried`; `None`
/// for a `-PB` file, whose set is not written down.
fn held_file_keeps_its_raw_tags(path: &str, carried: Option<&[u16]>) {
    assert_eq!(carried.is_none(), path.contains("-PB/"), "{path}");
    let Some((file_path, sensor, plane)) = source(path) else {
        return; // SKIP announced by name
    };
    let bytes = std::fs::read(&file_path).expect("a held file reads");
    let from_source = source_tags(path, &bytes);
    drop(bytes);
    if let Some(carried) = carried {
        assert_eq!(from_source.present(), carried, "{path}: the source's tags");
    }
    let owned = OwnedRawTags::new(from_source.clone());
    let validator = dng_validate_for(&format!("AC8 {path}"));
    let mono = sensor.color_filter.is_none();

    for framing in cfa::FRAMINGS {
        let name = format!("{path} {framing:?}");
        let o = options(&sensor, &owned, framing);
        let file = write_to_vec(&plane, sensor.width, sensor.height, &o, BUDGET)
            .unwrap_or_else(|e| panic!("{name}: write: {}", say(path, &e.to_string())));

        // Against the source's own numbers, not the options.
        let mut want = from_source.clone();
        if framing != Framing::StandardCrop {
            want.default_user_crop = None;
        }
        let got =
            read_written_raw_tags(&file).unwrap_or_else(|e| panic!("{name}: {}", say(path, &e)));
        let bad = got.differences(&want);
        assert!(
            bad.is_empty(),
            "{name}: {}",
            say(path, &format!("{bad:?} unlike the source's"))
        );
        if let Err(bad) =
            check_round_trip(&file, &expected(&plane, sensor.width, sensor.height, &o))
        {
            panic!("{name}: {}", say(path, &format!("{bad:#?}")));
        }
        println!("RAN AC7 {name}: equal");

        if let Some(bin) = &validator {
            let complaints = validate(bin, &file, "ac8-raw-tags");
            let padding = !mono && framing != Framing::StandardCrop;
            meets_the_bar(&complaints, padding)
                .unwrap_or_else(|e| panic!("{name}: {}", say(path, &e)));
            let text = if padding {
                "exactly the four padding warnings"
            } else {
                "clean"
            };
            println!("RAN AC8 {name}: {text}");
        }
    }
}

/// One test per held file, so that they run in parallel.
macro_rules! held_files {
    ($($name:ident: $path:expr, $carried:expr;)*) => {
        $(#[test]
        fn $name() {
            held_file_keeps_its_raw_tags($path, $carried);
        })*

        /// The list above is exactly the ten colour and four mono files.
        #[test]
        fn ac7_every_held_file_has_a_test() {
            let all: Vec<&str> = FILES.into_iter().chain(MONO_FILES).collect();
            assert_eq!([$($path),*], all[..]);
        }
    };
}

/// The seven tags the Canon and the Pixels carry (`SPEC-104`'s table).
const SEVEN: &[u16] = &[50718, 50733, 50738, 50739, 50780, 50781, 51041];

held_files! {
    ac7_ac8_canon_5d_mark_iii: CANON_5D3, Some(SEVEN);
    ac7_ac8_nikon_d300s: "NIKON-D300S/_DSC4615.DNG", Some(&[50718, 50780]);
    ac7_ac8_pixel_3a: "GOOGLE-PIXEL-3A/IMG_20190918_164153.dng",
        Some(&[50718, 50733, 50738, 50739, 50780, 50781, 51041, 51125]);
    ac7_ac8_pixel_4a: "GOOGLE-PIXEL-4A/PXL_20201121_100251397.dng", Some(SEVEN);
    ac7_ac8_pixel_7_pro: PIXEL_7_PRO, Some(SEVEN);
    ac7_ac8_leica_m10: "LEICA-M10/f5381888.dng", Some(&[50733, 50738, 51125]);
    ac7_ac8_leica_q2: "LEICA-Q2/L1000750.DNG", Some(&[50733, 50738, 50780, 50781, 51125]);
    ac7_ac8_leica_m11: "LEICA-M11-PB/leica_m11_01.dng", None;
    ac7_ac8_leica_q3: "LEICA-Q3-PB/leica_q3_01.dng", None;
    ac7_ac8_leica_sl3: "LEICA-SL3-PB/leica_sl3_01.dng", None;
    ac7_ac8_leica_q2_mono: "LEICA-Q2-MONO/L1021223.DNG", Some(&[50738, 50780, 50781, 51125]);
    ac7_ac8_pentax_k3_iii_mono: "PENTAX-K3III-MONO/K3III.DNG", Some(&[50718, 50738]);
    ac7_ac8_leica_m_monochrom: "LEICA-M-MONOCHROM/L1000622.DNG", Some(&[50738]);
    ac7_ac8_leica_m_typ_246: "LEICA-M-MONOCHROM-TYP246/M2462362.DNG",
        Some(&[50738, 50739, 50781]);
}

/// One changed byte in a written `NoiseProfile`, and one in a
/// `RawDataUniqueID`, are each reported, and nothing else is.
#[test]
fn ac7_red_proof_a_changed_byte_is_reported() {
    let Some((file_path, sensor, plane)) = source(CANON_5D3) else {
        return;
    };
    let from_source = source_tags(CANON_5D3, &std::fs::read(&file_path).unwrap());
    let owned = OwnedRawTags::new(from_source.clone());
    let o = options(&sensor, &owned, Framing::StandardCrop);
    let file = write_to_vec(&plane, sensor.width, sensor.height, &o, BUDGET).unwrap();
    let bad = |file: &[u8]| {
        read_written_raw_tags(file)
            .unwrap()
            .differences(&from_source)
    };
    assert!(bad(&file).is_empty(), "negative control");
    for (tag, name) in [(51041, "noise_profile"), (50781, "raw_data_unique_id")] {
        let payload = {
            let container = Container::parse(&file).unwrap();
            let entry = container.ifd0().unwrap().entry(tag).unwrap();
            container.payload(entry).unwrap().to_vec()
        };
        for at in 0..payload.len() {
            let mut changed = payload.clone();
            changed[at] ^= 1;
            assert_eq!(
                bad(&cfa::with_value(&file, tag, &changed)),
                [name],
                "byte {at} of tag {tag}"
            );
        }
        println!(
            "RAN AC7 red-proof, tag {tag}: each of {} bytes",
            payload.len()
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// AC8 — dng_validate on the pins
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn ac8_dng_validate_accepts_the_pins() {
    let Some(bin) = dng_validate_for("ac8_dng_validate_accepts_the_pins") else {
        return;
    };
    for pin in cfa::raw_tag_pins() {
        let got = validate(&bin, &cfa::write_pin(&pin), pin.name);
        meets_the_bar(&got, pin.whole_area).unwrap_or_else(|e| panic!("{}: {e}", pin.name));
        println!(
            "RAN AC8 {}: {} complaint(s), at the bar",
            pin.name,
            got.len()
        );
    }
    // Red-proof on E3, which the loop just found clean: a zero BestQualityScale
    // is written (DEC-111 item 4), and no bar allows its error.
    let [_, _, mut e3] = cfa::raw_tag_pins();
    e3.options.best_quality_scale = Some(cfa::r(0, 1));
    let tmp = temp_file(&cfa::write_pin(&e3), "E3-zero-scale");
    let (text, _) = writer_tools::run_validate_any(&bin, &[], &tmp);
    let _ = std::fs::remove_file(&tmp);
    let complaints = held_colour::complaint_lines(&text, "E3-zero-scale");
    assert!(
        complaints.iter().any(|l| l.contains("BestQualityScale")),
        "{complaints:#?}"
    );
    assert!(meets_the_bar(&complaints, false).is_err());
}

// ─────────────────────────────────────────────────────────────────────────────
// AC9 — exiftool
// ─────────────────────────────────────────────────────────────────────────────

/// Numbers within 1e-6 relative.
fn assert_numbers(name: &str, line: &str, want: &[f64]) {
    let got: Vec<f64> = line
        .split(' ')
        .map(|w| w.parse().unwrap_or_else(|e| panic!("{name}: {line}: {e}")))
        .collect();
    assert_eq!(got.len(), want.len(), "{name}: {line}");
    for (g, w) in got.iter().zip(want) {
        assert!((g - w).abs() <= 1e-6 * w.abs(), "{name}: {g} against {w}");
    }
}

#[test]
fn ac9_exiftool_reads_the_raw_tags() {
    if !tools::exiftool_available() {
        eprintln!("SKIP ac9_exiftool_reads_the_raw_tags: exiftool is not on PATH");
        return;
    }
    const NAMES: [&str; 8] = [
        "DefaultScale",
        "BayerGreenSplit",
        "AntiAliasStrength",
        "ShadowScale",
        "BestQualityScale",
        "NoiseProfile",
        "DefaultUserCrop",
        "RawDataUniqueID",
    ];
    // `-f` prints a dash for an absent tag.
    let args: Vec<String> = ["-n", "-s3", "-f"]
        .into_iter()
        .map(str::to_owned)
        .chain(NAMES.map(|n| format!("-IFD0:{n}")))
        .collect();
    // exiftool prints this tag's values only with `-b`, which in turn joins
    // several tags' lines, so it is asked for alone.
    let table_args = ["-b".to_owned(), "-IFD0:LinearizationTable".to_owned()];
    let [e1, _, e3] = cfa::raw_tag_pins();
    let absent: &[f64] = &[];
    // The table, then the first seven of NAMES.
    let cases: [(_, &[f64], [&[f64]; 7]); 2] = [
        (
            e1,
            absent,
            [
                &[1.5, 1.0],
                &[500.0],
                &[0.7],
                &[0.8],
                &[1.25],
                &[2.5e-4, 1.5e-7, 1.25e-4, 0.0, 3.75e-4, 2.5e-7],
                absent,
            ],
        ),
        (
            e3,
            &[0.0, 65535.0],
            [
                &[1.5, 1.0],
                absent,
                &[0.0],
                &[0.8],
                &[1.25],
                &[2.5e-4, 1.5e-7],
                &[0.0, 0.0, 1.0, 1.0],
            ],
        ),
    ];
    for (pin, table, numbers) in cases {
        let tmp = temp_file(&cfa::write_pin(&pin), "raw-tags-exiftool");
        let run = |args: &[String]| {
            let out = tools::run_tool("exiftool", args, &tmp).expect("exiftool");
            String::from_utf8_lossy(&out.stdout).into_owned()
        };
        let (text, table_text) = (run(&args), run(&table_args));
        let _ = std::fs::remove_file(&tmp);
        let name = format!("{} LinearizationTable", pin.name);
        if table.is_empty() {
            assert_eq!(table_text, "", "{name}");
        } else {
            assert_numbers(&name, table_text.trim(), table);
        }
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 8, "{}: {text:?}", pin.name);
        for ((line, name), want) in lines.iter().zip(NAMES).zip(numbers) {
            let name = format!("{} {name}", pin.name);
            if want.is_empty() {
                assert_eq!(*line, "-", "{name}");
            } else {
                assert_numbers(&name, line, want);
            }
        }
        assert_eq!(lines[7], "A0A1A2A3A4A5A6A7A8A9AAABACADAEAF");
        println!(
            "RAN AC9 exiftool {}: {text:?}, table {table_text:?}",
            pin.name
        );
    }
}
