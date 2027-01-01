//! Opt-in interaction state. No input hooks, system cursor changes, cache
//! writes, timers or allocations when disabled. Coordinates are desktop pixels.
use crate::{clip_index::Clip,fun_pose::Action};
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct FunFrame{pub id:u32,pub scale:f64,pub x:f64,pub y:f64,pub transient:bool}
#[derive(Clone,Copy,Debug,PartialEq)]pub struct FootSample{pub x:f64,pub y:f64,pub grounded:bool}
#[derive(Clone,Copy,Debug,PartialEq)]pub struct Print{pub x:f64,pub y:f64,pub born:f64}
pub const PRINT_LIMIT:usize=12;pub const PRINT_LIFE:f64=1.65;
/// Recover the actual rig's four solved paw positions from the official
/// canonical gait frame. Do not infer contacts from cursor or elapsed time.
/// Transient poses are not represented by the stable ID and are rejected.
pub fn gait_foot_samples(f:FunFrame)->Option<[FootSample;4]>{
 if f.transient||![f.scale,f.x,f.y].into_iter().all(f64::is_finite){return None}
 let(kind,coat,_,k)=crate::rig_render::LiveRig::draw_params(f.id,f.scale).ok()?;
 let clip=Clip::from_kind(kind as u32)?;
 if !matches!(clip,Clip::Walk|Clip::Run|Clip::NkSlowWalk|Clip::NkLastStep){return None}
 // A species with a nonstandard limb solver needs its own contact validation.
 if coat!=0{return None}
 let base=crate::rig_render::LiveRig::gait_pose(f.id).ok()?;
 let cap=crate::m2::render::supported_capabilities();
 let sample=crate::m2::eval::production_smoothed_from_index(f.id,&cap,&base).ok()?;
 let native=crate::animals_gen::skin_at(coat as usize)?;
 let hooks=crate::m2::render::native_hooks(native,&sample.active_capabilities).ok()?;
 let mut q=sample.raw_pose;hooks.pose(&mut q,&sample.spec);
 let sk=crate::rig_engine::solveSkeleton(&q,&sample.spec,Some(hooks));
 let legs=[q.legFL,q.legFR,q.legBL,q.legBR];
 let nodes=[sk.legFL,sk.legFR,sk.legBL,sk.legBR];
 Some(std::array::from_fn(|i|{
  let foot=nodes[i].foot;
  let radius=sample.spec.footR[0];
  // Paw center from the actual skeleton, vertically projected to the floor
  // at the bottom of that paw, not its unsolved input target.
  let g=crate::rig_engine::Vec3{x:foot.x,y:(foot.y-radius).max(q.root.y),z:foot.z};
  let p=crate::rig_engine::project(g);
  FootSample{x:f.x+k*p.x,y:f.y+k*p.y,grounded:legs[i].y.abs()<=0.3&&q.root.y.abs()<=0.3&&foot.y<=radius+3.5}
 }))
}
#[derive(Default)]
pub struct Footprints{last:Option<(u32,f64,f64,f64,[FootSample;4])>,prints:[Option<Print>;PRINT_LIMIT],next:usize}
impl Footprints{
 pub fn reset(&mut self){*self=Self::default();}
 pub fn expire(&mut self,t:f64){for p in &mut self.prints{if p.is_some_and(|p|!t.is_finite()||t-p.born>=PRINT_LIFE||t<p.born){*p=None;}}}
 pub fn active(&self)->impl Iterator<Item=Print>+'_ {self.prints.iter().flatten().copied()}
 pub fn sample(&mut self,f:Option<FunFrame>,t:f64){
  self.expire(t);let Some(f)=f else{self.last=None;return};
  if !t.is_finite(){self.reset();return}
  if let Some((id,x,y,s,previous))=self.last{if id==f.id&&s==f.scale&&!f.transient&&(x-f.x).hypot(y-f.y)<(100.*s).max(30.){let translated=previous.map(|mut v|{v.x+=f.x-x;v.y+=f.y-y;v});self.last=Some((id,f.x,f.y,s,translated));return;}}
  let Some(current)=gait_foot_samples(f) else{self.last=None;return};
  self.record(f,current,t);
 }
 fn record(&mut self,f:FunFrame,current:[FootSample;4],t:f64){
  if let Some((id,x,y,s,prev))=self.last {
   let continuous=(id>>12)&15==(f.id>>12)&15&&s.to_bits()==f.scale.to_bits()&&(x-f.x).hypot(y-f.y)<(100.*f.scale).max(30.);
   if continuous{for i in 0..4{let p=current[i];if p.grounded&&!prev[i].grounded&&p.x.is_finite()&&p.y.is_finite(){self.prints[self.next]=Some(Print{x:p.x,y:p.y,born:t});self.next=(self.next+1)%PRINT_LIMIT;}}}
  }
  self.last=Some((f.id,f.x,f.y,f.scale,current));
 }
}
/// Elastic visual lure offset from actual click hotspot. No pointer movement.
#[derive(Default)]pub struct Wand{tip:Option<(f64,f64)>,vel:(f64,f64)}
impl Wand{
 pub fn reset(&mut self){*self=Self::default();}
 pub fn tip(&self)->Option<(f64,f64)>{self.tip}
 pub fn tick(&mut self,p:(i32,i32),dt:f64,dpi:f64)->(f64,f64){
  let d=dpi.clamp(0.75,4.);let p=(f64::from(p.0),f64::from(p.1));let target=(p.0+29.*d,p.1+37.*d);
  let Some(mut q)=self.tip else{self.tip=Some(target);return target};
  if !dt.is_finite()||(q.0-target.0).hypot(q.1-target.1)>190.*d{self.vel=(0.,0.);self.tip=Some(target);return target}
  // Integrate with bounded 4 ms substeps across rate changes and short hitches.
  let dt=dt.clamp(0.,0.05);let steps=(dt/0.004).ceil().max(1.)as usize;let h=dt/steps as f64;
  for _ in 0..steps{self.vel.0+=(125.*(target.0-q.0)-16.*self.vel.0)*h;self.vel.1+=(125.*(target.1-q.1)-16.*self.vel.1)*h;q.0+=self.vel.0*h;q.1+=self.vel.1*h;}
  let dx=q.0-p.0;let dy=q.1-p.1;let r=dx.hypot(dy);let min=18.*d;let max=64.*d;
  q=if r<1e-5{target}else if r<min||r>max{let k=r.clamp(min,max)/r;(p.0+dx*k,p.1+dy*k)}else{q};
  self.tip=Some(q);q
 }
}
#[derive(Default)]pub struct Planner{last:Option<(i32,i32)>,stationary_since:f64,last_action:Option<f64>,groomed:bool,tailed:bool,walled:bool,pounced:bool,prefer_tail:bool}
impl Planner{
 pub fn reset(&mut self){*self=Self::default();}
 /// Propose an action only in a contiguous quiet pointer episode. Motion owns
 /// final eligibility/placement and rejects busy, resting, drag or cross-screen.
 pub fn propose(&mut self,t:f64,p:(i32,i32),pet:(i32,i32),dpi:f64,edge_distance:f64,blocked:bool)->Option<Action>{
  if blocked||!t.is_finite()||!dpi.is_finite()||dpi<=0.{self.reset();return None}
  let previous=self.last;
  let delta=previous.map_or(f64::INFINITY,|q|(f64::from(q.0)-f64::from(p.0)).hypot(f64::from(q.1)-f64::from(p.1)));
  let moved=delta>3.*dpi||t<self.stationary_since;
  let distant=(f64::from(p.0)-f64::from(pet.0)).hypot(f64::from(p.1)-f64::from(pet.1))>180.*dpi;
  let ready=self.last_action.is_none_or(|a|t-a>=3.);
  if moved{
   // One newly distant target from a genuinely settled pointer; decide on
   // this very first render, before fast ordinary motion closes the gap.
   let pounce=previous.is_some()&&t-self.stationary_since>=0.5&&delta>=80.*dpi&&distant&&ready;
   self.stationary_since=t;self.last=Some(p);self.groomed=false;self.tailed=false;self.walled=false;self.pounced=false;
   return pounce.then_some(Action::Pounce);
  }
  let quiet=t-self.stationary_since;
  if !ready{return None}
  if edge_distance>=0.&&edge_distance<22.*dpi&&quiet>=1.4&&!self.walled {Some(Action::WallScratch)}
  else if !distant&&quiet>=2.4&&!self.groomed&&!self.tailed {Some(if self.prefer_tail{Action::TailChase}else{Action::Groom})}
  else{None}
 }
 /// Consume a proposal even when the motion gate rejects it. This prevents
 /// continuous retries while a protected pose or existing action is active.
 pub fn consumed(&mut self,a:Action,t:f64){self.last_action=Some(t);match a{Action::Pounce=>self.pounced=true,Action::Groom=>{self.groomed=true;self.prefer_tail=true;},Action::TailChase=>{self.tailed=true;self.prefer_tail=false;},Action::WallScratch=>self.walled=true}}
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn foot_pool_is_contact_only_and_bounded(){
  let mut p=Footprints::default();let f=FunFrame{id:1<<16,scale:1.,x:20.,y:20.,transient:false};
  let a=FootSample{x:1.,y:2.,grounded:false};let b=FootSample{x:4.,y:5.,grounded:true};
  p.record(f,[a;4],0.);assert_eq!(p.active().count(),0);p.record(f,[b;4],0.1);assert_eq!(p.active().count(),4);
  p.record(f,[b;4],0.2);assert_eq!(p.active().count(),4);
  for i in 0..10{p.record(f,[a;4],0.3+i as f64*0.01);p.record(f,[b;4],0.31+i as f64*0.01);}
  assert_eq!(p.active().count(),PRINT_LIMIT);p.expire(3.);assert_eq!(p.active().count(),0);
  p.record(FunFrame{x:1000.,..f},[b;4],3.);assert_eq!(p.active().count(),0);
 }
 #[test]fn real_black_gait_has_solved_contacts_and_swings(){
  crate::initialize_asset_runtime().unwrap();
  let meta=Clip::Walk.meta_for(0).unwrap();
  let mut on=[false;4];let mut off=[false;4];
  for j in 0..meta.count{let f=FunFrame{id:(Clip::Walk as u32)<<16|j,scale:1.,x:45.,y:-20.,transient:false};
   let q=gait_foot_samples(f).unwrap();for i in 0..4{assert!(q[i].x.is_finite()&&q[i].y.is_finite());on[i]|=q[i].grounded;off[i]|=!q[i].grounded;}assert!(gait_foot_samples(FunFrame{transient:true,..f}).is_none());
  }
  assert!(on.into_iter().all(|v|v),"missing actual ground contact");assert!(off.into_iter().all(|v|v),"missing swing phase");
 }
 #[test]fn wand_stays_away_from_click_hotspot(){let mut w=Wand::default();for i in 0..300{let p=(i*2-100,(i as f64*0.1).sin() as i32*24);let q=w.tick(p,0.008,1.5);assert!((q.0-f64::from(p.0)).hypot(q.1-f64::from(p.1))>=26.99);}}
 #[test]fn planner_respects_cooldown_motion_and_block(){let mut p=Planner::default();assert!(p.propose(0.,(1,2),(5,6),1.,100.,false).is_none());assert_eq!(p.propose(3.1,(1,2),(5,6),1.,100.,false),Some(Action::Groom));p.consumed(Action::Groom,3.1);assert!(p.propose(4.,(1,2),(5,6),1.,100.,false).is_none());assert!(p.propose(10.,(1,2),(5,6),1.,100.,true).is_none());assert!(p.propose(11.,(1,2),(5,6),1.,100.,false).is_none());let mut p=Planner::default();p.propose(0.,(0,0),(8,9),1.,100.,false);assert_eq!(p.propose(2.5,(0,0),(8,9),1.,100.,false),Some(Action::Groom));p.consumed(Action::Groom,2.5);p.propose(6.,(8,0),(8,9),1.,100.,false);assert_eq!(p.propose(8.5,(8,0),(8,9),1.,100.,false),Some(Action::TailChase));let mut p=Planner::default();p.propose(0.,(100,100),(100,100),1.,100.,false);assert_eq!(p.propose(0.6,(700,100),(100,100),1.,100.,false),Some(Action::Pounce));p.consumed(Action::Pounce,0.6);assert!(p.propose(0.62,(710,100),(100,100),1.,100.,false).is_none());}
}
