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
 let pack=m2::embedded::embedded_pack().expect("pack");clip_index::initialize_runtime(&pack).unwrap();
 let caps=m2::render::supported_capabilities();
 let mut rows=Vec::new();
 let mut drawsha=Sha256::new();let mut smoothedsha=Sha256::new();
 use clip_index::Clip;
 for coat in 0..15u8{
    let ids:Vec<_>=clip_index::frame_ids(coat).into_iter().filter(|id|!matches!(*id>>16,16|17)).collect();
    let t=Instant::now();let mut n=0usize;let mut hash=Sha256::new();
    for _ in 0..3{for &id in &ids{
      let f=m2::eval::production_frame(&pack,id,&caps).unwrap();let p=pose::pose_to_array(&f.raw_pose);
      for x in p{hash.update(x.to_le_bytes());}
      for cap in f.active_capabilities{hash.update(cap.as_bytes());}
      n+=1;
    }}
    let sampled_ms=t.elapsed().as_secs_f64()*1000.;
    let mut rig=rig_render::LiveRig::new();let mut ndraw=0;
    for k in [Clip::Idle,Clip::Walk,Clip::Run,Clip::Sit,Clip::Loading,Clip::LieDown,Clip::Sleep,Clip::Wake,Clip::PawLeft,Clip::PawRight,Clip::PawBoth,Clip::SpinFall,Clip::Purr360,Clip::Stretch,Clip::Meow,Clip::Roll,Clip::NkIdle,Clip::NkDoze,Clip::NkWake,Clip::NkSleep,Clip::NkPushWalk,Clip::NkPushRun]{
      let Some(meta)=k.meta_for(coat)else{continue};
      for dir in [0,meta.dirs/3,meta.dirs-1] {for fr in [0,meta.count/2,meta.count-1]{
        let id=(k as u32)<<16| (coat as u32)<<12 | dir*meta.count+fr;
        let draw=rig.command_buffer(id,0.275).unwrap();write_draw(&mut drawsha,id,draw);ndraw+=1;
        if clip_index::is_stable_gait(k as u32){let mut channels=rig_render::LiveRig::gait_pose(id).unwrap();channels[1]+=1.25;channels[3]+=0.137;channels[49]*=0.71;
          let draw=rig.smoothed_command_buffer(id,&channels,0.275).unwrap();write_draw(&mut smoothedsha,id,draw);}
      }}
    }
    rows.push(serde_json::json!({"coat":coat,"evaluations":n,"evalMs":sampled_ms,"evalMicros":sampled_ms*1000./n as f64,"evalSha":format!("{:x}",hash.finalize()),"draws":ndraw}));
 }
 println!("{}",serde_json::json!({"coats":rows,"drawSha256":format!("{:x}",drawsha.finalize()),"smoothedSha256":format!("{:x}",smoothedsha.finalize())}));
}
fn write_draw(h:&mut Sha256,id:u32,draw:draw_sink::DrawSink){h.update(id.to_le_bytes());h.update((draw.buf.len()as u32).to_le_bytes());for x in draw.buf{h.update(x.to_le_bytes());}h.update((draw.images.len()as u32).to_le_bytes());for i in draw.images{h.update((i.w as u32).to_le_bytes());h.update((i.h as u32).to_le_bytes());for p in i.pixels{h.update(p.to_le_bytes());}}}
