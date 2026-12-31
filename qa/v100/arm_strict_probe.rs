#![allow(dead_code,non_snake_case)]
#[path="../src/draw_sink.rs"]mod draw_sink;
#[path="../src/pose.rs"]mod pose;
#[path="../src/rig_engine.rs"]mod rig_engine;
#[path="../src/rig_draw.rs"]mod rig_draw;
#[path="../src/standard_paint.rs"]mod standard_paint;
#[path="../src/animals_gen.rs"]mod animals_gen;
#[path="../src/animal_hooks.rs"]mod animal_hooks;
#[path="../src/species_hooks.rs"]mod species_hooks;
#[path="../src/panda_hooks.rs"]mod panda_hooks;
#[path="../src/dog_exact.rs"]mod dog_exact;
#[path="../src/retriever_exact.rs"]mod retriever_exact;
#[path="../src/small_exact.rs"]mod small_exact;
#[path="../src/clip_index.rs"]mod clip_index;
#[path="../src/m2/mod.rs"] mod m2;
#[path="../src/yarn_draw.rs"]mod yarn_draw;
#[path="../src/rig_render.rs"]mod rig_render;
#[cfg(windows)] #[path="../src/render.rs"] mod render;
#[cfg(windows)] #[path="../src/d2d.rs"] mod d2d;
use sha2::{Digest,Sha256};use std::time::Instant;

fn typed_decoder_digest(id:u32,draw:&draw_sink::DrawSink)->String{
 fn uint(x:f64)->u32{assert!(x.is_finite()&&x>=0.&&x<=u32::MAX as f64&&x.fract()==0.,"invalid exact u32 operand");x as u32}
 fn take(v:&[f64],p:&mut usize)->f64{let x=v[*p];*p+=1;x}
 fn arg(h:&mut Sha256,v:&[f64],p:&mut usize,t:u8)->u32{let x=take(v,p);if t==b'u'{let n=uint(x);h.update(n.to_le_bytes());n}else{assert!(t==b'f'&&x.is_finite());let f=x as f32;assert!(f.is_finite());h.update(f.to_bits().to_le_bytes());0}}
 let mut h=Sha256::new();h.update(b"CC-D2D-TYPED-01");h.update(id.to_le_bytes());h.update((draw.buf.len()as u32).to_le_bytes());
 let mut p=0usize;let v=&draw.buf;
 while p<v.len(){
  let op=arg(&mut h,v,&mut p,b'u');let fmt:&[u8]=match op{1|2|7|12=>b"",3|5|8|9=>b"ff",4=>b"f",6|11|13=>b"ffffff",10=>b"ffff",14=>b"ufu",15=>b"uffuu",16=>b"uffff",17=>b"u",18=>b"ufffff",19=>b"ufffffffffu",20=>b"ufffffffffffu",_=>panic!("unknown opcode {op}")};
  let mut last=0;for &t in fmt{last=arg(&mut h,v,&mut p,t);}
  if op==19||op==20{assert!((1..=4096).contains(&last));for _ in 0..last{arg(&mut h,v,&mut p,b'f');arg(&mut h,v,&mut p,b'u');}}
 }
 assert_eq!(p,v.len());
 h.update((draw.images.len()as u32).to_le_bytes());
 for im in &draw.images{assert!(im.w>0&&im.h>0&&im.pixels.len()==im.w as usize*im.h as usize);for n in [im.w as u32,im.h as u32,im.pixels.len()as u32]{h.update(n.to_le_bytes());}for px in &im.pixels{h.update(px.to_le_bytes());}}
 format!("{:x}",h.finalize())
}

fn main(){
 let pack=m2::embedded::embedded_pack().expect("verified pack");clip_index::initialize_runtime(&pack).unwrap();drop(pack);
 assert!(!m2::embedded::embedded_pack_is_loaded());let initial=m2::embedded::embedded_pack_load_count();
 let mut ledger=Vec::new();let mut samples=0usize;let mut sessions=0usize;let mut sha=Sha256::new();#[cfg(windows)] let mut crop_sha=Sha256::new();let started=Instant::now();use clip_index::Clip;
 for coat in 0..15u8{for kind in [Clip::Idle,Clip::Walk,Clip::Run,Clip::NkIdle,Clip::NkSlowWalk,Clip::NkLastStep]{
  let Some(meta)=kind.meta_for(coat)else{continue};
  for dir in [0,meta.dirs/3,meta.dirs-1]{let mut rig=rig_render::LiveRig::new();#[cfg(windows)] let mut native=rig_render::RenderSession::new().unwrap();sessions+=1;
   for frame in [0,meta.count/2,meta.count-1]{let id=((kind as u32)<<16)|((coat as u32)<<12)|(dir*meta.count+frame);
    let mut channels=rig_render::LiveRig::gait_pose(id).unwrap();channels[1]+=1.25;channels[3]+=0.137;channels[49]*=0.71;
    let draw=rig.smoothed_command_buffer(id,&channels,0.275).unwrap();let typed=typed_decoder_digest(id,&draw);let mut command_frame=Sha256::new();command_frame.update(id.to_le_bytes());command_frame.update((draw.buf.len()as u32).to_le_bytes());
    for v in draw.buf{command_frame.update(v.to_le_bytes());}command_frame.update((draw.images.len()as u32).to_le_bytes());
    for image in draw.images{command_frame.update((image.w as u32).to_le_bytes());command_frame.update((image.h as u32).to_le_bytes());command_frame.update((image.pixels.len()as u32).to_le_bytes());for p in image.pixels{command_frame.update(p.to_le_bytes());}}
    let command_digest=command_frame.finalize();sha.update(command_digest);
    #[cfg(windows)] let (crop_digest,xywh)={let f=native.render_smoothed_gait(id,&channels,0.275).unwrap();let mut h=Sha256::new();h.update(id.to_le_bytes());h.update(f.x.to_le_bytes());h.update(f.y.to_le_bytes());h.update(f.width.to_le_bytes());h.update(f.height.to_le_bytes());h.update((f.pixels.len()as u64).to_le_bytes());h.update(&f.pixels);let d=h.finalize();crop_sha.update(d);(Some(format!("{:x}",d)),Some((f.x,f.y,f.width,f.height)))};
    #[cfg(not(windows))] let (crop_digest,xywh):(Option<String>,Option<(i32,i32,u32,u32)>)=(None,None);
    ledger.push(serde_json::json!({"coat":coat,"kind":kind as u32,"direction":dir,"frame":frame,"id":id,"apiScale":0.275,"commandsSha256":format!("{:x}",command_digest),"typedD2dSha256":typed,"cropSha256":crop_digest,"cropXYWH":xywh}));
    samples+=1;
   }drop(rig);#[cfg(windows)] drop(native);assert!(!m2::embedded::embedded_pack_is_loaded());
  }
 }}let elapsed=started.elapsed().as_secs_f64()*1000.;let added=m2::embedded::embedded_pack_load_count()-initial;
 #[cfg(windows)] let crop=Some(format!("{:x}",crop_sha.finalize()));
 #[cfg(not(windows))] let crop:Option<String>=None;
 println!("{}",serde_json::json!({"sessions":sessions,"samples":samples,"rows":ledger,"sha256":format!("{:x}",sha.finalize()),"cropSha256":crop,"newPackLoads":added,"elapsedMs":elapsed,"perFrameMs":elapsed/samples as f64,"packLoadedAfter":m2::embedded::embedded_pack_is_loaded()}));
}
