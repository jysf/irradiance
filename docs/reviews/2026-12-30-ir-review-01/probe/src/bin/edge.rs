use ir_review_probe::*;
use irradiance::develop::{self, *};
fn main() {
    for f in ["LEICA-Q2-MONO/L1021223.DNG", "LEICA-Q2-MONO/L1026016.DNG", "LEICA-Q2-MONO/L1026192.DNG", "LEICA-Q2/L1000750.DNG"] {
        let (s, raw) = load(f); let w = s.width as usize; let h = s.height as usize;
        // horizontal same-colour difference sigma per row, whole row inside ActiveArea
        let sd = |y: usize| { let r = &raw[y * w..y * w + 8392]; (r.iter().zip(&r[2..]).map(|(a, b)| (*a as f64 - *b as f64).powi(2)).sum::<f64>() / 8390.0 / 2.0).sqrt() };
        print!("{f} rows from bottom (row: sigma):"); for y in h - 5..h { print!(" {y}: {:.0}", sd(y)); }
        // where in the last row does garbage start
        let r = &raw[(h - 1) * w..]; let p = &raw[(h - 3) * w..(h - 2) * w];
        let bad: Vec<usize> = (0..8392).filter(|&x| (r[x] as f64 - p[x] as f64).abs() > 2500.0).collect();
        println!(" | last row outliers {} first col {:?}", bad.len(), bad.first());
        if f.contains("MONO") { for alpha in [0.0, 1.0] { let mut o = DevelopOptions::default(); o.framing = Framing::FullActiveArea; o.apply_orientation = false; o.warp_alpha = alpha;
            let mut d = vec![0u16; 8392 * 5632]; develop::develop_with_into(&s, &raw, &mut d, &o).unwrap();
            let sg = |y: usize| { let r = &d[y * 8392..(y + 1) * 8392]; (r.iter().zip(&r[2..]).map(|(a, b)| (*a as f64 - *b as f64).powi(2)).sum::<f64>() / 8390.0 / 2.0).sqrt() };
            println!("   FullActiveArea warp_alpha {alpha}: output row sigma 5629 {:.0} 5630 {:.0} 5631 {:.0}", sg(5629), sg(5630), sg(5631)); } }
    }
}
