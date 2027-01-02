//! `SPEC-102` tier A — the DNG writer's 2×2 Bayer CFA plane (`DEC-090`)
//! against synthetic, own-work planes (`DEC-003`).
//!
//! - AC2: IFD0 is the mono table plus `DEC-090` item 2's rows, and the version
//!   tags follow `DEC-099`.
//! - AC3: the three pre-registered files, from an independent builder.
//! - AC4: the round trip over every phase, framing and level form.
//! - AC5: every photosite keeps its colour across an odd-origin cut, judged by
//!   `demosaic_into`, with two patched files as the red-proof.
//! - AC6: every new refusal, its kind and its rank; and the writer accepts
//!   exactly the patterns `demosaic_into` accepts.
//! - AC7: `FixBadPixelsConstant` under an odd-origin cut.
//! - AC11: determinism.
//!
//! Nothing is written to the repo.

#[path = "support/dng_write_cfa.rs"]
mod cfa;
#[path = "support/dng_write_oracle.rs"]
mod dng_write_oracle;
#[path = "support/md5.rs"]
mod md5;
#[path = "support/opcode.rs"]
mod opcode;

use cfa::{
    area, cfa_options, crop, margin_area, plane, r, with_value, without_tag, AS_SHOT_NEUTRAL, BGGR,
    BLACK_EXACT, BLACK_LONG, BUDGET, COLOR_MATRIX_1, FRAMINGS, MODEL, PHASES, PLANE_H, PLANE_W,
    RGGB,
};
use dng_write_oracle::{check_round_trip, expected, read_back};
use irradiance::demosaic::demosaic_into;
use irradiance::dng::write::{
    write_into, write_to_vec, written_len, CfaPattern, ExifBlock, Framing, JpegPreview,
    WriteInputError, WriteOptions,
};
use irradiance::ifd::{Cfa, Container, Rational, Sensor};
use irradiance::{Error, ErrorKind};
use opcode::{opcode_list, raw_opcode, single_fix_bad_pixels_constant_list};

const W: u32 = PLANE_W;
const H: u32 = PLANE_H;

fn write(o: &WriteOptions<'_>) -> Vec<u8> {
    write_to_vec(&plane(W, H), W, H, o, BUDGET).unwrap_or_else(|e| panic!("write failed: {e}"))
}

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

fn row(file: &[u8], tag: u16) -> Option<Row> {
    ifd0_entries(file).into_iter().find(|e| e.0 == tag)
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

fn list_1() -> Vec<u8> {
    single_fix_bad_pixels_constant_list(0, 0, 0)
}

// ─────────────────────────────────────────────────────────────────────────────
// AC2 — the tag table and the versions
// ─────────────────────────────────────────────────────────────────────────────

const BYTE: u16 = 1;
const ASCII: u16 = 2;
const SHORT: u16 = 3;
const LONG: u16 = 4;
const RATIONAL: u16 = 5;
const SRATIONAL: u16 = 10;

#[test]
fn ac2_cfa_tags_match_the_table() {
    for framing in FRAMINGS {
        for exact in [false, true] {
            let mut o = cfa_options(&BGGR);
            o.framing = framing;
            o.active_area = Some(margin_area());
            o.default_crop = Some(crop(1, 2, 9, 5));
            o.black_level_repeat_dim = Some([2, 2]);
            if exact {
                o.black_level_exact = &BLACK_EXACT;
            } else {
                o.black_level = &BLACK_LONG;
            }
            o.white_level = 60000;
            let file = write(&o);
            let entries = ifd0_entries(&file);

            // The framing table, restated.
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
                (273, LONG, 1, longs(&[strip])),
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
                if exact {
                    (50714, RATIONAL, 4, rationals(&BLACK_EXACT))
                } else {
                    (50714, LONG, 4, longs(&BLACK_LONG))
                },
                (50717, LONG, 1, longs(&[60000])),
                (50719, LONG, 2, longs(&origin)),
                (50720, LONG, 2, longs(&size)),
                (50721, SRATIONAL, 9, rationals(&COLOR_MATRIX_1)),
                (50728, RATIONAL, 3, rationals(&AS_SHOT_NEUTRAL)),
            ];
            if full {
                want.push((50829, LONG, 4, longs(&[2, 3, 12, 17])));
            }
            assert_eq!(entries, want, "{framing:?} exact {exact}");
        }

        // No AsShotNeutral option, no tag; the matrix stays.
        let mut o = cfa_options(&RGGB);
        o.framing = framing;
        o.as_shot_neutral = &[];
        let file = write(&o);
        assert_eq!(row(&file, 50728), None, "{framing:?}");
        assert!(row(&file, 50721).is_some());

        // Mono with exact levels: BlackLevel RATIONAL, nothing else new.
        let mut o = WriteOptions::default();
        o.unique_camera_model = Some(MODEL);
        o.framing = framing;
        o.black_level_exact = &BLACK_EXACT[..1];
        let file = write(&o);
        assert_eq!(
            row(&file, 50714),
            Some((50714, RATIONAL, 1, rationals(&BLACK_EXACT[..1])))
        );
        assert_eq!(row(&file, 262), Some((262, SHORT, 1, shorts(&[34892]))));
        for tag in [33421, 33422, 50710, 50711, 50721, 50728] {
            assert_eq!(row(&file, tag), None, "mono {framing:?} tag {tag}");
        }
    }
    assert_eq!(CfaPattern::new([2, 2], &RGGB).plane_color, [0, 1, 2]);
}

