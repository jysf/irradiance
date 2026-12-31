//! Like-for-like unpack timing, warp_alpha exposure of corrupt rows, kernel overshoot.
use ir_review_probe::*;
use irradiance::{develop::{self, *}, ifd::Container, opcode, plane};
fn main() {
    for f in ["LEICA-Q2-MONO/L1021223.DNG", "LEICA-Q2-MONO/L1026192.DNG"].iter().map(|s| s.to_string()).chain(std::fs::read_to_string("list.txt").unwrap().lines().map(String::from)) {
        let b = std::fs::read(images() + &f).unwrap(); let c = Container::parse(&b).unwrap(); let s = c.sensor().unwrap();
        let mut v = vec![]; for k in 0..8 { let t = std::time::Instant::now(); let n = plane::validate(&s, c.byte_order(), &b, 200_000_000).unwrap(); let mut raw = vec![0u16; n]; plane::unpack_into(&s, c.byte_order(), &b, &mut raw).unwrap(); let e = t.elapsed().as_secs_f64() * 1e3; if k > 0 { v.push(e); } std::hint::black_box(raw); }
        v.sort_by(|a, b| a.partial_cmp(b).unwrap()); println!("TIME {f} compression {:?} median {:.1} ms (alloc + unpack)", s.compression, v[3]);
    }
    let (s, _) = load("LEICA-Q2-MONO/L1026192.DNG"); let (w, h) = (s.width as usize, s.height as usize);
    let mut p = vec![512u16; w * h]; for v in &mut p[5614 * w..] { *v = 16383; }
    for a in 0..=20 { let mut o = DevelopOptions::default(); o.framing = Framing::FullActiveArea; o.apply_orientation = false; o.warp_alpha = a as f64 / 20.0;
        let mut d = vec![0u16; 8392 * 5632]; develop::develop_with_into(&s, &p, &mut d, &o).unwrap(); println!("ALPHA {:.2} output pixels touching rows >= 5614: {}", o.warp_alpha, d.iter().filter(|v| **v > 0).count()); }
    let wr = opcode::parse_warp_rectilinear(s.opcode_list_3.as_ref().unwrap()).unwrap().unwrap(); let map = Map::new(wr.kr, wr.cx, wr.cy, 8392, 5632);
    for (lo, hi) in [(13000u16, 52000u16), (6000, 60000)] { let e: Vec<u16> = (0..8392 * 5632).map(|i| if (i % 8392) / 40 % 2 == 0 { lo } else { hi }).collect();
        for k in [K::Bilinear, K::Catmull, K::Lanczos3] { let r = warp(&map, k, &e, 8392, 5632); let (mn, mx) = r.iter().fold((65535, 0), |(a, b), v| (a.min(*v), b.max(*v))); let st = (hi - lo) as f64; println!("OVERSHOOT {k:?} step {lo}->{hi}: under {:.1}% over {:.1}% of step", 100.0 * (lo as f64 - mn as f64) / st, 100.0 * (mx as f64 - hi as f64) / st); } }
}
