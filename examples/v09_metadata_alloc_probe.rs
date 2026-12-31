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
use std::{alloc::{GlobalAlloc,Layout,System},sync::atomic::{AtomicIsize,Ordering}};
struct Meter;
static LIVE:AtomicIsize=AtomicIsize::new(0);
unsafe impl GlobalAlloc for Meter{
 unsafe fn alloc(&self,l:Layout)->*mut u8{let p=System.alloc(l);if !p.is_null(){LIVE.fetch_add(l.size()as isize,Ordering::Relaxed);}p}
 unsafe fn alloc_zeroed(&self,l:Layout)->*mut u8{let p=System.alloc_zeroed(l);if !p.is_null(){LIVE.fetch_add(l.size()as isize,Ordering::Relaxed);}p}
 unsafe fn realloc(&self,p:*mut u8,l:Layout,n:usize)->*mut u8{let q=System.realloc(p,l,n);if !q.is_null(){LIVE.fetch_add(n as isize-l.size()as isize,Ordering::Relaxed);}q}
 unsafe fn dealloc(&self,p:*mut u8,l:Layout){System.dealloc(p,l);LIVE.fetch_sub(l.size()as isize,Ordering::Relaxed);}
}
#[global_allocator]static ALLOC:Meter=Meter;
fn live()->isize{LIVE.load(Ordering::Relaxed)}
fn main(){
 let initial=live();
 let pack=m2::embedded::embedded_pack().expect("verified pack");
 let pack_live=live();
 clip_index::initialize_runtime(&pack).unwrap();
 let indexed_live=live();
 drop(pack);
 let final_live=live();
 assert!(!m2::embedded::embedded_pack_is_loaded());
 println!("{}",serde_json::json!({"initial":initial,"packLive":pack_live,"indexedLive":indexed_live,"afterFullPackDrop":final_live,"retainedDelta":final_live-initial,"packReleasedBytes":indexed_live-final_live,"retainedGaitBytes":clip_index::retained_gait_bytes().unwrap(),"fullPackLoadedAfterDrop":m2::embedded::embedded_pack_is_loaded(),"metric":"live Rust std::alloc requested bytes; not private/RSS/allocator overhead"}));
}
