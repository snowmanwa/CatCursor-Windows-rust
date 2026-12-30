//! Exact numerical source port entrypoint. No precomputed images/atlas fallback.
use crate::{animals_gen,animal_hooks,clip_index::{CLIPS,META},draw_sink::DrawSink,pose,rig_engine::RigEngine,yarn_draw};

pub struct LiveRig{engine:RigEngine}
impl LiveRig{
 pub fn new()->Self{Self{engine:RigEngine::new()}}
 pub fn draw_params(id:u32,scale:f64)->Result<(usize,u8,u32,f64),String>{
  if !scale.is_finite()||scale<=0.||scale>4.64{return Err("invalid original rig scale".into())}
  let kind=(id>>16)as usize;let coat=((id>>12)&15)as u8;let local=id&4095;
  let m=META.get(kind).ok_or("invalid clip ID")?;
  if local>=m.count*m.dirs||coat>=12||(kind>=16&&coat!=0){return Err("invalid frame ID".into())}
  let k=if kind>=16{2.*scale}else{let s=animals_gen::skin_at(coat as usize).ok_or("invalid skin")?;2.*scale*if s.animalScale>0.{s.animalScale}else if s.spec.scale>0.{s.spec.scale}else{1.}};
  Ok((kind,coat,local,k))
 }
 pub fn commands(&mut self,id:u32,scale:f64,sink:&mut DrawSink)->Result<(),String>{
  let(kind,coat,local,k)=Self::draw_params(id,scale)?;
  if kind>=16{yarn_draw::draw_yarn(sink,local as i32,32,kind==17);return Ok(())}
  let s=animals_gen::skin_at(coat as usize).ok_or("invalid skin")?;
  let h=animal_hooks::hooks_for_skin(s).ok_or_else(||format!("Original hook not implemented: {}",s.key))?;
  let m=META[kind];let yaw=if m.dirs==1{-pose::PI/4.}else{pose::TAU*(local/m.count)as f64/m.dirs as f64};
  let style=if s.family=="canine_upstream"{"retriever"}else{s.coat};
  let q=pose::make_frame_pose(m.key,local%m.count,m.count,yaw,Some(style));
  self.engine.setSpec(&s.spec,Some(h));self.engine.draw(sink,q,k);Ok(())
 }
 pub fn command_buffer(&mut self,id:u32,scale:f64)->Result<DrawSink,String>{let(_,_,_,k)=Self::draw_params(id,scale)?;let mut s=DrawSink::new();s.reset(300.,300.,k);self.commands(id,scale,&mut s)?;Ok(s)}
}
#[cfg(windows)] mod win{
 use super::*;use crate::render::Frame;use std::ffi::c_void;
 #[link(name="ole32")]extern "system"{fn CoInitializeEx(p:*mut c_void,d:u32)->i32;fn CoUninitialize();}
 struct Com{balanced:bool}
 impl Com{fn new()->Result<Self,String>{let hr=unsafe{CoInitializeEx(std::ptr::null_mut(),2)};if hr>=0{Ok(Self{balanced:true})}else if hr as u32==0x80010106{Ok(Self{balanced:false})}else{Err(format!("COM initialization failed: {hr:x}"))}}}
 impl Drop for Com{fn drop(&mut self){if self.balanced{unsafe{CoUninitialize();}}}}
 // Explicit owner: Direct2D resources drop before COM and outside TLS teardown.
 pub struct RenderSession { raster:crate::d2d::Rasterizer,rig:LiveRig,_com:Com }
 impl RenderSession {
  pub fn new()->Result<Self,String>{Self::with_canvas_history((0.,0))}
  pub(crate) fn with_canvas_history(history:(f64,i32))->Result<Self,String>{Ok(Self{raster:crate::d2d::Rasterizer::with_canvas_history(history),rig:LiveRig::new(),_com:Com::new()?})}
  pub(crate) fn canvas_history(&self)->(f64,i32){self.raster.canvas_history()}
  pub fn release_surface(&mut self){self.raster.release_surface();}
  pub fn render(&mut self,id:u32,scale:f64)->Result<Frame,String>{let (_,_,_,k)=LiveRig::draw_params(id,scale)?;
   let rig=&mut self.rig;let mut result=Ok(());
   let f=self.raster.rasterize(scale,k,|sink|{result=rig.commands(id,scale,sink);});
   result?;f
  }
 }
 pub fn render(id:u32,scale:f64)->Result<Frame,String>{RenderSession::new()?.render(id,scale)}
}
#[cfg(windows)]pub use win::{render,RenderSession};
