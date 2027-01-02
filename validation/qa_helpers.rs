use super::*;
use sha2::{Digest,Sha256};
pub(crate) fn coat()->u8{std::env::var("CHASEPAW_QA_COAT").unwrap().parse().unwrap()}
pub(crate) fn record(q:&Step,name:&str){
 let root=std::path::PathBuf::from(std::env::var_os("CP_PROOF").unwrap());let f=&q.cat.frame;let k=coat();
 assert_eq!(crate::rig_render::LiveRig::draw_params(q.cat.id,q.cat.scale).unwrap().1,k,"wrong native skin/sprite id");
 let px=f.pixels.as_slice();let opaque=px.chunks_exact(4).filter(|p|p[3]>190).count();let ginger=px.chunks_exact(4).filter(|p|p[3]>190 && p[2]>120 && i16::from(p[2])-i16::from(p[0])>65 && i16::from(p[2])-i16::from(p[1])>12).count();let dark=px.chunks_exact(4).filter(|p|p[3]>190 && p[0]<90 && p[1]<90 && p[2]<90).count();
 assert!(opaque>80);println!("REAL_RIG coat={k} action={name} actual_sprite_id={} opaque={opaque} ginger={ginger} dark={dark}",q.cat.id);
 let mut raw=Vec::with_capacity(px.len());for v in px.chunks_exact(4){let a=u32::from(v[3]);for c in [2,1,0]{raw.push(if a==0{0}else{((u32::from(v[c])*255+a/2)/a).min(255)as u8})} raw.push(v[3])}
 let path=root.join(format!("coat-{k}-{name}"));let out=std::fs::File::create(path.with_extension("png")).unwrap();let mut enc=png::Encoder::new(out,f.width as u32,f.height as u32);enc.set_color(png::ColorType::Rgba);enc.set_depth(png::BitDepth::Eight);enc.write_header().unwrap().write_image_data(&raw).unwrap();
 let j=serde_json::json!({"coat":k,"action":name,"frame_id":q.cat.id,"opaque":opaque,"ginger":ginger,"dark":dark,"bgra":format!("{:x}",Sha256::digest(px)),"crop":[f.x,f.y,f.width as i32,f.height as i32]});std::fs::write(path.with_extension("json"),j.to_string()).unwrap();
}
#[test]fn actual_supported_coats_and_default_gate(){
 crate::initialize_asset_runtime().unwrap();
 assert_eq!(crate::fun_pose::Action::TailChase.duration(),3.);
 for k in 0..15u8{let mut m=Motion::default();let mut cache=crate::cache::FrameCache::new();m.configure(k,TightFollow::default());let s=Screen{key:1,left:0,top:0,right:2000,bottom:1100,dpi:1.};let p=(1000,550);
 for i in 0..60{let q=m.tick_with_screens(p,i as f64/60.,1./60.,s,s,k,78,100,false,&mut ReuseSettled{supply:&mut cache,settled:None}).unwrap();m.confirm_presented();assert!(q.cat.frame.pixels.iter().any(|v|*v!=0));if k==1 && i==59 {assert_eq!(crate::rig_render::LiveRig::draw_params(q.cat.id,q.cat.scale).unwrap().1,1);let warm=q.cat.frame.pixels.chunks_exact(4).filter(|v|v[3]>190&&v[2]>120&&i16::from(v[2])-i16::from(v[0])>65).count();assert!(warm>12,"orange fallback missing coat paint");println!("ORANGE_FALLBACK ordinary native opaque warm-color pixels={warm}");}}
 let allow=crate::fun_pose::supported(k);assert_eq!(allow,k==0,"verified coat eligibility");
 for action in crate::fun_pose::Action::ALL{assert!(!m.request_fun_action_at(action,1.,p));}
 if !allow{m.set_fun_actions(true);for action in crate::fun_pose::Action::ALL{assert!(!m.request_fun_action_at(action,1.,p));}assert!(m.fun.is_none());}
 }
}
#[test]fn drag_disable_cursor_movement_cancel_first_step(){
 crate::initialize_asset_runtime().unwrap();let s=Screen{key:1,left:0,top:0,right:2500,bottom:1200,dpi:1.};let p=(900,550);
 for trigger in 0..3{let k=coat();let mut m=Motion::default();let mut f=crate::cache::FrameCache::new();m.configure(k,TightFollow::default());m.set_fun_actions(true);
 for i in 0..60{let _=m.tick_with_screens(p,i as f64/60.,1./60.,s,s,k,78,100,false,&mut ReuseSettled{supply:&mut f,settled:None}).unwrap();m.confirm_presented();}
 assert!(m.request_fun_action_at(crate::fun_pose::Action::Groom,1.,p));let v=m.tick_with_screens(p,1.12,1./60.,s,s,k,78,100,false,&mut ReuseSettled{supply:&mut f,settled:None}).unwrap();m.confirm_presented();assert!(v.cat.transient&&m.fun.is_some());
 let mut pt=p;match trigger{0=>{m.set_drag(true,1.13);assert!(m.fun.is_none());},1=>{m.set_fun_actions(false);assert!(m.fun.is_none());},_=>pt.0+=20}
 let q=m.tick_with_screens(pt,1.14,1./60.,s,s,k,78,100,false,&mut ReuseSettled{supply:&mut f,settled:None}).unwrap();m.confirm_presented();assert!(m.fun.is_none());if trigger==0{assert!(q.yarn.is_some())}
 }
}

#[test]fn transient_groom_never_aliases_canonical_frame_on_demand(){
 crate::initialize_asset_runtime().unwrap();let k=coat();let id=crate::clip_index::sprite_id(k,Clip::NkIdle,0.85,0.5);let scale=0.39;
 for demand in [false,true]{let mut c=crate::cache::FrameCache::new();c.set_on_demand(demand);c.set_target(k,scale);
 let before=MotionFrames::frame(&mut c,id,scale).unwrap();let digest=Sha256::digest(&before.pixels);let base=crate::rig_render::LiveRig::gait_pose(id).unwrap();let mut changed=false;
 for j in [22,31,45,55,68,75]{let pose=crate::fun_pose::pose(&base,k,crate::fun_pose::Action::Groom,j as f64/100.).unwrap();
 let transient=MotionFrames::smoothed_frame(&mut c,id,&pose,scale).unwrap();changed|=Sha256::digest(&transient.pixels)!=digest;}
 let unchanged=MotionFrames::frame(&mut c,id,scale).unwrap();assert!(changed);assert_eq!(Sha256::digest(&unchanged.pixels),digest,"transient contaminated canonical sprite-id cache");assert_eq!((unchanged.x,unchanged.y,unchanged.width,unchanged.height),(before.x,before.y,before.width,before.height));println!("CANONICAL_CACHE demand={demand} verified original BGRA and crop after six transient poses");}
}
