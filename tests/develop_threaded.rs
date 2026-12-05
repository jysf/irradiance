//! `SPEC-121` (`DEC-102`) — the threaded develop: `develop_with_into_threaded`,
//! `develop_with_scratch_into_threaded` and `scratch_len_threaded`, generic over
//! `DevelopOptions`, so the mono develop (`mono_mix: None`) and the developed
//! mix are both threaded.
//!
//! The oracle is the single-thread develop itself (`develop_with_into`), never
//! a re-derived reference (the `DEC-041` / `SPEC-051` proof): for every thread
//! count, every options value and both threaded entries, the output bytes, or
//! the refusal's `Debug` text, equal the single-thread develop's.
//!
//! Tier A (synthetic sensors, every orientation, CI) except
//! `threaded_develop_equals_the_single_thread_develop_on_held_files`, which
//! reads the corpus and skips loudly without it.

#[path = "support/corpus.rs"]
mod corpus;
#[path = "support/developed_mix.rs"]
mod developed_mix;
#[path = "support/dng_writer.rs"]
mod dng_writer;
#[path = "support/opcode.rs"]
mod opcode_support;
#[path = "support/tiff.rs"]
mod tiff;

use corpus::{CorpusRoot, Manifest};
use irradiance::develop::{
    develop_with_into, develop_with_into_threaded, develop_with_scratch_into_threaded,
    output_dimensions_with, scratch_len, scratch_len_threaded, BlackLevels, DevelopOptions,
    Framing,
};
use irradiance::ifd::{ActiveArea, Container, DefaultCropOrigin, DefaultCropSize, Sensor};
use irradiance::plane::unpack_into;
use irradiance::Error;

/// The thread counts every case runs at: `0` and `1` (the single-thread
/// path), small counts that leave uneven bands, and more threads than any
/// fixture has rows (one band per row).
const THREADS: [usize; 8] = [0, 1, 2, 3, 4, 7, 8, 64];

const DST_SENTINEL: u16 = 0x5A5A;
const SCRATCH_SENTINEL: u16 = 0xA5A5;

/// L1021223's `kr`, centred: passes `DEC-059` §3 under both framings.
const Q2M_KR: [f64; 4] = [
    0.999_251_106,
    -0.061_376_512_877_263_58,
    -0.093_915_541_393_360_16,
    0.055_882_009_215_291_75,
];

/// A strong barrel, off-centre: refused under `FullActiveArea` at some α,
/// and its taps reach the `ActiveArea`'s clamped edges under `StandardCrop`.
const BARREL_KR: [f64; 4] = [1.0, 0.21, -0.05, 0.013];

/// Compare one threaded result with the single-thread one: the same bytes, or
/// the same refusal with `dst` untouched.
fn same(
    label: &str,
    want: &Result<(), Error>,
    want_dst: &[u16],
    got: &Result<(), Error>,
    got_dst: &[u16],
) {
    match (want, got) {
        (Ok(()), Ok(())) => assert!(want_dst == got_dst, "{label}: the bytes differ"),
        (Err(w), Err(g)) => {
            assert_eq!(format!("{w:?}"), format!("{g:?}"), "{label}");
            assert!(
                got_dst.iter().all(|&v| v == DST_SENTINEL),
                "{label}: a refusal wrote to dst"
            );
        }
        (w, g) => panic!("{label}: single {w:?}, threaded {g:?}"),
    }
}

