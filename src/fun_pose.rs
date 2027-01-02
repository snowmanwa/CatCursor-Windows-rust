//! Optional ChasePaw original procedural actions on the verified pose rig.
//! Asset bytes, canonical clips and their baked cache identities are unchanged.
//! The action channels are transient: never write them into sprite-ID caches.
use std::f64::consts::TAU;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Action { Pounce, Groom, TailChase, WallScratch }
impl Action {
 pub const ALL:[Self;4]=[Self::Pounce,Self::Groom,Self::TailChase,Self::WallScratch];
 pub fn key(self)->&'static str { match self{Self::Pounce=>"pounce",Self::Groom=>"groom",Self::TailChase=>"tail-chase",Self::WallScratch=>"wall-stretch"} }
 pub fn duration(self)->f64 {match self{Self::Pounce=>1.30,Self::Groom=>5.9,Self::TailChase=>3.0,Self::WallScratch=>2.8}}
}
/// Only the verified black and orange standard-cat rigs are enabled. Do not assume a
/// dog, rabbit or a species-specific resting body can use the same joints.
pub fn supports_action(coat:u8,action:Action)->bool {
 match action { Action::Groom|Action::Pounce|Action::TailChase|Action::WallScratch=>(coat==0 || coat==1) }
}
pub fn supported(coat:u8)->bool{Action::ALL.into_iter().any(|a|supports_action(coat,a))}
fn smooth(t:f64)->f64 {let t=t.clamp(0.,1.);t*t*(3.-2.*t)}
fn bell(t:f64,a:f64,b:f64,c:f64)->f64 {
 if t<=a||t>=c{0.}else if t<b{smooth((t-a)/(b-a))}else{smooth((c-t)/(c-b))}
}
/// Apply original continuous offsets to an official, stable Idle sample.
/// Coordinates are native f64 rig units; all endpoints are exactly the base.
/// Host is responsible for interruption, pointer clearance and safe placement.
pub fn pose(base:&[f64;70],coat:u8,action:Action,progress:f64)->Option<[f64;70]> {
 if !supports_action(coat,action)||!progress.is_finite()||!base.iter().all(|v|v.is_finite()){return None}
 match action {
  Action::Pounce|Action::TailChase=>None,
  _ if progress<=0.||progress>=1.=>Some(*base),
  Action::Groom=>Some(groom_pose(base,coat,progress)),
  Action::WallScratch=>pose_on_wall(base,coat,progress,if base[3].sin()<0.{-1}else{1}),
 }
}

#[path="fun_pose_pounce.rs"]mod pounce;
#[path="fun_pose_tail.rs"]mod tail;
/// Both experimental moving actions use the same physical world trajectory.
pub(crate) fn pose_with_trajectory(base:&[f64;70],coat:u8,path:&crate::motion::FunTrajectory,u:f64)->Result<[f64;70],String>{
 match path.kind{
  crate::motion::PathKind::Pounce=>pounce::pose_with_trajectory(base,coat,path,u),
  crate::motion::PathKind::TailChase=>tail::pose_with_trajectory(base,coat,path,u)
 }
}
#[cfg(test)]
pub(crate) fn natural_tail_proof(base:&[f64;70],actual:&[f64;70],spec:&crate::rig_engine::AnimalSpec,path:&crate::motion::FunTrajectory,u:f64)->Result<serde_json::Value,String>{tail::proof(base,actual,spec,path,u)}
#[cfg(test)]
pub(crate) fn pounce_diagnostic_pose(base:&[f64;70],path:&crate::motion::FunTrajectory,u:f64)->Result<[f64;70],String>{pounce::diagnostic_pose(base,path,u)}
#[cfg(test)]
pub(crate) fn pounce_proof(base:&[f64;70],actual:&[f64;70],spec:&crate::rig_engine::AnimalSpec,path:&crate::motion::FunTrajectory,u:f64)->serde_json::Value{
 pounce::proof(base,actual,spec,path,u)
}

