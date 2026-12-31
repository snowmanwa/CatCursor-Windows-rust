//! QA-only. Compile the same source against old v0.8.1 and candidate v0.9.
//! The PowerShell wrapper injects only the candidate's pack initialization.
#![allow(dead_code,non_snake_case)]
#[path="../src/config.rs"]mod config;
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
#[path="../src/yarn_draw.rs"]mod yarn_draw;
#[path="../src/rig_render.rs"]mod rig_render;
#[path="../src/render.rs"]mod render;
#[path="../src/cache.rs"]mod cache;
#[cfg(windows)]#[path="../src/d2d.rs"]mod d2d;
// M2_MODULE_INSERT
use std::{io::Write,path::Path,thread,time::{Instant,Duration}};
use crate::{config::Settings,cache::FrameCache,clip_index::{Clip,sprite_id}};
const COAT:u8=11;const SCALE:f64=0.275;
fn wait(cache:&mut FrameCache){let start=Instant::now();loop{let p=cache.poll();assert_eq!(p.coat,COAT as i32);assert_eq!(p.scale.to_bits(),SCALE.to_bits());if p.state==2{assert_eq!(p.done,p.total);assert!(!cache.diagnostic_resources().0,"realtime resource retained after cache ready");println!("cache ready frames={} elapsed={:.3}",p.total,start.elapsed().as_secs_f64());return}assert_eq!(p.state,1,"failure {p:?}");assert!(start.elapsed()<Duration::from_secs(240));thread::sleep(Duration::from_millis(20));}}
fn emit(path:&Path,frame:&render::Frame){let mut f=std::fs::File::create(path).unwrap();f.write_all(b"CCROP001").unwrap();for b in [frame.x as u32,frame.y as u32,frame.width,frame.height]{f.write_all(&b.to_le_bytes()).unwrap()}f.write_all(&frame.pixels).unwrap();}
fn main(){
 // M2_INITIALIZE_INSERT
 let args:Vec<String>=std::env::args().collect();assert_eq!(args.len(),3);let stage=args[1].as_str();let output=Path::new(&args[2]);
 let expected_base=(COAT,55u16,42u8,config::PointerMode::SystemDot,false,false,true,false,true,config::RateMode::Fps30,false);
 if stage=="seed-old"{
  let mut s=Settings::default();s.coat=COAT;s.size=55;s.opacity=42;s.pointer=config::PointerMode::SystemDot;s.shapes=false;s.sounds=false;s.baked=true;s.updates=false;s.english=true;s.rate=config::RateMode::Fps30;s.auto_quiet=false;s.save().unwrap();
 }
 let mut s=Settings::load().unwrap();
 let actual=(s.coat,s.size,s.opacity,s.pointer,s.shapes,s.sounds,s.baked,s.updates,s.english,s.rate,s.auto_quiet);
 if stage=="rollback-old"{assert_eq!(actual,(COAT,55,61,config::PointerMode::SystemDot,false,false,true,false,true,config::RateMode::Fps30,false))}else{assert_eq!(actual,expected_base)}
 let id=sprite_id(COAT,Clip::Idle,0.,0.25);
 let mut c=FrameCache::new();c.set_qa_worker_count(2).unwrap();c.set_baked(true);c.set_target(COAT,SCALE);let before=c.poll();
 if stage=="rollback-old"{assert_eq!(before.state,2,"old v8 cache cannot warm-reopen");assert_eq!(c.diagnostic_bake_pool().0,0)}else{assert_eq!(before.state,1,"expected independent cold bake; reused incompatible cache");wait(&mut c)}
 let frame=c.frame(id,SCALE).unwrap();assert!(!frame.pixels.is_empty());emit(output,&frame);assert!(!c.diagnostic_resources().0);assert_eq!(c.diagnostic_bake_pool().1,0);
 if stage=="candidate"{s.opacity=61;s.save().unwrap();assert_eq!(Settings::load().unwrap().opacity,61);}
 println!("stage={stage} settings read/write verified; id={id}, crop={}x{}",frame.width,frame.height);
}
