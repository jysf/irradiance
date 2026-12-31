//! Leica colour readiness: out-of-sRGB share, white-balance override, colour-to-mono timing.
use ir_review_probe::*;
use irradiance::{color, develop::{self, *}, ifd::Rational};
fn main() {
    for f in ["LEICA-Q2/L1000750.DNG", "LEICA-M10/f5381888.dng", "LEICA-M11-PB/leica_m11_01.dng", "LEICA-Q3-PB/leica_q3_01.dng", "LEICA-SL3-PB/leica_sl3_01.dng"] {
        let (s, raw) = load(f); let n = raw.len();
        let mut p = vec![0f32; n * 3]; color::srgb_linear_plane_f32_into(&s, &raw, &mut p).unwrap();
        let (mut neg, mut over, mut lit) = (0u64, 0u64, 0u64); for t in p.chunks_exact(3) { let m = t[0].max(t[1]).max(t[2]); if m < 0.01 { continue; } lit += 1; if t.iter().any(|v| *v < -0.02 * m) { neg += 1; } if m > 1.0 { over += 1; } } drop(p);
        println!("{f}: of {lit} lit pixels, outside sRGB gamut {:.2}%, above white {:.2}%", 100.0 * neg as f64 / lit as f64, 100.0 * over as f64 / lit as f64);
        let (w, h) = develop::output_dimensions(&s).unwrap(); let mut a = vec![0u16; w as usize * h as usize * 3]; let mut b = a.clone();
        let t = std::time::Instant::now(); color::develop_color_into_threaded(&s, &raw, &mut a, 8).unwrap(); let tc = t.elapsed().as_secs_f64() * 1e3;
        let mut s2 = s.clone(); if let Some(an) = s2.as_shot_neutral.as_mut() { an[0] = Rational { num: an[0].num, den: an[0].den * 2 }; }
        let r = color::develop_color_into_threaded(&s2, &raw, &mut b, 8); let mean = |v: &[u16], c: usize| v.iter().skip(c).step_by(3).map(|x| *x as f64).sum::<f64>() / (v.len() / 3) as f64;
        println!("  colour develop 8 threads {tc:.0} ms; WB override by assigning as_shot_neutral: {r:?}, R/G mean ratio {:.3} -> {:.3}", mean(&a, 0) / mean(&a, 1), mean(&b, 0) / mean(&b, 1));
        let mut o = DevelopOptions::default(); let one = |v: i32| Rational { num: v, den: 10000 }; o.mono_mix = Some([one(2126), one(7152), one(722)]);
        let mut m = vec![0u16; w as usize * h as usize]; let t = std::time::Instant::now(); develop::develop_with_into_threaded(&s, &raw, &mut m, &o, 8).unwrap(); println!("  colour to mono (Rec.709 weights) 8 threads {:.0} ms, {w}x{h}, mean {:.0}", t.elapsed().as_secs_f64() * 1e3, m.iter().map(|x| *x as f64).sum::<f64>() / m.len() as f64);
    }
}
