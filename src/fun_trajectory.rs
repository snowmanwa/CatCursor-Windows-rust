//! Experimental world trajectories for original short-pounce and tail-chase.
//! Nothing here changes canonical CCPACK frames, ordinary motion or caches.
//! Motion and the pose/foot contact solver use the SAME normalized clock.
//! World ground units use the exact native rig draw scale k and elevation SE.
use std::f64::consts::{PI,TAU};
pub(crate) const POSE_TURN_READY:f64=0.16;
pub(crate) const POUNCE_CROUCH_END:f64=0.29;
pub(crate) const POUNCE_TAKEOFF_END:f64=0.39;
pub(crate) const POUNCE_FRONT_CONTACT:f64=0.58;
pub(crate) const POUNCE_STOP:f64=0.75;
pub(crate) const TAIL_TURN_END:f64=0.72;
type P=(f64,f64);

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum PathKind{Pounce,TailChase}
/// FL,FR,BL,BR. A reference phase identifies a raw, solved ground-plant
/// pose under this very trajectory, NOT necessarily when contact begins.
/// Free/Airborne legs are not constrained to the floor.
#[derive(Clone,Copy,Debug,PartialEq)]
pub(crate) enum FootPhase{
 Stance{plant_at:f64},
 Swing{from:f64,to:f64,u:f64},
 Airborne{from:f64,to:f64,u:f64},
 Free{from:f64,to:f64,u:f64},
}
impl FootPhase{
 pub(crate) fn grounded(self)->bool{matches!(self,Self::Stance{..})}
}
#[derive(Clone,Copy,Debug)]
pub(crate) struct PathPoint{
 pub progress:f64,
 pub anchor_px:P,
 pub draw_anchor_px:P,
 pub offset_px:P,
 pub velocity_px_s:P,
 pub yaw:f64,
 /// Actual ground x/z derivative, not a fake mouse displacement.
 pub ground_offset:P,
 pub ground_velocity:P,
 pub arc_length_ground:f64,
}
#[derive(Clone,Copy,Debug)]
pub(crate) struct PathSample{pub path:PathPoint,pub feet:[FootPhase;4]}
#[derive(Clone,Copy,Debug)]
pub(crate) struct FunTrajectory{
 pub kind:PathKind,
 pub origin_px:P,
 pub initial_yaw:f64,
 pub final_yaw:f64,
 pub body_length_ground:f64,
 /// Unforeshortened rig length in physical pixels. Projected length for
 /// a heading is available separately (vertical paths are foreshortened).
 pub body_length_px:f64,
 pub k:f64,
 pub elevation_sin:f64,
 pub duration:f64,
 pub turn_sign:i8,
 pub start_heading:f64,
 pub turn_radians:f64,
 pub arc_radius_ground:f64,
 pub pounce_distance_ground:f64,
 pub gait_cycles:f64,
 pub catch_foot:Option<usize>,
}
fn finite(p:P)->bool{p.0.is_finite()&&p.1.is_finite()}
fn clamp01(x:f64)->f64{if x.is_finite(){x.clamp(0.,1.)}else{0.}}
fn smooth(x:f64)->f64{let v=clamp01(x);v*v*(3.-2.*v)}
fn integral_smooth(x:f64)->f64{let v=clamp01(x);v*v*v*(1.-0.5*v)}
fn wrap(x:f64)->f64{(x+PI).rem_euclid(TAU)-PI}
fn snap_heading(yaw:f64,dirs:u32)->f64{let step=TAU/f64::from(dirs);(yaw/step).round()*step}
fn rounded(p:P)->P{(p.0.round(),p.1.round())}
/// Progress+derivative with respect to normalized time. A smooth accelerate,
/// coast, brake curve; acceleration vanishes on both joins. Speed only goes
/// to zero at the action's true launch/stop, not at arbitrary foot angles.
fn travel(u:f64,a:f64,b:f64,c:f64,d:f64)->(f64,f64){
 let u=clamp01(u);
 let accelerate=b-a;let coast=c-b;let brake=d-c;
 let area=0.5*accelerate+coast+0.5*brake;
 if u<=a{return (0.,0.)}if u>=d{return (1.,0.)}
 if u<b{let x=(u-a)/accelerate;(accelerate*integral_smooth(x)/area,smooth(x)/area)}
 else if u<=c{((0.5*accelerate+u-b)/area,1./area)}
 else{let x=(u-c)/brake;((0.5*accelerate+coast+brake*(x-integral_smooth(x)))/area,(1.-smooth(x))/area)}
}
fn turn_travel(u:f64)->(f64,f64){travel(u,POSE_TURN_READY,0.27,0.61,TAIL_TURN_END)}
fn pounce_travel(u:f64)->(f64,f64){travel(u,POUNCE_CROUCH_END,POUNCE_TAKEOFF_END,POUNCE_FRONT_CONTACT,POUNCE_STOP)}
/// Exact analytic integral of exp(i*n*x) on [0,theta], represented as
/// (real,imag). n=0 is handled separately; no sampled/truncated path table.
fn harmonic(n:i32,theta:f64)->P{if n==0{(theta,0.)}else{let q=f64::from(n);((q*theta).sin()/q,(1.-(q*theta).cos())/q)}}
/// Noncircular, signed ground-plane arc. Radius varies continuously with
/// angle, r=r0*(1+.22*cos(theta)-.10*sin(2*theta)). The derivative is exactly
/// tangent to the shared world yaw, even while the radius changes.
fn arc_xy(heading:f64,sign:i8,r:f64,theta:f64)->P{
 let n=i32::from(sign);let a=harmonic(n,theta);let b=harmonic(n+1,theta);let c=harmonic(n-1,theta);
 let d=harmonic(n+2,theta);let e=harmonic(n-2,theta);
 // cos term +.11(J+ + J-); -sin term +.05i(J+2 - J-2).
 let re=a.0+0.11*(b.0+c.0)-0.05*(d.1-e.1);
 let im=a.1+0.11*(b.1+c.1)+0.05*(d.0-e.0);
 let(s,h)=heading.sin_cos();
 let z=r*(h*re-s*im);let x=r*(s*re+h*im);
 (x,z)
}
fn radius(r:f64,theta:f64)->f64{r*(1.+0.22*theta.cos()-0.10*(2.*theta).sin())}
fn arc_length(r:f64,theta:f64)->f64{r*(theta+0.22*theta.sin()+0.05*((2.*theta).cos()-1.))}
fn swing(from:f64,to:f64,u:f64)->FootPhase{FootPhase::Swing{from,to,u:clamp01(u)}}
fn stance(plant_at:f64)->FootPhase{FootPhase::Stance{plant_at}}
fn free(from:f64,to:f64,u:f64)->FootPhase{FootPhase::Free{from,to,u:clamp01(u)}}
fn airborne(from:f64,to:f64,u:f64)->FootPhase{FootPhase::Airborne{from,to,u:clamp01(u)}}
fn preturn_foot(leg:usize,u:f64,turn_delta:f64)->FootPhase{
 // Diagonal pairs replant during the fixed-anchor turn. At least two
 // supports remain, and when no real yaw change is needed do not shuffle.
 if turn_delta.abs()<0.08{return stance(0.)}
 let (begin,end)=if leg==0||leg==3{(0.015,0.075)}else{(0.085,0.150)};
 if u<begin{stance(0.)}else if u<end{swing(0.,POSE_TURN_READY,(u-begin)/(end-begin))}else{stance(POSE_TURN_READY)}
}
impl FunTrajectory{
 fn valid_inputs(origin_px:P,pointer_px:P,initial_yaw:f64,body_length_ground:f64,k:f64,elevation_sin:f64,duration:f64,dirs:u32)->bool{
  finite(origin_px)&&finite(pointer_px)&&initial_yaw.is_finite()&&body_length_ground.is_finite()&&body_length_ground>0.&&k.is_finite()&&k>0.&&elevation_sin.is_finite()&&(0.01..=1.).contains(&elevation_sin)&&duration.is_finite()&&duration>0.&&dirs>1&&dirs<=128
 }
 pub(crate) fn pounce(origin_px:P,pointer_px:P,initial_yaw:f64,body_length_ground:f64,k:f64,elevation_sin:f64,duration:f64,dirs:u32,fraction:f64)->Option<Self>{
  if !Self::valid_inputs(origin_px,pointer_px,initial_yaw,body_length_ground,k,elevation_sin,duration,dirs)||!(0.4..=0.9).contains(&fraction){return None}
  let(dx,dz)=((pointer_px.0-origin_px.0)/k,(pointer_px.1-origin_px.1)/(k*elevation_sin));
  let distance=body_length_ground*fraction;
  if dx.hypot(dz)<=distance{return None}
  let snapped=snap_heading(dx.atan2(dz),dirs);
  let heading=initial_yaw+wrap(snapped-initial_yaw);
  Some(Self{kind:PathKind::Pounce,origin_px,initial_yaw,final_yaw:heading,body_length_ground,body_length_px:body_length_ground*k,k,elevation_sin,duration,turn_sign:0,start_heading:heading,turn_radians:0.,arc_radius_ground:0.,pounce_distance_ground:distance,gait_cycles:0.,catch_foot:None})
 }
 pub(crate) fn tail(origin_px:P,pointer_px:P,initial_yaw:f64,body_length_ground:f64,k:f64,elevation_sin:f64,duration:f64,dirs:u32,sign:i8,radius_fraction:f64)->Option<Self>{
  if !Self::valid_inputs(origin_px,pointer_px,initial_yaw,body_length_ground,k,elevation_sin,duration,dirs)||!matches!(sign,-1|1)||!(0.10..=0.22).contains(&radius_fraction){return None}
  // Orient toward the flank while standing on alternating supports.
  // Then move FORWARD along a curving arc, not sideways along a circle.
  let heading=initial_yaw+f64::from(sign)*PI/2.;
  let wished=heading+f64::from(sign)*0.88*TAU;
  // Plan the final normal sprite direction before moving. The end is a
  // new body heading; do not forcibly wrap to the initial orientation.
  let end=snap_heading(wished,dirs);let turn=f64::from(sign)*(end-heading);
  if !(0.80*TAU..=1.10*TAU).contains(&turn){return None}
  let r=radius_fraction*body_length_ground;
  let cycles=(arc_length(r,turn)/(0.28*body_length_ground)).clamp(2.4,4.2);
  Some(Self{kind:PathKind::TailChase,origin_px,initial_yaw,final_yaw:end,body_length_ground,body_length_px:body_length_ground*k,k,elevation_sin,duration,turn_sign:sign,start_heading:heading,turn_radians:turn,arc_radius_ground:r,pounce_distance_ground:0.,gait_cycles:cycles,catch_foot:Some(if sign>0{0}else{1})})
 }
 /// Plan a bounded short leap: never silently shrink below 0.4 body lengths
 /// or continue chasing until the distant mouse is caught. The caller's
 /// safety predicate checks actual display geometry and real hotspot.
 pub(crate) fn choose_pounce(origin_px:P,pointer_px:P,initial_yaw:f64,body_length_ground:f64,k:f64,se:f64,duration:f64,dirs:u32,mut safe:impl FnMut(PathPoint)->bool)->Option<Self>{
  for fraction in [0.76,0.68,0.6,0.5,0.4]{
   let Some(path)=Self::pounce(origin_px,pointer_px,initial_yaw,body_length_ground,k,se,duration,dirs,fraction)else{continue;};
   if path.plan_safe(&mut safe){return Some(path)}
  }
  None
 }
 /// Prefer a generous, safe small arc away from the real cursor. Try both
 /// sides; if no genuine path is possible, explicitly decline the action.
 pub(crate) fn choose_tail(origin_px:P,pointer_px:P,initial_yaw:f64,body_length_ground:f64,k:f64,se:f64,duration:f64,dirs:u32,mut safe:impl FnMut(PathPoint)->bool)->Option<Self>{
  let initial=(origin_px.0-pointer_px.0).hypot(origin_px.1-pointer_px.1);
  for frac in [0.18,0.16,0.14,0.12,0.10]{
   let mut best=None;let mut score=f64::NEG_INFINITY;
   for sign in [-1,1]{
    let Some(path)=Self::tail(origin_px,pointer_px,initial_yaw,body_length_ground,k,se,duration,dirs,sign,frac)else{continue;};
    if !path.plan_safe(&mut safe){continue}
    let mut far=0.;let mut minimum=f64::INFINITY;
    for i in 0..=32{let p=path.path_at(f64::from(i)/32.).anchor_px;
     let d=(p.0-pointer_px.0).hypot(p.1-pointer_px.1);far+=d;minimum=minimum.min(d);}
    if minimum+1.0<initial{continue}
    if far>score{score=far;best=Some(path);}
   }
   if best.is_some(){return best}
  }
  None
 }
 fn plan_safe(&self,safe:&mut impl FnMut(PathPoint)->bool)->bool{
  // Bounded preview of the exact planned anchor and heading. The native
  // host must ALSO check each actual rendered crop before displaying it.
  // This is not a replacement for the real render-contact gate.
  (0..=48).all(|i|safe(self.path_at(f64::from(i)/48.)))
 }
 pub(crate) fn projected_body_length(&self,yaw:f64)->f64{
  let(s,c)=yaw.sin_cos();self.body_length_px*s.hypot(self.elevation_sin*c)
 }
 pub(crate) fn path_at(&self,u:f64)->PathPoint{
  let u=clamp01(u);
  let yaw_pre=self.initial_yaw+(self.start_heading-self.initial_yaw)*smooth(u/POSE_TURN_READY);
  let (ground,vel,yaw,length)=match self.kind{
   PathKind::Pounce=>{
    let(g,dg)=pounce_travel(u);let len=self.pounce_distance_ground*g;let speed=self.pounce_distance_ground*dg/self.duration;
    let(sn,cs)=self.start_heading.sin_cos();((len*sn,len*cs),(speed*sn,speed*cs),if u<POSE_TURN_READY{yaw_pre}else{self.final_yaw},len)
   }
   PathKind::TailChase=>{
    let(g,dg)=turn_travel(u);let theta=self.turn_radians*g;
    let yaw=self.start_heading+f64::from(self.turn_sign)*theta;let(sn,cs)=yaw.sin_cos();
    let speed=radius(self.arc_radius_ground,theta)*self.turn_radians*dg/self.duration;
    (arc_xy(self.start_heading,self.turn_sign,self.arc_radius_ground,theta),(speed*sn,speed*cs),if u<POSE_TURN_READY{yaw_pre}else{yaw},arc_length(self.arc_radius_ground,theta))
   }
  };
  let offset_px=(ground.0*self.k,ground.1*self.k*self.elevation_sin);
  let anchor_px=(self.origin_px.0+offset_px.0,self.origin_px.1+offset_px.1);
  let velocity_px_s=(vel.0*self.k,vel.1*self.k*self.elevation_sin);
  PathPoint{progress:u,anchor_px,draw_anchor_px:rounded(anchor_px),offset_px,velocity_px_s,yaw,ground_offset:ground,ground_velocity:vel,arc_length_ground:length}
 }
 /// Ground translation corresponding to the actual integer-pixel native
 /// layer origin. Solvers can lock planted feet without subpixel drift:
 /// world_ground = raw_frame_ground + path.ground_shift(reference_phase).
 pub(crate) fn ground_shift(&self,u:f64)->P{
  let a=self.path_at(u).draw_anchor_px;let b=rounded(self.origin_px);
  ((a.0-b.0)/self.k,(a.1-b.1)/(self.k*self.elevation_sin))
 }
 /// Shared exact ground-release/contact instants used by the original
 /// articulated pounce solver and the same trajectory foot clock.
 pub(crate) fn pounce_lift_land(leg:usize)->(f64,f64){[(0.29,0.58),(0.32,0.61),(0.37,0.68),(0.39,0.72)][leg]}
 fn pounce_foot(&self,leg:usize,u:f64)->FootPhase{
  if u<POSE_TURN_READY{return preturn_foot(leg,u,self.start_heading-self.initial_yaw)}
  let (lift,land)=Self::pounce_lift_land(leg);
  if u<lift{stance(POSE_TURN_READY)}else if u<land{airborne(POSE_TURN_READY,1.,(u-lift)/(land-lift))}else{stance(1.)}
 }
 fn time_for_arc_fraction(&self,f:f64)->f64{
  let f=clamp01(f);if f==0.{return POSE_TURN_READY}if f==1.{return TAIL_TURN_END}
  let total=arc_length(self.arc_radius_ground,self.turn_radians);
  // Monotone analytic arc length + velocity clock. Bisection is only on
  // reference phases; render position itself is not Euler-integrated.
  let mut lo=POSE_TURN_READY;let mut hi=TAIL_TURN_END;
  for _ in 0..26{let m=(lo+hi)*0.5;let g=turn_travel(m).0;
   if arc_length(self.arc_radius_ground,self.turn_radians*g)<f*total{lo=m;}else{hi=m;}}
  (lo+hi)*0.5
 }
 fn tail_gait(&self,leg:usize,u:f64)->FootPhase{
  let total=arc_length(self.arc_radius_ground,self.turn_radians);
  let theta=self.turn_radians*turn_travel(u).0;
  let traveled=(arc_length(self.arc_radius_ground,theta)/total).clamp(0.,1.)*self.gait_cycles;
  let phase=[0.08,0.58,0.60,0.10][leg];
  let mut start=(traveled-phase).floor()+phase;
  // Avoid an impossibly tiny extra swing at the very end of the arc.
  if start>=0.&&self.gait_cycles-start<0.14{start-=1.;}
  if start<0.{return stance(POSE_TURN_READY)}
  let end=(start+0.30).min(self.gait_cycles);
  let prior=start-1.;
  let from=if prior>=0.{self.time_for_arc_fraction(((prior+0.30).min(self.gait_cycles))/self.gait_cycles)}else{POSE_TURN_READY};
  let to=self.time_for_arc_fraction(end/self.gait_cycles);
  if traveled<end{swing(from,to,(traveled-start)/(end-start))}else{stance(to)}
 }
 fn tail_foot(&self,leg:usize,u:f64)->FootPhase{
  if u<POSE_TURN_READY{return preturn_foot(leg,u,self.start_heading-self.initial_yaw)}
  if u<TAIL_TURN_END{return self.tail_gait(leg,u)}
  let from=match self.tail_gait(leg,TAIL_TURN_END){FootPhase::Stance{plant_at}=>plant_at,FootPhase::Swing{to,..}=>to,_=>TAIL_TURN_END};
  let catch=self.catch_foot.expect("tail path has inside forepaw");
  if leg==catch{return if u<0.95{free(from,1.,(u-TAIL_TURN_END)/(0.95-TAIL_TURN_END))}else{stance(1.)}}
  // With the inside forepaw free for the actual tail tip, the other three
  // use small staggered final plants. At least two legs remain grounded.
  let order=if catch==0{[3,2,1]}else{[2,3,0]};
  let rank=order.iter().position(|&i|i==leg).unwrap_or(2);let a=0.72+0.03*rank as f64;let b=a+0.03;
  if u<a{stance(from)}else if u<b{swing(from,1.,(u-a)/(b-a))}else{stance(1.)}
 }
 pub(crate) fn sample(&self,u:f64)->PathSample{
  let path=self.path_at(u);let u=path.progress;
  let feet=std::array::from_fn(|leg|match self.kind{PathKind::Pounce=>self.pounce_foot(leg,u),PathKind::TailChase=>self.tail_foot(leg,u)});
  PathSample{path,feet}
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 const SE:f64=0.37460659341591201476;
 fn pounce()->FunTrajectory{FunTrajectory::pounce((-372.25,410.4),(800.,500.),-0.72,70.,0.78,SE,1.18,16,0.76).unwrap()}
 fn tail(sign:i8)->FunTrajectory{FunTrajectory::tail((-250.6,350.3),(-130.,340.),1.1,70.,0.78,SE,3.1,16,sign,0.18).unwrap()}
 fn fixed(p:PathPoint)->bool{p.velocity_px_s==(0.,0.)}
 fn good_foot(p:FootPhase){match p{
  FootPhase::Stance{plant_at}=>assert!((0.0..=1.0).contains(&plant_at)),
  FootPhase::Swing{from,to,u}|FootPhase::Airborne{from,to,u}|FootPhase::Free{from,to,u}=>assert!((0.0..=1.0).contains(&from)&&(0.0..=1.0).contains(&to)&&(0.0..=1.0).contains(&u)&&from<=to),
 }}
 #[test]
 fn short_pounce_fixed_crouch_single_leap_brake_and_new_anchor(){
  let path=pounce();let a=path.path_at(0.);let b=path.path_at(1.);
  assert!(fixed(a)&&fixed(b));assert_ne!(a.draw_anchor_px,b.draw_anchor_px);
  assert_eq!(path.path_at(POUNCE_CROUCH_END).anchor_px,a.anchor_px);
  assert_eq!(path.path_at(POUNCE_CROUCH_END).velocity_px_s,(0.,0.));
  assert_eq!(path.path_at(POUNCE_STOP).anchor_px,b.anchor_px);assert_eq!(path.path_at(POUNCE_STOP).velocity_px_s,(0.,0.));
  let screen_hop=b.offset_px.0.hypot(b.offset_px.1);
  assert!((screen_hop/path.projected_body_length(path.final_yaw)-0.76).abs()<1e-12);
  let mut prior=0.;for i in 0..=1000{let u=i as f64/1000.;let q=path.path_at(u);assert!(q.arc_length_ground+1e-12>=prior);prior=q.arc_length_ground;assert!(q.arc_length_ground<=0.76*path.body_length_ground+1e-9);}
  println!("RESEARCH_POUNCE body_ground={} short_ground={} visible_px={} ratio={} initial_yaw={} final_yaw={}",path.body_length_ground,b.arc_length_ground,screen_hop,screen_hop/path.projected_body_length(path.final_yaw),a.yaw,b.yaw);
 }
 #[test]
 fn stance_push_and_sequential_front_then_hind_landing(){
  let p=pounce();let supported=|u|p.sample(u).feet.iter().filter(|v|v.grounded()).count();
  for i in 0..=160{assert!(supported(i as f64/1000.)>=2);}
  assert_eq!(supported(0.2),4);assert_eq!(supported(0.34),2);assert_eq!(supported(0.38),1);assert_eq!(supported(0.45),0);
  assert_eq!(supported(0.59),1);assert_eq!(supported(0.62),2);assert_eq!(supported(0.70),3);assert_eq!(supported(0.76),4);
  assert_eq!(p.sample(0.25).feet,[stance(POSE_TURN_READY);4]);assert_eq!(p.sample(0.76).feet,[stance(1.);4]);
  for i in 0..=1000{for f in p.sample(i as f64/1000.).feet{good_foot(f);}}
  println!("RESEARCH_POUNCE support preturn2+ crouch4 rear2 air0 front1/2 rear3/4 final4");
 }
 #[test]
 fn tail_is_not_forced_closed_and_world_heading_is_real_tangent(){
  for sign in [-1,1]{let p=tail(sign);let a=p.path_at(POSE_TURN_READY);let b=p.path_at(1.);
   assert!(fixed(a)&&fixed(b));assert_ne!(a.draw_anchor_px,b.draw_anchor_px);assert!(wrap(b.yaw-p.initial_yaw).abs()>0.1);
   assert_eq!(p.path_at(TAIL_TURN_END).anchor_px,b.anchor_px);assert!(fixed(p.path_at(TAIL_TURN_END)));
   let mut prior=0.;let mut min_speed=f64::INFINITY;for i in 20..=70{let u=i as f64/100.;let q=p.path_at(u);
    let(vx,vz)=q.ground_velocity;let angle=vx.atan2(vz);assert!(wrap(q.yaw-angle).abs()<1e-10);
    assert!(q.arc_length_ground>=prior);prior=q.arc_length_ground;min_speed=min_speed.min(vx.hypot(vz));
    // Independent central difference confirms analytic world tangent.
    let lo=p.path_at(u-1e-5).ground_offset;let hi=p.path_at(u+1e-5).ground_offset;
    let dx=(hi.0-lo.0)/(2e-5*p.duration);let dz=(hi.1-lo.1)/(2e-5*p.duration);
    assert!((dx-vx).hypot(dz-vz)<1e-5,"bad analytic tangent");
   }assert!(min_speed>0.);println!("RESEARCH_TAIL sign={sign} turn_deg={:.3} endpoint_delta_px={:?} final_yaw={:.3} min_turn_speed={:.3}",p.turn_radians.to_degrees(),b.offset_px,b.yaw,min_speed);
  }
 }
 #[test]
 fn tail_feet_maintain_support_and_free_only_inside_forepaw_for_catch(){
  for sign in [-1,1]{let p=tail(sign);let mut swing_count=[0;4];let catch=if sign>0{0}else{1};assert_eq!(p.catch_foot,Some(catch));
   let mut last=[false;4];
   for i in 0..=1000{let u=i as f64/1000.;let q=p.sample(u);
    let supported=q.feet.iter().filter(|v|v.grounded()).count();
    assert!(supported>=2,"tail support sign={sign} u={u} {:?}",q.feet);
    for j in 0..4{good_foot(q.feet[j]);let swing=matches!(q.feet[j],FootPhase::Swing{..});
     if swing&&!last[j]{swing_count[j]+=1;}last[j]=swing;
     if u>0.72&&u<0.95&&j==catch{assert!(matches!(q.feet[j],FootPhase::Free{..}));}
     if j!=catch{assert!(!matches!(q.feet[j],FootPhase::Free{..}));}
    }
   }
   assert!(swing_count.iter().all(|v|*v>=3));assert_eq!(p.sample(1.).feet,[stance(1.);4]);println!("RESEARCH_TAIL support>=2, swings per_leg={swing_count:?} catch={catch}");
  }
 }
 #[test]
 fn display_rounding_world_plant_conversion_and_safe_selection(){
  for p in [pounce(),tail(-1),tail(1)]{let start=rounded(p.origin_px);for i in 0..=500{
   let u=i as f64/500.;let a=p.path_at(u);let(gx,gz)=p.ground_shift(u);
   assert!((start.0+gx*p.k-a.draw_anchor_px.0).abs()<1e-9);assert!((start.1+gz*p.k*p.elevation_sin-a.draw_anchor_px.1).abs()<1e-9);
  }}
  let origin=(200.,300.);let pointer=(900.,310.);
  let p=FunTrajectory::choose_pounce(origin,pointer,0.3,70.,0.78,SE,1.15,16,|q|q.anchor_px.0<=225.).unwrap();
  assert!(p.pounce_distance_ground/p.body_length_ground>=0.4);
  assert!(FunTrajectory::choose_pounce(origin,pointer,0.3,70.,0.78,SE,1.15,16,|q|q.anchor_px.0<201.).is_none());
  let tail=FunTrajectory::choose_tail(origin,pointer,1.45,70.,0.78,SE,3.1,16,|q|q.anchor_px.0>=180.&&q.anchor_px.1>=275.&&q.anchor_px.1<=325.).unwrap();
  assert_ne!(tail.path_at(1.).draw_anchor_px,rounded(origin));
  assert!(FunTrajectory::choose_tail(origin,pointer,1.45,70.,0.78,SE,3.1,16,|q|q.anchor_px==origin).is_none());
  println!("RESEARCH_SAFE_SELECT negative physical anchors and actual round-to-ground conversion PASS");
 }
}
