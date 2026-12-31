//! IR-REVIEW-01 probe helpers. Throwaway research code, never merged into the library.
use irradiance::{ifd::{Container, Sensor}, plane};
/// Corpus root, `$IRRADIANCE_CORPUS_DIR`.
pub fn images() -> String { format!("{}/", std::env::var("IRRADIANCE_CORPUS_DIR").expect("set IRRADIANCE_CORPUS_DIR")) }
pub fn load(rel: &str) -> (Sensor, Vec<u16>) {
    let bytes = std::fs::read(images() + rel).unwrap();
    let c = Container::parse(&bytes).unwrap();
    let s = c.sensor().unwrap();
    let n = plane::validate(&s, c.byte_order(), &bytes, 200_000_000).unwrap();
    let mut raw = vec![0u16; n];
    plane::unpack_into(&s, c.byte_order(), &bytes, &mut raw).unwrap();
    (s, raw)
}
pub struct Rng(pub u64);
impl Rng {
    pub fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn n(&mut self) -> f64 {
        let (a, b) = (self.u().max(1e-300), self.u());
        (-2.0 * a.ln()).sqrt() * (std::f64::consts::TAU * b).cos()
    }
}
pub fn pct(v: &mut [f64], p: f64) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[((v.len() - 1) as f64 * p).round() as usize]
}
pub fn block_std(p: &[f64], w: usize, h: usize, b: usize) -> Vec<(usize, usize, f64)> {
    let mut o = vec![];
    for by in (0..h / b).map(|i| i * b) { for bx in (0..w / b).map(|i| i * b) {
        let (mut s, mut q) = (0.0, 0.0);
        for y in by..by + b { for x in bx..bx + b { let v = p[y * w + x]; s += v; q += v * v; } }
        let n = (b * b) as f64;
        o.push((bx, by, (q / n - (s / n).powi(2)).max(0.0).sqrt()));
    } }
    o
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum K { Bilinear, Catmull, Lanczos3 }
impl K {
    pub fn r(self) -> i64 { match self { K::Bilinear => 1, K::Catmull => 2, K::Lanczos3 => 3 } }
    pub fn w(self, t: f64) -> f64 {
        let a = t.abs();
        match self {
            K::Bilinear => (1.0 - a).max(0.0),
            K::Catmull => if a < 1.0 { 1.5 * a * a * a - 2.5 * a * a + 1.0 } else if a < 2.0 { -0.5 * a * a * a + 2.5 * a * a - 4.0 * a + 2.0 } else { 0.0 },
            K::Lanczos3 => if a < 1e-9 { 1.0 } else if a < 3.0 { let p = std::f64::consts::PI * a; 3.0 * p.sin() * (p / 3.0).sin() / (p * p) } else { 0.0 },
        }
    }
}
/// DNG 6.4.1 radial map (spec formula), evaluated directly.
pub struct Map { pub cx: f64, pub cy: f64, pub m: f64, pub kr: [f64; 4] }
impl Map {
    pub fn new(kr: [f64; 4], cxn: f64, cyn: f64, w: usize, h: usize) -> Map {
        let (x1, y1) = ((w - 1) as f64, (h - 1) as f64);
        let (cx, cy) = (cxn * x1, cyn * y1);
        Map { cx, cy, m: cx.abs().max((x1 - cx).abs()).hypot(cy.abs().max((y1 - cy).abs())), kr }
    }
    pub fn src(&self, x: usize, y: usize) -> (f64, f64) {
        let (dx, dy) = ((x as f64 - self.cx) / self.m, (y as f64 - self.cy) / self.m);
        let r2 = dx * dx + dy * dy;
        let f = self.kr[0] + self.kr[1] * r2 + self.kr[2] * r2 * r2 + self.kr[3] * r2 * r2 * r2;
        (self.cx + f * (x as f64 - self.cx), self.cy + f * (y as f64 - self.cy))
    }
}
/// Separable resample over scoped threads (14 bands).
pub fn warp(map: &Map, k: K, src: &[u16], w: usize, h: usize) -> Vec<u16> {
    let mut dst = vec![0u16; w * h];
    let band = h.div_ceil(12);
    std::thread::scope(|s| for (i, out) in dst.chunks_mut(band * w).enumerate() {
        s.spawn(move || for (j, row) in out.chunks_mut(w).enumerate() {
            let y = i * band + j;
            for (x, o) in row.iter_mut().enumerate() {
                let (sx, sy) = map.src(x, y);
                let (ix, iy) = (sx.floor(), sy.floor());
                let r = k.r();
                let mut wx = [0f64; 6]; let mut wy = [0f64; 6]; let (mut tx, mut ty) = (0.0, 0.0);
                for t in 0..(2 * r) as usize {
                    let d = (t as i64 - r + 1) as f64;
                    wx[t] = k.w(sx - ix - d); wy[t] = k.w(sy - iy - d); tx += wx[t]; ty += wy[t];
                }
                let mut acc = 0.0;
                for t in 0..(2 * r) as usize {
                    let yy = (iy as i64 + t as i64 - r + 1).clamp(0, h as i64 - 1) as usize;
                    let mut a = 0.0;
                    for u in 0..(2 * r) as usize {
                        let xx = (ix as i64 + u as i64 - r + 1).clamp(0, w as i64 - 1) as usize;
                        a += wx[u] * src[yy * w + xx] as f64;
                    }
                    acc += wy[t] * a;
                }
                *o = (acc / (tx * ty) + 0.5).floor().clamp(0.0, 65535.0) as u16;
            }
        });
    });
    dst
}
