use ir_review_probe::*;
fn main() {
    for f in ["LEICA-Q2-MONO/L1021223.DNG", "LEICA-Q2-MONO/L1026016.DNG", "LEICA-Q2-MONO/L1026192.DNG", "LEICA-M-MONOCHROM/L1000622.DNG", "LEICA-M-MONOCHROM-TYP246/M2462362.DNG", "PENTAX-K3III-MONO/K3III.DNG"] {
        let (s, raw) = load(f);
        let (w, h) = (s.width as usize, s.height as usize);
        let (b, wh) = (s.black_level.unwrap() as f64, s.white_level.unwrap() as f64);
        let (t, l, bo, r) = s.active_area.map_or((0, 0, h, w), |a| (a.top as usize, a.left as usize, a.bottom as usize, a.right as usize));
        let n = ((bo - t) * (r - l)) as f64;
        let (mut lt, mut eq, mut ge, mut min, mut max) = (0u64, 0u64, 0u64, u16::MAX, 0u16);
        for y in t..bo { for &v in &raw[y * w + l..y * w + r] { let x = v as f64; lt += (x < b) as u64; eq += (x == b) as u64; ge += (x >= wh) as u64; min = min.min(v); max = max.max(v); } }
        println!("{f}: black {b} white {wh} min {min} max {max} | below black {:.4}% at black {:.4}% at/above white {:.4}%", lt as f64 / n * 100.0, eq as f64 / n * 100.0, ge as f64 / n * 100.0);
        // clamp bias: 32x32 blocks by true mean above black
        let mut bins = vec![(0.0, 0.0, 0usize, 0.0); 5]; let edges = [0.0, 2.0, 8.0, 32.0, 128.0, 512.0];
        let mut blocks = vec![];
        for y in (t..bo - 32).step_by(32) { for x in (l..r - 32).step_by(32) {
            let (mut m, mut c, mut dd) = (0.0, 0.0, 0.0);
            for yy in y..y + 32 { for xx in x..x + 32 { let v = raw[yy * w + xx] as f64 - b; m += v; c += v.max(0.0); if xx % 2 == 0 { let d = v - (raw[yy * w + xx + 1] as f64 - b); dd += d * d; } } }
            let (m, c, sd) = (m / 1024.0, c / 1024.0, (dd / 1024.0).sqrt());
            blocks.push((m, sd));
            for i in 0..5 { if (m >= edges[i] || i == 0) && m < edges[i + 1] { bins[i].0 += m; bins[i].1 += c; bins[i].2 += 1; bins[i].3 += sd; } }
        } }
        for i in 0..5 { let q = bins[i]; if q.2 > 0 { let k = q.2 as f64; println!("   blocks mean {:>5}-{:<5} DN above black: n {:>6} true mean {:.2} clamped mean {:.2} bias {:+.2} DN, noise {:.1} DN", edges[i], edges[i + 1], q.2, q.0 / k, q.1 / k, (q.1 - q.0) / k, q.3 / k); } }
        // Poisson-Gaussian fit on the lower envelope (10th pct of variance per mean bin)
        let mut pts = vec![];
        for i in 0..24 { let lo = 16.0 * 1.3f64.powi(i); let mut v: Vec<f64> = blocks.iter().filter(|q| q.0 >= lo && q.0 < lo * 1.3).map(|q| q.1 * q.1).collect(); if v.len() > 60 && lo * 1.3 < 0.6 * (wh - b) { pts.push((lo * 1.15, pct(&mut v, 0.1))); } }
        if pts.len() > 3 { // weighted least squares, weight 1/var^2
            let (mut a, mut bb, mut c, mut d, mut e) = (0.0, 0.0, 0.0, 0.0, 0.0);
            for &(x, y) in &pts { let q = 1.0 / (y * y); a += q; bb += q * x; c += q * x * x; d += q * y; e += q * x * y; }
            let det = a * c - bb * bb; let (o, sl) = ((d * c - e * bb) / det, (a * e - bb * d) / det);
            println!("   single-frame envelope fit: var = {sl:.3}*DN + {o:.1}  -> NoiseProfile-style S={:.3e} O={:.3e}", sl / (wh - b), o / (wh - b).powi(2));
        }
        if r < w { let (mut q, mut m) = (vec![], vec![]); for y in 0..h { let z = &raw[y * w + r..y * w + w]; let k = z.len() as f64; let a = z.iter().map(|&v| v as f64).sum::<f64>() / k; m.push(a); q.push(z.iter().map(|&v| (v as f64 - a).powi(2)).sum::<f64>() / (k - 1.0)); }
            let mm = m.iter().sum::<f64>() / m.len() as f64; let sm = (m.iter().map(|v| (v - mm).powi(2)).sum::<f64>() / m.len() as f64).sqrt(); let sp = (q.iter().sum::<f64>() / q.len() as f64).sqrt();
            println!("   {} columns right of ActiveArea: mean {mm:.2}, pixel sigma {sp:.2}, row-mean sigma {sm:.2} (white-noise expectation {:.2})", w - r, sp / ((w - r) as f64).sqrt()); }
    }
}
