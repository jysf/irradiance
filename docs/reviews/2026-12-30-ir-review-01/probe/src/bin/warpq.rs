use ir_review_probe::*;
use irradiance::{develop::{self, DevelopOptions, Framing}, opcode};
fn main() {
    let (s, real) = load("LEICA-Q2-MONO/L1026192.DNG");
    let a = s.active_area.unwrap();
    let (w, h, sw) = ((a.right - a.left) as usize, (a.bottom - a.top) as usize, s.width as usize);
    let wr = opcode::parse_warp_rectilinear(s.opcode_list_3.as_ref().unwrap()).unwrap().unwrap();
    println!("active {w}x{h}, plane {}x{}, kr {:?} centre {} {}", s.width, s.height, wr.kr, wr.cx, wr.cy);
    let map = Map::new(wr.kr, wr.cx, wr.cy, w, h);
    let mut o = DevelopOptions::default(); o.framing = Framing::FullActiveArea; o.apply_orientation = false;
    let mut o0 = o.clone(); o0.warp_alpha = 0.0;
    let run = |src: &[u16], o: &DevelopOptions| { let mut d = vec![0u16; w * h]; develop::develop_with_into(&s, src, &mut d, o).unwrap(); d };
    let f = |v: &[u16]| v.iter().map(|&x| x as f64).collect::<Vec<_>>();
    // white noise, mid-scale
    let mut r = Rng(0x9E3779B97F4A7C15);
    let noise: Vec<u16> = (0..real.len()).map(|_| (6000.0 + 200.0 * r.n()).round() as u16).collect();
    let n0 = run(&noise, &o0); let n1 = run(&noise, &o);
    let base = { let b = block_std(&f(&n0), w, h, 32); b.iter().map(|t| t.2 * t.2).sum::<f64>() / b.len() as f64 }.sqrt();
    println!("\n[noise] white-noise std after develop / before, 32x32 blocks over the frame");
    for k in [K::Bilinear, K::Catmull, K::Lanczos3] {
        let m = warp(&map, k, &n0, w, h);
        if k == K::Bilinear {
            let bad = m.iter().zip(&n1).filter(|(a, b)| a != b).count();
            println!("  CONTROL probe bilinear vs irradiance develop: {bad} differing pixels of {}", m.len());
        }
        let mut v: Vec<f64> = block_std(&f(&m), w, h, 32).iter().map(|t| t.2 / base).collect();
        println!("  {k:?}: p1 {:.3} p10 {:.3} median {:.3} p90 {:.3} p99 {:.3}", pct(&mut v, 0.01), pct(&mut v, 0.1), pct(&mut v, 0.5), pct(&mut v, 0.9), pct(&mut v, 0.99));
        if k == K::Bilinear {
            // 8-bit map of local noise ratio for viewing
            let b = 16; let bs = block_std(&f(&m), w, h, b); let (mw, mh) = (w / b, h / b);
            let mut pgm = format!("P5 {mw} {mh} 255\n").into_bytes();
            pgm.extend(bs.iter().map(|t| ((t.2 / base) * 220.0).min(255.0) as u8));
            std::fs::write("out/noise_ratio_bilinear.pgm", pgm).unwrap();
        }
    }
    println!("\n[mtf] horizontal sinusoid RMS after / before (32x32 blocks)");
    for fr in [0.125, 0.25, 0.35, 0.40, 0.45] {
        let sp: Vec<u16> = (0..real.len()).map(|i| (8000.0 + 4000.0 * (std::f64::consts::TAU * fr * (i % sw) as f64).sin()).round() as u16).collect();
        let p0 = run(&sp, &o0);
        let b0 = { let b = block_std(&f(&p0), w, h, 32); b.iter().map(|t| t.2 * t.2).sum::<f64>() / b.len() as f64 }.sqrt();
        print!("  f={fr:.3} c/px:");
        for k in [K::Bilinear, K::Catmull, K::Lanczos3] {
            let m = if k == K::Bilinear { run(&sp, &o) } else { warp(&map, k, &p0, w, h) };
            let mut v: Vec<f64> = block_std(&f(&m), w, h, 32).iter().map(|t| t.2 / b0).collect();
            print!("  {k:?} p10 {:.2} med {:.2} p90 {:.2};", pct(&mut v, 0.1), pct(&mut v, 0.5), pct(&mut v, 0.9));
        }
        println!();
    }
    // real frames: flat blocks only, high-frequency (4-neighbour residual) noise
    println!("\n[real] flat-block high-frequency noise, warp on / warp off (same scene position)");
    for file in ["LEICA-Q2-MONO/L1026192.DNG", "LEICA-Q2-MONO/L1026016.DNG", "LEICA-Q2-MONO/L1021223.DNG"] {
        let (s2, raw) = load(file);
        let wr = opcode::parse_warp_rectilinear(s2.opcode_list_3.as_ref().unwrap()).unwrap().unwrap();
        let map = Map::new(wr.kr, wr.cx, wr.cy, w, h);
        let rn = |o: &DevelopOptions| { let mut d = vec![0u16; w * h]; develop::develop_with_into(&s2, &raw, &mut d, o).unwrap(); d };
        let (off, on) = (rn(&o0), rn(&o));
        let hf = |p: &[u16], x0: usize, y0: usize| { let (mut q, mut m) = (0.0, 0.0); for y in y0..y0 + 24 { for x in x0..x0 + 24 {
            let g = |x: usize, y: usize| p[y * w + x] as f64;
            let d = g(x, y) - 0.25 * (g(x - 1, y) + g(x + 1, y) + g(x, y - 1) + g(x, y + 1)); q += d * d; m += g(x, y); } } ((q / 576.0).sqrt(), m / 576.0) };
        let cat = warp(&map, K::Catmull, &off, w, h);
        let mut rows = vec![];
        for y in (8..h - 40).step_by(24) { for x in (8..w - 40).step_by(24) {
            let (sx, sy) = map.src(x + 12, y + 12);
            let (sx, sy) = ((sx - 12.0).max(1.0) as usize, (sy - 12.0).max(1.0) as usize);
            if sx + 26 >= w || sy + 26 >= h { continue; }
            let (a, m) = hf(&off, sx, sy); if m < 1500.0 || m > 50000.0 { continue; }
            // noise/signal rank: flat blocks have the smallest residual relative to sqrt(mean)
            rows.push((a / m.sqrt(), hf(&on, x, y).0 / a, hf(&cat, x, y).0 / a));
        } }
        rows.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap()); rows.truncate(rows.len() / 4);
        let mut b: Vec<f64> = rows.iter().map(|r| r.1).collect(); let mut c: Vec<f64> = rows.iter().map(|r| r.2).collect();
        println!("  {file}: {} blocks  bilinear p10 {:.2} med {:.2} p90 {:.2} | catmull p10 {:.2} med {:.2} p90 {:.2}", b.len(), pct(&mut b, 0.1), pct(&mut b, 0.5), pct(&mut b, 0.9), pct(&mut c, 0.1), pct(&mut c, 0.5), pct(&mut c, 0.9));
    }
    // synthetic DNG for black-box comparison with other engines
    use irradiance::dng::write::{write_to_vec, WriteOptions};
    let mut wo = WriteOptions::default();
    wo.framing = irradiance::dng::write::Framing::StandardCrop; wo.active_area = s.active_area; wo.default_crop = s.default_crop_origin.zip(s.default_crop_size);
    wo.black_level = &s.black_levels; wo.white_level = 16383; wo.unique_camera_model = Some("Synthetic Noise");
    let v = write_to_vec(&noise, s.width, s.height, &wo, 200_000_000).unwrap(); std::fs::write("out/noise_nowarp.dng", v).unwrap();
    wo.opcode_list_3 = s.opcode_list_3.as_deref();
    let v = write_to_vec(&noise, s.width, s.height, &wo, 200_000_000).unwrap(); std::fs::write("out/noise_warp.dng", v).unwrap();
}