// Standard native black-cat face coordinates mirror the *unmodified* mouth
// decal's ellipsoid chart in rig_draw::makeSampler. The IK goal is 3D:
// tangent support of the actual paw ellipsoid against the tongue/cheek, not
// overlapping two silhouettes in screen space.
use crate::rig_engine::{self as re,AnimalSpec,Vec3,Skeleton,RootXf,LegNode,v3,dot,cross,norm3,len3};
fn inverse_vector(f:&RootXf,v:Vec3)->Vec3{
 v3(dot(v,f.dir(v3(1.,0.,0.)))/f.kx,dot(v,f.dir(v3(0.,1.,0.)))/f.sq,dot(v,f.dir(v3(0.,0.,1.)))/f.kx)
}
fn face_surface(sk:&Skeleton,spec:&AnimalSpec,u:f64,v:f64)->(Vec3,Vec3){
 let j=spec.skull;let e=-0.3f64;
 let c=1./((e.sin()/j.y).powi(2)+(e.cos()/j.z).powi(2)).sqrt();
 let h=v3(0.,c*e.sin(),c*e.cos());
 let n=norm3(v3(0.,h.y/(j.y*j.y),h.z/(j.z*j.z)),v3(0.,0.,1.));
 let tangent=cross(n,v3(1.,0.,0.));
 let q=h+v3(u,0.,0.)+tangent*v;
 let q=q/((q.x/j.x).powi(2)+(q.y/j.y).powi(2)+(q.z/j.z).powi(2)).sqrt();
 // Inverse transpose of the actual scaled head basis for the tangent plane.
 let normal=norm3(sk.hx*(q.x/(j.x*j.x*dot(sk.hx,sk.hx)))+sk.hy*(q.y/(j.y*j.y*dot(sk.hy,sk.hy)))+sk.hz*(q.z/(j.z*j.z*dot(sk.hz,sk.hz))),v3(0.,0.,1.));
 (sk.hp(q.x,q.y,q.z),normal)
}
/// Actual foot ellipsoid support vector M*n/sqrt(n' M n), using
/// exactly the same R0/R1/R2, limb direction and root transform as rig YA.
fn foot_support(sk:&Skeleton,leg:&LegNode,spec:&AnimalSpec,n:Vec3)->Vec3{
 let f=&sk.F;let e=[f.vec(v3(1.,0.,0.)),f.vec(v3(0.,1.,0.)),f.vec(v3(0.,0.,1.))];
 let along=f.vec(leg.dir);let across=f.vec(norm3(cross(v3(0.,1.,0.),leg.dir),v3(1.,0.,0.)));
 let r0=spec.footR[0].powi(2);
 let w=(e[0]*dot(e[0],n)+e[1]*dot(e[1],n)+e[2]*dot(e[2],n))*r0+
 along*(dot(along,n)*(spec.footR[1].powi(2)-r0))+across*(dot(across,n)*(spec.footR[2].powi(2)-r0));
 w/dot(w,n).max(1e-9).sqrt()
}
// Two complete lick-and-wipe beats from a fixed seated support. The owner
// observed the same foreleg repeatedly turning from wrist beneath the mouth
// across the near eye/ear, then leaving the face and returning to the mouth.
// Timing is normalized for a 5.9 second action, preserving every actual render tick.
#[derive(Clone,Copy)]
struct GroomBeat{cycle:usize,local:f64,active:bool,lick:f64,wipe:f64,hold:f64,u:f64,v:f64,gap:f64,phase:&'static str}
fn groom_beat(t:f64,mouth:f64)->GroomBeat{
 let active=(0.20..0.80).contains(&t);
 let x=((t-0.20)/0.30).clamp(0.,2.);
 let cycle=(x.floor()as usize).min(1);
 let a=if t>=0.80{1.}else{x.fract()};
 let lick=if active{smooth(a/0.07)*smooth((0.43-a)/0.08)}else{0.};
 let wipe=if active{bell(a,0.43,0.68,0.88)}else{0.};
 let hold=if active{smooth((a-0.43)/0.12)*smooth((1.-a)/0.13)}else{0.};
 let low=3.2-13.1*mouth.max(0.42);
 // The wrist stays under the muzzle briefly after the tongue finishes.
 // Keep the already approved sweep; only a slight extra outward finish.
 let keys:[(f64,f64,f64);6]=[(0.43,1.2,low),(0.55,6.5,5.0),(0.68,12.0,10.5),(0.79,19.5,9.5),(0.90,10.0,-1.0),(1.0,1.2,low)];
 let mut uv=(1.2,low);
 if a>=0.43{for pair in keys.windows(2){let (ta,ua,va)=pair[0];let(tb,ub,vb)=pair[1];if a<=tb{let k=smooth((a-ta)/(tb-ta));uv=(ua+(ub-ua)*k,va+(vb-va)*k);break}}}
 // On the return the paw goes away from the cheek before approaching the
 // mouth again; it does not rub backwards down the same skin path.
 let gap=if active{4.8*bell(a,0.77,0.90,1.)}else{0.};
 let phase=if !active{"sit-rise"}else if (0.08..=0.35).contains(&a){"lick-contact"}else if (0.50..=0.77).contains(&a){"face-wipe"}else if a>=0.79{"paw-away-return"}else{"approach"};
 GroomBeat{cycle,local:a,active,lick,wipe,hold,u:uv.0,v:uv.1,gap,phase}
}
fn groom_side(yaw:f64)->f64{if yaw.sin()>=0.{-1.}else{1.}}
fn groom_pose(base:&[f64;70],coat:u8,t:f64)->[f64;70]{
 let mut q=*base;let spec=crate::animals_gen::skin_at(coat as usize).expect("certified standard cat").spec;
 // Reuse only the established seated support geometry, not its old animation.
 // The pelvis and three planted support paws stay fixed through both beats.
 let sitting=crate::pose::pose_to_array(&crate::pose::sitBasePose());
 let seated=smooth(t/0.15)*smooth((1.-t)/0.10);
 let raise=smooth((t-0.13)/0.07)*smooth((0.93-t)/0.11);
 let side=groom_side(base[3]);let fr=side<0.;
 let wrapped=(base[3]+std::f64::consts::PI).rem_euclid(TAU)-std::f64::consts::PI;
 let target=-side*wrapped.abs().clamp(0.42,0.80);
 let delta=(target-wrapped+std::f64::consts::PI).rem_euclid(TAU)-std::f64::consts::PI;
 if wrapped.abs()<=1.15{q[3]+=delta*seated;}
 for i in (8..26).chain(42..49){q[i]+=(sitting[i]-q[i])*seated;}
 // Each support foot takes a short actual settling/recovery step if needed,
 // then bears weight rather than sliding while the face is being washed.
 for (first,start) in [(26,0.018),(30,0.035),(34,0.0),(38,0.065)]{
  let enter=smooth((t-start)/0.09);
  let exit=smooth((1.-t-start)/0.065);
  let m=enter*exit;
  for i in first..first+4{q[i]+=(sitting[i]-q[i])*m;}
  if (first==26&&fr)||(first==30&&!fr)||first>=34{
   q[first+1]+=3.2*bell(t,start,start+0.045,start+0.09)+2.8*bell(1.-t,start,start+0.03,start+0.065);
  }
 }
 // A very small weight transfer toward the supporting forelimb before the
 // lift, thereafter the seated rump and torso do not orbit the cursor.
 q[12]-=side*2.2*raise;q[15]-=side*0.06*raise;
 let timing=groom_beat(t,0.45);
 let pulse=0.5-0.5*(timing.local*TAU*5.0).cos();
 let mouth=(0.45+0.23*pulse)*timing.lick;
 // Lower and turn the neck to meet the raised wrist, then roll under the
 // outward sweep. The support shoulder is nearly still, head does the work.
 let head=raise;
 let down=12.0+2.0*timing.lick*pulse+4.0*timing.wipe+1.0*timing.hold;
 q[16]+=(side*(3.5+3.5*timing.wipe+0.5*timing.hold)-q[16])*head;
 q[17]-=down*head;q[18]+=2.0*head+1.4*timing.lick*head;
 q[19]+=(side*(0.27+0.15*timing.wipe)-q[19])*head;
 q[20]+=(0.32+0.10*timing.lick*pulse+0.14*timing.wipe-q[20])*head;
 q[21]+=(-side*(0.10+0.15*timing.wipe+0.04*timing.hold)-q[21])*head;
 q[49]+=(0.60-0.25*timing.lick-0.45*timing.wipe-q[49])*head;
 q[55]=base[55]*(1.-head)+mouth*head;
 // Tail wraps with seated weight, slight independent tip response only.
 q[43]+=0.025*(t*TAU*1.6).sin()*seated;q[46]*=1.-0.9*seated;
 let mut p=crate::pose::Pose::default();crate::pose::array_to_pose(&q,&mut p);
 let old=if fr{p.legFR}else{p.legFL};
 let beat=groom_beat(t,q[55]);
 let sk=re::solveSkeleton(&p,&spec,None);let (surface,n)=face_surface(&sk,&spec,side*beat.u,beat.v);
 // Real foot ellipsoid support touches the tongue or cheek tangent; actual
 // depth-correct knee/foreleg follows the moving contact target.
 let leg=solve_contact_leg(&mut p,&spec,fr,surface+n*beat.gap,n,0.42+0.26*beat.wipe);
 blend_leg(&mut q,if fr{30}else{26},old,leg,raise);
 q
}

// Reusable inverse-IK goal for an articulated forepaw to touch a real convex
// surface. The tangent offset is positive: surfaces meet with a small gap,
// never by sinking the paw through the target.
fn solve_contact_leg(p:&mut crate::pose::Pose,spec:&AnimalSpec,fr:bool,point:Vec3,n:Vec3,curl:f64)->crate::pose::Leg{
 let mut leg=if fr{p.legFR}else{p.legFL};leg.curl=curl.clamp(0.,1.);
 if fr{p.legFR=leg}else{p.legFL=leg}
 for iteration in 0..9{
  let sk=re::solveSkeleton(p,spec,None);let node=if fr{sk.legFR}else{sk.legFL};
  let center=point+foot_support(&sk,&node,spec,n)+n*0.20;
  if iteration==0{let goal=inverse_vector(&sk.F,center-sk.F.pt(v3(0.,0.,0.)));leg.x=goal.x;leg.y=goal.y-4.6;leg.z=goal.z;}
  else{let residual=center-node.foot;if len3(residual)<0.018{break}
   let d=inverse_vector(&sk.F,residual);
   leg.x+=d.x*0.84;leg.y+=d.y*0.84;leg.z+=d.z*0.84;
  }
  leg.x=leg.x.clamp(-38.,38.);leg.y=leg.y.clamp(-2.,68.);leg.z=leg.z.clamp(-34.,68.);
  if fr{p.legFR=leg}else{p.legFL=leg}
 }
 leg
}
fn blend_leg(q:&mut[f64;70],first:usize,base:crate::pose::Leg,to:crate::pose::Leg,mix:f64){
 for (i,(a,b)) in [(base.x,to.x),(base.y,to.y),(base.z,to.z),(base.curl,to.curl)].into_iter().enumerate(){q[first+i]=a+(b-a)*mix;}
}
// Separate original wall research; all other action channels are unchanged.
#[path="wall_pose.rs"] pub(crate) mod wall_pose;
pub use wall_pose::{pose_on_wall,wall_contact_x,WALL_PLANE_UNITS};
