//! `SPEC-101` — `tone::tone_map_f32_into`, extended Reinhard on scene-linear
//! `f32` (`DEC-089`): the curve's anchors, the identity at `white_point = 1`,
//! range and order, exposure, negatives, the refusals and their order, the
//! per-curve default, slice invariance, the documented contract and the
//! no-panic sweep that stands in for a fuzz target (`DEC-089` §7).
//!
//! `SPEC-127` adds the same checks for [`ToneMapCurve::Hable`] (`DEC-107`):
//! its anchors, range and order, the tiny inputs the literal form cancels on,
//! exposure, the shared clamp and refusals, its 11.2 default and its rustdoc.
//!
//! Tier A only: every input is built in-test. The independent-form oracle and
//! its red-proof are in `tests/tone_map_oracle.rs`; the cross-arch hashes are
//! in `tests/determinism.rs`.

#[path = "support/tone_map_sweep.rs"]
mod tone_map_sweep;

use irradiance::tone::{
    tone_map_f32_into, ToneMapCurve, ToneMapOptions, TONE_MAP_PARAM_MAX, TONE_MAP_PARAM_MIN,
};
use irradiance::Error;
use tone_map_sweep::{sweep_finite_values, sweep_values, SWEEP_CASES_PER_OPTION_SET};

/// Options with the given exposure and white point (the struct is
/// `#[non_exhaustive]`, so it is built from `Default`).
fn opts(exposure: f64, white_point: Option<f64>) -> ToneMapOptions {
    let mut o = ToneMapOptions::default();
    o.exposure = exposure;
    o.white_point = white_point;
    o
}

/// Map `src` under `options`, panicking on a refusal.
fn map(src: &[f32], options: &ToneMapOptions) -> Vec<f32> {
    let mut dst = vec![f32::from_bits(0x7fc0_dead); src.len()];
    tone_map_f32_into(src, &mut dst, options).expect("a valid call maps");
    dst
}

/// Hable options with the given exposure and white point.
fn hable(exposure: f64, white_point: Option<f64>) -> ToneMapOptions {
    let mut o = opts(exposure, white_point);
    o.curve = ToneMapCurve::Hable;
    o
}

fn bits(values: &[f32]) -> Vec<u32> {
    values.iter().map(|v| v.to_bits()).collect()
}

/// The design probe's seven `(exposure, white_point)` configurations.
fn seven_configs() -> [ToneMapOptions; 7] {
    [
        opts(1.0, Some(4.0)),
        opts(1.0, Some(1.0)),
        opts(1.0, Some(TONE_MAP_PARAM_MIN)),
        opts(1.0, Some(TONE_MAP_PARAM_MAX)),
        opts(TONE_MAP_PARAM_MAX, Some(4.0)),
        opts(TONE_MAP_PARAM_MIN, Some(4.0)),
        opts(1.0, Some(11.2)),
    ]
}

/// The strided sweep: every 65,537th non-negative finite bit pattern from 0,
/// plus `f32::MAX`, in increasing order.
fn strided_sweep() -> Vec<f32> {
    let mut v: Vec<f32> = (0u32..=0x7f7f_ffff)
        .step_by(65_537)
        .map(f32::from_bits)
        .collect();
    if v.last().map(|x| x.to_bits()) != Some(f32::MAX.to_bits()) {
        v.push(f32::MAX);
    }
    v
}

/// The invalid option values of AC5, as `(label, value)`.
fn invalid_params() -> Vec<(&'static str, f64)> {
    vec![
        ("NaN", f64::NAN),
        ("+inf", f64::INFINITY),
        ("-inf", f64::NEG_INFINITY),
        ("0.0", 0.0),
        ("-0.0", -0.0),
        ("-1.0", -1.0),
        (
            "next_down(MIN)",
            f64::from_bits(TONE_MAP_PARAM_MIN.to_bits() - 1),
        ),
        ("MIN / 2", TONE_MAP_PARAM_MIN / 2.0),
        (
            "next_up(MAX)",
            f64::from_bits(TONE_MAP_PARAM_MAX.to_bits() + 1),
        ),
        ("MAX * 2", TONE_MAP_PARAM_MAX * 2.0),
    ]
}

