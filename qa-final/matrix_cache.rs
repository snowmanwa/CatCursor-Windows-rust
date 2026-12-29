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
#[path="../src/yarn_draw.rs"]mod yarn_draw;
#[path="../src/rig_render.rs"]mod rig_render;
#[cfg(windows)] #[path="../src/render.rs"] mod render;
#[cfg(windows)] #[path="../src/d2d.rs"] mod d2d;

#[path="../src/gesture.rs"]mod gesture;
#[path="../src/motion.rs"]mod motion;
#[path="../src/cache.rs"]mod cache;
use std::io::Write;
fn main(){
 let a:Vec<String>=std::env::args().collect();assert_eq!(a.len(),8);
 let coat=a[1].parse::<u8>().unwrap();let kind=a[2].parse::<u32>().unwrap();
 let dir=a[3].parse::<u32>().unwrap();let f=a[4].parse::<u32>().unwrap();
 let dpi=a[5].parse::<u32>().unwrap();let size=a[6].parse::<u16>().unwrap();
 assert!(coat<12&&matches!(dpi,100|125|150|175|200)&&matches!(size,55|78|116));
 let m=clip_index::META[kind as usize];assert!(dir<m.dirs&&f<m.count);
 let id=(kind<<16)|(u32::from(coat)<<12)|(dir*m.count+f);
 let screen=motion::Screen{key:1,left:-1920,top:-1080,right:0,bottom:0,dpi:f64::from(dpi)/100.};
 let scale=screen.scale(size);let mut cache=cache::FrameCache::new(); // production realtime, no disk I/O.
 let fr=cache.frame(id,scale).expect("production frame");
 let hit=cache.frame(id,scale).expect("cache hit");assert!(std::rc::Rc::ptr_eq(&fr,&hit));
 let mut o=std::io::BufWriter::new(std::fs::File::create(&a[7]).unwrap());o.write_all(b"CCROP001").unwrap();
 for v in [fr.x as u32,fr.y as u32,fr.width,fr.height]{o.write_all(&v.to_le_bytes()).unwrap()}
 o.write_all(&fr.pixels).unwrap();o.flush().unwrap();drop(o);
 let mut alphas=Vec::new();let mut motion_pixels=None;
 for opacity in [10,55,100]{
  let mut mo=motion::Motion::default();
  let step=mo.tick((-1400,-500),1.,1./60.,screen,coat,size,opacity,false,|id,s|cache.frame(id,s)).expect("production opacity");
  assert_eq!(step.cat.scale,scale);assert!(!step.cat.frame.pixels.is_empty());
  if let Some(old)=motion_pixels.as_ref(){assert_eq!(old,&step.cat.frame.pixels,"opacity must not alter underlying source frame")}else{motion_pixels=Some(step.cat.frame.pixels.clone());}
  alphas.push(step.cat.alpha);
 }
 // Explicit production cache/owner drop before return (tests lifecycle).
 drop(cache);
 println!(r#"{{"scale":{},"alpha":[{},{},{}]}}"#,scale,alphas[0],alphas[1],alphas[2]);
}
