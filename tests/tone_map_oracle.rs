//! The extended Reinhard oracle (`SPEC-101` AC6, `DEC-089`) and its
//! red-proof.
//!
//! # The independent form
//!
//! Reinhard, Stark, Shirley, Ferwerda, "Photographic Tone Reproduction for
//! Digital Images" (UUCS-02-01 / SIGGRAPH 2002), §3.1, Eq. 4:
//! `Ld = L·(1 + L/L_white²) / (1 + L)`. Multiplying numerator and denominator
//! by `L_white²` gives `(L·L_white² + L²) / (L_white² + L_white²·L)`, which this
//! oracle evaluates in `f64` and casts once. It is written from the paper's
//! equation, not from `src/tone.rs`, and its operation order differs from the
//! library's, so the two agree only because both compute the same curve: the
//! tolerance is 1 `f32` ulp (the design probe measured 0 everywhere except 2
//! inputs at distance 1, under `(1, 2^24)`).
//!
//! # The red-proof (`DEC-021`'s in-process shape, as in `tests/tone_oracle.rs`)
//!
//! The subject is the comparison over `(input, output)` pairs. A mutant
//! library produces exactly such a pair, so each designed fault is computed in
//! the test and fed to the same comparison; the shipped crate carries no
//! fault switch and no crate copy is rebuilt. The true outputs are the green
//! negative control (`DEC-009`).
//!
//! # Hable (`SPEC-127`, `DEC-107`)
//!
//! John Hable, "Filmic Tonemapping Operators" (filmicworlds.com, 5 May 2010):
//! `h(x) = ((x(Ax + CB) + DE) / (x(Ax + B) + DF)) − E/F` with A 0.15, B 0.50,
//! C 0.10, D 0.20, E 0.02, F 0.30, normalised by `h(W)`. Over a common
//! denominator the `DE·F` and `E·DF` terms cancel, so the oracle evaluates
//! `t((F − E)A·t + (FC − E)B) / (F(t(At + B) + DF))` with the post's decimals
//! as written, not the library's integer coefficients, and compares within 1
//! `f32` ulp. Its red-proof runs the same in-process shape, with each designed
//! fault's exact disagreement count pre-registered in SPEC-127 AC4.

use irradiance::tone::{
    tone_map_f32_into, ToneMapCurve, ToneMapOptions, TONE_MAP_PARAM_MAX, TONE_MAP_PARAM_MIN,
};

fn opts(exposure: f64, white_point: Option<f64>) -> ToneMapOptions {
    let mut o = ToneMapOptions::default();
    o.exposure = exposure;
    o.white_point = white_point;
    o
}

/// The exposure and white point the oracle reads from `options`. `None` is
/// extended Reinhard's published default of 4.0 (`DEC-089` §4), restated
/// here, not read from the library.
fn params(options: &ToneMapOptions) -> (f64, f64) {
    (options.exposure, options.white_point.unwrap_or(4.0))
}

/// Eq. 4 in the expanded form above, for one input.
fn oracle(x: f32, options: &ToneMapOptions) -> f32 {
    let (e, w) = params(options);
    if x <= 0.0 {
        return 0.0;
    }
    let l = f64::from(x) * e;
    if l >= w {
        return 1.0;
    }
    ((l * w * w + l * l) / (w * w + w * w * l)) as f32
}

/// The bit distance between two `f32` outputs; a sign difference (including
/// `-0.0` against `+0.0`) is maximal, so it always disagrees.
fn bit_distance(a: f32, b: f32) -> u32 {
    let (a, b) = (a.to_bits(), b.to_bits());
    if (a ^ b) & 0x8000_0000 != 0 {
        u32::MAX
    } else {
        a.abs_diff(b)
    }
}

