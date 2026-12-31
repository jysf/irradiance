use ir_review_probe::*;
use irradiance::opcode;
fn tif(p: &str, n: usize) -> Vec<u16> { let b = std::fs::read(p).unwrap(); b[146..146 + n * 2].chunks(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect() }
fn f32s(p: &str) -> Vec<f64> { std::fs::read(p).unwrap().chunks(4).map(|c| f32::from_le_bytes(c.try_into().unwrap()) as f64).collect() }
fn stat(name: &str, p: &[f64], base: &[f64], w: usize, h: usize) {
    let b = block_std(base, w, h, 32); let b0 = (b.iter().map(|t| t.2 * t.2).sum::<f64>() / b.len() as f64).sqrt();
    let mut v: Vec<f64> = block_std(p, w, h, 32).iter().map(|t| t.2 / b0).collect();
    println!("{name}: p1 {:.3} p10 {:.3} median {:.3} p90 {:.3} p99 {:.3}", pct(&mut v, 0.01), pct(&mut v, 0.1), pct(&mut v, 0.5), pct(&mut v, 0.9), pct(&mut v, 0.99));
}
fn main() {
    let (s, _) = load("LEICA-Q2-MONO/L1026192.DNG");
    let (w, h) = (8392usize, 5632usize);
    let wr = opcode::parse_warp_rectilinear(s.opcode_list_3.as_ref().unwrap()).unwrap().unwrap();
    let map = Map::new(wr.kr, wr.cx, wr.cy, w, h);
    let (n0, n1) = (tif("out/sdk_nowarp.tif", w * h), tif("out/sdk_warp.tif", w * h));
    let f = |v: &[u16]| v.iter().map(|&x| x as f64).collect::<Vec<_>>();
    stat("Adobe SDK 1.7.1 stage 3", &f(&n1), &f(&n0), w, h);
    for k in [K::Bilinear, K::Catmull, K::Lanczos3] {
        let m = warp(&map, k, &n0, w, h);
        let mut d: Vec<f64> = m.iter().zip(&n1).step_by(97).map(|(a, b)| (*a as f64 - *b as f64).abs()).collect();
        println!("  SDK vs probe {k:?}: |diff| median {} p99 {}", pct(&mut d, 0.5), pct(&mut d, 0.99));
    }
    let (aw, ah) = (8368usize, 5584usize);
    let a0 = f32s("out/apple_nowarp.f32");
    stat("Apple decoder 8.dng, lens on", &f32s("out/apple_warp_lens.f32"), &a0, aw, ah);
    stat("Apple decoder 8.dng, lens off", &f32s("out/apple_warp_nolens.f32"), &a0, aw, ah);
    println!("Apple nowarp mean {:.5} (expected {:.5})", a0.iter().sum::<f64>() / a0.len() as f64, (6000.0 - 512.0) / (16383.0 - 512.0));
}