/// The value carried by a refusal equals the value given: by bits, or both NaN.
fn same_value(got: f64, given: f64) -> bool {
    if given.is_nan() {
        got.is_nan()
    } else {
        got.to_bits() == given.to_bits()
    }
}

/// Assert `r` is `NonFiniteToneMapInput` naming `want` (`Error` has no
/// `PartialEq`).
#[track_caller]
fn assert_non_finite_at(r: Result<(), Error>, want: usize, context: &str) {
    match r {
        Err(Error::NonFiniteToneMapInput { index }) => {
            assert_eq!(index, want, "{context}: wrong index");
        }
        other => {
            panic!("{context}: expected NonFiniteToneMapInput {{ index: {want} }}, got {other:?}")
        }
    }
}

#[test]
fn extended_reinhard_anchors_are_exact_at_white_4() {
    // AC1: exact dyadic values of Eq. 4 at w = 4 (M1, M2, M3 each move one).
    let src = [0.5f32, 1.0, 2.0, 3.0, 4.0, 8.0];
    let want = [0.34375f32, 0.53125, 0.75, 0.890625, 1.0, 1.0];
    assert_eq!(bits(&map(&src, &opts(1.0, Some(4.0)))), bits(&want));
    // The default white point is 4.0, so Default gives the same anchors.
    assert_eq!(bits(&map(&src, &ToneMapOptions::default())), bits(&want));
}

#[test]
fn white_point_1_is_the_identity_on_0_to_1() {
    // AC1, requester item 3: w = 1 maps [0, 1] to itself bit for bit and
    // clips above.
    let o = opts(1.0, Some(1.0));
    let mut src: Vec<f32> = strided_sweep()
        .into_iter()
        .filter(|v| v.to_bits() < 1.0f32.to_bits())
        .collect();
    let below_one = 1.0f32.to_bits();
    src.extend((below_one - 1000..below_one).map(f32::from_bits));
    src.push(1.0);
    assert!(src.len() > 10_000, "the identity sweep is not vacuous");
    assert_eq!(bits(&map(&src, &o)), bits(&src));

    let above = [1.5f32, 1e30, f32::MAX];
    assert_eq!(bits(&map(&above, &o)), bits(&[1.0f32; 3]));
}

#[test]
fn exposure_scales_before_the_curve() {
    // AC4: exposure multiplies the input, not the output (M4, M5).
    let at_2 = map(&[0.25, 0.5, 1.0, 1.5], &opts(2.0, None));
    let at_1 = map(&[0.5, 1.0, 2.0, 3.0], &opts(1.0, None));
    assert_eq!(bits(&at_2), bits(&at_1));
    assert_eq!(
        map(&[1.0], &opts(2.0, None))[0].to_bits(),
        0.75f32.to_bits()
    );
}

#[test]
fn negatives_and_negative_zero_map_to_positive_zero() {
    // AC3: the clamp to +0.0, never -0.0 (M6, M7).
    let src = [
        -0.0f32,
        -f32::from_bits(1),
        -f32::MIN_POSITIVE,
        -0.5,
        -1e30,
        f32::MIN,
    ];
    for o in [
        ToneMapOptions::default(),
        opts(TONE_MAP_PARAM_MAX, Some(TONE_MAP_PARAM_MIN)),
    ] {
        assert_eq!(bits(&map(&src, &o)), vec![0u32; src.len()]);
    }
}

#[test]
fn subnormal_inputs_pass_through_at_white_4() {
    let src = [f32::from_bits(1), f32::from_bits(0x007f_ffff)];
    assert_eq!(bits(&map(&src, &opts(1.0, Some(4.0)))), bits(&src));
}

