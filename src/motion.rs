//! Pure Rust motion, interaction and timing port based on the upstream MIT Pet state machine.
//! Rendering and OS presentation are supplied separately so behavior is testable on Linux.
use std::{f64::consts::{PI,TAU},rc::Rc};
use crate::{gesture::{Kind,ShakeDetector},render::{self,Clip,Frame},orbit::{OrbitDetector,OrbitSignal,OrbitRecovery,OrbitPhase}};
#[derive(Clone,Copy,Debug)] pub(crate) struct TightFollow{pub enabled:bool,pub sit:bool,pub prone:bool,pub wake:bool,pub rest:bool,pub dizzy:bool,pub board:bool}
impl Default for TightFollow{fn default()->Self{Self{enabled:false,sit:true,prone:true,wake:true,rest:false,dizzy:false,board:false}}}
pub(crate) trait MotionFrames{
 fn frame(&mut self,id:u32,scale:f64)->Result<Rc<Frame>,String>;
 fn gait_pose(&mut self,_id:u32,_scale:f64)->Result<[f64;70],String>{Err("pose transition backend unavailable".into())}
 fn smoothed_frame(&mut self,_id:u32,_pose:&[f64;70],_scale:f64)->Result<Rc<Frame>,String>{Err("pose transition backend unavailable".into())}
 fn end_transition(&mut self){}
}
const MAX_SETTLED_FRAME_AND_DIB_BYTES:usize=1024*1024;
pub(crate) struct SettledFrame{id:u32,scale:u64,frame:Rc<Frame>}
impl SettledFrame{
 pub(crate) fn from_draw(d:&Draw)->Option<Self>{
  (!d.transient&&d.frame.allocated_bytes().saturating_add(d.frame.pixels.len())<=MAX_SETTLED_FRAME_AND_DIB_BYTES).then(||Self{id:d.id,scale:d.scale.to_bits(),frame:Rc::clone(&d.frame)})
 }
 pub(crate) fn same_draw(&self,d:&Draw)->bool{self.id==d.id&&self.scale==d.scale.to_bits()&&Rc::ptr_eq(&self.frame,&d.frame)}
 fn lookup(&self,id:u32,scale:f64)->Option<Rc<Frame>>{(self.id==id&&self.scale==scale.to_bits()).then(||Rc::clone(&self.frame))}
}
pub(crate) struct ReuseSettled<'a,F>{pub supply:&'a mut F,pub settled:Option<&'a SettledFrame>}
impl<F:MotionFrames> MotionFrames for ReuseSettled<'_,F>{
 fn frame(&mut self,id:u32,scale:f64)->Result<Rc<Frame>,String>{if let Some(f)=self.settled.and_then(|s|s.lookup(id,scale)){Ok(f)}else{self.supply.frame(id,scale)}}
 fn gait_pose(&mut self,id:u32,scale:f64)->Result<[f64;70],String>{self.supply.gait_pose(id,scale)}
 fn smoothed_frame(&mut self,id:u32,pose:&[f64;70],scale:f64)->Result<Rc<Frame>,String>{self.supply.smoothed_frame(id,pose,scale)}
 fn end_transition(&mut self){self.supply.end_transition();}
}
struct PlainFrames<F>(F);
impl<F> MotionFrames for PlainFrames<F> where F:FnMut(u32,f64)->Result<Rc<Frame>,String>{fn frame(&mut self,id:u32,scale:f64)->Result<Rc<Frame>,String>{(self.0)(id,scale)}}
#[path="motion_rest.rs"]mod rest;
#[path="gait_envelope.rs"]mod gait_envelope;
#[derive(Debug,Clone,Copy,PartialEq)] pub struct Screen{pub key:usize,pub left:i32,pub top:i32,pub right:i32,pub bottom:i32,pub dpi:f64}
impl Screen{pub fn scale(&self,size:u16)->f64{self.dpi.clamp(0.5,8.)*f64::from(size)/200.}pub(crate) fn contains(&self,p:(i32,i32))->bool{p.0>=self.left&&p.0<self.right&&p.1>=self.top&&p.1<self.bottom}}
#[derive(Debug,Clone,Copy)] struct Action{clip:Clip,start:f64,duration:f64}
#[derive(Clone,Copy)]struct FunPlay{action:crate::fun_pose::Action,start:f64,pointer:(i32,i32),base_id:u32,origin:(f64,f64),wall_side:i8,wall_goal:Option<(f64,f64)>,scale:Option<u64>,tail_radius:Option<f64>}
#[derive(Debug,Default,Clone,Copy,PartialEq,Eq)] pub struct SoundCue{pub stop_happy:bool,pub start_happy:bool}
pub struct Draw{pub id:u32,pub scale:f64,pub frame:Rc<Frame>,pub x:f64,pub y:f64,pub alpha:u8,pub transient:bool}
pub struct Step{pub cat:Draw,pub yarn:Option<Draw>,pub period:f64,pub clip:Clip,pub cues:SoundCue}
const SLEEP_AFTER:f64=4.4;const WAKE_PX:f64=5.;const RUN_WAKE_PX:f64=26.;const RUN_WAKE_SPEED:f64=260.;const FAST_WAKE:f64=0.26;const WAKE_RISE:f64=0.35;const WAKE_DURATION:f64=2.8;
pub struct Motion{
 pub last:(i32,i32),pub drag:bool,pub dpi:f64,
 contextual_reach:bool,target_screen:Option<Screen>,handoff_from:Option<Screen>,crossing:bool,continuity:bool,follow_velocity:(f64,f64),
 fun_enabled:bool,fun_faulted:bool,fun:Option<FunPlay>,lure_target:Option<(f64,f64)>,
 screen:Option<Screen>,x:f64,y:f64,angle:f64,phase:f64,last_move:f64,action:Option<Action>,ball_x:f64,ball_y:f64,vx:f64,vy:f64,spin:f64,released:f64,wake:f64,flipped:bool,
 cap_hz:f64,wake_full:bool,rest_anchor:Option<(f64,f64)>,pointer_history:[(f64,f64,f64);8],pointer_samples:usize,
 coat:u8,rendered_coat:Option<u8>,tight:TightFollow,
 state:rest::RestState,envelope:gait_envelope::Envelope,mix:rest::GaitMix,
 shake:ShakeDetector,gesture:Option<(f64,f64,f64)>,gesture_ready:f64,turn_sound:bool,
 enhanced:bool,orbit_detector:OrbitDetector,orbit_recovery:OrbitRecovery,orbit_clip:Option<Clip>,orbit_tracking:bool,orbit_blocked:bool,orbit_size:Option<u16>,pending_orbit_stop:bool,last_display:Option<(f64,f64)>,pending_display:Option<(f64,f64)>,placement_side:Option<(i8,i8)>,
}
impl Default for Motion{fn default()->Self{Self{last:(0,0),drag:false,dpi:1.,contextual_reach:false,target_screen:None,handoff_from:None,crossing:false,continuity:false,follow_velocity:(0.,0.),fun_enabled:false,fun_faulted:false,fun:None,lure_target:None,screen:None,x:0.,y:0.,angle:-PI/4.,phase:0.,last_move:0.,action:None,ball_x:0.,ball_y:0.,vx:0.,vy:0.,spin:0.,released:-10.,wake:-10.,flipped:false,cap_hz:60.,wake_full:false,rest_anchor:None,pointer_history:[(0.,0.,0.);8],pointer_samples:0,coat:0,rendered_coat:None,tight:TightFollow::default(),state:rest::RestState::default(),envelope:gait_envelope::Envelope::default(),mix:rest::GaitMix::default(),shake:ShakeDetector::default(),gesture:None,gesture_ready:-10.,turn_sound:false,enhanced:false,orbit_detector:OrbitDetector::default(),orbit_recovery:OrbitRecovery::default(),orbit_clip:None,orbit_tracking:false,orbit_blocked:false,orbit_size:None,pending_orbit_stop:false,last_display:None,pending_display:None,placement_side:None}}}
fn bounded(v:f64,a:f64,b:f64)->f64{if a<=b{v.clamp(a,b)}else{(a+b)*0.5}}
// std::remainder uses the nearest integer with ties-to-even, not signed modulo.
fn wrap(v:f64)->f64{v-TAU*(v/TAU).round_ties_even()}
fn active(a:Option<Action>,t:f64)->bool{a.is_some_and(|a|t-a.start<a.duration)}
// The held-ball velocity is physical pixels/second. Match old 60Hz
// arithmetic exactly; other rates compose the same first-order response.
fn ball_velocity(previous:f64,delta:f64,dt:f64,limit:f64)->f64{
 let keep=if dt==1./60.{0.65}else{0.65f64.powf(dt*60.)};
 let incoming=if dt==1./60.{0.35}else{1.-keep};
 (keep*previous+incoming*delta/dt).clamp(-limit,limit)
}
// Bounded physical vector substeps on monitor handoffs and recovery.
// Ordinary follow is unchanged. Interruptions keep the actual velocity.
fn continuous_step(current:(f64,f64),target:(f64,f64),follow:f64,dt:f64,s:f64,limit:f64,velocity:&mut(f64,f64))->(f64,f64){
 let(dx,dy)=(target.0-current.0,target.1-current.1);let distance=dx.hypot(dy);
 let desired=if distance>0.{(follow/dt).min(limit/distance)}else{0.};
 let (ux,uy)=(dx*desired,dy*desired);let (dvx,dvy)=(ux-velocity.0,uy-velocity.1);
 let len=dvx.hypot(dvy);let gain=if len>0.{(4800.*s*dt/len).min(1.)}else{1.};
 velocity.0+=dvx*gain;velocity.1+=dvy*gain;
 let(mut sx,mut sy)=(velocity.0*dt,velocity.1*dt);
 if distance<=0.01||(sx*dx+sy*dy>=distance*distance&&distance>0.){sx=dx;sy=dy;*velocity=(sx/dt,sy/dt);}
 (sx,sy)
}
// Route between displays through a common visible seam when one exists.
// Never hard-clamp the current world anchor onto the cursor's new monitor.
fn seam_target(from:Screen,to:Screen,a:(f64,f64),target:(f64,f64),size:u16)->(f64,f64){
 if from.key==to.key{return target;}
 let dpi=from.dpi.max(to.dpi).clamp(0.5,8.);let s=dpi*f64::from(size)/100.;
 if from.right<=to.left||to.right<=from.left{
  let lo=from.top.max(to.top)as f64+44.*dpi+108.*s;let hi=from.bottom.min(to.bottom)as f64-40.*s;
  if lo<=hi{let y=target.1.clamp(lo,hi);
   if a.1<lo||a.1>hi{let margin=(108.*s).min(0.5*(from.right as f64-from.left as f64));
    return(bounded(a.0,from.left as f64+margin,from.right as f64-margin),y);}
   return(target.0,y);
  }
 }
 if from.bottom<=to.top||to.bottom<=from.top{
  let margin=108.*s;let lo=from.left.max(to.left)as f64+margin;let hi=from.right.min(to.right)as f64-margin;
  if lo<=hi{let x=target.0.clamp(lo,hi);
   if a.0<lo||a.0>hi{let top=(44.*dpi+108.*s).min(0.5*(from.bottom as f64-from.top as f64));
    let bottom=(40.*s).min(0.5*(from.bottom as f64-from.top as f64));
    return(x,bounded(a.1,from.top as f64+top,from.bottom as f64-bottom));}
   return(x,target.1);
  }
 }
 // Gapped layouts can have invisible desktop pixels; keep finite movement.
 target
}
impl Motion{
 pub(crate) fn set_enhanced(&mut self,on:bool){if self.enhanced!=on{self.reset_enhanced();self.orbit_blocked=false;self.enhanced=on;}}
 pub(crate) fn reset_enhanced(&mut self){self.orbit_detector.reset();self.orbit_recovery.cancel();self.orbit_clip=None;self.orbit_tracking=false;self.orbit_size=None;self.pending_orbit_stop=false;self.last_display=None;self.placement_side=None;}
 pub(crate) fn cancel_orbit(&mut self,t:f64){if !self.enhanced{return}if self.orbit_recovery.active(){self.last_move=t;self.action=None;if let Some((x,y))=self.last_display{self.x=x;self.y=y;}}self.orbit_recovery.cancel();self.orbit_clip=None;self.pending_orbit_stop=false;self.orbit_detector.reset();self.orbit_tracking=false;}
 pub(crate) fn set_orbit_blocked(&mut self,blocked:bool,t:f64){if !self.enhanced{return}if blocked&&!self.orbit_blocked{self.cancel_orbit(t);}self.orbit_blocked=blocked;}
 fn recovery_gain(&mut self,t:f64,target:(f64,f64),size:f64)->f64{if !self.enhanced||!self.orbit_recovery.active(){return 1.}match self.orbit_recovery.phase(t,target,size){OrbitPhase::Rejoin{gain}=>gain,OrbitPhase::Tumble{..}=>0.,OrbitPhase::Idle=>{self.orbit_clip=None;1.}}}
 fn target_position(&mut self,coat:u8,scale:f64,screen:Screen,p:(f64,f64),a:(f64,f64),radius:f64,min_top:f64)->(f64,f64){
  debug_assert!(self.enhanced);self.envelope.update(coat,scale);self.envelope.place_bounded(p,a,radius,min_top,screen,self.placement_side).map_or(a,|q|q.anchor)
 }
 pub fn configure(&mut self,coat:u8,mut tight:TightFollow){self.coat=coat;tight.enabled&=rest::supports(coat);self.tight=tight;}
 pub(crate) fn placement_screen_point(&mut self,p:(i32,i32),t:f64,size:u16,target:Screen)->(i32,i32){
   self.note_target_screen(target,t);
   let rest=rest::supports(self.coat)&&self.rendered_coat==Some(self.coat);if rest{self.prepare_rest_screen(p,t,size);}
   if self.screen.is_some()&&(self.crossing||rest&&self.holds_position(t)){return (self.x.round()as i32,self.y.round()as i32);}
   p
  }
  fn note_target_screen(&mut self,target:Screen,_t:f64){
   if let Some(previous)=self.target_screen{if previous!=target{
    if let Some((x,y))=self.last_display{self.x=x;self.y=y;}
    self.handoff_from=self.screen.or(Some(previous));self.crossing=true;self.continuity=true;self.cancel_fun_action();self.lure_target=None;if self.enhanced{self.reset_enhanced();}
    self.reset_gesture();self.clear_orbit_turns();self.rest_anchor=None;self.pointer_samples=0;
   }}
   self.target_screen=Some(target);
  }
  fn target_screen_for(&self,screen:Screen)->Screen{self.target_screen.unwrap_or(screen)}
  fn pointer_dpi(&self,screen:Screen)->f64{self.target_screen_for(screen).dpi.clamp(0.5,8.)}
  fn display_fence(&self,screen:Screen)->f64{
   // The shared horizontal seam of stacked monitors is not an exterior
   // top edge; permit the crop to straddle it during a finite handoff.
   // Resume the unchanged per-monitor top fence once the target is reached.
   if self.crossing{if let Some(from)=self.handoff_from{let to=self.target_screen_for(screen);
    let seam=from.bottom==to.top||to.bottom==from.top;
    if seam&&(screen.key==from.key||screen.key==to.key)&&self.x>=from.left.max(to.left)as f64&&self.x<from.right.min(to.right)as f64{
     return from.top.min(to.top)as f64+44.*self.dpi;
    }
   }}
   screen.top as f64+44.*self.dpi
  }
  fn pursuit_target(&self,screen:Screen,target:(f64,f64),size:u16)->(f64,f64){
   if self.crossing{seam_target(screen,self.target_screen_for(screen),(self.x,self.y),target,size)}else{target}
  }
  fn advance_follow(&mut self,target:(f64,f64),follow:f64,dt:f64,s:f64,limit:f64,screen:Screen,t:f64){
   if let Some(fun)=self.fun{if fun.action!=crate::fun_pose::Action::Pounce{
    let progress=((t-fun.start)/fun.action.duration()).clamp(0.,1.);
    let smooth=|x:f64|{let x=x.clamp(0.,1.);x*x*(3.-2.*x)};
    let(mut x,mut y)=fun.origin;
    match fun.action{
     crate::fun_pose::Action::TailChase=>{
      let radius=fun.tail_radius.unwrap_or_else(||{
       let margin=108.*s;
       let rx=(x-screen.left as f64-margin).min(screen.right as f64-margin-x).max(0.);
       let ry=(y-screen.top as f64-44.*self.dpi-margin).min(screen.bottom as f64-40.*s-y).max(0.);
       (18.*s).clamp(10.*self.dpi,14.*self.dpi).min(rx/2.).min(ry/2.)
      });
      if radius<4.*s{self.cancel_fun_action();return;}
      if let Some(f)=&mut self.fun{f.tail_radius=Some(radius);}
      let (dx,dy)=(fun.origin.0-f64::from(fun.pointer.0),fun.origin.1-f64::from(fun.pointer.1));let len=dx.hypot(dy);
      let away=if len>1e-6{(dx/len,dy/len)}else{(1.,0.)};
      let theta=crate::fun_pose::tail_turn(progress);
      // Both the native pose and physical small loop follow the same turn.
      x+=radius*(away.0*(1.-theta.cos())-away.1*theta.sin());
      y+=radius*(away.1*(1.-theta.cos())+away.0*theta.sin());
     },
     crate::fun_pose::Action::WallScratch=>{if let Some(goal)=fun.wall_goal{
      let u=smooth(progress/0.30)*smooth((1.-progress)/0.22);
      x+=(goal.0-x)*u;y+=(goal.1-y)*u;
     }},
     _=>{}
    }
    self.follow_velocity=((x-self.x)/dt,(y-self.y)/dt);self.x=x;self.y=y;return;
   }}
   let pounce=self.fun.filter(|f|f.action==crate::fun_pose::Action::Pounce);
   let(sx,sy)=if self.continuity||pounce.is_some(){
    let launch=pounce.map_or(1.,|f|{let x=((t-f.start)/f.action.duration()-0.18)/0.22;let x=x.clamp(0.,1.);x*x*(3.-2.*x)});
    continuous_step((self.x,self.y),target,follow*launch,dt,s,limit,&mut self.follow_velocity)
   }
    else{let sx=(target.0-self.x)*follow;let sy=(target.1-self.y)*follow;self.follow_velocity=(sx/dt,sy/dt);(sx,sy)};
   self.x+=sx;self.y+=sy;
   if self.continuity&&self.target_screen_for(screen)==screen&&(target.0-self.x).hypot(target.1-self.y)<=2.*s{
    self.crossing=false;self.continuity=false;self.handoff_from=None;
   }
  }
  fn crossing_velocity_scale(&mut self,dpi:f64){if self.dpi!=dpi{self.reset_gesture();self.pointer_samples=0;self.rest_anchor=None;}}
  // Upgrade only an actual held primary gesture, never infer OS input.
  pub(crate) fn set_contextual_drag(&mut self,reach:bool){if self.drag&&reach&&!self.contextual_reach{
   self.contextual_reach=true;self.released=-10.;self.vx=0.;self.vy=0.;self.state.push_speed=0.;self.state.push_phase=0.;
  }}
  fn ball_drag(&self)->bool{self.drag&&!self.contextual_reach}
  #[cfg(test)] pub(crate) fn contextual_reach_for_test(&self)->bool{self.contextual_reach}
  pub(crate) fn world_anchor(&self)->Option<(f64,f64)>{self.screen.map(|_|self.last_display.unwrap_or((self.x,self.y)))}
  pub(crate) fn set_fun_actions(&mut self,enabled:bool){if enabled&&!self.fun_enabled{self.fun_faulted=false;}self.fun_enabled=enabled;if !enabled{self.cancel_fun_action();}}
  pub(crate) fn cancel_fun_action(&mut self){if self.fun.take().is_some()&&self.screen.is_some(){if let Some((x,y))=self.last_display{self.x=x;self.y=y;}self.continuity=true;}}
  pub(crate) fn request_fun_action(&mut self,action:crate::fun_pose::Action,t:f64)->bool{self.request_fun_action_at(action,t,self.last)}
  pub(crate) fn request_fun_action_at(&mut self,action:crate::fun_pose::Action,t:f64,p:(i32,i32))->bool{
   if action==crate::fun_pose::Action::WallScratch{return false;}
   self.request_fun_with_side(action,t,p,0)
  }
  // App verifies no neighbouring display occupies the requested edge.
  pub(crate) fn request_wall_action_at(&mut self,t:f64,p:(i32,i32),side:i8)->bool{
   let Some(screen)=self.screen else{return false;};
   let distance=if side<0{p.0 as f64-screen.left as f64}else{screen.right as f64-1.-p.0 as f64};
   if !matches!(side,-1|1)||!screen.contains(p)||distance<0.||distance>22.*self.dpi{return false;}
   self.request_fun_with_side(crate::fun_pose::Action::WallScratch,t,p,side)
  }
  fn request_fun_with_side(&mut self,action:crate::fun_pose::Action,t:f64,p:(i32,i32),wall_side:i8)->bool{
   if !self.fun_enabled||self.fun_faulted||!t.is_finite()||!crate::fun_pose::supported(self.coat)||self.screen.is_none()||
    self.rendered_coat!=Some(self.coat)||self.fun.is_some()||self.drag||self.crossing||self.continuity||
    active(self.action,t)||self.rest_observed()||self.state_rejoining()||self.orbit_recovery.active()||
    self.orbit_tracking||self.orbit_blocked||self.mix_mixing()||!self.fun_base_ready(action)||t-self.released<0.9{return false;}
   let Some(base_id)=self.last_fun_base() else{return false;};let origin=self.world_anchor().unwrap_or((self.x,self.y));
   self.fun=Some(FunPlay{action,start:t,pointer:p,base_id,origin,wall_side,wall_goal:None,scale:None,tail_radius:None});self.mix=rest::GaitMix::default();true
  }
  // Optional visual lure never changes the real mouse coordinate. Clamp its
  // influence in physical coordinates and never use it for pointer clearance,
  // real input/gestures, rest detection, ball placement or monitor identity.
  pub(crate) fn set_lure_target(&mut self,target:Option<(f64,f64)>){
   self.lure_target=target.filter(|&(x,y)|x.is_finite()&&y.is_finite());
  }
  fn aim_point(&self,p:(f64,f64),screen:Screen,t:f64)->(f64,f64){
   if let Some((x,y))=self.lure_target{
    if !self.drag&&!self.crossing&&!self.continuity&&!self.rest_observed()&&!self.state_rejoining()&&!self.orbit_recovery.active()&&!self.orbit_blocked&&(rest::supports(self.coat)||!self.wake_active(t)&&t-self.last_move<1.1){
     let(dx,dy)=(x-p.0,y-p.1);let len=dx.hypot(dy);
     if len.is_finite()&&len>0.&&len<=64.*self.dpi{
      return(bounded(p.0+dx,screen.left as f64,screen.right as f64-1.),bounded(p.1+dy,screen.top as f64,screen.bottom as f64-1.));}
    }
   }
   p
  }
  fn update_fun_action(&mut self,p:(i32,i32),t:f64){
   if let Some(fun)=self.fun{
    let moved=(f64::from(p.0)-f64::from(fun.pointer.0)).hypot(f64::from(p.1)-f64::from(fun.pointer.1))>2.*self.dpi;
    if moved||self.drag||self.crossing||self.continuity||active(self.action,t)||self.orbit_recovery.active()||self.orbit_blocked||t<fun.start||t-fun.start>=fun.action.duration(){self.cancel_fun_action();}
    else{self.last_move=t;}
   }
  }
  // Explicit original animation overlay, not another frame-ID bank. Use the
  // very same selected stable base pose, never cache the transformed result.
  fn fun_frame<F:MotionFrames>(&mut self,clip:Clip,id:u32,scale:f64,t:f64,screen:Screen,p:(f64,f64),frames:&mut F)->Option<Rc<Frame>>{
   let fun=self.fun?;if fun.scale.is_some_and(|v|v!=scale.to_bits()){self.cancel_fun_action();return None;}if let Some(f)=&mut self.fun{f.scale=Some(scale.to_bits());}
   if !crate::clip_index::is_stable_gait(clip as u32)||fun.action!=crate::fun_pose::Action::Pounce&&clip!=Clip::NkIdle{
    self.cancel_fun_action();return None;
   }
   let progress=((t-fun.start)/fun.action.duration()).clamp(0.,1.);
   if fun.action==crate::fun_pose::Action::WallScratch{
    let base=match frames.gait_pose(fun.base_id,scale){Ok(v)=>v,Err(_)=>{self.cancel_fun_action();self.fun_faulted=true;return None;}};
    let side=fun.wall_side;
    if fun.wall_goal.is_none(){
     // One temporary apex render verifies real native crop and support
     // before approaching a fixed wall plane. No canonical cache insertion.
     let goal=(||->Option<(f64,f64)>{
      let pose=crate::fun_pose::pose_on_wall(&base,self.coat,0.5,side)?;
      let plane=(base[0]+41.*f64::from(side))*2.*scale;
      let contacts=crate::fun_pose::wall_contact_x(&base,0.5,side,scale)?;
      if contacts.iter().any(|&v|!v.is_finite()||(v-plane).abs()>0.75){return None;}
      let apex=frames.smoothed_frame(fun.base_id,&pose,scale).ok()?;
      let wall=if side<0{screen.left as f64+2.*self.dpi}else{screen.right as f64-2.*self.dpi};
      self.safe_wall_goal(&apex,wall-plane,fun.origin,p,screen)
     })();
     let Some(goal)=goal else{self.cancel_fun_action();frames.end_transition();return None;};
     if let Some(f)=&mut self.fun{f.wall_goal=Some(goal);}
    }
    let result=crate::fun_pose::pose_on_wall(&base,self.coat,progress,side).and_then(|v|frames.smoothed_frame(fun.base_id,&v,scale).ok());
    if result.is_none(){self.cancel_fun_action();self.fun_faulted=true;frames.end_transition();}
    return result;
   }
   let result=(||->Result<Rc<Frame>,String>{
    let mut base=if fun.action==crate::fun_pose::Action::Pounce{
     // Start the pounce from the actual modern idle pose. By its landing
     // phase ease back into the currently selected ordinary gait, rather
     // than dropping from a running base into idle mid-crouch.
     let idle=render::sprite_id(self.coat,Clip::NkIdle,self.angle,0.5);
     let mut base=frames.gait_pose(idle,scale)?;
     if progress>0.72{let other=frames.gait_pose(id,scale)?;let x=((progress-0.72)/0.28).clamp(0.,1.);
      crate::clip_index::advance_gait_pose(&mut base,&other,x*x*(3.-2.*x));}
     base
    }else{frames.gait_pose(fun.base_id,scale)?};
    if let Some(pose)=crate::fun_pose::pose(&base,self.coat,fun.action,progress){base=pose;}else{return Err("fun pose not supported".into());}
    frames.smoothed_frame(id,&base,scale)
   })().ok();
   if result.is_none(){self.cancel_fun_action();self.fun_faulted=true;eprintln!("optional fun animation unavailable; ordinary pose retained");frames.end_transition();}
   result
  }
 pub fn reset_screen(&mut self){if self.enhanced{self.reset_enhanced();}self.screen=None;self.last_display=None;self.pending_display=None;self.target_screen=None;self.handoff_from=None;self.crossing=false;self.continuity=false;self.follow_velocity=(0.,0.);self.contextual_reach=false;self.cancel_fun_action();self.lure_target=None;self.mix=rest::GaitMix::default();self.reset_gesture();self.released=-10.;self.wake=-10.;self.wake_full=false;self.rest_anchor=None;self.pointer_samples=0;}
 pub fn screen_key(&self)->Option<usize>{self.screen.map(|s|s.key)}
 pub fn set_cap_hz(&mut self,hz:u32){self.cap_hz=f64::from(hz.clamp(30,120));}
 fn record_pointer(&mut self,x:f64,y:f64,t:f64){if self.pointer_samples==8{self.pointer_history.copy_within(1..8,0);self.pointer_samples-=1;}self.pointer_history[self.pointer_samples]=(x,y,t);self.pointer_samples+=1;}
 fn pointer_speed(&self,x:f64,y:f64,t:f64)->f64{if self.pointer_samples<2{return 0.}let newest=self.pointer_samples-2;let mut oldest=newest;while oldest>0&&t-self.pointer_history[oldest-1].2<=0.15{oldest-=1;}let mut idx=oldest;for i in (oldest..=newest).rev(){if t-self.pointer_history[i].2>=0.05{idx=i;break;}}let(a,b,tt)=self.pointer_history[idx];let elapsed=t-tt;if elapsed<0.005||elapsed>0.15{0.}else{(x-a).hypot(y-b)/elapsed}}
 fn wake_progress(&self,t:f64)->f64{if self.wake<0.{0.}else if self.wake_full{(t-self.wake)/WAKE_DURATION}else{(t-self.wake)/FAST_WAKE*WAKE_RISE}}
 fn wake_active(&self,t:f64)->bool{self.wake>=0.&&self.wake_progress(t)<if self.wake_full{1.}else{WAKE_RISE}}
 fn finish_wake(&mut self,t:f64,lx:f64,ly:f64){self.wake=-10.;self.wake_full=false;self.last_move=t;self.rest_anchor=Some((lx,ly));}
 fn reset_gesture(&mut self){self.shake.reset();self.gesture=None;self.gesture_ready=-10.;}
 pub fn stop_happy(&mut self){self.turn_sound=false;}
 pub fn play(&mut self,clip:Clip,duration:f64,t:f64)->SoundCue{self.cancel_fun_action();let stop=self.turn_sound&&clip!=Clip::Purr360;if stop{self.turn_sound=false;}if rest::supports(self.coat){self.play_rest(clip,duration,t);}else{self.action=Some(Action{clip,start:t,duration});self.last_move=t;self.wake=-10.;self.wake_full=false;self.rest_anchor=None;}SoundCue{stop_happy:stop,start_happy:false}}
 // The desktop app's actual input durations differ from some nominal rig clip lengths.
 // Loading is baked/preview-only upstream, not a hidden user input action.
 pub fn trigger(&mut self,action:i32,t:f64)->Option<SoundCue>{
  self.cancel_fun_action();
  if !t.is_finite(){return None}
  if self.enhanced{self.cancel_orbit(t);}
  let(clip,seconds)=match action{8=>(Clip::PawLeft,0.42),9=>(Clip::PawRight,0.42),10=>(Clip::PawBoth,0.52),14=>(Clip::Meow,1.1),15=>(Clip::Roll,0.64),_=>return None};
  if action==8{self.reset_gesture();}
  if clip==Clip::Roll&&self.action.is_some_and(|a|(a.clip==Clip::Roll||a.clip==Clip::NkRoll)&&t-a.start<a.duration){return None}
  Some(self.play(clip,seconds,t))
 }
 pub fn set_drag(&mut self,held:bool,t:f64){if held{self.cancel_fun_action();self.lure_target=None;}if held&&self.enhanced{self.cancel_orbit(t);}if !held&&self.drag{self.released=if self.contextual_reach{-10.}else{t};self.drag=false;self.contextual_reach=false;self.last_move=t;self.reset_gesture();self.state.push_speed=0.;self.state.push_phase=0.;}else if held&&!self.drag{self.drag=true;self.contextual_reach=false;self.shake.reset();self.gesture=None;}}
 pub fn tick<F>(&mut self,p:(i32,i32),t:f64,dt:f64,screen:Screen,coat:u8,size:u16,opacity:u8,voice:bool,frame:F)->Result<Step,String> where F:FnMut(u32,f64)->Result<Rc<Frame>,String>{
   self.tick_with_frames(p,t,dt,screen,coat,size,opacity,voice,&mut PlainFrames(frame))
 }
 pub(crate) fn tick_with_frames<F:MotionFrames>(&mut self,p:(i32,i32),t:f64,dt:f64,screen:Screen,coat:u8,size:u16,opacity:u8,voice:bool,frame:&mut F)->Result<Step,String>{
   let step=self.tick_with_screens(p,t,dt,screen,screen,coat,size,opacity,voice,frame)?;self.confirm_presented();Ok(step)
  }
  pub(crate) fn tick_with_screens<F:MotionFrames>(&mut self,p:(i32,i32),t:f64,dt:f64,screen:Screen,target:Screen,coat:u8,size:u16,opacity:u8,voice:bool,frame:&mut F)->Result<Step,String>{
  if !t.is_finite()||!dt.is_finite()||!screen.dpi.is_finite()||screen.dpi<=0.||coat>=15||!matches!(size,55|78|116){return Err("invalid animation clock, screen or settings".into());}
  self.coat=coat;
  if !target.dpi.is_finite()||target.dpi<=0.{return Err("invalid target monitor".into());}
  self.note_target_screen(target,t);
  if self.rendered_coat!=Some(coat){if self.enhanced{self.reset_enhanced();}self.rendered_coat=Some(coat);self.cancel_fun_action();self.lure_target=None;self.crossing=false;self.continuity=false;self.follow_velocity=(0.,0.);self.mix=rest::GaitMix::default();frame.end_transition();if rest::supports(coat){self.reset_rest(t);}else{self.action=None;self.wake=-10.;self.wake_full=false;self.rest_anchor=None;self.pointer_samples=0;self.vx=0.;self.vy=0.;self.released=-10.;}}
  if self.enhanced{
   // Different monitor/DPI or size invalidates logical samples before the
   // next turn can count. The cursor is always the real OS point, never moved.
   if self.screen!=Some(screen)||self.orbit_size!=Some(size){self.reset_enhanced();self.orbit_size=Some(size);}
   else if self.crossing||self.drag||self.orbit_blocked{self.orbit_detector.reset();self.orbit_tracking=false;}
   else if !self.orbit_recovery.active(){
    let signal=self.orbit_detector.sample((f64::from(p.0)/screen.dpi,f64::from(p.1)/screen.dpi),t,f64::from(size));
    self.orbit_tracking=matches!(signal,OrbitSignal::Tracking);
    if matches!(signal,OrbitSignal::Trigger{..}){
     let clip=if rest::supports(coat)&&Clip::NkSpinFall.meta_for(coat).is_some(){Clip::NkSpinFall}else{Clip::SpinFall};
     if clip.meta_for(coat).is_some(){
      let anchor=self.last_display.unwrap_or((self.x,self.y));let stop=self.turn_sound;
      self.turn_sound=false;self.reset_gesture();self.gesture_ready=t+2.2;
      // Dizziness uses the exact original spin/fall clip, with no pose
      // regeneration. End previous rest/prop actions but keep the visible
      // world-space anchor and monitor for the separate recovery timeline.
      if rest::supports(coat){self.reset_rest(t);self.screen=Some(screen);self.clear_orbit_turns();}
      self.action=None;self.wake=-10.;self.wake_full=false;self.released=-10.;self.vx=0.;self.vy=0.;self.rest_anchor=None;self.pointer_samples=0;
      self.x=anchor.0;self.y=anchor.1;self.orbit_clip=Some(clip);self.orbit_recovery.begin(anchor,t,2.2);
      if stop{self.pending_orbit_stop=true;}
     }
    }
   }
   if let Some((anchor,progress))=self.orbit_recovery.tumble(t){
    if let Some(clip)=self.orbit_clip{self.x=anchor.0;self.y=anchor.1;self.follow_velocity=(0.,0.);self.last=p;self.last_move=t;self.dpi=screen.dpi.clamp(0.5,8.);
     let scale=screen.scale(size);let id=render::sprite_id(coat,clip,self.angle,progress);let(f,transient)=self.mix.present(clip,id,true,scale,t,dt.clamp(0.001,0.1),frame)?;
     let alpha=((u32::from(opacity.clamp(10,100))*255+50)/100)as u8;self.pending_display=Some(anchor);let stop=std::mem::take(&mut self.pending_orbit_stop);
     return Ok(Step{cat:Draw{id,scale,frame:f,x:anchor.0,y:anchor.1,alpha,transient},yarn:None,period:1./self.cap_hz,clip,cues:SoundCue{stop_happy:stop,start_happy:false}})
    }
   }
   if self.orbit_recovery.active(){self.last_move=t;}
  }
  self.update_fun_action(p,t);
  let step=if rest::supports(coat){self.tick_rest(p,t,dt.clamp(0.001,0.1),screen,size,opacity,voice,frame)}else{self.tick_legacy(p,t,dt,screen,coat,size,opacity,voice,frame)};
  self.pending_display=step.as_ref().ok().map(|v|(v.cat.x.round(),v.cat.y.round()));
  step
 }
 fn tick_legacy<F:MotionFrames>(&mut self,p:(i32,i32),t:f64,dt:f64,screen:Screen,coat:u8,size:u16,opacity:u8,voice:bool,frame:&mut F)->Result<Step,String>{
  if !t.is_finite()||!dt.is_finite()||!screen.dpi.is_finite()||screen.dpi<=0.||coat>=15||!matches!(size,55|78|116){return Err("invalid animation clock, screen or settings".into());}let dt=dt.clamp(0.001,0.1);let mut cues=SoundCue::default();let initial=self.screen.is_none();let dpi=screen.dpi.clamp(0.5,8.);self.crossing_velocity_scale(dpi);self.screen=Some(screen);self.dpi=dpi;let s=self.dpi*f64::from(size)/100.;let scale=s/2.;
  let px=f64::from(p.0);let py=f64::from(p.1);let(aimx,aimy)=self.aim_point((px,py),self.target_screen_for(screen),t);
  if initial{self.x=px+36.*s;self.y=py-10.*s;self.last=p;self.last_move=t;self.released=-10.;self.vx=0.;self.vy=0.;self.wake=-10.;self.wake_full=false;self.rest_anchor=None;self.pointer_samples=0;}
  let lx=px/self.dpi;let ly=py/self.dpi;if self.wake>=0.&&!self.wake_active(t){self.finish_wake(t,lx,ly);}let (rx,ry)=*self.rest_anchor.get_or_insert((lx,ly));let mut ignored_asleep_move=false;
  let dx=px-f64::from(self.last.0);let dy=py-f64::from(self.last.1);
  if dx!=0.||dy!=0.{self.record_pointer(lx,ly,t);let quiet_before=t-self.last_move;let disp=(lx-rx).hypot(ly-ry);let pointer_velocity=self.pointer_speed(lx,ly,t);let mut gestures=false;
   if self.wake_active(t){self.last_move=t;if self.wake_full&&(disp>RUN_WAKE_PX||(pointer_velocity>RUN_WAKE_SPEED&&disp>WAKE_PX+8.)){let progress=self.wake_progress(t);self.wake=t-(progress/WAKE_RISE)*FAST_WAKE;self.wake_full=false;self.continuity=true;}gestures=true;}
   else if !self.drag&&quiet_before>=SLEEP_AFTER&&disp<=WAKE_PX&&!self.crossing{ignored_asleep_move=true;}
   else{if !self.drag&&quiet_before>=SLEEP_AFTER{let fast=self.crossing||disp>RUN_WAKE_PX||pointer_velocity>RUN_WAKE_SPEED;self.wake=t;self.wake_full=!fast&&!(self.tight.enabled&&self.tight.wake);if fast{self.continuity=true;}self.last_move=t;}else{self.last_move=t;self.rest_anchor=Some((lx,ly));}gestures=true;}
   if gestures&&!self.crossing&&(!self.enhanced||!self.orbit_recovery.active()){if self.drag{self.shake.reset();self.gesture=None;}else{
    let ms=t*1000.;if let Some((gx,gy,gt))=self.gesture{if (lx-gx).hypot(ly-gy)>150.&&ms-gt>70.{self.shake.reset();}}
    self.gesture=Some((lx,ly,ms));if self.shake.add(lx,ly,ms){let kind=self.shake.read(ms);let spinning=active(self.action,t)&&self.action.is_some_and(|a|a.clip==Clip::SpinFall);let purring=active(self.action,t)&&self.action.is_some_and(|a|a.clip==Clip::Purr360);
     if kind!=Kind::None&&t>=self.gesture_ready&&!spinning&&!(kind==Kind::Soft&&purring){self.gesture_ready=t+1.2;match kind{Kind::Hard=>{let c=self.play(Clip::SpinFall,2.2,t);cues.stop_happy|=c.stop_happy},Kind::Soft=>{let c=self.play(Clip::Purr360,2.6,t);cues.stop_happy|=c.stop_happy;if voice{self.turn_sound=true;cues.start_happy=true}},Kind::None=>{}}self.shake.reset();self.gesture=None;}
    }
   }}}
  self.last=p;if self.crossing{self.last_move=t;}let quiet=t-self.last_move;let ax=aimx-self.x;let ay=aimy-self.y;let dist=ax.hypot(ay);let mut desired=self.angle;if dist>6.*s{desired=ax.atan2(ay/0.55)}if quiet>0.35&&!self.drag{desired=-PI/4.}self.angle=wrap(self.angle+wrap(desired-self.angle).clamp(-14.*dt,14.*dt));
  let ex=self.angle.sin();let ey=0.42*self.angle.cos();let el=ex.hypot(ey);let nx=ex/el;let ny=ey/el;
  let ball_drag=self.ball_drag();let ball_dist=if ball_drag{20.4*s+12.*self.dpi+1.5}else{0.};let bcx=px-ball_dist*nx;let bcy=py-ball_dist*ny;let gap=if ball_drag{0.}else{36.*s};let target_screen=self.target_screen_for(screen);
  let tx=bounded(if ball_drag{bcx-48.*s*ex}else{aimx-gap*ex},f64::from(target_screen.left)+32.*s,f64::from(target_screen.right)-32.*s);
  let interactive=self.drag||active(self.action,t);if self.turn_sound&&!(active(self.action,t)&&self.action.is_some_and(|a|a.clip==Clip::Purr360)){self.turn_sound=false;cues.stop_happy=true;}
  let ty0=if ball_drag{bcy-48.*s*ey}else{aimy-gap*ey};let ty=if interactive{bounded(ty0,f64::from(target_screen.top)+80.*s,f64::from(target_screen.bottom)-12.*s)}else{ty0.min(f64::from(target_screen.bottom)-12.*s)};
  let pointer_dpi=self.pointer_dpi(screen);let radius=12.*pointer_dpi+0.5;let min_top=f64::from(target_screen.top)+44.*pointer_dpi;
  let (ntx,nty)=if !interactive{if self.enhanced{self.target_position(coat,scale,target_screen,(px,py),(tx,ty),radius,min_top)}else{self.envelope.update(coat,scale);self.envelope.place((px,py),(tx,ty),radius,min_top).unwrap_or((tx,ty))}}else{(tx,ty)};
  let(ntx,nty)=self.pursuit_target(screen,(ntx,nty),size);
  let speed=(ntx-self.x).hypot(nty-self.y)/s;let mut clip=Clip::Idle;let mut progress=(t/4.).rem_euclid(1.);let mut hz=self.cap_hz;
  if self.drag{clip=Clip::Stretch;progress=(t/2.8).rem_euclid(1.);}
  else if let Some(a)=self.action.filter(|a|t-a.start<a.duration){clip=a.clip;progress=(t-a.start)/a.duration;}
  else if self.wake_active(t){clip=Clip::Wake;progress=self.wake_progress(t);hz=self.cap_hz;}
  else if quiet>=SLEEP_AFTER{clip=Clip::Sleep;let settled=quiet>=8.;progress=if settled{0.}else{(quiet-4.4)/3.6};hz=if settled{0.}else{10.};}
  else if quiet>=2.3{clip=Clip::LieDown;progress=(quiet-2.3)/2.1;hz=20.;}
  else if quiet>=1.1{clip=Clip::Sit;progress=(quiet-1.1)/4.;hz=12.;}
  else if speed>2.5{clip=if speed>20.{Clip::Run}else{Clip::Walk};self.phase=(self.phase+dt*if speed>20.{2.27}else{1.39}).rem_euclid(1.);progress=self.phase;}
  else if quiet>0.85{hz=15.;}
  let id=render::sprite_id(coat,clip,self.angle,progress);
  let recovering=self.enhanced&&self.orbit_recovery.active();let mut follow=1.-(-dt*if self.drag{28.}else if self.tight.enabled{32.}else{15.}).exp();if recovering{follow*=self.recovery_gain(t,(ntx,nty),f64::from(size)*self.dpi);}
  if initial{self.x=ntx;self.y=nty;}else if !ignored_asleep_move{let bounded_follow=self.continuity;self.advance_follow((ntx,nty),follow,dt,s,1400.*s,screen,t);if speed<2.5&&!recovering&&!bounded_follow{self.x=ntx;self.y=nty;}}else{self.follow_velocity=(0.,0.);}
  let (f,transient)=self.mix.present(clip,id,interactive,scale,t,dt,frame)?;
  let (show_x,show_y)=self.display_position(clip,&f,interactive,screen,(px,py),scale);
  let alpha=((u32::from(opacity.clamp(10,100))*255+50)/100)as u8;let cat=Draw{id,scale,frame:f,x:show_x,y:show_y,alpha,transient};
  let yarn=if ball_drag||t-self.released<0.9{if ball_drag{self.vx=ball_velocity(self.vx,dx,dt,1100.*s);self.vy=ball_velocity(self.vy,dy,dt,1100.*s);if self.angle.sin()>0.08{self.flipped=true}else if self.angle.sin()< -0.08{self.flipped=false;}self.ball_x=bcx;self.ball_y=bcy+15.75*s;}
   else{self.vx*=(-5.*dt).exp();self.vy*=(-5.*dt).exp();self.ball_x+=self.vx*dt;self.ball_y+=self.vy*dt;}
   self.spin=(self.spin+self.vx.hypot(self.vy)*dt/(TAU*17.*s)).rem_euclid(1.);let a=if self.drag{255}else{(255.*((0.9-t+self.released)*2.).clamp(0.,1.)) as u32};let a=((a*u32::from(alpha)+127)/255)as u8;let clip=if self.flipped{Clip::BallFlip}else{Clip::Ball};let id=render::sprite_id(0,clip,0.,self.spin);let f=frame.frame(id,scale)?;hz=self.cap_hz;Some(Draw{id,scale,frame:f,x:self.ball_x,y:self.ball_y,alpha:a,transient:false})
  }else{None};
  Ok(Step{cat,yarn,period:if hz==0.{0.}else{1./hz},clip,cues})
 }
}
#[cfg(all(test,windows))] mod tests{
 use super::*;
 fn screen()->Screen{Screen{key:1,left:0,top:0,right:1920,bottom:1080,dpi:1.}}
 fn run(m:&mut Motion,p:(i32,i32),t:f64)->Step{m.tick(p,t,1./60.,screen(),2,78,100,false,|id,scale|render::render(id,scale).map(Rc::new)).unwrap()}
 #[test]fn sleep_wake_drag_and_release(){let mut m=Motion::default();assert!(matches!(run(&mut m,(300,300),0.).clip,Clip::Idle|Clip::Walk|Clip::Run));assert_eq!(run(&mut m,(300,300),1.2).clip,Clip::Sit);assert_eq!(run(&mut m,(300,300),2.4).clip,Clip::LieDown);let q=run(&mut m,(300,300),8.1);assert_eq!(q.clip,Clip::Sleep);assert_eq!(q.period,0.);let r=run(&mut m,(301,300),8.2);assert_eq!(r.clip,Clip::Sleep);assert_eq!(r.period,0.);let r=run(&mut m,(307,300),8.25);assert_eq!(r.clip,Clip::Wake);assert!(r.period>0.);m.set_drag(true,8.3);let q=run(&mut m,(350,300),8.3);assert_eq!(q.clip,Clip::Stretch);assert!(q.yarn.is_some());m.set_drag(false,8.4);assert!(run(&mut m,(350,300),8.5).yarn.is_some());assert!(run(&mut m,(350,300),9.5).yarn.is_none());}
 #[test]fn negative_monitor_and_clearance(){let mut m=Motion::default();let screen=Screen{key:2,left:-1920,top:-1080,right:0,bottom:0,dpi:1.5};let p=(-1800,-1060);let d=m.tick(p,0.,1./60.,screen,4,78,100,false,|id,scale|render::render(id,scale).map(Rc::new)).unwrap().cat;
  let f=&d.frame;let mut min_y=f64::INFINITY;let mut radius=f64::INFINITY;for j in 0..f.height{for i in 0..f.width{if f.pixels[((j*f.width+i)*4+3)as usize]>=16{let x=d.x+f.x as f64+i as f64+0.5;let y=d.y+f.y as f64+j as f64+0.5;min_y=min_y.min(y);radius=radius.min((x-p.0 as f64).hypot(y-p.1 as f64));}}}assert!(min_y.is_finite());assert!(min_y>=screen.top as f64+44.*screen.dpi-1.,"top clearance {min_y}");assert!(radius>=12.*screen.dpi-1.,"pointer clearance {radius}");}
 #[test]fn actions_progress_and_timeouts(){let mut m=Motion::default();run(&mut m,(400,400),0.);m.play(Clip::PawLeft,0.42,0.1);let a=run(&mut m,(400,400),0.11);let b=run(&mut m,(400,400),0.3);assert_eq!(a.clip,Clip::PawLeft);assert_eq!(b.clip,Clip::PawLeft);assert_ne!(a.cat.id,b.cat.id);assert_ne!(run(&mut m,(400,400),0.7).clip,Clip::PawLeft);}
}

