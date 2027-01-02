//! `SPEC-104` tier A — the DNG writer's nine raw-image tags (`DEC-111`) against
//! synthetic, own-work planes (`DEC-003`).
//!
//! - AC2: each option adds exactly its own row of `DEC-111` item 2's table.
//! - AC3: the three pre-registered files, from an independent builder.
//! - AC4: the round trip at every framing, colour and mono.
//! - AC5: every refusal, its kind and its rank; and what is not refused.
//! - AC6: the develop ignores the tags, and refuses a linearisation table.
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
    cfa_options, crop, margin_area, mono_options, noise, plane, r, raw_tag_pins, set_raw_tags,
    ANTI_ALIAS_STRENGTH, BEST_QUALITY_SCALE, BUDGET, DEFAULT_SCALE, FRAMINGS, NOISE_1, NOISE_3,
    PLANE_H, PLANE_W, RGGB, SHADOW_SCALE, TABLE, UNIQUE_ID, USER_CROP,
};
use dng_write_oracle::{check_round_trip, expected, read_back, read_written_raw_tags};
use irradiance::color::develop_color_into;
use irradiance::develop::{develop_into, output_dimensions};
use irradiance::dng::write::{
    write_into, write_to_vec, written_len, ExifBlock, Framing, WriteInputError, WriteOptions,
};
use irradiance::ifd::{Container, NoiseFunction, Rational};
use irradiance::{Error, ErrorKind};

const W: u32 = PLANE_W;
const H: u32 = PLANE_H;

fn write(o: &WriteOptions<'_>) -> Vec<u8> {
    write_to_vec(&plane(W, H), W, H, o, BUDGET).unwrap_or_else(|e| panic!("write failed: {e}"))
}

/// A CFA and a mono write with every option of `DEC-111` each can take, at
/// `framing`, with a margin and an inset default crop.
fn full_options(framing: Framing) -> [(&'static str, WriteOptions<'static>); 2] {
    let mut colour = cfa_options(&RGGB);
    set_raw_tags(&mut colour);
    colour.bayer_green_split = Some(500);
    colour.noise_profile = &NOISE_3;
    let mut mono = mono_options();
    set_raw_tags(&mut mono);
    [("CFA", colour), ("mono", mono)].map(|(name, mut o)| {
        o.framing = framing;
        o.active_area = Some(margin_area());
        o.default_crop = Some(crop(1, 2, 9, 5));
        (name, o)
    })
}

// ─────────────────────────────────────────────────────────────────────────────
// AC2 — the tag table
// ─────────────────────────────────────────────────────────────────────────────

/// An IFD0 entry: `(tag, type, count, payload bytes)`.
type Row = (u16, u16, u32, Vec<u8>);

/// IFD0's rows but the strip's offset, which any added tag moves.
fn rows(o: &WriteOptions<'_>) -> Vec<Row> {
    let file = write(o);
    let container = Container::parse(&file).expect("written file parses");
    let ifd = container.ifd0().expect("IFD0");
    ifd.entries()
        .iter()
        .filter(|e| e.tag() != 273)
        .map(|e| {
            let payload = container.payload(e).expect("payload").to_vec();
            (e.tag(), e.field_type(), e.count(), payload)
        })
        .collect()
}

fn rationals(v: &[Rational]) -> Vec<u8> {
    v.iter()
        .flat_map(|x| [x.num, x.den])
        .flat_map(i32::to_le_bytes)
        .collect()
}

