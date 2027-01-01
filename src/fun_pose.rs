//! Optional ChasePaw original procedural actions on the verified pose rig.
//! Asset bytes, canonical clips and their baked cache identities are unchanged.
//! The action channels are transient: never write them into sprite-ID caches.
use std::f64::consts::TAU;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Action { Pounce, Groom, TailChase, WallScratch }
impl Action {
 pub const ALL:[Self;4]=[Self::Pounce,Self::Groom,Self::TailChase,Self::WallScratch];
 pub fn key(self)->&'static str { match self{Self::Pounce=>"pounce",Self::Groom=>"groom",Self::TailChase=>"tail-chase",Self::WallScratch=>"wall-scratch"} }
 pub fn duration(self)->f64 {match self{Self::Pounce=>0.95,Self::Groom=>2.8,Self::TailChase=>2.25,Self::WallScratch=>1.85}}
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
  Action::Pounce=>{
   // Body prepares before the host's actual world-anchor advance. The
   // squashed shoulders, loaded rear legs, extended airborne body and landing
   // absorption are independent of the real forward Motion trajectory.
   let crouch=smooth(t/0.13)*smooth((0.30-t)/0.09);
   let air=bell(t,0.23,0.44,0.68);
   let landing=bell(t,0.63,0.74,0.95);
   let push=bell(t,0.21,0.32,0.46);
   q[1]+=17.*s*air;q[4]-=0.08*crouch+0.17*push;q[4]+=0.20*landing;
   q[7]*=1.-0.23*crouch-0.18*landing+0.07*air;
   q[9]-=4.*s*crouch+4.*s*landing;q[13]-=17.*s*crouch+12.*s*landing;
   q[10]-=8.*s*air;q[14]+=9.*s*air;
   q[17]-=18.*s*crouch+10.*s*landing;q[18]+=3.*s*crouch+12.*s*air;
   for i in [26,30]{q[i+1]+=3.*s*air;q[i+2]+=17.*s*air+4.*s*crouch+5.*s*landing;q[i+3]+=0.26*crouch+0.18*landing;}
   for i in [34,38]{q[i+1]+=1.5*s*air;q[i+2]-=15.*s*air-8.*s*crouch;q[i+3]+=0.46*crouch;}
   q[42]-=0.48*crouch;q[44]+=0.42*air;q[50]+=0.30*crouch;q[59]*=1.-0.19*air;
  }
  Action::Groom=>return Some(groom_pose(base,coat,t)),
  Action::TailChase=>{
   let a=smooth(t/0.13)*smooth((1.-t)/0.13);
   // One whole turn, zero speed and no visible discontinuity at endpoints.
   q[3]+=TAU*smooth(t);
   q[19]+=1.45*a;q[20]+=0.08*a;q[21]-=0.18*a;
   q[5]+=0.15*a;q[11]+=0.12*a;q[15]-=0.12*a;
   q[42]-=0.76*a;q[43]-=0.95*a;q[44]+=0.37*a;q[45]-=1.35*a;q[46]+=0.15*a;
   let phi=t*TAU*3.0;
   for (j,i) in [26,30,34,38].into_iter().enumerate(){let u=phi+if j==0||j==3{0.}else{std::f64::consts::PI};q[i+1]+=5.*s*a*u.sin().max(0.);q[i+2]+=5.*s*a*u.cos();q[i+3]+=0.16*a*u.sin().max(0.);}
   q[50]+=0.18*a;q[53]=(q[53]+0.1*a).clamp(0.,1.);
  }
  Action::WallScratch=>{
   let lift=smooth(t/0.26)*smooth((1.-t)/0.22);
   let stroke=t*TAU*3.0;
   q[4]-=0.28*lift;q[9]-=1.5*s*lift;
   q[13]+=10.*s*lift;q[14]-=3.*s*lift;q[17]+=9.*s*lift;q[18]+=3.*s*lift;
   for (i,sign) in [(26,1.),(30,-1.)]{let reach=0.5+0.5*sign*stroke.sin();q[i+1]+=(19.+5.*reach)*s*lift;q[i+2]+=(9.+3.*reach)*s*lift;q[i+3]+=(0.20+0.36*(1.-reach))*lift;}
   q[42]+=0.18*lift;q[43]+=0.15*stroke.cos()*lift;
   q[50]+=0.1*lift;
  }
 }
 Some(q)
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
fn groom_coordinates(t:f64,mouth:f64)->(f64,f64,&'static str){
 // Lower edge of the actual pink tongue in rig_draw::drawFace; remains
 // visible above the paw. Later strokes across the right cheek, mouth shut.
 let wipe=bell(t,0.57,0.75,0.84);
 let u=-1.2-11.*wipe;
 let v=(3.2-13.1*mouth)*(1.-wipe)+7.6*wipe;
 let phase=if (0.25..=0.55).contains(&t){"lick-contact"}else if (0.62..=0.81).contains(&t){"cheek-wipe"}else{"approach-release"};
 (u,v,phase)
}
fn groom_pose(base:&[f64;70],coat:u8,t:f64)->[f64;70]{
 let mut q=*base;
 let spec=crate::animals_gen::skin_at(coat as usize).expect("certified standard cat").spec;
 let body=smooth(t/0.18)*smooth((1.-t)/0.19);
 let raise=smooth(t/0.22)*smooth((1.-t)/0.15);
 let lick_window=smooth((t-0.18)/0.07)*smooth((0.61-t)/0.06);
 let tongue=0.45+0.12*(0.5-0.5*((t-0.25)*TAU*4.0).cos());
 let s=(base[13]/29.5).clamp(0.75,1.25);
 // Turn naturally toward view/near forepaw before licking, then return
 // through the shortest equivalent yaw. No global cursor or camera changes.
 let delta=(0.20-base[3]+std::f64::consts::PI).rem_euclid(TAU)-std::f64::consts::PI;
 q[3]+=delta*body;
 q[13]-=3.5*s*body;q[17]-=20.*s*body;q[16]-=3.*s*body;q[18]-=6.*s*body;
 q[19]-=0.18*body;q[20]+=0.60*body;q[21]+=0.12*body;
 q[49]*=1.-0.82*body;q[55]=(base[55]*(1.-body)+tongue*lick_window).clamp(0.,1.);
 q[43]+=0.12*body;q[47]+=TAU*t*0.3*body;
 let mut p=crate::pose::Pose::default();crate::pose::array_to_pose(&q,&mut p);
 // Near, negative-X front leg for the chosen frontal quarter-view.
 let old=p.legFR;p.legFR.curl=(old.curl+0.38*body).clamp(0.,1.);
 // Solve actual articulated paw position, iterating corrected input goal.
 // Each residual is measured against the solved foot ellipsoid support.
 let (u,v,_)=groom_coordinates(t,q[55].max(0.45));
 let sk=re::solveSkeleton(&p,&spec,None);
 let (point,n)=face_surface(&sk,&spec,u,v);
 let initial=point+foot_support(&sk,&sk.legFR,&spec,n)+n*0.20;
 let guess=inverse_vector(&sk.F,initial-sk.F.pt(v3(0.,0.,0.)));
 p.legFR.x=guess.x;p.legFR.y=guess.y-4.6;p.legFR.z=guess.z;
 for _ in 0..8{
  let solved=re::solveSkeleton(&p,&spec,None);
  let target=point+foot_support(&solved,&solved.legFR,&spec,n)+n*0.20;
  let residual=target-solved.legFR.foot;
  if len3(residual)<0.015{break}
  let d=inverse_vector(&solved.F,residual);
  p.legFR.x=(p.legFR.x+d.x*0.82).clamp(-34.,15.);
  p.legFR.y=(p.legFR.y+d.y*0.82).clamp(-1.,48.);
  p.legFR.z=(p.legFR.z+d.z*0.82).clamp(-6.,65.);
 }
 q[30]=old.x+(p.legFR.x-old.x)*raise;q[31]=old.y+(p.legFR.y-old.y)*raise;
 q[32]=old.z+(p.legFR.z-old.z)*raise;q[33]=old.curl+(p.legFR.curl-old.curl)*raise;
 q
}
#[cfg(test)]
fn groom_contact(q:&[f64;70],spec:&AnimalSpec,t:f64)->serde_json::Value{
 let mut p=crate::pose::Pose::default();crate::pose::array_to_pose(q,&mut p);
 let sk=re::solveSkeleton(&p,spec,None);let (u,v,phase)=groom_coordinates(t,q[55].max(0.45));
 let (point,n)=face_surface(&sk,spec,u,v);
 let contact=sk.legFR.foot-foot_support(&sk,&sk.legFR,spec,n);
 let delta=contact-point;let a=re::project(point);let b=re::project(contact);
 let reach=len3(sk.legFR.paw-sk.legFR.hip)/((spec.upper+spec.fore)*sk.F.kx.max(sk.F.sq));
 serde_json::json!({"phase":phase,"tongue_or_cheek":[point.x,point.y,point.z],"paw_surface":[contact.x,contact.y,contact.z],"paw_center":[sk.legFR.foot.x,sk.legFR.foot.y,sk.legFR.foot.z],"gap":len3(delta),"tangent_plane_clearance":dot(delta,n),"projected_gap":(a.x-b.x).hypot(a.y-b.y),"surface_visibility":n.y*re::SE+n.z*re::CE,"leg_reach_ratio":reach})
}

