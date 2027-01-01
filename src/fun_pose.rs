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
   let crouch=bell(t,0.,0.27,0.43);
   let air=bell(t,0.34,0.55,0.75);
   let land=bell(t,0.72,0.81,0.98);
   q[1]+=16.*s*air;q[4]+=0.16*air-0.09*crouch;
   q[7]*=1.-0.13*crouch-0.15*land+0.08*air;
   q[9]-=10.*s*crouch+7.*s*land;q[13]-=12.*s*crouch+10.*s*land;
   q[17]-=14.*s*crouch+10.*s*land;q[18]+=6.*s*crouch+11.*s*air;
   q[14]+=5.*s*air;
   for i in [26,30]{q[i+1]+=3.*s*air;q[i+2]+=13.*s*air-4.*s*crouch;q[i+3]+=0.18*crouch;}
   for i in [34,38]{q[i+1]+=2.*s*air;q[i+2]-=11.*s*air-5.*s*crouch;q[i+3]+=0.26*crouch;}
   q[42]-=0.3*crouch;q[44]+=0.36*air;q[50]+=0.30*crouch;q[59]*=1.-0.16*air;
  }
  Action::Groom=>{
   let up=smooth(t/0.18)*smooth((1.-t)/0.18);
   let lick=(0.5-0.5*((t-0.18)*TAU*3.5).cos())*up;
   q[13]-=3.5*s*up;q[17]-=16.*s*up+1.8*s*lick;
   q[16]-=5.*s*up;q[18]+=2.*s*up;
   q[19]-=0.23*up;q[20]+=0.32*up;q[21]-=0.30*up;
   q[26]+=2.*s*up;q[27]+=17.*s*up+3.*s*lick;q[28]+=6.*s*up+2.*s*lick;q[29]+=0.50*up;
   q[49]*=1.-0.82*up;q[55]=(q[55]+0.46*lick).clamp(0.,1.);
   q[43]+=0.25*up;q[46]+=0.1*up;q[47]+=TAU*t*up;
  }
  Action::TailChase=>{
   let a=smooth(t/0.13)*smooth((1.-t)/0.13);
   // One whole turn, zero speed and no visible discontinuity at endpoints.
   q[3]+=TAU*smooth(t);
   q[19]+=1.45*a;q[20]+=0.08*a;q[21]-=0.18*a;
   q[5]+=0.15*a;q[11]+=0.12*a;q[15]-=0.12*a;
   q[42]-=0.15*a;q[43]+=0.82*a;q[44]+=0.12*a;q[45]+=0.88*a;q[46]+=0.15*a;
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
   for frame in 0..24{
    let progress=frame as f64/23.;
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
    index.push(serde_json::json!({"action":action.key(),"frame":frame,"progress":progress,"duration_seconds":action.duration(),"id":id,"crop":[actual.x,actual.y,actual.width as i32,actual.height as i32],"bgra_sha256":sha,"png":name}));
   }
  }
  std::fs::write(dir.join("manifest.json"),serde_json::to_string_pretty(&index).unwrap()).unwrap();
 }
}