#[test]
fn output_is_in_range_and_monotonic_on_the_strided_sweep() {
    // AC2, for each of the probe's seven configurations.
    let src = strided_sweep();
    for o in seven_configs() {
        let out = map(&src, &o);
        for (x, y) in src.iter().zip(&out) {
            assert!(
                (0.0..=1.0).contains(y) && y.to_bits() != 0x8000_0000,
                "{o:?}: {x:e} -> {y:e} is outside [0, 1]"
            );
        }
        for (pair, xs) in out.windows(2).zip(src.windows(2)) {
            assert!(
                pair[0] <= pair[1],
                "{o:?}: decreasing step {:e} -> {:e} at inputs {:e}, {:e}",
                pair[0],
                pair[1],
                xs[0],
                xs[1]
            );
        }
    }
}

#[test]
fn invalid_exposure_is_refused_with_its_value() {
    // AC5 and the M10 boundary: both range ends are accepted.
    let src = [0.5f32];
    for (label, value) in invalid_params() {
        let mut dst = [0.0f32];
        match tone_map_f32_into(&src, &mut dst, &opts(value, None)) {
            Err(Error::InvalidToneMapExposure { exposure }) => {
                assert!(same_value(exposure, value), "{label}: carried {exposure:e}");
            }
            other => panic!("exposure {label} must be refused, got {other:?}"),
        }
    }
    for value in [TONE_MAP_PARAM_MIN, TONE_MAP_PARAM_MAX, 1.0] {
        let mut dst = [0.0f32];
        let r = tone_map_f32_into(&src, &mut dst, &opts(value, None));
        assert!(r.is_ok(), "exposure {value:e} is in range, got {r:?}");
    }
}

#[test]
fn invalid_white_point_is_refused_with_its_value() {
    // AC5: the same list, as Some(..), for the white point.
    let src = [0.5f32];
    for (label, value) in invalid_params() {
        let mut dst = [0.0f32];
        match tone_map_f32_into(&src, &mut dst, &opts(1.0, Some(value))) {
            Err(Error::InvalidToneMapWhitePoint { white_point }) => {
                assert!(
                    same_value(white_point, value),
                    "{label}: carried {white_point:e}"
                );
            }
            other => panic!("white point {label} must be refused, got {other:?}"),
        }
    }
    for value in [TONE_MAP_PARAM_MIN, TONE_MAP_PARAM_MAX, 1.0] {
        let mut dst = [0.0f32];
        let r = tone_map_f32_into(&src, &mut dst, &opts(1.0, Some(value)));
        assert!(r.is_ok(), "white point {value:e} is in range, got {r:?}");
    }
}

#[test]
fn refusals_come_in_rule_order() {
    // AC5: exposure, then white point, then length, then input. The
    // valid-options step uses `None`, which is never refused.
    let src = [1.0f32, 2.0, 0.5, f32::NAN, 1.0, 1.0, 1.0, 1.0];
    let mut short = [0.0f32; 7];
    let mut exact = [0.0f32; 8];

    let r = tone_map_f32_into(&src, &mut short, &opts(0.0, Some(0.0)));
    assert!(
        matches!(r, Err(Error::InvalidToneMapExposure { .. })),
        "{r:?}"
    );

    let r = tone_map_f32_into(&src, &mut short, &opts(1.0, Some(0.0)));
    assert!(
        matches!(r, Err(Error::InvalidToneMapWhitePoint { .. })),
        "{r:?}"
    );

    let r = tone_map_f32_into(&src, &mut short, &opts(1.0, None));
    assert!(
        matches!(
            r,
            Err(Error::OutputBufferWrongLength {
                expected: 8,
                actual: 7
            })
        ),
        "{r:?}"
    );

    let r = tone_map_f32_into(&src, &mut exact, &opts(1.0, None));
    assert_non_finite_at(r, 3, "all options valid");
}

