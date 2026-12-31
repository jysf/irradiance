use ir_review_probe::*;
fn main() {
    let list = std::fs::read_to_string("list.txt").unwrap();
    for (i, f) in list.lines().enumerate() {
        let (s, raw) = load(f);
        let t = std::fs::read(format!("lr/{}.dng.tiff", i + 1)).unwrap();
        let off = t.len() - raw.len() * 2; // single trailing strip
        let lr: Vec<u16> = t[off..].chunks(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        let d = lr.iter().zip(&raw).filter(|(a, b)| a != b).count();
        println!("{f}: {}x{} header {off} differing {d} of {}", s.width, s.height, raw.len());
    }
    let (s, raw) = load("LEICA-Q2-MONO/L1026192.DNG"); let w = s.width as usize;
    for y in [0, 1, 2800, 5631] { println!("row {y} cols 8386..8424: {:?}", &raw[y * w + 8386..y * w + 8424]); }
    let mut c = std::collections::BTreeMap::new(); for y in 0..s.height as usize { for &v in &raw[y * w + 8392..y * w + w] { *c.entry(v).or_insert(0) += 1; } }
    let mut c: Vec<_> = c.into_iter().collect(); c.sort_by_key(|x| -x.1); println!("most common padding values {:?}", &c[..6]);
}
