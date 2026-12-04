//! `SPEC-120` (`DEC-101`) — the mono develop's warp is written straight into
//! `dst` through the crop and orientation map, with no second `ActiveArea`
//! buffer and no gather; with `FixBadPixelsConstant` it reads the fixed plane
//! copy in place, normalised where it lies.
//!
//! Two oracles, both tier A (synthetic sensors, no corpus):
//!
//! - **Pins taken on `main` `426aa93`** before any `SPEC-120` change: one
//!   running FNV-1a digest per fixture, case and levels mode, folded over every
//!   options value (both framings, the eight orientations, orientation applied
//!   or not, `warp_alpha` 1 and 0.5, two warps) and over both entries
//!   (`develop_with_into`, and `develop_with_scratch_into` on garbage scratch of
//!   exactly `scratch_len`). A refusal is folded in as its `Debug` text, so a
//!   changed refusal moves the pin too.
//! - **The new `scratch_len`**: `P` with the fix (warp or not), `A` with the
//!   warp alone, `0` with neither (`DEC-101` item 3). Red on `main`, where the
//!   warp cases are `P + A` and `2A`.

#[path = "support/opcode.rs"]
mod opcode_support;

use irradiance::develop::{
    develop_with_into, develop_with_scratch_into, output_dimensions_with, scratch_len, BlackLevels,
    DevelopOptions, Framing,
};
use irradiance::ifd::{ActiveArea, DefaultCropOrigin, DefaultCropSize, Sensor};

/// L1021223's `kr`, centred (`tests/develop_scratch.rs`): passes `DEC-059`
/// §3's bounds rule at every α, so it develops under both framings.
const Q2M_KR: [f64; 4] = [
    0.999_251_106,
    -0.061_376_512_877_263_58,
    -0.093_915_541_393_360_16,
    0.055_882_009_215_291_75,
];

/// A strong barrel, off-centre: refused under `FullActiveArea` at some α
/// (the refusal is pinned), and samples the clamped edges under
/// `StandardCrop`.
const BARREL_KR: [f64; 4] = [1.0, 0.21, -0.05, 0.013];

const FNV_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

fn fold(mut h: u64, bytes: impl IntoIterator<Item = u8>) -> u64 {
    for b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(FNV_PRIME);
    }
    h
}

/// The fixtures: a plane with an `ActiveArea` inset from every edge (so a
/// row offset or a stride of `aw` instead of `W` reads the border), a
/// `DefaultCrop` at odd origins, and the degenerate `ActiveArea`s.
#[derive(Debug, Clone, Copy)]
struct Fixture {
    name: &'static str,
    width: u32,
    height: u32,
    /// `(top, left, bottom, right)`.
    active: (u32, u32, u32, u32),
    /// `(x, y, width, height)`, inside the `ActiveArea`.
    crop: Option<(u32, u32, u32, u32)>,
}

const FIXTURES: [Fixture; 4] = [
    Fixture {
        name: "bordered 10x8",
        width: 10,
        height: 8,
        active: (1, 2, 7, 9),
        crop: Some((1, 1, 4, 3)),
    },
    Fixture {
        name: "odd 37x29",
        width: 37,
        height: 29,
        active: (2, 3, 27, 34),
        crop: Some((3, 1, 26, 21)),
    },
    Fixture {
        name: "one column 6x9",
        width: 6,
        height: 9,
        active: (1, 2, 8, 3),
        crop: None,
    },
    Fixture {
        name: "one pixel 5x5",
        width: 5,
        height: 5,
        active: (2, 2, 3, 3),
        crop: None,
    },
];