#[test]
fn non_finite_input_names_the_lowest_bad_index() {
    // AC5 and M8: the lowest bad index, not the last.
    let o = ToneMapOptions::default();
    let refusal = |src: &[f32]| {
        let mut dst = vec![0.0f32; src.len()];
        tone_map_f32_into(src, &mut dst, &o)
    };
    let src = [1.0f32, 2.0, 0.5, f32::NAN, 1.0, 1.0, 1.0, f32::INFINITY];
    assert_non_finite_at(refusal(&src), 3, "NaN at 3, inf at 7");

    assert_non_finite_at(refusal(&[f32::NEG_INFINITY, 1.0, 2.0]), 0, "-inf at 0");
    let mut last = vec![0.25f32; 9];
    last[8] = f32::INFINITY;
    assert_non_finite_at(refusal(&last), 8, "+inf at len - 1");

    for nan_bits in [0x7fc0_0001u32, 0xffc0_0000, 0x7f80_0001] {
        let src = [0.5f32, f32::from_bits(nan_bits)];
        assert_non_finite_at(refusal(&src), 1, &format!("NaN bits {nan_bits:#010x}"));
    }
}

#[test]
fn nothing_is_written_on_any_refusal() {
    // AC5 and M9: the input is scanned in full before the first write. The
    // non-finite sample sits at the LAST index, so a write-as-you-go build
    // would already have written 0..len-1.
    let sentinel = f32::from_bits(0x3f12_3456);
    let good = [0.5f32, 1.0, 2.0, 3.0, -1.0, 8.0, 0.25, 0.125];
    let mut bad_last = good;
    bad_last[7] = f32::NAN;

    let cases: [(&str, &[f32], usize, ToneMapOptions); 4] = [
        ("exposure", &good, 8, opts(f64::NAN, None)),
        ("white point", &good, 8, opts(1.0, Some(-1.0))),
        ("length", &good, 9, ToneMapOptions::default()),
        ("non-finite input", &bad_last, 8, ToneMapOptions::default()),
    ];
    for (label, src, dst_len, o) in cases {
        let mut dst = vec![sentinel; dst_len];
        let r = tone_map_f32_into(src, &mut dst, &o);
        assert!(r.is_err(), "{label}: must be refused, got {r:?}");
        assert!(
            dst.iter().all(|v| v.to_bits() == sentinel.to_bits()),
            "{label}: dst was written on a refusal"
        );
    }
}

#[test]
fn no_white_point_uses_the_curve_default() {
    // AC12 and M13: None is the curve's own default, exactly 4.0.
    assert_eq!(
        ToneMapCurve::ExtendedReinhard
            .default_white_point()
            .to_bits(),
        4.0f64.to_bits()
    );
    let src = strided_sweep();
    assert_eq!(
        bits(&map(&src, &ToneMapOptions::default())),
        bits(&map(&src, &opts(1.0, Some(4.0))))
    );
    // The comparison can fail: another white point differs at x = 1.
    assert_eq!(
        map(&[1.0], &opts(1.0, None))[0].to_bits(),
        0.53125f32.to_bits()
    );
    assert_eq!(
        map(&[1.0], &opts(1.0, Some(2.0)))[0].to_bits(),
        0.625f32.to_bits()
    );
}

#[test]
fn empty_buffers_are_ok() {
    let mut dst: [f32; 0] = [];
    let r = tone_map_f32_into(&[], &mut dst, &ToneMapOptions::default());
    assert!(r.is_ok(), "{r:?}");
}

#[test]
fn slices_give_bit_identical_output() {
    // AC10, requester item 4, M12: output depends on each sample alone.
    let mut src = sweep_finite_values();
    let reversed: Vec<f32> = src.iter().rev().copied().collect();
    src.extend(reversed);
    let mut splits: Vec<usize> = (1..)
        .map(|k| k * 4096)
        .take_while(|&s| s < src.len())
        .collect();
    splits.extend(0..64);

    for o in [
        ToneMapOptions::default(),
        opts(2.0, Some(1.0)),
        hable(1.0, None),
    ] {
        let whole = bits(&map(&src, &o));
        for &at in &splits {
            let (a, b) = src.split_at(at);
            let mut sliced = map(a, &o);
            sliced.extend(map(b, &o));
            assert_eq!(bits(&sliced), whole, "{o:?}: split at {at}");
        }
        // Row bands of 3 samples x 7 columns.
        let banded: Vec<f32> = src.chunks(3 * 7).flat_map(|band| map(band, &o)).collect();
        assert_eq!(bits(&banded), whole, "{o:?}: 21-sample row bands");
    }

    // A refusal inside a slice names the index relative to that slice.
    let mut with_nan = [0.5f32; 16];
    with_nan[10] = f32::NAN;
    let (head, tail) = with_nan.split_at(8);
    let o = ToneMapOptions::default();
    let mut dst = vec![0.0f32; tail.len()];
    assert_eq!(map(head, &o).len(), 8);
    assert_non_finite_at(
        tone_map_f32_into(tail, &mut dst, &o),
        2,
        "NaN at whole index 10, slice from 8",
    );
}

