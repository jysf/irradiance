//! Tone curve and the three output encoders (`SPEC-019`, `DEC-025`).
//!
//! `develop::develop_into` produces a **scene-linear `u16`** image (`DEC-018`).
//! That is the image; it is not yet the representation a consumer displays. A
//! scene-linear image shown directly is far too dark — the display path needs
//! the output colour space's transfer function. This module is that additive
//! layer, and it does **not** reopen `DEC-018`: `develop_into` is untouched.
//!
//! # The curve — the sRGB OETF, and why
//!
//! The measured Leica Q2 Monochrom frame carries **no** profile tone curve
//! (`SPEC-019` Context: no `ProfileToneCurve`, `LinearizationTable`,
//! `TransferFunction` or `RenderingIntent`; `PhotometricInterpretation =
//! Linear Raw`, one sample). The only transfer between the scene-linear plane
//! and the display-referred sRGB reference (`dnglab analyze --srgb`,
//! `docs/oracle-contract.md`) is therefore the output space's own transfer
//! function: the **sRGB OETF** (opto-electronic transfer function, IEC
//! 61966-2-1). Honouring a per-file profile/linearization curve is the next
//! wave (`SPEC-019` Non-Goals) — there is none here to honour. See `DEC-025`.
//!
//! # Three representations
//!
//! - [`to_linear_f32_into`] — **scene-linear** `f32` in `[0.0, 1.0]`. The tone
//!   curve is **not** applied; this is `develop_into`'s own value rescaled
//!   (`v / 65535.0`).
//! - [`encode_srgb16_into`] — **display-referred** 16-bit sRGB `u16`, directly
//!   comparable to `dnglab analyze --srgb`'s 16-bit sRGB PNM.
//! - [`encode_srgb8_into`] — **display-referred** 8-bit sRGB `u8`.
//!
//! # Determinism — the table is the point (`AC4`/`AC7`, `DEC-002`)
//!
//! The sRGB mapping is a committed, generated const lookup table
//! (`crate::tone_table`, produced by `examples/gen-tone-table.rs`). The
//! library runs **no** `powf`/`exp`/`ln` on the encode path — it does an
//! integer lookup — and `to_linear_f32_into` is a single IEEE division. The
//! transcendental runs exactly once, in the generator, producing committed
//! bytes that are byte-identical on macOS and Linux. Determinism follows from
//! the committed integer table, not from matching a runtime float.
//!
//! # Caller-owned buffers (`DEC-016`)
//!
//! Each encoder writes a `dst` the caller owns and sized, exactly as
//! `plane::unpack_into` / `develop::develop_into` do. The one thing an encoder
//! can check before writing is the length: a `dst` whose length does not equal
//! the `linear` source returns [`Error::OutputBufferWrongLength`] — a typed
//! error, never a panic (`no-panics-on-untrusted-input`).

use crate::tone_table::{SRGB_ENCODE_16, SRGB_ENCODE_8};
use crate::Error;

/// Error unless `dst` holds exactly as many elements as the `linear` source.
///
/// The length is the one precondition the encoders can verify without writing
/// into the caller's buffer; a mismatch is reported, never panicked on.
fn require_matching_length(expected: usize, actual: usize) -> Result<(), Error> {
    if expected != actual {
        return Err(Error::OutputBufferWrongLength { expected, actual });
    }
    Ok(())
}

/// Scene-linear `f32` in `[0.0, 1.0]`: `dst[i] = linear[i] / 65535.0`.
///
/// The tone curve is **not** applied — this is `develop_into`'s scene-linear
/// `u16` output rescaled to `[0.0, 1.0]`, nothing more (`AC1`). `0 → 0.0`,
/// `65535 → 1.0`. The division is the only arithmetic and is IEEE-deterministic
/// (`65535.0` is exactly representable in `f32`), so the output is
/// byte-identical across platforms.
///
/// # Errors
///
/// [`Error::OutputBufferWrongLength`] if `dst.len() != linear.len()`.
pub fn to_linear_f32_into(linear: &[u16], dst: &mut [f32]) -> Result<(), Error> {
    require_matching_length(linear.len(), dst.len())?;
    for (out, &sample) in dst.iter_mut().zip(linear.iter()) {
        *out = f32::from(sample) / 65535.0;
    }
    Ok(())
}

