//! Actual wall Motion -> FrameCache -> production native frames. Isolated
//! wall action research only; fixed world frame origin and recorded wall x.
use super::*;
use crate::{cache::FrameCache,fun_pose::{self,Action as FunAction},rig_render::LiveRig};
use sha2::{Digest,Sha256};
#[derive(Clone)] struct NativeTrace{id:u32,pose:[f64;70],scale:f64,frame:Rc<Frame>}
struct Probe{cache:FrameCache,trace:Option<NativeTrace>}
impl Probe{fn new()->Self{Self{cache:FrameCache::new(),trace:None}}}
impl MotionFrames for Probe{
 fn frame(&mut self,id:u32,scale:f64)->Result<Rc<Frame>,String>{MotionFrames::frame(&mut self.cache,id,scale)}
 fn gait_pose(&mut self,id:u32,scale:f64)->Result<[f64;70],String>{MotionFrames::gait_pose(&mut self.cache,id,scale)}
 fn smoothed_frame(&mut self,id:u32,pose:&[f64;70],scale:f64)->Result<Rc<Frame>,String>{
  let f=MotionFrames::smoothed_frame(&mut self.cache,id,pose,scale)?;
  self.trace=Some(NativeTrace{id,pose:*pose,scale,frame:f.clone()});Ok(f)
 }
 fn end_transition(&mut self){MotionFrames::end_transition(&mut self.cache)}
}
fn sc()->Screen{Screen{key:1,left:0,top:0,right:2500,bottom:1200,dpi:1.}}
fn tick(m:&mut Motion,f:&mut Probe,p:(i32,i32),t:f64)->Step{
 f.trace=None;let q=m.tick_with_screens(p,t,1./60.,sc(),sc(),0,78,100,false,&mut ReuseSettled{supply:f,settled:None}).unwrap();m.confirm_presented();q
}
fn export(q:&Step,origin:(i32,i32),path:&std::path::Path){
 let f=&q.cat.frame;let w=500;let h=440;let mut rgba=vec![0u8;w*h*4];
 let x0=q.cat.x.round()as i32+f.x-origin.0;let y0=q.cat.y.round()as i32+f.y-origin.1;
 for y in 0..f.height as i32{for x in 0..f.width as i32{
  let xx=x0+x;let yy=y0+y;let i=((y*f.width as i32+x)*4)as usize;
  if !(0..w as i32).contains(&xx)||!(0..h as i32).contains(&yy){assert_eq!(f.pixels[i+3],0,"fixed-world export clipped real painted native pixel");continue;}
  let j=(yy as usize*w+xx as usize)*4;let a=f.pixels[i+3];if a==0{continue;}
  for c in 0..3{rgba[j+c]=((f.pixels[i+2-c]as u32*255+a as u32/2)/a as u32).min(255)as u8;}rgba[j+3]=a;
 }}
 let file=std::fs::File::create(path).unwrap();let mut enc=png::Encoder::new(file,w as u32,h as u32);enc.set_color(png::ColorType::Rgba);enc.set_depth(png::BitDepth::Eight);enc.write_header().unwrap().write_image_data(&rgba).unwrap();
}
fn gold_eye_pixels(q:&Step)->usize{
 q.cat.frame.pixels.chunks_exact(4).filter(|p|{
  let a=f64::from(p[3]);if a<110.{return false;}
  let r=f64::from(p[2])*255./a;let g=f64::from(p[1])*255./a;let b=f64::from(p[0])*255./a;
  r>145.&&g>95.&&b<125.&&r>g+13.&&g>b+20.
 }).count()
}
fn actual_metrics(q:&Step,p:(i32,i32))->(bool,f64,f64){
 let f=&q.cat.frame;let a=(q.cat.x.round(),q.cat.y.round());
 let visible=a.0+f.x as f64>=0.&&a.0+f.x as f64+f.width as f64<=2500.&&a.1+f.y as f64>=0.&&a.1+f.y as f64+f.height as f64<=1200.;
 let mut nearest=f64::INFINITY;let mut top=f64::INFINITY;
 for y in 0..f.height{for x in 0..f.width{if f.pixels[((y*f.width+x)*4+3)as usize]>=16{
  let sx=a.0+f.x as f64+x as f64+0.5;let sy=a.1+f.y as f64+y as f64+0.5;
  nearest=nearest.min((sx-p.0 as f64).hypot(sy-p.1 as f64));top=top.min(sy-0.5);
 }}}
 (visible,nearest,top)
}
#[test]
fn wall_stretch_real_world_native(){
 crate::initialize_asset_runtime().unwrap();
 let caps=crate::m2::render::supported_capabilities();let mut passed=0;
 for side in [-1i8,1]{
  let p=(if side<0{4}else{2495},620);
  let mut m=Motion::default();let mut f=Probe::new();m.configure(0,TightFollow::default());m.set_enhanced(true);
  // Real ordinary approach, no mocked frame or forced wall pose. The mouse
  // walks to that monitor edge and stays still while the cat settles.
  for i in 0..72{let t=i as f64/60.;let x=if i<28{p.0-i32::from(side)*(28-i)*5}else{p.0};let _=tick(&mut m,&mut f,(x,p.1),t);}
  let origin=m.world_anchor().unwrap();let start=1.22;let base_id=m.last_fun_base().unwrap();
  let base=LiveRig::gait_pose(base_id).unwrap();
  assert!(!m.request_wall_action_at(start,p,side),"default-off action entered");
  m.set_fun_actions(true);
  assert!(m.request_wall_action_at(start,p,side),"natural explicit wall request rejected side {side} base_yaw {}",base[3]);
  let out=std::env::var_os("CHASEPAW_WALL_WORLD_DIR").map(|v|std::path::PathBuf::from(v).join(if side<0{"left"}else{"right"}));
  if let Some(d)=&out{std::fs::create_dir_all(d).unwrap();}
  let canvas=(if side<0{-80}else{2080},(origin.1-230.).floor()as i32);
  let duration=FunAction::WallScratch.duration();let count=(duration*60.).round()as u32;let mut rows=Vec::new();
  let mut first_anchor=None;let mut rear_start:[Option<(f64,f64)>;2]=[None,None];
  let mut max_rear_drift=0.0f64;let mut max_wall_gap=0.0f64;let mut max_reach=0.0f64;let mut max_floor_error=0.0f64;
  let mut min_hold_eye=usize::MAX;let mut wall_x:Option<f64>=None;let mut fail=None;let mut hashes=std::collections::BTreeSet::new();
  for i in 0..count{let t=start+i as f64/60.;let u=(t-start)/duration;let q=tick(&mut m,&mut f,p,t);
   let (visible,clear,top)=actual_metrics(&q,p);
   let Some(tr)=f.trace.as_ref().filter(|tr|Rc::ptr_eq(&tr.frame,&q.cat.frame))else{fail=Some(format!("canceled/no real wall frame sample={i} u={u:.4}; active={} visible={visible} clear={clear:.2} top={top:.2} goal={:?}",m.fun.is_some(),m.fun.and_then(|v|v.wall_goal)));break;};
   if !q.cat.transient||!visible||!clear.is_finite()||clear<11.9||top<43.||q.yarn.is_some(){fail=Some(format!("real display safety failed sample {i}: visible={visible} clear={clear:.3} top={top:.3}"));break;}
   let Some(goal)=m.fun.and_then(|v|v.wall_goal)else{fail=Some("missing actual fixed wall goal".to_string());break;};
   let wall=goal.0+(base[0]+f64::from(side)*fun_pose::WALL_PLANE_UNITS)*2.*tr.scale;
   if let Some(w)=wall_x{if (wall-w).abs()>0.001{fail=Some("wall plane drifted".into());break;}}else{wall_x=Some(wall);}
   let actual=crate::m2::eval::production_smoothed_from_index(tr.id,&caps,&tr.pose).unwrap();
   let actual_pose=crate::pose::pose_to_array(&actual.raw_pose);
   let mut proof=fun_pose::wall_pose::proof(&base,&actual_pose,&actual.spec,u,side);
   let a=(q.cat.x.round(),q.cat.y.round());
   if (fun_pose::wall_pose::APPROACH_END..=fun_pose::wall_pose::RESET_START).contains(&u){
    let initial=*first_anchor.get_or_insert(a);if initial!=a{fail=Some(format!("fixed support anchor drifted at {i}: {a:?} != {initial:?}"));break;}
   }
   for (j,leg) in proof["feet"].as_array_mut().unwrap().iter_mut().enumerate(){
    let fx=leg["projected"][0].as_f64().unwrap()*2.*tr.scale+a.0;let fy=leg["projected"][1].as_f64().unwrap()*2.*tr.scale+a.1;
    let supported=leg["floor"].as_bool().unwrap();let gripping=leg["wall"].as_bool().unwrap();
    leg["actual_world_projected"]=serde_json::json!([fx,fy]);
    let reach=leg["reach"].as_f64().unwrap();
    if supported||gripping{max_reach=max_reach.max(reach);}
    if gripping{max_wall_gap=max_wall_gap.max((fx-wall).abs());}
    if supported{
     max_floor_error=max_floor_error.max(leg["contact_error"].as_f64().unwrap());
     if j>=2{let initial=*rear_start[j-2].get_or_insert((fx,fy));max_rear_drift=max_rear_drift.max((fx-initial.0).hypot(fy-initial.1));}
    }
   }
   let eye=gold_eye_pixels(&q);if (0.46..=0.63).contains(&u){min_hold_eye=min_hold_eye.min(eye);}
   let hash=format!("{:x}",Sha256::digest(q.cat.frame.pixels.as_slice()));hashes.insert(hash.clone());
   let name=format!("{i:04}.png");if let Some(d)=&out{export(&q,canvas,&d.join(&name));}
   rows.push(serde_json::json!({"sample":i,"seconds":i as f64/60.,"png":name,"anchor":[q.cat.x,q.cat.y],"native_crop":[q.cat.frame.x,q.cat.frame.y,q.cat.frame.width,q.cat.frame.height],"world_origin":[canvas.0,canvas.1],"wall_x":wall,"true_pointer":[p.0,p.1],"screen":[0,0,2500,1200],"native_bgra_sha256":hash,"gold_eye_pixels":eye,"proof":proof}));
  }
  if let Some(d)=&out{std::fs::write(d.join("manifest.json"),serde_json::to_string_pretty(&rows).unwrap()).unwrap();}
  let inset=wall_x.map(|w|if side<0{w}else{2500.-w}).unwrap_or(f64::INFINITY);
  let natural_full=inset<=8.0&&fail.is_none()&&rows.len()==count as usize&&max_wall_gap<0.8&&max_rear_drift<0.20&&max_floor_error<0.30&&max_reach<=1.015&&hashes.len()>60&&min_hold_eye>=4;
  println!("WALL_NATIVE side={side} initial={origin:?} wall_x={wall_x:?} native_screen_edge_inset={inset:.3} fixed_anchor={first_anchor:?} samples={}/{} hashes={} contact_gap_px={max_wall_gap:.5} rear_world_drift_px={max_rear_drift:.5} floor_error={max_floor_error:.5} attached_reach={max_reach:.5} min_real_hold_eye_pixels={min_hold_eye} fail={fail:?} full={natural_full}",rows.len(),count,hashes.len());
  if natural_full{
   let q=tick(&mut m,&mut f,p,start+duration+1./60.);let (vis,clear,_)=actual_metrics(&q,p);
   assert!(m.fun.is_none()&&vis&&clear>=11.9,"wall ends with safe ordinary path");
   passed+=1;
  }
 }
 assert_eq!(passed,2,"both full native fixed-wall actions must satisfy the exact supports and safety");
}

