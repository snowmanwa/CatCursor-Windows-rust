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
#[path="../src/yarn_draw.rs"] mod yarn_draw;
#[path="../src/rig_render.rs"] mod rig_render;
#[cfg(windows)] #[path="../src/render.rs"] mod render;
#[cfg(windows)] #[path="../src/d2d.rs"] mod d2d;
use std::io::{Write,BufWriter};
fn main(){{let asset=m2::embedded::embedded_pack().expect("embedded CatPack");clip_index::initialize_runtime(&asset).expect("pack runtime index");}
 let a:Vec<String>=std::env::args().collect();assert_eq!(a.len(),6);
 let c:usize=a[1].parse().unwrap();let k:usize=a[2].parse().unwrap();
 let d:u32=a[3].parse().unwrap();let f:u32=a[4].parse().unwrap();let scale:f64=a[5].parse().unwrap();
 assert!(c<15&&k<16);
 let m=clip_index::META[k];assert!(d<m.dirs&&f<m.count);
 let skin=animals_gen::skin_at(c).unwrap();let h=animal_hooks::hooks_for_skin(skin).unwrap();
 let sc=2.*scale*if skin.animalScale>0.{skin.animalScale}else if skin.spec.scale>0.{skin.spec.scale}else{1.};
 let yaw=if m.dirs==1{-pose::PI/4.}else{pose::TAU*d as f64/m.dirs as f64};
 let style=if skin.family=="canine_upstream"{"retriever"}else{skin.coat};
 let p=pose::make_frame_pose(m.key,f,m.count,yaw,Some(style));
 let mut e=rig_engine::RigEngine::new();e.setSpec(&skin.spec,Some(h));
 let mut s=draw_sink::DrawSink::new();s.reset(300.,300.,sc);e.draw(&mut s,p,sc);
 let mut o=BufWriter::new(std::io::stdout().lock());o.write_all(b"CCCMD001").unwrap();
 o.write_all(&(s.buf.len() as u32).to_le_bytes()).unwrap();for f in s.buf{o.write_all(&f.to_le_bytes()).unwrap()}
 o.write_all(&(s.images.len() as u32).to_le_bytes()).unwrap();for i in s.images{for v in [i.w as u32,i.h as u32,i.pixels.len() as u32]{o.write_all(&v.to_le_bytes()).unwrap()}for p in i.pixels{o.write_all(&p.to_le_bytes()).unwrap()}}o.flush().unwrap();
}