/// Every tag the writer can emit at once, so each CFA tag sits between its
/// real neighbours (`XMLPacket`, `Copyright`, `LocalizedCameraModel`,
/// `BaselineExposure`): TIFF 6.0 §2 wants the entries in ascending order. The
/// pinned files carry none of those neighbours, so they cannot show it.
#[test]
fn ac2_every_tag_at_once_stays_in_ascending_order() {
    let (l1, l2) = (list_1(), opcode_list(&[]));
    let block = [0u8; 12];
    let mut exif = ExifBlock::default();
    exif.bytes = &block;
    exif.exif_ifd = Some(0);
    exif.gps_ifd = Some(6);
    let mut preview = JpegPreview::default();
    preview.jpeg = &[0xFF, 0xD8, 0xFF, 0xD9];
    (preview.width, preview.height) = (8, 8);
    let masked = [area(0, 0, 2, 20)];

    let mut o = cfa_options(&RGGB);
    o.framing = Framing::FullSensor;
    o.active_area = Some(margin_area());
    o.masked_areas = &masked;
    o.black_level_repeat_dim = Some([2, 2]);
    o.black_level_exact = &BLACK_EXACT;
    o.opcode_list_1 = Some(&l1);
    o.opcode_list_2 = Some(&l2);
    o.opcode_list_3 = Some(&l2);
    o.exif_block = Some(exif);
    o.xmp = Some(b"<x/>");
    o.make = Some("a");
    o.model = Some("b");
    o.software = Some("c");
    o.date_time = Some("2026:12:31 10:00:00");
    o.artist = Some("d");
    o.copyright = Some("e");
    o.localized_camera_model = Some("f");
    o.camera_serial_number = Some("g");
    o.baseline_exposure = Some(r(-1, 2));
    o.baseline_noise = Some(r(1, 1));
    o.baseline_sharpness = Some(r(1, 1));
    o.linear_response_limit = Some(r(1, 1));
    o.preview = Some(preview);
    cfa::set_full_colour(&mut o);
    cfa::set_raw_tags(&mut o);
    o.bayer_green_split = Some(500);
    let tags: Vec<u16> = ifd0_entries(&write(&o)).iter().map(|e| e.0).collect();
    // FullSensor has every tag but DefaultUserCrop (51125).
    assert_eq!(
        tags,
        [
            254, 256, 257, 258, 259, 262, 271, 272, 273, 274, 277, 278, 279, 284, 305, 306, 315,
            330, 700, 33421, 33422, 33432, 34665, 34853, 50706, 50707, 50708, 50709, 50710, 50711,
            50712, 50713, 50714, 50717, 50718, 50719, 50720, 50721, 50722, 50723, 50724, 50727,
            50728, 50730, 50731, 50732, 50733, 50734, 50735, 50738, 50739, 50778, 50779, 50780,
            50781, 50829, 50830, 50931, 50932, 50964, 50965, 51008, 51009, 51022, 51041
        ]
    );
    assert!(tags.is_sorted());

    // StandardCrop has DefaultUserCrop, and neither margin tag.
    o.framing = Framing::StandardCrop;
    o.masked_areas = &[];
    // The list-1 opcode has a Bayer phase an odd origin would shift.
    o.active_area = Some(area(2, 4, 12, 18));
    let cropped: Vec<u16> = ifd0_entries(&write(&o)).iter().map(|e| e.0).collect();
    let mut want: Vec<u16> = tags
        .into_iter()
        .filter(|t| ![50829, 50830].contains(t))
        .collect();
    want.push(51125);
    assert_eq!(cropped, want);
    assert!(cropped.is_sorted());
}