/// Run both threaded entries at every thread count against the single-thread
/// develop. Returns whether the single-thread develop succeeded.
fn check_every_thread_count(label: &str, s: &Sensor, src: &[u16], o: &DevelopOptions) -> bool {
    let Ok((w, h)) = output_dimensions_with(s, o) else {
        // A geometry refusal: every entry must refuse the same way.
        let mut dst = vec![DST_SENTINEL; 1];
        let want = develop_with_into(s, src, &mut dst, o);
        for t in THREADS {
            let mut got_dst = vec![DST_SENTINEL; 1];
            let got = develop_with_into_threaded(s, src, &mut got_dst, o, t);
            same(&format!("{label} t{t}"), &want, &dst, &got, &got_dst);
        }
        return false;
    };
    let n = (w as usize) * (h as usize);
    let mut want_dst = vec![DST_SENTINEL; n];
    let want = develop_with_into(s, src, &mut want_dst, o);
    for t in THREADS {
        let mut got_dst = vec![DST_SENTINEL; n];
        let got = develop_with_into_threaded(s, src, &mut got_dst, o, t);
        same(&format!("{label} t{t}"), &want, &want_dst, &got, &got_dst);

        match scratch_len_threaded(s, o, t) {
            Ok(len) => {
                let mut scratch = vec![SCRATCH_SENTINEL; len];
                let mut got_dst = vec![DST_SENTINEL; n];
                let got =
                    develop_with_scratch_into_threaded(s, src, &mut got_dst, &mut scratch, o, t);
                same(
                    &format!("{label} t{t} scratch"),
                    &want,
                    &want_dst,
                    &got,
                    &got_dst,
                );
            }
            Err(e) => {
                let w = want
                    .as_ref()
                    .expect_err("scratch_len refused, so must the develop");
                assert_eq!(
                    format!("{w:?}"),
                    format!("{e:?}"),
                    "{label} t{t} scratch_len"
                );
            }
        }
    }
    want.is_ok()
}

// ─────────────────────────────────────────────────────────────────────────────
// The mono develop's fixtures (as `tests/mono_fused_warp.rs`, plus a plane tall
// enough for many bands and a stuck column and row for the fix's chains)
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy)]
struct Fixture {
    width: u32,
    height: u32,
    /// `(top, left, bottom, right)`.
    active: (u32, u32, u32, u32),
    /// `(x, y, width, height)`, inside the `ActiveArea`.
    crop: Option<(u32, u32, u32, u32)>,
}

const FIXTURES: [Fixture; 5] = [
    // An `ActiveArea` inset on every side and an odd crop.
    Fixture {
        width: 10,
        height: 8,
        active: (1, 2, 7, 9),
        crop: Some((1, 1, 4, 3)),
    },
    Fixture {
        width: 37,
        height: 29,
        active: (2, 3, 27, 34),
        crop: Some((3, 1, 26, 21)),
    },
    // Taller than the thread counts, so most bands hold several rows, and
    // wider than tall, so a transposed band of output rows is a band of crop
    // columns of a different count.
    Fixture {
        width: 61,
        height: 47,
        active: (3, 4, 45, 58),
        crop: Some((2, 5, 49, 33)),
    },
    // The degenerate `ActiveArea`s: one column, one pixel.
    Fixture {
        width: 6,
        height: 9,
        active: (1, 2, 8, 3),
        crop: None,
    },
    Fixture {
        width: 5,
        height: 5,
        active: (2, 2, 3, 3),
        crop: None,
    },
];

