//! `SPEC-103` tier A — the DNG writer's ten remaining colour tags (`DEC-109`)
//! against synthetic, own-work planes (`DEC-003`).
//!
//! - AC2: IFD0 is `SPEC-102`'s table plus `DEC-109` item 1's rows, and each
//!   option adds only its own tag.
//! - AC3: the three pre-registered files, from an independent builder.
//! - AC4: the round trip of the full set over every phase and framing.
//! - AC5: every refusal, its kind and its rank; and what is not refused.
//! - AC6: the written file develops like a `Sensor` built by hand, with every
//!   single mistake shown to change the develop.
//! - AC10: determinism.
//!
//! Nothing is written to the repo.

#[path = "support/dng_write_cfa.rs"]
mod cfa;
#[path = "support/dng_write_oracle.rs"]
mod dng_write_oracle;
#[path = "support/md5.rs"]
mod md5;

use cfa::{
    cfa_options, colour_pins, crop, margin_area, plane, r, set_full_colour, ANALOG_BALANCE,
    AS_SHOT_NEUTRAL, BGGR, BLACK_LONG, BUDGET, CAMERA_CALIBRATION_1, CAMERA_CALIBRATION_2,
    COLOR_MATRIX_1, COLOR_MATRIX_2, FORWARD_MATRIX_1, FORWARD_MATRIX_2, FRAMINGS, MODEL, PHASES,
    PLANE_H, PLANE_W, RGGB, SIGNATURE,
};
use dng_write_oracle::{check_round_trip, cut, expected, read_back};
use irradiance::color::develop_color_into;
use irradiance::develop::output_dimensions;
use irradiance::dng::write::{
    write_into, write_to_vec, written_len, Framing, WriteInputError, WriteOptions,
};
use irradiance::ifd::{Cfa, Container, Rational, Sensor};
use irradiance::{Error, ErrorKind};

const W: u32 = PLANE_W;
const H: u32 = PLANE_H;

fn write(o: &WriteOptions<'_>) -> Vec<u8> {
    write_to_vec(&plane(W, H), W, H, o, BUDGET).unwrap_or_else(|e| panic!("write failed: {e}"))
}

/// A valid CFA write with every colour tag.
fn full_options(pattern: &[u8]) -> WriteOptions<'_> {
    let mut o = cfa_options(pattern);
    set_full_colour(&mut o);
    o
}

// ─────────────────────────────────────────────────────────────────────────────
// AC2 — the tag table
// ─────────────────────────────────────────────────────────────────────────────

/// IFD0's raw entries: `(tag, type, count, payload bytes)`.
type Row = (u16, u16, u32, Vec<u8>);

fn ifd0_entries(file: &[u8]) -> Vec<Row> {
    let container = Container::parse(file).expect("written file parses");
    let ifd = container.ifds().first().expect("IFD0");
    ifd.entries()
        .iter()
        .map(|e| {
            (
                e.tag(),
                e.field_type(),
                e.count(),
                container.payload(e).expect("payload").to_vec(),
            )
        })
        .collect()
}

