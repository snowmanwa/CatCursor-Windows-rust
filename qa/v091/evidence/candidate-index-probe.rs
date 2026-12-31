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
use sha2::{Digest,Sha256};use std::{hint::black_box,time::Instant};
fn main(){
 let p=m2::embedded::embedded_pack().unwrap();clip_index::initialize_runtime(&p).unwrap();
 let ids=(0..15u8).flat_map(clip_index::frame_ids).filter(|id|!matches!(*id>>16,16|17)).collect::<Vec<_>>();
 let t=Instant::now();let mut h=Sha256::new();
 for &id in &ids{let f=clip_index::frame_for_id(&p,id).unwrap();write(&mut h,&f);}
 let hash=format!("{:x}",h.finalize());let _=t.elapsed();
 let start=Instant::now();let mut acc=0u64;for _ in 0..100{for &id in &ids{let f=clip_index::frame_for_id(black_box(&p),black_box(id)).unwrap();acc=acc.wrapping_add(black_box(f.frame.pose[12].to_bits())^f.meta.count as u64);}}
 let generic=start.elapsed().as_secs_f64()*1000.;
 let t=Instant::now();let index=clip_index::ProductionFrameIndex::new(p.clone()).unwrap();let prep=t.elapsed().as_secs_f64()*1e6;let index_bytes=index.allocated_index_bytes();let mut h=Sha256::new();for &id in &ids{let f=index.frame_for_id(id).unwrap();write(&mut h,&f);}assert_eq!(hash,format!("{:x}",h.finalize()));
 let start=Instant::now();let mut acc2=0u64;for _ in 0..100{for &id in &ids{let f=index.frame_for_id(black_box(id)).unwrap();acc2=acc2.wrapping_add(black_box(f.frame.pose[12].to_bits())^f.meta.count as u64);}}let indexed=start.elapsed().as_secs_f64()*1000.;assert_eq!(acc,acc2);drop(index);drop(p);let loaded=m2::embedded::embedded_pack_is_loaded();
 println!("{}",serde_json::json!({"sha256":hash,"frames":ids.len(),"genericMs":generic,"genericAcc":acc,"indexedMs":indexed,"indexedAcc":acc2,"allocatedIndexBytes":index_bytes,"prepareMicros":prep,"packLoadedAfterDrop":loaded}));
}
fn write(h:&mut Sha256,f:&clip_index::FrameRef<'_>){for v in f.frame.pose{h.update(v.to_le_bytes());}for v in [f.frame.board,f.frame.height,f.frame.fold]{h.update(v.to_le_bytes());}h.update(f.frame.tail_index.to_le_bytes());h.update(f.skin.key.as_bytes());h.update(f.meta.key.as_bytes());h.update(f.meta.dirs.to_le_bytes());h.update(f.meta.count.to_le_bytes());h.update(f.meta.nominal_seconds.to_le_bytes());h.update([f.meta.looping as u8]);}
