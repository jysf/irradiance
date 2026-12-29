//! `SPEC-128` — `tone::encode_srgb16_from_f32_into` and
//! `tone::encode_srgb8_from_f32_into`, the display-linear `f32` sRGB encoders
//! (`DEC-105`): the anchors, agreement with the `u16` encoders, the clamp, the
//! integer oracle and its red-proof, the refusals and their order, the
//! no-panic sweep that stands in for a fuzz target, slice invariance and the
//! documented contract.
//!
//! Tier A only: every input is built in-test. The cross-arch hashes are in
//! `tests/determinism.rs`.
//!
//! # The oracle and its red-proof (`DEC-021`'s in-process shape)
//!
//! The integer oracle reads `x` exactly from its bits and rounds `x · 65535`
//! half up in `u128`, written from `DEC-105`'s text, not from `src/tone.rs`.
//! The subject of the red-proof is the comparison over `(input, q)` pairs: each
//! designed fault is computed in the test and fed to the same comparison, so no
//! crate copy is rebuilt. A reference copy of the rule is the green negative
//! control (`DEC-009`).

#[path = "support/tone_map_sweep.rs"]
mod tone_map_sweep;

use irradiance::tone::{
    encode_srgb16_from_f32_into, encode_srgb16_into, encode_srgb8_from_f32_into, encode_srgb8_into,
    to_linear_f32_into,
};
use irradiance::Error;
use tone_map_sweep::{sweep_finite_values, sweep_values, SWEEP_CASES_PER_OPTION_SET};

// ─────────────────────────────────────────────────────────────────────────────
// Helpers
// ─────────────────────────────────────────────────────────────────────────────

/// Encode `src` to 16-bit sRGB, panicking on a refusal.
fn enc16(src: &[f32]) -> Vec<u16> {
    let mut dst = vec![0xa5a5u16; src.len()];
    encode_srgb16_from_f32_into(src, &mut dst).expect("a finite input encodes");
    dst
}

/// Encode `src` to 8-bit sRGB, panicking on a refusal.
fn enc8(src: &[f32]) -> Vec<u8> {
    let mut dst = vec![0xa5u8; src.len()];
    encode_srgb8_from_f32_into(src, &mut dst).expect("a finite input encodes");
    dst
}

/// The existing `u16` encoders applied to `q`: `SRGB_ENCODE_16[q]` and
/// `SRGB_ENCODE_8[q]`, reached through the public API.
fn table16(q: &[u16]) -> Vec<u16> {
    let mut dst = vec![0u16; q.len()];
    encode_srgb16_into(q, &mut dst).expect("matching lengths");
    dst
}

fn table8(q: &[u16]) -> Vec<u8> {
    let mut dst = vec![0u8; q.len()];
    encode_srgb8_into(q, &mut dst).expect("matching lengths");
    dst
}

/// `DEC-105`'s quantiser as integer arithmetic on the bits: `x <= 0 -> 0`,
/// `x >= 1 -> 65535`, otherwise `x · 65535` rounded half up, with `x` read
/// exactly as `m · 2^-shift`. A copy of the unit test's oracle in
/// `src/tone.rs`, because a test binary cannot reach it.
fn integer_oracle(x: f32) -> u16 {
    if x <= 0.0 {
        return 0;
    }
    if x >= 1.0 {
        return 65535;
    }
    let bits = x.to_bits();
    let field = (bits >> 23) & 0xff;
    let mantissa = u128::from(bits & 0x7f_ffff);
    let (m, shift) = if field == 0 {
        (mantissa, 149u32)
    } else {
        (mantissa | (1 << 23), 150 - field)
    };
    let p = m * 65535;
    // p < 2^40, so for shift > 41 the half-up sum stays below 2^shift.
    if shift > 41 {
        return 0;
    }
    u16::try_from((p + (1u128 << (shift - 1))) >> shift).expect("q fits in u16")
}

fn oracle_q(inputs: &[f32]) -> Vec<u16> {
    inputs.iter().map(|&x| integer_oracle(x)).collect()
}

