//! SPEC design probe: mutant separation on the designed fixtures, and the cost of the kernel.
//! `kerneldesign mutants` needs no corpus; `kerneldesign time` reads one Q2 Monochrom corpus frame.
use irradiance::develop::*;
use std::time::Instant;
#[derive(Clone, Copy, PartialEq, Debug)]
enum M { Ref, Bilinear, A075, SwapOuter, RowsOnly, NoHalf, NoNeg, TapZero, TapReflect, Unclamped, ColumnsFirst, Fma, Horner }
fn w(t: f64, m: M) -> [f64; 4] {
    let (t2, t3) = (t * t, t * t * t);
    if m == M::A075 { let a = -0.75; return [a * (t3 - 2.0 * t2 + t), (a + 2.0) * t3 - (a + 3.0) * t2 + 1.0, -(a + 2.0) * t3 + (2.0 * a + 3.0) * t2 - a * t, a * (t2 - t3)]; }
    if m == M::Bilinear { return [0.0, 1.0 - t, t, 0.0]; }
    if m == M::Horner { return [0.5 * t * (-1.0 + t * (2.0 - t)), 0.5 * (2.0 + t2 * (3.0 * t - 5.0)), 0.5 * t * (1.0 + t * (4.0 - 3.0 * t)), 0.5 * t2 * (t - 1.0)]; }
    let r = [0.5 * (-t3 + 2.0 * t2 - t), 0.5 * (3.0 * t3 - 5.0 * t2 + 2.0), 0.5 * (-3.0 * t3 + 4.0 * t2 + t), 0.5 * (t3 - t2)];
    match m { M::SwapOuter => [r[3], r[1], r[2], r[0]], M::NoNeg => { let s = r[1] + r[2]; [0.0, r[1] / s, r[2] / s, 0.0] } _ => r }
}
#[inline(always)]
fn sum(a: [f64; 4], v: [f64; 4], m: M) -> f64 {
    if m == M::Fma { return a[3].mul_add(v[3], a[2].mul_add(v[2], a[1].mul_add(v[1], a[0] * v[0]))); }
    ((a[0] * v[0] + a[1] * v[1]) + a[2] * v[2]) + a[3] * v[3]
}
fn idx(i: i64, n: i64, m: M) -> Option<i64> {
    if (0..n).contains(&i) { return Some(i); }
    match m { M::TapZero => None, M::TapReflect => Some(if i < 0 { -i } else { 2 * (n - 1) - i }.clamp(0, n - 1)), _ => Some(i.clamp(0, n - 1)) }
}
fn at(p: &[u16], wd: i64, h: i64, x: f64, y: f64, m: M) -> u16 {
    let (x, y) = (x.clamp(0.0, (wd - 1) as f64), y.clamp(0.0, (h - 1) as f64));
    let (x0, y0) = (x.floor(), y.floor());
    let (a, b) = (w(x - x0, m), w(y - y0, if m == M::RowsOnly { M::Bilinear } else { m }));
    let px = |i: i64, j: i64| match (idx(x0 as i64 + i - 1, wd, m), idx(y0 as i64 + j - 1, h, m)) { (Some(c), Some(r)) => p[(r * wd + c) as usize] as f64, _ => 0.0 };
    let s = if m == M::ColumnsFirst { sum(a, [0, 1, 2, 3].map(|i| sum(b, [0, 1, 2, 3].map(|j| px(i, j)), m)), m) } else { sum(b, [0, 1, 2, 3].map(|j| sum(a, [0, 1, 2, 3].map(|i| px(i, j)), m)), m) };
    let s = if m == M::NoHalf { s } else { s + 0.5 };
    if m == M::Unclamped { return s.floor() as i64 as u16; }
    s.floor().clamp(0.0, 65535.0) as u16
}
struct G { cx: f64, cy: f64, m: f64, kr: [f64; 4] }
impl G {
    fn new(kr: [f64; 4], w: usize, h: usize) -> G { let (cx, cy) = (0.5 * (w - 1) as f64, 0.5 * (h - 1) as f64); G { cx, cy, m: cx.hypot(cy), kr } }
    #[inline(always)]
    fn src(&self, x: usize, y: usize) -> (f64, f64) { let (fx, fy) = (x as f64 - self.cx, y as f64 - self.cy); let (dx, dy) = (fx / self.m, fy / self.m); let r = dx * dx + dy * dy; let k = self.kr; let f = k[0] + k[1] * r + k[2] * r * r + k[3] * r * r * r; (self.cx + f * fx, self.cy + f * fy) }
}
const KR: [f64; 4] = [0.999251106, -0.06137651287726358, -0.09391554139336016, 0.05588200921529175];
fn mutants() {
    let (w0, h0) = (61usize, 47usize);
    let noise: Vec<u16> = (0..w0 * h0).map(|i| { let (x, y) = ((i % w0) as u64, (i / w0) as u64); ((x * 7919 + y * 104_729 + x * y * 31) % 65_536) as u16 }).collect();
    let step: Vec<u16> = (0..w0 * h0).map(|i| if (i % w0) / 4 % 2 == 0 { 0 } else { 65535 }).collect();
    let g = G::new(KR, w0, h0);
    let over = G::new([1.05, 0.0, 0.0, 0.0], w0, h0);
    for (name, p, g) in [("distinct 61x47", &noise, &g), ("full-scale stripes", &step, &g), ("distinct, scale 1.05", &noise, &over)] {
        let run = |m| -> Vec<u16> { (0..w0 * h0).map(|i| { let (x, y) = g.src(i % w0, i / w0); at(p, w0 as i64, h0 as i64, x, y, m) }).collect() };
        let r = run(M::Ref);
        println!("{name}: {} pixels", w0 * h0);
        for m in [M::Bilinear, M::A075, M::SwapOuter, M::RowsOnly, M::NoHalf, M::NoNeg, M::TapZero, M::TapReflect, M::Unclamped, M::ColumnsFirst, M::Fma, M::Horner] {
            let q = run(m); let n = r.iter().zip(&q).filter(|(a, b)| a != b).count(); let d = r.iter().zip(&q).map(|(a, b)| a.abs_diff(*b)).max().unwrap();
            println!("  {m:?}: differs at {n}, largest {d}");
        }
    }
    // Hand-checkable: one bright column of 60000 on 6000, sampled between columns.
    let row: Vec<u16> = (0..64).map(|i| if i % 8 == 4 { 60000 } else { 6000 }).collect();
    for x in [2.5, 2.75, 3.0, 3.25, 3.5, 4.0, 4.5, 5.5] { println!("impulse x={x}: catmull {} bilinear {}", at(&row, 8, 8, x, 3.0, M::Ref), at(&row, 8, 8, x, 3.0, M::Bilinear)); }
}
#[inline(always)]
fn fast(p: &[u16], wd: usize, h: usize, x: f64, y: f64) -> u16 {
    let (mx, my) = ((wd - 1) as f64, (h - 1) as f64);
    let (x, y) = (x.clamp(0.0, mx), y.clamp(0.0, my));
    let (fx, fy) = (x.floor(), y.floor());
    let (a, b) = (w(x - fx, M::Ref), w(y - fy, M::Ref));
    let (x0, y0) = (fx as usize, fy as usize);
    if x0 >= 1 && y0 >= 1 && x0 + 2 < wd && y0 + 2 < h {
        let mut r = [0f64; 4];
        for (j, slot) in r.iter_mut().enumerate() {
            let s = (y0 + j - 1) * wd + x0 - 1;
            if let Some(&[p0, p1, p2, p3]) = p.get(s..s + 4) { *slot = sum(a, [p0 as f64, p1 as f64, p2 as f64, p3 as f64], M::Ref); }
        }
        return (sum(b, r, M::Ref) + 0.5).floor().clamp(0.0, 65535.0) as u16;
    }
    at(p, wd as i64, h as i64, x, y, M::Ref)
}
/// The same kernel, columns first: each column's four rows are blended (four lanes at once), then the row.
#[inline(always)]
fn fast_columns(p: &[u16], wd: usize, h: usize, x: f64, y: f64) -> u16 {
    let (mx, my) = ((wd - 1) as f64, (h - 1) as f64);
    let (x, y) = (x.clamp(0.0, mx), y.clamp(0.0, my));
    let (fx, fy) = (x.floor(), y.floor());
    let (x0, y0) = (fx as usize, fy as usize);
    if x0 >= 1 && y0 >= 1 && x0 + 2 < wd && y0 + 2 < h {
        let (a, b) = (w(x - fx, M::Ref), w(y - fy, M::Ref));
        let s = (y0 - 1) * wd + x0 - 1;
        if let (Some(r0), Some(r1), Some(r2), Some(r3)) = (p.get(s..s + 4), p.get(s + wd..s + wd + 4), p.get(s + 2 * wd..s + 2 * wd + 4), p.get(s + 3 * wd..s + 3 * wd + 4)) {
            let mut c = [0f64; 4];
            for ((((c, r0), r1), r2), r3) in c.iter_mut().zip(r0).zip(r1).zip(r2).zip(r3) { *c = ((b[0] * *r0 as f64 + b[1] * *r1 as f64) + b[2] * *r2 as f64) + b[3] * *r3 as f64; }
            return (sum(a, c, M::Ref) + 0.5).floor().clamp(0.0, 65535.0) as u16;
        }
    }
    at(p, wd as i64, h as i64, x, y, M::ColumnsFirst)
}
#[inline(always)]
fn bil(p: &[u16], wd: usize, h: usize, x: f64, y: f64) -> u16 {
    let (mx, my) = ((wd - 1) as f64, (h - 1) as f64);
    let (x, y) = (x.clamp(0.0, mx), y.clamp(0.0, my));
    let (x0, y0) = (x.floor(), y.floor());
    let (x1, y1, tx, ty) = ((x0 + 1.0).min(mx) as usize, (y0 + 1.0).min(my) as usize, x - x0, y - y0);
    let (x0, y0) = (x0 as usize, y0 as usize);
    let g = |r: usize, c: usize| p.get(r * wd + c).copied().unwrap_or(0) as f64;
    let v0 = g(y0, x0) * (1.0 - tx) + g(y0, x1) * tx;
    let v1 = g(y1, x0) * (1.0 - tx) + g(y1, x1) * tx;
    (v0 * (1.0 - ty) + v1 * ty + 0.5).floor().clamp(0.0, 65535.0) as u16
}
fn pass(p: &[u16], d: &mut [u16], wd: usize, h: usize, threads: usize, kind: u8) {
    let g = &G::new(KR, wd, h);
    let rows = h.div_ceil(threads);
    std::thread::scope(|s| for (b, band) in d.chunks_mut(rows * wd).enumerate() {
        s.spawn(move || for (j, line) in band.chunks_mut(wd).enumerate() {
            let y = b * rows + j;
            if kind == 2 { for (x, o) in line.iter_mut().enumerate() { let (sx, sy) = g.src(x, y); *o = fast_columns(p, wd, h, sx, sy); } } else if kind == 1 { for (x, o) in line.iter_mut().enumerate() { let (sx, sy) = g.src(x, y); *o = fast(p, wd, h, sx, sy); } }
            else { for (x, o) in line.iter_mut().enumerate() { let (sx, sy) = g.src(x, y); *o = bil(p, wd, h, sx, sy); } }
        });
    });
}
fn median(mut f: impl FnMut()) -> f64 { f(); let mut v: Vec<f64> = (0..5).map(|_| { let t = Instant::now(); f(); t.elapsed().as_secs_f64() * 1e3 }).collect(); v.sort_by(f64::total_cmp); v[2] }
fn time() {
    let root = std::path::PathBuf::from(ir_review_probe::images()).join("LEICA-Q2-MONO");
    let mut files: Vec<_> = std::fs::read_dir(&root).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("dng"))).collect();
    files.sort();
    let name = files[0].strip_prefix(ir_review_probe::images()).unwrap().to_str().unwrap().to_owned();
    let (s, raw) = ir_review_probe::load(&name);
    let (ow, oh) = output_dimensions(&s).unwrap();
    let mut out = vec![0u16; (ow * oh) as usize];
    let (wd, h) = (ow as usize, oh as usize);
    let src = raw[..wd * h].to_vec();
    let small: Vec<u16> = src[..400 * 300].to_vec();
    let g = G::new(KR, 400, 300);
    for i in 0..400 * 300 { let (x, y) = g.src(i % 400, i / 400); assert_eq!(fast(&small, 400, 300, x, y), at(&small, 400, 300, x, y, M::Ref)); assert_eq!(fast_columns(&small, 400, 300, x, y), at(&small, 400, 300, x, y, M::ColumnsFirst)); }
    for threads in [1usize, 8] {
        let dev = median(|| develop_with_into_threaded(&s, &raw, &mut out, &DevelopOptions::default(), threads).unwrap());
        let b = median(|| pass(&src, &mut out, wd, h, threads, 0));
        let c1 = median(|| pass(&src, &mut out, wd, h, threads, 1));
        let c = median(|| pass(&src, &mut out, wd, h, threads, 2));
        println!("{threads} threads, {wd}x{h}: develop today {dev:.0} ms; warp pass bilinear {b:.0}, catmull rows first {c1:.0}, columns first {c:.0} ms; predicted develop (columns first) {:.0} ms = {:.2}x", dev - b + c, (dev - b + c) / dev);
    }
}
fn fnv(p: &[u16]) -> u64 { p.iter().flat_map(|v| v.to_le_bytes()).fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)) }
/// The spec's pins and fixtures, with the bilinear half checked against the library itself.
fn pins() {
    // `WarpRect` is non-exhaustive, so take one from a parsed opcode list and set its coefficients.
    let mut list: Vec<u8> = [1u32, 1, 0x0103_0000, 0, 4 + 8 * 8, 1].iter().flat_map(|v| v.to_be_bytes()).collect();
    list.extend([1.0f64, 0.0, 0.0, 0.0, 0.0, 0.0, 0.5, 0.5].iter().flat_map(|v| v.to_be_bytes()));
    let base = irradiance::opcode::parse_warp_rectilinear(&list).unwrap().unwrap();
    let rect = |kr: [f64; 4]| { let mut r = base; r.kr = kr; r };
    let noise: Vec<u16> = (0..61 * 47u64).map(|i| { let (x, y) = (i % 61, i / 61); ((x * 7919 + y * 104_729 + x * y * 31) % 65_536) as u16 }).collect();
    let mut rng = ir_review_probe::Rng(7);
    let uniform: Vec<u16> = (0..1024 * 1024).map(|_| (28_000.0 + 4000.0 * rng.u()) as u16).collect();
    let col = |w: usize, h: usize, lo: u16, hi: u16| -> Vec<u16> { (0..w * h).map(|i| if i % w == 8 { hi } else { lo }).collect() };
    let imp = col(17, 9, 6000, 60000);
    let full = col(17, 9, 0, 65535);
    let edge: Vec<u16> = (0..256 * 9).map(|i| if i % 256 < 128 { 20000 } else { 40000 }).collect();
    let corner: Vec<u16> = (0..256 * 256).map(|i| if i % 256 < 128 || i / 256 < 128 { 20000 } else { 40000 }).collect();
    for (name, p, w, h, kr) in [("distinct 61x47", &noise, 61usize, 47usize, KR), ("distinct 61x47 scale 1.05", &noise, 61, 47, [1.05, 0.0, 0.0, 0.0]), ("impulse scale 0.25", &imp, 17, 9, [0.25, 0.0, 0.0, 0.0]), ("full-scale impulse scale 0.25", &full, 17, 9, [0.25, 0.0, 0.0, 0.0]), ("edge scale 0.01", &edge, 256, 9, [0.01, 0.0, 0.0, 0.0]), ("corner scale 0.01", &corner, 256, 256, [0.01, 0.0, 0.0, 0.0]), ("uniform noise", &uniform, 1024, 1024, [0.999251106, -0.107, 0.0, 0.0])] {
        let g = G::new(kr, w, h);
        let run = |f: &dyn Fn(f64, f64) -> u16| -> Vec<u16> { (0..w * h).map(|i| { let (x, y) = g.src(i % w, i / w); f(x, y) }).collect() };
        let b = run(&|x, y| bil(p, w, h, x, y));
        let c = run(&|x, y| fast_columns(p, w, h, x, y));
        let mut lib = vec![0u16; w * h];
        irradiance::warp::apply_warp_into(&rect(kr), w as u32, h as u32, p, &mut lib).unwrap();
        println!("{name}: probe bilinear == apply_warp_into: {}; bilinear fnv {:#018x}, catmull fnv {:#018x}", b == lib, fnv(&b), fnv(&c));
        if h == 9 && w == 17 { println!("  row 4: bilinear {:?}\n         catmull  {:?}", &b[4 * w..5 * w], &c[4 * w..5 * w]); }
        if w == 256 { println!("  overshoot above the step: bilinear {} catmull {} of 20000", b.iter().max().unwrap() - 40000, c.iter().max().unwrap() - 40000); }
        if w == 1024 { let sd = |v: &[u16]| { let q: Vec<f64> = (32..992).flat_map(|y| (32..992).map(move |x| (x, y))).map(|(x, y)| f64::from(v[y * w + x])).collect(); let m = q.iter().sum::<f64>() / q.len() as f64; (q.iter().map(|x| (x - m).powi(2)).sum::<f64>() / q.len() as f64).sqrt() }; println!("  noise kept: bilinear {:.3} catmull {:.3}", sd(&b) / sd(p), sd(&c) / sd(p)); }
    }
}
fn main() { match std::env::args().nth(1).as_deref() { Some("time") => time(), Some("pins") => pins(), _ => mutants() } }