/// The oracle: how many `(input, output)` pairs lie more than 1 ulp from Eq. 4.
fn disagreements(inputs: &[f32], outputs: &[f32], options: &ToneMapOptions) -> usize {
    assert_eq!(inputs.len(), outputs.len());
    inputs
        .iter()
        .zip(outputs)
        .filter(|(&x, &y)| bit_distance(y, oracle(x, options)) > 1)
        .count()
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

/// The strided sweep (every 65,537th non-negative finite bit pattern, plus
/// `f32::MAX`), the anchors, and a few negatives and `-0.0`.
fn inputs() -> Vec<f32> {
    let mut v: Vec<f32> = (0u32..=0x7f7f_ffff)
        .step_by(65_537)
        .map(f32::from_bits)
        .collect();
    v.push(f32::MAX);
    v.extend([0.5f32, 1.0, 2.0, 3.0, 4.0, 8.0]);
    v.extend([-0.0f32, -f32::from_bits(1), -0.5, -1.0, -1e30, f32::MIN]);
    v
}

fn library(src: &[f32], options: &ToneMapOptions) -> Vec<f32> {
    let mut dst = vec![0.0f32; src.len()];
    tone_map_f32_into(src, &mut dst, options).expect("a valid call maps");
    dst
}

#[test]
fn extended_reinhard_matches_the_independent_form() {
    // AC6's green run.
    let src = inputs();
    let mut inside = 0usize;
    for o in seven_configs() {
        let out = library(&src, &o);
        assert_eq!(disagreements(&src, &out, &o), 0, "{o:?}");
        inside += out.iter().filter(|&&y| y > 0.0 && y < 1.0).count();
    }
    assert!(
        inside > 10_000,
        "only {inside} outputs strictly inside (0, 1): the comparison is near vacuous"
    );
}

/// Each designed fault as a per-sample mutant library: `(name, mutant, the
/// configuration under which it must be caught)`.
type Mutant = fn(f32, f64, f64) -> f32;

fn m1_simple_reinhard(x: f32, e: f64, w: f64) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    let l = f64::from(x) * e;
    if l >= w {
        return 1.0;
    }
    (l / (1.0 + l)) as f32
}

fn m2_white_not_squared(x: f32, e: f64, w: f64) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    let l = f64::from(x) * e;
    if l >= w {
        return 1.0;
    }
    ((l * (1.0 + l / w)) / (1.0 + l)) as f32
}

fn m3_no_saturation(x: f32, e: f64, w: f64) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    let l = f64::from(x) * e;
    ((l * (1.0 + l / (w * w))) / (1.0 + l)) as f32
}

fn m4_exposure_ignored(x: f32, _e: f64, w: f64) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    let l = f64::from(x);
    if l >= w {
        return 1.0;
    }
    ((l * (1.0 + l / (w * w))) / (1.0 + l)) as f32
}

fn m5_exposure_scales_output(x: f32, e: f64, w: f64) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    let l = f64::from(x);
    if l >= w {
        return e as f32;
    }
    (e * ((l * (1.0 + l / (w * w))) / (1.0 + l))) as f32
}

fn m6_negatives_through_the_formula(x: f32, e: f64, w: f64) -> f32 {
    if x == 0.0 {
        return 0.0;
    }
    let l = f64::from(x) * e;
    if l >= w {
        return 1.0;
    }
    ((l * (1.0 + l / (w * w))) / (1.0 + l)) as f32
}

fn m7_negative_zero_kept(x: f32, e: f64, w: f64) -> f32 {
    if x <= 0.0 {
        return if x.is_sign_negative() { -0.0 } else { 0.0 };
    }
    let l = f64::from(x) * e;
    if l >= w {
        return 1.0;
    }
    ((l * (1.0 + l / (w * w))) / (1.0 + l)) as f32
}

