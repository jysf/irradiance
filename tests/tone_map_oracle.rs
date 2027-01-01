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
//!
//! # Tunable Hable constants (`SPEC-130`, `DEC-108`)
//!
//! At any other constant set the oracle is a double-double evaluation of the
//! exact operator over a common denominator (Dekker's arithmetic, about 106
//! significant bits, basic `f64` operations only), written from the operator's
//! symbols, not from `src/tone.rs`: `N(t) / G(t)` with
//! `N(t) = t((F − E)A·t + (FC − E)B)` and `G(t) = t(A·t + B) + DF`, which is
//! the operator times `F`; the ratio `N(l)G(w) / (G(l)N(w))` is the curve. Its
//! red-proof runs the designed faults of SPEC-130 AC4, each count exact.

use irradiance::tone::{
    tone_map_f32_into, HableConstants, ToneMapCurve, ToneMapOptions, TONE_MAP_PARAM_MAX,
    TONE_MAP_PARAM_MIN,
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

// ─────────────────────────────────────────────────────────────────────────────
// Tunable Hable constants (`SPEC-130` AC4, `DEC-108`)
// ─────────────────────────────────────────────────────────────────────────────

/// A double-double: `hi + lo`, with `|lo|` at most half an ulp of `hi`.
#[derive(Clone, Copy)]
struct Dd {
    hi: f64,
    lo: f64,
}

/// A plain `f64` as a double-double.
fn dd(v: f64) -> Dd {
    Dd { hi: v, lo: 0.0 }
}

fn neg(x: Dd) -> Dd {
    Dd {
        hi: -x.hi,
        lo: -x.lo,
    }
}

/// Knuth's two-sum: `a + b` exactly.
fn two_sum(a: f64, b: f64) -> Dd {
    let s = a + b;
    let bb = s - a;
    Dd {
        hi: s,
        lo: (a - (s - bb)) + (b - bb),
    }
}

/// The fast two-sum, for `|a| >= |b|`.
fn quick(a: f64, b: f64) -> Dd {
    let s = a + b;
    Dd {
        hi: s,
        lo: b - (s - a),
    }
}

/// Veltkamp's split by `2^27 + 1`.
fn split(a: f64) -> (f64, f64) {
    let c = 134_217_729.0 * a;
    let hi = c - (c - a);
    (hi, a - hi)
}

/// Dekker's exact product, in basic operations (no fused multiply-add).
fn two_prod(a: f64, b: f64) -> Dd {
    let (ah, al) = split(a);
    let (bh, bl) = split(b);
    let p = a * b;
    Dd {
        hi: p,
        lo: ((ah * bh - p) + ah * bl + al * bh) + al * bl,
    }
}

fn add(x: Dd, y: Dd) -> Dd {
    let s = two_sum(x.hi, y.hi);
    let t = two_sum(x.lo, y.lo);
    let s = quick(s.hi, s.lo + t.hi);
    quick(s.hi, s.lo + t.lo)
}

fn mul(x: Dd, y: Dd) -> Dd {
    let p = two_prod(x.hi, y.hi);
    quick(p.hi, p.lo + (x.hi * y.lo + x.lo * y.hi))
}

fn div(x: Dd, y: Dd) -> Dd {
    let q1 = x.hi / y.hi;
    let r = add(x, neg(mul(dd(q1), y)));
    let q2 = r.hi / y.hi;
    let r = add(r, neg(mul(dd(q2), y)));
    let q3 = r.hi / y.hi;
    add(quick(q1, q2), dd(q3))
}

/// The double-double oracle for one input at constants `k`.
fn dd_oracle(x: f32, k: &HableConstants, e: f64, w: f64) -> f32 {
    let (a, b, c, d, ek, f) = (k.a, k.b, k.c, k.d, k.e, k.f);
    let p = mul(two_sum(f, -ek), dd(a));
    let q = mul(add(two_prod(f, c), dd(-ek)), dd(b));
    let df = two_prod(d, f);
    let n = |t: f64| mul(dd(t), add(mul(p, dd(t)), q));
    let g = |t: f64| add(mul(dd(t), add(two_prod(a, t), dd(b))), df);
    if x <= 0.0 {
        return 0.0;
    }
    let l = f64::from(x) * e;
    if l >= w {
        return 1.0;
    }
    round_to_f32(div(mul(n(l), g(w)), mul(g(l), n(w))))
}

/// A non-negative double-double rounded correctly to `f32` (SPEC-130 FU-1).
///
/// `hi as f32` alone rounds a tie to even. When `hi` is exactly the midpoint
/// of two `f32`s and `lo` is not zero, the exact value is not a tie: it lies
/// on `lo`'s side, so the neighbour there is the correct rounding. Anywhere
/// else `|lo|`, at most half an `f64` ulp of `hi`, cannot carry the value
/// across a midpoint, and `hi as f32` is already correct. Basic operations
/// only: the midpoint of two `f32`s is exact in `f64`.
fn round_to_f32(x: Dd) -> f32 {
    let r = x.hi as f32;
    let rf = f64::from(r);
    if x.lo == 0.0 || rf == x.hi {
        return r;
    }
    // The other neighbour of `hi`, on the far side of `r`; `r` is
    // non-negative and finite here, so a step of the bits is a step of one ulp.
    let other = if x.hi > rf {
        f32::from_bits(r.to_bits() + 1)
    } else {
        f32::from_bits(r.to_bits() - 1)
    };
    let mid = (rf + f64::from(other)) / 2.0;
    if x.hi != mid {
        return r;
    }
    let (below, above) = if r < other { (r, other) } else { (other, r) };
    if x.lo > 0.0 {
        above
    } else {
        below
    }
}

/// How many `(input, output)` pairs lie more than 1 ulp from the
/// double-double oracle at `options`.
fn dd_disagreements(inputs: &[f32], outputs: &[f32], options: &ToneMapOptions) -> usize {
    assert_eq!(inputs.len(), outputs.len());
    let (e, w) = hable_params(options);
    inputs
        .iter()
        .zip(outputs)
        .filter(|(&x, &y)| bit_distance(y, dd_oracle(x, &options.hable, e, w)) > 1)
        .count()
}

/// A constant set: the post's, with the given fields.
fn kset(a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) -> HableConstants {
    let mut k = HableConstants::default();
    k.a = a;
    k.b = b;
    k.c = c;
    k.d = d;
    k.e = e;
    k.f = f;
    k
}

/// The probe's constant sets used here, by name.
fn named_sets() -> [(&'static str, HableConstants); 7] {
    let big = TONE_MAP_PARAM_MAX;
    let small = TONE_MAP_PARAM_MIN;
    [
        ("K0 post", HableConstants::default()),
        ("K1 GDC", k1_gdc()),
        ("K2 E0", kset(0.15, 0.50, 0.10, 0.20, 0.0, 0.30)),
        ("K3 C1", kset(0.15, 0.50, 1.0, 0.20, 0.02, 0.30)),
        ("K6 DEGEN", k6_degen()),
        ("K7 BIG", kset(big, big, 1.0, big, 0.0, big)),
        ("K8 SMALL", kset(small, small, small, small, 0.0, small)),
    ]
}

fn k1_gdc() -> HableConstants {
    kset(0.22, 0.30, 0.10, 0.20, 0.01, 0.30)
}

/// K6: E `2^-40` below `F·C`, built as the spec writes it.
fn k6_degen() -> HableConstants {
    kset(
        0.15,
        0.50,
        0.10,
        0.20,
        0.03 * (1.0 - 1.0 / 1_099_511_627_776.0),
        0.30,
    )
}

/// The six single-field sets: the post's with one constant changed.
fn single_field_sets() -> [(char, HableConstants); 6] {
    let d = HableConstants::default();
    let mut out = [(' ', d); 6];
    for (slot, (letter, value)) in out.iter_mut().zip([
        ('A', 0.22),
        ('B', 0.30),
        ('C', 0.20),
        ('D', 0.30),
        ('E', 0.01),
        ('F', 0.40),
    ]) {
        let mut k = d;
        match letter {
            'A' => k.a = value,
            'B' => k.b = value,
            'C' => k.c = value,
            'D' => k.d = value,
            'E' => k.e = value,
            _ => k.f = value,
        }
        *slot = (letter, k);
    }
    out
}

/// SPEC-130 AC4's eight option sets.
fn eight_configs() -> [(f64, Option<f64>); 8] {
    [
        (1.0, Some(11.2)),
        (1.0, Some(4.0)),
        (1.3, Some(4.0)),
        (1.0, Some(1.0)),
        (1.0, Some(TONE_MAP_PARAM_MIN)),
        (1.0, Some(TONE_MAP_PARAM_MAX)),
        (TONE_MAP_PARAM_MAX, Some(11.2)),
        (TONE_MAP_PARAM_MIN, Some(11.2)),
    ]
}

fn hable_k(k: HableConstants, e: f64, w: Option<f64>) -> ToneMapOptions {
    let mut o = hable(e, w);
    o.hable = k;
    o
}

#[test]
fn hable_tuned_matches_the_double_double_oracle() {
    // SPEC-130 AC4's green run, with more than 10,000 outputs strictly inside
    // (0, 1) at each combination.
    let src = inputs();
    let mut cases = Vec::new();
    for (name, k) in named_sets() {
        for (e, w) in eight_configs() {
            cases.push((name.to_string(), hable_k(k, e, w)));
        }
    }
    for (letter, k) in single_field_sets() {
        cases.push((format!("single-field {letter}"), hable_k(k, 1.0, None)));
    }
    assert_eq!(cases.len(), 62);
    for (name, o) in cases {
        let out = library(&src, &o);
        assert_eq!(dd_disagreements(&src, &out, &o), 0, "{name} {o:?}");
        let inside = out.iter().filter(|&&y| y > 0.0 && y < 1.0).count();
        assert!(
            inside > 10_000,
            "{name} {o:?}: only {inside} outputs strictly inside (0, 1)"
        );
    }
}

#[test]
fn the_double_double_rounds_a_midpoint_by_the_sign_of_lo() {
    // SPEC-130 FU-1. At K1 (1, 11.2) the input `0x000b_8b6c` gives a
    // double-double whose `hi` is exactly the midpoint of the `f32`s
    // `0x0004_6fde` and `0x0004_6fdf`, with `lo` positive. Tie-to-even takes
    // the lower one; the exact value is above the midpoint. Checked in exact
    // rational arithmetic (Python `fractions`, the constants and the inputs as
    // their exact binary values): the exact curve is `0x46fde + 0.5000000000008`
    // quanta of `2^-149`, so it rounds to `0x0004_6fdf`. This is one of the
    // 1,528 inputs at this set where `hi as f32` and the correct rounding differ.
    let k = k1_gdc();
    let x = f32::from_bits(0x000b_8b6c);
    let (a, b, c, d, ek, f) = (k.a, k.b, k.c, k.d, k.e, k.f);
    let p = mul(two_sum(f, -ek), dd(a));
    let q = mul(add(two_prod(f, c), dd(-ek)), dd(b));
    let df = two_prod(d, f);
    let n = |t: f64| mul(dd(t), add(mul(p, dd(t)), q));
    let g = |t: f64| add(mul(dd(t), add(two_prod(a, t), dd(b))), df);
    let (l, w) = (f64::from(x), 11.2);
    let r = div(mul(n(l), g(w)), mul(g(l), n(w)));
    let mid =
        (f64::from(f32::from_bits(0x0004_6fde)) + f64::from(f32::from_bits(0x0004_6fdf))) / 2.0;
    assert_eq!(r.hi, mid, "hi is exactly the midpoint");
    assert!(r.lo > 0.0, "lo is above it");
    assert_eq!(
        (r.hi as f32).to_bits(),
        0x0004_6fde,
        "tie-to-even goes down"
    );
    assert_eq!(round_to_f32(r).to_bits(), 0x0004_6fdf);
    assert_eq!(dd_oracle(x, &k, 1.0, 11.2).to_bits(), 0x0004_6fdf);
    // The rounding is unchanged off a midpoint and at a zero `lo`.
    let below = Dd { hi: mid, lo: -r.lo };
    assert_eq!(round_to_f32(below).to_bits(), 0x0004_6fde);
    assert_eq!(round_to_f32(dd(mid)).to_bits(), 0x0004_6fde);
    assert_eq!(
        round_to_f32(Dd {
            hi: 0.75,
            lo: 1e-30
        }),
        0.75
    );
}

// The designed faults, each the general rule (DEC-108 §4) with one fault.

/// Which fault a mutant of the general rule carries.
#[derive(Clone, Copy, PartialEq)]
enum Fault {
    /// None: the rule as written, the mutants' base.
    None,
    /// T2: `q = (F * C - E) * B`, the rounded product.
    RoundedFc,
    /// T7: `q = (fch - E) + fcl`, without the factor B.
    QWithoutB,
}

/// The general rule's once-per-call coefficients `(p, q, A, B, df)`.
fn coefficients(k: &HableConstants, fault: Fault) -> (f64, f64, f64, f64, f64) {
    let p = (k.f - k.e) * k.a;
    let fc = two_prod(k.f, k.c);
    let q = match fault {
        Fault::None => ((fc.hi - k.e) + fc.lo) * k.b,
        Fault::RoundedFc => (k.f * k.c - k.e) * k.b,
        Fault::QWithoutB => (fc.hi - k.e) + fc.lo,
    };
    let df = k.d * k.f;
    (p, q, k.a, k.b, df)
}

/// The general rule's `g` from its coefficients.
fn g_rule(t: f64, c: (f64, f64, f64, f64, f64)) -> f64 {
    let (p, q, a, b, df) = c;
    (t * (p * t + q)) / (t * (a * t + b) + df)
}

/// The per-sample rule with the given curve `g` and normaliser `gw`.
fn per_sample(x: f32, e: f64, w: f64, g: impl Fn(f64) -> f64, gw: f64) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    let l = f64::from(x) * e;
    if l >= w {
        return 1.0;
    }
    (g(l) / gw) as f32
}

/// The general rule with `fault`, for one input.
fn general(x: f32, k: &HableConstants, e: f64, w: f64, fault: Fault) -> f32 {
    let c = coefficients(k, fault);
    per_sample(x, e, w, |t| g_rule(t, c), g_rule(w, c))
}

/// T5: the coefficients in `f64`, then everything in `f32`.
fn general_in_f32(x: f32, k: &HableConstants, e: f64, w: f64) -> f32 {
    let (p, q, a, b, df) = coefficients(k, Fault::None);
    let (p, q, a, b, df) = (p as f32, q as f32, a as f32, b as f32, df as f32);
    let g = |t: f32| (t * (p * t + q)) / (t * (a * t + b) + df);
    if x <= 0.0 {
        return 0.0;
    }
    let l = x * (e as f32);
    if f64::from(l) >= w {
        return 1.0;
    }
    g(l) / g(w as f32)
}

/// A designed fault of SPEC-130 AC4, mapping one input under `options`.
type TunedMutant = fn(f32, &HableConstants, f64, f64) -> f32;

fn t1_constants_ignored(x: f32, _k: &HableConstants, e: f64, w: f64) -> f32 {
    per_sample(x, e, w, h_rule, h_rule(w))
}

fn t2_rounded_fc(x: f32, k: &HableConstants, e: f64, w: f64) -> f32 {
    general(x, k, e, w, Fault::RoundedFc)
}

fn t3_a_and_b_swapped(x: f32, k: &HableConstants, e: f64, w: f64) -> f32 {
    let mut swapped = *k;
    swapped.a = k.b;
    swapped.b = k.a;
    general(x, &swapped, e, w, Fault::None)
}

fn t4_literal_form(x: f32, k: &HableConstants, e: f64, w: f64) -> f32 {
    let kk = [k.a, k.b, k.c, k.d, k.e, k.f];
    per_sample(x, e, w, |t| h_literal(t, kk), h_literal(w, kk))
}

fn t5_in_f32(x: f32, k: &HableConstants, e: f64, w: f64) -> f32 {
    general_in_f32(x, k, e, w)
}

fn t6_normalised_by_the_integer_form(x: f32, k: &HableConstants, e: f64, w: f64) -> f32 {
    let c = coefficients(k, Fault::None);
    per_sample(x, e, w, |t| g_rule(t, c), h_rule(w))
}

fn t7_q_without_b(x: f32, k: &HableConstants, e: f64, w: f64) -> f32 {
    general(x, k, e, w, Fault::QWithoutB)
}

/// T8: the switch to the integer form tests every field but `skip`.
fn t8_switch_skipping(x: f32, k: &HableConstants, e: f64, w: f64, skip: char) -> f32 {
    let d = HableConstants::default();
    let fields = [
        ('A', k.a, d.a),
        ('B', k.b, d.b),
        ('C', k.c, d.c),
        ('D', k.d, d.d),
        ('E', k.e, d.e),
        ('F', k.f, d.f),
    ];
    let looks_default = fields
        .iter()
        .filter(|(letter, _, _)| *letter != skip)
        .all(|(_, got, want)| got == want);
    if looks_default {
        per_sample(x, e, w, h_rule, h_rule(w))
    } else {
        general(x, k, e, w, Fault::None)
    }
}

fn t8_a(x: f32, k: &HableConstants, e: f64, w: f64) -> f32 {
    t8_switch_skipping(x, k, e, w, 'A')
}
fn t8_b(x: f32, k: &HableConstants, e: f64, w: f64) -> f32 {
    t8_switch_skipping(x, k, e, w, 'B')
}
fn t8_c(x: f32, k: &HableConstants, e: f64, w: f64) -> f32 {
    t8_switch_skipping(x, k, e, w, 'C')
}
fn t8_d(x: f32, k: &HableConstants, e: f64, w: f64) -> f32 {
    t8_switch_skipping(x, k, e, w, 'D')
}
fn t8_e(x: f32, k: &HableConstants, e: f64, w: f64) -> f32 {
    t8_switch_skipping(x, k, e, w, 'E')
}
fn t8_f(x: f32, k: &HableConstants, e: f64, w: f64) -> f32 {
    t8_switch_skipping(x, k, e, w, 'F')
}

#[test]
fn the_tuned_hable_oracle_is_red_on_each_designed_fault() {
    let src = inputs();
    let k1 = hable_k(k1_gdc(), 1.0, Some(11.2));
    let k6 = hable_k(k6_degen(), 1.0, Some(11.2));

    // The negative control: the true outputs, and the mutants' base, give 0.
    for o in [k1, k6] {
        assert_eq!(dd_disagreements(&src, &library(&src, &o), &o), 0, "{o:?}");
        let (e, w) = hable_params(&o);
        let base: Vec<f32> = src
            .iter()
            .map(|&x| general(x, &o.hable, e, w, Fault::None))
            .collect();
        assert_eq!(dd_disagreements(&src, &base, &o), 0, "the base at {o:?}");
    }

    // SPEC-130 AC4's table, each count exact.
    let mut mutants: Vec<(String, TunedMutant, ToneMapOptions, usize)> = vec![
        (
            "T1 constants ignored".into(),
            t1_constants_ignored,
            k1,
            16_696,
        ),
        ("T2 the rounded F·C".into(), t2_rounded_fc, k6, 7_961),
        ("T2 at a non-degenerate set".into(), t2_rounded_fc, k1, 0),
        ("T3 A and B swapped".into(), t3_a_and_b_swapped, k1, 16_696),
        (
            "T4 the post's literal form".into(),
            t4_literal_form,
            k1,
            11_868,
        ),
        ("T5 the general form in f32".into(), t5_in_f32, k1, 2_684),
        (
            "T6 normalised by the integer form's h(w)".into(),
            t6_normalised_by_the_integer_form,
            k1,
            16_696,
        ),
        ("T7 q without B".into(), t7_q_without_b, k1, 16_696),
    ];
    let t8: [TunedMutant; 6] = [t8_a, t8_b, t8_c, t8_d, t8_e, t8_f];
    for ((letter, k), mutant) in single_field_sets().into_iter().zip(t8) {
        mutants.push((
            format!("T8 the switch skips {letter}"),
            mutant,
            hable_k(k, 1.0, None),
            16_696,
        ));
    }
    let mut measured = Vec::new();
    for (name, mutant, o, want) in mutants {
        let (e, w) = hable_params(&o);
        let out: Vec<f32> = src.iter().map(|&x| mutant(x, &o.hable, e, w)).collect();
        let n = dd_disagreements(&src, &out, &o);
        eprintln!("{name}: {n} disagreements (pre-registered {want})");
        measured.push((name, n, want));
    }
    for (name, n, want) in measured {
        assert_eq!(
            n, want,
            "{name}: measured {n}, SPEC-130 AC4 pre-registers {want}"
        );
    }

    // The 1-ulp tolerance has teeth: one output moved 1 ulp is no
    // disagreement, and moved 2 ulps is exactly one. Every output strictly
    // inside (0, 1) moved 2 ulps is one disagreement each.
    let truth = library(&src, &k1);
    let inside: Vec<usize> = (0..truth.len())
        .filter(|&i| truth[i] > 0.0 && truth[i] < 1.0)
        .collect();
    let at = *inside.first().expect("an output strictly inside (0, 1)");
    for (step, want) in [(1u32, 0usize), (2, 1)] {
        let mut moved = truth.clone();
        moved[at] = f32::from_bits(moved[at].to_bits() + step);
        assert_eq!(
            dd_disagreements(&src, &moved, &k1),
            want,
            "one output moved {step} ulp(s)"
        );
    }
    for (step, want) in [(1u32, 0usize), (2, 16_696)] {
        let mut moved = truth.clone();
        for &i in &inside {
            moved[i] = f32::from_bits(moved[i].to_bits() + step);
        }
        let n = dd_disagreements(&src, &moved, &k1);
        eprintln!(
            "every inside output moved {step} ulp(s): {n} disagreements (pre-registered {want})"
        );
        assert_eq!(n, want, "every inside output moved {step} ulp(s)");
    }
}
