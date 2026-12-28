//! `SPEC-101` AC7's input sweep, shared by `tests/tone_map.rs` (the no-panic
//! sweep, slice invariance) and `tests/determinism.rs` (the tone-map hash
//! input), so both read the same values from one generator.
//!
//! Every sign × every one of the 256 `f32` exponent fields × nine mantissas:
//! `0`, `1`, `2`, `0x40_0000`, `0x7f_ffff` and four from a fixed xorshift
//! seed. That is 4,608 bit patterns, covering ±0, subnormals, `f32::MAX`, ±inf
//! and quiet, signalling and negative NaN payloads (`DEC-089` §7).
//!
//! `dead_code` is allowed for the same reason as in `tests/support/tiff.rs`:
//! each including test binary uses a different subset.
#![allow(dead_code)]

/// The fixed seed of the four pseudo-random mantissas. Changing it changes the
/// determinism hash input, so it is committed, not drawn.
pub const SWEEP_SEED: u32 = 0x5101_0089;

/// The cases per option set: 2 signs × 256 exponents × 9 mantissas.
pub const SWEEP_CASES_PER_OPTION_SET: usize = 2 * 256 * 9;

/// Marsaglia's 32-bit xorshift (13, 17, 5).
fn xorshift32(state: &mut u32) -> u32 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    *state = x;
    x
}

/// The nine 23-bit mantissas, in order.
pub fn sweep_mantissas() -> [u32; 9] {
    let mut state = SWEEP_SEED;
    let mut random = [0u32; 4];
    for m in &mut random {
        *m = xorshift32(&mut state) & 0x7f_ffff;
    }
    [
        0, 1, 2, 0x40_0000, 0x7f_ffff, random[0], random[1], random[2], random[3],
    ]
}

/// Every sweep value, sign-major then exponent then mantissa, finite or not.
pub fn sweep_values() -> Vec<f32> {
    let mantissas = sweep_mantissas();
    let mut out = Vec::with_capacity(SWEEP_CASES_PER_OPTION_SET);
    for sign in [0u32, 1] {
        for exponent in 0u32..256 {
            for &mantissa in &mantissas {
                out.push(f32::from_bits((sign << 31) | (exponent << 23) | mantissa));
            }
        }
    }
    out
}

/// The sweep's finite values, in sweep order.
pub fn sweep_finite_values() -> Vec<f32> {
    sweep_values()
        .into_iter()
        .filter(|v| v.is_finite())
        .collect()
}
