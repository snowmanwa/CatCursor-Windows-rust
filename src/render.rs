//! Actual realtime original numerical rig + D2D frame presentation.
pub use crate::clip_index::{Clip,CLIPS,frame_ids,sprite_id};
// Capacity only: ULW always receives the original crop size and origin.
// Cap retained extra pixels at 64 KiB per foreground layer. Sleep and
// callers starting a new scale may explicitly require an exact DIB.
pub(crate) const DIB_SLACK_BYTES:u64=64*1024;
pub(crate) fn dib_extent(request:(u32,u32),previous:Option<(u32,u32)>,exact:bool)->Option<(u32,u32)>{
 let valid=|(w,h):(u32,u32)|w>0&&h>0&&w<=4096&&h<=4096;
 if !valid(request){return None}if exact{return Some(request)}
 let (w,h)=request;
 let bytes=|(x,y):(u32,u32)|u64::from(x)*u64::from(y)*4;
 let fits=|cap:(u32,u32)|valid(cap)&&cap.0>=w&&cap.1>=h&&bytes(cap)-bytes(request)<=DIB_SLACK_BYTES;
 let round=|v:u32|(v+15)&!15;
 if let Some(old)=previous.filter(|&p|valid(p)){
  if fits(old){return Some(old)}
  let grown=(round(old.0.max(w)),round(old.1.max(h)));
  if fits(grown){return Some(grown)}
 }
 let rounded=(round(w),round(h));
 Some(if fits(rounded){rounded}else{request})
}
#[derive(Clone,Debug)]
pub struct Frame {pub width:u32,pub height:u32,pub x:i32,pub y:i32,pub pixels:Vec<u8>,edge:Vec<(f32,f32)>,top:f32}
impl Frame{
 pub(crate) fn placement_geometry(&self)->(&[(f32,f32)],f32){(&self.edge,self.top)}
 /// Retained heap cost for the raster and collision outline, excluding bounded LRU bookkeeping.
 pub(crate) fn allocated_bytes(&self)->usize{self.pixels.capacity().saturating_add(self.edge.capacity().saturating_mul(std::mem::size_of::<(f32,f32)>())).saturating_add(std::mem::size_of::<Self>()).saturating_add(2*std::mem::size_of::<usize>())}
 pub fn from_pixels(width:u32,height:u32,x:i32,y:i32,pixels:Vec<u8>)->Result<Self,String>{
  if width==0||height==0||width>2048||height>2048||pixels.len()!=width as usize*height as usize*4{return Err("invalid frame dimensions".into())}
  if pixels.chunks_exact(4).any(|p|p[0]>p[3]||p[1]>p[3]||p[2]>p[3]){return Err("non-premultiplied BGRA frame".into())}
  let mut edge=Vec::new();let mut top=f32::INFINITY;let (w,h)=(width as usize,height as usize);let op=|a:usize,b:usize|pixels[(b*w+a)*4+3]>=16;
  for j in 0..h{for i in 0..w{if !op(i,j){continue}top=top.min(y as f32+j as f32);if i==0||j==0||i+1==w||j+1==h||!op(i-1,j)||!op(i+1,j)||!op(i,j-1)||!op(i,j+1){edge.push((x as f32+i as f32+0.5,y as f32+j as f32+0.5));}}}
  Ok(Self{width,height,x,y,pixels,edge,top})
 }
}
pub fn place(frame:&Frame,pointer:(f64,f64),anchor:(f64,f64),radius:f64,min_top:f64)->(f64,f64){
 if frame.edge.is_empty()||!radius.is_finite()||radius<=0.||![pointer.0,pointer.1,anchor.0,anchor.1,min_top].iter().all(|v|v.is_finite()){return anchor}
 let (px,py)=pointer;let (mut ax,mut ay)=anchor;let (dx,dy)=(ax-px,ay-py);let len=dx.hypot(dy);let (ux,uy)=if len>1e-6{(dx/len,dy/len)}else{(0.,1.)};let r2=radius*radius;let mut lam=len;
 for &(x,y) in &frame.edge{let(x,y)=(x as f64,y as f64);let b=ux*x+uy*y;let pp=x*x+y*y-b*b;if pp<r2{lam=lam.max(-b+(r2-pp).max(0.).sqrt())}}
 ax=px+ux*lam;ay=py+uy*lam;
 if ay+(frame.top as f64)<min_top{ay=min_top-frame.top as f64;let sy=ay-py;let side=if ax>=px{1.}else{-1.};let mut need=(ax-px).abs();for &(x,y) in &frame.edge{let yy=sy+y as f64;let rem=r2-yy*yy;if rem>0.{let r=rem.sqrt();need=need.max(if side>0.{-(x as f64)+r}else{x as f64+r})}}ax=px+side*need;}
 (ax,ay)
}
#[cfg(windows)] pub use crate::rig_render::RenderSession;
#[cfg(not(windows))]pub struct RenderSession;
#[cfg(not(windows))]impl RenderSession{pub fn release_surface(&mut self){}pub(crate) fn with_canvas_history(_history:(f64,i32))->Result<Self,String>{Self::new()}pub(crate) fn canvas_history(&self)->(f64,i32){(0.,0)}pub fn new()->Result<Self,String>{Err("Direct2D rasterization requires Windows".into())}pub fn render(&mut self,_id:u32,_scale:f64)->Result<Frame,String>{Err("Direct2D rasterization requires Windows".into())}pub fn render_smoothed_gait(&mut self,_id:u32,_pose:&[f64;70],_scale:f64)->Result<Frame,String>{Err("Direct2D rasterization requires Windows".into())}}
#[cfg(windows)]pub fn render(id:u32,scale:f64)->Result<Frame,String>{crate::rig_render::render(id,scale)}
#[cfg(not(windows))]pub fn render(_id:u32,_scale:f64)->Result<Frame,String>{Err("Direct2D rasterization requires Windows; use command oracle on Linux".into())}
#[cfg(all(test,windows))]mod tests{
 use super::*;
 #[test]fn all_coats_and_clips(){let mut distinct=std::collections::HashSet::new();for coat in 0..15{let f=render(sprite_id(coat,Clip::Sit,-0.8,0.25),0.78).unwrap();assert!(f.width>20&&f.height>20&&!f.edge.is_empty());assert!(distinct.insert(f.pixels));for clip in CLIPS{for yaw in [-0.78,0.,1.57,3.14]{let a=render(sprite_id(coat,clip,yaw,0.27),0.39).unwrap();assert!(!a.edge.is_empty());}}}assert_eq!(distinct.len(),15);}
 #[test]fn animation_changes(){for c in [Clip::Walk,Clip::Run,Clip::Sit,Clip::LieDown,Clip::Sleep,Clip::Wake,Clip::PawLeft,Clip::PawRight,Clip::PawBoth,Clip::SpinFall,Clip::Purr360,Clip::Stretch,Clip::Meow,Clip::Roll,Clip::Ball,Clip::BallFlip]{let a=render(sprite_id(1,c,0.5,0.14),0.78).unwrap();let b=render(sprite_id(1,c,0.5,0.65),0.78).unwrap();assert_ne!(a.pixels,b.pixels,"{:?}",c)}}
 #[test]fn bounds_and_clearance(){let f=render(sprite_id(3,Clip::Sit,0.,0.25),0.78).unwrap();let a=place(&f,(12.,40.),(12.,40.),16.,44.);for &(x,y) in &f.edge{assert!((a.0+x as f64-12.).hypot(a.1+y as f64-40.)>=15.999)}assert!(a.1+f.top as f64>=43.999);assert!(render(u32::MAX,0.39).is_err());assert!(Frame::from_pixels(1,1,0,0,vec![255,1,1,0]).is_err());assert_eq!(frame_ids(0).len(),5192);assert_eq!(frame_ids(11).len(),1698);}
}

#[cfg(test)]
mod dib_extent_tests{
 use super::*;
 #[test]fn bounded_dib_capacity_growth_shrink_exact_and_invalid(){
  assert_eq!(dib_extent((36,59),None,false),Some((48,64)));
  assert_eq!(dib_extent((47,63),Some((48,64)),false),Some((48,64)));
  assert_eq!(dib_extent((53,60),Some((48,64)),false),Some((64,64)));
  assert_eq!(dib_extent((36,59),Some((4000,4000)),false),Some((48,64)));
  assert_eq!(dib_extent((36,59),Some((64,64)),true),Some((36,59)));
  assert_eq!(dib_extent((0,59),None,false),None);
  assert_eq!(dib_extent((4097,1),None,false),None);
  for (w,h) in [(1,1),(79,101),(116,181),(512,512),(2000,2),(4096,4096),(4095,4094)]{
   for old in [None,Some((48,64)),Some((4096,4096))]{
    let (cw,ch)=dib_extent((w,h),old,false).unwrap();
    assert!(cw>=w&&ch>=h&&cw<=4096&&ch<=4096);
    assert!((u64::from(cw)*u64::from(ch)-u64::from(w)*u64::from(h))*4<=DIB_SLACK_BYTES);
   }
  }
 }
}
