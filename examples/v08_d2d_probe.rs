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
#[path="../src/render.rs"]mod render;
#[path="../src/cache.rs"]mod cache;
#[cfg(windows)]#[path="../src/d2d.rs"]mod d2d;
#[cfg(not(windows))]fn main(){panic!("Windows Direct2D required")}
#[cfg(windows)]fn main(){
 let args:Vec<_>=std::env::args().collect();
 assert_eq!(args.len(),3);
 let text=std::fs::read_to_string(&args[1]).unwrap();
 let mut sink=draw_sink::DrawSink::new();
 sink.buf=text.split_whitespace().map(|v|v.parse::<f64>().unwrap()).collect();
 let mut r=d2d::D2dRenderer::new(256,256).unwrap();
 r.render(&sink).unwrap();
 assert_eq!(r.pixels().len(),256*256*4);
 std::fs::write(&args[2],r.pixels()).unwrap();
 println!("Rust explicit SOFTWARE direct native readback {} bytes",r.pixels().len());
}