#[test]
fn the_oracle_is_red_on_each_designed_fault() {
    let src = inputs();

    // The negative control: the true outputs give 0 under every configuration.
    for o in seven_configs() {
        assert_eq!(disagreements(&src, &library(&src, &o), &o), 0, "{o:?}");
    }

    let mutants: [(&str, Mutant, ToneMapOptions); 7] = [
        (
            "M1 simple Reinhard",
            m1_simple_reinhard,
            opts(1.0, Some(4.0)),
        ),
        (
            "M2 white not squared",
            m2_white_not_squared,
            opts(1.0, Some(4.0)),
        ),
        (
            "M3 no saturation at w",
            m3_no_saturation,
            opts(1.0, Some(4.0)),
        ),
        (
            "M4 exposure ignored",
            m4_exposure_ignored,
            opts(2.0, Some(4.0)),
        ),
        (
            "M5 exposure scales the output",
            m5_exposure_scales_output,
            opts(2.0, Some(4.0)),
        ),
        (
            "M6 negatives through the formula",
            m6_negatives_through_the_formula,
            opts(1.0, Some(4.0)),
        ),
        ("M7 -0.0 kept", m7_negative_zero_kept, opts(1.0, Some(4.0))),
    ];
    for (name, mutant, o) in mutants {
        let (e, w) = params(&o);
        let out: Vec<f32> = src.iter().map(|&x| mutant(x, e, w)).collect();
        let n = disagreements(&src, &out, &o);
        eprintln!("{name}: {n} disagreements under {o:?}");
        assert!(n > 0, "{name} is not caught under {o:?}");
    }

    // The 1-ulp tolerance has teeth at the output's quantum: one output moved
    // 2 ulps is exactly one disagreement, and moved 1 ulp is none.
    let o = opts(1.0, Some(4.0));
    let truth = library(&src, &o);
    let at = truth
        .iter()
        .position(|&y| y > 0.25 && y < 0.75)
        .expect("an output strictly inside (0, 1)");
    for (step, want) in [(1u32, 0usize), (2, 1)] {
        let mut moved = truth.clone();
        moved[at] = f32::from_bits(moved[at].to_bits() + step);
        assert_eq!(
            disagreements(&src, &moved, &o),
            want,
            "one output moved {step} ulp(s)"
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Hable (`SPEC-127` AC4, `DEC-107`)
// ─────────────────────────────────────────────────────────────────────────────

/// The post's constants, as its decimals.
const A: f64 = 0.15;
const B: f64 = 0.50;
const C: f64 = 0.10;
const D: f64 = 0.20;
const E: f64 = 0.02;
const F: f64 = 0.30;

fn hable(exposure: f64, white_point: Option<f64>) -> ToneMapOptions {
    let mut o = opts(exposure, white_point);
    o.curve = ToneMapCurve::Hable;
    o
}

/// The exposure and white point the Hable oracle reads. `None` is the post's
/// `W = 11.2`, restated here, not read from the library.
fn hable_params(options: &ToneMapOptions) -> (f64, f64) {
    (options.exposure, options.white_point.unwrap_or(11.2))
}

/// The post's operator over a common denominator, from its symbols.
fn hs(t: f64) -> f64 {
    t * ((F - E) * A * t + (F * C - E) * B) / (F * (t * (A * t + B) + D * F))
}

/// The independent form for one input.
fn hable_oracle(x: f32, options: &ToneMapOptions) -> f32 {
    let (e, w) = hable_params(options);
    if x <= 0.0 {
        return 0.0;
    }
    let l = f64::from(x) * e;
    if l >= w {
        return 1.0;
    }
    (hs(l) / hs(w)) as f32
}

/// How many `(input, output)` pairs lie more than 1 ulp from the Hable oracle.
fn hable_disagreements(inputs: &[f32], outputs: &[f32], options: &ToneMapOptions) -> usize {
    assert_eq!(inputs.len(), outputs.len());
    inputs
        .iter()
        .zip(outputs)
        .filter(|(&x, &y)| bit_distance(y, hable_oracle(x, options)) > 1)
        .count()
}

/// The design probe's nine Hable option sets; the first leaves the white point
/// at `None`.
fn nine_hable_configs() -> [ToneMapOptions; 9] {
    [
        hable(1.0, None),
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
fn hable_matches_the_independent_form() {
    // AC4's green run, with more than 10,000 outputs strictly inside (0, 1)
    // at each option set.
    let src = inputs();
    for o in nine_hable_configs() {
        let out = library(&src, &o);
        assert_eq!(hable_disagreements(&src, &out, &o), 0, "{o:?}");
        let inside = out.iter().filter(|&&y| y > 0.0 && y < 1.0).count();
        eprintln!("{o:?}: {inside} outputs strictly inside (0, 1)");
        assert!(
            inside > 10_000,
            "{o:?}: only {inside} outputs strictly inside (0, 1)"
        );
    }
}

// The designed faults, each the library's rule (DEC-107 §3) with one fault.

/// The library's integer form, as the mutants' base.
fn h_rule(t: f64) -> f64 {
    (t * (42.0 * t + 5.0)) / (t * (45.0 * t + 150.0) + 18.0)
}

/// The post's literal form with the given A, B, C, D, E, F.
fn h_literal(t: f64, k: [f64; 6]) -> f64 {
    let [a, b, c, d, e, f] = k;
    ((t * (a * t + c * b) + d * e) / (t * (a * t + b) + d * f)) - e / f
}

fn h1_gdc_slide_constants(x: f32, e: f64, w: f64) -> f32 {
    // A 0.22, B 0.30, E 0.01; C, D and F as in the post.
    let k = [0.22, 0.30, 0.10, 0.20, 0.01, 0.30];
    if x <= 0.0 {
        return 0.0;
    }
    let l = f64::from(x) * e;
    if l >= w {
        return 1.0;
    }
    (h_literal(l, k) / h_literal(w, k)) as f32
}

fn h2_bias_built_in(x: f32, e: f64, w: f64) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    let l = f64::from(x) * e;
    if l >= w {
        return 1.0;
    }
    (h_rule(2.0 * l) / h_rule(w)) as f32
}

fn h3_not_normalised(x: f32, e: f64, w: f64) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    let l = f64::from(x) * e;
    if l >= w {
        return 1.0;
    }
    h_rule(l) as f32
}

fn h4_normalised_at_11_2(x: f32, e: f64, w: f64) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    let l = f64::from(x) * e;
    if l >= w {
        return 1.0;
    }
    (h_rule(l) / h_rule(11.2)) as f32
}

fn h5_no_saturation_no_clamp(x: f32, e: f64, w: f64) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    let l = f64::from(x) * e;
    (h_rule(l) / h_rule(w)) as f32
}

fn h6_reinhard_in_the_hable_arm(x: f32, e: f64, w: f64) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    let l = f64::from(x) * e;
    if l >= w {
        return 1.0;
    }
    ((l * (1.0 + l / (w * w))) / (1.0 + l)) as f32
}