fn shorts(v: &[u16]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

fn longs(v: &[u32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

fn rationals(v: &[Rational]) -> Vec<u8> {
    v.iter()
        .flat_map(|x| [x.num, x.den])
        .flat_map(i32::to_le_bytes)
        .collect()
}

const BYTE: u16 = 1;
const ASCII: u16 = 2;
const SHORT: u16 = 3;
const LONG: u16 = 4;
const RATIONAL: u16 = 5;
const SRATIONAL: u16 = 10;

const STRIP_OFFSETS: u16 = 273;

/// `DEC-109` item 1's rows for D1's values, restated from its table.
fn colour_rows() -> [Row; 10] {
    let signature = || b"com.example\0".to_vec();
    [
        (50722, SRATIONAL, 9, rationals(&COLOR_MATRIX_2)),
        (50723, SRATIONAL, 9, rationals(&CAMERA_CALIBRATION_1)),
        (50724, SRATIONAL, 9, rationals(&CAMERA_CALIBRATION_2)),
        (50727, RATIONAL, 3, rationals(&ANALOG_BALANCE)),
        (50778, SHORT, 1, shorts(&[17])),
        (50779, SHORT, 1, shorts(&[21])),
        (50931, ASCII, 12, signature()),
        (50932, ASCII, 12, signature()),
        (50964, SRATIONAL, 9, rationals(&FORWARD_MATRIX_1)),
        (50965, SRATIONAL, 9, rationals(&FORWARD_MATRIX_2)),
    ]
}

#[test]
fn ac2_colour_tags_match_the_table() {
    for framing in FRAMINGS {
        let mut o = full_options(&BGGR);
        o.framing = framing;
        o.active_area = Some(margin_area());
        o.default_crop = Some(crop(1, 2, 9, 5));
        o.black_level_repeat_dim = Some([2, 2]);
        o.black_level = &BLACK_LONG;
        o.white_level = 60000;
        let file = write(&o);

        // SPEC-102's table, restated.
        let full = framing == Framing::FullSensor;
        let (w, h) = if full { (W, H) } else { (14, 10) };
        let (origin, size) = match framing {
            Framing::StandardCrop => ([1, 2], [9, 5]),
            _ => ([0, 0], [14, 10]),
        };
        let strip = file.len() as u32 - w * h * 2;
        let mut model = MODEL.as_bytes().to_vec();
        model.push(0);
        let mut want: Vec<Row> = vec![
            (254, LONG, 1, longs(&[0])),
            (256, LONG, 1, longs(&[w])),
            (257, LONG, 1, longs(&[h])),
            (258, SHORT, 1, shorts(&[16])),
            (259, SHORT, 1, shorts(&[1])),
            (262, SHORT, 1, shorts(&[32803])),
            (STRIP_OFFSETS, LONG, 1, longs(&[strip])),
            (274, SHORT, 1, shorts(&[1])),
            (277, SHORT, 1, shorts(&[1])),
            (278, LONG, 1, longs(&[h])),
            (279, LONG, 1, longs(&[w * h * 2])),
            (284, SHORT, 1, shorts(&[1])),
            (33421, SHORT, 2, shorts(&[2, 2])),
            (33422, BYTE, 4, vec![2, 1, 1, 0]),
            (50706, BYTE, 4, vec![1, 4, 0, 0]),
            (50707, BYTE, 4, vec![1, 1, 0, 0]),
            (50708, ASCII, model.len() as u32, model),
            (50710, BYTE, 3, vec![0, 1, 2]),
            (50711, SHORT, 1, shorts(&[1])),
            (50713, SHORT, 2, shorts(&[2, 2])),
            (50714, LONG, 4, longs(&BLACK_LONG)),
            (50717, LONG, 1, longs(&[60000])),
            (50719, LONG, 2, longs(&origin)),
            (50720, LONG, 2, longs(&size)),
            (50721, SRATIONAL, 9, rationals(&COLOR_MATRIX_1)),
            (50728, RATIONAL, 3, rationals(&AS_SHOT_NEUTRAL)),
        ];
        if full {
            want.push((50829, LONG, 4, longs(&[2, 3, 12, 17])));
        }
        want.extend(colour_rows());
        want.sort_by_key(|e| e.0);
        // Equality also rules out every other tag, the raw digests (50972,
        // 51111) and AsShotWhiteXY (50729) among them.
        assert_eq!(ifd0_entries(&file), want, "{framing:?}");
    }
}

#[test]
fn ac2_each_option_adds_only_its_own_tag() {
    type Set = fn(&mut WriteOptions<'_>);
    let options: [Set; 10] = [
        |o| o.color_matrix_2 = &COLOR_MATRIX_2,
        |o| o.camera_calibration_1 = &CAMERA_CALIBRATION_1,
        |o| o.camera_calibration_2 = &CAMERA_CALIBRATION_2,
        |o| o.analog_balance = &ANALOG_BALANCE,
        |o| o.calibration_illuminant_1 = Some(17),
        |o| o.calibration_illuminant_2 = Some(21),
        |o| o.camera_calibration_signature = Some(SIGNATURE),
        |o| o.profile_calibration_signature = Some(SIGNATURE),
        |o| o.forward_matrix_1 = &FORWARD_MATRIX_1,
        |o| o.forward_matrix_2 = &FORWARD_MATRIX_2,
    ];
    // Every row but the strip's offset, which any added tag moves.
    let rows = |o: &WriteOptions<'_>| -> Vec<Row> {
        ifd0_entries(&write(o))
            .into_iter()
            .filter(|e| e.0 != STRIP_OFFSETS)
            .collect()
    };
    for framing in FRAMINGS {
        let mut base = cfa_options(&RGGB);
        base.framing = framing;
        base.active_area = Some(margin_area());
        let without = rows(&base);
        for own in colour_rows() {
            assert!(
                without.iter().all(|e| e.0 != own.0),
                "no option, yet tag {} at {framing:?}",
                own.0
            );
        }
        for (set, own) in options.iter().zip(colour_rows()) {
            let mut o = base.clone();
            set(&mut o);
            let mut want = without.clone();
            want.push(own.clone());
            want.sort_by_key(|e| e.0);
            assert_eq!(rows(&o), want, "tag {} at {framing:?}", own.0);
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// AC3 — the pre-registered bytes
// ─────────────────────────────────────────────────────────────────────────────

/// The pins come from a builder outside this crate. A miss is reported, never
/// fixed by editing the pin.
#[test]
fn ac3_pre_registered_colour_bytes() {
    let mut missed = Vec::new();
    for pin in colour_pins() {
        let file = cfa::write_pin(&pin);
        let got = md5::to_hex(&md5::hash(&file));
        println!("{}: {got}, {} bytes", pin.name, file.len());
        if (got.as_str(), file.len()) != (pin.md5, pin.len) {
            missed.push(format!(
                "{}: got {got} / {}, registered {} / {}",
                pin.name,
                file.len(),
                pin.md5,
                pin.len
            ));
        }
    }
    assert!(missed.is_empty(), "{missed:#?}");
}

// ─────────────────────────────────────────────────────────────────────────────
// AC4 — the round trip
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn ac4_full_set_round_trips() {
    let samples = plane(W, H);
    for pattern in &PHASES {
        for framing in FRAMINGS {
            for signatures in [
                [Some(SIGNATURE), Some(SIGNATURE)],
                [Some(""), Some("abc")],
                [None, Some("")],
            ] {
                let mut o = full_options(pattern);
                o.framing = framing;
                o.active_area = Some(margin_area());
                o.default_crop = Some(crop(1, 2, 9, 5));
                o.orientation = 6;
                o.black_level = &BLACK_LONG[..1];
                [
                    o.camera_calibration_signature,
                    o.profile_calibration_signature,
                ] = signatures;
                let file = write(&o);
                let name = format!("{pattern:?} {framing:?} {signatures:?}");
                let want = expected(&samples, W, H, &o);
                check_round_trip(&file, &want).unwrap_or_else(|b| panic!("{name}: {b:#?}"));
                // An empty signature is present and empty, not absent.
                let (sensor, _) = read_back(&file).unwrap();
                let bytes = signatures.map(|s| s.map(|s| s.as_bytes().to_vec()));
                assert_eq!(
                    [
                        sensor.camera_calibration_signature,
                        sensor.profile_calibration_signature
                    ],
                    bytes,
                    "{name}"
                );
            }
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// AC5 — refusals, their order, and what is not refused
// ─────────────────────────────────────────────────────────────────────────────

/// All three entry points give `want`, a `CallerError`, compared by `Debug`.
fn assert_refused(name: &str, o: &WriteOptions<'_>, want: WriteInputError) {
    let want = Error::InvalidWriteInput(want);
    let samples = plane(W, H);
    let from_len = written_len(&samples, W, H, o, BUDGET).expect_err(name);
    let from_write = write_into(&samples, W, H, o, BUDGET, &mut [0; 64]).expect_err(name);
    let from_vec = write_to_vec(&samples, W, H, o, BUDGET).expect_err(name);
    for got in [&from_len, &from_write, &from_vec] {
        assert_eq!(format!("{got:?}"), format!("{want:?}"), "{name}");
        assert_eq!(got.kind(), ErrorKind::CallerError, "{name}");
        assert!(!got.to_string().is_empty(), "{name}");
    }
}

type SetList = for<'a> fn(&mut WriteOptions<'a>, &'a [Rational]);
type SetText = for<'a> fn(&mut WriteOptions<'a>, &'a str);

/// The five matrices `SPEC-103` adds.
const MATRICES: [(&str, SetList); 5] = [
    ("ColorMatrix2", |o, v| o.color_matrix_2 = v),
    ("CameraCalibration1", |o, v| o.camera_calibration_1 = v),
    ("CameraCalibration2", |o, v| o.camera_calibration_2 = v),
    ("ForwardMatrix1", |o, v| o.forward_matrix_1 = v),
    ("ForwardMatrix2", |o, v| o.forward_matrix_2 = v),
];
const SIGNATURES: [(&str, SetText); 2] = [
    ("CameraCalibrationSignature", |o, s| {
        o.camera_calibration_signature = Some(s)
    }),
    ("ProfileCalibrationSignature", |o, s| {
        o.profile_calibration_signature = Some(s)
    }),
];

#[test]
fn ac5_every_colour_refusal_is_typed() {
    use WriteInputError as E;
    let samples = plane(W, H);
    let count = |field, expected, actual| E::ColorTagCount {
        field,
        expected,
        actual,
    };
    let ones = [r(1, 1); 12];

    for (field, set) in MATRICES {
        for n in [1, 3, 8, 10, 12] {
            let mut o = full_options(&RGGB);
            set(&mut o, &ones[..n]);
            assert_refused(&format!("{field} of {n}"), &o, count(field, 9, n));
        }
        for at in [0, 4, 8] {
            let mut values = COLOR_MATRIX_2;
            values[at].den = 0;
            let mut o = full_options(&RGGB);
            set(&mut o, &values);
            let name = format!("{field} zero denominator at {at}");
            assert_refused(&name, &o, E::RationalInvalid { field });
        }
    }

    let field = "AnalogBalance";
    for n in [1, 2, 4, 9] {
        let mut o = full_options(&RGGB);
        o.analog_balance = &ones[..n];
        assert_refused("AnalogBalance count", &o, count(field, 3, n));
    }
    for bad in [r(0, 1), r(1, 0), r(-1, 2), r(1, -2), r(-1, -2)] {
        for at in 0..3 {
            let mut values = ANALOG_BALANCE;
            values[at] = bad;
            let mut o = full_options(&RGGB);
            o.analog_balance = &values;
            let name = format!("{field} {bad:?} at {at}");
            assert_refused(&name, &o, E::RationalInvalid { field });
        }
    }

    let (longest, too_long) = ("~".repeat(1024), " ".repeat(1025));
    for (field, set) in SIGNATURES {
        for text in ["caf\u{e9}", "a\0", "\n", "\u{7f}", too_long.as_str()] {
            let mut o = full_options(&RGGB);
            set(&mut o, text);
            let name = format!("{field} {:?}", &text[..1]);
            assert_refused(&name, &o, E::InvalidAscii { field });
        }
        let mut o = full_options(&RGGB);
        set(&mut o, &longest);
        assert!(written_len(&samples, W, H, &o, BUDGET).is_ok(), "{field}");
        // Each signature is checked on its own, without the other.
        let mut o = cfa_options(&RGGB);
        set(&mut o, "\n");
        assert_refused(&format!("{field} alone"), &o, E::InvalidAscii { field });
    }

    // Without a CFA every tag is refused, whatever its value.
    type Set = fn(&mut WriteOptions<'_>);
    let given: [(&'static str, Set); 14] = [
        ("ColorMatrix2", |o| o.color_matrix_2 = &COLOR_MATRIX_2),
        ("CameraCalibration1", |o| {
            o.camera_calibration_1 = &CAMERA_CALIBRATION_1
        }),
        ("CameraCalibration2", |o| {
            o.camera_calibration_2 = &CAMERA_CALIBRATION_2
        }),
        ("AnalogBalance", |o| o.analog_balance = &ANALOG_BALANCE),
        ("CalibrationIlluminant1", |o| {
            o.calibration_illuminant_1 = Some(17)
        }),
        ("CalibrationIlluminant1", |o| {
            o.calibration_illuminant_1 = Some(0)
        }),
        ("CalibrationIlluminant2", |o| {
            o.calibration_illuminant_2 = Some(21)
        }),
        ("CalibrationIlluminant2", |o| {
            o.calibration_illuminant_2 = Some(0)
        }),
        ("CameraCalibrationSignature", |o| {
            o.camera_calibration_signature = Some(SIGNATURE)
        }),
        ("CameraCalibrationSignature", |o| {
            o.camera_calibration_signature = Some("")
        }),
        ("ProfileCalibrationSignature", |o| {
            o.profile_calibration_signature = Some(SIGNATURE)
        }),
        ("ProfileCalibrationSignature", |o| {
            o.profile_calibration_signature = Some("")
        }),
        ("ForwardMatrix1", |o| o.forward_matrix_1 = &FORWARD_MATRIX_1),
        ("ForwardMatrix2", |o| o.forward_matrix_2 = &FORWARD_MATRIX_2),
    ];
    for (field, set) in given {
        let mut o = WriteOptions::default();
        o.unique_camera_model = Some(MODEL);
        set(&mut o);
        assert_refused("mono", &o, E::ColorTagWithoutCfa { field });
    }
}

/// A change that fixes one fault, and the refusal expected once it is applied.
type Step<'a> = (fn(&mut WriteOptions<'a>), &'a str);

/// Fix the faults of `o` one at a time; each step's refusal must be the
/// earliest one left. Returns the options with every step applied.
fn walk_chain<'a>(mut o: WriteOptions<'a>, steps: &[Step<'a>]) -> WriteOptions<'a> {
    let samples = plane(W, H);
    for (fix, want) in steps {
        fix(&mut o);
        let err = written_len(&samples, W, H, &o, BUDGET).unwrap_err();
        assert_eq!(format!("{err:?}"), format!("InvalidWriteInput({want})"));
        let again = write_into(&samples, W, H, &o, BUDGET, &mut []).unwrap_err();
        assert_eq!(format!("{err:?}"), format!("{again:?}"));
    }
    o
}

#[test]
fn ac5_colour_checks_run_in_tag_order() {
    // A wrong count holding wrong values, then the right count of them.
    const SHORT_BAD: [Rational; 2] = [r(0, 0); 2];
    const MATRIX_BAD: [Rational; 9] = [r(0, 0); 9];
    const TRIPLE_BAD: [Rational; 3] = [r(0, 0); 3];

    let mut o = cfa_options(&RGGB);
    o.orientation = 0;
    o.color_matrix_1 = &[];
    o.color_matrix_2 = &SHORT_BAD;
    o.camera_calibration_1 = &SHORT_BAD;
    o.camera_calibration_2 = &SHORT_BAD;
    o.analog_balance = &SHORT_BAD;
    o.as_shot_neutral = &SHORT_BAD;
    o.calibration_illuminant_1 = Some(0);
    o.calibration_illuminant_2 = Some(0);
    o.camera_calibration_signature = Some("\n");
    o.profile_calibration_signature = Some("\n");
    o.forward_matrix_1 = &SHORT_BAD;
    o.forward_matrix_2 = &SHORT_BAD;
    let o = walk_chain(
        o,
        &[
            (|_| {}, "MissingColorMatrix"),
            (
                |o| o.color_matrix_1 = &SHORT_BAD,
                "ColorTagCount { field: \"ColorMatrix1\", expected: 9, actual: 2 }",
            ),
            (
                |o| o.color_matrix_1 = &MATRIX_BAD,
                "RationalInvalid { field: \"ColorMatrix1\" }",
            ),
            (
                |o| o.color_matrix_1 = &COLOR_MATRIX_1,
                "ColorTagCount { field: \"ColorMatrix2\", expected: 9, actual: 2 }",
            ),
            (
                |o| o.color_matrix_2 = &MATRIX_BAD,
                "RationalInvalid { field: \"ColorMatrix2\" }",
            ),
            (
                |o| o.color_matrix_2 = &COLOR_MATRIX_2,
                "ColorTagCount { field: \"CameraCalibration1\", expected: 9, actual: 2 }",
            ),
            (
                |o| o.camera_calibration_1 = &MATRIX_BAD,
                "RationalInvalid { field: \"CameraCalibration1\" }",
            ),
            (
                |o| o.camera_calibration_1 = &CAMERA_CALIBRATION_1,
                "ColorTagCount { field: \"CameraCalibration2\", expected: 9, actual: 2 }",
            ),
            (
                |o| o.camera_calibration_2 = &MATRIX_BAD,
                "RationalInvalid { field: \"CameraCalibration2\" }",
            ),
            (
                |o| o.camera_calibration_2 = &CAMERA_CALIBRATION_2,
                "ColorTagCount { field: \"AnalogBalance\", expected: 3, actual: 2 }",
            ),
            (
                |o| o.analog_balance = &TRIPLE_BAD,
                "RationalInvalid { field: \"AnalogBalance\" }",
            ),
            (
                |o| o.analog_balance = &ANALOG_BALANCE,
                "ColorTagCount { field: \"AsShotNeutral\", expected: 3, actual: 2 }",
            ),
            (
                |o| o.as_shot_neutral = &TRIPLE_BAD,
                "RationalInvalid { field: \"AsShotNeutral\" }",
            ),
            (
                |o| o.as_shot_neutral = &AS_SHOT_NEUTRAL,
                "InvalidAscii { field: \"CameraCalibrationSignature\" }",
            ),
            (
                |o| o.camera_calibration_signature = Some(SIGNATURE),
                "InvalidAscii { field: \"ProfileCalibrationSignature\" }",
            ),
            (
                |o| o.profile_calibration_signature = Some(SIGNATURE),
                "ColorTagCount { field: \"ForwardMatrix1\", expected: 9, actual: 2 }",
            ),
            (
                |o| o.forward_matrix_1 = &MATRIX_BAD,
                "RationalInvalid { field: \"ForwardMatrix1\" }",
            ),
            (
                |o| o.forward_matrix_1 = &FORWARD_MATRIX_1,
                "ColorTagCount { field: \"ForwardMatrix2\", expected: 9, actual: 2 }",
            ),
            (
                |o| o.forward_matrix_2 = &MATRIX_BAD,
                "RationalInvalid { field: \"ForwardMatrix2\" }",
            ),
            (
                |o| o.forward_matrix_2 = &FORWARD_MATRIX_2,
                "OrientationInvalid { value: 0 }",
            ),
        ],
    );
    let mut o = o;
    o.orientation = 1;
    assert!(written_len(&plane(W, H), W, H, &o, BUDGET).is_ok());

    // Without a CFA: each given tag in turn, whatever it holds.
    o.cfa = None;
    o.orientation = 0;
    o.bayer_green_split = Some(0);
    o.calibration_illuminant_1 = Some(0);
    o.calibration_illuminant_2 = Some(0);
    o.camera_calibration_signature = Some("");
    o.profile_calibration_signature = Some("");
    let o = walk_chain(
        o,
        &[
            (|_| {}, "ColorTagWithoutCfa { field: \"ColorMatrix1\" }"),
            (
                |o| o.color_matrix_1 = &[],
                "ColorTagWithoutCfa { field: \"ColorMatrix2\" }",
            ),
            (
                |o| o.color_matrix_2 = &[],
                "ColorTagWithoutCfa { field: \"CameraCalibration1\" }",
            ),
            (
                |o| o.camera_calibration_1 = &[],
                "ColorTagWithoutCfa { field: \"CameraCalibration2\" }",
            ),
            (
                |o| o.camera_calibration_2 = &[],
                "ColorTagWithoutCfa { field: \"AnalogBalance\" }",
            ),
            (
                |o| o.analog_balance = &[],
                "ColorTagWithoutCfa { field: \"AsShotNeutral\" }",
            ),
            (
                |o| o.as_shot_neutral = &[],
                "ColorTagWithoutCfa { field: \"BayerGreenSplit\" }",
            ),
            (
                |o| o.bayer_green_split = None,
                "ColorTagWithoutCfa { field: \"CalibrationIlluminant1\" }",
            ),
            (
                |o| o.calibration_illuminant_1 = None,
                "ColorTagWithoutCfa { field: \"CalibrationIlluminant2\" }",
            ),
            (
                |o| o.calibration_illuminant_2 = None,
                "ColorTagWithoutCfa { field: \"CameraCalibrationSignature\" }",
            ),
            (
                |o| o.camera_calibration_signature = None,
                "ColorTagWithoutCfa { field: \"ProfileCalibrationSignature\" }",
            ),
            (
                |o| o.profile_calibration_signature = None,
                "ColorTagWithoutCfa { field: \"ForwardMatrix1\" }",
            ),
            (
                |o| o.forward_matrix_1 = &[],
                "ColorTagWithoutCfa { field: \"ForwardMatrix2\" }",
            ),
            (
                |o| o.forward_matrix_2 = &[],
                "OrientationInvalid { value: 0 }",
            ),
        ],
    );
    let mut o = o;
    o.orientation = 1;
    assert!(written_len(&plane(W, H), W, H, &o, BUDGET).is_ok());
}

/// `DEC-109` item 3: the shape is checked, the meaning never. Everything here
/// is written, and reads back as given.
#[test]
fn ac5_shape_only_inputs_still_write() {
    let samples = plane(W, H);
    let writes = |name: &str, o: &WriteOptions<'_>| {
        let want = expected(&samples, W, H, o);
        check_round_trip(&write(o), &want).unwrap_or_else(|b| panic!("{name}: {b:#?}"));
    };

    // Any sign in a matrix, and a zero numerator.
    let signs = [
        r(-1, -2),
        r(1, -2),
        r(-1, 2),
        r(0, 1),
        r(0, -1),
        r(i32::MIN, i32::MAX),
        r(i32::MAX, i32::MIN),
        r(1, 1),
        r(0, 7),
    ];
    for (field, set) in MATRICES {
        let mut o = full_options(&RGGB);
        set(&mut o, &signs);
        writes(field, &o);
    }
    // Any code is a well-formed SHORT; neither code needs the other.
    for code in [0, 17, 255, 9999, 65535] {
        let mut o = full_options(&RGGB);
        o.calibration_illuminant_1 = Some(code);
        writes("illuminant 1", &o);
        o.calibration_illuminant_2 = None;
        writes("illuminant 1 alone", &o);
        let mut o = full_options(&RGGB);
        o.calibration_illuminant_2 = Some(code);
        writes("illuminant 2", &o);
        o.calibration_illuminant_1 = None;
        writes("illuminant 2 alone", &o);
    }
    // An empty signature, and spaces at either end: trimming one could change
    // whether the two signatures match.
    for (field, set) in SIGNATURES {
        for text in ["", " com.example", "com.example ", " "] {
            let mut o = full_options(&RGGB);
            set(&mut o, text);
            writes(&format!("{field} {text:?}"), &o);
        }
    }

    // DEC-109 item 3's four inputs, which dng_validate complains about.
    let mut o = cfa_options(&RGGB);
    o.color_matrix_2 = &COLOR_MATRIX_2;
    writes("ColorMatrix2 without illuminants", &o);
    (o.calibration_illuminant_1, o.calibration_illuminant_2) = (Some(21), Some(21));
    writes("ColorMatrix2 with equal illuminants", &o);
    (o.calibration_illuminant_1, o.calibration_illuminant_2) = (Some(0), Some(21));
    writes("an unknown illuminant", &o);
    let zero = [r(0, 1); 9];
    for (field, set) in MATRICES {
        let mut o = full_options(&RGGB);
        set(&mut o, &zero);
        writes(field, &o);
    }
    let mut o = full_options(&RGGB);
    o.color_matrix_1 = &zero;
    writes("a singular ColorMatrix1", &o);
    let mut o = full_options(&RGGB);
    // Its rows do not sum to D50 white.
    o.forward_matrix_1 = &COLOR_MATRIX_1;
    writes("a ForwardMatrix1 off D50", &o);
}

// ─────────────────────────────────────────────────────────────────────────────
// AC6 — the develop
// ─────────────────────────────────────────────────────────────────────────────

fn develop(sensor: &Sensor, samples: &[u16]) -> Vec<u16> {
    let (w, h) = output_dimensions(sensor).expect("output dimensions");
    let mut out = vec![0u16; (w * h * 3) as usize];
    develop_color_into(sensor, samples, &mut out).expect("develops");
    out
}

/// The sensor D1 describes, built from the constants alone: at the framings
/// that cut, one whose stored plane is the active area.
fn hand_built(framing: Framing) -> (Sensor, Vec<u16>) {
    let active = margin_area();
    let mut s = Sensor::test_fixture();
    let samples = if framing == Framing::FullSensor {
        (s.width, s.height) = (W, H);
        s.active_area = Some(active);
        plane(W, H)
    } else {
        (s.width, s.height) = (active.right - active.left, active.bottom - active.top);
        cut(&plane(W, H), W, active)
    };
    s.photometric = 32803;
    let mut filter = Cfa::test_fixture();
    filter.pattern = RGGB.to_vec();
    s.color_filter = Some(filter);
    s.black_level = Some(BLACK_LONG[0]);
    s.black_levels = BLACK_LONG.to_vec();
    s.black_level_repeat_dim = Some([2, 2]);
    s.white_level = Some(60000);
    s.white_levels = vec![60000];
    s.orientation = Some(1);
    s.color_matrix_1 = Some(COLOR_MATRIX_1.to_vec());
    s.color_matrix_2 = Some(COLOR_MATRIX_2.to_vec());
    s.camera_calibration_1 = Some(CAMERA_CALIBRATION_1.to_vec());
    s.camera_calibration_2 = Some(CAMERA_CALIBRATION_2.to_vec());
    s.analog_balance = Some(ANALOG_BALANCE.to_vec());
    s.as_shot_neutral = Some(AS_SHOT_NEUTRAL.to_vec());
    s.calibration_illuminant_1 = Some(17);
    s.calibration_illuminant_2 = Some(21);
    s.camera_calibration_signature = Some(SIGNATURE.as_bytes().to_vec());
    s.profile_calibration_signature = Some(SIGNATURE.as_bytes().to_vec());
    s.forward_matrix_1 = Some(FORWARD_MATRIX_1.to_vec());
    s.forward_matrix_2 = Some(FORWARD_MATRIX_2.to_vec());
    (s, samples)
}

#[test]
fn ac6_synthetic_develop_equals_a_hand_built_sensor() {
    let [d1, ..] = colour_pins();
    for framing in FRAMINGS {
        let mut o = d1.options.clone();
        o.framing = framing;
        let (read, samples) = read_back(&write(&o)).unwrap();
        let (by_hand, by_hand_samples) = hand_built(framing);
        assert_eq!(samples, by_hand_samples, "{framing:?}");
        assert!(
            develop(&read, &samples) == develop(&by_hand, &by_hand_samples),
            "{framing:?}: develops unlike the hand-built sensor"
        );
    }

    // Red-proof on D1 itself. The unpatched file develops like the hand-built
    // sensor (the FullSensor leg above), and is the reference here.
    let (read, samples) = read_back(&cfa::write_pin(&d1)).unwrap();
    let good = develop(&read, &samples);
    assert_eq!(good.len(), 420);
    assert!(good.iter().any(|&v| v != 0 && v != u16::MAX));
    let changed = |mistake: fn(&mut Sensor)| {
        let mut s = read.clone();
        mistake(&mut s);
        let out = develop(&s, &samples);
        good.iter().zip(&out).filter(|(a, b)| a != b).count()
    };
    type Mistake = (&'static str, fn(&mut Sensor));
    let mistakes: [Mistake; 14] = [
        ("no ColorMatrix2", |s| s.color_matrix_2 = None),
        ("no CameraCalibration1", |s| s.camera_calibration_1 = None),
        ("no CameraCalibration2", |s| s.camera_calibration_2 = None),
        ("no AnalogBalance", |s| s.analog_balance = None),
        ("no CalibrationIlluminant1", |s| {
            s.calibration_illuminant_1 = None
        }),
        ("no CalibrationIlluminant2", |s| {
            s.calibration_illuminant_2 = None
        }),
        ("no CameraCalibrationSignature", |s| {
            s.camera_calibration_signature = None
        }),
        ("no ProfileCalibrationSignature", |s| {
            s.profile_calibration_signature = None
        }),
        ("no ForwardMatrix1", |s| s.forward_matrix_1 = None),
        ("no ForwardMatrix2", |s| s.forward_matrix_2 = None),
        ("colour matrices swapped", |s| {
            std::mem::swap(&mut s.color_matrix_1, &mut s.color_matrix_2)
        }),
        ("calibrations swapped", |s| {
            std::mem::swap(&mut s.camera_calibration_1, &mut s.camera_calibration_2)
        }),
        ("illuminants swapped", |s| {
            std::mem::swap(
                &mut s.calibration_illuminant_1,
                &mut s.calibration_illuminant_2,
            )
        }),
        ("forward matrices swapped", |s| {
            std::mem::swap(&mut s.forward_matrix_1, &mut s.forward_matrix_2)
        }),
    ];
    for (name, mistake) in mistakes {
        let n = changed(mistake);
        println!("{name}: {n} of {} samples change", good.len());
        // Measured at design: more than 260 each.
        assert!(n > 260, "{name}: only {n} samples change");
    }
    // The one mistake a develop cannot show: two absent signatures match, as
    // two equal ones do. The round trip (AC4) carries it.
    let both = changed(|s| {
        s.camera_calibration_signature = None;
        s.profile_calibration_signature = None;
    });
    assert_eq!(both, 0, "both signatures dropped");
}

// ─────────────────────────────────────────────────────────────────────────────
// AC10 — determinism
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn ac10_colour_write_is_deterministic() {
    let samples = plane(W, H);
    for framing in FRAMINGS {
        let mut o = full_options(&BGGR);
        o.framing = framing;
        o.active_area = Some(margin_area());
        // Odd lengths with their NUL, so a pad byte follows each.
        o.camera_calibration_signature = Some("even");
        o.profile_calibration_signature = Some("evenlen!");
        let len = written_len(&samples, W, H, &o, BUDGET).unwrap();
        let mut zeros = vec![0x00u8; len];
        let mut ones = vec![0xFFu8; len];
        write_into(&samples, W, H, &o, BUDGET, &mut zeros).unwrap();
        write_into(&samples, W, H, &o, BUDGET, &mut ones).unwrap();
        assert_eq!(zeros, ones, "{framing:?}");
    }
}
