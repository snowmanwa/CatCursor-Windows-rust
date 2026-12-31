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
fn main(){
 let pack=m2::embedded::embedded_pack().expect("verified pack");clip_index::initialize_runtime(&pack).unwrap();drop(pack);
 assert!(!m2::embedded::embedded_pack_is_loaded());let initial=m2::embedded::embedded_pack_load_count();
 let mut ledger=Vec::new();let mut samples=0usize;let mut sessions=0usize;let mut sha=Sha256::new();#[cfg(windows)] let mut crop_sha=Sha256::new();let started=Instant::now();use clip_index::Clip;
 for coat in 0..15u8{for kind in [Clip::Idle,Clip::Walk,Clip::Run,Clip::NkIdle,Clip::NkSlowWalk,Clip::NkLastStep]{
  let Some(meta)=kind.meta_for(coat)else{continue};
  for dir in [0,meta.dirs/3,meta.dirs-1]{let mut rig=rig_render::LiveRig::new();#[cfg(windows)] let mut native=rig_render::RenderSession::new().unwrap();sessions+=1;
   for frame in [0,meta.count/2,meta.count-1]{let id=((kind as u32)<<16)|((coat as u32)<<12)|(dir*meta.count+frame);
    let mut channels=rig_render::LiveRig::gait_pose(id).unwrap();channels[1]+=1.25;channels[3]+=0.137;channels[49]*=0.71;
    let draw=rig.smoothed_command_buffer(id,&channels,0.275).unwrap();if matches!(id,65536|65548|65559) {
 use std::io::Write;
 if let Some(p)=std::env::var_os("CC_DIAG_DIR") {
  let p=std::path::PathBuf::from(p);std::fs::create_dir_all(&p).unwrap();
  let mut f=std::io::BufWriter::new(std::fs::File::create(p.join(format!("trace-{id:08x}.bin"))).unwrap());
  f.write_all(b"CCDIAG01").unwrap();f.write_all(&id.to_le_bytes()).unwrap();f.write_all(&0.275f64.to_le_bytes()).unwrap();
  f.write_all(&(channels.len() as u32).to_le_bytes()).unwrap();for v in &channels {f.write_all(&v.to_bits().to_le_bytes()).unwrap();}
  f.write_all(&(draw.buf.len() as u32).to_le_bytes()).unwrap();for v in &draw.buf {f.write_all(&v.to_bits().to_le_bytes()).unwrap();}
  f.write_all(&(draw.images.len() as u32).to_le_bytes()).unwrap();for im in &draw.images {for v in [im.w as u32,im.h as u32,im.pixels.len() as u32] {f.write_all(&v.to_le_bytes()).unwrap();}for px in &im.pixels{f.write_all(&px.to_le_bytes()).unwrap();}}f.flush().unwrap();
 }
}let mut command_frame=Sha256::new();command_frame.update(id.to_le_bytes());command_frame.update((draw.buf.len()as u32).to_le_bytes());
    for v in draw.buf{command_frame.update(v.to_le_bytes());}command_frame.update((draw.images.len()as u32).to_le_bytes());
    for image in draw.images{command_frame.update((image.w as u32).to_le_bytes());command_frame.update((image.h as u32).to_le_bytes());command_frame.update((image.pixels.len()as u32).to_le_bytes());for p in image.pixels{command_frame.update(p.to_le_bytes());}}
    let command_digest=command_frame.finalize();sha.update(command_digest);
    #[cfg(windows)] let (crop_digest,xywh)={let f=native.render_smoothed_gait(id,&channels,0.275).unwrap();let mut h=Sha256::new();h.update(id.to_le_bytes());h.update(f.x.to_le_bytes());h.update(f.y.to_le_bytes());h.update(f.width.to_le_bytes());h.update(f.height.to_le_bytes());h.update((f.pixels.len()as u64).to_le_bytes());h.update(&f.pixels);let d=h.finalize();crop_sha.update(d);(Some(format!("{:x}",d)),Some((f.x,f.y,f.width,f.height)))};
    #[cfg(not(windows))] let (crop_digest,xywh):(Option<String>,Option<(i32,i32,u32,u32)>)=(None,None);
    ledger.push(serde_json::json!({"coat":coat,"kind":kind as u32,"direction":dir,"frame":frame,"id":id,"apiScale":0.275,"commandsSha256":format!("{:x}",command_digest),"cropSha256":crop_digest,"cropXYWH":xywh}));
    samples+=1;
   }drop(rig);#[cfg(windows)] drop(native);assert!(!m2::embedded::embedded_pack_is_loaded());
  }
 }}let elapsed=started.elapsed().as_secs_f64()*1000.;let added=m2::embedded::embedded_pack_load_count()-initial;
 #[cfg(windows)] let crop=Some(format!("{:x}",crop_sha.finalize()));
 #[cfg(not(windows))] let crop:Option<String>=None;
 println!("{}",serde_json::json!({"sessions":sessions,"samples":samples,"rows":ledger,"sha256":format!("{:x}",sha.finalize()),"cropSha256":crop,"newPackLoads":added,"elapsedMs":elapsed,"perFrameMs":elapsed/samples as f64,"packLoadedAfter":m2::embedded::embedded_pack_is_loaded()}));
}