#[cfg(test)] mod tests{
 use super::*;
 #[test] fn action_curves_neutral_bounded_and_opt_in(){
  crate::initialize_asset_runtime().unwrap();
  use crate::{clip_index::{self,Clip},rig_render::LiveRig};
  let id=clip_index::sprite_id(0,Clip::NkIdle,0.55,0.);
  let base=LiveRig::gait_pose(id).unwrap();
  for action in Action::ALL{
   assert_eq!(pose(&base,0,action,0.).unwrap().map(f64::to_bits),base.map(f64::to_bits));
   assert_eq!(pose(&base,0,action,1.).unwrap().map(f64::to_bits),base.map(f64::to_bits));
   assert!(pose(&base,1,action,0.5).is_none());
   assert!(pose(&base,0,action,f64::NAN).is_none());
   let mut rig=LiveRig::new();
   let neutral=rig.smoothed_command_buffer(id,&base,1.).unwrap();
   for i in 1..32{
    let q=pose(&base,0,action,i as f64/32.).unwrap();
    assert!(q.iter().all(|v|v.is_finite()));
    assert_ne!(rig.smoothed_command_buffer(id,&q,1.).unwrap().buf,neutral.buf,"{} sample {i}",action.key());
   }
  }
 }
 #[test] fn groom_actual_muzzle_contact_has_no_tangent_plane_penetration(){
  crate::initialize_asset_runtime().unwrap();
  for yaw in [-2.8,-0.85,0.,0.85,2.6]{
   let id=crate::clip_index::sprite_id(0,crate::clip_index::Clip::NkIdle,yaw,0.5);
   let base=crate::rig_render::LiveRig::gait_pose(id).unwrap();
   let caps=crate::m2::render::supported_capabilities();
   for i in 13..=26{
    let t=i as f64/47.;let a=pose(&base,0,Action::Groom,t).unwrap();
    let actual=crate::m2::eval::production_smoothed_from_index(id,&caps,&a).unwrap();
    let proof=groom_contact(&crate::pose::pose_to_array(&actual.raw_pose),&actual.spec,t);
    let number=|key:&str|proof[key].as_f64().unwrap();
    assert!(number("gap")<0.8 && number("tangent_plane_clearance")>=-0.1 && number("projected_gap")<0.8 && number("leg_reach_ratio")<1.25 && number("surface_visibility")>0.10,"yaw {yaw} sample {i} {proof}");
   }
  }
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
   let count=if matches!(action,Action::Groom|Action::Pounce){48}else{24};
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
    if action==Action::Groom{let caps=crate::m2::render::supported_capabilities();let sample=crate::m2::eval::production_smoothed_from_index(id,&caps,&channels).unwrap();item["groom_contact"]=groom_contact(&crate::pose::pose_to_array(&sample.raw_pose),&sample.spec,progress);}
    index.push(item);
   }
  }
  std::fs::write(dir.join("manifest.json"),serde_json::to_string_pretty(&index).unwrap()).unwrap();
 }
}