#[test]
fn rustdoc_states_the_contract() {
    // AC11, requester items 2, 3, 5 and 6: the doc comment directly above
    // `pub fn tone_map_f32_into` states the formula and the conventions.
    let source = include_str!("../src/tone.rs");
    let lines: Vec<&str> = source.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.starts_with("pub fn tone_map_f32_into("))
        .expect("src/tone.rs declares pub fn tone_map_f32_into");
    let doc: Vec<&str> = lines[..at]
        .iter()
        .rev()
        .take_while(|l| l.trim_start().starts_with("///"))
        .map(|l| l.trim_start().trim_start_matches("///"))
        .collect();
    let doc: String = doc.into_iter().rev().collect::<Vec<_>>().join("\n");
    for phrase in [
        "y = (l * (1.0 + l / (w * w))) / (1.0 + l)",
        "diffuse white",
        "alpha",
        "+0.0",
        "slice",
        "(t * (42.0 * t + 5.0)) / (t * (45.0 * t + 150.0) + 18.0)",
        "h(l) / h(w)",
        "11.2",
    ] {
        assert!(
            doc.contains(phrase),
            "tone_map_f32_into's rustdoc does not state {phrase:?}"
        );
    }
}

#[test]
fn every_sign_and_exponent_never_panics() {
    // AC7, the fuzz substitute (DEC-089 §7): both signs x all 256 exponents x
    // nine mantissas x five option sets x both curves (SPEC-127 AC8), one
    // sample per call.
    let mut option_sets = Vec::new();
    for curve in [ToneMapCurve::ExtendedReinhard, ToneMapCurve::Hable] {
        for (e, w) in [
            (1.0, None),
            (TONE_MAP_PARAM_MIN, Some(TONE_MAP_PARAM_MIN)),
            (TONE_MAP_PARAM_MAX, Some(TONE_MAP_PARAM_MAX)),
            (TONE_MAP_PARAM_MAX, Some(TONE_MAP_PARAM_MIN)),
            (TONE_MAP_PARAM_MIN, Some(TONE_MAP_PARAM_MAX)),
        ] {
            let mut o = opts(e, w);
            o.curve = curve;
            option_sets.push(o);
        }
    }
    let values = sweep_values();
    assert_eq!(values.len(), SWEEP_CASES_PER_OPTION_SET);
    let mut cases = 0usize;
    for o in &option_sets {
        let mut per_sample = Vec::new();
        for &x in &values {
            cases += 1;
            let mut dst = [f32::from_bits(0x3f12_3456)];
            let r = tone_map_f32_into(&[x], &mut dst, o);
            if x.is_finite() {
                assert!(r.is_ok(), "{o:?}: {:#010x} gave {r:?}", x.to_bits());
                let y = dst[0];
                assert!(
                    (0.0..=1.0).contains(&y) && y.to_bits() != 0x8000_0000,
                    "{o:?}: {:#010x} -> {:#010x}",
                    x.to_bits(),
                    y.to_bits()
                );
                per_sample.push(y);
            } else {
                assert_non_finite_at(r, 0, &format!("{o:?}: {:#010x}", x.to_bits()));
            }
        }
        // No state crosses samples: every finite case in one buffer gives the
        // per-sample results.
        let finite: Vec<f32> = values.iter().copied().filter(|v| v.is_finite()).collect();
        assert_eq!(bits(&map(&finite, o)), bits(&per_sample), "{o:?}");
    }
    assert_eq!(cases, 46_080);
}

