//! Exact numerical source port entrypoint. No precomputed images/atlas fallback.
//! New rest/vector motion decode and transient gait pose rendering mirror
//! libook/CatCursor-Windows bd5ee05 src/graphics.h (MIT).
use crate::{animals_gen,animal_hooks,clip_index::{Clip,META,rest_clips},draw_sink::DrawSink,pose,rig_engine::{RigEngine,Vec3,Skeleton,project,CE},yarn_draw};

pub struct LiveRig{engine:RigEngine}
impl LiveRig{
 pub fn new()->Self{Self{engine:RigEngine::new()}}
 pub fn draw_params(id:u32,scale:f64)->Result<(usize,u8,u32,f64),String>{
  if !scale.is_finite()||scale<=0.||scale>4.64{return Err("invalid original rig scale".into())}
  let kind=(id>>16)as usize;let coat=((id>>12)&15)as u8;let local=id&4095;
  let clip=Clip::from_kind(kind as u32).ok_or("invalid clip ID")?;
  let m=clip.meta_for(coat).ok_or("invalid coat/clip combination")?;
  if local>=m.count*m.dirs||coat>=15||(matches!(kind,16|17)&&coat!=0){return Err("invalid frame ID".into())}
  let k=if matches!(kind,16|17){2.*scale}else{let s=animals_gen::skin_at(coat as usize).ok_or("invalid skin")?;2.*scale*if s.animalScale>0.{s.animalScale}else if s.spec.scale>0.{s.spec.scale}else{1.}};
  Ok((kind,coat,local,k))
 }
 fn set_skin(&mut self,coat:u8)->Result<(),String>{
  let s=animals_gen::skin_at(coat as usize).ok_or("invalid skin")?;
  let h=animal_hooks::hooks_for_skin(s).ok_or_else(||format!("Original hook not implemented: {}",s.key))?;
  self.engine.setSpec(&s.spec,Some(h));Ok(())
 }
 fn legacy_pose(kind:usize,coat:u8,local:u32)->Result<pose::Pose,String>{
  let s=animals_gen::skin_at(coat as usize).ok_or("invalid skin")?;
  let m=*META.get(kind).ok_or("invalid original clip")?;
  let yaw=if m.dirs==1{-pose::PI/4.}else{pose::TAU*(local/m.count)as f64/m.dirs as f64};
  let style=if s.family=="canine_upstream"{"retriever"}else{s.coat};
  Ok(pose::make_frame_pose(m.key,local%m.count,m.count,yaw,Some(style)))
 }
 pub fn commands(&mut self,id:u32,scale:f64,sink:&mut DrawSink)->Result<(),String>{
  let(kind,coat,local,k)=Self::draw_params(id,scale)?;
  if matches!(kind,16|17){yarn_draw::draw_yarn(sink,local as i32,32,kind==17);return Ok(())}
  self.set_skin(coat)?;
  self.engine.adjustTail=None;
  self.engine.frontSeparation=0.;
  if kind>=18{
   let c=rest_clips::find_rest_clip(coat,kind as u8).ok_or("unsupported rest clip")?;
   let f=rest_clips::rest_frame(c,local).ok_or("invalid rest frame")?;
   let mut q=pose::Pose::default();
   pose::array_to_pose(&f.pose,&mut q);
   let orange=coat==1;
   let sit_t=if c.count>1{(local%c.count)as f64/(c.count-1)as f64}else{0.0};
   if f.board>0.{draw_rest_board(sink,f.board);}
   sink.save();
   if f.height!=0.{sink.translate(0.,-CE*f.height)}
   self.engine.frontSeparation=if orange{0.72*f.fold}else{0.0};
   if let Some(t)=rest_clips::rest_tail(f.tail){
    self.engine.adjustTail=Some(std::array::from_fn(|i|Vec3{x:t[i][0],y:t[i][1],z:t[i][2]}));
   }
   self.engine.draw(sink,q,k);
   self.engine.adjustTail=None;
   self.engine.frontSeparation=0.;
   sink.restore();
   if f.fold>0.{draw_rest_folded_leg(sink,&self.engine.sk,f.fold,orange);}
   if kind==Clip::NkSit as usize{draw_rest_question(sink,&self.engine.sk,sit_t);}
   return Ok(())
  }
  let q=Self::legacy_pose(kind,coat,local)?;
  self.engine.draw(sink,q,k);Ok(())
 }
 pub fn command_buffer(&mut self,id:u32,scale:f64)->Result<DrawSink,String>{let(_,_,_,k)=Self::draw_params(id,scale)?;let mut s=DrawSink::new();s.reset(300.,300.,k);self.commands(id,scale,&mut s)?;Ok(s)}
 /// Raw pose of a normal frame: generated numerically, no cached pixels.
 /// New clips with board/height/fold/tail metadata are excluded, as upstream.
 pub fn gait_pose(id:u32)->Result<[f64;70],String>{
  let(kind,coat,local,_)=Self::draw_params(id,1.)?;
  if kind>=18{
   let c=rest_clips::find_rest_clip(coat,kind as u8).ok_or("unsupported rest clip")?;
   let f=rest_clips::rest_frame(c,local).ok_or("invalid rest frame")?;
   if f.board!=0.||f.height!=0.||f.fold!=0.||f.tail>=0{return Err("rest clip has extra metadata".into());}
   return Ok(f.pose);
  }
  if kind>=16{return Err("prop has no gait pose".into());}
  let q=Self::legacy_pose(kind,coat,local)?;
  Ok(pose::pose_to_array(&q))
 }
 pub fn smoothed_commands(&mut self,target_id:u32,channels:&[f64;70],scale:f64,sink:&mut DrawSink)->Result<(),String>{
  let(kind,coat,_,k)=Self::draw_params(target_id,scale)?;
  if matches!(kind,16|17){return Err("prop cannot be smoothed".into());}
  self.set_skin(coat)?;
  let mut q=pose::Pose::default();
  pose::array_to_pose(channels,&mut q);
  self.engine.adjustTail=None;
  self.engine.frontSeparation=0.;
  self.engine.draw(sink,q,k);
  Ok(())
 }
 pub fn smoothed_command_buffer(&mut self,target_id:u32,channels:&[f64;70],scale:f64)->Result<DrawSink,String>{
  let(_,_,_,k)=Self::draw_params(target_id,scale)?;
  let mut s=DrawSink::new();s.reset(300.,300.,k);
  self.smoothed_commands(target_id,channels,scale,&mut s)?;Ok(s)
 }
}

