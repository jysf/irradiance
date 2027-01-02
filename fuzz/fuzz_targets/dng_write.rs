//! Fuzz target for the public DNG writer (`SPEC-061` §8, AGENTS.md §12 bar 2),
//! shipped in the same change as the writer.
//!
//! Each input decodes (`tests/support/dng_write_fuzz.rs`, shared with the seed
//! generator) to a plane of at most 64×64 and every `WriteOptions` field plus
//! the pixel budget. Properties:
//!
//! 1. Nothing panics.
//! 2. `written_len` and `write_into` agree: the same `Ok` length (and then
//!    `write_into` into a buffer of exactly that length succeeds), or the same
//!    `Err`, compared by `Debug`, with `write_into` given a buffer of any
//!    length.
//! 3. On `Ok`, the output parses, `sensor()` succeeds, and `unpack_into`
//!    returns the expected samples: the whole plane at full-sensor framing,
//!    otherwise the active-area cut.
//! 4. On `Ok` with a preview (`SPEC-082`), `previews()` yields exactly one
//!    `Ok` preview whose bytes are the caller's JPEG; without one, none.
//! 5. `SPEC-118`, `DEC-099`: on `Ok`, IFD0's `DNGVersion` and
//!    `DNGBackwardVersion` equal what an independent walk of the opcode
//!    headers (`dng_write_fuzz::version_rule`) gives; on
//!    `Err(UnsupportedOpcodeVersion)`, that walk finds a mandatory opcode
//!    above 1.7.1.0.
//! 6. `SPEC-102`, `DEC-090`: on `Ok`, the CFA description, `ColorMatrix1`,
//!    `AsShotNeutral` and the black levels (integer or exact) read back as the
//!    options gave them, at every framing, and no tag reads as malformed.
//! 7. `SPEC-103`, `DEC-109`: on `Ok`, so do the ten remaining colour tags.
//! 8. `SPEC-104`, `DEC-111`: on `Ok`, each of the nine raw-image tags holds
//!    exactly the option's bytes, and is absent when it was not given
//!    (`DefaultUserCrop` also when the framing is not the standard crop).
//!
//! Run with the rustup shim first on PATH (see `fuzz_targets/ifd.rs`):
//!
//! ```text
//! PATH="$HOME/.cargo/bin:$PATH" ~/.cargo/bin/cargo +nightly fuzz run dng_write \
//!     fuzz/corpus/dng_write fuzz/seeds/dng_write -- -max_total_time=60
//! ```

#![no_main]

use libfuzzer_sys::fuzz_target;

use irradiance::dng::write::{write_into, written_len, Framing};
use irradiance::ifd::{ActiveArea, Container, Rational};
use irradiance::plane::unpack_into;
use irradiance::Error;

#[path = "../../tests/support/dng_write_fuzz.rs"]
mod dng_write_fuzz;