// ─────────────────────────────────────────────────────────────────────────────
// Hable (`SPEC-127`, `DEC-107`)
// ─────────────────────────────────────────────────────────────────────────────

/// The design probe's nine Hable `(exposure, white_point)` option sets.
fn nine_hable_configs() -> [ToneMapOptions; 9] {
    [
        hable(1.0, Some(11.2)),
        hable(1.0, Some(4.0)),
        hable(1.3, Some(11.2)),
        hable(1.0, Some(1.0)),
        hable(1.0, Some(TONE_MAP_PARAM_MIN)),
        hable(1.0, Some(TONE_MAP_PARAM_MAX)),
        hable(TONE_MAP_PARAM_MAX, Some(11.2)),
        hable(TONE_MAP_PARAM_MIN, Some(11.2)),
        hable(1.3, Some(4.0)),
    ]
}

#[test]
fn hable_anchors_are_exact() {
    // AC1: exact output bits, from the design probe.
    let src = [0.5f32, 1.0, 2.0, 4.0, 8.0, 11.2, 12.0];
    let want = [
        0x3e30_18cfu32,
        0x3e9b_cd48,
        0x3efc_5fd2,
        0x3f36_96c4,
        0x3f6b_0405,
        0x3f80_0000,
        0x3f80_0000,
    ];
    assert_eq!(bits(&map(&src, &hable(1.0, None))), want);
    // The f32 11.2 is below the f64 white point, so it is computed, not
    // saturated, and the ratio rounds to 1.0.
    assert!(f64::from(11.2f32) < 11.2);

    let src = [0.5f32, 1.0, 2.0, 3.0, 4.0];
    let want = [
        0x3e76_e5d8u32,
        0x3eda_716c,
        0x3f30_ebe8,
        0x3f5e_d3c6,
        0x3f80_0000,
    ];
    assert_eq!(bits(&map(&src, &hable(1.0, Some(4.0)))), want);
}

#[test]
fn hable_output_is_in_range_and_monotonic_on_the_strided_sweep() {
    // AC2, at the nine probe option sets.
    let src = strided_sweep();
    for o in nine_hable_configs() {
        let out = map(&src, &o);
        for (x, y) in src.iter().zip(&out) {
            assert!(
                (0.0..=1.0).contains(y) && y.to_bits() != 0x8000_0000,
                "{o:?}: {x:e} -> {y:e} is outside [0, 1]"
            );
        }
        for (pair, xs) in out.windows(2).zip(src.windows(2)) {
            assert!(
                pair[0] <= pair[1],
                "{o:?}: decreasing step {:e} -> {:e} at inputs {:e}, {:e}",
                pair[0],
                pair[1],
                xs[0],
                xs[1]
            );
        }
    }
}

#[test]
fn hable_tiny_inputs_do_not_cancel() {
    // AC3: the cancellation-free form keeps tiny inputs (the post's literal
    // form gives 0 at 1e-30).
    let src = [1e-30f32, f32::from_bits(0x007f_ffff), f32::from_bits(1)];
    let want = [0x0cf8_a0fdu32, 0x0031_088c, 0x0000_0000];
    assert_eq!(bits(&map(&src, &hable(1.0, None))), want);
}

#[test]
fn hable_exposure_scales_before_the_curve() {
    // AC5: exposure multiplies the input, and there is no built-in bias.
    let at_2 = map(&[0.5, 1.0, 2.0, 4.0], &hable(2.0, None));
    let at_1 = map(&[1.0, 2.0, 4.0, 8.0], &hable(1.0, None));
    assert_eq!(bits(&at_2), bits(&at_1));
    assert_eq!(map(&[1.0], &hable(2.0, None))[0].to_bits(), 0x3efc_5fd2);
    // Unbiased: exposure 1 at x = 1 is h(1) / h(w), not h(2) / h(w).
    assert_eq!(map(&[1.0], &hable(1.0, None))[0].to_bits(), 0x3e9b_cd48);
}

