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

use sha2::{Digest,Sha256};
use std::time::Instant;
fn main(){
 let pack=m2::embedded::embedded_pack().expect("embedded pack");clip_index::initialize_runtime(&pack).unwrap();
 let mut cases=Vec::new();
 for coat in 0..15u8 {
    for kind in clip_index::ALL_CLIPS {
      let Some(meta)=kind.meta_for(coat)else{continue};
      if coat!=0&&matches!(kind,clip_index::Clip::Ball|clip_index::Clip::BallFlip){continue}
      for (dir,fr,scale) in [(0,0,0.275),(meta.dirs/3,meta.count/2,0.39),(meta.dirs-1,meta.count-1,0.58)]{
        cases.push(((kind as u32)<<16|((coat as u32)<<12)|dir*meta.count+fr,scale,false));
      }
      if clip_index::is_stable_gait(kind as u32) {
        cases.push(((kind as u32)<<16|((coat as u32)<<12)|(meta.dirs/3)*meta.count+meta.count/2,0.39,true));
      }
    }
 }
 let mut rig=rig_render::LiveRig::new();let mut sink=draw_sink::DrawSink::new();
 let rounds=std::env::args().nth(1).and_then(|s|s.parse::<usize>().ok()).unwrap_or(1);
 rig.command_buffer(cases[0].0,0.275).unwrap();
 for round in 0..rounds {
  let mut timings=[0f64;15];let mut draws=[0usize;15];
  let mut total=Sha256::new();
  for &(id,scale,smooth) in &cases {
   let (_,coat,_,k)=rig_render::LiveRig::draw_params(id,scale).unwrap();
   let channels=if smooth{ let mut p=rig_render::LiveRig::gait_pose(id).unwrap();p[1]+=1.25;p[3]+=0.137;p[49]*=0.71;Some(p)}else{None};
   let t=Instant::now();sink.reset(300.,300.,k);
   if let Some(p)=channels{rig.smoothed_commands(id,&p,scale,&mut sink).unwrap()}else{rig.commands(id,scale,&mut sink).unwrap()}
   timings[coat as usize]+=t.elapsed().as_secs_f64()*1000.;draws[coat as usize]+=1;
   let mut digest=Sha256::new();digest.update(id.to_le_bytes());digest.update(scale.to_le_bytes());digest.update([smooth as u8]);digest.update((sink.buf.len()as u32).to_le_bytes());for x in &sink.buf{digest.update(x.to_le_bytes())}digest.update((sink.images.len()as u32).to_le_bytes());for i in &sink.images{digest.update((i.w as u32).to_le_bytes());digest.update((i.h as u32).to_le_bytes());digest.update((i.pixels.len()as u32).to_le_bytes());for p in &i.pixels{digest.update(p.to_le_bytes())}}
   let d=digest.finalize();total.update(d);if round==0{println!("sample,{id},{scale},{smooth},{:x}",d);}
  }
  eprintln!("round {round}: {}",serde_json::json!({"count":cases.len(),"totalMs":timings.iter().sum::<f64>(),"perCoatMs":timings,"perCoatDraws":draws,"sha256":format!("{:x}",total.finalize())}));
 }
}