#[derive(Debug, Clone, Copy, PartialEq)]
enum Case {
    /// A non-identity warp alone: the normalised `ActiveArea` in scratch.
    WarpOnly,
    /// `FixBadPixelsConstant` and the warp: the fixed plane copy, normalised
    /// in place.
    FixAndWarp,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Levels {
    /// One black and white.
    Uniform,
    /// A 2x2 `BlackLevel` pattern under `BlackLevels::PerPosition`.
    Pattern,
    /// The uniform levels and one `GainMap` over the `ActiveArea`.
    Gain,
}

fn sensor(f: Fixture, case: Case, levels: Levels, kr: [f64; 4], centre: (f64, f64)) -> Sensor {
    let mut s = Sensor::test_fixture();
    s.width = f.width;
    s.height = f.height;
    s.bits_per_sample = 16;
    s.black_level = Some(64);
    s.white_level = Some(60_000);
    s.white_levels = vec![60_000];
    let (top, left, bottom, right) = f.active;
    s.active_area = Some(ActiveArea {
        top,
        left,
        bottom,
        right,
    });
    if let Some((x, y, w, h)) = f.crop {
        s.default_crop_origin = Some(DefaultCropOrigin { x, y });
        s.default_crop_size = Some(DefaultCropSize {
            width: w,
            height: h,
        });
    }
    if levels == Levels::Pattern {
        s.black_level = Some(60);
        s.black_levels = vec![60, 64, 62, 66];
        s.black_level_repeat_dim = Some([2, 2]);
    }
    if levels == Levels::Gain {
        let (aw, ah) = (right - left, bottom - top);
        let params = opcode_support::gain_map_params(
            [0, 0, ah, aw, 0, 1, 1, 1, 2, 2],
            [1.0, 1.0, 0.0, 0.0],
            1,
            &[1.5, 0.75, 1.25, 2.0],
        );
        s.opcode_list_2 = Some(opcode_support::opcode_list(&[opcode_support::raw_opcode(
            9,
            0x0103_0000,
            0,
            &params,
        )]));
        s.opcode_lists[1] = true;
    }
    if case == Case::FixAndWarp {
        s.opcode_list_1 = Some(opcode_support::single_fix_bad_pixels_constant_list(0, 0, 0));
        s.opcode_lists[0] = true;
    }
    s.opcode_list_3 = Some(opcode_support::single_warp_rectilinear_list(
        kr,
        [0.0, 0.0],
        centre.0,
        centre.1,
        1,
        0,
    ));
    s.opcode_lists[2] = true;
    s
}

/// Distinct samples above the black, every seventh a 0 (the fix's marker,
/// constant 0), so the fix has work and a misplaced read shows.
fn plane(s: &Sensor) -> Vec<u16> {
    let len = (s.width * s.height) as usize;
    (0..len)
        .map(|i| {
            if i % 7 == 3 {
                0
            } else {
                (200 + (i * 7919) % 50_000) as u16
            }
        })
        .collect()
}

fn options(
    framing: Framing,
    alpha: f64,
    apply_orientation: bool,
    levels: Levels,
) -> DevelopOptions {
    let mut o = DevelopOptions::default();
    o.framing = framing;
    o.warp_alpha = alpha;
    o.apply_orientation = apply_orientation;
    if levels == Levels::Pattern {
        o.black_levels = BlackLevels::PerPosition;
    }
    o
}

/// One fixture, case and levels mode, folded over every options value and both
/// entries.
fn digest(f: Fixture, case: Case, levels: Levels) -> u64 {
    let mut h = FNV_BASIS;
    let mut developed = 0usize;
    for (kr, centre) in [(Q2M_KR, (0.5, 0.5)), (BARREL_KR, (0.37, 0.61))] {
        for orientation in 1..=8u32 {
            let mut s = sensor(f, case, levels, kr, centre);
            s.orientation = Some(orientation);
            let src = plane(&s);
            for framing in [Framing::StandardCrop, Framing::FullActiveArea] {
                for alpha in [1.0, 0.5] {
                    for apply in [true, false] {
                        let o = options(framing, alpha, apply, levels);
                        let label = format!("{f:?} {case:?} {levels:?} {orientation} {o:?}");
                        let Ok((w, ht)) = output_dimensions_with(&s, &o) else {
                            panic!("{label}: dimensions");
                        };
                        let mut dst = vec![0xD5D5u16; (w * ht) as usize];
                        let whole = develop_with_into(&s, &src, &mut dst, &o);
                        let mut dst2 = vec![0x2A2Au16; dst.len()];
                        let scratch = scratch_len(&s, &o).map(|n| {
                            let mut scratch = vec![0xA5A5u16; n];
                            develop_with_scratch_into(&s, &src, &mut dst2, &mut scratch, &o)
                        });
                        match (&whole, scratch) {
                            (Ok(()), Ok(Ok(()))) => {
                                assert!(dst == dst2, "{label}: the scratch form differs");
                                h = fold(h, dst.iter().flat_map(|v| v.to_le_bytes()));
                                developed += 1;
                            }
                            (Err(e), Ok(Err(e2))) => {
                                assert_eq!(format!("{e:?}"), format!("{e2:?}"), "{label}");
                                h = fold(h, format!("{e:?}").into_bytes());
                            }
                            (Err(e), Err(e2)) => {
                                assert_eq!(format!("{e:?}"), format!("{e2:?}"), "{label}");
                                h = fold(h, format!("{e:?}").into_bytes());
                            }
                            (w, s) => panic!("{label}: the forms disagree: {w:?} / {s:?}"),
                        }
                    }
                }
            }
        }
    }
    // Most of the 128 options values develop; a pin made only of refusals
    // could not see the warp.
    assert!(
        developed >= 64,
        "{f:?} {case:?} {levels:?}: {developed} developed"
    );
    h
}

/// `(fixture, case, levels, pin)`, taken on `main` `426aa93` (before
/// `SPEC-120`). A pin that misses is reported, never edited.
const PINS: [(&str, Case, Levels, u64); 24] = [
    (
        "bordered 10x8",
        Case::WarpOnly,
        Levels::Uniform,
        0x551fdf1f7cc610ed,
    ),
    (
        "bordered 10x8",
        Case::WarpOnly,
        Levels::Pattern,
        0x346c3da886aaf4bd,
    ),
    (
        "bordered 10x8",
        Case::WarpOnly,
        Levels::Gain,
        0x4bd6340e4c172f75,
    ),
    (
        "bordered 10x8",
        Case::FixAndWarp,
        Levels::Uniform,
        0xf57fcf734f64c17d,
    ),
    (
        "bordered 10x8",
        Case::FixAndWarp,
        Levels::Pattern,
        0xa297a9ddf5e4bdad,
    ),
    (
        "bordered 10x8",
        Case::FixAndWarp,
        Levels::Gain,
        0xe92bbae46d81ed1d,
    ),
    (
        "odd 37x29",
        Case::WarpOnly,
        Levels::Uniform,
        0x0950352d38fcc48d,
    ),
    (
        "odd 37x29",
        Case::WarpOnly,
        Levels::Pattern,
        0xcf5988e128904135,
    ),
    (
        "odd 37x29",
        Case::WarpOnly,
        Levels::Gain,
        0xb1bb27350a50381d,
    ),
    (
        "odd 37x29",
        Case::FixAndWarp,
        Levels::Uniform,
        0xf8dce9de2c81f1e5,
    ),
    (
        "odd 37x29",
        Case::FixAndWarp,
        Levels::Pattern,
        0xff1c6ff7b0c8556d,
    ),
    (
        "odd 37x29",
        Case::FixAndWarp,
        Levels::Gain,
        0x105caade3dfb9dbd,
    ),
    (
        "one column 6x9",
        Case::WarpOnly,
        Levels::Uniform,
        0xe091fbc8d6ff76e5,
    ),
    (
        "one column 6x9",
        Case::WarpOnly,
        Levels::Pattern,
        0x70081c4b3f95d6d5,
    ),
    (
        "one column 6x9",
        Case::WarpOnly,
        Levels::Gain,
        0xa3dbcde30c13c505,
    ),
    (
        "one column 6x9",
        Case::FixAndWarp,
        Levels::Uniform,
        0x7759eeb6ad334ea5,
    ),
    (
        "one column 6x9",
        Case::FixAndWarp,
        Levels::Pattern,
        0x9bec05324b2c4e25,
    ),
    (
        "one column 6x9",
        Case::FixAndWarp,
        Levels::Gain,
        0x221d5975a5c5be25,
    ),
    (
        "one pixel 5x5",
        Case::WarpOnly,
        Levels::Uniform,
        0x654a22e8ee570065,
    ),
    (
        "one pixel 5x5",
        Case::WarpOnly,
        Levels::Pattern,
        0x76bfa7f59144fe65,
    ),
    (
        "one pixel 5x5",
        Case::WarpOnly,
        Levels::Gain,
        0xb5c1d230d39e42a5,
    ),
    (
        "one pixel 5x5",
        Case::FixAndWarp,
        Levels::Uniform,
        0x654a22e8ee570065,
    ),
    (
        "one pixel 5x5",
        Case::FixAndWarp,
        Levels::Pattern,
        0x76bfa7f59144fe65,
    ),
    (
        "one pixel 5x5",
        Case::FixAndWarp,
        Levels::Gain,
        0xb5c1d230d39e42a5,
    ),
];

/// `SPEC-120` AC1: every mono warp case develops to `main`'s bytes (and
/// `main`'s refusals), through both entries.
#[test]
fn the_fused_mono_warp_holds_mains_pins() {
    let mut misses = Vec::new();
    for (name, case, levels, pin) in PINS {
        let f = FIXTURES.iter().find(|f| f.name == name).unwrap();
        let got = digest(*f, case, levels);
        if got != pin {
            misses.push(format!(
                "(\"{name}\", Case::{case:?}, Levels::{levels:?}, 0x{got:016x}),"
            ));
        }
    }
    assert!(misses.is_empty(), "pins missed:\n{}", misses.join("\n"));
}

/// `SPEC-120` AC2 (`DEC-101` item 3): `scratch_len` for the mono develop is
/// `P` with `FixBadPixelsConstant` (warp or not) and `A` with a non-identity
/// warp alone, under both framings and every orientation; at `warp_alpha` 0
/// the warp is the identity, so `P` and `0`. Red on `main` (`P + A`, `2A`).
#[test]
fn mono_scratch_len_is_p_with_the_fix_and_a_with_the_warp_alone() {
    for f in FIXTURES {
        let p = (f.width * f.height) as usize;
        let (top, left, bottom, right) = f.active;
        let a = ((bottom - top) * (right - left)) as usize;
        for (case, at_one, at_zero) in [(Case::WarpOnly, a, 0), (Case::FixAndWarp, p, p)] {
            for levels in [Levels::Uniform, Levels::Pattern, Levels::Gain] {
                for orientation in [1, 6] {
                    let mut s = sensor(f, case, levels, Q2M_KR, (0.5, 0.5));
                    s.orientation = Some(orientation);
                    for framing in [Framing::StandardCrop, Framing::FullActiveArea] {
                        let label =
                            format!("{} {case:?} {levels:?} {orientation} {framing:?}", f.name);
                        let one = options(framing, 1.0, true, levels);
                        let zero = options(framing, 0.0, true, levels);
                        assert_eq!(scratch_len(&s, &one).ok(), Some(at_one), "{label} α 1");
                        assert_eq!(scratch_len(&s, &zero).ok(), Some(at_zero), "{label} α 0");
                    }
                }
            }
        }
    }
}
