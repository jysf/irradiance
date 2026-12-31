//! Wide Q2 Monochrom survey. Pass 1, every frame: corrupt rows, warp spread, below-black share.
//! Pass 2, 18 frames across ISO: noise and detail kept, and ringing, per kernel.
use ir_review_probe::*;
use irradiance::{develop::{self, *}, ifd::{Container, Sensor}, opcode, plane};
use std::sync::{atomic::{AtomicUsize, Ordering::SeqCst}, Mutex};
fn ld(p: &str) -> (Sensor, Vec<u16>) { let b = std::fs::read(p).unwrap(); let c = Container::parse(&b).unwrap(); let s = c.sensor().unwrap(); let n = plane::validate(&s, c.byte_order(), &b, 200_000_000).unwrap(); let mut r = vec![0u16; n]; plane::unpack_into(&s, c.byte_order(), &b, &mut r).unwrap(); (s, r) }
fn list(p: &str) -> Vec<(u32, String)> { std::fs::read_to_string(p).unwrap().lines().map(|l| { let (a, b) = l.split_once(' ').unwrap(); (a.parse().unwrap(), b.into()) }).collect() }
fn main() {
    let all = list("q2_all.txt"); let next = AtomicUsize::new(0); let out = Mutex::new(vec![]);
    std::thread::scope(|sc| for _ in 0..6 { sc.spawn(|| loop { let i = next.fetch_add(1, SeqCst); if i >= all.len() { break; }
        let (s, raw) = ld(&all[i].1); let w = s.width as usize; let a = s.active_area.unwrap();
        let sd = |y: usize| { let r = &raw[y * w..y * w + a.right as usize]; (r.windows(3).map(|t| (t[0] as f64 - t[2] as f64).powi(2)).sum::<f64>() / r.len() as f64 / 2.0).sqrt() };
        let good = (5560..5608).map(sd).fold(0.0, f64::max);
        let first_bad = (5600..5632).find(|&y| sd(y) > 8.0 * good && sd(y) > 500.0).unwrap_or(9999);
        let wr = opcode::parse_warp_rectilinear(s.opcode_list_3.as_ref().unwrap()).unwrap().unwrap(); let e = wr.kr.iter().sum::<f64>();
        let below = raw.chunks(w).take(5608).flat_map(|r| &r[..a.right as usize]).filter(|v| **v < 512).count() as f64 / (5608.0 * a.right as f64);
        out.lock().unwrap().push((all[i].0, first_bad, wr.kr[0], e, below)); }); });
    let v = out.into_inner().unwrap(); let mut fb = std::collections::BTreeMap::new(); for x in &v { *fb.entry(x.1).or_insert(0) += 1; }
    println!("frames {} first corrupt row histogram (9999 = none found) {fb:?}", v.len());
    let mm = |f: &dyn Fn(&(u32, usize, f64, f64, f64)) -> f64| v.iter().map(f).fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)));
    println!("kr0 range {:?}  corner scale f(1) range {:?}", mm(&|x| x.2), mm(&|x| x.3));
    let mut iso: Vec<u32> = v.iter().map(|x| x.0).collect(); iso.sort(); iso.dedup();
    for i in iso { let mut b: Vec<f64> = v.iter().filter(|x| x.0 == i).map(|x| x.4 * 100.0).collect(); println!("BELOWBLACK ISO {i} n {} median {:.4}% max {:.4}%", b.len(), pct(&mut b, 0.5), pct(&mut b, 1.0)); }
    println!("\nISO | noise kept: bilinear catmull lanczos3 | detail kept: bilinear catmull lanczos3 | beyond 4x4 range by >1% full scale, ppm: catmull lanczos3");
    for (iso, p) in list("q2_sel.txt") {
        let (s, raw) = ld(&p); let (w, h) = (8392usize, 5608usize); let mut o = DevelopOptions::default(); o.framing = Framing::FullActiveArea; o.apply_orientation = false; o.warp_alpha = 0.0;
        let mut src = vec![0u16; w * 5632]; develop::develop_with_into(&s, &raw, &mut src, &o).unwrap();
        let wr = opcode::parse_warp_rectilinear(s.opcode_list_3.as_ref().unwrap()).unwrap().unwrap(); let map = Map::new(wr.kr, wr.cx, wr.cy, w, 5632);
        let hp = |p: &[u16], x0: usize, y0: usize| { let mut e = 0.0; let mut m = 0.0; for y in y0..y0 + 32 { for x in x0..x0 + 32 { let v = |dx: isize, dy: isize| p[(y as isize + dy) as usize * w + (x as isize + dx) as usize] as f64; e += (v(0, 0) - (v(1, 0) + v(-1, 0) + v(0, 1) + v(0, -1)) / 4.0).powi(2); m += v(0, 0); } } ((e / 1024.0).sqrt(), m / 1024.0) };
        let mut bl = vec![]; for y in (64..h - 128).step_by(64) { for x in (64..w - 128).step_by(64) { let (sx, sy) = map.src(x, y); let (e, m) = hp(&src, (sx as usize).clamp(8, w - 48), (sy as usize).clamp(8, h - 48)); if m > 1500.0 && m < 50000.0 { bl.push((e / m.sqrt(), e, x, y)); } } }
        bl.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap()); let n = bl.len(); let (flat, det) = (&bl[n / 20..n / 5], &bl[n - n / 100..]);
        let mut row = vec![]; let mut ring = vec![];
        for k in [K::Bilinear, K::Catmull, K::Lanczos3] { let r = warp(&map, k, &src, w, 5632);
            let mut q = |b: &[(f64, f64, usize, usize)]| { let mut v: Vec<f64> = b.iter().map(|t| hp(&r, t.2, t.3).0 / t.1).collect(); pct(&mut v, 0.5) }; row.push((q(flat), q(det)));
            if k != K::Bilinear { let mut c = 0u64; let mut t = 0u64; for y in (8..h - 24).step_by(3) { for x in (8..w - 8).step_by(3) { let (sx, sy) = map.src(x, y); let (ix, iy) = (sx as usize, sy as usize); if ix < 1 || iy < 1 || ix + 2 >= w { continue; } let (mut a, mut b) = (65535u16, 0u16); for yy in iy - 1..iy + 3 { for v in &src[yy * w + ix - 1..yy * w + ix + 3] { a = a.min(*v); b = b.max(*v); } } let v = r[y * w + x] as i32; t += 1; if v > b as i32 + 655 || v < a as i32 - 655 { c += 1; } } } ring.push(c as f64 / t as f64 * 1e6); } }
        println!("{iso:5} | {:.3} {:.3} {:.3} | {:.3} {:.3} {:.3} | {:.1} {:.1}", row[0].0, row[1].0, row[2].0, row[0].1, row[1].1, row[2].1, ring[0], ring[1]);
    }
}