/// AC4's boundary sweep: for every `k` in `0..65535`, the `f32` nearest the
/// boundary between `q = k` and `q = k + 1`, and the bit patterns one below
/// and one above it (196,605 points).
fn boundary_sweep() -> Vec<f32> {
    let mut out = Vec::with_capacity(3 * 65535);
    for k in 0..65535u32 {
        let c = ((f64::from(k) + 0.5) / 65535.0) as f32;
        let b = c.to_bits();
        out.extend([b - 1, b, b + 1].map(f32::from_bits));
    }
    out
}

/// AC4's strided sweep: every 4,099th bit pattern of `0..=0x3f80_0000`.
fn strided_unit_sweep() -> Vec<f32> {
    (0u32..=0x3f80_0000)
        .step_by(4099)
        .map(f32::from_bits)
        .collect()
}

/// The oracle: how many `(input, q)` pairs differ from the integer oracle.
fn disagreements(inputs: &[f32], q_values: &[u16]) -> usize {
    assert_eq!(inputs.len(), q_values.len());
    inputs
        .iter()
        .zip(q_values)
        .filter(|(&x, &q)| q != integer_oracle(x))
        .count()
}

/// Assert `r` is `NonFiniteSrgbEncodeInput` naming `want` (`Error` has no
/// `PartialEq`).
#[track_caller]
fn assert_non_finite_at(r: Result<(), Error>, want: usize, context: &str) {
    match r {
        Err(Error::NonFiniteSrgbEncodeInput { index }) => {
            assert_eq!(index, want, "{context}: wrong index");
        }
        other => panic!(
            "{context}: expected NonFiniteSrgbEncodeInput {{ index: {want} }}, got {other:?}"
        ),
    }
}

