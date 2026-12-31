//! All fifteen settings card previews use the same official CatPack
//! command path as live drawing and local baking. No static legacy thumbnails.
//! The local pack/rig/D2D canvas drop after generation; only UI-owned
//! 160px premultiplied DIBs survive.
use crate::{d2d::D2dRenderer,rig_render::LiveRig};
use std::{io,f64::consts::PI};
const N:usize=600;const THUMB:usize=160;const FIT:usize=145;
const SIT_FRAME:u32=(3<<16)|9; // old QA manifest's Sit #9, direction 0, scale 1.0
fn sinc(x:f64)->f64{if x.abs()<1e-12{1.}else{(PI*x).sin()/(PI*x)}}
// Separable premultiplied Lanczos3, crop on alpha and center in 160px as
// qa/v04/generate-ui-pets.py does. Thumbnail filtering is UI presentation,
// not the desktop rasterizer/parity path.
fn taps(src:usize,dst:usize)->Vec<Vec<(usize,f64)>>{
 let ratio=src as f64/dst as f64;let scale=ratio.max(1.);let support=3.*scale;
 (0..dst).map(|j|{
  let center=(j as f64+0.5)*ratio-0.5;
  let low=((center-support).ceil()as isize).max(0);
  let high=((center+support).floor()as isize).min(src as isize-1);
  let mut ws:Vec<_>=(low..=high).map(|i|{let x=(i as f64-center)/scale;(i as usize,if x.abs()<3.{sinc(x)*sinc(x/3.)}else{0.})}).collect();
  let sum: f64=ws.iter().map(|(_,w)|*w).sum();if sum.abs()>1e-12{for(_,w)in &mut ws{*w/=sum;}}ws
 }).collect()
}
fn thumbnail(p:&[u8])->Result<Vec<u8>,String>{
 if p.len()!=N*N*4{return Err("Unexpected native preview size".into())}
 let(mut x0,mut y0,mut x1,mut y1)=(N,N,0,0);
 for y in 0..N{for x in 0..N{if p[(y*N+x)*4+3]!=0{x0=x0.min(x);y0=y0.min(y);x1=x1.max(x+1);y1=y1.max(y+1);}}}
 if x1<=x0||y1<=y0{return Err("Empty native preview".into())}
 let(w,h)=(x1-x0,y1-y0);let s=(FIT as f64/w as f64).min(FIT as f64/h as f64);
 let dw=(w as f64*s).round().clamp(1.,FIT as f64)as usize;
 let dh=(h as f64*s).round().clamp(1.,FIT as f64)as usize;
 let xt=taps(w,dw);let yt=taps(h,dh);
 let mut out=vec![0;THUMB*THUMB*4];let ox=(THUMB-dw)/2;let oy=(THUMB-dh)/2;
 for(y,wy)in yt.iter().enumerate(){for(x,wx)in xt.iter().enumerate(){
  let mut channels=[0f64;4];
  for &(iy,vy) in wy{for &(ix,vx)in wx{
   let i=((y0+iy)*N+x0+ix)*4;let weight=vx*vy;
   for c in 0..4{channels[c]+=f64::from(p[i+c])*weight;}
  }}
  let i=((oy+y)*THUMB+ox+x)*4;let alpha=channels[3].round().clamp(0.,255.)as u8;
  out[i+3]=alpha;for c in 0..3{out[i+c]=(channels[c].round().clamp(0.,f64::from(alpha)))as u8;}
 }}
 Ok(out)
}
pub fn new_thumbnails()->io::Result<[Vec<u8>;15]>{
 // Native owner thread is already COM-initialized in production; balance a
 // successful extra entry, including S_FALSE, in test/example contexts.
 use windows::Win32::System::Com::{CoInitializeEx,CoUninitialize,COINIT_APARTMENTTHREADED};
 let hr=unsafe{CoInitializeEx(None,COINIT_APARTMENTTHREADED)};
 if hr.is_err()&&hr.0 as u32!=0x80010106{return Err(io::Error::new(io::ErrorKind::Other,format!("Preview COM initialization failed: {hr:?}")))}
 struct ComGuard(bool);impl Drop for ComGuard{fn drop(&mut self){if self.0{unsafe{CoUninitialize()}}}}
 let _com=ComGuard(hr.is_ok());
 let result=(||->Result<_,String>{
  let mut canvas=D2dRenderer::new(N as i32,N as i32)?;
  let mut images:[Vec<u8>;15]=Default::default();
  let mut rig=LiveRig::new();
  for (i,image)in images.iter_mut().enumerate(){
   let coat=i;let id=SIT_FRAME|((coat as u32)<<12);
   let commands=rig.command_buffer(id,1.)?;
   canvas.render(&commands)?;*image=thumbnail(canvas.pixels())?;
  }
  Ok(images)
 })();
 result.map_err(|e|io::Error::new(io::ErrorKind::Other,e))
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn resize_premultiplied(){
  let mut b=vec![0;N*N*4];for y in 100..300{for x in 250..350{b[(y*N+x)*4..(y*N+x)*4+4].copy_from_slice(&[0,128,0,128]);}}
  let thumb=thumbnail(&b).unwrap();assert_eq!(thumb.len(),THUMB*THUMB*4);
  assert!(thumb.chunks_exact(4).all(|p|p[0]<=p[3]&&p[1]<=p[3]&&p[2]<=p[3]));
  assert_eq!(&thumb[(80*THUMB+80)*4..(80*THUMB+80)*4+4],&[0,128,0,128]);
  assert!(thumbnail(&vec![0;N*N*4]).is_err());
 }

 #[test]fn all_pack_backed_previews_native(){
  let previews=new_thumbnails().unwrap();
  assert_eq!(previews.len(),15);
  for (i,p) in previews.iter().enumerate(){
   assert_eq!(p.len(),THUMB*THUMB*4,"coat {i}");
   assert!(p.chunks_exact(4).all(|px|px[0]<=px[3]&&px[1]<=px[3]&&px[2]<=px[3]),"coat {i}");
   assert!(p.chunks_exact(4).any(|px|px[3]!=0),"empty native preview {i}");
  }
 }
}