#[cfg(test)]mod v16_motion_tests{use super::*;fn sample(m:&mut Motion,p:(i32,i32),t:f64)->Step{m.tick(p,t,0.016,Screen{key:1,left:0,top:0,right:1920,bottom:1080,dpi:1.},2,78,100,false,|_,_|Ok(Rc::new(Frame::from_pixels(1,1,0,0,vec![0,0,0,0])?))).unwrap()}
 #[test]fn sleep_jitter_and_slow_wake(){let mut m=Motion::default();m.set_cap_hz(120);assert!((sample(&mut m,(400,400),0.).period-1./120.).abs()<1e-12);assert_eq!(sample(&mut m,(400,400),1.2).period,1./12.);assert_eq!(sample(&mut m,(400,400),8.2).period,0.);let a=sample(&mut m,(403,400),8.3);assert_eq!(a.clip,Clip::Sleep);assert_eq!(a.period,0.);let b=sample(&mut m,(407,400),8.5);assert_eq!(b.clip,Clip::Wake);assert!(m.wake_full);assert_eq!(b.period,1./120.);assert_eq!(sample(&mut m,(407,400),10.).clip,Clip::Wake);assert_ne!(sample(&mut m,(407,400),11.4).clip,Clip::Wake);}
 #[test]fn fast_wake_and_cap(){let mut m=Motion::default();m.set_cap_hz(30);sample(&mut m,(300,300),0.);sample(&mut m,(300,300),8.2);let a=sample(&mut m,(340,300),8.3);assert_eq!(a.clip,Clip::Wake);assert!(!m.wake_full);assert_eq!(a.period,1./30.);assert_eq!(sample(&mut m,(340,300),8.5).clip,Clip::Wake);assert_ne!(sample(&mut m,(340,300),8.57).clip,Clip::Wake);}
 #[test]fn slow_wake_can_cut_to_fast(){let mut m=Motion::default();sample(&mut m,(300,300),0.);sample(&mut m,(300,300),8.2);sample(&mut m,(307,300),8.3);assert!(m.wake_full);sample(&mut m,(340,300),8.35);assert!(!m.wake_full);assert!(m.wake_active(8.35));}
}