// This does NOT call the production placement gate. It deliberately explores
// an internal fixed support within a research canvas, not a monitor border.
// Every native BGRA frame is an actual rig render; any difference between
// this art-only preview and the real world route is separately reported.
#[test]
fn wall_stretch_native_internal_preview(){
 crate::initialize_asset_runtime().unwrap();let caps=crate::m2::render::supported_capabilities();
 let Some(root)=std::env::var_os("CHASEPAW_WALL_WORLD_DIR")else{return;};
 let root=std::path::PathBuf::from(root);
 for side in [-1i8,1]{
  let id=crate::clip_index::sprite_id(0,crate::clip_index::Clip::NkIdle,f64::from(side)*PI/2.,0.5);
  let base=LiveRig::gait_pose(id).unwrap();let scale=0.39;
  let wall:f64=if side<0{105.}else{395.};let goal=wall-(base[0]+f64::from(side)*fun_pose::WALL_PLANE_UNITS)*2.*scale;
  let start=goal-f64::from(side)*38.;let floor=260.;
  let dir=root.join(if side<0{"art-left"}else{"art-right"});std::fs::create_dir_all(&dir).unwrap();
  let mut session=crate::rig_render::RenderSession::new().unwrap();let mut rows=Vec::new();
  let duration=FunAction::WallScratch.duration();let count=(duration*60.).round()as u32;let mut hold_eye=usize::MAX;
  for i in 0..=count{
   let t=i as f64/f64::from(count);let q=fun_pose::pose_on_wall(&base,0,t,side).unwrap();
   let actual=crate::m2::eval::production_smoothed_from_index(id,&caps,&q).unwrap();
   let proof=fun_pose::wall_pose::proof(&base,&crate::pose::pose_to_array(&actual.raw_pose),&actual.spec,t,side);
   let actual_frame=session.render_smoothed_gait(id,&q,scale).unwrap();
   let smooth=|v:f64|{let v=v.clamp(0.,1.);v*v*(3.-2.*v)};
   let x=start+(goal-start)*smooth(t/fun_pose::wall_pose::APPROACH_END)
    -f64::from(side)*12.*smooth((t-fun_pose::wall_pose::RESET_START)/(1.-fun_pose::wall_pose::RESET_START));
   let mut rgba=vec![0u8;500*440*4];
   let f=&actual_frame;let dx0=x.round()as i32+f.x;let dy0=floor as i32+f.y;
   let mut eye=0usize;
   for yy in 0..f.height as i32{for xx in 0..f.width as i32{
    let dx=dx0+xx;let dy=dy0+yy;let z=((yy*f.width as i32+xx)*4)as usize;let a=f.pixels[z+3];if a==0{continue;}
    assert!((0..500).contains(&dx)&&(0..440).contains(&dy),"internal canvas would clip actual native pixels");
    let k=((dy*500+dx)*4)as usize;
    for c in 0..3{rgba[k+c]=((f.pixels[z+2-c]as u32*255+a as u32/2)/a as u32).min(255)as u8;}rgba[k+3]=a;
    if a>=110&&rgba[k]>145&&rgba[k+1]>95&&rgba[k+2]<125&&i32::from(rgba[k])-i32::from(rgba[k+1])>13&&i32::from(rgba[k+1])-i32::from(rgba[k+2])>20{eye+=1;}
   }}
   if (0.46..=0.63).contains(&t){hold_eye=hold_eye.min(eye);}
   let name=format!("{i:04}.png");let file=std::fs::File::create(dir.join(&name)).unwrap();let mut enc=png::Encoder::new(file,500,440);enc.set_color(png::ColorType::Rgba);enc.set_depth(png::BitDepth::Eight);enc.write_header().unwrap().write_image_data(&rgba).unwrap();
   rows.push(serde_json::json!({"sample":i,"seconds":i as f64/60.,"png":name,"anchor":[x,floor],"native_crop":[f.x,f.y,f.width,f.height],"world_origin":[0,0],"wall_x":wall,"research_internal_wall":true,
    "native_bgra_sha256":format!("{:x}",Sha256::digest(&f.pixels)),"gold_eye_pixels":eye,"proof":proof}));
  }
  std::fs::write(dir.join("manifest.json"),serde_json::to_string_pretty(&rows).unwrap()).unwrap();
  println!("WALL_INTERNAL_ART side={side} actual_frames={} min_hold_native_eye={hold_eye} not_production_edge=true",rows.len());
 }
}
