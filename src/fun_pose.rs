//! Optional ChasePaw original procedural actions on the verified pose rig.
//! Asset bytes, canonical clips and their baked cache identities are unchanged.
//! The action channels are transient: never write them into sprite-ID caches.
use std::f64::consts::TAU;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Action { Pounce, Groom, TailChase, WallScratch }
impl Action {
 pub const ALL:[Self;4]=[Self::Pounce,Self::Groom,Self::TailChase,Self::WallScratch];
 pub fn key(self)->&'static str { match self{Self::Pounce=>"pounce",Self::Groom=>"groom",Self::TailChase=>"tail-chase",Self::WallScratch=>"wall-stretch"} }
 pub fn duration(self)->f64 {match self{Self::Pounce=>1.30,Self::Groom=>5.9,Self::TailChase=>4.0,Self::WallScratch=>1.85}}
}
/// At first only the actual classic black-cat rig is certified. No pretending a
/// dog, rabbit or a species-specific resting body can use the same joints.
pub fn supported(coat:u8)->bool{coat==0}
fn smooth(t:f64)->f64 {let t=t.clamp(0.,1.);t*t*(3.-2.*t)}
fn bell(t:f64,a:f64,b:f64,c:f64)->f64 {
 if t<=a||t>=c{0.}else if t<b{smooth((t-a)/(b-a))}else{smooth((c-t)/(c-b))}
}
/// Apply original continuous offsets to an official, stable Idle sample.
/// Coordinates are native f64 rig units; all endpoints are exactly the base.
/// Host is responsible for interruption, pointer clearance and safe placement.
pub fn pose(base:&[f64;70],coat:u8,action:Action,progress:f64)->Option<[f64;70]> {
 if !supported(coat)||!progress.is_finite()||!base.iter().all(|v|v.is_finite()){return None}
 if progress<=0.||progress>=1.{return Some(*base)}
 let t=progress;
 let mut q=*base;
 let s=(base[13]/29.5).clamp(0.75,1.25);
 match action{
  // Short pounce requires a real world trajectory; the former independent
  // squash/root-lift preview is deliberately no longer an available action.
  Action::Pounce=>return None,
  Action::Groom=>return Some(groom_pose(base,coat,t)),
  Action::TailChase=>return Some(tail_pose(base,coat,t)),
  Action::WallScratch=>return pose_on_wall(base,coat,t,if base[3].sin()<0.{-1}else{1}),

 }
 Some(q)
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
/// Explicit side of a *real* outer monitor wall is supplied by Motion. Host
/// moves/fixes its actual world anchor so this contact plane reaches the wall.
pub const WALL_PLANE_UNITS:f64=41.;
pub fn pose_on_wall(base:&[f64;70],coat:u8,t:f64,side:i8)->Option<[f64;70]>{
 if !supported(coat)||!matches!(side,-1|1)||!t.is_finite()||!base.iter().all(|v|v.is_finite()){return None}
 if t<=0.||t>=1.{return Some(*base)}
 let s=f64::from(side);let spec=crate::animals_gen::skin_at(coat as usize)?.spec;
 let reach=smooth(t/0.30)*smooth((0.98-t)/0.20);
 let turn=smooth(t/0.24)*smooth((1.-t)/0.19);
 let raised=smooth(t/0.28)*smooth((0.91-t)/0.17);
 let extension=smooth((t-0.28)/0.16)*smooth((0.76-t)/0.14);
 let mut q=*base;
 let delta=(s*std::f64::consts::FRAC_PI_2-base[3]+std::f64::consts::PI).rem_euclid(TAU)-std::f64::consts::PI;
 q[3]+=delta*turn;
 q[4]*=1.-turn;
 // Hind quarters remain grounded. Chest and head move upward relative to
 // pelvis; do not fake stretching by scaling the whole sprite/body.
 q[9]-=4.*raised+3.*extension;q[10]+=3.5*extension;
 q[13]+=11.*raised+14.*extension;q[14]+=1.0*extension;
 q[17]+=13.*raised+14.*extension;q[18]-=6.*raised+2.*extension;
 q[19]*=1.-raised;q[20]-=0.12*extension;
 q[42]-=0.25*raised;q[44]+=0.30*extension;q[49]*=1.-0.2*extension;
 let mut p=crate::pose::Pose::default();crate::pose::array_to_pose(&q,&mut p);
 let n=v3(-s,0.,0.);
 // Both paw support surfaces share one fixed vertical plane, from contact
 // through the hold. Independent y/z lock for each paw; hind legs unchanged.
 for (fr,first) in [(false,26),(true,30)]{
  let old=if fr{p.legFR}else{p.legFL};
  let near=if side>0{fr}else{!fr};let y=if near{48.}else{55.};
  let point=v3(base[0]+s*WALL_PLANE_UNITS,base[1]+y,base[2]-s*old.x*0.88);
  let to=solve_contact_leg(&mut p,&spec,fr,point,n,0.12);
  blend_leg(&mut q,first,old,to,reach);
 }
 Some(q)
}
/// Actual rendered forepaw extremes along the specified wall normal, in
/// physical x pixels relative to the production Draw anchor for black cat.
pub fn wall_contact_x(base:&[f64;70],t:f64,side:i8,scale:f64)->Option<[f64;2]>{
 if !scale.is_finite()||scale<=0.||scale>4.64{return None}
 let q=pose_on_wall(base,0,t,side)?;let spec=crate::animals_gen::skin_at(0)?.spec;
 let mut p=crate::pose::Pose::default();crate::pose::array_to_pose(&q,&mut p);
 let sk=re::solveSkeleton(&p,&spec,None);let n=v3(f64::from(side),0.,0.);
 Some([sk.legFL,sk.legFR].map(|leg|(leg.foot+foot_support(&sk,&leg,&spec,n)).x*2.*scale))
}
/// Six accelerations with a zero slope at each diagonal foot plant.
pub fn tail_turn(t:f64)->f64{
 let gait=(t-0.16)/(0.62-0.16);
 if gait<=0.{return 0.}if gait>=1.{return TAU}
 let u=gait*6.;TAU*(u.floor()+smooth(u.fract()))/6.
}
fn tail_pose(base:&[f64;70],coat:u8,t:f64)->[f64;70]{
 let mut q=*base;let spec=crate::animals_gen::skin_at(coat as usize).expect("certified standard cat").spec;
 let mirror=if base[3].sin()>0.{-1.}else{1.};let fr=mirror<0.;
 let engaged=smooth(t/0.16)*smooth((1.-t)/0.14);
 let curved=smooth((t-0.08)/0.16)*smooth((1.-t)/0.15);
 let press=bell(t,0.61,0.76,0.91);
 let held=smooth((t-0.64)/0.10)*smooth((0.90-t)/0.06);
 q[3]+=tail_turn(t);
 // As the last foot plants, turn slightly toward a quarter view, making the
 // real near-side curled tail and paw visible instead of merged silhouettes.
 let target_yaw=if fr{0.10}else{-0.10};
 let correction=((target_yaw-base[3]+std::f64::consts::PI).rem_euclid(TAU)-std::f64::consts::PI).clamp(-0.60,0.60);
 q[3]+=correction*smooth((t-0.46)/0.16)*smooth((1.-t)/0.12);
 // Lead eyes/head toward the tail before turning. Chest/hip counter bend,
 // and inner versus outer diagonal stride amplitudes differ.
 q[8]+=(-5.*mirror-base[8])*curved;q[9]+=(24.-base[9])*curved;q[10]+=(-12.-base[10])*curved;
 q[12]+=(6.*mirror-base[12])*curved;q[13]+=(26.-base[13])*curved;q[14]+=(10.-base[14])*curved;
 q[11]-=0.15*curved*mirror;q[15]+=0.18*curved*mirror;
 q[16]+=7.*curved*mirror;q[17]-=17.*press;q[18]-=5.*press;
 q[19]+=1.35*engaged*mirror;q[20]+=0.48*press;q[21]-=0.10*curved*mirror;
 q[50]+=0.42*engaged*mirror;
 // Actual 52-unit, 12-segment tail: curve around the right flank rather than
 // making it stand vertically behind the head. It first flicks and then
 // becomes still at the instant the front paw presses the real tip.
 let tail=[-0.50,1.671*mirror,-0.215,1.649*mirror,0.,0.,1.];
 for (i,target) in tail.into_iter().enumerate(){q[42+i]+=(target-base[42+i])*curved;}
 let flick=(t*TAU*5.).sin()*(1.-held)*engaged;
 q[43]+=0.24*flick*mirror;q[46]+=0.12*flick;q[47]+=TAU*t*(1.-held);
 // The final press uses the existing tail ground constraint: on the held
 // pose the real terminal sphere settles at floor height.
 let pressed=[-0.48854,1.92331*mirror,-0.20,1.09279*mirror];
 for (i,target) in pressed.into_iter().enumerate(){q[42+i]+=(target-q[42+i])*held;}
 // Walk the turn, with at least one diagonal pair planted at all times.
 let g=((t-0.16)/0.46).clamp(0.,1.);
 let steps=bell(t,0.16,0.37,0.62);
 let phi=g*TAU*3.;
 for (j,i) in [26,30,34,38].into_iter().enumerate(){
  let a=phi+if j==0||j==3{0.}else{std::f64::consts::PI};
  let outer=if fr{j==0||j==2}else{j==1||j==3};let sw=a.sin().max(0.);
  q[i+1]+=steps*sw*if outer{7.}else{4.};
  q[i+2]+=steps*a.cos()*if outer{6.}else{3.};
  q[i+3]+=steps*sw*0.2;
 }
 // End the turn before the test pounce: near front paw presses the tail's
 // actual terminal sphere, not an arbitrary painted tip.
 let mut p=crate::pose::Pose::default();crate::pose::array_to_pose(&q,&mut p);
 let first=re::solveSkeleton(&p,&spec,None);
 let tail_tip=first.tail[(spec.tailN.round()as usize).clamp(1,12)];
 let toward=inverse_vector(&first.F,tail_tip-first.head);
 let yaw=toward.x.atan2(toward.z).clamp(-1.95,1.95);
 let pitch=(-toward.y).atan2(toward.x.hypot(toward.z)).clamp(-0.35,0.78);
 q[19]+=(yaw-q[19])*held;q[20]+=(pitch-q[20])*held;
 crate::pose::array_to_pose(&q,&mut p);
 let old=if fr{p.legFR}else{p.legFL};let sk=re::solveSkeleton(&p,&spec,None);
 let tip=sk.tail[(spec.tailN.round()as usize).clamp(1,12)];
 let n=v3(0.,1.,0.);let point=tip+n*(sk.tr(spec.tailN)*sk.F.sq);
 let leg=solve_contact_leg(&mut p,&spec,fr,point,n,0.20);
 blend_leg(&mut q,if fr{30}else{26},old,leg,held);
 q
}
#[cfg(test)]
fn tail_contact(base:&[f64;70],q:&[f64;70],spec:&AnimalSpec)->serde_json::Value{
 let mut p=crate::pose::Pose::default();crate::pose::array_to_pose(q,&mut p);
 let sk=re::solveSkeleton(&p,spec,None);
 let tip=sk.tail[(spec.tailN.round()as usize).clamp(1,12)];
 let n=v3(0.,1.,0.);let point=tip+n*(sk.tr(spec.tailN)*sk.F.sq);
 let leg=if base[3].sin()>0.{sk.legFR}else{sk.legFL};
 let actual=leg.foot-foot_support(&sk,&leg,spec,n);
 serde_json::json!({"tail_tip":[tip.x,tip.y,tip.z],"paw_surface":[actual.x,actual.y,actual.z],"gap":len3(actual-point),"tangent_plane_clearance":dot(actual-point,n),"leg_reach_ratio":len3(leg.paw-leg.hip)/((spec.upper+spec.fore)*sk.F.kx.max(sk.F.sq)),"projected_tip_lateral":(re::project(tip).x-re::project(sk.chest).x).abs()})
}
#[cfg(test)]
fn wall_proof(base:&[f64;70],q:&[f64;70],spec:&AnimalSpec,side:i8)->serde_json::Value{
 let mut p=crate::pose::Pose::default();crate::pose::array_to_pose(q,&mut p);
 let mut p0=crate::pose::Pose::default();crate::pose::array_to_pose(base,&mut p0);
 let sk=re::solveSkeleton(&p,spec,None);let sk0=re::solveSkeleton(&p0,spec,None);
 let n=v3(f64::from(side),0.,0.);
 let contacts=[sk.legFL,sk.legFR].map(|v|v.foot+foot_support(&sk,&v,spec,n));
 let expected=base[0]+f64::from(side)*WALL_PLANE_UNITS;
 serde_json::json!({"wall_plane_x":expected,"front_contact_x":[contacts[0].x,contacts[1].x],"gaps":[(contacts[0].x-expected).abs(),(contacts[1].x-expected).abs()],"torso_ratio":len3(sk.chest-sk.pelvis)/len3(sk0.chest-sk0.pelvis),"hind_paw_heights":[sk.legBL.foot.y,sk.legBR.foot.y],"hind_baseline_heights":[sk0.legBL.foot.y,sk0.legBR.foot.y]})
}

#[cfg(test)]
fn eye_center(sk:&Skeleton,spec:&AnimalSpec,side:f64)->Vec3{
 let az=side*spec.eyeAz;let el=spec.eyeEl;let j=spec.skull;
 let d=v3(az.sin()*el.cos(),el.sin(),az.cos()*el.cos());
 let a=d/((d.x/j.x).powi(2)+(d.y/j.y).powi(2)+(d.z/j.z).powi(2)).sqrt();
 sk.hp(a.x,a.y,a.z)
}
#[cfg(test)]
fn actual_arm_over_eye(sk:&Skeleton,spec:&AnimalSpec,leg:&LegNode,side:f64)->bool{
 let eye=re::project(eye_center(sk,spec,side));let foot=re::project(leg.foot);
 let dx=eye.x-foot.x;let dy=eye.y-foot.y;let dist=dx.hypot(dy);
 let along=norm3(v3(dx,-re::CE*dy,re::SE*dy),v3(1.,0.,0.));
 let camera=v3(0.,re::SE,re::CE);
 let radius=dot(foot_support(sk,leg,spec,along),along);
 if dist<=radius&&foot.depth+dot(foot_support(sk,leg,spec,camera),camera)>eye.depth{return true}
 // Actual published front-leg quadratic centerline used by rig_engine::YA.
 let start=re::mix3(leg.hip,sk.chest,0.22);
 let bend=leg.knee*1.7-(leg.hip+leg.paw)*0.35;
 for i in 0..=12{let u=i as f64/12.;let p=re::project(re::qbez(start,bend,leg.paw,u));
  let rad=((1.-u).powi(2)*spec.frontR[0]+2.*u*(1.-u)*spec.frontR[1]+u*u*spec.pawR)*sk.F.kx.max(sk.F.sq);
  if (p.x-eye.x).hypot(p.y-eye.y)<=rad&&p.depth+rad>eye.depth{return true}
 }
 false
}
#[cfg(test)]
fn groom_contact(q:&[f64;70],spec:&AnimalSpec,t:f64)->serde_json::Value{
 let mut p=crate::pose::Pose::default();crate::pose::array_to_pose(q,&mut p);
 let sk=re::solveSkeleton(&p,spec,None);let side=groom_side(q[3]);let fr=side<0.;
 let beat=groom_beat(t,q[55]);let leg=if fr{sk.legFR}else{sk.legFL};
 let (point,n)=face_surface(&sk,spec,side*beat.u,beat.v);
 let contact=leg.foot-foot_support(&sk,&leg,spec,n);
 let delta=contact-point;let a=re::project(point);let b=re::project(contact);
 let reach=len3(leg.paw-leg.hip)/((spec.upper+spec.fore)*sk.F.kx.max(sk.F.sq));
 let support=[if fr{sk.legFL}else{sk.legFR},sk.legBL,sk.legBR].map(|v|{
  let bottom=v.foot-foot_support(&sk,&v,spec,v3(0.,1.,0.));[bottom.x,bottom.y,bottom.z]});
 serde_json::json!({"phase":beat.phase,"cycle":beat.cycle,"cycle_progress":beat.local,"active":beat.active,"mouth_open":q[55],
 "tongue_or_cheek":[point.x,point.y,point.z],"paw_surface":[contact.x,contact.y,contact.z],"paw_center":[leg.foot.x,leg.foot.y,leg.foot.z],
 "gap":len3(delta),"expected_detached_gap":beat.gap,"tangent_plane_clearance":dot(delta,n),"projected_gap":(a.x-b.x).hypot(a.y-b.y),
 "surface_visibility":n.y*re::SE+n.z*re::CE,"leg_reach_ratio":reach,
 "support_bottoms":support,"pelvis":[sk.pelvis.x,sk.pelvis.y,sk.pelvis.z],"near_eye_overlapped_by_actual_arm":actual_arm_over_eye(&sk,spec,&leg,side)})
}

#[cfg(test)] mod tests{
 use super::*;
 #[test] fn action_curves_neutral_bounded_and_opt_in(){
  crate::initialize_asset_runtime().unwrap();
  use crate::{clip_index::{self,Clip},rig_render::LiveRig};
  let id=clip_index::sprite_id(0,Clip::NkIdle,0.55,0.);
  let base=LiveRig::gait_pose(id).unwrap();
  assert!(pose(&base,0,Action::Pounce,0.5).is_none());
  for action in Action::ALL{
   if action==Action::Pounce{continue}
   assert_eq!(pose(&base,0,action,0.).unwrap().map(f64::to_bits),base.map(f64::to_bits));
   assert_eq!(pose(&base,0,action,1.).unwrap().map(f64::to_bits),base.map(f64::to_bits));
   assert!(pose(&base,1,action,0.5).is_none());
   assert!(pose(&base,0,action,f64::NAN).is_none());
   let mut rig=LiveRig::new();
   let neutral=rig.smoothed_command_buffer(id,&base,1.).unwrap();
   let mut changed=0;
   for i in 1..32{
    let q=pose(&base,0,action,i as f64/32.).unwrap();
    assert!(q.iter().all(|v|v.is_finite()));
    if rig.smoothed_command_buffer(id,&q,1.).unwrap().buf!=neutral.buf{changed+=1;}
   }
   assert!(changed>=20,"{} has too few original moving phases: {changed}",action.key());
  }
 }
 #[test] fn groom_actual_muzzle_contact_has_no_tangent_plane_penetration(){
  crate::initialize_asset_runtime().unwrap();
  for yaw in [-2.8,-0.85,0.,0.85,2.6]{
   let id=crate::clip_index::sprite_id(0,crate::clip_index::Clip::NkIdle,yaw,0.5);
   let base=crate::rig_render::LiveRig::gait_pose(id).unwrap();
   let caps=crate::m2::render::supported_capabilities();
   let mut lick=[0usize;2];let mut wipe=[0usize;2];let mut eye=[0usize;2];let mut support0:Option<[[f64;3];3]>=None;
   let mut pelvis0:Option<[f64;3]>=None;let mut max_ground=0.0f64;let mut max_drift=0.0f64;
   let mut max_reach=0.0f64;let mut mouth_front=[0usize;2];
   let visible_view=yaw.abs()<=1.15;
   for i in 0..120{
    let t=i as f64/119.;let a=pose(&base,0,Action::Groom,t).unwrap();
    let actual=crate::m2::eval::production_smoothed_from_index(id,&caps,&a).unwrap();
    let proof=groom_contact(&crate::pose::pose_to_array(&actual.raw_pose),&actual.spec,t);
    let n=|key:&str|proof[key].as_f64().unwrap();let phase=proof["phase"].as_str().unwrap();let cycle=proof["cycle"].as_u64().unwrap()as usize;
    if proof["active"].as_bool()==Some(true){
     max_reach=max_reach.max(n("leg_reach_ratio"));
     let support:[[f64;3];3]=serde_json::from_value(proof["support_bottoms"].clone()).unwrap();
     let pelvis:[f64;3]=serde_json::from_value(proof["pelvis"].clone()).unwrap();
     let old=*support0.get_or_insert(support);let pp=*pelvis0.get_or_insert(pelvis);
     for j in 0..3{
      max_ground=max_ground.max(support[j][1].abs());max_drift=max_drift.max((support[j][0]-old[j][0]).hypot(support[j][2]-old[j][2]));
     }
     assert!((pelvis[0]-pp[0]).hypot(pelvis[2]-pp[2])<0.25 && (pelvis[1]-pp[1]).abs()<0.25,"rump moved during supported wash yaw {yaw} sample {i}: {proof}");
    }
    if phase=="lick-contact"||phase=="face-wipe"{
     assert!(n("gap")<0.8&&n("tangent_plane_clearance")>=-0.1&&n("projected_gap")<0.8&&n("leg_reach_ratio")<1.35,"yaw {yaw} sample {i} {proof}");
     if phase=="lick-contact"{if n("surface_visibility")>0.10{mouth_front[cycle]+=1;}lick[cycle]+=1;}
     if phase=="face-wipe"{wipe[cycle]+=1;if proof["near_eye_overlapped_by_actual_arm"].as_bool()==Some(true){eye[cycle]+=1;}}
    }
   }
   println!("GROOM seated yaw {yaw}: lick={lick:?} wipe={wipe:?} real-eye-overlap={eye:?} facing-mouth={mouth_front:?} max ground-unit={max_ground:.3}, support drift={max_drift:.3}, reach={max_reach:.3}");
   assert!(lick.into_iter().all(|n|n>=8)&&wipe.into_iter().all(|n|n>=8));
   if visible_view{
    assert!(mouth_front.into_iter().all(|n|n>=5),"front/quarter view mouth not facing the camera");
    assert!(eye.into_iter().all(|n|n>=3),"forelimb never crosses eye in both strokes");
   } // Rear camera occlusion is natural; the same 3D contacts/supports above were tested.
   assert!(max_reach<1.22,"visible arm elongation beyond accepted supported pose: {max_reach}");
   assert!(max_ground<3.5&&max_drift<1.0,"three supports not fixed at ground: {max_ground} / {max_drift}");
  }
 }
 #[test] fn wall_reaches_real_plane_and_lengthens_body(){
  crate::initialize_asset_runtime().unwrap();let spec=crate::animals_gen::skin_at(0).unwrap().spec;
  for side in [-1,1]{let id=crate::clip_index::sprite_id(0,crate::clip_index::Clip::NkIdle,f64::from(side)*std::f64::consts::FRAC_PI_2,0.5);let base=crate::rig_render::LiveRig::gait_pose(id).unwrap();
   for i in 23..=29{let t=i as f64/47.;let q=pose_on_wall(&base,0,t,side).unwrap();let proof=wall_proof(&base,&q,&spec,side);for g in proof["gaps"].as_array().unwrap(){assert!(g.as_f64().unwrap()<0.8,"side {side} frame {i}: {proof}");}assert!(proof["torso_ratio"].as_f64().unwrap()>=1.25,"{proof}");for j in 0..2{assert!((proof["hind_paw_heights"][j].as_f64().unwrap()-proof["hind_baseline_heights"][j].as_f64().unwrap()).abs()<1.0,"hind feet must remain supported: {proof}");}}
  }
 }
 #[test] fn tail_terminal_contact_is_real_before_release(){
  crate::initialize_asset_runtime().unwrap();let spec=crate::animals_gen::skin_at(0).unwrap().spec;
  let id=crate::clip_index::sprite_id(0,crate::clip_index::Clip::NkIdle,0.85,0.5);let base=crate::rig_render::LiveRig::gait_pose(id).unwrap();
  for i in 35..=39{let t=i as f64/47.;let q=pose(&base,0,Action::TailChase,t).unwrap();let proof=tail_contact(&base,&q,&spec);assert!(proof["gap"].as_f64().unwrap()<0.8&&proof["tangent_plane_clearance"].as_f64().unwrap()>=-0.1&&proof["leg_reach_ratio"].as_f64().unwrap()<1.35&&proof["tail_tip"][1].as_f64().unwrap()<4.0&&proof["projected_tip_lateral"].as_f64().unwrap()>13.0,"frame {i}: {proof}");}
 }
 #[cfg(windows)]
 fn tongue_pixels(frame:&crate::render::Frame,proof:&serde_json::Value,scale:f64)->usize{
  let a=&proof["tongue_or_cheek"];let p=v3(a[0].as_f64().unwrap(),a[1].as_f64().unwrap(),a[2].as_f64().unwrap());
  let pos=re::project(p);let x=(pos.x*2.*scale).round()as i32-frame.x;let y=(pos.y*2.*scale).round()as i32-frame.y;
  let mut count=0;for yy in (y-12).max(0)..=(y+12).min(frame.height as i32-1){for xx in (x-12).max(0)..=(x+12).min(frame.width as i32-1){
   let i=((yy*frame.width as i32+xx)*4)as usize;let a=frame.pixels[i+3]as f64;if a<64.{continue}
   let b=f64::from(frame.pixels[i])*255./a;let g=f64::from(frame.pixels[i+1])*255./a;let r=f64::from(frame.pixels[i+2])*255./a;
   if g>=60.&&r>=100.&&r>1.45*g&&r<2.25*g&&b>0.87*g&&b<1.25*g{count+=1;}
  }}count
 }
 #[cfg(windows)]
 #[test]fn actual_pink_tongue_remains_visible_during_paw_contact(){
  crate::initialize_asset_runtime().unwrap();
  let id=crate::clip_index::sprite_id(0,crate::clip_index::Clip::NkIdle,0.85,0.5);
  let base=crate::rig_render::LiveRig::gait_pose(id).unwrap();
  let caps=crate::m2::render::supported_capabilities();
  let mut session=crate::rig_render::RenderSession::new().unwrap();let mut visible=[0;2];let mut counts=[vec![],vec![]];
  for i in 0..120{let t=i as f64/119.;let q=pose(&base,0,Action::Groom,t).unwrap();let sample=crate::m2::eval::production_smoothed_from_index(id,&caps,&q).unwrap();let proof=groom_contact(&crate::pose::pose_to_array(&sample.raw_pose),&sample.spec,t);
   if proof["phase"].as_str()!=Some("lick-contact"){continue}
   let cycle=proof["cycle"].as_u64().unwrap()as usize;let frame=session.render_smoothed_gait(id,&q,1.).unwrap();let n=tongue_pixels(&frame,&proof,1.);counts[cycle].push(n);if n>1{visible[cycle]+=1;}
  }
  println!("Actual native seated lick cycles: {counts:?}");assert!(visible.into_iter().all(|v|v>=5),"tongue occluded during one lick beat: {counts:?}");
 }
 #[cfg(windows)]
 #[test] fn export_native_action_frames(){
  let Some(dir)=std::env::var_os("CHASEPAW_ACTION_PREVIEW_DIR") else{return};
  let dir=std::path::PathBuf::from(dir);
  std::fs::create_dir_all(&dir).unwrap();
  crate::initialize_asset_runtime().unwrap();
  use crate::{clip_index::{self,Clip},rig_render::{LiveRig,RenderSession}};
  let id=clip_index::sprite_id(0,Clip::NkIdle,0.85,0.);
  let base=LiveRig::gait_pose(id).unwrap();
  let mut session=RenderSession::new().unwrap();
  let mut index=Vec::new();
  for action in Action::ALL{
   if std::env::var("CHASEPAW_ACTION_ONLY").ok().is_some_and(|v|v!=action.key()){continue;}
   if action==Action::Pounce{continue} // exported only by real trajectory QA
   let count=if action==Action::Groom{(action.duration()*30.).round() as u32+1}else{48};
   for frame in 0..count{
    let progress=frame as f64/f64::from(count-1);
    let channels=pose(&base,0,action,progress).unwrap();
    let actual=session.render_smoothed_gait(id,&channels,1.).unwrap();
    assert_eq!(actual.pixels.len(),actual.width as usize*actual.height as usize*4);
    // Exact native crop, placed at a fixed 600x600 origin. BGRA pre-multiplied
    // alpha converted to straight RGBA solely for transparent PNG output.
    let mut rgba=vec![0u8;600*600*4];
    for y in 0..actual.height as i32{for x in 0..actual.width as i32{
      let dx=300+actual.x+x;let dy=300+actual.y+y;
      if !(0..600).contains(&dx)||!(0..600).contains(&dy){continue}
      let src=((y*actual.width as i32+x)*4)as usize;
      let dst=((dy*600+dx)*4)as usize;
      let a=actual.pixels[src+3];if a==0{continue}
      for c in 0..3{rgba[dst+c]=((actual.pixels[src+2-c]as u32*255+a as u32/2)/a as u32).min(255)as u8;}rgba[dst+3]=a;
    }}
    let name=format!("{}-{:02}.png",action.key(),frame);
    let f=std::fs::File::create(dir.join(&name)).unwrap();
    let mut enc=png::Encoder::new(f,600,600);
    enc.set_color(png::ColorType::Rgba);enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(&rgba).unwrap();
    use sha2::{Digest,Sha256};
    let sha=format!("{:x}",Sha256::digest(&actual.pixels));
    let mut item=serde_json::json!({"action":action.key(),"frame":frame,"progress":progress,"duration_seconds":action.duration(),"id":id,"crop":[actual.x,actual.y,actual.width as i32,actual.height as i32],"bgra_sha256":sha,"png":name});
    let caps=crate::m2::render::supported_capabilities();let sample=crate::m2::eval::production_smoothed_from_index(id,&caps,&channels).unwrap();let q=crate::pose::pose_to_array(&sample.raw_pose);
    match action{Action::Groom=>{let proof=groom_contact(&q,&sample.spec,progress);item["tongue_visible_pixels"]=serde_json::json!(tongue_pixels(&actual,&proof,1.));item["groom_contact"]=proof;},Action::WallScratch=>item["wall_contact"]=wall_proof(&base,&q,&sample.spec,if base[3].sin()<0.{-1}else{1}),Action::TailChase=>item["tail_contact"]=tail_contact(&base,&q,&sample.spec),Action::Pounce=>{}};
    index.push(item);
   }
  }
  std::fs::write(dir.join("manifest.json"),serde_json::to_string_pretty(&index).unwrap()).unwrap();
 }
}