#[test]
fn hable_shares_the_clamp_and_the_refusals() {
    // AC6: the clamp to +0.0, and DEC-089 §2's refusals in their order, with
    // dst untouched.
    let negatives = [
        -0.0f32,
        -f32::from_bits(1),
        -f32::MIN_POSITIVE,
        -0.5,
        -1e30,
        f32::MIN,
    ];
    for o in [
        hable(1.0, None),
        hable(TONE_MAP_PARAM_MAX, Some(TONE_MAP_PARAM_MIN)),
    ] {
        assert_eq!(bits(&map(&negatives, &o)), vec![0u32; negatives.len()]);
    }

    let sentinel = f32::from_bits(0x3f12_3456);
    let src = [1.0f32, 2.0, 0.5, f32::NAN, 1.0, 1.0, 1.0, f32::INFINITY];
    let untouched = |dst: &[f32]| dst.iter().all(|v| v.to_bits() == sentinel.to_bits());

    let mut short = [sentinel; 7];
    let r = tone_map_f32_into(&src, &mut short, &hable(0.0, Some(0.0)));
    assert!(
        matches!(r, Err(Error::InvalidToneMapExposure { .. })),
        "{r:?}"
    );
    assert!(untouched(&short));

    let r = tone_map_f32_into(
        &src,
        &mut short,
        &hable(1.0, Some(TONE_MAP_PARAM_MAX * 2.0)),
    );
    assert!(
        matches!(r, Err(Error::InvalidToneMapWhitePoint { .. })),
        "{r:?}"
    );
    assert!(untouched(&short));

    let r = tone_map_f32_into(&src, &mut short, &hable(1.0, None));
    assert!(
        matches!(
            r,
            Err(Error::OutputBufferWrongLength {
                expected: 8,
                actual: 7
            })
        ),
        "{r:?}"
    );
    assert!(untouched(&short));

    let mut exact = [sentinel; 8];
    let r = tone_map_f32_into(&src, &mut exact, &hable(1.0, None));
    assert_non_finite_at(r, 3, "Hable, NaN at 3 and inf at 7");
    assert!(untouched(&exact));
}

#[test]
fn hable_none_uses_white_point_11_2() {
    // AC7: the per-curve default.
    assert_eq!(
        ToneMapCurve::Hable.default_white_point().to_bits(),
        11.2f64.to_bits()
    );
    let src = strided_sweep();
    assert_eq!(
        bits(&map(&src, &hable(1.0, None))),
        bits(&map(&src, &hable(1.0, Some(11.2))))
    );
    // The comparison can fail: white point 4 differs at x = 1.
    assert_eq!(map(&[1.0], &hable(1.0, None))[0].to_bits(), 0x3e9b_cd48);
    assert_eq!(
        map(&[1.0], &hable(1.0, Some(4.0)))[0].to_bits(),
        0x3eda_716c
    );
    assert_eq!(
        ToneMapOptions::default().curve,
        ToneMapCurve::ExtendedReinhard
    );
}

#[test]
fn hable_rustdoc_states_the_source() {
    // AC13: the doc comment directly above the `Hable` variant.
    let source = include_str!("../src/tone.rs");
    let lines: Vec<&str> = source.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.trim() == "Hable,")
        .expect("src/tone.rs declares the Hable variant");
    let doc: Vec<&str> = lines[..at]
        .iter()
        .rev()
        .take_while(|l| l.trim_start().starts_with("///"))
        .map(|l| l.trim_start().trim_start_matches("///"))
        .collect();
    let doc: String = doc.into_iter().rev().collect::<Vec<_>>().join("\n");
    for phrase in [
        "Filmic Tonemapping Operators",
        "2010",
        "A = 0.15",
        "B = 0.50",
        "C = 0.10",
        "D = 0.20",
        "E = 0.02",
        "F = 0.30",
        "W = 11.2",
        "E/F",
        "42.0",
        "ExposureBias",
        "pow",
    ] {
        assert!(
            doc.contains(phrase),
            "the Hable variant's rustdoc does not state {phrase:?}"
        );
    }
}