/// Assert `r` is `OutputBufferWrongLength { expected, actual }`.
#[track_caller]
fn assert_wrong_length(r: Result<(), Error>, expected: usize, actual: usize, context: &str) {
    match r {
        Err(Error::OutputBufferWrongLength {
            expected: e,
            actual: a,
        }) => assert_eq!((e, a), (expected, actual), "{context}"),
        other => panic!("{context}: expected OutputBufferWrongLength, got {other:?}"),
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Behaviour
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn anchors_encode_through_the_tables() {
    // AC1 through both encoders.
    let below_one = f32::from_bits(1.0f32.to_bits() - 1);
    let src = [
        0.0f32,
        1.0,
        0.5,
        f32::from_bits(0x3700_0080),
        f32::from_bits(0x3700_0081),
        below_one,
        0.75,
    ];
    let q = [0u16, 65535, 32768, 0, 1, 65535, 49151];
    assert_eq!(enc16(&src), table16(&q));
    assert_eq!(enc8(&src), table8(&q));
    // The table ends themselves.
    assert_eq!(enc16(&[0.0, 1.0]), vec![0, 65535]);
    assert_eq!(enc8(&[0.0, 1.0]), vec![0, 255]);
}

#[test]
fn to_linear_f32_output_encodes_like_the_u16_encoders() {
    // AC2: all 65,536 codes, for both encoders (M9 on the 8-bit half).
    let codes: Vec<u16> = (0..=u16::MAX).collect();
    let mut linear = vec![0f32; codes.len()];
    to_linear_f32_into(&codes, &mut linear).expect("matching lengths");
    assert_eq!(enc16(&linear), table16(&codes));
    assert_eq!(enc8(&linear), table8(&codes));
}

#[test]
fn out_of_range_finite_input_clamps() {
    // AC3: negatives and -0.0 to q 0; finite values at or above 1.0 to q 65535.
    let negatives = [
        -0.0f32,
        -f32::from_bits(1),
        -f32::MIN_POSITIVE,
        -0.5,
        -1e30,
        f32::MIN,
    ];
    assert_eq!(enc16(&negatives), vec![0u16; negatives.len()]);
    assert_eq!(enc8(&negatives), vec![0u8; negatives.len()]);
    let above = [1.0f32, 1.5, 1e30, f32::MAX];
    assert_eq!(enc16(&above), vec![65535u16; above.len()]);
    assert_eq!(enc8(&above), vec![255u8; above.len()]);
}

#[test]
fn encoders_match_the_integer_oracle() {
    // AC4 through the table: both encoders equal SRGB_ENCODE_*[oracle(x)]
    // on the boundary and strided sweeps.
    let mut inputs = boundary_sweep();
    inputs.extend(strided_unit_sweep());
    let q = oracle_q(&inputs);
    assert_eq!(enc16(&inputs), table16(&q), "16-bit encoder");
    assert_eq!(enc8(&inputs), table8(&q), "8-bit encoder");
}

/// A reference copy of `DEC-105`'s rule 2, the negative control.
fn reference_rule(x: f32) -> u16 {
    if x <= 0.0 {
        return 0;
    }
    if x >= 1.0 {
        return 65535;
    }
    (f64::from(x) * 65535.0 + 0.5) as u16
}

/// M1: truncation instead of round half up.
fn truncation_mutant(x: f32) -> u16 {
    if x <= 0.0 {
        return 0;
    }
    if x >= 1.0 {
        return 65535;
    }
    (f64::from(x) * 65535.0) as u16
}

/// M2: scale by 65536, clamped to 65535.
fn scale_65536_mutant(x: f32) -> u16 {
    if x <= 0.0 {
        return 0;
    }
    if x >= 1.0 {
        return 65535;
    }
    let q = (f64::from(x) * 65536.0 + 0.5) as u32;
    u16::try_from(q.min(65535)).expect("clamped")
}

/// M3: rule 2 in `f32` arithmetic.
fn f32_arithmetic_mutant(x: f32) -> u16 {
    if x <= 0.0 {
        return 0;
    }
    if x >= 1.0 {
        return 65535;
    }
    (x * 65535.0f32 + 0.5f32) as u16
}

#[test]
fn the_oracle_is_red_on_each_designed_fault() {
    // AC4's red-proof on the boundary sweep, with the design probe's counts.
    let inputs = boundary_sweep();
    assert_eq!(inputs.len(), 196_605);
    let apply = |f: fn(f32) -> u16| inputs.iter().map(|&x| f(x)).collect::<Vec<u16>>();

    // The negative control: the true rule agrees everywhere.
    let truth = apply(reference_rule);
    assert_eq!(disagreements(&inputs, &truth), 0, "the negative control");

    let m1 = disagreements(&inputs, &apply(truncation_mutant));
    let m2 = disagreements(&inputs, &apply(scale_65536_mutant));
    let m3 = disagreements(&inputs, &apply(f32_arithmetic_mutant));
    eprintln!("boundary sweep disagreements: M1 {m1}, M2 {m2}, M3 {m3}");
    assert_eq!(m1, 98_303, "M1 truncation");
    assert_eq!(m2, 98_812, "M2 scale by 65536");
    assert_eq!(m3, 32_768, "M3 f32 arithmetic");

    // One element moved by 1 gives exactly one disagreement.
    let mut moved = truth;
    let at = moved.len() / 2;
    moved[at] = if moved[at] == 0 { 1 } else { moved[at] - 1 };
    assert_eq!(disagreements(&inputs, &moved), 1, "one moved element");
}

// ─────────────────────────────────────────────────────────────────────────────
// Refusals
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn refusals_come_in_rule_order() {
    // AC5, M8: a bad length and a NaN in one call is the length refusal; with
    // the length fixed it is the non-finite refusal.
    let src = [0.1f32, 0.2, f32::NAN, 0.4, 0.5, 0.6, 0.7, 0.8];
    let mut short16 = [0u16; 7];
    assert_wrong_length(
        encode_srgb16_from_f32_into(&src, &mut short16),
        8,
        7,
        "16-bit, length and NaN",
    );
    let mut short8 = [0u8; 7];
    assert_wrong_length(
        encode_srgb8_from_f32_into(&src, &mut short8),
        8,
        7,
        "8-bit, length and NaN",
    );
    let mut dst16 = [0u16; 8];
    assert_non_finite_at(
        encode_srgb16_from_f32_into(&src, &mut dst16),
        2,
        "16-bit, NaN",
    );
    let mut dst8 = [0u8; 8];
    assert_non_finite_at(encode_srgb8_from_f32_into(&src, &mut dst8), 2, "8-bit, NaN");
}

#[test]
fn non_finite_input_names_the_lowest_bad_index() {
    // AC5, M5, M6.
    let nan = f32::NAN;
    let inf = f32::INFINITY;
    let cases: Vec<(&str, Vec<f32>, usize)> = vec![
        (
            "NaN at 3, inf at 7",
            vec![0.1, 0.2, 0.5, nan, 0.3, 0.3, 0.3, inf],
            3,
        ),
        ("-inf at 0", vec![f32::NEG_INFINITY, 0.5, 0.5], 0),
        ("+inf only at the last index", vec![0.5, 0.5, 0.5, inf], 3),
        (
            "quiet NaN with a payload",
            vec![0.5, f32::from_bits(0x7fc0_0001)],
            1,
        ),
        ("negative NaN", vec![0.5, f32::from_bits(0xffc0_0000)], 1),
        ("signalling NaN", vec![0.5, f32::from_bits(0x7f80_0001)], 1),
    ];
    for (label, src, want) in cases {
        let mut dst16 = vec![0u16; src.len()];
        assert_non_finite_at(
            encode_srgb16_from_f32_into(&src, &mut dst16),
            want,
            &format!("16-bit, {label}"),
        );
        let mut dst8 = vec![0u8; src.len()];
        assert_non_finite_at(
            encode_srgb8_from_f32_into(&src, &mut dst8),
            want,
            &format!("8-bit, {label}"),
        );
    }
}

#[test]
fn nothing_is_written_on_any_refusal() {
    // AC5, M7: the bad sample at the last index, so a build that writes as it
    // goes would have written every element before it.
    let mut src = vec![0.5f32; 16];
    *src.last_mut().expect("non-empty") = f32::NAN;

    let mut dst16 = vec![0xa5a5u16; src.len()];
    assert_non_finite_at(encode_srgb16_from_f32_into(&src, &mut dst16), 15, "16-bit");
    assert!(dst16.iter().all(|&v| v == 0xa5a5), "16-bit dst untouched");
    let mut dst8 = vec![0xa5u8; src.len()];
    assert_non_finite_at(encode_srgb8_from_f32_into(&src, &mut dst8), 15, "8-bit");
    assert!(dst8.iter().all(|&v| v == 0xa5), "8-bit dst untouched");

    // The length refusal leaves dst untouched too.
    let finite = vec![0.5f32; 16];
    let mut long16 = vec![0xa5a5u16; 17];
    assert_wrong_length(
        encode_srgb16_from_f32_into(&finite, &mut long16),
        16,
        17,
        "16-bit length",
    );
    assert!(long16.iter().all(|&v| v == 0xa5a5), "16-bit dst untouched");
    let mut long8 = vec![0xa5u8; 17];
    assert_wrong_length(
        encode_srgb8_from_f32_into(&finite, &mut long8),
        16,
        17,
        "8-bit length",
    );
    assert!(long8.iter().all(|&v| v == 0xa5), "8-bit dst untouched");
}

#[test]
fn empty_buffers_are_ok() {
    let mut dst16: [u16; 0] = [];
    assert!(encode_srgb16_from_f32_into(&[], &mut dst16).is_ok());
    let mut dst8: [u8; 0] = [];
    assert!(encode_srgb8_from_f32_into(&[], &mut dst8).is_ok());
}

#[test]
fn every_sign_and_exponent_never_panics() {
    // AC6, the fuzz substitute: SPEC-101's sweep, one sample per call.
    let mut cases16 = 0usize;
    let mut cases8 = 0usize;
    for x in sweep_values() {
        let mut d16 = [0xa5a5u16];
        let r16 = encode_srgb16_from_f32_into(&[x], &mut d16);
        let mut d8 = [0xa5u8];
        let r8 = encode_srgb8_from_f32_into(&[x], &mut d8);
        if x.is_finite() {
            // The oracle is defined on finite input only.
            let want = integer_oracle(x);
            assert!(r16.is_ok(), "{:#010x}: 16-bit refused", x.to_bits());
            assert!(r8.is_ok(), "{:#010x}: 8-bit refused", x.to_bits());
            assert_eq!(d16.to_vec(), table16(&[want]), "{:#010x}", x.to_bits());
            assert_eq!(d8.to_vec(), table8(&[want]), "{:#010x}", x.to_bits());
        } else {
            assert_non_finite_at(r16, 0, &format!("16-bit {:#010x}", x.to_bits()));
            assert_non_finite_at(r8, 0, &format!("8-bit {:#010x}", x.to_bits()));
        }
        cases16 += 1;
        cases8 += 1;
    }
    assert_eq!(cases16, SWEEP_CASES_PER_OPTION_SET);
    assert_eq!(cases8, SWEEP_CASES_PER_OPTION_SET);
}

#[test]
fn slices_give_bit_identical_output() {
    // AC8, M10: output depends on each sample alone. The input is the
    // SPEC-101 sweep's finite values (the second half of tests/determinism.rs's
    // hash input, which also checks its whole input), reversed and appended,
    // plus a ramp across [-0.5, 1.5].
    let mut src = sweep_finite_values();
    let reversed: Vec<f32> = src.iter().rev().copied().collect();
    src.extend(reversed);
    src.extend((0..4096).map(|i| -0.5 + 2.0 * (i as f32) / 4095.0));
    let mut splits: Vec<usize> = (1..)
        .map(|k| k * 4096)
        .take_while(|&s| s < src.len())
        .collect();
    splits.extend(0..64);

    let whole16 = enc16(&src);
    let whole8 = enc8(&src);
    for &at in &splits {
        let (a, b) = src.split_at(at);
        let mut s16 = enc16(a);
        s16.extend(enc16(b));
        assert_eq!(s16, whole16, "16-bit, split at {at}");
        let mut s8 = enc8(a);
        s8.extend(enc8(b));
        assert_eq!(s8, whole8, "8-bit, split at {at}");
    }

    // A refusal inside a slice names the index relative to that slice.
    let mut with_nan = [0.5f32; 16];
    with_nan[10] = f32::NAN;
    let (head, tail) = with_nan.split_at(8);
    assert_eq!(enc16(head).len(), 8);
    let mut dst16 = vec![0u16; tail.len()];
    assert_non_finite_at(
        encode_srgb16_from_f32_into(tail, &mut dst16),
        2,
        "16-bit, NaN at whole index 10, slice from 8",
    );
    let mut dst8 = vec![0u8; tail.len()];
    assert_non_finite_at(
        encode_srgb8_from_f32_into(tail, &mut dst8),
        2,
        "8-bit, NaN at whole index 10, slice from 8",
    );
}

#[test]
fn rustdoc_states_the_contract() {
    // AC10: the doc comment directly above each pub fn states the rule and
    // the conventions.
    let source = include_str!("../src/tone.rs");
    let lines: Vec<&str> = source.lines().collect();
    for name in ["encode_srgb16_from_f32_into", "encode_srgb8_from_f32_into"] {
        let decl = format!("pub fn {name}(");
        let at = lines
            .iter()
            .position(|l| l.starts_with(&decl))
            .unwrap_or_else(|| panic!("src/tone.rs declares pub fn {name}"));
        let doc: Vec<&str> = lines[..at]
            .iter()
            .rev()
            .take_while(|l| l.trim_start().starts_with("///"))
            .map(|l| l.trim_start().trim_start_matches("///"))
            .collect();
        let doc: String = doc.into_iter().rev().collect::<Vec<_>>().join("\n");
        for phrase in [
            "q = (f64::from(x) * 65535.0 + 0.5) as u16",
            "tone_map_f32_into",
            "clip",
            "slice",
        ] {
            assert!(
                doc.contains(phrase),
                "{name}'s rustdoc does not state {phrase:?}"
            );
        }
    }
}
