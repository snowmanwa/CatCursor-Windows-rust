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
fn cpu_ticks()->u64 {
 let s=std::fs::read_to_string("/proc/self/stat").unwrap();
 let t=s.rsplit_once(')').unwrap().1.split_whitespace().collect::<Vec<_>>();
 t[11].parse::<u64>().unwrap()+t[12].parse::<u64>().unwrap()
}
fn main(){
 let pack=m2::embedded::embedded_pack().unwrap();
 clip_index::initialize_runtime(&pack).unwrap();
 let mut sha=Sha256::new();
 let initial=m2::embedded::embedded_pack_load_count();
 let mut rig=rig_render::LiveRig::new();
 let mut ids=Vec::new();
 for coat in 0..15u8 {for kind in 0..68u32 {
  if matches!(kind,16|17){continue;}
  let Some(c)=clip_index::Clip::from_kind(kind) else {continue};
  let Some(meta)=c.meta_for(coat) else{continue};
  if meta.count==0||meta.dirs==0{continue;}
  for dir in [0,meta.dirs-1] {for frame in [0,meta.count/2,meta.count-1] {
   ids.push((kind<<16)|((coat as u32)<<12)|(dir*meta.count+frame));
  }}
 }}
 ids.sort_unstable();ids.dedup();
 let tick0=cpu_ticks();let start=Instant::now();
 for &id in &ids {
  let draw=rig.command_buffer(id,0.275).unwrap();
  sha.update(id.to_le_bytes());sha.update((draw.buf.len() as u32).to_le_bytes());for v in draw.buf {sha.update(v.to_le_bytes());}
  sha.update((draw.images.len() as u32).to_le_bytes());for image in draw.images {sha.update((image.w as u32).to_le_bytes());sha.update((image.h as u32).to_le_bytes());sha.update((image.pixels.len() as u32).to_le_bytes());for p in image.pixels {sha.update(p.to_le_bytes());}}
 }
 let ms=start.elapsed().as_secs_f64()*1000.;let ticks=cpu_ticks()-tick0;
 println!("{}",serde_json::json!({"samples":ids.len(),"sha256":format!("{:x}",sha.finalize()),"newPackLoads":m2::embedded::embedded_pack_load_count()-initial,"elapsedMs":ms,"cpuTicks":ticks}));
}
