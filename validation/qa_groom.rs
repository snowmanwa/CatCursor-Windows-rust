use super::*;
use super::cp_qa_helpers::{coat,record};
 use crate::{fun_pose::Action as FunAction,cache::FrameCache};
 use sha2::{Digest,Sha256};
 fn sc()->Screen{Screen{key:1,left:0,top:0,right:2500,bottom:1200,dpi:1.}}
 fn tick(m:&mut Motion,f:&mut FrameCache,p:(i32,i32),t:f64)->Step{let q=m.tick_with_screens(p,t,1./60.,sc(),sc(),m.coat,78,100,false,&mut ReuseSettled{supply:f,settled:None}).unwrap();m.confirm_presented();q}
 fn quiet(m:&mut Motion,f:&mut FrameCache,p:(i32,i32)){
  m.configure(coat(),TightFollow::default());for i in 0..60{tick(m,f,p,i as f64/60.);}
 }
 fn verify_real_clearance(q:&Step,p:(i32,i32)){
  let f=&q.cat.frame;let mut nearest=f64::INFINITY;let mut top=f64::INFINITY;
  for y in 0..f.height{for x in 0..f.width{if f.pixels[((y*f.width+x)*4+3)as usize]>=16{let sx=q.cat.x+f.x as f64+x as f64+0.5;let sy=q.cat.y+f.y as f64+y as f64+0.5;nearest=nearest.min((sx-p.0 as f64).hypot(sy-p.1 as f64));top=top.min(sy-0.5);}}}
  assert!(nearest.is_finite()&&nearest>=11.9,"actual fun hotspot clearance {nearest}");
  assert!(top>=43.,"actual fun top fence {top}");
 }
 #[test]
 fn groom_reference_world_motion(){
  crate::initialize_asset_runtime().unwrap();
  let mut m=Motion::default();let mut f=FrameCache::new();
  let p=(900,550);m.configure(coat(),TightFollow::default());m.set_fun_actions(true);
  let mut start=None;
  for i in 0..180{let t=i as f64/60.;let q=tick(&mut m,&mut f,p,t);let a=(q.cat.x.round()as i32,q.cat.y.round()as i32);
   if i>=65&&m.fun_base_ready(FunAction::Groom){let action=FunAction::Groom;
    assert!(m.request_fun_action_at(action,t,p),"seated reference grooming rejected at actual idle");start=Some(t);break;
   }
  }
  let start=start.expect("actual quiet planner did not propose grooming");let anchor=m.world_anchor().unwrap();
    let mut max_drift=0f64;let duration=FunAction::Groom.duration();assert_eq!(duration,5.9);let frames=(duration*60.).floor()as u32;
  let mut hashes=std::collections::BTreeSet::new();
  for i in 0..frames{let t=start+i as f64/60.;let q=tick(&mut m,&mut f,p,t);
    assert!(q.cat.transient&&m.fun.is_some(),"seated grooming canceled at {i}, t {t}");
    verify_real_clearance(&q,p);
    let drift=(q.cat.x-anchor.0).hypot(q.cat.y-anchor.1);max_drift=max_drift.max(drift);
    if i==frames/2{record(&q,"groom");}
    hashes.insert(format!("{:x}",Sha256::digest(q.cat.frame.pixels.as_slice())));
  }
  assert!(max_drift<=3.0,"seated root slid {max_drift} physical px");
  assert!(hashes.len()>60,"missing independent native facial/limb motion");
  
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
  println!("GROOM_REFERENCE real Motion start={start:.3}; duration={duration:.3}; native frames={frames}; max root drift={max_drift:.3}px; distinct native BGRA={}; returned and input-canceled",hashes.len());
 }