#[derive(Debug, Clone, Copy, PartialEq)]
enum Case {
    Plain,
    FixOnly,
    WarpOnly,
    FixAndWarp,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Levels {
    Uniform,
    Pattern,
    Gain,
}

fn mono_sensor(f: Fixture, case: Case, levels: Levels, kr: [f64; 4], centre: (f64, f64)) -> Sensor {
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
    if matches!(case, Case::FixOnly | Case::FixAndWarp) {
        s.opcode_list_1 = Some(opcode_support::single_fix_bad_pixels_constant_list(0, 0, 0));
        s.opcode_lists[0] = true;
    }
    if matches!(case, Case::WarpOnly | Case::FixAndWarp) {
        s.opcode_list_3 = Some(opcode_support::single_warp_rectilinear_list(
            kr,
            [0.0, 0.0],
            centre.0,
            centre.1,
            1,
            0,
        ));
        s.opcode_lists[2] = true;
    }
    s
}

/// Distinct samples above the black, every seventh a 0 (the fix's constant),
/// plus a stuck column and a stuck row of 0s inside the `ActiveArea`: there
/// the fix's result at one pixel depends on the pixels it fixed before it,
/// in raster order, across every band seam.
fn mono_plane(s: &Sensor) -> Vec<u16> {
    let (w, h) = (s.width as usize, s.height as usize);
    let area = s.active_area.expect("every fixture has an ActiveArea");
    let stuck_x = area.left as usize + (area.right - area.left) as usize / 3;
    let stuck_y = area.top as usize + (area.bottom - area.top) as usize / 2;
    (0..w * h)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            if i % 7 == 3 || (x == stuck_x && h > 8) || (y == stuck_y && w > 10) {
                0
            } else {
                (200 + (i * 7919) % 50_000) as u16
            }
        })
        .collect()
}

fn mono_options(framing: Framing, alpha: f64, apply: bool, levels: Levels) -> DevelopOptions {
    let mut o = DevelopOptions::default();
    o.framing = framing;
    o.warp_alpha = alpha;
    o.apply_orientation = apply;
    if levels == Levels::Pattern {
        o.black_levels = BlackLevels::PerPosition;
    }
    o
}

