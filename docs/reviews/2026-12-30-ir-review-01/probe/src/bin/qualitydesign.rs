//! SPEC-131 design probe: the picture-quality measurements on synthetic gratings and noise.
#![allow(dead_code,unused_imports)]
#[macro_use] #[path="../../../../../../tests/support/developed_mix.rs"] mod developed_mix;
#[path="../../../../../../tests/support/dng_writer.rs"] mod dng_writer;
#[path="../../../../../../tests/support/opcode.rs"] mod opcode_support;
#[path="../../../../../../tests/support/tiff.rs"] mod tiff;

use irradiance::{color::{develop_color_into,FilterPreset},demosaic::demosaic_into,develop::{develop_with_into,DevelopOptions},ifd::{Cfa,Rational,Sensor},opcode::WarpRect,warp::{apply_warp_with_into,WarpKernel}};
use std::f64::consts::TAU;
const N:usize=128; const MEAN:f64=0.45; const AMP:f64=0.35;
const PATS:[[u8;4];4]=[[0,1,1,2],[2,1,1,0],[1,0,2,1],[1,2,0,1]];
const WB:[(&str,[i32;3]);3]=[("balanced",[100,100,100]),("daylight",[50,100,65]),("warm",[80,100,30])];
const DIRS:[(&str,f64,f64);4]=[("x",1.0,0.0),("y",0.0,1.0),("d",1.0,1.0),("a",1.0,-1.0)];
fn wave(kx:f64,ky:f64,x:f64,y:f64)->f64{AMP*(TAU*(kx*x+ky*y)/N as f64+0.7).cos()}
fn q(v:f64)->u16{(v*65535.0+0.5)as u16}
fn inner()->impl Iterator<Item=(usize,usize)>{(32..96).flat_map(|y|(32..96).map(move|x|(x,y)))}
fn rel(e:f64,n:f64)->f64{(e/n).sqrt()/(AMP/2f64.sqrt())}
fn sensor(p:[u8;4])->Sensor{let mut s=Sensor::test_fixture();s.width=N as u32;s.height=N as u32;s.photometric=32803;let mut c=Cfa::test_fixture();c.pattern=p.to_vec();s.color_filter=Some(c);s}
struct Rng(u32);impl Rng{fn u(&mut self)->f64{self.0^=self.0<<13;self.0^=self.0>>17;self.0^=self.0<<5;(self.0>>8)as f64/16777216.0-0.5}}
// The demosaic written again from SPEC-031, as in mono2.rs; `full` uses the patent's divisors.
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
fn main(){
 // R: the rewrite against the library, RGGB
 {let(mut same,mut all)=(0u32,0u32);for(_,g)in WB{for(_,a,b)in DIRS{for k in[16.0,30.0,44.0]{let m:Vec<f64>=(0..N*N).map(|i|{let(x,y)=(i%N,i/N);(MEAN+wave(a*k,b*k,x as f64,y as f64))*g[PATS[0][(y&1)*2+(x&1)]as usize]as f64/100.0}).collect();let u:Vec<u16>=m.iter().map(|v|q(*v)).collect();let mut d=vec![0u16;N*N*3];demosaic_into(&sensor(PATS[0]),&u,&mut d).unwrap();let r=myha(&m,N,N,false);all+=d.len()as u32;same+=d.iter().zip(&r).filter(|(a,b)|a==b).count()as u32;}}}println!("rewrite.same {same}/{all}");}
 // A: warp
 for kern in[WarpKernel::Bilinear,WarpKernel::CatmullRom]{for ax in 0..2{for k in[8.0,32.0,45.0,58.0]{
  let(w,h)=if ax==0{(1024usize,64usize)}else{(64,1024)};let f=|p:f64|AMP*(TAU*k*p/128.0+0.7).cos();
  let src:Vec<u16>=(0..w*h).map(|i|q(MEAN+f(if ax==0{i%w}else{i/w}as f64))).collect();
  let mut wr=WarpRect::test_fixture();wr.kr=[0.93,0.0,0.0,0.0];wr.cx=0.5;wr.cy=0.5;let mut d=vec![0u16;w*h];apply_warp_with_into(&wr,kern,w as u32,h as u32,&src,&mut d).unwrap();
  let c=1023.0/2.0;let(mut vv,mut tt,mut ee)=(0.0,0.0,0.0);
  for y in 8..h-8{for x in 8..w-8{let p=if ax==0{x}else{y}as f64;if !(32.0..992.0).contains(&p){continue;}let t=f(c+0.93*(p-c));let v=d[y*w+x]as f64/65535.0-MEAN;vv+=v*v;tt+=t*t;ee+=(v-t).powi(2);}}
  println!("warp.{kern:?}.{ax}.{k}.kept {:.5}",(vv/tt).sqrt());println!("warp.{kern:?}.{ax}.{k}.err {:.5}",(ee/tt).sqrt());}}}
 // B: demosaic detail
 for(wn,g)in WB{for(dn,a,b)in DIRS{for k in[16.0,30.0,44.0]{let(kx,ky)=(a*k,b*k);
  let mut worst=[0.0f64;3];let mut best=[9.0f64;3];
  for p in PATS{let ch=|x:usize,y:usize|p[(y&1)*2+(x&1)]as usize;
   let m:Vec<u16>=(0..N*N).map(|i|{let(x,y)=(i%N,i/N);q((MEAN+wave(kx,ky,x as f64,y as f64))*g[ch(x,y)]as f64/100.0)}).collect();
   let mut d=vec![0u16;N*N*3];demosaic_into(&sensor(p),&m,&mut d).unwrap();
   for c in 0..3{let(mut e,mut n)=(0.0,0.0);for(x,y)in inner(){let v=d[(y*N+x)*3+c]as f64/65535.0*100.0/g[c]as f64;e+=(v-MEAN-wave(kx,ky,x as f64,y as f64)).powi(2);n+=1.0;}let r=rel(e,n);worst[c]=worst[c].max(r);best[c]=best[c].min(r);}}
  for c in 0..3{println!("dem.{wn}.{dn}.{k}.{c} {:.5}",worst[c]);println!("phase.{wn}.{dn}.{k}.{c} {:.5}",worst[c]-best[c]);}}}
  // noise on a flat grey
  const M:usize=512;let p=PATS[0];let mut r=Rng(0x12345678);let mut s=sensor(p);s.width=M as u32;s.height=M as u32;
  let m:Vec<u16>=(0..M*M).map(|i|{let c=p[((i/M)&1)*2+((i%M)&1)]as usize;q(MEAN*g[c]as f64/100.0+0.04*r.u())}).collect();let mut d=vec![0u16;M*M*3];demosaic_into(&s,&m,&mut d).unwrap();
  for c in 0..3{let v:Vec<f64>=d.chunks(3).map(|t|t[c]as f64/65535.0).collect();let me=v.iter().sum::<f64>()/v.len()as f64;let sd=(v.iter().map(|z|(z-me).powi(2)).sum::<f64>()/v.len()as f64).sqrt();println!("noise.{wn}.{c} {:.5}",sd/(0.04/12f64.sqrt()));}
 }
 // C: end to end
 for(wn,g)in WB{let d=developed_mix::colour_description(128,128,[0,0,128,128],[0,0],[128,128]);let(mut s,_)=developed_mix::read(&d);
  s.black_level=Some(0);s.black_levels=vec![0;4];s.black_levels_exact.iter_mut().for_each(|b|*b=Rational{num:0,den:1});s.white_level=Some(65535);s.white_levels=vec![65535];s.as_shot_neutral=Some(g.iter().map(|v|Rational{num:*v,den:100}).collect());
  for(dn,a,b)in DIRS{for k in[16.0,30.0,44.0]{let(kx,ky)=(a*k,b*k);
   let src:Vec<u16>=(0..N*N).map(|i|{let(x,y)=(i%N,i/N);q((MEAN+wave(kx,ky,x as f64,y as f64))*g[PATS[0][(y&1)*2+(x&1)]as usize]as f64/100.0)}).collect();
   let err=|o:&dyn Fn(usize)->f64|{let(mut e,mut n)=(0.0,0.0);for(x,y)in inner(){e+=(o(y*N+x)/65535.0-MEAN-wave(kx,ky,x as f64,y as f64)).powi(2);n+=1.0;}rel(e,n)};
   for(n,w)in[("lum",developed_mix::LUMINANCE),("red",FilterPreset::Red.weights())]{let mut o=DevelopOptions::default();o.mono_mix=Some(w);let mut out=vec![0u16;N*N];develop_with_into(&s,&src,&mut out,&o).unwrap();println!("mix.{n}.{wn}.{dn}.{k} {:.5}",err(&|i|out[i]as f64));}
   let mut out=vec![0u16;N*N*3];develop_color_into(&s,&src,&mut out).unwrap();
   let(mut e,mut n)=(0.0,0.0);for(x,y)in inner(){let i=(y*N+x)*3;let v=[0,1,2].map(|c|out[i+c]as f64/65535.0);let m=(v[0]+v[1]+v[2])/3.0;e+=v.iter().map(|z|(z-m).powi(2)).sum::<f64>()/3.0;n+=1.0;}
   println!("fringe.{wn}.{dn}.{k} {:.5}",rel(e,n));}}
 }

 // D: the colour develop's own warp, daylight, low-error grating across x; contrast of the channel mean against truth
 {let d=developed_mix::colour_description(128,128,[0,0,128,128],[0,0],[128,128]);let(mut s,_)=developed_mix::read(&d);let g=[50,100,65];
  s.black_level=Some(0);s.black_levels=vec![0;4];s.black_levels_exact.iter_mut().for_each(|b|*b=Rational{num:0,den:1});s.white_level=Some(65535);s.white_levels=vec![65535];s.as_shot_neutral=Some(g.iter().map(|v|Rational{num:*v,den:100}).collect());
  developed_mix::set_list(&mut s,3,Some(developed_mix::warp_list([0.93,0.0,0.0,0.0],[0.0,0.0],0)));
  for k in[16.0,30.0,44.0]{let src:Vec<u16>=(0..N*N).map(|i|{let(x,y)=(i%N,i/N);q((MEAN+wave(k,0.0,x as f64,0.0))*g[PATS[0][(y&1)*2+(x&1)]as usize]as f64/100.0)}).collect();
   let mut out=vec![0u16;N*N*3];develop_color_into(&s,&src,&mut out).unwrap();let(mut vv,mut tt,mut ee)=(0.0,0.0,0.0);
   for y in 12..116{for x in 12..116{let i=(y*N+x)*3;let v=out[i+1]as f64/65535.0-MEAN;let t=wave(k,0.0,63.5+0.93*(x as f64-63.5),0.0);vv+=v*v;tt+=t*t;ee+=(v-t).powi(2);}}
   println!("cwarp.{k}.kept {:.5}",(vv/tt).sqrt());println!("cwarp.{k}.err {:.5}",(ee/tt).sqrt());}}
}