#[test]
fn ac2_each_option_adds_only_its_own_tag() {
    const BYTE: u16 = 1;
    const SHORT: u16 = 3;
    const LONG: u16 = 4;
    const RATIONAL: u16 = 5;
    const DOUBLE: u16 = 12;
    type Set = fn(&mut WriteOptions<'_>);
    let table: Vec<u8> = TABLE.iter().flat_map(|v| v.to_le_bytes()).collect();
    let noise: Vec<u8> = [2.5e-4f64, 1.5e-7]
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect();
    // DEC-111 item 2's table, restated.
    let options: [(Set, Row); 9] = [
        (|o| o.linearization_table = &TABLE, (50712, SHORT, 5, table)),
        (
            |o| o.default_scale = Some(DEFAULT_SCALE),
            (50718, RATIONAL, 2, rationals(&[r(3, 2), r(1, 1)])),
        ),
        (
            |o| o.bayer_green_split = Some(500),
            (50733, LONG, 1, 500u32.to_le_bytes().to_vec()),
        ),
        (
            |o| o.anti_alias_strength = Some(ANTI_ALIAS_STRENGTH),
            (50738, RATIONAL, 1, rationals(&[r(7, 10)])),
        ),
        (
            |o| o.shadow_scale = Some(SHADOW_SCALE),
            (50739, RATIONAL, 1, rationals(&[r(4, 5)])),
        ),
        (
            |o| o.best_quality_scale = Some(BEST_QUALITY_SCALE),
            (50780, RATIONAL, 1, rationals(&[r(5, 4)])),
        ),
        (
            |o| o.raw_data_unique_id = Some(UNIQUE_ID),
            (50781, BYTE, 16, (0xA0..=0xAF).collect()),
        ),
        (|o| o.noise_profile = &NOISE_1, (51041, DOUBLE, 2, noise)),
        (
            |o| o.default_user_crop = Some(USER_CROP),
            (
                51125,
                RATIONAL,
                4,
                rationals(&[r(1, 4), r(1, 8), r(3, 4), r(7, 8)]),
            ),
        ),
    ];
    for framing in FRAMINGS {
        for (name, mut base) in [("CFA", cfa_options(&RGGB)), ("mono", mono_options())] {
            base.framing = framing;
            base.active_area = Some(margin_area());
            let without = rows(&base);
            for (_, own) in &options {
                assert!(
                    without.iter().all(|e| e.0 != own.0),
                    "no option, yet tag {} in a {name} write at {framing:?}",
                    own.0
                );
            }
            for (set, own) in &options {
                if name == "mono" && own.0 == 50733 {
                    continue; // refused: AC5
                }
                let mut o = base.clone();
                set(&mut o);
                let mut want = without.clone();
                if own.0 != 51125 || framing == Framing::StandardCrop {
                    want.push(own.clone());
                }
                want.sort_by_key(|e| e.0);
                assert_eq!(rows(&o), want, "{name}, tag {} at {framing:?}", own.0);
            }
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// AC3 — the pre-registered bytes
// ─────────────────────────────────────────────────────────────────────────────

/// The pins come from a builder outside this crate. A miss is reported, never
/// fixed by editing the pin.
#[test]
fn ac3_pre_registered_raw_tag_bytes() {
    let mut missed = Vec::new();
    for pin in raw_tag_pins() {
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

/// The file `o` gives reads back as `o`, every tag of `DEC-111` among it.
fn round_trips(name: &str, o: &WriteOptions<'_>) {
    let want = expected(&plane(W, H), W, H, o);
    check_round_trip(&write(o), &want).unwrap_or_else(|b| panic!("{name}: {b:#?}"));
}

#[test]
fn ac4_raw_tags_round_trip() {
    // Every 16-bit value is an index into it, and it rises and falls.
    let longest: Vec<u16> = (0..=65535u16).map(|i| i.wrapping_mul(40503)).collect();
    assert_eq!(longest.len(), 65536);
    // Distinct values, so that a swap shows; the last offset is -0.0.
    let functions = [
        noise(f64::MIN_POSITIVE, 1.5e-7),
        noise(1.0 / 3.0, f64::from_bits(1)),
        noise(f64::MAX, -0.0),
    ];
    for framing in FRAMINGS {
        for (name, full) in full_options(framing) {
            let name = format!("{name} at {framing:?}");
            round_trips(&name, &full);

            // Unreduced rationals stay unreduced.
            let mut o = full.clone();
            o.default_scale = Some([r(2, 4), r(6, 3)]);
            o.anti_alias_strength = Some(r(3, 6));
            o.shadow_scale = Some(r(8, 10));
            o.best_quality_scale = Some(r(10, 8));
            o.default_user_crop = Some([r(2, 8), r(0, 6), r(6, 8), r(4, 4)]);
            o.linearization_table = &longest;
            o.noise_profile = if o.cfa.is_some() {
                &functions
            } else {
                &functions[2..]
            };
            round_trips(&name, &o);
            // One function also serves every colour plane.
            o.noise_profile = &functions[2..];
            round_trips(&name, &o);
        }
    }
}

/// Red-proof for the reader: half a noise function is an error, not ignored.
#[test]
fn ac4_an_odd_noise_profile_count_is_reported() {
    let mut o = mono_options();
    o.noise_profile = &NOISE_1;
    let mut file = write(&o);
    read_written_raw_tags(&file).expect("negative control");

    // The entry: tag 51041, type 12 (DOUBLE), count 2.
    let entry = [0x61, 0xC7, 12, 0, 2, 0, 0, 0];
    let found: Vec<usize> = (0..file.len() - entry.len())
        .filter(|&at| file[at..].starts_with(&entry))
        .collect();
    assert_eq!(found.len(), 1, "one NoiseProfile entry");
    file[found[0] + 4] = 3;
    let error = read_written_raw_tags(&file).expect_err("half a function");
    assert!(error.contains("odd count"), "{error}");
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

/// [`assert_refused`] for a CFA and a mono write at every framing.
fn refused_everywhere(
    name: &str,
    set: &dyn Fn(&mut WriteOptions<'static>),
    want: &WriteInputError,
) {
    for framing in FRAMINGS {
        for (kind, mut o) in full_options(framing) {
            set(&mut o);
            let name = format!("{name}, {kind} at {framing:?}");
            assert_refused(&name, &o, want.clone());
        }
    }
}

#[test]
fn ac5_every_raw_tag_refusal_is_typed() {
    use WriteInputError as E;

    // BayerGreenSplit needs a CFA, whatever its value.
    for value in [0, 500, u32::MAX] {
        let mut o = mono_options();
        o.bayer_green_split = Some(value);
        let field = "BayerGreenSplit";
        assert_refused(field, &o, E::ColorTagWithoutCfa { field });
    }

    static ENTRIES: [u16; 65537] = [7; 65537];
    for actual in [1, 65537] {
        refused_everywhere(
            "LinearizationTable",
            &|o| o.linearization_table = &ENTRIES[..actual],
            &E::LinearizationTableLength { actual },
        );
    }

    // Every rational option, and every one of its values.
    type SetRational = fn(&mut WriteOptions<'static>, Rational, usize);
    let options: [(&'static str, usize, SetRational); 5] = [
        ("DefaultScale", 2, |o, v, at| {
            let mut scale = DEFAULT_SCALE;
            scale[at] = v;
            o.default_scale = Some(scale);
        }),
        ("AntiAliasStrength", 1, |o, v, _| {
            o.anti_alias_strength = Some(v)
        }),
        ("ShadowScale", 1, |o, v, _| o.shadow_scale = Some(v)),
        ("BestQualityScale", 1, |o, v, _| {
            o.best_quality_scale = Some(v)
        }),
        ("DefaultUserCrop", 4, |o, v, at| {
            let mut crop = USER_CROP;
            crop[at] = v;
            o.default_user_crop = Some(crop);
        }),
    ];
    for (field, values, set) in options {
        for bad in [r(1, 0), r(0, 0), r(-1, 2), r(1, -2), r(-1, -2)] {
            for at in 0..values {
                refused_everywhere(
                    &format!("{field} {bad:?} at {at}"),
                    &|o| set(o, bad, at),
                    &E::RationalInvalid { field },
                );
            }
        }
    }

    // One function, or one per colour plane.
    static MANY: [NoiseFunction; 6] = [noise(1.0, 0.0); 6];
    for framing in FRAMINGS {
        let [(_, colour), (_, mono)] = full_options(framing);
        for (mut o, planes, bad) in [(colour, 3, [2, 4, 6]), (mono, 1, [2, 3, 6])] {
            for actual in bad {
                o.noise_profile = &MANY[..actual];
                let want = E::NoiseProfileCount { planes, actual };
                assert_refused(&format!("{actual} functions, {framing:?}"), &o, want);
            }
        }
    }

    // Every value finite, each scale above 0, each offset at least 0.
    let scales = [0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, -f64::INFINITY];
    let offsets = [
        -1.0,
        -f64::MIN_POSITIVE,
        f64::NAN,
        f64::INFINITY,
        -f64::INFINITY,
    ];
    let bad = scales
        .map(|s| noise(s, 1e-7))
        .into_iter()
        .chain(offsets.map(|v| noise(1e-4, v)));
    for function in bad {
        for framing in FRAMINGS {
            let [(_, mut colour), (_, mut mono)] = full_options(framing);
            for index in 0..3 {
                let mut functions = NOISE_3;
                functions[index] = function;
                let mut o = colour.clone();
                o.noise_profile = &functions;
                let name = format!("{function:?} at {index}, {framing:?}");
                assert_refused(&name, &o, E::NoiseProfileInvalid { index });
            }
            let alone = [function];
            for o in [&mut colour, &mut mono] {
                let mut o = o.clone();
                o.noise_profile = &alone;
                let name = format!("{function:?} alone, {framing:?}");
                assert_refused(&name, &o, E::NoiseProfileInvalid { index: 0 });
            }
        }
    }

    // 0 <= low < high <= 1, in each axis.
    let edges = [
        ("inverted", r(3, 4), r(1, 4)),
        ("empty", r(1, 2), r(1, 2)),
        ("empty, in other terms", r(1, 2), r(2, 4)),
        ("empty at 0", r(0, 1), r(0, 5)),
        ("inverted, though its numerators rise", r(1, 3), r(3, 10)),
        ("past 1", r(0, 1), r(3, 2)),
        ("just past 1", r(1, 2), r(i32::MAX, i32::MAX - 1)),
        ("wholly past 1", r(3, 2), r(5, 2)),
    ];
    for (name, low, high) in edges {
        for (axis, user_crop) in [
            ("vertical", [low, r(1, 8), high, r(7, 8)]),
            ("horizontal", [r(1, 4), low, r(3, 4), high]),
        ] {
            refused_everywhere(
                &format!("DefaultUserCrop {axis} {name}"),
                &|o| o.default_user_crop = Some(user_crop),
                &E::DefaultUserCropInvalid,
            );
        }
    }
}

/// A change that fixes one fault, and the refusal expected once it is applied.
type Step = (fn(&mut WriteOptions<'static>), &'static str);

#[test]
fn ac5_raw_tag_checks_run_in_tag_order() {
    static BAD_COUNT: [NoiseFunction; 2] = [noise(0.0, -1.0); 2];
    static BAD_VALUES: [NoiseFunction; 3] =
        [noise(1.0, 0.0), noise(f64::NAN, 0.0), noise(0.0, 0.0)];

    // A fault in every tag of step 6b, in the last check before it (the
    // strings) and in the first after it (the EXIF block).
    let mut o = cfa_options(&RGGB);
    o.camera_serial_number = Some("\n");
    o.linearization_table = &[1];
    o.default_scale = Some([r(1, 1), r(1, 0)]);
    o.baseline_exposure = Some(r(1, 0));
    o.baseline_noise = Some(r(1, 0));
    o.baseline_sharpness = Some(r(1, 0));
    o.linear_response_limit = Some(r(1, 0));
    o.anti_alias_strength = Some(r(-1, 1));
    o.shadow_scale = Some(r(1, 0));
    o.best_quality_scale = Some(r(1, 0));
    o.noise_profile = &BAD_COUNT;
    // Its bounds are wrong too, so the values come first.
    o.default_user_crop = Some([r(1, 1), r(1, 1), r(1, 2), r(1, 0)]);
    o.exif_block = Some(ExifBlock::default());
    let steps: [Step; 14] = [
        (|_| {}, "InvalidAscii { field: \"CameraSerialNumber\" }"),
        (
            |o| o.camera_serial_number = None,
            "LinearizationTableLength { actual: 1 }",
        ),
        (
            |o| o.linearization_table = &TABLE,
            "RationalInvalid { field: \"DefaultScale\" }",
        ),
        (
            |o| o.default_scale = Some(DEFAULT_SCALE),
            "RationalInvalid { field: \"BaselineExposure\" }",
        ),
        (
            |o| o.baseline_exposure = None,
            "RationalInvalid { field: \"BaselineNoise\" }",
        ),
        (
            |o| o.baseline_noise = None,
            "RationalInvalid { field: \"BaselineSharpness\" }",
        ),
        (
            |o| o.baseline_sharpness = None,
            "RationalInvalid { field: \"LinearResponseLimit\" }",
        ),
        (
            |o| o.linear_response_limit = None,
            "RationalInvalid { field: \"AntiAliasStrength\" }",
        ),
        (
            |o| o.anti_alias_strength = Some(ANTI_ALIAS_STRENGTH),
            "RationalInvalid { field: \"ShadowScale\" }",
        ),
        (
            |o| o.shadow_scale = Some(SHADOW_SCALE),
            "RationalInvalid { field: \"BestQualityScale\" }",
        ),
        (
            |o| o.best_quality_scale = Some(BEST_QUALITY_SCALE),
            "NoiseProfileCount { planes: 3, actual: 2 }",
        ),
        (
            |o| o.noise_profile = &BAD_VALUES,
            "NoiseProfileInvalid { index: 1 }",
        ),
        (
            |o| o.noise_profile = &NOISE_3,
            "RationalInvalid { field: \"DefaultUserCrop\" }",
        ),
        (
            |o| o.default_user_crop = Some([r(1, 1), r(1, 1), r(1, 2), r(1, 2)]),
            "DefaultUserCropInvalid",
        ),
    ];
    let samples = plane(W, H);
    let refusal = |o: &WriteOptions<'_>| {
        let err = written_len(&samples, W, H, o, BUDGET).unwrap_err();
        let again = write_into(&samples, W, H, o, BUDGET, &mut []).unwrap_err();
        assert_eq!(format!("{err:?}"), format!("{again:?}"));
        format!("{err:?}")
    };
    for (fix, want) in steps {
        fix(&mut o);
        assert_eq!(refusal(&o), format!("InvalidWriteInput({want})"));
    }
    o.default_user_crop = Some(USER_CROP);
    assert_eq!(refusal(&o), "InvalidWriteInput(ExifBlockWithoutIfd)");
    o.exif_block = None;
    assert!(written_len(&samples, W, H, &o, BUDGET).is_ok());
}

/// `DEC-111` item 4: the shape is checked, the meaning never. Everything here
/// is written, and reads back as given.
#[test]
fn ac5_shape_only_inputs_still_write() {
    type Set = fn(&mut WriteOptions<'static>);
    const M: i32 = i32::MAX;
    let inputs: [(&str, Set); 17] = [
        ("a zero DefaultScale", |o| {
            o.default_scale = Some([r(0, 1), r(0, 1)])
        }),
        ("a BestQualityScale of 0", |o| {
            o.best_quality_scale = Some(r(0, 1))
        }),
        ("a BestQualityScale below 1", |o| {
            o.best_quality_scale = Some(r(1, 2))
        }),
        ("a zero ShadowScale", |o| o.shadow_scale = Some(r(0, 1))),
        ("an AntiAliasStrength of 2", |o| {
            o.anti_alias_strength = Some(r(2, 1))
        }),
        ("an AntiAliasStrength of 0", |o| {
            o.anti_alias_strength = Some(r(0, 1))
        }),
        ("the largest parts", |o| {
            o.default_scale = Some([r(M, 1), r(1, M)])
        }),
        ("a user crop one step below 1", |o| {
            o.default_user_crop = Some([r(M - 1, M), r(M - 1, M), r(M, M), r(M, M)])
        }),
        ("a whole user crop", |o| {
            o.default_user_crop = Some([r(0, 1), r(0, 10000), r(1, 1), r(5584, 5584)])
        }),
        ("an all-zero ID", |o| o.raw_data_unique_id = Some([0; 16])),
        ("a falling table", |o| {
            o.linearization_table = &[65535, 9, 9, 0]
        }),
        ("a two-entry table", |o| o.linearization_table = &[5, 5]),
        ("a three-entry table", |o| {
            o.linearization_table = &[1, 2, 3]
        }),
        ("a zero offset", |o| {
            o.noise_profile = &[NoiseFunction {
                scale: 1.0,
                offset: 0.0,
            }]
        }),
        ("an offset of -0.0", |o| {
            o.noise_profile = &[NoiseFunction {
                scale: 1.0,
                offset: -0.0,
            }]
        }),
        ("no table", |o| o.linearization_table = &[]),
        ("no noise profile", |o| o.noise_profile = &[]),
    ];
    for framing in FRAMINGS {
        for (kind, full) in full_options(framing) {
            for (name, set) in inputs {
                let mut o = full.clone();
                set(&mut o);
                round_trips(&format!("{name}, {kind} at {framing:?}"), &o);
            }
        }
        let [(_, colour), _] = full_options(framing);
        for value in [0, u32::MAX] {
            let mut o = colour.clone();
            o.bayer_green_split = Some(value);
            round_trips(&format!("a BayerGreenSplit of {value}"), &o);
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// AC6 — the develop
// ─────────────────────────────────────────────────────────────────────────────

/// E1 and D1 develop to the same bytes: none of E1's tags is applied.
#[test]
fn ac6_raw_tags_do_not_change_the_develop() {
    let develop = |file: &[u8]| {
        let (sensor, samples) = read_back(file).unwrap();
        let (w, h) = output_dimensions(&sensor).expect("output dimensions");
        let mut out = vec![0u16; (w * h * 3) as usize];
        develop_color_into(&sensor, &samples, &mut out).expect("develops");
        out
    };
    let [e1, ..] = raw_tag_pins();
    let [d1, ..] = cfa::colour_pins();
    let (got, want) = (develop(&cfa::write_pin(&e1)), develop(&cfa::write_pin(&d1)));
    assert!(want.iter().any(|&v| v != 0 && v != u16::MAX));
    assert!(got == want, "E1 develops unlike D1");
}

/// `DEC-077` §2, which the field's docs promise.
#[test]
fn ac6_a_linearization_table_is_refused_by_the_develop() {
    let [_, e2, e3] = raw_tag_pins();
    for (pin, colour) in [(e2, true), (e3, false)] {
        let (mut sensor, samples) = read_back(&cfa::write_pin(&pin)).unwrap();
        assert_eq!(
            sensor.linearization_table.as_deref(),
            Some(pin.options.linearization_table)
        );
        let mut develop = || {
            let (w, h) = output_dimensions(&sensor).expect("output dimensions");
            let mut out = vec![0u16; (w * h) as usize * if colour { 3 } else { 1 }];
            let got = if colour {
                develop_color_into(&sensor, &samples, &mut out)
            } else {
                develop_into(&sensor, &samples, &mut out)
            };
            sensor.linearization_table = None;
            got
        };
        let refused = develop();
        assert!(
            matches!(refused, Err(Error::UnsupportedTag { tag: 50712 })),
            "{}: {refused:?}",
            pin.name
        );
        // The table alone is why: without it the same plane develops.
        let without = develop();
        assert!(without.is_ok(), "{}: {without:?}", pin.name);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// AC10 — determinism
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn ac10_raw_tag_write_is_deterministic() {
    let samples = plane(W, H);
    for framing in FRAMINGS {
        for (name, mut o) in full_options(framing) {
            // An inline table leaves no byte of its entry unwritten.
            for table in [&TABLE[..], &[1, 2], &[1, 2, 3]] {
                o.linearization_table = table;
                let len = written_len(&samples, W, H, &o, BUDGET).unwrap();
                let mut zeros = vec![0x00u8; len];
                let mut ones = vec![0xFFu8; len];
                write_into(&samples, W, H, &o, BUDGET, &mut zeros).unwrap();
                write_into(&samples, W, H, &o, BUDGET, &mut ones).unwrap();
                assert_eq!(zeros, ones, "{name} at {framing:?}");
            }
        }
    }
}
