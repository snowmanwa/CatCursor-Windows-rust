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
#[cfg(windows)]use std::io::Write;
#[cfg(not(windows))] fn main(){eprintln!("Direct2D requires Windows");std::process::exit(1);}
#[cfg(windows)] fn main(){{let asset=m2::embedded::embedded_pack().expect("embedded CatPack");clip_index::initialize_runtime(&asset).expect("pack runtime index");}
 let a:Vec<String>=std::env::args().collect();assert_eq!(a.len(),7,"coat kind dir frame scale output");
 let c=a[1].parse::<u32>().unwrap();let k=a[2].parse::<u32>().unwrap();let d=a[3].parse::<u32>().unwrap();let f=a[4].parse::<u32>().unwrap();let scale=a[5].parse::<f64>().unwrap();let m=clip_index::META[k as usize];assert!(d<m.dirs&&f<m.count);
 let id=(k<<16)|(c<<12)|(d*m.count+f);
 let frame=render::render(id,scale).unwrap_or_else(|e|panic!("actual realtime render failed: {e}"));
 let mut o=std::io::BufWriter::new(std::fs::File::create(&a[6]).unwrap());o.write_all(b"CCROP001").unwrap();
 for v in [frame.x as u32,frame.y as u32,frame.width,frame.height]{o.write_all(&v.to_le_bytes()).unwrap()}
 o.write_all(&frame.pixels).unwrap();o.flush().unwrap();
}