/// Display-referred 16-bit sRGB `u16` via the committed `SRGB_ENCODE_16`
/// table (`AC2`).
///
/// `0 → 0`, `65535 → 65535`; monotonic non-decreasing across the full domain;
/// within ±1 of the analytic sRGB OETF (`tests/tone_oracle.rs`, `AC5`).
/// Directly comparable to `dnglab analyze --srgb`'s 16-bit sRGB PNM.
///
/// # Errors
///
/// [`Error::OutputBufferWrongLength`] if `dst.len() != linear.len()`.
pub fn encode_srgb16_into(linear: &[u16], dst: &mut [u16]) -> Result<(), Error> {
    require_matching_length(linear.len(), dst.len())?;
    for (out, &sample) in dst.iter_mut().zip(linear.iter()) {
        // `sample` is a `u16`, so `usize::from(sample)` is always in
        // `0..=65535` — in bounds for a `[_; 65536]` table. `.get()` keeps the
        // path total without `indexing_slicing`; the `0` fallback is
        // unreachable and exists only to stay panic-free.
        *out = SRGB_ENCODE_16
            .get(usize::from(sample))
            .copied()
            .unwrap_or(0);
    }
    Ok(())
}

/// Display-referred 8-bit sRGB `u8` via the committed `SRGB_ENCODE_8` table
/// (`AC3`).
///
/// `0 → 0`, `65535 → 255`; monotonic non-decreasing; within ±1 of the analytic
/// sRGB OETF (`tests/tone_oracle.rs`, `AC5`); the 8-bit rounding of the same
/// curve [`encode_srgb16_into`] encodes.
///
/// # Errors
///
/// [`Error::OutputBufferWrongLength`] if `dst.len() != linear.len()`.
pub fn encode_srgb8_into(linear: &[u16], dst: &mut [u8]) -> Result<(), Error> {
    require_matching_length(linear.len(), dst.len())?;
    for (out, &sample) in dst.iter_mut().zip(linear.iter()) {
        *out = SRGB_ENCODE_8.get(usize::from(sample)).copied().unwrap_or(0);
    }
    Ok(())
}

/// STUB (SPEC-101 tests-first commit): the real value is set in the build.
pub const TONE_MAP_VERSION: &str = "0";

/// STUB (SPEC-101 tests-first commit).
pub const TONE_MAP_PARAM_MIN: f64 = 0.0;

/// STUB (SPEC-101 tests-first commit).
pub const TONE_MAP_PARAM_MAX: f64 = 1.0;

/// STUB (SPEC-101 tests-first commit).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum ToneMapCurve {
    /// STUB.
    #[default]
    ExtendedReinhard,
}

impl ToneMapCurve {
    /// STUB (SPEC-101 tests-first commit).
    #[must_use]
    pub const fn default_white_point(self) -> f64 {
        match self {
            ToneMapCurve::ExtendedReinhard => 0.0,
        }
    }
}

/// STUB (SPEC-101 tests-first commit).
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct ToneMapOptions {
    /// STUB.
    pub curve: ToneMapCurve,
    /// STUB.
    pub exposure: f64,
    /// STUB.
    pub white_point: Option<f64>,
}

impl Default for ToneMapOptions {
    fn default() -> Self {
        ToneMapOptions {
            curve: ToneMapCurve::ExtendedReinhard,
            exposure: 0.0,
            white_point: Some(0.0),
        }
    }
}

/// STUB (SPEC-101 tests-first commit): returns `Ok(())` and writes nothing.
///
/// # Errors
///
/// None yet.
pub fn tone_map_f32_into(
    src: &[f32],
    dst: &mut [f32],
    options: &ToneMapOptions,
) -> Result<(), Error> {
    let _ = (src, dst, options);
    Ok(())
}

#[cfg(test)]
#[allow(
    // Test code is not a parse/decode path exercised on untrusted input
    // (AGENTS.md §11); the same five lints are allowed here as in the other
    // modules' test blocks and in src/bin/irr.rs.
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::arithmetic_side_effects
)]
mod tests {
    use super::{
        encode_srgb16_into, encode_srgb8_into, to_linear_f32_into, ToneMapCurve, ToneMapOptions,
        TONE_MAP_PARAM_MAX, TONE_MAP_PARAM_MIN, TONE_MAP_VERSION,
    };
    use crate::tone_table::{SRGB_ENCODE_16, SRGB_ENCODE_8};
    use crate::Error;

    // AC4 — the tables are `const`, not `static`. These compile-time
    // assertions fail to compile if either table is downgraded to a `static`
    // (a `static` cannot be read in a `const` context) or resized, so
    // "table-driven const data" is proven at build time, not vacuously.
    const _: () = assert!(SRGB_ENCODE_16.len() == 65536);
    const _: () = assert!(SRGB_ENCODE_8.len() == 65536);
    const _: () = assert!(SRGB_ENCODE_16[0] == 0);
    const _: () = assert!(SRGB_ENCODE_16[65535] == 65535);
    const _: () = assert!(SRGB_ENCODE_8[0] == 0);
    const _: () = assert!(SRGB_ENCODE_8[65535] == 255);