#[cfg(test)]
mod settled_frame_tests {
 use super::*;
 struct Count(usize);
 impl MotionFrames for Count{fn frame(&mut self,id:u32,_:f64)->Result<Rc<Frame>,String>{self.0+=1;Ok(Rc::new(Frame::from_pixels(1,1,0,0,vec![0,0,0,(id%256)as u8])?))}}
 #[test]
 fn legacy_sleep_jitter_uses_exact_only_then_wakes(){
  for coat in 2..12u8{
   let mut motion=Motion::default();let mut source=Count(0);let screen=Screen{key:1,left:0,top:0,right:1920,bottom:1080,dpi:1.};
   let p=(600,400);let first=motion.tick_with_frames(p,0.,1./60.,screen,coat,78,100,false,&mut source).unwrap();assert!(first.period>0.);
   // Allow orientation to settle before entering zero-rate sleep.
   for i in 1..=82{let _=motion.tick_with_frames(p,i as f64*0.1,0.1,screen,coat,78,100,false,&mut source).unwrap();}
   let asleep=motion.tick_with_frames(p,8.3,0.1,screen,coat,78,100,false,&mut source).unwrap();assert_eq!(asleep.period,0.);
   let saved=SettledFrame::from_draw(&asleep.cat).unwrap();let count=source.0;
   assert!(saved.lookup(asleep.cat.id,f64::from_bits(asleep.cat.scale.to_bits()+1)).is_none());
   for i in 0..16{let q=(p.0+if i%2==0{2}else{-2},p.1);let v=motion.tick_with_frames(q,8.4+i as f64*0.05,0.05,screen,coat,78,91,false,&mut ReuseSettled{supply:&mut source,settled:Some(&saved)}).unwrap();
    assert_eq!(v.period,0.,"coat {coat}");assert!(Rc::ptr_eq(&v.cat.frame,&asleep.cat.frame));assert_eq!(v.cat.alpha,232);
   }
   assert_eq!(source.0,count,"hidden sleep render was repeated for coat {coat}");
   let wake=motion.tick_with_frames((p.0+9,p.1),9.3,0.05,screen,coat,78,91,false,&mut ReuseSettled{supply:&mut source,settled:Some(&saved)}).unwrap();
   assert!(wake.period>0.);assert_eq!(wake.clip,Clip::Wake);assert!(source.0>count);
  }
 }
}

