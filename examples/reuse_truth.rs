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
use std::io::{Write,BufWriter,BufRead};
fn main(){{let asset=m2::embedded::embedded_pack().expect("embedded CatPack");clip_index::initialize_runtime(&asset).expect("pack runtime index");}let mut e=rig_render::LiveRig::new();let path=std::env::args().nth(1).unwrap();let r=std::io::BufReader::new(std::fs::File::open(path).unwrap());let mut o=BufWriter::new(std::io::stdout().lock());for l in r.lines(){let l=l.unwrap();let a:Vec<_>=l.split_whitespace().collect();let c=a[0].parse::<u32>().unwrap();let k=a[1].parse::<u32>().unwrap();let d=a[2].parse::<u32>().unwrap();let f=a[3].parse::<u32>().unwrap();let scale=a[4].parse::<f64>().unwrap();let m=clip_index::META[k as usize];let id=(k<<16)|(c<<12)|(d*m.count+f);let s=e.command_buffer(id,scale).unwrap();o.write_all(&(s.buf.len()as u32).to_le_bytes()).unwrap();for x in s.buf{o.write_all(&x.to_le_bytes()).unwrap()}o.write_all(&(s.images.len()as u32).to_le_bytes()).unwrap();for i in s.images{for v in [i.w as u32,i.h as u32,i.pixels.len()as u32]{o.write_all(&v.to_le_bytes()).unwrap()}for p in i.pixels{o.write_all(&p.to_le_bytes()).unwrap()}}}o.flush().unwrap();}
