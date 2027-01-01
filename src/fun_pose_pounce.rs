//! Research-only short pounce: true planted foot supports, sequential takeoff
//! and landing, and articulated motion over the shared physical trajectory.
//! The official rig, color, contour, asset data and ordinary draw path are untouched.
use super::{foot_support,inverse_vector,smooth,bell};
use crate::{motion::{FunTrajectory,PathKind,FootPhase},pose::{self,Pose,Leg},rig_engine::{self as re,AnimalSpec,Skeleton,LegNode,Vec3,v3,len3,mix3}};
const UP:Vec3=Vec3{x:0.,y:1.,z:0.};
const MAX_REACH:f64=1.015;
const MAX_FOOT_ERROR:f64=0.12;
fn node(sk:&Skeleton,i:usize)->LegNode{match i{0=>sk.legFL,1=>sk.legFR,2=>sk.legBL,_=>sk.legBR}}
fn get(p:&Pose,i:usize)->Leg{match i{0=>p.legFL,1=>p.legFR,2=>p.legBL,_=>p.legBR}}
fn put(p:&mut Pose,i:usize,v:Leg){match i{0=>p.legFL=v,1=>p.legFR=v,2=>p.legBL=v,_=>p.legBR=v}}
fn as_pose(q:&[f64;70])->Pose{let mut p=Pose::default();pose::array_to_pose(q,&mut p);p}
fn bottom(sk:&Skeleton,spec:&AnimalSpec,i:usize)->Vec3{let l=node(sk,i);l.foot-foot_support(sk,&l,spec,UP)}
fn shift(path:&FunTrajectory,u:f64)->Vec3{let (x,z)=path.ground_shift(u);v3(x,0.,z)}
fn neutral(base:&[f64;70],path:&FunTrajectory,u:f64)->[f64;70]{let mut q=*base;q[3]=path.path_at(u).yaw;q}
fn reference(base:&[f64;70],path:&FunTrajectory,spec:&AnimalSpec,i:usize,u:f64)->Vec3{
 // Use the exact ordinary pose's ground contact in the reference heading.
 // A later crouch cannot move the plant simply because its leg bends.
 let sk=re::solveSkeleton(&as_pose(&neutral(base,path,u)),spec,None);
 bottom(&sk,spec,i)+shift(path,u)
}
fn targets(base:&[f64;70],path:&FunTrajectory,spec:&AnimalSpec,u:f64)->[(Vec3,f64);4]{
 let sample=path.sample(u);let local_shift=shift(path,u);
 let (sn,cs)=path.final_yaw.sin_cos();let forward=v3(sn,0.,cs);
 let scale=(path.body_length_ground/70.).clamp(0.80,1.20);
 std::array::from_fn(|i|{
  let mut curl=base[29+i*4];let front=i<2;
  let target=match sample.feet[i]{
   FootPhase::Stance{plant_at}=>reference(base,path,spec,i,plant_at),
   FootPhase::Swing{from,to,u}=>{
    // Small alternating steps during the real pre-turn, with a true old and
    // new plant; the other diagonal pair remains locked to the ground.
    let a=reference(base,path,spec,i,from);let b=reference(base,path,spec,i,to);
    curl+=0.20*(std::f64::consts::PI*u).sin().powi(2);
    mix3(a,b,smooth(u))+UP*(4.5*scale*(std::f64::consts::PI*u).sin().powi(2))
   },
   FootPhase::Airborne{from,to,u:leg_u}=>{
    let a=reference(base,path,spec,i,from);let b=reference(base,path,spec,i,to);
    // A folded foreleg initially stays back; the rear toes push backwards.
    // Each advances to its own real future ground plant, rather than a
    // common floating translation. Vertical arc is independent of root.
    let h=smooth(leg_u);
    let tuck=bell(leg_u,0.,if front{0.25}else{0.20},if front{0.55}else{0.48});
    let lift=(std::f64::consts::PI*leg_u).sin().max(0.).powf(1.45);
    curl+=(if front{0.38}else{0.20})*tuck+0.12*lift;
    mix3(a,b,h)-forward*((if front{2.2}else{2.8})*scale*tuck)+UP*(if front{15.5}else{10.5})*scale*lift
   },
   FootPhase::Free{..}=>unreachable!("pounce has no free catch paw"),
  };
  (target-local_shift,curl.clamp(0.,1.))
 })
}
fn body(base:&[f64;70],path:&FunTrajectory,u:f64)->[f64;70]{
 let mut q=neutral(base,path,u);
 let s=(path.body_length_ground/70.).clamp(0.80,1.20);
 let charge=smooth((u-0.055)/0.105)*smooth((0.40-u)/0.11);
 let flight=bell(u,0.33,0.49,0.69);
 // The last rear toe remains planted to u=.39. Do not lift the hips
 // early: native proof exposed actual overreach on that support.
 let rear_flight=bell(u,0.393,0.515,0.69);
 let extension=bell(u,0.30,0.49,0.78);
 let fore_land=smooth((u-0.51)/0.075)*smooth((0.84-u)/0.17);
 let hind_land=bell(u,0.65,0.73,0.91);
 // The shoulders press low while the pelvis stays loaded above them,
 // then hips push through, with a controlled horizontal back-line stretch.
 // Root y/pitch/roll/squash are untouched: ground never moves with the cat.
 q[9]+=s*(-7.0*charge+8.0*rear_flight-4.0*hind_land);
 q[10]+=s*(-2.8*charge-4.0*extension+2.0*hind_land);
 q[13]+=s*(-14.0*charge+7.0*flight-13.0*fore_land);
 q[14]+=s*(2.7*charge+6.3*extension+5.2*fore_land);
 q[17]+=s*(-16.0*charge+7.7*flight-12.5*fore_land);
 q[18]+=s*(3.6*charge+7.8*extension+4.5*fore_land);
 q[20]+=0.14*charge-0.09*flight+0.12*fore_land;
 // A tail follows acceleration rather than being carried straight upward
 // with the body; hold it near horizontal during actual flight/reach.
 let balance=smooth((u-0.23)/0.15)*smooth((0.96-u)/0.26);
 q[42]+=(0.06-q[42])*balance-0.18*charge;
 q[44]+=(0.06-q[44])*balance+0.12*hind_land;
 q[43]*=1.-0.55*balance;
 q[46]*=1.-0.85*balance;
 q[49]*=1.-0.12*charge-0.15*fore_land;
 q
}
fn ratio(sk:&Skeleton,spec:&AnimalSpec,i:usize)->f64{
 let l=node(sk,i);let length=if i<2{spec.upper+spec.fore}else{spec.thigh+spec.shin};
 len3(l.paw-l.hip)/(length*sk.F.kx.max(sk.F.sq))
}
fn apply_floor_target(p:&mut Pose,spec:&AnimalSpec,i:usize,target:Vec3,curl:f64)->Result<(),String>{
 let mut l=get(p,i);l.curl=curl;put(p,i,l);
 for pass in 0..12{
  let sk=re::solveSkeleton(p,spec,None);
  let residual=target-bottom(&sk,spec,i);
  if len3(residual)<0.014{break}
  // Actual bottom of native oriented foot ellipsoid, not its leg channel
  // or screen centroid. Existing leg IK supplies the upper/fore/shin joints.
  let delta=inverse_vector(&sk.F,residual);
  let rate=if pass==0{1.0}else{0.88};
  l.x+=delta.x*rate;l.y+=delta.y*rate;l.z+=delta.z*rate;
  if !l.x.is_finite()||!l.y.is_finite()||!l.z.is_finite()||l.x.abs()>100.||l.y.abs()>100.||l.z.abs()>100.{return Err("pounce invalid foot target".into())}
  put(p,i,l);
 }
 Ok(())
}
fn build_pose(base:&[f64;70],coat:u8,path:&FunTrajectory,u:f64)->Result<[f64;70],String>{
 if coat!=0||path.kind!=PathKind::Pounce||!u.is_finite()||!base.iter().all(|v|v.is_finite()){return Err("pounce research unsupported rig/trajectory".into())}
 let u=u.clamp(0.,1.);if u==0.||u==1.{return Ok(neutral(base,path,u))}
 let spec=crate::animals_gen::skin_at(0).ok_or("pounce skin unavailable")?.spec;
 let q=body(base,path,u);let mut p=as_pose(&q);
 let goals=targets(base,path,&spec,u);
 for (i,(target,curl)) in goals.into_iter().enumerate(){apply_floor_target(&mut p,&spec,i,target,curl)?;}
 Ok(pose::pose_to_array(&p))
}
pub(super) fn pose_with_trajectory(base:&[f64;70],coat:u8,path:&FunTrajectory,u:f64)->Result<[f64;70],String>{
 let q=build_pose(base,coat,path,u)?;let u=u.clamp(0.,1.);if u==0.||u==1.{return Ok(q)}
 let spec=crate::animals_gen::skin_at(0).ok_or("pounce skin unavailable")?.spec;
 let sk=re::solveSkeleton(&as_pose(&q),&spec,None);let goals=targets(base,path,&spec,u);let sample=path.sample(u);
 for (i,(target,_)) in goals.into_iter().enumerate(){
  let actual=bottom(&sk,&spec,i);
  let e=len3(actual-target);let reach=ratio(&sk,&spec,i);
  if e>MAX_FOOT_ERROR||reach>MAX_REACH||actual.y<base[1]-0.28{
   return Err(format!("pounce anatomical plant unreachable: progress={u:.5} leg={i} {:?}; error={e:.4}, reach={reach:.4}, foot_y={:.4}, goal={target:?}, actual={actual:?}",sample.feet[i],actual.y));
  }
 }
 Ok(q)
}
// Only test builds may inspect failures. The production provider cannot
// use this ungated geometry and no failing frame is rendered by the QA.
#[cfg(test)]
pub(super) fn diagnostic_pose(base:&[f64;70],path:&FunTrajectory,u:f64)->Result<[f64;70],String>{build_pose(base,0,path,u)}
#[cfg(test)]
pub(super) fn proof(base:&[f64;70],actual:&[f64;70],spec:&AnimalSpec,path:&FunTrajectory,u:f64)->serde_json::Value{
 let sk=re::solveSkeleton(&as_pose(actual),spec,None);let s=path.sample(u);let g=targets(base,path,spec,u);let sh=shift(path,u);
 let v=|x:Vec3|[x.x,x.y,x.z];
 let feet=(0..4).map(|i|{
  let p=bottom(&sk,spec,i);let (target,_)=g[i];let l=node(&sk,i);
  serde_json::json!({"leg":i,"phase":format!("{:?}",s.feet[i]),"grounded":s.feet[i].grounded(),"world_contact":v(p+sh),"world_target":v(target+sh),"error":len3(p-target),"reach":ratio(&sk,spec,i),"hip":v(l.hip+sh),"knee":v(l.knee+sh),"paw":v(l.paw+sh)})
 }).collect::<Vec<_>>();
 serde_json::json!({"u":u,"ideal_anchor":s.path.anchor_px,"draw_anchor":s.path.draw_anchor_px,"velocity":s.path.velocity_px_s,"world_yaw":s.path.yaw,
 "feet":feet,"pelvis":v(sk.pelvis+sh),"chest":v(sk.chest+sh),"head":v(sk.head+sh),"torso_len":len3(sk.chest-sk.pelvis),
 "root_y":actual[1],"root_squash":actual[7],"native_rig_k":path.k,"native_body_ground_length":path.body_length_ground})
}
