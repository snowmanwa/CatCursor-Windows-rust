//! Native-only evidence for the experimental coupled tail chase. Each frame is
//! the true Motion -> FrameCache -> native render; no center-per-frame GIF.
use super::*;
use crate::{cache::FrameCache,fun_pose::{self,Action as FunAction},rig_render::LiveRig};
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

fn phase_key(v:FootPhase)->Option<u64>{if let FootPhase::Stance{plant_at}=v{Some(plant_at.to_bits())}else{None}}
fn arr(v:&serde_json::Value)->[f64;3]{serde_json::from_value(v.clone()).unwrap()}
fn norm_delta(a:[f64;3],b:[f64;3])->f64{(a[0]-b[0]).hypot(a[1]-b[1]).hypot(a[2]-b[2])}
#[test]
fn tail_geometry_world_contacts(){
 crate::initialize_asset_runtime().unwrap();
 let m=Motion::default();let caps=crate::m2::render::supported_capabilities();
 let mut cases=0;let mut max_reach=0f64;let mut max_error=0f64;let mut max_drift=0f64;let mut max_contact=0f64;let mut max_correction=0f64;let mut max_hold_drift=0f64;
 // Exact native asset and three physical render sizes, all sixteen
 // initial headings and both physical turning signs.
 for dir in 0..16{for sign in [-1i8,1]{
  let heading=dir as f64*TAU/16.-PI;
  let (scale,radius)=[(0.275,0.10),(0.39,0.14),(0.58,0.18)][(dir+(sign>0) as usize)%3];
  let id=crate::clip_index::sprite_id(0,Clip::NkIdle,heading,if dir%2==0{0.0}else{0.5});
  let base=LiveRig::gait_pose(id).unwrap();let (_,_,_,k)=LiveRig::draw_params(id,scale).unwrap();
  let body=m.research_body_length(&base).unwrap();
  let path=FunTrajectory::tail((550.4,600.2),(1100.,600.),base[3],body,k,crate::rig_engine::SE,FunAction::TailChase.duration(),16,sign,radius).unwrap();
  // A small real non-closed path can round to the same final pixel.
  // Require nonzero continuous displacement, different heading, and motion
  // mid-arc; do not claim pixel equality means the motion was a turntable.
  let end=path.path_at(1.);let mid=path.path_at(0.45);
  assert!(end.offset_px.0.hypot(end.offset_px.1)>1e-6 && mid.offset_px.0.hypot(mid.offset_px.1)>1.);
  assert!(((end.yaw-base[3]+PI).rem_euclid(TAU)-PI).abs()>0.1);
  let mut old:[Option<(u64,[f64;3])>;4]=[None;4];let mut caught=0;let mut holds:Option<[f64;3]>=None;let mut swings=[0usize;4];
  let mut prior=[false;4];let mut distinct=0;
  for j in 0..=240{
   let u=j as f64/240.;
   let q=fun_pose::pose_with_trajectory(&base,0,&path,u).unwrap_or_else(|e|panic!("dir={dir} sign={sign} size={scale} radius={radius} u={u} {e}"));
   let actual=crate::m2::eval::production_smoothed_from_index(id,&caps,&q).unwrap();let q=crate::pose::pose_to_array(&actual.raw_pose);
   let proof=fun_pose::natural_tail_proof(&base,&q,&actual.spec,&path,u).unwrap();let sample=path.sample(u);
   assert_eq!(q[1].to_bits(),base[1].to_bits());assert_eq!(q[7].to_bits(),base[7].to_bits());
   assert!((q[3]-sample.path.yaw).abs()<1e-9,"yaw must be true path tangent");
   let mut n=0;
   for (i,f) in proof["feet"].as_array().unwrap().iter().enumerate(){
    let reach=f["reach"].as_f64().unwrap();let e=f["error"].as_f64().unwrap();let pos=arr(&f["world_contact"]);
    max_reach=max_reach.max(reach);max_error=max_error.max(e);max_correction=max_correction.max(f["swing_correction"].as_f64().unwrap());
    assert!(reach<=1.015&&e<=0.12&&pos[1]>=base[1]-0.28,"actual tail IK error dir={dir} sign={sign} phase={u} leg={i} {f}");
    let swing=matches!(sample.feet[i],FootPhase::Swing{..});
    if swing&&!prior[i]{swings[i]+=1;}
    prior[i]=swing;
    if let Some(key)=phase_key(sample.feet[i]){
     n+=1;assert!((pos[1]-base[1]).abs()<0.30,"planted floor");
     if let Some((old_key,old_pos))=old[i]{if key==old_key{max_drift=max_drift.max(norm_delta(pos,old_pos));}}
     if !old[i].is_some_and(|(old_key,_)|old_key==key){old[i]=Some((key,pos));}
    }else{old[i]=None;}
   }
   assert!(n>=2);
   if proof["catch_contact"].as_bool()==Some(true){
    let gap=proof["catch_gap"].as_f64().unwrap();let tip=arr(&proof["tail_tip"]);
    assert!(gap<0.12&&tip[1]<=base[1]+4.0,"real caught tail not at floor {proof}");
    max_contact=max_contact.max(gap);caught+=1;
    if (0.825..=0.895).contains(&u){
     let fixed=*holds.get_or_insert(tip);max_hold_drift=max_hold_drift.max(norm_delta(tip,fixed));
    }
   }
   if q.map(f64::to_bits)!=base.map(f64::to_bits){distinct+=1;}
  }
  assert!(swings.into_iter().all(|v|v>=3)&&caught>=8&&distinct>110);
  assert!(max_drift<0.12&&max_hold_drift<0.12);
  cases+=1;
 }}
 println!("TAIL_GEOMETRY actual_native_asset cases={cases} samples={} max_reach={max_reach:.5} max_foot_error={max_error:.5} max_planted_world_drift={max_drift:.5} max_tail_gap={max_contact:.5} max_stationary_caught_tip_drift={max_hold_drift:.5} max_airborne_correction={max_correction:.4}",cases*241);
 assert_eq!(cases,32);
}
#[test]
fn tail_real_world_native_preview(){
 crate::initialize_asset_runtime().unwrap();
 let mut f=Probe::new();let mut m=Motion::default();
 m.configure(0,TightFollow::default());
 let p0=(950,600);
 // Drive actual pointer follow then settle in a real diagonal pose.
 for i in 0..=90{
  let t=i as f64/60.;let p=(if i<45{p0.0-180+4*i}else{p0.0},if i<45{p0.1-68+68*i/45}else{p0.1});
  let _=tick(&mut m,&mut f,p,t);
 }
 let start=1.52;let a=m.world_anchor().unwrap();
 let base_id=m.last_fun_base().expect("actual idle frame missing");
 let base=LiveRig::gait_pose(base_id).unwrap();let yaw=base[3];
 assert!(m.fun_base_ready(FunAction::TailChase));
 assert!(!m.request_fun_action_at(FunAction::TailChase,start,p0),"default disabled");
 let spec=crate::animals_gen::skin_at(0).unwrap().spec;
 // Pick a legitimate actual desktop pointer location whose original Motion
 // safety planner approves a visible near/quarter-side capture. No camera
 // reframing, no synthetic arc and no fake world anchor.
 let mut best:Option<((i32,i32),FunTrajectory,f64)>=None;
 for j in 0..16{
  let angle=TAU*j as f64/16.;
  let p=((a.0+420.*angle.sin()).round()as i32,(a.1+420.*angle.cos()).round()as i32);
  if !sc().contains(p){continue;}
  let fun=FunPlay{action:FunAction::TailChase,start,pointer:p,base_id,origin:a,wall_side:0,wall_goal:None,scale:None,trajectory:None,pending_path:None,confirmed_path:None,terminal_confirmed:false};
  let Some(path)=m.plan_natural_path(fun,&base,0.39,sc(),(f64::from(p.0),f64::from(p.1)))else{continue};
  let Ok(q)=fun_pose::pose_with_trajectory(&base,0,&path,0.865)else{continue};
  let proof=fun_pose::natural_tail_proof(&base,&q,&spec,&path,0.865).unwrap();
  let tip=proof["catch_tip_projection"].as_array().unwrap();
  // A representative near-side view is preferable to an honestly occluded
  // back view for the first aesthetic review.
  let score=proof["catch_tip_lateral"].as_f64().unwrap()+0.55*tip[2].as_f64().unwrap();
  if best.as_ref().is_none_or(|v|score>v.2){best=Some((p,path,score));}
 }
 let(p,planned,score)=best.expect("no real safe tail-chase preview direction");
 println!("TAIL_PREPARED yaw={yaw} anchor={a:?} pointer={p:?} sign={} score={score:.3}",planned.turn_sign);
 m.set_fun_actions(true);assert!(m.request_fun_action_at(FunAction::TailChase,start,p));
 let duration=FunAction::TailChase.duration();let n=(duration*60.).round()as u32;
 let origin=((a.0-185.).floor()as i32,(a.1-205.).floor()as i32);
 let dir=std::env::var_os("CHASEPAW_FUN_WORLD_DIR").map(|v|std::path::PathBuf::from(v).join("tail-natural"));
 if let Some(d)=&dir{std::fs::create_dir_all(d).unwrap();}
 let caps=crate::m2::render::supported_capabilities();let mut rows=Vec::new();let mut hashes=std::collections::BTreeSet::new();
 let mut old:[Option<(u64,[f64;3])>;4]=[None;4];let mut max_drift=0f64;let mut max_reach=0f64;let mut max_error=0f64;let mut catches=0;let mut max_gap=0f64;let mut stopped_tip:Option<[f64;3]>=None;let mut held_drift=0f64;let mut min_catch_lateral=f64::INFINITY;let mut min_chest=f64::INFINITY;let mut min_pelvis=f64::INFINITY;let mut tail_out_count=0;
 for i in 0..=n{
  let t=if i==n{start+duration+1e-8}else{start+i as f64/60.};let q=tick(&mut m,&mut f,p,t);
  verify_clearance(&q,p);
  let tr=f.trace.expect("live native tail solver canceled or not presented");let path=tr.path;let u=tr.u;let sample=path.sample(u);
  assert_eq!(planned.turn_sign,path.turn_sign);assert_eq!(q.cat.transient,true);
  assert_eq!((q.cat.x.round(),q.cat.y.round()),sample.path.draw_anchor_px);
  assert!(q.yarn.is_none()&&m.fun.is_some());
  let actual=crate::m2::eval::production_smoothed_from_index(base_id,&caps,&tr.pose).unwrap();
  let pose=crate::pose::pose_to_array(&actual.raw_pose);
  let proof=fun_pose::natural_tail_proof(&tr.base,&pose,&actual.spec,&path,u).unwrap();
  assert_eq!(pose[1].to_bits(),base[1].to_bits());assert_eq!(pose[7].to_bits(),base[7].to_bits());
  let mut support=0;
  for (j,v) in proof["feet"].as_array().unwrap().iter().enumerate(){
   let e=v["error"].as_f64().unwrap();let reach=v["reach"].as_f64().unwrap();let pos=arr(&v["world_contact"]);
   max_error=max_error.max(e);max_reach=max_reach.max(reach);
   if let Some(key)=phase_key(sample.feet[j]){support+=1;
    if let Some((old_key,old_pos))=old[j]{if key==old_key{max_drift=max_drift.max(norm_delta(pos,old_pos));}}
    if !old[j].is_some_and(|(k,_)|k==key){old[j]=Some((key,pos));}
   }else{old[j]=None;}
  }
  assert!(support>=2);
  if (0.25..=0.65).contains(&u){min_chest=min_chest.min(proof["chest"][1].as_f64().unwrap());min_pelvis=min_pelvis.min(proof["pelvis"][1].as_f64().unwrap());let tail=arr(&proof["tail_tip"]);let chest=arr(&proof["chest"]);let dy=(tail[2]-chest[2])*crate::rig_engine::SE-(tail[1]-chest[1])*crate::rig_engine::CE;if (tail[0]-chest[0]).hypot(dy)>20.{tail_out_count+=1;}}
  if u>=0.72{assert_eq!(sample.path.draw_anchor_px,path.path_at(1.).draw_anchor_px);}
  if proof["catch_contact"].as_bool()==Some(true){
   catches+=1;max_gap=max_gap.max(proof["catch_gap"].as_f64().unwrap());min_catch_lateral=min_catch_lateral.min(proof["catch_tip_lateral"].as_f64().unwrap());
   if (0.825..=0.895).contains(&u){let pos=arr(&proof["tail_tip"]);let begin=*stopped_tip.get_or_insert(pos);held_drift=held_drift.max(norm_delta(begin,pos));}
  }
  let fr=&q.cat.frame;let hash=format!("{:x}",Sha256::digest(fr.pixels.as_slice()));hashes.insert(hash.clone());
  let name=format!("{i:04}.png");if let Some(d)=&dir{rgba_export(&q,origin,&d.join(&name),440,440);}
  rows.push(serde_json::json!({"sample":i,"seconds":i as f64/60.,"png":name,"anchor":[q.cat.x,q.cat.y],"world_origin":[origin.0,origin.1],"true_pointer":[p.0,p.1],"native_crop":[fr.x,fr.y,fr.width as i32,fr.height as i32],"native_bgra_sha256":hash,"proof":proof}));
 }
 println!("TAIL_VISIBLE_GEOMETRY pursuit_chest_min={min_chest:.3} pelvis_min={min_pelvis:.3} true_tail_projection_out_count={tail_out_count} caught_tip_min_lateral={min_catch_lateral:.3}");
 assert!(min_chest>=20.&&min_pelvis>=20.&&tail_out_count>=25&&min_catch_lateral>=22.,"chase silhouette geometry too collapsed");
 assert!(hashes.len()>90&&catches>=18&&max_reach<=1.015&&max_error<0.12&&max_drift<0.12&&max_gap<0.12&&held_drift<0.12);
 assert_ne!(planned.path_at(1.).draw_anchor_px,planned.path_at(0.).draw_anchor_px);
 let q=tick(&mut m,&mut f,p,start+duration+1./60.);assert!(m.fun.is_none(),"tail final pose was not acknowledged");verify_clearance(&q,p);
 if let Some(d)=dir{std::fs::write(d.join("manifest.json"),serde_json::to_string_pretty(&rows).unwrap()).unwrap();}
 println!("TAIL_WORLD actual_native_60Hz samples={} distinct={} duration={duration:.3} world_delta={:?} turn_deg={:.3} actual_tail_contacts={catches} max_tail_gap={max_gap:.5} held_tip_drift={held_drift:.5} max_ground_drift={max_drift:.5} max_reach={max_reach:.5} max_foot_error={max_error:.5}",n+1,hashes.len(),planned.path_at(1.).offset_px,planned.turn_radians.to_degrees());
}