#[cfg(test)]mod enhanced_integration_tests{
 use super::*;
 fn sc()->Screen{Screen{key:1,left:0,top:0,right:1920,bottom:1080,dpi:1.}}
 fn sample(m:&mut Motion,coat:u8,p:(i32,i32),t:f64)->Step{
  m.tick(p,t,1./60.,sc(),coat,78,100,false,|_,_|Ok(Rc::new(Frame::from_pixels(1,1,0,0,vec![16,16,16,255])?))).unwrap()
 }
 #[test]
 fn actual_motion_fall_anchor_and_rejoin_use_original_clip_for_legacy_and_modern(){
  let _=crate::initialize_asset_runtime().unwrap();
  for coat in [0u8,2]{
   let mut m=Motion::default();m.set_enhanced(true);let first=sample(&mut m,coat,(600,400),0.);
   let anchor=(first.cat.x.round(),first.cat.y.round());let clip=if rest::supports(coat){Clip::NkSpinFall}else{Clip::SpinFall};
   // Seed the detector's confirmed outcome here, isolating the actual
   // motion/render route from the detector-specific geometric tests.
   if rest::supports(coat){m.reset_rest(0.1);m.screen=Some(sc());}
   m.orbit_recovery.begin(anchor,0.1,2.2);m.orbit_clip=Some(clip);m.x=anchor.0;m.y=anchor.1;
   for i in 0..=120{let t=0.1+i as f64/60.;let v=sample(&mut m,coat,(900+i,500),t);assert_eq!(v.clip,clip);assert_eq!((v.cat.x,v.cat.y),anchor);assert!(v.yarn.is_none());}
   let v=sample(&mut m,coat,(1050,500),2.31);assert_eq!((v.cat.x,v.cat.y),anchor,"first recovery tick must not snap");
   let v=sample(&mut m,coat,(1050,500),2.5);assert!((v.cat.x-anchor.0).abs()<250.,"gain skipped smooth rejoin");
   m.set_drag(true,2.6);assert!(!m.orbit_recovery.active());assert!(sample(&mut m,coat,(1060,510),2.61).yarn.is_some());
   m.set_drag(false,2.62);m.set_enhanced(false);assert!(!m.orbit_recovery.active());assert!(!m.orbit_tracking);
  }
 }
 #[test]
 fn real_tick_path_detects_circle_then_holds_last_presented_physical_anchor(){
  let _=crate::initialize_asset_runtime().unwrap();
  for coat in [0u8,2u8]{let mut m=Motion::default();m.set_enhanced(true);
   let mut previous=None;let mut detected=false;
   for i in 0..=185{let t=i as f64/60.;let theta=0.37+TAU*t/0.48;
    let p=((900.+42.12*theta.cos()).round()as i32,(500.+42.12*theta.sin()).round()as i32);
    let v=sample(&mut m,coat,p,t);
    if m.orbit_recovery.active(){let (x,y)=previous.expect("prior presented anchor");assert_eq!((v.cat.x,v.cat.y),(x,y));assert_eq!(v.clip,if rest::supports(coat){Clip::NkSpinFall}else{Clip::SpinFall});detected=true;break;}
    previous=Some((v.cat.x.round(),v.cat.y.round()));
   }assert!(detected,"no confirmed circle reached original spin/fall for coat {coat}");
  }
  let mut old=Motion::default();for i in 0..=185{let t=i as f64/60.;let th=0.37+TAU*t/0.48;sample(&mut old,2,((900.+42.12*th.cos()).round()as i32,(500.+42.12*th.sin()).round()as i32),t);assert!(!old.orbit_recovery.active());}
 }
 #[test]
 fn enhanced_cross_screen_resets_fall_and_detector(){
  let _=crate::initialize_asset_runtime().unwrap();let mut m=Motion::default();m.set_enhanced(true);
  let v=sample(&mut m,2,(500,400),0.);m.orbit_recovery.begin((v.cat.x,v.cat.y),0.1,2.2);m.orbit_clip=Some(Clip::SpinFall);
  let screen=Screen{key:2,left:-1920,top:0,right:0,bottom:1080,dpi:1.25};
  let _=m.tick((-300,500),0.2,1./60.,screen,2,78,100,false,|_,_|Ok(Rc::new(Frame::from_pixels(1,1,0,0,vec![0,0,0,255])?))).unwrap();
  assert!(!m.orbit_recovery.active());assert_eq!(m.screen_key(),Some(2));
 }
}