fn h7_exposure_ignored(x: f32, _e: f64, w: f64) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    let l = f64::from(x);
    if l >= w {
        return 1.0;
    }
    (h_rule(l) / h_rule(w)) as f32
}

fn h8_rule_in_f32(x: f32, e: f64, w: f64) -> f32 {
    let h = |t: f32| (t * (42.0 * t + 5.0)) / (t * (45.0 * t + 150.0) + 18.0);
    let (e, w) = (e as f32, w as f32);
    if x <= 0.0 {
        return 0.0;
    }
    let l = x * e;
    if l >= w {
        return 1.0;
    }
    h(l) / h(w)
}

fn h9_literal_form(x: f32, e: f64, w: f64) -> f32 {
    let k = [A, B, C, D, E, F];
    if x <= 0.0 {
        return 0.0;
    }
    let l = f64::from(x) * e;
    if l >= w {
        return 1.0;
    }
    (h_literal(l, k) / h_literal(w, k)) as f32
}

fn h10_negatives_through_the_formula(x: f32, e: f64, w: f64) -> f32 {
    if x == 0.0 {
        return 0.0;
    }
    let l = f64::from(x) * e;
    if l >= w {
        return 1.0;
    }
    (h_rule(l) / h_rule(w)) as f32
}

#[test]
fn the_hable_oracle_is_red_on_each_designed_fault() {
    let src = inputs();

    // The negative control: the true outputs give 0 at every option set.
    for o in nine_hable_configs() {
        assert_eq!(
            hable_disagreements(&src, &library(&src, &o), &o),
            0,
            "{o:?}"
        );
    }

    // SPEC-127 AC4's table, each count exact.
    let mutants: [(&str, Mutant, ToneMapOptions, usize); 11] = [
        (
            "H1 GDC slide constants",
            h1_gdc_slide_constants,
            hable(1.0, Some(11.2)),
            16_696,
        ),
        (
            "H2 exposure bias 2.0 built in",
            h2_bias_built_in,
            hable(1.0, Some(11.2)),
            16_696,
        ),
        (
            "H3 no normalisation by h(w)",
            h3_not_normalised,
            hable(1.0, Some(11.2)),
            16_696,
        ),
        (
            "H4 normalised by h(11.2)",
            h4_normalised_at_11_2,
            hable(1.0, Some(4.0)),
            16_515,
        ),
        (
            "H4 at the default white point",
            h4_normalised_at_11_2,
            hable(1.0, Some(11.2)),
            0,
        ),
        (
            "H5 no saturation and no clamp",
            h5_no_saturation_no_clamp,
            hable(1.0, Some(11.2)),
            15_950,
        ),
        (
            "H6 Reinhard in the Hable arm",
            h6_reinhard_in_the_hable_arm,
            hable(1.0, Some(11.2)),
            16_696,
        ),
        (
            "H7 exposure ignored",
            h7_exposure_ignored,
            hable(2.0, Some(11.2)),
            16_696,
        ),
        (
            "H8 the rule in f32",
            h8_rule_in_f32,
            hable(1.0, Some(11.2)),
            329,
        ),
        (
            "H9 the post's literal form",
            h9_literal_form,
            hable(1.0, Some(11.2)),
            12_028,
        ),
        (
            "H10 negatives through the formula",
            h10_negatives_through_the_formula,
            hable(1.0, Some(11.2)),
            5,
        ),
    ];
    let mut measured = Vec::new();
    for (name, mutant, o, want) in mutants {
        let (e, w) = hable_params(&o);
        let out: Vec<f32> = src.iter().map(|&x| mutant(x, e, w)).collect();
        let n = hable_disagreements(&src, &out, &o);
        eprintln!("{name}: {n} disagreements under {o:?} (pre-registered {want})");
        measured.push((name, n, want));
    }
    for (name, n, want) in measured {
        assert_eq!(
            n, want,
            "{name}: measured {n}, SPEC-127 AC4 pre-registers {want}"
        );
    }

    // The 1-ulp tolerance has teeth: one output moved 2 ulps is exactly one
    // disagreement, and moved 1 ulp is none.
    let o = hable(1.0, None);
    let truth = library(&src, &o);
    let at = truth
        .iter()
        .position(|&y| y > 0.25 && y < 0.75)
        .expect("an output strictly inside (0, 1)");
    for (step, want) in [(1u32, 0usize), (2, 1)] {
        let mut moved = truth.clone();
        moved[at] = f32::from_bits(moved[at].to_bits() + step);
        assert_eq!(
            hable_disagreements(&src, &moved, &o),
            want,
            "one output moved {step} ulp(s)"
        );
    }
}
