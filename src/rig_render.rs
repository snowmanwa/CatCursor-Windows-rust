//! Native desktop, baking, and preview share the same verified official
//! CatPack v1.0 pose/CCIR source. Keep the old Direct2D crop/presentation
//! path: M2 protocol 600x600 is separate from production-sized DIBs.
//! Yarn is a procedural host prop, not an animal pose.
use crate::{
 animals_gen, clip_index::{self, Clip}, draw_sink::DrawSink,
 m2::{embedded,eval,pack::Pack,render as pack_render},
 pose,rig_engine::{AnimalSpec,RigEngine,Vec3,Skeleton,project,CE},yarn_draw,
};
use std::sync::Arc;

pub struct LiveRig{
 engine:RigEngine,
 // Weak global resource owner lives in embedded.rs. Each active renderer
 // holds the shared allocation; warm baked/no-render state holds no pack.
 pack:Option<Arc<Pack>>,
 prepared:Option<eval::PreparedProduction>,
 capabilities:Vec<String>,
}
impl LiveRig{
 pub fn new()->Self{
  // Desktop has exactly the locked seven-capability renderer. Diagnostic
  // capability disables belong to ccpack-adapter (which has no frame cache);
  // an ambient ENV flag must never poison a production baked cache key.
  Self{engine:RigEngine::new(),pack:None,prepared:None,capabilities:pack_render::supported_capabilities()}
 }
 fn asset(&mut self)->Result<Arc<Pack>,String>{
  if self.pack.is_none(){self.pack=Some(embedded::embedded_pack()?);}
  Ok(Arc::clone(self.pack.as_ref().expect("verified pack initialized")))
 }
 pub fn release_asset(&mut self){self.prepared=None;self.pack=None;}
 pub fn draw_params(id:u32,scale:f64)->Result<(usize,u8,u32,f64),String>{
  if !scale.is_finite()||scale<=0.||scale>4.64{return Err("invalid original rig scale".into())}
  let kind=(id>>16)as usize;let coat=((id>>12)&15)as u8;let local=id&4095;
  let clip=Clip::from_kind(kind as u32).ok_or("invalid clip ID")?;
  let m=clip.meta_for(coat).ok_or("invalid coat/clip combination")?;
  if local>=m.count*m.dirs||coat>=15||(matches!(kind,16|17)&&coat!=0){return Err("invalid frame ID".into())}
  let src_scale=if matches!(kind,16|17){1.}else{clip_index::skin_scale(coat)?};
  if !src_scale.is_finite()||src_scale<=0. {return Err("invalid packed skin scale".into())}
  Ok((kind,coat,local,2.*scale*src_scale))
 }
 fn set_skin_on(engine:&mut RigEngine,coat:u8,skin_key:&str,hook_family:&str,spec:&AnimalSpec,active:&[String])->Result<(),String>{
  let native=animals_gen::skin_at(coat as usize).ok_or("invalid native skin")?;
  if native.key != skin_key || native.family != hook_family{return Err("packed skin identity/hook family does not match the native rig".into())}
  let hooks=pack_render::native_hooks(native,active)?;
  engine.setSpec(spec,Some(hooks));Ok(())
 }
 fn set_skin(&mut self,coat:u8,skin_key:&str,hook_family:&str,spec:&AnimalSpec,active:&[String])->Result<(),String>{Self::set_skin_on(&mut self.engine,coat,skin_key,hook_family,spec,active)}
 pub fn commands(&mut self,id:u32,scale:f64,sink:&mut DrawSink)->Result<(),String>{
  let(kind,coat,local,k)=Self::draw_params(id,scale)?;
  if matches!(kind,16|17){yarn_draw::draw_yarn(sink,local as i32,32,kind==17);return Ok(())}
  let pack=self.asset()?;
  if self.prepared.as_ref().is_none_or(|p|!p.matches(&pack,&self.capabilities)){self.prepared=Some(eval::PreparedProduction::new(Arc::clone(&pack),&self.capabilities)?);}
  let sample=self.prepared.as_mut().expect("prepared initialized").frame(id)?;
  Self::set_skin_on(&mut self.engine,coat,&sample.frame.skin.key,&sample.frame.skin.hook_family,&sample.spec,&sample.active_capabilities)?;
  self.engine.adjustTail=None;
  self.engine.frontSeparation=0.;
  if kind>=18{
   let f=sample.frame.frame;
   let q=sample.raw_pose;
   let orange=coat==1;
   let count=sample.frame.meta.count;
   let sit_t=if count>1{(local%count)as f64/(count-1)as f64}else{0.0};
   if f.board>0.{draw_rest_board(sink,f.board);}
   sink.save();
   if f.height!=0.{sink.translate(0.,-CE*f.height)}
   self.engine.frontSeparation=if orange{0.72*f.fold}else{0.0};
   // Upstream v1.9.0 graphics.h deliberately uses adjustTail=nullptr;
   // the old v0.8.1 explicit rest-tail overrides are NOT a fallback.
   self.engine.draw(sink,q,k);
   self.engine.adjustTail=None;
   self.engine.frontSeparation=0.;
   sink.restore();
   if f.fold>0.{draw_rest_folded_leg(sink,&self.engine.sk,f.fold,orange);}
   if kind==Clip::NkSit as usize{draw_rest_question(sink,&self.engine.sk,sit_t);}
   return Ok(())
  }
  // Production sample preserves only classic fields not representable by
  // the 70 packed channels; every represented channel is official data.
  self.engine.draw(sink,sample.raw_pose,k);Ok(())
 }
 pub fn command_buffer(&mut self,id:u32,scale:f64)->Result<DrawSink,String>{let(_,_,_,k)=Self::draw_params(id,scale)?;let mut s=DrawSink::new();s.reset(300.,300.,k);self.commands(id,scale,&mut s)?;Ok(s)}
 /// The compact index derives its stable frames from the exact verified pack
 /// at startup without retaining the expanded frame allocation.
 pub fn gait_pose(id:u32)->Result<[f64;70],String>{clip_index::gait_pose(id)}
 pub fn smoothed_commands(&mut self,target_id:u32,channels:&[f64;70],scale:f64,sink:&mut DrawSink)->Result<(),String>{
  let(kind,coat,_,k)=Self::draw_params(target_id,scale)?;
  if matches!(kind,16|17){return Err("prop cannot be smoothed".into());}
  if !channels.iter().all(|v|v.is_finite()){return Err("non-finite interpolated pose".into())}
  let sample=eval::production_smoothed_from_index(target_id,&self.capabilities,channels)?;
  self.set_skin(coat,&sample.skin.key,&sample.skin.hook_family,&sample.spec,&sample.active_capabilities)?;
  self.engine.adjustTail=None;
  self.engine.frontSeparation=0.;
  self.engine.draw(sink,sample.raw_pose,k);
  Ok(())
 }
 pub fn smoothed_command_buffer(&mut self,target_id:u32,channels:&[f64;70],scale:f64)->Result<DrawSink,String>{let(_,_,_,k)=Self::draw_params(target_id,scale)?;let mut s=DrawSink::new();s.reset(300.,300.,k);self.smoothed_commands(target_id,channels,scale,&mut s)?;Ok(s)}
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
  pub fn release_surface(&mut self){self.raster.release_surface();self.rig.release_asset();}
  pub fn render(&mut self,id:u32,scale:f64)->Result<Frame,String>{let (_,_,_,k)=LiveRig::draw_params(id,scale)?;
   let rig=&mut self.rig;let mut result=Ok(());
   let f=self.raster.rasterize(scale,k,|sink|{result=rig.commands(id,scale,sink);});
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


#[cfg(test)]
mod asset_render_tests{
 use super::*;
 #[test]
 fn production_live_rig_uses_same_locked_asset_for_all_native_coats(){
  let mut rig=LiveRig::new();
  for coat in 0..15u32{
   let id=(Clip::Sit as u32)<<16 | (coat<<12) | 9;
   let a=rig.command_buffer(id,1.).unwrap();
   let b=rig.command_buffer(id,1.).unwrap();
   assert!(!a.buf.is_empty(),"coat {coat}");
   assert_eq!(a.buf,b.buf,"repeat command stream coat {coat}");
   assert_eq!(a.images.len(),b.images.len());
   for (a,b) in a.images.iter().zip(&b.images){
    assert_eq!((a.w,a.h,&a.pixels),(b.w,b.h,&b.pixels),"coat {coat}");
   }
  }
  assert!(rig.pack.is_some());assert!(rig.prepared.is_some());
  let bad=rig.command_buffer(u32::MAX,1.);
  assert!(bad.is_err());
  rig.release_asset();assert!(rig.pack.is_none());assert!(rig.prepared.is_none());
 }
 #[test]
 fn mutating_verified_frame_in_test_changes_actual_desktop_draw(){
  let id=(Clip::Walk as u32)<<16|3;
  let mut rig=LiveRig::new();
  let before=rig.command_buffer(id,1.).unwrap();
  let verified=rig.pack.as_ref().unwrap();
  let mut changed=(**verified).clone();
  let offset=changed.clip(changed.skin("black").unwrap(),"clip.walk").unwrap().frame_start+3;
  changed.frames[offset].pose[1]+=4.;
  rig.pack=Some(Arc::new(changed));
  let after=rig.command_buffer(id,1.).unwrap();
  assert_ne!(before.buf,after.buf,"desktop draw cannot ignore changed packed channels");
 }
 #[test] fn compact_transient_commands_match_full_pack_reference(){
 let p=embedded::embedded_pack().unwrap();clip_index::initialize_runtime(&p).unwrap();
 for coat in 0..15u8{for kind in [Clip::Idle,Clip::Walk,Clip::Run,Clip::NkIdle,Clip::NkSlowWalk,Clip::NkLastStep]{
 let Some(meta)=kind.meta_for(coat) else{continue};
 let id=(kind as u32)<<16|((coat as u32)<<12)|((meta.dirs/3)*meta.count+meta.count/2);
 let mut channels=LiveRig::gait_pose(id).unwrap();channels[1]+=1.25;channels[3]-=0.137;channels[49]*=0.71;
 let mut old=LiveRig::new();let (_,_,_,k)=LiveRig::draw_params(id,0.275).unwrap();
 let sample=eval::production_smoothed_frame(&p,id,&old.capabilities,&channels).unwrap();
 old.set_skin(coat,&sample.frame.skin.key,&sample.frame.skin.hook_family,&sample.spec,&sample.active_capabilities).unwrap();
 old.engine.adjustTail=None;old.engine.frontSeparation=0.;
 let mut reference=DrawSink::new();reference.reset(300.,300.,k);old.engine.draw(&mut reference,sample.raw_pose,k);
 let mut new=LiveRig::new();let actual=new.smoothed_command_buffer(id,&channels,0.275).unwrap();
 assert_eq!(reference.buf.iter().map(|n|n.to_bits()).collect::<Vec<_>>(),actual.buf.iter().map(|n|n.to_bits()).collect::<Vec<_>>(),"coat {coat} kind {kind:?}");
 assert_eq!(reference.images.len(),actual.images.len());for (a,b) in reference.images.iter().zip(&actual.images){assert_eq!((a.w,a.h,&a.pixels),(b.w,b.h,&b.pixels));}
 assert!(new.pack.is_none());assert!(new.prepared.is_none());
 }}
 }
 #[test]
 fn transient_mixer_uses_actual_interpolated_channels(){
  let id=(Clip::Walk as u32)<<16|3;
  let mut rig=LiveRig::new();
  let a=LiveRig::gait_pose(id).unwrap();
  let mut b=a;b[1]+=2.;
  let x=rig.smoothed_command_buffer(id,&a,1.).unwrap();
  let y=rig.smoothed_command_buffer(id,&b,1.).unwrap();
  assert_ne!(x.buf,y.buf);
  assert!(rig.pack.is_none());assert!(rig.prepared.is_none());
  let bad=[f64::NAN;70];
  assert!(rig.smoothed_command_buffer(id,&bad,1.).is_err());
 }
}