#[cfg(all(test,windows))]
mod v14_native_fun_motion_qa{
 use super::*;
 use crate::{fun_pose::Action as FunAction,fun_features::Planner,cache::FrameCache};
 use sha2::{Digest,Sha256};
 fn sc()->Screen{Screen{key:1,left:0,top:0,right:2500,bottom:1200,dpi:1.}}
 fn tick(m:&mut Motion,f:&mut FrameCache,p:(i32,i32),t:f64)->Step{m.tick_with_frames(p,t,1./60.,sc(),0,78,100,false,f).unwrap()}
 fn quiet(m:&mut Motion,f:&mut FrameCache,p:(i32,i32)){
  m.configure(0,TightFollow::default());for i in 0..60{tick(m,f,p,i as f64/60.);}
 }
 fn verify_real_clearance(q:&Step,p:(i32,i32)){
  let f=&q.cat.frame;let mut nearest=f64::INFINITY;let mut top=f64::INFINITY;
  for y in 0..f.height{for x in 0..f.width{if f.pixels[((y*f.width+x)*4+3)as usize]>=16{let sx=q.cat.x+f.x as f64+x as f64+0.5;let sy=q.cat.y+f.y as f64+y as f64+0.5;nearest=nearest.min((sx-p.0 as f64).hypot(sy-p.1 as f64));top=top.min(sy-0.5);}}}
  assert!(nearest.is_finite()&&nearest>=11.9,"actual fun hotspot clearance {nearest}");
  assert!(top>=43.,"actual fun top fence {top}");
 }
 #[test]
 fn natural_planner_far_pounce_enters_real_transient_and_catches_up(){
  crate::initialize_asset_runtime().unwrap();
  let mut m=Motion::default();let mut f=FrameCache::new();let mut planner=Planner::default();
  m.configure(0,TightFollow::default());let p0=(550,600);let p1=(1080,600);
  for i in 0..60{let t=i as f64/60.;tick(&mut m,&mut f,p0,t);
   let a=m.world_anchor().unwrap();assert!(planner.propose(t,p0,(a.0 as i32,a.1 as i32),1.,500.,false).is_none());}
  assert!(!m.request_fun_action_at(FunAction::Pounce,1.,p1),"default off");
  m.set_fun_actions(true);
  let anchor=m.world_anchor().unwrap();let plan=planner.propose(1.,p1,(anchor.0 as i32,anchor.1 as i32),1.,500.,false);
  assert_eq!(plan,Some(FunAction::Pounce),"natural far-pounce planner never fired");
  let action=plan.unwrap();assert!(m.request_fun_action_at(action,1.,p1),"natural motion gate rejected far-pounce");planner.consumed(action,1.);
  let mut seen=0;let mut hashes=std::collections::BTreeSet::new();let mut previous=anchor;let mut max_step=0f64;
  let mut export=WorldExport::new("pounce",(anchor.0-150.,anchor.1-230.),900,480,p1,None);
  for i in 0..=62{let t=1.+i as f64/60.;let q=tick(&mut m,&mut f,p1,t);
   if i%2==0{export.frame(&q,i,t-1.);}
   if m.fun.is_some(){assert!(q.cat.transient);assert!(q.yarn.is_none());seen+=1;hashes.insert(format!("{:x}",Sha256::digest(q.cat.frame.pixels.as_slice())));verify_real_clearance(&q,p1);}
   let step=(q.cat.x-previous.0).hypot(q.cat.y-previous.1);assert!(step<80.,"pounce visible jump {step}");max_step=max_step.max(step);previous=(q.cat.x,q.cat.y);
   if i<10{assert!((q.cat.x-anchor.0).abs()<20.,"crouch slid before launch");}
  }
  assert!(seen>=54&&hashes.len()>20,"pounce frames distinct={}/{}",hashes.len(),seen);assert!(m.world_anchor().unwrap().0>900.,"pounce did not advance physical anchor");assert!(m.fun.is_none());assert_eq!(m.last,p1);
  export.finish();
  println!("V14_NATURAL_POUNCE transient_frames={seen} distinct_native_BGRA={} max_visible_step_px={max_step:.3}",hashes.len());
 }
 #[test]
 fn optional_fun_actions_have_actual_transient_and_real_input_interrupts(){
  crate::initialize_asset_runtime().unwrap();let p=(700,500);let mut samples=0;
  for action in [FunAction::Groom,FunAction::TailChase]{
   let mut m=Motion::default();let mut f=FrameCache::new();
   quiet(&mut m,&mut f,p);m.set_fun_actions(true);assert!(m.request_fun_action_at(action,1.,p));
   let anchor=m.world_anchor().unwrap();let mut export=WorldExport::new(if action==FunAction::Groom{"groom-world"}else{"tail-motion-proof"},(anchor.0-220.,anchor.1-220.),440,440,p,None);
   let mut hashes=std::collections::BTreeSet::new();let frames=(action.duration()*60.).floor()as u32;
   for i in 0..frames {let q=tick(&mut m,&mut f,p,1.+i as f64/60.);assert!(q.cat.transient&&m.fun.is_some());verify_real_clearance(&q,p);hashes.insert(format!("{:x}",Sha256::digest(q.cat.frame.pixels.as_slice())));samples+=1;if i%3==0{export.frame(&q,i,i as f64/60.);}}
   export.finish();
   assert!(hashes.len()>10,"{} didn't produce native animation",action.key());
   tick(&mut m,&mut f,(p.0+15,p.1),1.+frames as f64/60.);assert!(m.fun.is_none());
  }
  let mut m=Motion::default();let mut f=FrameCache::new();quiet(&mut m,&mut f,p);m.set_fun_actions(true);assert!(m.request_fun_action_at(FunAction::Groom,1.,p));
  assert!(tick(&mut m,&mut f,p,1.1).cat.transient);m.set_drag(true,1.2);assert!(m.fun.is_none());assert!(tick(&mut m,&mut f,p,1.2).yarn.is_some());
  println!("V14_FUN_NATIVE samples={samples} actions=2 real_move_and_drag_cancel=PASS");
 }
 #[test]
 fn lure_uses_bounded_true_same_screen_target_and_keeps_real_pointer(){
  crate::initialize_asset_runtime().unwrap();let mut m=Motion::default();let mut f=FrameCache::new();let p=(900,650);
  quiet(&mut m,&mut f,p);
  m.set_lure_target(Some((940.,650.)));assert_eq!(m.aim_point((900.,650.),sc(),1.),(940.,650.));
  let q=tick(&mut m,&mut f,p,1.);verify_real_clearance(&q,p);assert_eq!(m.last,p);assert!(q.yarn.is_none());
  m.set_lure_target(Some((1000.,650.)));assert_eq!(m.aim_point((900.,650.),sc(),1.1),(900.,650.));
  m.set_lure_target(Some((930.,650.)));m.set_drag(true,1.1);assert_eq!(m.aim_point((900.,650.),sc(),1.1),(900.,650.));
  let q=tick(&mut m,&mut f,p,1.1);assert!(q.yarn.is_some());
  println!("V14_LURE real_hotspot_and_range=PASS");
 }
 // Fixed WORLD origin for every exported sample. Composite straight RGBA
 // only for PNG inspection; actual SHA covers the original native BGRA.
 struct WorldExport{dir:Option<std::path::PathBuf>,origin:(f64,f64),w:u32,h:u32,p:(i32,i32),wall:Option<f64>,rows:Vec<serde_json::Value>}
 impl WorldExport{
  fn new(action:&str,origin:(f64,f64),w:u32,h:u32,p:(i32,i32),wall:Option<f64>)->Self{
   let dir=std::env::var_os("CHASEPAW_FUN_WORLD_DIR").map(|v|std::path::PathBuf::from(v).join(action));
   if let Some(d)=&dir{std::fs::create_dir_all(d).unwrap();}
   Self{dir,origin:(origin.0.floor(),origin.1.floor()),w,h,p,wall,rows:vec![]}
  }
  fn frame(&mut self,q:&Step,i:u32,seconds:f64){
   let Some(dir)=&self.dir else{return;};let f=&q.cat.frame;let mut rgba=vec![0u8;self.w as usize*self.h as usize*4];
   let x0=q.cat.x.round() as i32+f.x-self.origin.0 as i32;let y0=q.cat.y.round() as i32+f.y-self.origin.1 as i32;
   for y in 0..f.height as i32{for x in 0..f.width as i32{
    let dx=x0+x;let dy=y0+y;if dx<0||dy<0||dx>=self.w as i32||dy>=self.h as i32{assert_eq!(f.pixels[((y*f.width as i32+x)*4+3)as usize],0,"fixed world export would clip a painted native pixel");continue}
    let src=((y*f.width as i32+x)*4)as usize;let dst=((dy*self.w as i32+dx)*4)as usize;let a=f.pixels[src+3];if a==0{continue;}
    for c in 0..3{rgba[dst+c]=((f.pixels[src+2-c]as u32*255+a as u32/2)/a as u32).min(255)as u8;}rgba[dst+3]=a;
   }}
   let name=format!("{i:04}.png");let file=std::fs::File::create(dir.join(&name)).unwrap();let mut enc=png::Encoder::new(file,self.w,self.h);enc.set_color(png::ColorType::Rgba);enc.set_depth(png::BitDepth::Eight);enc.write_header().unwrap().write_image_data(&rgba).unwrap();
   self.rows.push(serde_json::json!({"sample":i,"seconds":seconds,"anchor":[q.cat.x,q.cat.y],"native_crop":[f.x,f.y,f.width as i32,f.height as i32],"world_origin":[self.origin.0,self.origin.1],"true_pointer":[self.p.0,self.p.1],"fixed_wall_x":self.wall,"native_bgra_sha256":format!("{:x}",Sha256::digest(&f.pixels)),"png":name}));
  }
  fn finish(self){if let Some(dir)=self.dir{std::fs::write(dir.join("manifest.json"),serde_json::to_string_pretty(&self.rows).unwrap()).unwrap();}}
 }
 #[test]
 fn tail_chase_native_pose_and_actual_small_closed_loop(){
  crate::initialize_asset_runtime().unwrap();let mut m=Motion::default();let mut f=FrameCache::new();let p=(1000,570);
  m.set_enhanced(true);quiet(&mut m,&mut f,p);m.set_fun_actions(true);let origin=m.world_anchor().unwrap();
  assert!(m.request_fun_action_at(FunAction::TailChase,1.,p));
  let mut export=WorldExport::new("tail-chase",(origin.0-220.,origin.1-220.),440,440,p,None);
  let duration=FunAction::TailChase.duration();let mut visible=0f64;let mut logical=0f64;let n=(duration*60.).floor()as u32;
  for i in 0..n{let t=1.+i as f64/60.;let q=tick(&mut m,&mut f,p,t);
   assert!(m.fun.is_some()&&q.cat.transient,"tail canceled unexpectedly at {i}");verify_real_clearance(&q,p);
   if i%3==0{export.frame(&q,i,t-1.);}
   visible=visible.max((q.cat.x-origin.0).hypot(q.cat.y-origin.1));
   logical=logical.max((m.x-origin.0).hypot(m.y-origin.1));
   if (t-1.)/duration>0.64{assert!((m.x-origin.0).hypot(m.y-origin.1)<0.01,"small loop did not close");}
  }
  assert!(logical>=18.&&logical<35.&&visible>10.,"tail loop physical={logical} visible={visible}");
  export.finish();println!("V14_TAIL_WORLD loop_diameter_px={logical:.3} visible_max_px={visible:.3} native_frames={n}");
 }
 #[test]
 fn real_wall_side_anchor_fixed_during_native_full_contact(){
  crate::initialize_asset_runtime().unwrap();let mut tested=0;
  for side in [-1i8,1]{let mut m=Motion::default();m.set_enhanced(true);let mut f=FrameCache::new();
   let p=if side<0{(4,620)}else{(2495,620)};quiet(&mut m,&mut f,p);let origin=m.world_anchor().unwrap();m.set_fun_actions(true);
   assert!(!m.request_fun_action_at(FunAction::WallScratch,1.,p),"wall requires explicit verified side");
   assert!(m.request_wall_action_at(1.,p,side),"motion rejected correct wall side");
   let plane=if side<0{2.}else{2498.};
   let mut export=WorldExport::new(if side<0{"wall-left"}else{"wall-right"},(if side<0{-20.}else{2040.},origin.1-240.),480,480,p,Some(plane));
   let mut held:Option<(f64,f64)>=None;let mut contact_frames=0;
   let duration=FunAction::WallScratch.duration();for i in 0..(duration*60.).floor()as u32{
    let t=1.+i as f64/60.;let q=tick(&mut m,&mut f,p,t);let progress=(t-1.)/duration;
    let track=m.fun.expect("wall canceled: no safe actual contact or crop");assert!(q.cat.transient);verify_real_clearance(&q,p);
    let a=(q.cat.x.round(),q.cat.y.round());let crop=&q.cat.frame;
    assert!(a.0+crop.x as f64>=0.&&a.0+crop.x as f64+crop.width as f64<=2500.);
    assert!(a.1+crop.y as f64>=0.&&a.1+crop.y as f64+crop.height as f64<=1200.);
    if (0.30..=0.78).contains(&progress){
     let base=f.gait_pose(track.base_id,q.cat.scale).unwrap();
     let contacts=crate::fun_pose::wall_contact_x(&base,progress,side,q.cat.scale).unwrap();
     for x in contacts{assert!((a.0+x-plane).abs()<=1.5,"actual paw missed fixed wall: side={side} {}",a.0+x-plane);}
     if let Some(previous)=held{assert!((a.0-previous.0).hypot(a.1-previous.1)<=1.,"wall anchor shifted during contact");}else{held=Some(a);}
     contact_frames+=1;
    }
    if i%3==0{export.frame(&q,i,t-1.);}
   }
   assert!(contact_frames>=45);export.finish();tested+=1;
   println!("V14_WALL_WORLD side={side} fixed_contact_frames={contact_frames}");
  }
  assert_eq!(tested,2);
 }