    #[test]
    fn to_linear_f32_maps_endpoints_and_is_pure_rescale() {
        // AC1: 0 -> 0.0, 65535 -> 1.0, and v -> v/65535.0 exactly for a sweep.
        let linear: Vec<u16> = (0..=65535u32).step_by(257).map(|v| v as u16).collect();
        let mut dst = vec![0.0f32; linear.len()];
        to_linear_f32_into(&linear, &mut dst).unwrap();
        for (&v, &out) in linear.iter().zip(dst.iter()) {
            assert_eq!(out, f32::from(v) / 65535.0, "v {v} must rescale exactly");
        }
        // Endpoints, pinned.
        let mut ends = [0.0f32; 2];
        to_linear_f32_into(&[0, 65535], &mut ends).unwrap();
        assert_eq!(ends, [0.0, 1.0]);
    }

    #[test]
    fn encoders_reject_a_wrong_length_destination() {
        // AC1/AC2/AC3: a length mismatch is the typed error, never a panic.
        let linear = [0u16; 4];

        let mut f32_dst = [0.0f32; 3];
        match to_linear_f32_into(&linear, &mut f32_dst) {
            Err(Error::OutputBufferWrongLength { expected, actual }) => {
                assert_eq!((expected, actual), (4, 3));
            }
            other => panic!("expected OutputBufferWrongLength, got {other:?}"),
        }

        let mut u16_dst = [0u16; 5];
        match encode_srgb16_into(&linear, &mut u16_dst) {
            Err(Error::OutputBufferWrongLength { expected, actual }) => {
                assert_eq!((expected, actual), (4, 5));
            }
            other => panic!("expected OutputBufferWrongLength, got {other:?}"),
        }

        let mut u8_dst = [0u8; 0];
        match encode_srgb8_into(&linear, &mut u8_dst) {
            Err(Error::OutputBufferWrongLength { expected, actual }) => {
                assert_eq!((expected, actual), (4, 0));
            }
            other => panic!("expected OutputBufferWrongLength, got {other:?}"),
        }
    }

    #[test]
    fn encoders_write_every_element_on_a_correct_length_buffer() {
        // AC1/AC2/AC3: a correct-length buffer is fully written — no element
        // left at the sentinel. The input mixes low, mid and high samples.
        let linear = [0u16, 1, 205, 30_000, 65_534, 65_535];

        let mut f32_dst = vec![f32::NAN; linear.len()];
        to_linear_f32_into(&linear, &mut f32_dst).unwrap();
        assert!(f32_dst.iter().all(|v| !v.is_nan()), "every f32 written");

        let mut u16_dst = vec![u16::MAX; linear.len()];
        encode_srgb16_into(&linear, &mut u16_dst).unwrap();
        // The first sample (0) encodes to 0, so the sentinel was overwritten.
        assert_eq!(u16_dst[0], 0);
        assert_eq!(u16_dst[linear.len() - 1], 65535);

        let mut u8_dst = vec![u8::MAX; linear.len()];
        encode_srgb8_into(&linear, &mut u8_dst).unwrap();
        assert_eq!(u8_dst[0], 0);
        assert_eq!(u8_dst[linear.len() - 1], 255);
    }

    #[test]
    fn srgb8_matches_srgb16_downscaled_at_anchors() {
        // AC3: the 8-bit table is the 8-bit rounding of the same curve the
        // 16-bit table encodes. At the shared anchors they agree exactly.
        let linear = [0u16, 65535];
        let mut u16_dst = [0u16; 2];
        let mut u8_dst = [0u8; 2];
        encode_srgb16_into(&linear, &mut u16_dst).unwrap();
        encode_srgb8_into(&linear, &mut u8_dst).unwrap();
        assert_eq!((u16_dst[0], u8_dst[0]), (0, 0));
        assert_eq!((u16_dst[1], u8_dst[1]), (65535, 255));
    }

    /// Every call the source scan bans on the shipped path (`SPEC-019` AC4,
    /// widened by `SPEC-101`): the transcendentals, so the `u16` encoders stay
    /// table-driven and the `f32` tone map stays basic-operations `f64`
    /// (`DEC-089` §3), and `.mul_add(`, so no fused multiply-add enters.
    const BANNED_CALLS: [&str; 22] = [
        ".powf(",
        ".powi(",
        ".exp(",
        ".exp2(",
        ".ln(",
        ".log(",
        ".sqrt(",
        ".cbrt(",
        ".log2(",
        ".log10(",
        ".ln_1p(",
        ".exp_m1(",
        ".tanh(",
        ".sinh(",
        ".cosh(",
        ".sin(",
        ".cos(",
        ".tan(",
        ".atan(",
        ".atan2(",
        ".hypot(",
        ".mul_add(",
    ];

