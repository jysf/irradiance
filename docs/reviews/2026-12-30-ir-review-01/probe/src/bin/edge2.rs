use ir_review_probe::*;
fn main() {
    for f in ["LEICA-Q2-MONO/L1021223.DNG", "LEICA-Q2-MONO/L1026016.DNG", "LEICA-Q2-MONO/L1026192.DNG", "LEICA-Q2/L1000750.DNG", "LEICA-Q3-PB/leica_q3_01.dng"] {
        let (s, raw) = load(f); let (w, h) = (s.width as usize, s.height as usize); let a = s.active_area.unwrap();
        let sd = |y: usize| { let r = &raw[y * w..y * w + a.right as usize]; (r.iter().zip(&r[2..]).map(|(a, b)| (*a as f64 - *b as f64).powi(2)).sum::<f64>() / r.len() as f64 / 2.0).sqrt() };
        let crop_bottom = a.top + s.default_crop_origin.unwrap().y + s.default_crop_size.unwrap().height;
        println!("{f}: active bottom {} default-crop bottom {crop_bottom} strips {} bytes {:?}", a.bottom, s.strip_offsets.len(), s.strip_byte_counts.first());
        let v: Vec<String> = (h - 36..h).map(|y| format!("{y}:{:.0}", sd(y))).collect(); println!("   {}", v.join(" "));
        println!("   last row sample {:?}", &raw[(h - 1) * w + 4000..(h - 1) * w + 4010]);
    }
}