/// AC1, the mono develop: every fixture, case (no opcode, the fix, a warp, both),
/// levels mode, warp, orientation 1 to 8, framing, `warp_alpha` 1 and 0.5 and
/// orientation applied or not, at every thread count, both threaded entries.
#[test]
fn threaded_mono_develop_equals_the_single_thread_develop() {
    let mut developed = 0usize;
    for f in FIXTURES {
        for case in [Case::Plain, Case::FixOnly, Case::WarpOnly, Case::FixAndWarp] {
            for levels in [Levels::Uniform, Levels::Pattern, Levels::Gain] {
                for (kr, centre) in [(Q2M_KR, (0.5, 0.5)), (BARREL_KR, (0.37, 0.61))] {
                    // The warp does not matter without one.
                    if matches!(case, Case::Plain | Case::FixOnly) && kr == BARREL_KR {
                        continue;
                    }
                    for orientation in 1..=8u32 {
                        let mut s = mono_sensor(f, case, levels, kr, centre);
                        s.orientation = Some(orientation);
                        let src = mono_plane(&s);
                        for framing in [Framing::StandardCrop, Framing::FullActiveArea] {
                            for alpha in [1.0, 0.5] {
                                for apply in [true, false] {
                                    let o = mono_options(framing, alpha, apply, levels);
                                    let label = format!(
                                        "{f:?} {case:?} {levels:?} kr {kr:?} orientation {orientation} {o:?}"
                                    );
                                    if check_every_thread_count(&label, &s, &src, &o) {
                                        developed += 1;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    // Most options values develop; a run made of refusals could not see a band.
    assert!(developed >= 2_500, "only {developed} developed");
}

// ─────────────────────────────────────────────────────────────────────────────
// The developed mix
// ─────────────────────────────────────────────────────────────────────────────

/// The mix's fixtures: (i) odd, (ii) odd with the radial warp, (v) odd with a
/// `GainMap` per phase, (i) with the bad-pixel fix and the warp, the differing
/// `N = 3` CA list with and without an `ActiveArea`, and a 48 × 40 plane (more
/// rows than the thread counts) with and without the warp.
fn mix_fixtures() -> Vec<(String, Sensor, Vec<u16>)> {
    let mut out = Vec::new();
    for (name, fixture) in [
        ("(i)", developed_mix::odd as developed_mix::FixtureFn),
        ("(ii)", developed_mix::odd_warped),
        ("(v)", developed_mix::odd_gained),
    ] {
        let (s, src) = fixture();
        out.push((name.to_string(), s, src));
    }
    let (mut s, src) = developed_mix::odd_warped();
    developed_mix::set_list(&mut s, 1, Some(developed_mix::mandatory_fix_bad_pixels()));
    out.push(("(ii) with the fix".to_string(), s, src));
    for (name, sensor, src, cx, cy) in developed_mix::ca_scenes() {
        let mut s = sensor.clone();
        developed_mix::set_list(&mut s, 3, Some(developed_mix::ca_list(cx, cy, 0)));
        out.push((format!("CA {name}"), s, src));
    }
    let d = developed_mix::colour_description(48, 40, [2, 3, 38, 45], [3, 1], [37, 33]);
    let (s, src) = developed_mix::read(&d);
    out.push(("48x40".to_string(), s.clone(), src.clone()));
    let mut warped = s;
    developed_mix::set_list(&mut warped, 3, Some(developed_mix::radial_warp(1)));
    out.push(("48x40 warped".to_string(), warped, src));
    out
}

/// AC1, the developed mix: every fixture, orientation 1 to 8, framing,
/// `warp_alpha` 1, 0.5 and 0, orientation applied or not, at every thread
/// count, both threaded entries.
#[test]
fn threaded_developed_mix_equals_the_single_thread_mix() {
    let mut developed = 0usize;
    for (name, sensor, src) in mix_fixtures() {
        for orientation in 1..=8u32 {
            let mut s = sensor.clone();
            s.orientation = Some(orientation);
            for framing in [Framing::StandardCrop, Framing::FullActiveArea] {
                for alpha in [1.0, 0.5, 0.0] {
                    for apply in [true, false] {
                        let mut o = DevelopOptions::default();
                        o.framing = framing;
                        o.warp_alpha = alpha;
                        o.apply_orientation = apply;
                        let o = developed_mix::with_mix(&o, developed_mix::LUMINANCE);
                        let label = format!("{name} orientation {orientation} {o:?}");
                        if check_every_thread_count(&label, &s, &src, &o) {
                            developed += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(developed >= 700, "only {developed} developed");
}

// ─────────────────────────────────────────────────────────────────────────────
// The scratch length
// ─────────────────────────────────────────────────────────────────────────────

/// AC2. The mono develop's threaded scratch is its single-thread scratch at
/// every thread count (`0`, `P` or `A`; no band needs its own). The mix's is
/// its `ActiveArea` buffer `A1` (with a warp) plus one band region (`T + R +
/// C`, the single-thread band's) per band, with `B = max(1, min(threads,
/// rows))` bands over the strip pass's rows: the `ActiveArea`'s with a warp,
/// the crop's without. At `0` and `1` thread it is `scratch_len`.
#[test]
fn scratch_len_threaded_is_one_band_region_per_band() {
    for (name, sensor, _src) in mix_fixtures() {
        for framing in [Framing::StandardCrop, Framing::FullActiveArea] {
            let mix_at = |alpha: f64| {
                let mut o = DevelopOptions::default();
                o.framing = framing;
                o.warp_alpha = alpha;
                developed_mix::with_mix(&o, developed_mix::LUMINANCE)
            };
            // At α = 0 no warp applies, so the scratch is one band region;
            // at α = 1 it is `A1` more when the warp applies.
            let Ok(band) = scratch_len(&sensor, &mix_at(0.0)) else {
                continue;
            };
            for alpha in [1.0, 0.0] {
                let o = mix_at(alpha);
                let Ok(single) = scratch_len(&sensor, &o) else {
                    continue;
                };
                let a1 = single - band;
                let (aw, ah) = sensor
                    .active_area
                    .map_or((sensor.width, sensor.height), |a| {
                        (a.right - a.left, a.bottom - a.top)
                    });
                let (aw, ah) = (aw as usize, ah as usize);
                assert!(a1 == 0 || a1 == aw * ah, "{name}: A1 is 0 or A");
                let rows = if a1 > 0 {
                    ah
                } else {
                    // The crop's rows: the output's height before orientation.
                    let mut unrotated = o.clone();
                    unrotated.apply_orientation = false;
                    output_dimensions_with(&sensor, &unrotated).unwrap().1 as usize
                };
                for t in (0..=70).chain([1_000, usize::MAX]) {
                    let bands = t.min(rows).max(1);
                    assert_eq!(
                        scratch_len_threaded(&sensor, &o, t).unwrap(),
                        a1 + bands * band,
                        "{name} {framing:?} α {alpha} threads {t}"
                    );
                }
                assert_eq!(scratch_len_threaded(&sensor, &o, 0).unwrap(), single);
                assert_eq!(scratch_len_threaded(&sensor, &o, 1).unwrap(), single);
            }
        }
    }
    for f in FIXTURES {
        for case in [Case::Plain, Case::FixOnly, Case::WarpOnly, Case::FixAndWarp] {
            let s = mono_sensor(f, case, Levels::Uniform, Q2M_KR, (0.5, 0.5));
            for alpha in [1.0, 0.0] {
                let o = mono_options(Framing::StandardCrop, alpha, true, Levels::Uniform);
                let single = scratch_len(&s, &o).unwrap();
                for t in (0..=70).chain([1_000, usize::MAX]) {
                    assert_eq!(
                        scratch_len_threaded(&s, &o, t).unwrap(),
                        single,
                        "{f:?} {case:?} α {alpha} threads {t}"
                    );
                }
            }
        }
    }
}

/// AC2: the length is checked arithmetic, as `scratch_len`'s: on a hostile
/// header it is the same typed refusal (or the same length) at every thread
/// count, never a panic or a wrapped value.
#[test]
fn scratch_len_threaded_on_a_hostile_header_is_checked() {
    let mut s = Sensor::test_fixture();
    s.width = u32::MAX;
    s.height = u32::MAX;
    s.bits_per_sample = 16;
    s.black_level = Some(0);
    s.white_level = Some(65_535);
    s.white_levels = vec![65_535];
    s.opcode_list_3 = Some(opcode_support::single_warp_rectilinear_list(
        Q2M_KR,
        [0.0, 0.0],
        0.5,
        0.5,
        1,
        0,
    ));
    s.opcode_lists[2] = true;
    let o = DevelopOptions::default();
    let single = format!("{:?}", scratch_len(&s, &o));
    for t in [0, 1, 2, 8, usize::MAX] {
        assert_eq!(
            format!("{:?}", scratch_len_threaded(&s, &o, t)),
            single,
            "threads {t}"
        );
    }
}

/// AC3: the threaded scratch form checks the length exactly, against
/// `scratch_len_threaded` for its own thread count, before any write: the
/// single-thread length (and one sample more or less) is refused with
/// `DevelopScratchWrongLength { expected: the threaded length, actual }`, and
/// neither `dst` nor the scratch is touched.
#[test]
fn the_threaded_scratch_form_checks_its_own_length_before_any_write() {
    let (s, src) = developed_mix::read(&developed_mix::colour_description(
        48,
        40,
        [2, 3, 38, 45],
        [3, 1],
        [37, 33],
    ));
    let o = developed_mix::with_mix(&DevelopOptions::default(), developed_mix::LUMINANCE);
    let (w, h) = output_dimensions_with(&s, &o).unwrap();
    let n = (w * h) as usize;
    let single = scratch_len(&s, &o).unwrap();
    let threaded = scratch_len_threaded(&s, &o, 8).unwrap();
    assert!(threaded > single, "eight bands need more than one");
    for wrong in [single, threaded - 1, threaded + 1] {
        let mut dst = vec![DST_SENTINEL; n];
        let mut scratch = vec![SCRATCH_SENTINEL; wrong];
        let r = develop_with_scratch_into_threaded(&s, &src, &mut dst, &mut scratch, &o, 8);
        assert!(
            matches!(
                r,
                Err(Error::DevelopScratchWrongLength { expected, actual })
                    if expected == threaded as u64 && actual == wrong
            ),
            "length {wrong}: {r:?}"
        );
        assert!(
            dst.iter().all(|&v| v == DST_SENTINEL),
            "length {wrong}: dst written"
        );
        assert!(
            scratch.iter().all(|&v| v == SCRATCH_SENTINEL),
            "length {wrong}: scratch written"
        );
    }
    // At one thread the single-thread length is the threaded length.
    let mut dst = vec![DST_SENTINEL; n];
    let mut scratch = vec![SCRATCH_SENTINEL; single];
    develop_with_scratch_into_threaded(&s, &src, &mut dst, &mut scratch, &o, 1).unwrap();
    let mut want = vec![0u16; n];
    develop_with_into(&s, &src, &mut want, &o).unwrap();
    assert!(dst == want);
}

/// AC4: the refusals, in the single-thread order, with nothing written, at
/// every thread count: an out-of-domain `warp_alpha`, ill-formed mix weights,
/// a short `src`, a short `dst`, a tangential warp (refused inside the framed
/// warp's plan, before its first band) and a warp `FullActiveArea` refuses.
#[test]
fn threaded_refusals_equal_the_single_thread_refusals() {
    let base = mono_sensor(
        FIXTURES[1],
        Case::FixAndWarp,
        Levels::Uniform,
        Q2M_KR,
        (0.5, 0.5),
    );
    let src = mono_plane(&base);
    let mut cases: Vec<(&str, Sensor, Vec<u16>, DevelopOptions, i64)> = Vec::new();
    let mut nan = DevelopOptions::default();
    nan.warp_alpha = f64::NAN;
    cases.push(("warp_alpha NaN", base.clone(), src.clone(), nan, 0));
    let mut weights = DevelopOptions::default();
    weights.mono_mix = Some([
        developed_mix::r(1, 0),
        developed_mix::r(0, 1),
        developed_mix::r(0, 1),
    ]);
    cases.push(("mix weights", base.clone(), src.clone(), weights, 0));
    cases.push((
        "short src",
        base.clone(),
        src[..src.len() - 1].to_vec(),
        DevelopOptions::default(),
        0,
    ));
    cases.push((
        "short dst",
        base.clone(),
        src.clone(),
        DevelopOptions::default(),
        -1,
    ));
    let mut tangential = base.clone();
    tangential.opcode_list_3 = Some(opcode_support::single_warp_rectilinear_list(
        Q2M_KR,
        [0.001, 0.0],
        0.5,
        0.5,
        1,
        0,
    ));
    cases.push((
        "tangential",
        tangential,
        src.clone(),
        DevelopOptions::default(),
        0,
    ));
    let mut barrel = mono_sensor(
        FIXTURES[1],
        Case::WarpOnly,
        Levels::Uniform,
        BARREL_KR,
        (0.37, 0.61),
    );
    barrel.orientation = Some(6);
    let mut full = DevelopOptions::default();
    full.framing = Framing::FullActiveArea;
    cases.push(("FullActiveArea", barrel, src.clone(), full, 0));
    let (mix_s, mix_src) = developed_mix::odd_warped();
    let mix_o = developed_mix::with_mix(&DevelopOptions::default(), developed_mix::LUMINANCE);
    cases.push(("mix short dst", mix_s, mix_src, mix_o, -1));

    for (name, s, src, o, dst_delta) in cases {
        let n = output_dimensions_with(&s, &o)
            .map(|(w, h)| (w * h) as usize)
            .unwrap_or(4);
        let n = (n as i64 + dst_delta) as usize;
        let mut want_dst = vec![DST_SENTINEL; n];
        let want = develop_with_into(&s, &src, &mut want_dst, &o);
        assert!(want.is_err(), "{name}: the fixture must be refused");
        for t in THREADS {
            let mut got_dst = vec![DST_SENTINEL; n];
            let got = develop_with_into_threaded(&s, &src, &mut got_dst, &o, t);
            same(&format!("{name} t{t}"), &want, &want_dst, &got, &got_dst);
            if let Ok(len) = scratch_len_threaded(&s, &o, t) {
                let mut scratch = vec![SCRATCH_SENTINEL; len];
                let mut got_dst = vec![DST_SENTINEL; n];
                let got =
                    develop_with_scratch_into_threaded(&s, &src, &mut got_dst, &mut scratch, &o, t);
                same(
                    &format!("{name} t{t} scratch"),
                    &want,
                    &want_dst,
                    &got,
                    &got_dst,
                );
            }
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Tier B
// ─────────────────────────────────────────────────────────────────────────────

/// AC5 (tier B, local): on each held body, the mono develop and the developed
/// mix (Rec. 709 luma) at the default options, threaded at 2, 3, 8 and 64,
/// equal the single-thread develop byte for byte, both threaded entries.
/// Skips loudly per absent file.
#[test]
fn threaded_develop_equals_the_single_thread_develop_on_held_files() {
    let manifest = Manifest::load().expect("tests/corpus/manifest.toml must parse");
    let root = CorpusRoot::resolve();
    for path in [
        "LEICA-Q2-MONO/L1021223.DNG",
        "LEICA-Q2/L1000750.DNG",
        "LEICA-Q3-PB/leica_q3_01.dng",
        "LEICA-SL3-PB/leica_sl3_01.dng",
        "LEICA-M11-PB/leica_m11_01.dng",
        "GOOGLE-PIXEL-7-PRO/PXL_20221204_063131635.dng",
    ] {
        let entry = manifest
            .get(path)
            .unwrap_or_else(|| panic!("{path} must be in the manifest"));
        let Some(file) = entry.require(&root) else {
            continue;
        };
        let bytes = std::fs::read(&file).unwrap_or_else(|e| panic!("{path}: {e}"));
        let container = Container::parse(&bytes).unwrap_or_else(|e| panic!("{path}: {e}"));
        let s = container.sensor().unwrap_or_else(|e| panic!("{path}: {e}"));
        let mut src = vec![0u16; (s.width as usize) * (s.height as usize)];
        unpack_into(&s, container.byte_order(), &bytes, &mut src)
            .unwrap_or_else(|e| panic!("{path}: unpack: {e}"));
        let mono = DevelopOptions::default();
        let mix = developed_mix::with_mix(&mono, developed_mix::LUMINANCE);
        let colour = s.color_filter.is_some();
        for o in [Some(mono), colour.then_some(mix)].into_iter().flatten() {
            let (w, h) = output_dimensions_with(&s, &o).unwrap();
            let n = (w as usize) * (h as usize);
            let mut want = vec![0u16; n];
            develop_with_into(&s, &src, &mut want, &o).unwrap_or_else(|e| panic!("{path}: {e}"));
            for t in [2, 3, 8, 64] {
                let mut got = vec![DST_SENTINEL; n];
                develop_with_into_threaded(&s, &src, &mut got, &o, t)
                    .unwrap_or_else(|e| panic!("{path} t{t}: {e}"));
                assert!(
                    got == want,
                    "{path} {:?} t{t}: the bytes differ",
                    o.mono_mix
                );
                let mut scratch = vec![SCRATCH_SENTINEL; scratch_len_threaded(&s, &o, t).unwrap()];
                let mut got = vec![DST_SENTINEL; n];
                develop_with_scratch_into_threaded(&s, &src, &mut got, &mut scratch, &o, t)
                    .unwrap_or_else(|e| panic!("{path} t{t} scratch: {e}"));
                assert!(
                    got == want,
                    "{path} {:?} t{t} scratch: the bytes differ",
                    o.mono_mix
                );
            }
        }
    }
}
