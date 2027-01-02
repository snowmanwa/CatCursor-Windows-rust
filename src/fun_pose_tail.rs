//! Research-only articulated tail chase over the real physical trajectory.
//! Planted paw surfaces remain fixed in world coordinates; the inside forepaw
//! is released only by FootPhase::Free, then presses the real tail tip.
//! The official rig, packed assets, ordinary pose and cache IDs are untouched.
use super::{foot_support,inverse_vector,smooth};
use crate::{motion::{FunTrajectory,PathKind,FootPhase},pose::{self,Pose,Leg},
 rig_engine::{self as re,AnimalSpec,Skeleton,LegNode,Vec3,v3,len3,mix3}};
use std::f64::consts::{PI,TAU};
const UP:Vec3=Vec3{x:0.,y:1.,z:0.};
const MAX_REACH:f64=1.015;
const MAX_FOOT_ERROR:f64=0.12;
const CATCH_BEGIN:f64=0.40;
const CATCH_END:f64=0.80;
const CAPTURE_REFERENCE:f64=0.865;
const TURN_BEGIN:f64=0.16;
const TURN_END:f64=0.72;
const PHASE:[f64;4]=[0.08,0.58,0.60,0.10];
#[derive(Clone,Copy)]
struct RefFoot{phase:FootPhase,a:Vec3,b:Vec3}
#[derive(Clone,Copy)]
struct Goal{phase:FootPhase,target:Vec3,curl:f64,correction:f64}
fn node(sk:&Skeleton,i:usize)->LegNode{match i{0=>sk.legFL,1=>sk.legFR,2=>sk.legBL,_=>sk.legBR}}
fn get(p:&Pose,i:usize)->Leg{match i{0=>p.legFL,1=>p.legFR,2=>p.legBL,_=>p.legBR}}
fn put(p:&mut Pose,i:usize,v:Leg){match i{0=>p.legFL=v,1=>p.legFR=v,2=>p.legBL=v,_=>p.legBR=v}}
fn as_pose(q:&[f64;70])->Pose{let mut p=Pose::default();pose::array_to_pose(q,&mut p);p}
fn bottom(sk:&Skeleton,spec:&AnimalSpec,i:usize)->Vec3{let l=node(sk,i);l.foot-foot_support(sk,&l,spec,UP)}
fn shift(path:&FunTrajectory,u:f64)->Vec3{let (x,z)=path.ground_shift(u);v3(x,0.,z)}
fn neutral(base:&[f64;70],path:&FunTrajectory,u:f64)->[f64;70]{let mut q=*base;q[3]=path.path_at(u).yaw;q}
fn ratio(sk:&Skeleton,spec:&AnimalSpec,i:usize)->f64{
 let l=node(sk,i);let length=if i<2{spec.upper+spec.fore}else{spec.thigh+spec.shin};
 len3(l.paw-l.hip)/(length*sk.F.kx.max(sk.F.sq))
}
fn contact(sk:&Skeleton,spec:&AnimalSpec)->Vec3{
 sk.tail[(spec.tailN.round()as usize).clamp(1,12)]+UP*(sk.tr(spec.tailN)*sk.F.sq)
}
fn body(base:&[f64;70],spec:&AnimalSpec,path:&FunTrajectory,u:f64)->[f64;70]{
 let mut q=neutral(base,path,u);let s=f64::from(path.turn_sign);
 let engaged=smooth(u/0.055)*smooth((1.-u)/0.09);
 let curve=smooth(u/0.16)*smooth((1.-u)/0.09);
 let preturn=smooth(u/0.055)*smooth((0.195-u)/0.085);
 let held=smooth((u-0.70)/0.10)*smooth((0.99-u)/0.08);
 let look=smooth(u/0.045)*smooth((1.-u)/0.09);
 // Eyes and neck lead the physical turn. Chest and pelvis flex toward
 // opposite sides, crouching only for the actual preturn and tail press.
 // During the chase the shoulders and hips stay high enough to read the legs.
 q[8]-=5.*s*curve;q[9]-=3.5*engaged+6.0*preturn+3.0*held;q[10]+=3.*curve;q[11]-=0.05*s*curve;
 q[12]+=5.*s*curve;q[13]-=4.0*engaged+6.5*preturn+3.8*held;q[14]-=2.5*curve;q[15]+=0.06*s*curve;
 q[16]+=7.*s*look;q[17]-=6.*engaged+4.5*preturn+8.*held;q[18]-=3.5*curve;
 q[19]+=1.10*s*look;q[20]+=0.08*engaged+0.25*held;q[21]-=0.10*s*look;q[50]+=0.28*s*look;
 // A hooked tail arcs after (not in advance of) the head. Wind down the
 // moving wave before contact and keep the real terminal sphere near floor.
 let curl=smooth(u/0.20)*smooth((1.-u)/0.09);
 // Keep the actual tail outline out in the air while chasing. The tail
 // direction lags the analytic world turn, before the final hook closes.
 let lag=path.path_at(u).yaw-path.path_at((u-0.065).max(0.)).yaw;
 let tail=[0.12,1.22*s+0.55*lag,-0.32,1.05*s,0.,0.,1.];
 for (i,target) in tail.into_iter().enumerate(){q[42+i]+=(target-q[42+i])*curl;}
 let flick=(TAU*2.8*u).sin()*(1.-held)*curl;q[43]+=0.18*s*flick;q[46]+=0.12*flick;q[47]+=TAU*2.8*u*(1.-held)*curl;
 // Real black-cat 52-unit tail length, chosen by independent native rig
 // geometry search: lateral tip extends beside the front leg, not under belly.
 let pressed=[-0.45,2.20*s,-0.10,0.50*s];
 for (i,target) in pressed.into_iter().enumerate(){q[42+i]+=(target-q[42+i])*held;}
 let sk=re::solveSkeleton(&as_pose(&q),spec,None);
 let tip=sk.tail[(spec.tailN.round()as usize).clamp(1,12)];
 let toward=inverse_vector(&sk.F,tip-sk.head);
 let aim=0.60*smooth((u-0.10)/0.10)*smooth((1.-u)/0.09);let aim=aim+(1.-aim)*held;
 q[19]+=(s*toward.x.abs().atan2(toward.z).min(1.95)-q[19])*aim;
 q[20]+=((-toward.y).atan2(toward.x.hypot(toward.z)).clamp(-0.35,0.42)-q[20])*aim;
 q
}
fn arc_units(path:&FunTrajectory,u:f64,total:f64)->f64{
 (path.path_at(u).arc_length_ground/total).clamp(0.,1.)*path.gait_cycles
}
fn time_for_units(path:&FunTrajectory,units:f64,total:f64)->f64{
 if units<=0.{return TURN_BEGIN;}if units>=path.gait_cycles{return TURN_END;}
 let(mut lo,mut hi)=(TURN_BEGIN,TURN_END);
 for _ in 0..26{
  let m=(lo+hi)*0.5;
  if arc_units(path,m,total)<units{lo=m}else{hi=m}
 }(lo+hi)*0.5
}
fn reference(base:&[f64;70],spec:&AnimalSpec,path:&FunTrajectory,i:usize,u:f64,total:f64)->Vec3{
 // The first and final plant are EXACT native neutral contacts. A preturn
 // or gait plant otherwise anticipates the *middle* of its next stance,
 // so the foot does not have to overextend through an entire curving stride.
 // This is a single world point, independent of the current pose/time.
 if u==0.||u==1.{
  return bottom(&re::solveSkeleton(&as_pose(&neutral(base,path,u)),spec,None),spec,i)+shift(path,u);
 }
 let center=if (u-TURN_BEGIN).abs()<1e-6{
  let land=if i==0||i==3{0.075}else{0.150};
  let first_lift=time_for_units(path,PHASE[i],total);
  land+0.24*(first_lift-land)
 }else{
  let units=arc_units(path,u,total);
  let next=(units+0.70).min(path.gait_cycles);
  let end=if path.gait_cycles-next<0.14{
   let catch=path.catch_foot.expect("certified tail path");
   let order=if catch==0{[3usize,2,1]}else{[2usize,3,0]};
   if i==catch{TURN_END}else{TURN_END+0.03*order.iter().position(|&v|v==i).unwrap_or(2)as f64}
  }else{time_for_units(path,next,total)};
  (u+end)*0.5
 };
 let q=body(base,spec,path,center);
 let sk=re::solveSkeleton(&as_pose(&q),spec,None);let h=node(&sk,i).hip;
 let v=sk.F.dir(v3(if i%2==0{1.9}else{-1.9},0.,if i<2{2.3}else{-1.}));
 v3(h.x+v.x,base[1]-0.1,h.z+v.z)+shift(path,center)
}
fn references(base:&[f64;70],spec:&AnimalSpec,path:&FunTrajectory,u:f64)->[RefFoot;4]{
 let sample=path.sample(u);let total=path.path_at(TURN_END).arc_length_ground;
 std::array::from_fn(|i|{
  let phase=sample.feet[i];
  let (from,to)=match phase{
   FootPhase::Stance{plant_at}=>(plant_at,plant_at),
   FootPhase::Swing{from,to,..}|FootPhase::Free{from,to,..}|FootPhase::Airborne{from,to,..}=>(from,to),
  };
  let a=reference(base,spec,path,i,from,total);
  let b=if from==to{a}else{reference(base,spec,path,i,to,total)};
  RefFoot{phase,a,b}
 })
}
fn targets(q:&[f64;70],spec:&AnimalSpec,path:&FunTrajectory,u:f64,r:&[RefFoot;4],capture:Option<Vec3>)->[Goal;4]{
 let sk=re::solveSkeleton(&as_pose(q),spec,None);
 let sh=shift(path,u);let dest=contact(&sk,spec)+sh;
 std::array::from_fn(|i|{
  let phase=r[i].phase;let mut curl=q[29+i*4];let (a,b)=(r[i].a,r[i].b);
  let target=match phase{
   FootPhase::Stance{..}=>a,
   FootPhase::Swing{u,..}|FootPhase::Airborne{u,..}=>{
    let h=(PI*u).sin().powi(2);curl+=0.12*h;
    mix3(a,b,smooth(u))+UP*(5.0*h)
   },
   FootPhase::Free{u,..}=>{
    curl+=0.08*(PI*u).sin().powi(2);
    if u<CATCH_BEGIN{let z=u/CATCH_BEGIN;mix3(a,dest,smooth(z))+UP*(1.5*(PI*z).sin().powi(2))}
    else if u<CATCH_END{dest}
    else{
     let z=(u-CATCH_END)/(1.-CATCH_END);
     // Release the held contact point; do not chase the now retreating tail.
     mix3(capture.unwrap_or(dest),b,smooth(z))+UP*(3.0*(PI*z).sin().powi(2))
    }
   },
  };
  Goal{phase,target:target-sh,curl:curl.clamp(0.,1.),correction:0.}
 })
}
fn apply_floor_target(p:&mut Pose,spec:&AnimalSpec,i:usize,target:Vec3,curl:f64)->Result<(),String>{
 let mut l=get(p,i);l.curl=curl;put(p,i,l);
 for pass in 0..13{
  let sk=re::solveSkeleton(p,spec,None);
  let residual=target-bottom(&sk,spec,i);if len3(residual)<0.009{break;}
  let d=inverse_vector(&sk.F,residual);let rate=if pass==0{1.}else{0.88};
  l.x+=d.x*rate;l.y+=d.y*rate;l.z+=d.z*rate;
  if !l.x.is_finite()||!l.y.is_finite()||!l.z.is_finite()||l.x.abs()>100.||l.y.abs()>100.||l.z.abs()>100.{return Err("tail chase invalid foot target".into());}
  put(p,i,l);
 }Ok(())
}
fn apply_targets(q:&mut [f64;70],spec:&AnimalSpec,g:&[Goal;4])->Result<(),String>{
 let mut p=as_pose(q);
 for (i,v) in g.iter().enumerate(){apply_floor_target(&mut p,spec,i,v.target,v.curl)?;}
 *q=pose::pose_to_array(&p);Ok(())
}
fn weight(f:FootPhase)->f64{
 // Continuous differences in load over the step: do not jerk the shoulder
 // at the frame where a previously grounded flag toggles.
 match f{
  FootPhase::Stance{..}=>1.,
  FootPhase::Swing{u,..}|FootPhase::Airborne{u,..}=>1.-0.52*(PI*u).sin().powi(2),
  FootPhase::Free{u,..}=>1.-0.45*smooth(u/0.25)*smooth((1.-u)/0.22),
 }
}
fn catch_active(f:FootPhase)->bool{matches!(f,FootPhase::Free{u,..} if (CATCH_BEGIN..CATCH_END).contains(&u))}
fn build_pose(base:&[f64;70],spec:&AnimalSpec,path:&FunTrajectory,u:f64)->Result<([f64;70],[Goal;4]),String>{
 let r=references(base,spec,path,u);
 if u==0.||u==1.{
  let q=neutral(base,path,u);return Ok((q,targets(&q,spec,path,u,&r,None)));
 }
 let catch=path.catch_foot.ok_or("tail catch leg absent")?;
 let release=matches!(r[catch].phase,FootPhase::Free{u,..} if u>=CATCH_END);
 let capture=if release{
  // Pure bounded second evaluation of a stationary earlier contact. It
  // has no Free-release phase and therefore cannot recurse again.
  let (held,_)=build_pose(base,spec,path,CAPTURE_REFERENCE)?;
  Some(contact(&re::solveSkeleton(&as_pose(&held),spec,None),spec)+shift(path,CAPTURE_REFERENCE))
 }else{None};
 let mut q=body(base,spec,path,u);let mut g=targets(&q,spec,path,u,&r,capture);
 let eng=smooth(u/0.08)*smooth((1.-u)/0.08);
 // Balance the actual two-leg pairs below the existing flexible shoulders
 // and pelvis, rather than altering the real planted positions.
 for _ in 0..3{
  let sk=re::solveSkeleton(&as_pose(&q),spec,None);
  for group in 0..2{let j=if group==0{12}else{8};let mut delta=v3(0.,0.,0.);let mut w=0.;
   for i in group*2..group*2+2{let d=g[i].target-node(&sk,i).hip;let a=weight(g[i].phase);delta+=v3(d.x,0.,d.z)*a;w+=a;}
   let loc=inverse_vector(&sk.F,delta/w);
   let dx=(loc.x*0.52).clamp(-2.6,2.6)*eng;let dz=(loc.z*0.5).clamp(-2.6,2.6)*eng;
   q[j]+=dx;q[j+2]+=dz;if group==0{q[16]+=dx*0.7;q[18]+=dz*0.7;}
  }
  g=targets(&q,spec,path,u,&r,capture);
 }
 apply_targets(&mut q,spec,&g)?;
 // The review showed the first low crouch hid all four feet. Keep the
 // proper running shoulder and pelvic heights. Move a limiting pair's
 // shoulder/pelvis toward its true paw horizontally first; modest local
 // lowering only when needed. This never changes the world plant/floor.
 for _ in 0..5{
  let sk=re::solveSkeleton(&as_pose(&q),spec,None);let mut again=false;
  for group in 0..2{
   let mut worst=0f64;let mut push=v3(0.,0.,0.);
   for i in group*2..group*2+2{
    // Anticipate an arriving swing before its world plant is locked.
    // A fixed support goal is absolutely never changed here.
    let w=match g[i].phase{
     FootPhase::Stance{..}|FootPhase::Free{..}=>1.,
     FootPhase::Swing{u,..}|FootPhase::Airborne{u,..}=>smooth((u-0.80)/0.20),
    };
    if w<=0.{continue;}
    let reach=ratio(&sk,spec,i);
    let len=(if i<2{spec.upper+spec.fore}else{spec.thigh+spec.shin})*sk.F.kx.max(sk.F.sq);
    worst=worst.max(0.985+w*(reach-0.985));
    if reach>0.985{
     let leg=node(&sk,i);let d=inverse_vector(&sk.F,leg.paw-leg.hip);let h=d.x.hypot(d.z);
     if h>1e-6{push+=v3(d.x,0.,d.z)*(w*len*(reach-0.985)*1.25/h);}
    }
   }
   let h=push.x.hypot(push.z);if h>1.8{push*=1.8/h;}
   let down=((worst-0.985)*6.5).clamp(0.,1.1);
   if h>0.005||down>0.005{
    let j=if group==0{12}else{8};q[j]+=push.x;q[j+1]-=down;q[j+2]+=push.z;
    if group==0{q[16]+=push.x*0.7;q[17]-=down*0.65;q[18]+=push.z*0.7;}
    again=true;
   }
  }
  if !again{break;}g=targets(&q,spec,path,u,&r,capture);apply_targets(&mut q,spec,&g)?;
 }
 // Occasionally a very tight arc makes the nominal airborne foot sweep
 // longer than that leg. Shorten only its unsupported horizontal swing
 // toward the real hip; fixed ground plants and the real tail contact are
 // immutable. Preserve lift height and enforce the same final reach.
 for _ in 0..4{
  let sk=re::solveSkeleton(&as_pose(&q),spec,None);let mut again=false;
  for i in 0..4{
   if g[i].phase.grounded()||catch_active(g[i].phase){continue;}
   let l=node(&sk,i);let len=(if i<2{spec.upper+spec.fore}else{spec.thigh+spec.shin})*sk.F.kx.max(sk.F.sq);
   let d=l.paw-l.hip;let h=d.x.hypot(d.z);let max=0.985*len;
   if len3(d)/len<=0.998{continue;}
   let mh=(max*max-d.y*d.y).max(0.).sqrt();
   if h>mh&&h>1e-6{let correction=v3(d.x,0.,d.z)*((mh/h).clamp(0.,1.)-1.);
    g[i].target+=correction;g[i].correction+=len3(correction);again=true;
   }
  }
  if !again{break;}apply_targets(&mut q,spec,&g)?;
 }
 Ok((q,g))
}
pub(super) fn pose_with_trajectory(base:&[f64;70],coat:u8,path:&FunTrajectory,u:f64)->Result<[f64;70],String>{
 if !(coat==0 || coat==1)||path.kind!=PathKind::TailChase||!u.is_finite()||!base.iter().all(|v|v.is_finite())||
 !path.gait_cycles.is_finite()||path.gait_cycles<=0.||!path.path_at(TURN_END).arc_length_ground.is_finite()||path.path_at(TURN_END).arc_length_ground<=0.||
 !matches!(path.turn_sign,-1|1)||path.catch_foot!=Some(if path.turn_sign>0{0}else{1}){return Err("tail chase research unsupported rig/trajectory".into());}
 let u=u.clamp(0.,1.);let spec=crate::animals_gen::skin_at(coat as usize).ok_or("tail chase skin unavailable")?.spec;
 let (q,g)=build_pose(base,&spec,path,u)?;
 let sk=re::solveSkeleton(&as_pose(&q),&spec,None);let mut supported=0;
 for (i,target) in g.into_iter().enumerate(){
  let actual=bottom(&sk,&spec,i);let e=len3(actual-target.target);let reach=ratio(&sk,&spec,i);
  if target.phase.grounded(){supported+=1;}
  if !e.is_finite()||!reach.is_finite()||e>MAX_FOOT_ERROR||reach>MAX_REACH||actual.y<base[1]-0.28{
   return Err(format!("tail anatomical contact unreachable: progress={u:.5} leg={i} {:?}; error={e:.4}, reach={reach:.4}, foot_y={:.4}, target={:?}, actual={actual:?}",target.phase,actual.y,target.target));
  }
  if catch_active(target.phase)&&len3(actual-contact(&sk,&spec))>MAX_FOOT_ERROR{return Err("tail terminal sphere contact not reached".into());}
 }
 if supported<2{return Err("tail chase has fewer than two supports".into());}
 Ok(q)
}
#[cfg(test)]
pub(super) fn proof(base:&[f64;70],actual:&[f64;70],spec:&AnimalSpec,path:&FunTrajectory,u:f64)->Result<serde_json::Value,String>{
 let sk=re::solveSkeleton(&as_pose(actual),spec,None);let sample=path.sample(u);let (_,goals)=build_pose(base,spec,path,u)?;
 let sh=shift(path,u);let v=|p:Vec3|[p.x,p.y,p.z];let catch=path.catch_foot.unwrap();
 let feet=(0..4).map(|i|{
  let p=bottom(&sk,spec,i);let l=node(&sk,i);let g=goals[i];
  serde_json::json!({"leg":i,"phase":format!("{:?}",sample.feet[i]),"grounded":sample.feet[i].grounded(),"world_contact":v(p+sh),"world_target":v(g.target+sh),"error":len3(p-g.target),"reach":ratio(&sk,spec,i),"swing_correction":g.correction,"hip":v(l.hip+sh),"knee":v(l.knee+sh),"paw":v(l.paw+sh)})
 }).collect::<Vec<_>>();
 let tip=sk.tail[(spec.tailN.round()as usize).clamp(1,12)];let paw=bottom(&sk,spec,catch);
 let t=re::project(tip);let c=re::project(sk.chest);
 Ok(serde_json::json!({"u":u,"ideal_anchor":sample.path.anchor_px,"draw_anchor":sample.path.draw_anchor_px,"velocity":sample.path.velocity_px_s,"world_yaw":sample.path.yaw,"feet":feet,
 "pelvis":v(sk.pelvis+sh),"chest":v(sk.chest+sh),"head":v(sk.head+sh),"tail_tip":v(tip+sh),"tail_segments":sk.tail.map(|p|v(p+sh)),"catch_contact":catch_active(sample.feet[catch]),"catch_foot":catch,"catch_gap":len3(paw-contact(&sk,spec)),"catch_tip_lateral":(t.x-c.x).abs(),"catch_tip_projection":[t.x,t.y,t.depth],"head_projection":[re::project(sk.head).x,re::project(sk.head).y],
 "root_y":actual[1],"root_squash":actual[7],"native_rig_k":path.k,"native_body_ground_length":path.body_length_ground}))
}
