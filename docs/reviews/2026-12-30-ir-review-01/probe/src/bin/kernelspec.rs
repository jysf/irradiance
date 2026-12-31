//! Prototype of the planned Catmull-Rom arithmetic, to check the plan's acceptance numbers.
use ir_review_probe::*;
fn w(t: f64) -> [f64; 4] { let (t2, t3) = (t * t, t * t * t); [0.5 * (-t3 + 2.0 * t2 - t), 0.5 * (3.0 * t3 - 5.0 * t2 + 2.0), 0.5 * (-3.0 * t3 + 4.0 * t2 + t), 0.5 * (t3 - t2)] }
fn at(p: &[u16], wd: usize, h: usize, x: f64, y: f64) -> u16 {
    let (mx, my) = ((wd - 1) as f64, (h - 1) as f64); let (x, y) = (x.clamp(0.0, mx), y.clamp(0.0, my)); let (x0, y0) = (x.floor(), y.floor()); let (a, b) = (w(x - x0), w(y - y0));
    let mut r = [0f64; 4]; for j in 0..4 { let yy = (y0 as i64 + j as i64 - 1).clamp(0, h as i64 - 1) as usize; let v = |i: i64| p[yy * wd + (x0 as i64 + i).clamp(0, wd as i64 - 1) as usize] as f64; r[j] = ((a[0] * v(-1) + a[1] * v(0)) + a[2] * v(1)) + a[3] * v(2); }
    ((((b[0] * r[0] + b[1] * r[1]) + b[2] * r[2]) + b[3] * r[3]) + 0.5).floor().clamp(0.0, 65535.0) as u16
}
fn main() {
    let mut rng = Rng(7); let mut bad = 0u64; for c in 0..=65535u16 { let p = [c; 16]; for _ in 0..40 { if at(&p, 4, 4, 1.0 + rng.u(), 1.0 + rng.u()) != c { bad += 1; } } } println!("constant planes changed: {bad} of {}", 65536 * 40);
    let p: Vec<u16> = (0..64).map(|_| (rng.u() * 65535.0) as u16).collect(); println!("integer coordinates changed: {}", (0..64).filter(|&i| at(&p, 8, 8, (i % 8) as f64, (i / 8) as f64) != p[i]).count());
    println!("weights at 1/2 {:?} at 1/4 {:?}", w(0.5), w(0.25));
    let (lo, hi) = (20000u16, 40000u16); let edge: Vec<u16> = (0..256).map(|i| if i % 16 < 8 { lo } else { hi }).collect(); let corner: Vec<u16> = (0..256).map(|i| if i % 16 < 8 || i / 16 < 8 { lo } else { hi }).collect(); let (mut e, mut c) = (0, 0);
    for i in 0..400 { for j in 0..400 { let (x, y) = (6.0 + i as f64 / 100.0, 6.0 + j as f64 / 100.0); if j == 0 { e = e.max(at(&edge, 16, 16, x, 8.0)); } c = c.max(at(&corner, 16, 16, x, y)); } } println!("max overshoot, straight edge {:.2}% corner {:.2}% of step", (e - hi) as f64 / 200.0, (c - hi) as f64 / 200.0);
    let n = 1024; let src: Vec<u16> = (0..n * n).map(|_| (30000.0 + 1000.0 * rng.n()).round().clamp(0.0, 65535.0) as u16).collect();
    let map = Map::new([0.999251106, -0.107, 0.0, 0.0], 0.5, 0.5, n, n); let var = |f: &dyn Fn(f64, f64) -> u16| { let v: Vec<f64> = (32..n - 32).flat_map(|y| (32..n - 32).map(move |x| (x, y))).map(|(x, y)| { let (a, b) = map.src(x, y); f(a, b) as f64 }).collect(); let m = v.iter().sum::<f64>() / v.len() as f64; (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / v.len() as f64).sqrt() / 1000.0 };
    println!("noise kept, synthetic 1024 plane: catmull {:.3} bilinear {:.3}", var(&|x, y| at(&src, n, n, x, y)), { let m = warp(&map, K::Bilinear, &src, n, n); let mut v = vec![]; for y in 32..n - 32 { v.extend(m[y * n + 32..y * n + n - 32].iter().map(|x| *x as f64)); } let a = v.iter().sum::<f64>() / v.len() as f64; (v.iter().map(|x| (x - a).powi(2)).sum::<f64>() / v.len() as f64).sqrt() / 1000.0 });
}
