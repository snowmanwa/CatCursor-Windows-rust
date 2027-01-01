//! Native-only evidence for the experimental coupled pounce. Each frame is
//! the true Motion -> FrameCache -> native render; no center-per-frame GIF.
use super::*;
use crate::{cache::FrameCache,fun_pose::{self,Action as FunAction},fun_features::Planner,rig_render::LiveRig};
use sha2::{Digest,Sha256};
fn sc()->Screen{Screen{key:1,left:0,top:0,right:2500,bottom:1200,dpi:1.}}
#[derive(Clone,Copy)]
struct Trace{base:[f64;70],pose:[f64;70],path:FunTrajectory,u:f64}
struct Probe{cache:FrameCache,trace:Option<Trace>}
impl Probe{fn new()->Self{Self{cache:FrameCache::new(),trace:None}}}
impl MotionFrames for Probe{
 fn frame(&mut self,id:u32,scale:f64)->Result<Rc<Frame>,String>{MotionFrames::frame(&mut self.cache,id,scale)}
 fn gait_pose(&mut self,id:u32,scale:f64)->Result<[f64;70],String>{MotionFrames::gait_pose(&mut self.cache,id,scale)}
 fn smoothed_frame(&mut self,id:u32,pose:&[f64;70],scale:f64)->Result<Rc<Frame>,String>{MotionFrames::smoothed_frame(&mut self.cache,id,pose,scale)}
 fn natural_fun_pose(&mut self,base:&[f64;70],coat:u8,path:&FunTrajectory,u:f64)->Result<[f64;70],String>{
  let q=MotionFrames::natural_fun_pose(&mut self.cache,base,coat,path,u)?;
  self.trace=Some(Trace{base:*base,pose:q,path:*path,u});Ok(q)
 }
 fn end_transition(&mut self){MotionFrames::end_transition(&mut self.cache)}
}
fn tick(m:&mut Motion,f:&mut Probe,p:(i32,i32),t:f64)->Step{
 f.trace=None;
 // Exactly the production wrapper, including the trajectory-aware forwarding.
 let q=m.tick_with_screens(p,t,1./60.,sc(),sc(),0,78,100,false,&mut ReuseSettled{supply:f,settled:None}).unwrap();
 m.confirm_presented();q
}
fn rgba_export(q:&Step,origin:(i32,i32),path:&std::path::Path,w:u32,h:u32){
 let f=&q.cat.frame;let mut rgba=vec![0u8;w as usize*h as usize*4];
 let x0=q.cat.x.round()as i32+f.x-origin.0;let y0=q.cat.y.round()as i32+f.y-origin.1;
 for y in 0..f.height as i32{for x in 0..f.width as i32{
  let xx=x0+x;let yy=y0+y;let i=((y*f.width as i32+x)*4)as usize;
  if !(0..w as i32).contains(&xx)||!(0..h as i32).contains(&yy){assert_eq!(f.pixels[i+3],0,"would clip actual native export");continue}
  let j=((yy*w as i32+xx)*4)as usize;let alpha=f.pixels[i+3];if alpha==0{continue}
  for c in 0..3{rgba[j+c]=((f.pixels[i+2-c]as u32*255+alpha as u32/2)/alpha as u32).min(255)as u8;}rgba[j+3]=alpha;
 }}
 let file=std::fs::File::create(path).unwrap();let mut enc=png::Encoder::new(file,w,h);enc.set_color(png::ColorType::Rgba);enc.set_depth(png::BitDepth::Eight);enc.write_header().unwrap().write_image_data(&rgba).unwrap();
}
fn verify_clearance(q:&Step,p:(i32,i32)){
 let f=&q.cat.frame;let a=(q.cat.x.round(),q.cat.y.round());let mut nearest=f64::INFINITY;let mut top=f64::INFINITY;
 assert!(a.0+f.x as f64>=0.&&a.0+f.x as f64+f.width as f64<=2500.&&a.1+f.y as f64>=0.&&a.1+f.y as f64+f.height as f64<=1200.,"native crop clipped");
 for y in 0..f.height{for x in 0..f.width{if f.pixels[((y*f.width+x)*4+3)as usize]>=16{
  let sx=a.0+f.x as f64+x as f64+0.5;let sy=a.1+f.y as f64+y as f64+0.5;
  nearest=nearest.min((sx-p.0 as f64).hypot(sy-p.1 as f64));top=top.min(sy-0.5);
 }}}
 assert!(nearest.is_finite()&&nearest>=11.9&&top>=43.,"real hotspot/fence {nearest} / {top}");
}
#[test]
fn pounce_geometry_samples(){
 crate::initialize_asset_runtime().unwrap();
 let m=Motion::default();let spec=crate::animals_gen::skin_at(0).unwrap().spec;
 let caps=crate::m2::render::supported_capabilities();let duration=FunAction::Pounce.duration();
 let mut successes=0;
 // Real native scale and stable black coat, including the opposite side and
 // representative pre-turn. No unverified safe path is counted as passed.
 for (name,heading,target,scale) in [
  ("right-facing",PI/2.,(1100.,600.),0.39),
  ("left-facing",-PI/2.,(100.,600.),0.39),
  ("right-quarter",PI/4.,(1100.,600.),0.39),
  ("right-small",PI/2.,(1100.,600.),0.275),
  ("right-large",PI/2.,(1100.,600.),0.58),
 ]{
  let id=crate::clip_index::sprite_id(0,Clip::NkIdle,heading,0.5);let base=LiveRig::gait_pose(id).unwrap();
  let (_,_,_,k)=LiveRig::draw_params(id,scale).unwrap();let body=m.research_body_length(&base).unwrap();
  let path=FunTrajectory::pounce((550.,600.),target,base[3],body,k,crate::rig_engine::SE,duration,16,0.76).unwrap();
  let mut err=None;let mut count_errors=0usize;let mut max_reach=0f64;let mut max_error=0f64;let mut max_floor=0f64;let mut air_verified=false;
  let mut reach_by_leg=[(0f64,0f64);4];let mut error_by_leg=[(0f64,0f64);4];
  let mut phases=(0..=120).map(|i|i as f64/120.).collect::<Vec<_>>();
  phases.extend([0.16,0.29,0.32,0.37,0.39,0.58,0.61,0.68,0.72,0.75,0.95]);phases.sort_by(|a,b|a.total_cmp(b));
  for u in phases{
   let q=match fun_pose::pose_with_trajectory(&base,0,&path,u){Ok(v)=>v,Err(e)=>{
    if err.is_none(){err=Some(e)}count_errors+=1;
    // Only numeric QA: inspect the failed actual solver's geometry so a
    // subsequent failure doesn't hide later states. Never render it.
    match fun_pose::pounce_diagnostic_pose(&base,&path,u){Ok(v)=>v,Err(d)=>{println!("POUNCE numeric endpoint unreachable {name} u={u:.5}: {d}");continue}}
   }};
   let actual=crate::m2::eval::production_smoothed_from_index(id,&caps,&q).unwrap();
   let q=crate::pose::pose_to_array(&actual.raw_pose);
   let proof=fun_pose::pounce_proof(&base,&q,&spec,&path,u);
   assert_eq!(q[1].to_bits(),base[1].to_bits());assert_eq!(q[7].to_bits(),base[7].to_bits());
   let mut min_air=f64::INFINITY;let mut n_ground=0;
   for (leg,f) in proof["feet"].as_array().unwrap().iter().enumerate(){
    let e=f["error"].as_f64().unwrap();let ratio=f["reach"].as_f64().unwrap();let y=f["world_contact"][1].as_f64().unwrap();
    max_error=max_error.max(e);max_reach=max_reach.max(ratio);
    if ratio>reach_by_leg[leg].0{reach_by_leg[leg]=(ratio,u);}
    if e>error_by_leg[leg].0{error_by_leg[leg]=(e,u);}
    if f["grounded"].as_bool()==Some(true){n_ground+=1;max_floor=max_floor.max(y.abs());}
    else{min_air=min_air.min(y);}
   }
   if (0.43..=0.51).contains(&u)&&n_ground==0&&min_air>=2.0{air_verified=true;}
  }
  println!("POUNCE_GEOMETRY {name} fraction=.76 body={body:.3} k={k:.3} max_reach={max_reach:.4} max_actual_error={max_error:.4} floor={max_floor:.4} real_four_air={air_verified} errors={count_errors} reach_max_phase_by_leg={reach_by_leg:?} foot_error_max_phase_by_leg={error_by_leg:?} first_error={err:?}");
  if err.is_none()&&max_error<0.14&&max_floor<0.30&&air_verified{successes+=1;}
 }
 assert_eq!(successes,5,"real native pounce anatomy failed; no pose or visual approval");
}
#[test]
fn pounce_real_world_native_preview(){
 crate::initialize_asset_runtime().unwrap();
 let mut f=Probe::new();let mut m=Motion::default();let mut planner=Planner::default();
 m.configure(0,TightFollow::default());let p0=(950,600);
 // Actually walk towards the right and settle. The user isn't shown a
 // rapid 135-degree pirouette as a fake crouch.
 for i in 0..=90{
  let t=i as f64/60.;let p=(if i<45{p0.0-180+4*i}else{p0.0},p0.1);let q=tick(&mut m,&mut f,p,t);
  let a=(q.cat.x.round()as i32,q.cat.y.round()as i32);
  let _=planner.propose(t,p,a,1.,500.,false);
 }
 let start=1.52;let a=m.world_anchor().unwrap();
 let base_id=m.last_fun_base().expect("real idle frame missing");
 let base=LiveRig::gait_pose(base_id).unwrap();let yaw=base[3];
 // The actual pointer is moved far along the cat's existing perspective
 // heading. The subsequent short leap has its own bounded landing target.
 println!("POUNCE_PREPARED actual_motion_angle={} stable_base_yaw={yaw} initial_anchor={a:?}",m.angle);
 // Choose a genuine reachable pointer jump no more than 45 degrees away
 // from the actual pre-move heading, with enough horizontal component that
 // the physical leap can be reviewed in the fixed-world recording.
 let target_yaw=if yaw.sin().abs()>=0.60{yaw}else if yaw.cos()>=0.{yaw+PI/4.}else{yaw-PI/4.};
 let (sn,cs)=target_yaw.sin_cos();let p=( (a.0+600.*sn).round()as i32,(a.1+600.*crate::rig_engine::SE*cs).round()as i32);
 assert!(sc().contains(p));
 assert!(m.fun_base_ready(FunAction::Pounce),"didn't settle to real stable stance");
 assert!(!m.request_fun_action_at(FunAction::Pounce,start,p),"default disabled");
 m.set_fun_actions(true);
 assert_eq!(planner.propose(start,p,(a.0.round()as i32,a.1.round()as i32),1.,500.,false),Some(FunAction::Pounce),"natural far-pounce planner missing");
 let action=FunAction::Pounce;assert!(m.request_fun_action_at(action,start,p));planner.consumed(action,start);
 let duration=action.duration();let n=(duration*60.).round()as u32;let origin=((a.0-185.).floor()as i32,(a.1-205.).floor()as i32);
 let dir=std::env::var_os("CHASEPAW_FUN_WORLD_DIR").map(|v|std::path::PathBuf::from(v).join("pounce-natural"));
 if let Some(d)=&dir{std::fs::create_dir_all(d).unwrap();}
 let caps=crate::m2::render::supported_capabilities();let mut rows=Vec::new();
 let mut hashes=std::collections::BTreeSet::new();let mut max_error=0f64;let mut max_reach=0f64;let mut supported_drift=0f64;
 let mut plant_at:[Option<(String,[f64;3])>;4]=[None,None,None,None];
 let mut first_path=None;let mut last=None;let mut crouch_height=f64::INFINITY;let mut initial_chest=0.;
 for i in 0..=n{
  let t=if i==n{start+duration+1e-8}else{start+i as f64/60.};let q=tick(&mut m,&mut f,p,t);verify_clearance(&q,p);
  let tr=f.trace.expect("actual trajectory solver not presented or canceled");
  let path=tr.path;let u=tr.u;let p0=path.path_at(u);assert!(q.cat.transient,"new pounce not transient");
  assert_eq!((q.cat.x.round(),q.cat.y.round()),p0.draw_anchor_px,"native anchor diverged from foot solver");
  assert!(q.yarn.is_none());
  first_path.get_or_insert(path);
  assert!(m.fun.is_some(),"ended before exact terminal foot plant");
  let actual=crate::m2::eval::production_smoothed_from_index(base_id,&caps,&tr.pose).unwrap();
  let pose=crate::pose::pose_to_array(&actual.raw_pose);let proof=fun_pose::pounce_proof(&tr.base,&pose,&actual.spec,&path,u);
  assert_eq!(pose[1].to_bits(),base[1].to_bits());assert_eq!(pose[7].to_bits(),base[7].to_bits());
  for (j,f) in proof["feet"].as_array().unwrap().iter().enumerate(){
   let e=f["error"].as_f64().unwrap();let r=f["reach"].as_f64().unwrap();max_error=max_error.max(e);max_reach=max_reach.max(r);
   if f["grounded"].as_bool()==Some(true){
    let phase=f["phase"].as_str().unwrap().to_string();let pos:[f64;3]=serde_json::from_value(f["world_contact"].clone()).unwrap();
    if let Some((old_phase,old))=&plant_at[j]{if *old_phase==phase{
     let d=(pos[0]-old[0]).hypot(pos[2]-old[2]);supported_drift=supported_drift.max(d);
    }}else{assert!(pos[1].abs()<0.30);}
    if !plant_at[j].as_ref().is_some_and(|(previous,_)|previous==&phase){plant_at[j]=Some((phase,pos));}
   }else{plant_at[j]=None;}
  }
  let chest=proof["chest"][1].as_f64().unwrap();
  if i==0{initial_chest=chest;}if (0.16..=0.29).contains(&u){crouch_height=crouch_height.min(chest);assert_eq!(p0.draw_anchor_px,path.path_at(0.).draw_anchor_px);}
  if u>=0.75{assert_eq!(p0.draw_anchor_px,path.path_at(1.).draw_anchor_px);}
  let f=&q.cat.frame;let hash=format!("{:x}",Sha256::digest(f.pixels.as_slice()));hashes.insert(hash.clone());
  let name=format!("{i:04}.png");if let Some(d)=&dir{rgba_export(&q,origin,&d.join(&name),440,350);}
  rows.push(serde_json::json!({"sample":i,"seconds":i as f64/60.,"png":name,"anchor":[q.cat.x,q.cat.y],"world_origin":[origin.0,origin.1],"true_pointer":[p.0,p.1],
    "native_crop":[f.x,f.y,f.width as i32,f.height as i32],"native_bgra_sha256":hash,"proof":proof}));
  last=Some(q.cat);
 }
 let path=first_path.unwrap();let terminal=last.unwrap();
 let expected=path.path_at(1.).offset_px;
 let projected=path.projected_body_length(path.final_yaw);
 let ratio=expected.0.hypot(expected.1)/projected;
 assert!((0.75..=0.77).contains(&ratio),"failed true short landing ratio {ratio}");
 assert!(initial_chest-crouch_height>=8.0,"no real shoulder crouch");
 assert!(max_error<0.14&&supported_drift<0.20&&max_reach<=1.015,"real world plant failed {max_error} {supported_drift} {max_reach}");
 assert!(hashes.len()>35,"too few independent native frames");
 let q=tick(&mut m,&mut f,p,start+duration+1./60.);assert!(m.fun.is_none(),"didn't exit after final presented plant");verify_clearance(&q,p);
 assert!(m.world_anchor().unwrap().0.is_finite());
 if let Some(d)=dir{std::fs::write(d.join("manifest.json"),serde_json::to_string_pretty(&rows).unwrap()).unwrap();}
 println!("POUNCE_WORLD actual_native_60Hz samples={} distinct={} duration={duration:.3} travel={expected:?} projected_body={projected:.3} ratio={ratio:.4} crouch_drop={:.3} max_foot_error={max_error:.4} max_planted_world_drift={supported_drift:.4} max_reach={max_reach:.4} final_anchor={:?}",n+1,hashes.len(),initial_chest-crouch_height,(terminal.x,terminal.y));
}