fn draw_rest_board(ctx:&mut DrawSink,amount:f64){
 if amount<=0.{return;}
 let c=project(Vec3{x:51.,y:113.,z:9.});
 ctx.save();
 ctx.translate(c.x,c.y);
 ctx.st.alpha*=amount;
 ctx.st.join=1;
 ctx.beginPath();
 ctx.moveTo(-44.,-11.);ctx.lineTo(-21.,9.);ctx.lineTo(37.,0.);ctx.lineTo(21.,-17.);ctx.closePath();
 ctx.setStroke(0xFFF6F6F3);ctx.st.lw=2.;ctx.stroke();
 ctx.setFill(0xFFA68A76);ctx.fill();
 ctx.beginPath();
 ctx.moveTo(-44.,-11.);ctx.lineTo(-21.,9.);ctx.lineTo(37.,0.);
 ctx.lineTo(37.,5.);ctx.lineTo(-21.,14.);ctx.lineTo(-44.,-6.);ctx.closePath();
 ctx.setFill(0xFF776052);ctx.fill();
 ctx.setStroke(0xFFE5DED5);ctx.st.lw=1.2;ctx.stroke();
 ctx.restore();
}
fn draw_rest_folded_leg(ctx:&mut DrawSink,sk:&Skeleton,opacity:f64,orange:bool){
 if opacity<=0.{return;}
 let knee=project(sk.legBL.knee);let toe=project(sk.legBL.toe);
 let start_x=knee.x+1.;let start_y=knee.y-4.;
 let end_x=toe.x-2.;let end_y=toe.y-4.5;
 ctx.save();ctx.st.alpha*=opacity*0.86;
 ctx.st.cap=1;ctx.st.join=1;ctx.st.lw=1.25;
 ctx.setStroke(if orange{0xFF994A18}else{0xFF404040});
 ctx.beginPath();ctx.moveTo(start_x,start_y);
 ctx.bezierCurveTo(knee.x-6.,knee.y-3.,knee.x-7.,toe.y-3.5,end_x,end_y);
 ctx.stroke();ctx.restore();
}
fn draw_rest_question(ctx:&mut DrawSink,sk:&Skeleton,t:f64){
 let ease=|x:f64|{let x=x.clamp(0.,1.);x*x*(3.-2.*x)};
 let appear=ease(((t-0.07)/0.13).max(0.).min(1.));
 let fade=ease(((0.91-t)/0.18).max(0.).min(1.));
 if appear<=0.||fade<=0.{return;}
 let left=project(sk.earL.tip);let right=project(sk.earR.tip);
 let x=(left.x+right.x)/2.+6.;
 let y=left.y.min(right.y)-7.-4.*appear;
 let pop=0.68+0.32*appear+0.13*(pose::PI*appear).sin();
 ctx.save();
 ctx.translate(x,y);ctx.scale(pop,pop);
 ctx.st.alpha*=appear*fade;
 ctx.st.cap=1;ctx.st.join=1;
 ctx.beginPath();ctx.moveTo(-3.8,-8.);
 ctx.bezierCurveTo(-3.8,-13.,4.8,-13.,4.8,-8.5);
 ctx.bezierCurveTo(4.8,-5.4,0.3,-5.6,0.3,-2.9);
 ctx.setStroke(0xFFF6F3E8);ctx.st.lw=4.4;ctx.stroke();
 ctx.setStroke(0xFF6E5137);ctx.st.lw=2.25;ctx.stroke();
 ctx.beginPath();ctx.arc(0.3,1.4,2.05,0.,pose::TAU,false);ctx.setFill(0xFFF6F3E8);ctx.fill();
 ctx.beginPath();ctx.arc(0.3,1.4,1.12,0.,pose::TAU,false);ctx.setFill(0xFF6E5137);ctx.fill();
 ctx.restore();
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
  /// Background pack encoder only: same exact rig, D2D and crop, no unused placement edges.
  pub(crate) fn render_bake(&mut self,id:u32,scale:f64)->Result<Frame,String>{let (_,_,_,k)=LiveRig::draw_params(id,scale)?;
   let rig=&mut self.rig;let mut result=Ok(());
   let f=self.raster.rasterize_bake(scale,k,|sink|{result=rig.commands(id,scale,sink);});
   result?;f
  }
  /// Transient single-skeleton render. Caller must never enter this into
  /// persistent baked caches or static sprite-ID LRU.
  pub fn render_smoothed_gait(&mut self,target_id:u32,p:&[f64;70],scale:f64)->Result<Frame,String>{
   let (_,_,_,k)=LiveRig::draw_params(target_id,scale)?;
   let rig=&mut self.rig;let mut result=Ok(());
   let f=self.raster.rasterize(scale,k,|sink|{result=rig.smoothed_commands(target_id,p,scale,sink);});
   result?;f
  }
 }
 pub fn render(id:u32,scale:f64)->Result<Frame,String>{RenderSession::new()?.render(id,scale)}
}
#[cfg(windows)]pub use win::{render,RenderSession};