fuzz_target!(|data: &[u8]| {
    let case = dng_write_fuzz::decode(data);
    let owned = case.owned();
    let options = case.options(&owned);
    let (w, h) = (case.width, case.height);
    let budget = usize::from(case.max_pixels);

    let rule = dng_write_fuzz::version_rule([
        options.opcode_list_1,
        options.opcode_list_2,
        options.opcode_list_3,
    ]);

    let len = written_len(&case.samples, w, h, &options, budget);
    let len = match len {
        Err(e) => {
            if let Error::UnsupportedOpcodeVersion { .. } = e {
                assert!(
                    rule.is_some_and(|r| r.too_new),
                    "refused as too new, but the walk gives {rule:?}: {e:?}"
                );
            }
            // The same refusal from write_into, whatever dst holds.
            let mut dst = [0u8; 16];
            let again = write_into(&case.samples, w, h, &options, budget, &mut dst)
                .expect_err("write_into accepted what written_len refused");
            assert_eq!(format!("{e:?}"), format!("{again:?}"));
            let _ = e.kind();
            let _ = e.to_string();
            return;
        }
        Ok(len) => len,
    };

    let mut out = vec![0xA5u8; len];
    write_into(&case.samples, w, h, &options, budget, &mut out)
        .expect("write_into refused what written_len accepted");

    let container = Container::parse(&out).expect("the written file parses");
    let sensor = container.sensor().expect("the written file has a sensor");
    let mut plane = vec![0u16; (sensor.width as usize) * (sensor.height as usize)];
    unpack_into(&sensor, container.byte_order(), &out, &mut plane)
        .expect("the written plane unpacks");

    let whole = ActiveArea {
        top: 0,
        left: 0,
        bottom: h,
        right: w,
    };
    let area = match options.framing {
        Framing::FullSensor => whole,
        _ => options.active_area.unwrap_or(whole),
    };
    let width = w as usize;
    let expected: Vec<u16> = (area.top as usize..area.bottom as usize)
        .flat_map(|row| {
            let start = row * width;
            case.samples[start + area.left as usize..start + area.right as usize]
                .iter()
                .copied()
        })
        .collect();
    assert_eq!(plane, expected, "the written samples read back unchanged");

    let rule = rule.expect("a written file's opcode lists are well-formed");
    assert!(!rule.too_new, "a mandatory opcode above 1.7.1.0 was written");
    let ifd0 = container.ifds().first().expect("IFD0");
    let tag = |t: u16| {
        ifd0.entries()
            .iter()
            .find(|e| e.tag() == t)
            .and_then(|e| container.payload(e).ok())
            .map(<[u8]>::to_vec)
    };
    assert_eq!(
        (tag(50706), tag(50707)),
        (Some(rule.dng_version.to_vec()), Some(rule.backward.to_vec())),
        "the version tags follow DEC-099"
    );

    let rationals = |v: &[Rational]| -> Vec<u8> {
        v.iter()
            .flat_map(|r| [r.num, r.den])
            .flat_map(i32::to_le_bytes)
            .collect()
    };
    let one = |v: Option<Rational>| v.map(|r| rationals(&[r]));
    let table = options.linearization_table;
    let noise = options.noise_profile;
    let user_crop = match options.framing {
        Framing::StandardCrop => options.default_user_crop,
        _ => None,
    };
    for (number, given) in [
        (
            50712,
            (!table.is_empty()).then(|| table.iter().flat_map(|v| v.to_le_bytes()).collect()),
        ),
        (50718, options.default_scale.map(|v| rationals(&v))),
        (
            50733,
            options.bayer_green_split.map(|v| v.to_le_bytes().to_vec()),
        ),
        (50738, one(options.anti_alias_strength)),
        (50739, one(options.shadow_scale)),
        (50780, one(options.best_quality_scale)),
        (50781, options.raw_data_unique_id.map(|v| v.to_vec())),
        (
            51041,
            (!noise.is_empty()).then(|| {
                noise
                    .iter()
                    .flat_map(|n| [n.scale, n.offset])
                    .flat_map(f64::to_le_bytes)
                    .collect()
            }),
        ),
        (51125, user_crop.map(|v| rationals(&v))),
    ] {
        assert_eq!(tag(number), given, "raw-image tag {number}");
    }

    let read_cfa = sensor.color_filter.as_ref().map(|c| {
        (
            c.repeat_dim,
            c.pattern.as_slice(),
            c.plane_color.as_slice(),
            c.layout,
        )
    });
    let given_cfa = options
        .cfa
        .map(|p| (p.repeat_dim.map(u32::from), p.pattern, p.plane_color, 1));
    assert_eq!(read_cfa, given_cfa, "the CFA reads back unchanged");
    assert_eq!(
        sensor.color_matrix_1.as_deref().unwrap_or(&[]),
        options.color_matrix_1
    );
    assert_eq!(
        sensor.as_shot_neutral.as_deref().unwrap_or(&[]),
        options.as_shot_neutral
    );
    for (name, read, given) in [
        ("ColorMatrix2", &sensor.color_matrix_2, options.color_matrix_2),
        (
            "CameraCalibration1",
            &sensor.camera_calibration_1,
            options.camera_calibration_1,
        ),
        (
            "CameraCalibration2",
            &sensor.camera_calibration_2,
            options.camera_calibration_2,
        ),
        ("AnalogBalance", &sensor.analog_balance, options.analog_balance),
        (
            "ForwardMatrix1",
            &sensor.forward_matrix_1,
            options.forward_matrix_1,
        ),
        (
            "ForwardMatrix2",
            &sensor.forward_matrix_2,
            options.forward_matrix_2,
        ),
    ] {
        assert_eq!(read.as_deref().unwrap_or(&[]), given, "{name}");
    }
    assert_eq!(
        (
            sensor.calibration_illuminant_1,
            sensor.calibration_illuminant_2
        ),
        (
            options.calibration_illuminant_1.map(u32::from),
            options.calibration_illuminant_2.map(u32::from)
        ),
        "the illuminants"
    );
    // An empty signature reads back as present and empty, not as absent.
    assert_eq!(
        (
            sensor.camera_calibration_signature.as_deref(),
            sensor.profile_calibration_signature.as_deref()
        ),
        (
            options.camera_calibration_signature.map(str::as_bytes),
            options.profile_calibration_signature.map(str::as_bytes)
        ),
        "the signatures"
    );
    assert_eq!(sensor.black_levels_exact, options.black_level_exact);
    if options.black_level_exact.is_empty() {
        assert_eq!(sensor.black_levels, options.black_level);
    }
    assert!(
        sensor.malformed_tags.is_empty(),
        "malformed: {:?}",
        sensor.malformed_tags
    );

    let previews: Vec<_> = container.previews().collect();
    match options.preview {
        Some(p) => assert!(
            matches!(previews.as_slice(), [Ok(q)] if q.bytes == p.jpeg),
            "the preview reads back byte for byte: {previews:?}"
        ),
        None => assert!(previews.is_empty(), "no preview written: {previews:?}"),
    }
});