/// `DEC-099`'s rule with a CFA: literals from DNG 1.7.1.0 Appendix A issue 7.
#[test]
fn ac2_cfa_write_follows_the_version_rule() {
    let list = |version: u32, flags: u32| opcode_list(&[raw_opcode(99, version, flags, &[0; 4])]);
    type V = [u8; 4];
    let cases: [(&str, Option<Vec<u8>>, V, V); 4] = [
        ("no list", None, [1, 4, 0, 0], [1, 1, 0, 0]),
        (
            "mandatory 1.3",
            Some(list(0x0103_0000, 0)),
            [1, 4, 0, 0],
            [1, 3, 0, 0],
        ),
        (
            "mandatory 1.6",
            Some(list(0x0106_0000, 0)),
            [1, 6, 0, 0],
            [1, 6, 0, 0],
        ),
        (
            "optional 1.6",
            Some(list(0x0106_0000, 1)),
            [1, 4, 0, 0],
            [1, 3, 0, 0],
        ),
    ];
    for framing in FRAMINGS {
        for (name, list_3, version, backward) in &cases {
            let mut o = cfa_options(&RGGB);
            o.framing = framing;
            o.active_area = Some(margin_area());
            o.opcode_list_3 = list_3.as_deref();
            let file = write(&o);
            assert_eq!(row(&file, 262), Some((262, SHORT, 1, shorts(&[32803]))));
            assert_eq!(
                (row(&file, 50706), row(&file, 50707)),
                (
                    Some((50706, BYTE, 4, version.to_vec())),
                    Some((50707, BYTE, 4, backward.to_vec()))
                ),
                "{name} at {framing:?}: (DNGVersion, DNGBackwardVersion)"
            );
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// AC3 — the pre-registered bytes
// ─────────────────────────────────────────────────────────────────────────────

/// The pins come from a builder outside this crate. A miss is reported, never
/// fixed by editing the pin.
#[test]
fn ac3_pre_registered_cfa_bytes() {
    let mut missed = Vec::new();
    for pin in cfa::pins() {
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
fn ac4_round_trip_every_phase_framing_and_level_form() {
    let samples = plane(W, H);
    let l1 = list_1();
    let l2 = opcode_list(&[raw_opcode(99, 0x0103_0000, 1, &[1, 2, 3, 4, 5])]);
    let l3 = opcode_list(&[raw_opcode(98, 0x0103_0000, 1, &[6, 7])]);
    let mut cases = 0;
    for pattern in &PHASES {
        for framing in FRAMINGS {
            for active in [None, Some(margin_area())] {
                for level in ["long 1x1", "long 2x2", "rational 2x2"] {
                    for neutral in [false, true] {
                        for lists in [false, true] {
                            if lists && framing != Framing::FullSensor {
                                continue;
                            }
                            let mut o = cfa_options(pattern);
                            o.framing = framing;
                            o.active_area = active;
                            o.default_crop = Some(crop(1, 2, 9, 5));
                            o.orientation = 6;
                            o.white_level = 60000;
                            match level {
                                "long 1x1" => o.black_level = &BLACK_LONG[..1],
                                "long 2x2" => {
                                    o.black_level_repeat_dim = Some([2, 2]);
                                    o.black_level = &BLACK_LONG;
                                }
                                _ => {
                                    o.black_level_repeat_dim = Some([2, 2]);
                                    o.black_level_exact = &BLACK_EXACT;
                                }
                            }
                            if !neutral {
                                o.as_shot_neutral = &[];
                            }
                            if lists {
                                o.opcode_list_1 = Some(&l1);
                                o.opcode_list_2 = Some(&l2);
                                o.opcode_list_3 = Some(&l3);
                            }
                            let want = expected(&samples, W, H, &o);
                            if let Err(bad) = check_round_trip(&write(&o), &want) {
                                panic!(
                                    "{pattern:?} {framing:?} active {active:?} {level} \
                                     neutral {neutral} lists {lists}: {bad:#?}"
                                );
                            }
                            cases += 1;
                        }
                    }
                }
            }
        }
    }
    // 4 phases x 2 areas x 3 levels x 2 neutrals x (3 framings + the lists).
    assert_eq!(cases, 4 * 2 * 3 * 2 * 4);
}

// ─────────────────────────────────────────────────────────────────────────────
// AC5 — the phase
// ─────────────────────────────────────────────────────────────────────────────

const R: u16 = 1000;
const G: u16 = 2000;
const B: u16 = 3000;

/// The distinct RGB triples `demosaic_into` gives over the active area.
fn active_triples(file: &[u8]) -> Vec<[u16; 3]> {
    let (sensor, mosaic) = read_back(file).expect("reads back");
    let mut rgb = vec![0u16; mosaic.len() * 3];
    demosaic_into(&sensor, &mosaic, &mut rgb).expect("demosaics");
    let a = sensor
        .active_area
        .unwrap_or(area(0, 0, sensor.height, sensor.width));
    let mut seen = Vec::new();
    for y in a.top..a.bottom {
        for x in a.left..a.right {
            let at = (y * sensor.width + x) as usize * 3;
            let triple = [rgb[at], rgb[at + 1], rgb[at + 2]];
            if !seen.contains(&triple) {
                seen.push(triple);
            }
        }
    }
    seen
}

#[test]
fn ac5_phase_survives_an_odd_origin_cut() {
    // RGGB from the active area's origin (1, 1), margin included, each channel
    // constant, so the right triple is exact at every pixel.
    let active = area(1, 1, 13, 19);
    let mosaic: Vec<u16> = (0..H)
        .flat_map(|y| (0..W).map(move |x| (y, x)))
        .map(|(y, x)| match ((y + 1) % 2, (x + 1) % 2) {
            (0, 0) => R,
            (1, 1) => B,
            _ => G,
        })
        .collect();
    let write_at = |framing: Framing| {
        let mut o = cfa_options(&RGGB);
        o.framing = framing;
        o.active_area = Some(active);
        write_to_vec(&mosaic, W, H, &o, BUDGET).unwrap()
    };
    // The negative control first: every written file keeps every colour.
    for framing in FRAMINGS {
        assert_eq!(
            active_triples(&write_at(framing)),
            [[R, G, B]],
            "{framing:?}"
        );
    }

    // Red-proof: the two ways to lose the phase swap red and blue everywhere.
    let rephased = with_value(&write_at(Framing::FullActiveArea), 33422, &BGGR);
    assert_eq!(active_triples(&rephased), [[B, G, R]], "re-phased pattern");
    let no_area = without_tag(&write_at(Framing::FullSensor), 50829);
    assert_eq!(read_back(&no_area).unwrap().0.active_area, None);
    assert_eq!(active_triples(&no_area), [[B, G, R]], "ActiveArea dropped");
}

// ─────────────────────────────────────────────────────────────────────────────
// AC6 — refusals, their order, and the pairing with the develop
// ─────────────────────────────────────────────────────────────────────────────

/// All three entry points give `want`, compared by `Debug`.
fn assert_refused(name: &str, o: &WriteOptions<'_>, want: &Error) {
    let samples = plane(W, H);
    let from_len = written_len(&samples, W, H, o, BUDGET).expect_err(name);
    let from_write = write_into(&samples, W, H, o, BUDGET, &mut [0; 64]).expect_err(name);
    let from_vec = write_to_vec(&samples, W, H, o, BUDGET).expect_err(name);
    for got in [&from_len, &from_write, &from_vec] {
        assert_eq!(format!("{got:?}"), format!("{want:?}"), "{name}");
        assert_eq!(got.kind(), want.kind(), "{name}");
        assert!(!got.to_string().is_empty(), "{name}");
    }
}

fn reason(r: WriteInputError) -> Error {
    Error::InvalidWriteInput(r)
}

fn pattern<'a>(repeat_dim: [u16; 2], pattern: &'a [u8], plane_color: &'a [u8]) -> CfaPattern<'a> {
    let mut p = CfaPattern::new(repeat_dim, pattern);
    p.plane_color = plane_color;
    p
}

fn unsupported(repeat_dim: [u16; 2], colors: usize) -> Error {
    Error::UnsupportedCfaForWriting { repeat_dim, colors }
}

#[test]
fn ac6_every_new_refusal_is_typed() {
    use WriteInputError as E;
    let rgb: &[u8] = &[0, 1, 2];
    let bad = |field| reason(E::RationalInvalid { field });
    let mut n = 0;
    let mut check = |name: &str, o: &WriteOptions<'_>, want: Error, kind: ErrorKind| {
        assert_refused(name, o, &want);
        assert_eq!(want.kind(), kind, "{name}");
        n += 1;
    };
    let caller = ErrorKind::CallerError;

    // The CFA description.
    let long_pattern = [0u8; 16];
    let cases: [(&str, CfaPattern<'_>, Error, ErrorKind); 17] = [
        (
            "zero rows",
            pattern([0, 2], &[], rgb),
            reason(E::CfaRepeatDimInvalid),
            caller,
        ),
        (
            "zero cols",
            pattern([2, 0], &[], rgb),
            reason(E::CfaRepeatDimInvalid),
            caller,
        ),
        (
            "short pattern",
            pattern([2, 2], &[0, 1, 1], rgb),
            reason(E::CfaPatternCount {
                expected: 4,
                actual: 3,
            }),
            caller,
        ),
        (
            "long pattern",
            pattern([2, 2], &[0, 1, 1, 2, 0], rgb),
            reason(E::CfaPatternCount {
                expected: 4,
                actual: 5,
            }),
            caller,
        ),
        (
            "huge repeat",
            pattern([65535, 65535], &RGGB, rgb),
            reason(E::CfaPatternCount {
                expected: 65535 * 65535,
                actual: 4,
            }),
            caller,
        ),
        (
            "no plane colours",
            pattern([2, 2], &RGGB, &[]),
            reason(E::CfaPlaneColorInvalid),
            caller,
        ),
        (
            "plane colour 7",
            pattern([2, 2], &RGGB, &[0, 1, 2, 7]),
            reason(E::CfaPlaneColorInvalid),
            caller,
        ),
        (
            "repeated plane colour",
            pattern([2, 2], &RGGB, &[0, 1, 2, 0]),
            reason(E::CfaPlaneColorInvalid),
            caller,
        ),
        (
            "colour not in the planes",
            pattern([2, 2], &[0, 3, 1, 3], rgb),
            reason(E::CfaPatternColorInvalid { index: 1 }),
            caller,
        ),
        (
            "no diagonal greens",
            pattern([2, 2], &[0, 0, 1, 2], rgb),
            unsupported([2, 2], 3),
            ErrorKind::Unsupported,
        ),
        (
            "greens in a column",
            pattern([2, 2], &[0, 1, 2, 1], rgb),
            unsupported([2, 2], 3),
            ErrorKind::Unsupported,
        ),
        (
            "greens in a row",
            pattern([2, 2], &[1, 1, 0, 2], rgb),
            unsupported([2, 2], 3),
            ErrorKind::Unsupported,
        ),
        (
            "4x4",
            pattern([4, 4], &long_pattern, rgb),
            unsupported([4, 4], 3),
            ErrorKind::Unsupported,
        ),
        (
            "1x4 holding a Bayer quad",
            pattern([1, 4], &RGGB, rgb),
            unsupported([1, 4], 3),
            ErrorKind::Unsupported,
        ),
        (
            "four colours, plane colour 6 valid",
            pattern([2, 2], &[0, 1, 6, 2], &[0, 1, 2, 6]),
            unsupported([2, 2], 4),
            ErrorKind::Unsupported,
        ),
        (
            "Bayer over four planes",
            pattern([2, 2], &RGGB, &[0, 1, 2, 3]),
            unsupported([2, 2], 4),
            ErrorKind::Unsupported,
        ),
        (
            "Bayer over permuted planes",
            pattern([2, 2], &RGGB, &[2, 1, 0]),
            unsupported([2, 2], 3),
            ErrorKind::Unsupported,
        ),
    ];
    for (name, p, want, kind) in cases {
        let mut o = cfa_options(&RGGB);
        o.cfa = Some(p);
        check(name, &o, want, kind);
    }

    // The levels, mono and CFA alike.
    let with = |f: &dyn Fn(&mut WriteOptions<'static>)| {
        let mut mono = WriteOptions::default();
        mono.unique_camera_model = Some(MODEL);
        let mut colour = mono.clone();
        colour.cfa = Some(CfaPattern::new([2, 2], &RGGB));
        colour.color_matrix_1 = &COLOR_MATRIX_1;
        f(&mut mono);
        f(&mut colour);
        [mono, colour]
    };
    for o in with(&|o| {
        o.black_level = &BLACK_LONG[..1];
        o.black_level_exact = &BLACK_EXACT[..1];
    }) {
        check(
            "both level forms",
            &o,
            reason(E::BlackLevelBothForms),
            caller,
        );
    }
    for o in with(&|o| o.black_level_exact = &BLACK_EXACT[..2]) {
        let want = reason(E::BlackLevelCount {
            expected: 1,
            actual: 2,
        });
        check("exact count, no repeat", &o, want, caller);
    }
    for o in with(&|o| {
        o.black_level_repeat_dim = Some([2, 2]);
        o.black_level_exact = &BLACK_EXACT[..3];
    }) {
        let want = reason(E::BlackLevelCount {
            expected: 4,
            actual: 3,
        });
        check("exact count, 2x2", &o, want, caller);
    }
    const BAD_BLACKS: [[Rational; 1]; 4] = [[r(1, 0)], [r(-1, 1)], [r(1, -1)], [r(-1, -1)]];
    for black in &BAD_BLACKS {
        for o in with(&|o| o.black_level_exact = black) {
            check("exact value", &o, bad("BlackLevel"), caller);
        }
    }

    // The colour tags without a CFA.
    let mut o = WriteOptions::default();
    o.unique_camera_model = Some(MODEL);
    o.as_shot_neutral = &AS_SHOT_NEUTRAL;
    let without = |field| reason(E::ColorTagWithoutCfa { field });
    check("neutral, mono", &o, without("AsShotNeutral"), caller);
    o.color_matrix_1 = &COLOR_MATRIX_1;
    check("both, mono", &o, without("ColorMatrix1"), caller);
    o.as_shot_neutral = &[];
    check("matrix, mono", &o, without("ColorMatrix1"), caller);

    // The colour tags with one.
    let mut o = cfa_options(&RGGB);
    o.color_matrix_1 = &[];
    check("no matrix", &o, reason(E::MissingColorMatrix), caller);
    let count = |field, expected, actual| {
        reason(E::ColorTagCount {
            field,
            expected,
            actual,
        })
    };
    o.color_matrix_1 = &COLOR_MATRIX_1[..8];
    check("matrix of 8", &o, count("ColorMatrix1", 9, 8), caller);
    let mut matrix = COLOR_MATRIX_1;
    matrix[8].den = 0;
    let mut o = cfa_options(&RGGB);
    o.color_matrix_1 = &matrix;
    check("matrix zero den", &o, bad("ColorMatrix1"), caller);
    let mut o = cfa_options(&RGGB);
    o.as_shot_neutral = &AS_SHOT_NEUTRAL[..2];
    check("neutral of 2", &o, count("AsShotNeutral", 3, 2), caller);
    for last in [r(0, 1), r(1, 0), r(-1, 2), r(1, -2), r(-1, -2)] {
        let neutral = [AS_SHOT_NEUTRAL[0], AS_SHOT_NEUTRAL[1], last];
        let mut o = cfa_options(&RGGB);
        o.as_shot_neutral = &neutral;
        check("neutral value", &o, bad("AsShotNeutral"), caller);
    }
    // 17 CFA + 7 level cases, each mono and CFA + 3 mono tags + 9 colour tags.
    assert_eq!(n, 17 + 14 + 3 + 9);

    // The boundaries that pass: a black of 0, a negative matrix denominator
    // (SRATIONAL takes any sign, DEC-078 §7 refuses only 0).
    let mut matrix = COLOR_MATRIX_1;
    matrix[0] = r(-8, -10);
    let mut o = cfa_options(&RGGB);
    o.color_matrix_1 = &matrix;
    const ZERO: [Rational; 1] = [r(0, 1)];
    o.black_level_exact = &ZERO;
    let want = expected(&plane(W, H), W, H, &o);
    check_round_trip(&write(&o), &want).unwrap_or_else(|b| panic!("{b:#?}"));
}

/// Each step holds the fault it names AND every later one, so the reported
/// refusal is the earliest. Fixing it exposes the next.
#[test]
fn ac6_new_checks_run_in_order() {
    let samples = plane(W, H);
    const BAD_EXACT_3: [Rational; 3] = [r(1, 1), r(-1, 1), r(1, 1)];
    const BAD_EXACT_4: [Rational; 4] = [r(1, 1), r(-1, 1), r(1, 1), r(1, 1)];
    const MATRIX_8: [Rational; 8] = [r(1, 0); 8];
    const MATRIX_9: [Rational; 9] = [r(1, 0); 9];
    const NEUTRAL_2: [Rational; 2] = [r(0, 1); 2];
    const NEUTRAL_3: [Rational; 3] = [r(0, 1); 3];
    let mut o = WriteOptions::default();
    // After every new check: orientation 0 and no model.
    o.orientation = 0;
    o.black_level_repeat_dim = Some([0, 2]);
    o.black_level = &BLACK_LONG[..2];
    o.black_level_exact = &BAD_EXACT_3;
    o.cfa = Some(pattern([0, 2], &[9, 1, 1], &[0, 1, 1]));
    o.as_shot_neutral = &NEUTRAL_2;
    // An active area whose bottom is above its top ranks before all of them.
    o.active_area = Some(area(9, 0, 3, 1));
    type Fix = fn(&mut WriteOptions<'_>);
    let steps: [(Fix, &str); 17] = [
        (|_| {}, "ActiveAreaInvalid"),
        (|o| o.active_area = None, "BlackLevelRepeatDimInvalid"),
        (
            |o| o.black_level_repeat_dim = Some([2, 2]),
            "BlackLevelBothForms",
        ),
        (
            |o| o.black_level = &[],
            "BlackLevelCount { expected: 4, actual: 3 }",
        ),
        (
            |o| o.black_level_exact = &BAD_EXACT_4,
            "RationalInvalid { field: \"BlackLevel\" }",
        ),
        (
            |o| o.black_level_exact = &BLACK_EXACT,
            "CfaRepeatDimInvalid",
        ),
        (
            |o| o.cfa = Some(pattern([2, 2], &[9, 1, 1], &[0, 1, 1])),
            "CfaPatternCount { expected: 4, actual: 3 }",
        ),
        (
            |o| o.cfa = Some(pattern([2, 2], &[9, 1, 1, 3], &[0, 1, 1])),
            "CfaPlaneColorInvalid",
        ),
        (
            |o| o.cfa = Some(pattern([2, 2], &[9, 1, 1, 3], &[0, 1, 2, 3])),
            "CfaPatternColorInvalid { index: 0 }",
        ),
        (
            |o| o.cfa = Some(pattern([2, 2], &[0, 1, 1, 3], &[0, 1, 2, 3])),
            "UnsupportedCfaForWriting { repeat_dim: [2, 2], colors: 4 }",
        ),
        (
            |o| o.cfa = Some(CfaPattern::new([2, 2], &RGGB)),
            "MissingColorMatrix",
        ),
        (
            |o| o.color_matrix_1 = &MATRIX_8,
            "ColorTagCount { field: \"ColorMatrix1\", expected: 9, actual: 8 }",
        ),
        (
            |o| o.color_matrix_1 = &MATRIX_9,
            "RationalInvalid { field: \"ColorMatrix1\" }",
        ),
        (
            |o| o.color_matrix_1 = &COLOR_MATRIX_1,
            "ColorTagCount { field: \"AsShotNeutral\", expected: 3, actual: 2 }",
        ),
        (
            |o| o.as_shot_neutral = &NEUTRAL_3,
            "RationalInvalid { field: \"AsShotNeutral\" }",
        ),
        (
            |o| o.as_shot_neutral = &AS_SHOT_NEUTRAL,
            "OrientationInvalid",
        ),
        (|o| o.orientation = 1, "MissingUniqueCameraModel"),
    ];
    for (fix, want) in steps {
        fix(&mut o);
        let err = written_len(&samples, W, H, &o, BUDGET).unwrap_err();
        assert!(
            format!("{err:?}").contains(want),
            "want {want}, got {err:?}"
        );
        let again = write_into(&samples, W, H, &o, BUDGET, &mut []).unwrap_err();
        assert_eq!(format!("{err:?}"), format!("{again:?}"));
    }
    o.unique_camera_model = Some(MODEL);
    assert!(written_len(&samples, W, H, &o, BUDGET).is_ok());

    // Without a CFA: the levels, then the colour tags, then the orientation.
    let mut o = WriteOptions::default();
    o.unique_camera_model = Some(MODEL);
    o.orientation = 0;
    o.color_matrix_1 = &COLOR_MATRIX_1;
    o.black_level_exact = &BAD_EXACT_4[1..2];
    let levels = reason(WriteInputError::RationalInvalid {
        field: "BlackLevel",
    });
    assert_refused("levels first", &o, &levels);
    o.black_level_exact = &[];
    let tag = reason(WriteInputError::ColorTagWithoutCfa {
        field: "ColorMatrix1",
    });
    assert_refused("then the colour tag", &o, &tag);
    o.color_matrix_1 = &[];
    let orientation = reason(WriteInputError::OrientationInvalid { value: 0 });
    assert_refused("then the orientation", &o, &orientation);
}

/// The writer restates `BayerPhase::from_cfa`'s rule instead of calling it;
/// this ties the two together.
#[test]
fn ac6_writer_accepts_what_demosaic_accepts() {
    let samples = plane(W, H);
    let mut rgb = vec![0u16; samples.len() * 3];
    let (mut accepted, mut cases) = (0, 0);
    for code in 0..81u8 {
        let quad = [code / 27, code / 9 % 3, code / 3 % 3, code % 3];
        for plane_color in [[0u8, 1, 2], [2, 1, 0], [0, 1, 1]] {
            let mut sensor = Sensor::test_fixture();
            (sensor.width, sensor.height) = (W, H);
            sensor.photometric = 32803;
            let mut filter = Cfa::test_fixture();
            filter.pattern = quad.to_vec();
            filter.plane_color = plane_color.to_vec();
            sensor.color_filter = Some(filter);
            let developed = demosaic_into(&sensor, &samples, &mut rgb);

            let mut o = cfa_options(&quad);
            o.cfa = Some(pattern([2, 2], &quad, &plane_color));
            let written = written_len(&samples, W, H, &o, BUDGET);

            let name = format!("{quad:?} over {plane_color:?}");
            assert_eq!(
                written.is_ok(),
                developed.is_ok(),
                "{name}: writer {written:?}, demosaic {developed:?}"
            );
            match written {
                Ok(_) => accepted += 1,
                Err(e) => {
                    // A repeated plane colour is not DNG; the rest is.
                    let kind = if plane_color == [0, 1, 1] {
                        ErrorKind::CallerError
                    } else {
                        ErrorKind::Unsupported
                    };
                    assert_eq!(e.kind(), kind, "{name}: {e:?}");
                }
            }
            cases += 1;
        }
    }
    assert_eq!((accepted, cases), (4, 243), "the four Bayer phases");
}

// ─────────────────────────────────────────────────────────────────────────────
// AC7 — FixBadPixelsConstant under an odd-origin cut
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn ac7_fix_bad_pixels_under_an_odd_origin_cut() {
    let l1 = list_1();
    // Odd in one axis each, odd in both, even in both, and no area at all.
    let origins = [
        (Some((2, 3)), true),
        (Some((3, 2)), true),
        (Some((3, 3)), true),
        (Some((2, 2)), false),
        (None, false),
    ];
    for framing in FRAMINGS {
        for (origin, odd) in origins {
            let mut o = cfa_options(&RGGB);
            o.framing = framing;
            o.active_area = origin.map(|(top, left)| area(top, left, 12, 17));
            o.opcode_list_1 = Some(&l1);
            let name = format!("{framing:?} origin {origin:?}");
            if odd && framing != Framing::FullSensor {
                let want = Error::UnsupportedOpcodeForFraming {
                    list: 1,
                    opcode_id: 4,
                    framing,
                };
                assert_refused(&name, &o, &want);
                assert_eq!(want.kind(), ErrorKind::Unsupported);
            } else {
                let want = expected(&plane(W, H), W, H, &o);
                check_round_trip(&write(&o), &want).unwrap_or_else(|b| panic!("{name}: {b:#?}"));
            }
            // The same mono write is DEC-075 §5's, unchanged.
            o.cfa = None;
            o.color_matrix_1 = &[];
            o.as_shot_neutral = &[];
            let want = expected(&plane(W, H), W, H, &o);
            check_round_trip(&write(&o), &want).unwrap_or_else(|b| panic!("mono {name}: {b:#?}"));
        }
    }
}

#[test]
fn ac7_older_opcode_checks_win_at_an_odd_origin() {
    let l1 = list_1();
    let too_new = opcode_list(&[raw_opcode(4, 0x0108_0000, 0, &[0; 8])]);
    for framing in [Framing::FullActiveArea, Framing::StandardCrop] {
        let mut o = cfa_options(&RGGB);
        o.framing = framing;
        o.active_area = Some(margin_area());
        o.opcode_list_1 = Some(&l1);
        o.opcode_list_3 = Some(&[0xFF]);
        let want = reason(WriteInputError::MalformedOpcodeList { list: 3 });
        assert_refused("the walk first", &o, &want);

        o.opcode_list_3 = None;
        o.opcode_list_1 = Some(&too_new);
        let want = Error::UnsupportedOpcodeVersion {
            id: 4,
            version: 0x0108_0000,
        };
        assert_refused("then the version ceiling", &o, &want);
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// AC11 — determinism
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn ac11_cfa_write_is_deterministic() {
    let samples = plane(W, H);
    for framing in FRAMINGS {
        let mut o = cfa_options(&BGGR);
        o.framing = framing;
        o.active_area = Some(margin_area());
        o.black_level_repeat_dim = Some([2, 2]);
        o.black_level_exact = &BLACK_EXACT;
        // With its NUL the model is 9 bytes, and the packet is 5: two pads.
        o.unique_camera_model = Some("evenlen!");
        o.xmp = Some(b"<x/>\n");
        let len = written_len(&samples, W, H, &o, BUDGET).unwrap();
        let mut zeros = vec![0x00u8; len];
        let mut ones = vec![0xFFu8; len];
        write_into(&samples, W, H, &o, BUDGET, &mut zeros).unwrap();
        write_into(&samples, W, H, &o, BUDGET, &mut ones).unwrap();
        assert_eq!(zeros, ones, "{framing:?}");
    }
}
