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
#[path="../src/m2/mod.rs"]mod m2;
#[path="../src/rig_render.rs"]mod rig_render;
#[cfg(windows)] #[path="../src/render.rs"] mod render;
#[cfg(windows)] #[path="../src/d2d.rs"] mod d2d;

use std::{alloc::{GlobalAlloc,Layout,System},sync::atomic::{AtomicIsize,AtomicU64,Ordering},time::Instant};
use sha2::{Digest,Sha256};use serde_json::json;
struct Meter;
static LIVE:AtomicIsize=AtomicIsize::new(0);
static ALLOCS:AtomicU64=AtomicU64::new(0);static REALLOCS:AtomicU64=AtomicU64::new(0);static FREES:AtomicU64=AtomicU64::new(0);
unsafe impl GlobalAlloc for Meter{
 unsafe fn alloc(&self,l:Layout)->*mut u8{let p=System.alloc(l);if !p.is_null(){LIVE.fetch_add(l.size()as isize,Ordering::Relaxed);ALLOCS.fetch_add(1,Ordering::Relaxed);}p}
 unsafe fn alloc_zeroed(&self,l:Layout)->*mut u8{let p=System.alloc_zeroed(l);if !p.is_null(){LIVE.fetch_add(l.size()as isize,Ordering::Relaxed);ALLOCS.fetch_add(1,Ordering::Relaxed);}p}
 unsafe fn realloc(&self,p:*mut u8,l:Layout,n:usize)->*mut u8{let q=System.realloc(p,l,n);if !q.is_null(){LIVE.fetch_add(n as isize-l.size()as isize,Ordering::Relaxed);REALLOCS.fetch_add(1,Ordering::Relaxed);}q}
 unsafe fn dealloc(&self,p:*mut u8,l:Layout){System.dealloc(p,l);LIVE.fetch_sub(l.size()as isize,Ordering::Relaxed);FREES.fetch_add(1,Ordering::Relaxed);}
}
#[global_allocator]static ALLOC:Meter=Meter;
fn live()->isize{LIVE.load(Ordering::Relaxed)}
fn counts()->[u64;3]{[ALLOCS.load(Ordering::Relaxed),REALLOCS.load(Ordering::Relaxed),FREES.load(Ordering::Relaxed)]}
#[cfg(windows)]fn cycles()->u64{
 #[link(name="kernel32")]extern "system"{fn GetCurrentProcess()->*mut std::ffi::c_void;fn QueryProcessCycleTime(p:*mut std::ffi::c_void,c:*mut u64)->i32;}
 let mut c=0;assert_ne!(unsafe{QueryProcessCycleTime(GetCurrentProcess(),&mut c)},0);c
}
#[cfg(not(windows))]fn cycles()->u64{0}
fn main(){
 let a:Vec<_>=std::env::args().collect();assert_eq!(a.len(),2);let output=std::path::Path::new(&a[1]);
 assert!(!output.exists()&&std::env::var("GITHUB_ACTIONS").ok().as_deref()==Some("true")&&std::env::var("RUNNER_ENVIRONMENT").ok().as_deref()==Some("github-hosted"));
 let initial=live();let pack=m2::embedded::embedded_pack().expect("verified pack");
 let with_pack=live();let t=Instant::now();clip_index::initialize_runtime(&pack).unwrap();let init_ms=t.elapsed().as_secs_f64()*1000.;let with_index=live();
 let mut hash=Sha256::new();let mut count=0usize;
 for coat in 0..15{for id in clip_index::frame_ids(coat){if !clip_index::is_stable_gait(id>>16){continue}
  let oracle=clip_index::frame_for_id(&pack,id).unwrap().frame.pose.map(f64::to_bits);
  let live=clip_index::gait_pose(id).unwrap().map(f64::to_bits);assert_eq!(live,oracle,"gait mismatch {id:x}");hash.update(id.to_le_bytes());for v in live{hash.update(v.to_le_bytes());}count+=1;
 }}
 assert!(count>10_000);drop(pack);
 let retained=live()-initial;assert!(!m2::embedded::embedded_pack_is_loaded());
 let gait_bytes=clip_index::retained_gait_bytes().unwrap();let digest=format!("{:x}",hash.finalize());
 let ids:Vec<_>=(0..15).flat_map(clip_index::frame_ids).filter(|id|clip_index::is_stable_gait(id>>16)).collect();
 let black:Vec<_>=clip_index::frame_ids(0).into_iter().filter(|id|clip_index::is_stable_gait(id>>16)).collect();
 assert_eq!(ids.len(),count);
 let mut measurements=Vec::new();
 for (mode,list,reps) in [("all15",ids.as_slice(),128usize),("black",black.as_slice(),768usize)]{
  for &id in list{std::hint::black_box(clip_index::gait_pose(id).unwrap());}
  let n=list.len()*reps;
  let mut rows=Vec::new();
  for _ in 0..5{
   let start_counts=counts();let start_cycles=cycles();let start=Instant::now();
   for _ in 0..reps{for &id in list{std::hint::black_box(clip_index::gait_pose(std::hint::black_box(id)).unwrap());}}
   let elapsed=start.elapsed().as_secs_f64()*1e9;let used=cycles()-start_cycles;let end_counts=counts();assert_eq!(start_counts,end_counts,"gait lookup allocates");
   rows.push(json!({"lookups":n,"ns_per_lookup":elapsed/n as f64,"cycles_per_lookup":used as f64/n as f64,"alloc_delta":0,"realloc_delta":0,"free_delta":0}));
  }
  measurements.push(json!({"mode":mode,"runs":rows}));
 }
 assert!(!m2::embedded::embedded_pack_is_loaded());
 let report=json!({"arch":std::env::consts::ARCH,"verified_f64_rows":count,"pose_digest":digest,"initial_heap":initial,"pack_heap":with_pack,"indexed_heap":with_index,"retained_heap_after_pack_drop":retained,"gait_heap_bytes":gait_bytes,"init_ms":init_ms,"allocation_metric":"live requested Rust allocation bytes, excludes allocator overhead, inline static metadata and private commit","measurements":measurements,"physical_win11_tested":false});
 std::fs::write(output,serde_json::to_vec_pretty(&report).unwrap()).unwrap();println!("GAITPROFILE {}",report);
}
