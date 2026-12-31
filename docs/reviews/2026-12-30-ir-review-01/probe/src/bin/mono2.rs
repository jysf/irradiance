//! EXP03: monochrome from Bayer. Ground truth = 4x-decimated camera RGB from real colour DNGs.
use ir_review_probe::*;
use irradiance::{color::{self, FilterPreset}, demosaic, ifd::Sensor};
struct Scene { name: String, w: usize, h: usize, rgb: Vec<[f64; 3]>, g: [f64; 3], rows: Vec<(&'static str, [f64; 3])> }
const N: usize = 49; // 7x7
fn scene(f: &str, crop: usize) -> Scene {
    let (s, raw) = load(f);
    let c = s.color_filter.as_ref().unwrap(); let pat = [c.pattern[0], c.pattern[1], c.pattern[2], c.pattern[3]];
    let (w, h) = (s.width as usize, s.height as usize);
    let (b, wh) = (s.black_levels.first().copied().unwrap_or(0) as f64, s.white_level.unwrap() as f64);
    let (ot, ol) = s.active_area.map_or((0, 0), |a| (a.top as usize, a.left as usize));
    let asn: Vec<f64> = s.as_shot_neutral.as_ref().unwrap().iter().map(|r| r.num as f64 / r.den as f64).collect();
    let mx = asn.iter().cloned().fold(0.0, f64::max); let g = [asn[0] / mx, asn[1] / mx, asn[2] / mx]; // neutral, max 1
    let (cw, ch) = ((w / 4 - 8).min(crop), (h / 4 - 16).min(crop));
    let (x0, y0) = ((w / 4 - cw) / 2, (h / 4 - ch) / 2);
    let mut rgb = vec![[0.0; 3]; cw * ch];
    let band = ch.div_ceil(12);
    std::thread::scope(|t| for (i, out) in rgb.chunks_mut(band * cw).enumerate() { let raw = &raw; t.spawn(move || for (k, o) in out.iter_mut().enumerate() {
        let (x, y) = (x0 + k % cw, y0 + i * band + k / cw);
        // common centre for all channels, radius-4 tent, normalised per channel (no built-in CA)
        let (cx, cy) = (x as f64 * 4.0 + 1.5, y as f64 * 4.0 + 1.5);
        let (mut a, mut n) = ([0.0; 3], [0.0; 3]);
        for yy in (cy - 4.0).ceil().max(0.0) as usize..=((cy + 4.0) as usize).min(h - 1) { for xx in (cx - 4.0).ceil().max(0.0) as usize..=((cx + 4.0) as usize).min(w - 1) {
            let q = (4.0 - (xx as f64 - cx).abs()) * (4.0 - (yy as f64 - cy).abs()); if q <= 0.0 { continue; }
            let p = pat[(((yy + ot) & 1) * 2) + ((xx + ol) & 1)] as usize;
            a[p] += q * ((raw[yy * w + xx] as f64 - b) / (wh - b)).clamp(0.0, 1.0); n[p] += q; } }
        for c in 0..3 { o[c] = a[c] / n[c]; }
    }); });
    // mix rows folded to white-balanced space: row_i * neutral_i
    let bt = FilterPreset::Yellow.weights(); let r = |n, d| { let mut z = bt[0]; z.num = n; z.den = d; z };
    let mk = |w: [irradiance::ifd::Rational; 3]| { let q = color::mono_mix_row(&s, &w).unwrap(); let v = [q[0] as f64 * asn[0] / 16777216.0, q[1] as f64 * asn[1] / 16777216.0, q[2] as f64 * asn[2] / 16777216.0]; let t = v[0] + v[1] + v[2]; v.map(|x| x / t) };
    let rows = vec![("native121", [0.25, 0.5, 0.25]), ("rec709", mk([r(2126, 10000), r(7152, 10000), r(722, 10000)])), ("red", mk(FilterPreset::Red.weights())), ("ortho", mk(FilterPreset::Ortho.weights()))];
    Scene { name: f.split('/').next().unwrap().into(), w: cw, h: ch, rgb, g, rows }
}
const CFA: [usize; 4] = [0, 1, 1, 2];
fn mosaic(s: &Scene, noise: f64, seed: u64) -> Vec<f64> { // camera space (unbalanced), 0..1
    let mut r = Rng(seed);
    (0..s.w * s.h).map(|i| { let (x, y) = (i % s.w, i / s.w); let v = s.rgb[i][CFA[(y & 1) * 2 + (x & 1)]]; v + if noise > 0.0 { (noise * (2.1e-4 * v + 3.0e-7)).sqrt() * r.n() } else { 0.0 } }).collect()
}
fn ha(tmpl: &Sensor, m: &[f64], w: usize, h: usize) -> Vec<u16> {
    let mut s = tmpl.clone(); s.width = w as u32; s.height = h as u32; s.active_area = None;
    let q: Vec<u16> = m.iter().map(|v| (v * 65535.0 + 0.5).clamp(0.0, 65535.0) as u16).collect();
    let mut d = vec![0u16; w * h * 3]; demosaic::demosaic_into(&s, &q, &mut d).unwrap(); d
}
fn myha(m: &[f64], w: usize, h: usize, full: bool) -> Vec<u16> {
    let q: Vec<i64> = m.iter().map(|v| (v * 65535.0 + 0.5).clamp(0.0, 65535.0) as i64).collect();
    let rf = |v: i64, n: i64| if v < 0 { -v } else if v >= n { 2 * n - 2 - v } else { v };
    let at = |p: &[i64], x: i64, y: i64| p[(rf(y, h as i64) * w as i64 + rf(x, w as i64)) as usize];
    let fd = |a: i64, d: i64| (a + d / 2).div_euclid(d);
    let mut g = vec![0i64; w * h];
    for y in 0..h as i64 { for x in 0..w as i64 { let i = (y as usize) * w + x as usize; if (x + y) & 1 == 1 { g[i] = q[i]; continue; }
        let (c, a, b, n, s) = (q[i], at(&q, x - 1, y), at(&q, x + 1, y), at(&q, x, y - 1), at(&q, x, y + 1));
        let (lh, lv) = (at(&q, x - 2, y) - 2 * c + at(&q, x + 2, y), at(&q, x, y - 2) - 2 * c + at(&q, x, y + 2));
        let (ch, cv) = ((a - b).abs() + lh.abs(), (n - s).abs() + lv.abs()); let (gh, gv) = (2 * (a + b) - lh, 2 * (n + s) - lv);
        g[i] = (if ch < cv { fd(gh, 4) } else if cv < ch { fd(gv, 4) } else { fd(gh + gv, 8) }).clamp(0, 65535); } }
    let k = if full { 2 } else { 1 }; let mut d = vec![0u16; w * h * 3];
    for y in 0..h as i64 { for x in 0..w as i64 { let i = (y as usize) * w + x as usize; d[i * 3 + 1] = g[i] as u16; let gc = g[i];
        let two = |dx: i64, dy: i64| fd(2 * (at(&q, x - dx, y - dy) + at(&q, x + dx, y + dy)) - k * (at(&g, x - dx, y - dy) - 2 * gc + at(&g, x + dx, y + dy)), 4).clamp(0, 65535) as u16;
        if (x + y) & 1 == 1 { let (r, b) = if y & 1 == 0 { ((1, 0), (0, 1)) } else { ((0, 1), (1, 0)) }; d[i * 3] = two(r.0, r.1); d[i * 3 + 2] = two(b.0, b.1); }
        else { let (nw, ne, sw, se) = (at(&q, x - 1, y - 1), at(&q, x + 1, y - 1), at(&q, x - 1, y + 1), at(&q, x + 1, y + 1));
            let lp = at(&g, x - 1, y - 1) - 2 * gc + at(&g, x + 1, y + 1); let ln = at(&g, x + 1, y - 1) - 2 * gc + at(&g, x - 1, y + 1);
            let (dp, dn) = (2 * (nw + se) - k * lp, 2 * (ne + sw) - k * ln); let (cp, cn) = ((se - nw).abs() + lp.abs(), (sw - ne).abs() + ln.abs());
            let v = (if cp < cn { fd(dp, 4) } else if cn < cp { fd(dn, 4) } else { fd(dp + dn, 8) }).clamp(0, 65535) as u16;
            if y & 1 == 0 { d[i * 3] = q[i] as u16; d[i * 3 + 2] = v; } else { d[i * 3 + 2] = q[i] as u16; d[i * 3] = v; } } } }
    d
}
const ARMS: [&str; 6] = ["shipped", "shipped+WB", "patent/2", "patent/2+WB", "linear7x7", "adapt7x7"];
fn cls(m: &[f64], w: usize, i: usize) -> usize { // direction class from local gradients, noise-robust sum over 5x5
    let (mut a, mut b) = (0.0, 0.0); for dy in -2i64..=2 { for dx in -2i64..=2 { let j = (i as i64 + dy * w as i64 + dx) as usize; if dx.abs() < 2 { a += (m[j - 1] - m[j + 1]).abs(); } if dy.abs() < 2 { b += (m[j - w] - m[j + w]).abs(); } } }
    if a > 1.5 * b { 0 } else if b > 1.5 * a { 1 } else { 2 }
}
fn chol(mut a: Vec<f64>, mut b: Vec<f64>) -> Vec<f64> {
    let tr: f64 = (0..N).map(|i| a[i * N + i]).sum::<f64>() / N as f64; for i in 0..N { a[i * N + i] += 1e-7 * tr; }
    for j in 0..N { for k in 0..j { let q = a[j * N + k]; for i in j..N { a[i * N + j] -= a[i * N + k] * q; } } let d = a[j * N + j].sqrt(); for i in j..N { a[i * N + j] /= d; } }
    for i in 0..N { for k in 0..i { b[i] -= a[i * N + k] * b[k]; } b[i] /= a[i * N + i]; }
    for i in (0..N).rev() { for k in i + 1..N { b[i] -= a[k * N + i] * b[k]; } b[i] /= a[i * N + i]; } b
}
type Bank = Vec<Vec<f64>>;
fn patch(m: &[f64], w: usize, i: usize, p: &mut [f64; N]) { for dy in 0..7 { let s = i + dy * w - 3 * w - 3; p[dy * 7..dy * 7 + 7].copy_from_slice(&m[s..s + 7]); } }
struct Acc { a: Vec<Vec<f64>>, b: Vec<Vec<Vec<f64>>> }
fn acc(s: &Scene, noise: f64, classes: usize) -> Acc {
    let m = wb(s, &mosaic(s, noise, 77)); let mut o = Acc { a: vec![vec![0.0; N * N]; 4 * classes], b: vec![vec![vec![0.0; N]; 4 * classes]; 4] }; let mut p = [0.0; N];
    for y in 5..s.h - 5 { for x in 5..s.w - 5 { if (x * 7 + y * 13) % 5 != 0 { continue; } let i = y * s.w + x; patch(&m, s.w, i, &mut p);
        let e = 1.0 / (truth(s, i, &s.rows[0].1).max(0.0) + 0.02); let k = (y & 1) * 2 + (x & 1) + 4 * if classes > 1 { cls(&m, s.w, i) } else { 0 };
        for r in 0..N { let q = p[r] * e; for c in 0..=r { o.a[k][r * N + c] += q * p[c]; } }
        for wi in 0..4 { let t = truth(s, i, &s.rows[wi].1) * e; for r in 0..N { o.b[wi][k][r] += p[r] * t; } } } }
    o
}
fn solve(ac: &[&Acc], wi: usize) -> Bank { let n = ac[0].a.len(); (0..n).map(|k| { let mut a = vec![0.0; N * N]; let mut b = vec![0.0; N]; for j in ac { for (x, y) in a.iter_mut().zip(&j.a[k]) { *x += y; } for (x, y) in b.iter_mut().zip(&j.b[wi][k]) { *x += y; } } chol(a, b) }).collect() }
fn wb(s: &Scene, m: &[f64]) -> Vec<f64> { let mn = s.g.iter().cloned().fold(9.0, f64::min); let k = s.g.map(|v| mn / v); m.iter().enumerate().map(|(i, v)| v * k[CFA[(i / s.w & 1) * 2 + (i % s.w & 1)]]).collect() }
fn truth(s: &Scene, i: usize, w: &[f64; 3]) -> f64 { let mn = s.g.iter().cloned().fold(9.0, f64::min); (0..3).map(|c| w[c] * s.rgb[i][c] * mn / s.g[c]).sum() }
fn apply(b: &Bank, m: &[f64], w: usize, h: usize) -> Vec<f64> { let mut o = vec![0.0; w * h]; let mut p = [0.0; N]; let c = b.len() > 4;
    for y in 5..h - 5 { for x in 5..w - 5 { let i = y * w + x; patch(m, w, i, &mut p); let k = (y & 1) * 2 + (x & 1) + 4 * if c { cls(m, w, i) } else { 0 }; o[i] = b[k].iter().zip(&p).map(|(a, b)| a * b).sum(); } } o }
fn psnr(s: &Scene, e: &[f64], w: &[f64; 3]) -> f64 { let g = |v: f64| v.clamp(0.0, 1.0).powf(1.0 / 2.2); let (mut q, mut n) = (0.0, 0.0); for y in 8..s.h - 8 { for x in 8..s.w - 8 { let i = y * s.w + x; q += (g(e[i]) - g(truth(s, i, w))).powi(2); n += 1.0; } } -10.0 * (q / n).log10() }
fn camera(s: &Scene, m: &[f64], mb: &[f64]) -> Vec<Vec<u16>> { vec![myha(m, s.w, s.h, false), myha(mb, s.w, s.h, false), myha(m, s.w, s.h, true), myha(mb, s.w, s.h, true)] }
fn mix(s: &Scene, d: &[u16], wt: &[f64; 3], balanced: bool) -> Vec<f64> { let mn = s.g.iter().cloned().fold(9.0, f64::min); (0..s.w * s.h).map(|i| (0..3).map(|c| wt[c] * d[i * 3 + c] as f64 / 65535.0 * if balanced { 1.0 } else { mn / s.g[c] }).sum()).collect() }
fn cpsnr(s: &Scene, d: &[u16], bal: bool) -> f64 { let mn = s.g.iter().cloned().fold(9.0, f64::min); let g = |v: f64| v.clamp(0.0, 1.0).powf(1.0 / 2.2); let (mut q, mut n) = (0.0, 0.0);
    for y in 8..s.h - 8 { for x in 8..s.w - 8 { let i = y * s.w + x; for c in 0..3 { let k = mn / s.g[c]; q += (g(d[i * 3 + c] as f64 / 65535.0 * if bal { 1.0 } else { k }) - g(s.rgb[i][c] * k)).powi(2); n += 1.0; } } } -10.0 * (q / n).log10() }
fn main() {
    let (t, _) = load("LEICA-M10/f5381888.dng");
    let files = ["LEICA-M10/f5381888.dng", "LEICA-Q2/L1000750.DNG", "LEICA-Q3-PB/leica_q3_01.dng", "LEICA-SL3-PB/leica_sl3_01.dng", "LEICA-M11-PB/leica_m11_01.dng", "CANON-EOS-5D-MARK-III/5G4A9394.DNG", "NIKON-D300S/_DSC4615.DNG"];
    let sc: Vec<Scene> = files.iter().map(|f| scene(f, 1400)).collect(); let ns = sc.len();
    // controls: (1) probe HA(/4) == irradiance::demosaic_into on every scene; (2) patent/2+WB exact on a neutral grating
    for s in &sc { let m = mosaic(s, 1.0, 5); let bad = ha(&t, &m, s.w, s.h).iter().zip(&myha(&m, s.w, s.h, false)).filter(|(a, b)| a != b).count(); println!("CONTROL {}: probe HA vs irradiance demosaic_into, {bad} differing samples of {}", s.name, m.len() * 3); }
    let mut last: Vec<Vec<Acc>> = vec![];
    for (nl, noise) in [("clean", 0.0), ("ISO1600-like", 1.0), ("ISO6400-like", 4.0)] {
        let r: Vec<(Acc, Acc, Vec<Vec<u16>>, Vec<f64>)> = std::thread::scope(|th| { let hs: Vec<_> = sc.iter().map(|s| th.spawn(move || { let m = mosaic(s, noise, 12345); let mb = wb(s, &m); (acc(s, noise, 1), acc(s, noise, 3), camera(s, &m, &mb), mb) })).collect(); hs.into_iter().map(|h| h.join().unwrap()).collect() });
        println!("\n== {nl}: camera RGB, balanced, gamma-2.2 CPSNR dB"); let mut mean = [0.0; 4];
        for (s, q) in sc.iter().zip(&r) { let v: Vec<f64> = (0..4).map(|k| cpsnr(s, &q.2[k], k % 2 == 1)).collect(); for k in 0..4 { mean[k] += v[k] / ns as f64; } println!("  {:<22} {}", s.name, (0..4).map(|k| format!("{} {:.2}", ARMS[k], v[k])).collect::<Vec<_>>().join("  ")); }
        println!("  MEAN                   {}", (0..4).map(|k| format!("{} {:.2}", ARMS[k], mean[k])).collect::<Vec<_>>().join("  "));
        for wi in 0..4 {
            let p: Vec<Vec<f64>> = std::thread::scope(|th| { let hs: Vec<_> = (0..ns).map(|i| { let (r, sc) = (&r, &sc); th.spawn(move || { let s = &sc[i]; let wt = s.rows[wi].1; let o: Vec<usize> = (0..ns).filter(|&j| j != i).collect();
                let l = solve(&o.iter().map(|&j| &r[j].0).collect::<Vec<_>>(), wi); let a = solve(&o.iter().map(|&j| &r[j].1).collect::<Vec<_>>(), wi);
                let mut v: Vec<f64> = (0..4).map(|k| psnr(s, &mix(s, &r[i].2[k], &wt, k % 2 == 1), &wt)).collect(); v.push(psnr(s, &apply(&l, &r[i].3, s.w, s.h), &wt)); v.push(psnr(s, &apply(&a, &r[i].3, s.w, s.h), &wt)); v }) }).collect(); hs.into_iter().map(|h| h.join().unwrap()).collect() });
            println!("== {nl}, mono weights {} (leave-one-out for the trained arms)   columns: {:?}", sc[0].rows[wi].0, ARMS);
            for (s, v) in sc.iter().zip(&p) { println!("  {:<22} {}", s.name, v.iter().map(|x| format!("{x:6.2}")).collect::<Vec<_>>().join(" ")); }
            let mut wins = [0; 6]; for v in &p { wins[(0..6).max_by(|&a, &b| v[a].partial_cmp(&v[b]).unwrap()).unwrap()] += 1; }
            println!("  MEAN                   {}   best-count {wins:?}", (0..6).map(|k| format!("{:6.2}", p.iter().map(|v| v[k]).sum::<f64>() / ns as f64)).collect::<Vec<_>>().join(" "));
        }
        if noise == 0.0 { let (l, a): (Vec<Acc>, Vec<Acc>) = r.into_iter().map(|q| (q.0, q.1)).unzip(); last = vec![l, a]; }
    }
    println!("\n== gratings, M10 neutral, rec709 mix: amplitude retained / RMS error over amplitude   {:?}", ARMS);
    let (l, a) = (solve(&last[0].iter().collect::<Vec<_>>(), 1), solve(&last[1].iter().collect::<Vec<_>>(), 1));
    for (cn, amp) in [("neutral", [0.3, 0.3, 0.3]), ("green-magenta", [-0.05, 0.3, -0.05]), ("red-only", [0.3, 0.0, 0.0])] { for (dn, kx, ky) in [("horizontal", 1.0, 0.0), ("diagonal", 0.7071, 0.7071)] { for f in [0.15, 0.25, 0.35, 0.45] {
        let (w, h) = (256, 256); let g = sc[0].g; let wt = sc[0].rows[1].1; let mn = g.iter().cloned().fold(9.0, f64::min);
        let rgb = (0..w * h).map(|i| { let ph = (std::f64::consts::TAU * f * (kx * (i % w) as f64 + ky * (i / w) as f64) + 0.3).sin(); [0, 1, 2].map(|c| (0.45 + amp[c] * ph) * g[c]) }).collect();
        let s = Scene { name: "g".into(), w, h, rgb, g, rows: sc[0].rows.clone() }; let a0: f64 = mn * (0..3).map(|c| wt[c] * amp[c]).sum::<f64>();
        let m = mosaic(&s, 0.0, 1); let mb = wb(&s, &m); let cam = camera(&s, &m, &mb); let mut est: Vec<Vec<f64>> = (0..4).map(|k| mix(&s, &cam[k], &wt, k % 2 == 1)).collect(); est.push(apply(&l, &mb, w, h)); est.push(apply(&a, &mb, w, h));
        print!("  {cn:<13} {dn:<10} f={f:.2}:"); for e in &est { let (mut c, mut q, mut n) = (0.0, 0.0, 0.0);
            for y in 8..h - 8 { for x in 8..w - 8 { let i = y * w + x; let ph = (std::f64::consts::TAU * f * (kx * x as f64 + ky * y as f64) + 0.3).sin(); c += 2.0 * e[i] * ph; q += (e[i] - truth(&s, i, &wt)).powi(2); n += 1.0; } }
            print!(" {:5.2}/{:.2}", c / n / a0, (q / n).sqrt() / a0.abs()); } println!();
    } } }
}
