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

#[cfg(test)] mod cp_groom_geometry{use super::*;use crate::motion::cp_qa_helpers::coat;
 #[test] fn groom_actual_muzzle_contact_has_no_tangent_plane_penetration(){
  crate::initialize_asset_runtime().unwrap();
  for yaw in [-2.8,-0.85,0.,0.85,2.6]{
   let id=crate::clip_index::sprite_id(coat(),crate::clip_index::Clip::NkIdle,yaw,0.5);
   let base=crate::rig_render::LiveRig::gait_pose(id).unwrap();
   let caps=crate::m2::render::supported_capabilities();
   let mut lick=[0usize;2];let mut wipe=[0usize;2];let mut eye=[0usize;2];let mut support0:Option<[[f64;3];3]>=None;
   let mut pelvis0:Option<[f64;3]>=None;let mut max_ground=0.0f64;let mut max_drift=0.0f64;
   let mut max_reach=0.0f64;let mut mouth_front=[0usize;2];
   let visible_view=yaw.abs()<=1.15;
   for i in 0..120{
    let t=i as f64/119.;let a=pose(&base,coat(),Action::Groom,t).unwrap();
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
  let id=crate::clip_index::sprite_id(coat(),crate::clip_index::Clip::NkIdle,0.85,0.5);
  let base=crate::rig_render::LiveRig::gait_pose(id).unwrap();
  let caps=crate::m2::render::supported_capabilities();
  let mut session=crate::rig_render::RenderSession::new().unwrap();let mut visible=[0;2];let mut counts=[vec![],vec![]];
  for i in 0..120{let t=i as f64/119.;let q=pose(&base,coat(),Action::Groom,t).unwrap();let sample=crate::m2::eval::production_smoothed_from_index(id,&caps,&q).unwrap();let proof=groom_contact(&crate::pose::pose_to_array(&sample.raw_pose),&sample.spec,t);
   if proof["phase"].as_str()!=Some("lick-contact"){continue}
   let cycle=proof["cycle"].as_u64().unwrap()as usize;let frame=session.render_smoothed_gait(id,&q,1.).unwrap();let n=tongue_pixels(&frame,&proof,1.);counts[cycle].push(n);if n>1{visible[cycle]+=1;}
  }
  println!("Actual native seated lick cycles: {counts:?}");assert!(visible.into_iter().all(|v|v>=5),"tongue occluded during one lick beat: {counts:?}");
 }
}