 #[test]
 fn groom_reference_world_motion(){
  crate::initialize_asset_runtime().unwrap();
  let mut m=Motion::default();let mut f=FrameCache::new();let mut planner=Planner::default();
  let p=(900,550);m.configure(0,TightFollow::default());m.set_fun_actions(true);
  let mut start=None;
  for i in 0..180{let t=i as f64/60.;let q=tick(&mut m,&mut f,p,t);let a=(q.cat.x.round()as i32,q.cat.y.round()as i32);
   if let Some(action)=planner.propose(t,p,a,1.,100.,false){
    planner.consumed(action,t);assert_eq!(action,FunAction::Groom);
    assert!(m.request_fun_action_at(action,t,p),"seated reference grooming rejected at actual idle");start=Some(t);break;
   }
  }
  let start=start.expect("actual quiet planner did not propose grooming");let anchor=m.world_anchor().unwrap();
  let mut export=WorldExport::new("groom-reference-world",(anchor.0-220.,anchor.1-220.),440,440,p,None);
  let mut max_drift=0f64;let duration=FunAction::Groom.duration();let frames=(duration*60.).floor()as u32;
  let mut hashes=std::collections::BTreeSet::new();
  for i in 0..frames{let t=start+i as f64/60.;let q=tick(&mut m,&mut f,p,t);
    assert!(q.cat.transient&&m.fun.is_some(),"seated grooming canceled at {i}, t {t}");
    verify_real_clearance(&q,p);
    let drift=(q.cat.x-anchor.0).hypot(q.cat.y-anchor.1);max_drift=max_drift.max(drift);
    if i%2==0{export.frame(&q,i,t-start);}
    hashes.insert(format!("{:x}",Sha256::digest(q.cat.frame.pixels.as_slice())));
  }
  assert!(max_drift<=3.0,"seated root slid {max_drift} physical px");
  assert!(hashes.len()>60,"missing independent native facial/limb motion");
  export.finish();
  // The new longer duration is still the same production state machine;
  // completion must actually leave its transient action and return to follow.
  let q=tick(&mut m,&mut f,p,start+duration+1./60.);
  assert!(m.fun.is_none(),"groom retained after exact duration");
  verify_real_clearance(&q,p);
  // Real input interrupts the slowed action immediately, not after 5.9 s.
  let mut m2=Motion::default();let mut f2=FrameCache::new();
  quiet(&mut m2,&mut f2,p);m2.set_fun_actions(true);
  assert!(m2.request_fun_action_at(FunAction::Groom,1.,p));
  let _=tick(&mut m2,&mut f2,p,1.);
  let moved=(p.0+12,p.1);let q=tick(&mut m2,&mut f2,moved,1.+1./60.);
  assert!(m2.fun.is_none(),"user movement did not interrupt grooming");
  verify_real_clearance(&q,moved);
  println!("GROOM_REFERENCE actual planner start={start:.3}; duration={duration:.3}; native frames={frames}; max root drift={max_drift:.3}px; distinct native BGRA={}; returned and input-canceled",hashes.len());
 }

}