    /// The banned calls `code` contains, in `BANNED_CALLS` order.
    fn banned_calls_in(code: &str) -> Vec<&'static str> {
        BANNED_CALLS
            .iter()
            .copied()
            .filter(|call| code.contains(call))
            .collect()
    }

    #[test]
    fn no_transcendental_on_the_encode_path() {
        // AC4 (the source-scan half): neither src/tone.rs nor src/tone_table.rs
        // calls a transcendental (or `mul_add`, SPEC-101) on the shipped path.
        // Comments are stripped first (this module's docs mention `powf` in
        // prose), and the scan asserts it actually read real code — not a
        // vacuous zero-match pass (AGENTS.md §16 rule 2).
        let manifest = env!("CARGO_MANIFEST_DIR");
        for rel in ["src/tone.rs", "src/tone_table.rs"] {
            let text = std::fs::read_to_string(format!("{manifest}/{rel}")).unwrap();
            // Scan the shipped path only — not this test module, whose own
            // token list above literally contains `.powf(` (that match would
            // be the test catching itself, not the library).
            let shipped = text.split("#[cfg(test)]").next().unwrap_or(&text);
            let code: String = shipped
                .lines()
                .map(|line| match line.find("//") {
                    Some(at) => &line[..at],
                    None => line,
                })
                .collect::<Vec<_>>()
                .join("\n");
            assert!(
                !text.is_empty() && code.contains("["),
                "scanned no real code in {rel}"
            );
            let found = banned_calls_in(&code);
            assert!(
                found.is_empty(),
                "{rel} calls {found:?} on the shipped path — the table carries the sRGB curve \
                 and the tone map is basic-operations f64 (DEC-025, DEC-089)"
            );
        }
    }

    #[test]
    fn the_source_scan_catches_every_banned_call() {
        // SPEC-101: the scan's own red run. A planted string holding every
        // token once is reported in full, and each token alone is reported as
        // exactly itself, so no token is shadowed by another (`.tan(` against
        // `.atan(` and `.tanh(`, `.log(` against `.log2(`).
        let planted: String = BANNED_CALLS
            .iter()
            .map(|call| format!("x{call}y)"))
            .collect::<Vec<_>>()
            .join(" ");
        assert_eq!(banned_calls_in(&planted), BANNED_CALLS.to_vec());
        for call in BANNED_CALLS {
            assert_eq!(
                banned_calls_in(&format!("let v = sample{call}2.0);")),
                vec![call],
                "{call} alone"
            );
        }
        assert!(banned_calls_in("let v = a * b + c / d;").is_empty());
    }

    #[test]
    fn tone_map_defaults_are_extended_reinhard_exposure_1_white_none() {
        // SPEC-101 AC12 and DEC-089 §4: the documented defaults.
        let d = ToneMapOptions::default();
        assert_eq!(d.curve, ToneMapCurve::ExtendedReinhard);
        assert_eq!(d.exposure.to_bits(), 1.0f64.to_bits());
        assert_eq!(d.white_point, None);
        assert_eq!(ToneMapCurve::default(), ToneMapCurve::ExtendedReinhard);
        assert_eq!(
            ToneMapCurve::ExtendedReinhard
                .default_white_point()
                .to_bits(),
            4.0f64.to_bits()
        );
        assert_eq!(TONE_MAP_VERSION, "1");
    }

    #[test]
    fn tone_map_param_bounds_are_2_pow_minus_24_and_2_pow_24() {
        // SPEC-101, DEC-089 §4: the closed range [2^-24, 2^24], by bits. An
        // f64 power of two 2^k has biased exponent 1023 + k and a zero
        // mantissa.
        assert_eq!(TONE_MAP_PARAM_MIN.to_bits(), (1023u64 - 24) << 52);
        assert_eq!(TONE_MAP_PARAM_MAX.to_bits(), (1023u64 + 24) << 52);
        // Tied to the computation: at the smallest white point, w*w is
        // 2^-48, a normal f64, so rule 2's l / (w * w) never divides by a
        // subnormal or zero.
        let ww = TONE_MAP_PARAM_MIN * TONE_MAP_PARAM_MIN;
        assert!(ww.is_normal());
        assert_eq!(ww.to_bits(), (1023u64 - 48) << 52);
        // The largest exposure on the largest finite input stays finite.
        assert!((f64::from(f32::MAX) * TONE_MAP_PARAM_MAX).is_finite());
    }
}
