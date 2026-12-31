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


#[cfg(not(windows))]fn main(){panic!("Windows native Direct2D required")}
#[cfg(windows)]fn main(){if let Err(e)=run(){eprintln!("profile failed: {e}");std::process::exit(1)}}
#[cfg(windows)]fn run()->Result<(),String>{
 use std::{fs,io::Read,path::{Path,PathBuf},time::{Duration,Instant},thread};
 use sha2::{Sha256,Digest};use serde_json::json;
 #[link(name="kernel32")]extern "system"{fn GetCurrentProcess()->*mut std::ffi::c_void;fn QueryProcessCycleTime(p:*mut std::ffi::c_void,c:*mut u64)->i32;}
 fn cyc()->u64{let mut x=0;assert_ne!(unsafe{QueryProcessCycleTime(GetCurrentProcess(),&mut x)},0);x}
 fn need(ok:bool,e:&str)->Result<(),String>{if ok{Ok(())}else{Err(e.into())}}
 fn hash(path:&Path)->Result<String,String>{let mut f=fs::File::open(path).map_err(|e|e.to_string())?;let mut h=Sha256::new();let mut b=[0;65536];loop{let n=f.read(&mut b).map_err(|e|e.to_string())?;if n==0{break}h.update(&b[..n]);}Ok(format!("{:x}",h.finalize()))}
 need(std::env::var("GITHUB_ACTIONS").ok().as_deref()==Some("true")&&std::env::var("RUNNER_ENVIRONMENT").ok().as_deref()==Some("github-hosted")&&std::env::var("CHASEPAW_CACHE_QA").ok().as_deref()==Some("v101-profile-disposable"),"hosted diagnostic only")?;
 let args:Vec<_>=std::env::args().collect();need(args.len()==2,"output path required")?;
 let output=PathBuf::from(&args[1]);need(!output.exists(),"fresh output required")?;
 let root=PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("no LOCALAPPDATA")?).canonicalize().map_err(|e|e.to_string())?;
 let temp=PathBuf::from(std::env::var_os("RUNNER_TEMP").ok_or("no RUNNER_TEMP")?).canonicalize().map_err(|e|e.to_string())?;
 need(root!=temp&&root.starts_with(&temp),"test cache must be isolated under runner temp")?;
 const COAT:u8=14;const SCALE:f64=0.275;
 {let pack=m2::embedded::embedded_pack()?;clip_index::initialize_runtime(&pack)?;}
 let ids=render::frame_ids(COAT);need(ids.len()==5520,"unexpected frame count")?;
 let path=root.join("CatCursorPure").join(cache::cache_namespace()).join(format!("cat-{COAT}-{:016x}.ccrp",SCALE.to_bits()));
 need(!path.exists()&&!path.with_extension("ccri").exists(),"not a cold cache")?;
 let mut c=cache::FrameCache::new();c.set_qa_worker_count(3)?;c.set_baked(true);
 let tc=cyc();let t=Instant::now();c.set_target(COAT,SCALE);
 let mut raw=None;let mut side=None;
 loop{
  if raw.is_none()&&path.is_file(){raw=Some(t.elapsed().as_secs_f64()*1000.)}
  if side.is_none()&&path.with_extension("ccri").is_file(){side=Some(t.elapsed().as_secs_f64()*1000.)}
  let st=c.poll();if st.state==2{break}
  need(st.state==1&&t.elapsed()<Duration::from_secs(240),"cold bake failure")?;thread::sleep(Duration::from_millis(5));
 }
 let ready_ms=t.elapsed().as_secs_f64()*1000.;let cold_cycles=cyc()-tc;let pool=c.diagnostic_bake_pool();
 need(pool.0==3&&pool.1==0&&c.diagnostic_resources()==(false,true,true),"resource or worker count mismatch")?;
 let raw_sha=hash(&path)?;let bytes=fs::metadata(&path).map_err(|e|e.to_string())?.len();drop(c);
 let mut hot=cache::FrameCache::new();hot.set_baked(true);let s=cyc();let h=Instant::now();hot.set_target(COAT,SCALE);let attach_ms=h.elapsed().as_secs_f64()*1000.;let attach_cycles=cyc()-s;
 need(hot.poll().state==2&&hot.diagnostic_resources()==(false,false,true),"hot attach not immediate disk-only")?;
 let mut miss=Vec::new();
 for _ in 0..3{
  hot.clear();let cc=cyc();let ww=Instant::now();
  for &id in &ids{let f=hot.frame(id,SCALE)?;std::hint::black_box(&f.pixels);}
  miss.push(json!({"requests":ids.len(),"wall_ms":ww.elapsed().as_secs_f64()*1000.,"cycles":cyc()-cc}));
  need(hot.poll().state==2&&!hot.diagnostic_resources().0&&hot.diagnostic_cache().0<=16*1024*1024,"disk sweep resource regression")?;
 }
 hot.clear();for &id in &ids[..32]{let _=hot.frame(id,SCALE)?;}
 need(hot.diagnostic_cache().1==32,"hit fixture too large")?;
 let mut hits=Vec::new();for _ in 0..3{let cc=cyc();let ww=Instant::now();for i in 0..500_000{let f=hot.frame(ids[i%32],SCALE)?;std::hint::black_box(&f.pixels);}
 hits.push(json!({"requests":500000,"wall_ms":ww.elapsed().as_secs_f64()*1000.,"cycles":cyc()-cc}));}
 let mut dig=Sha256::new();hot.clear();for &id in &ids{let f=hot.frame(id,SCALE)?;for n in [id,f.width,f.height,f.x as u32,f.y as u32]{dig.update(n.to_le_bytes())}dig.update((f.pixels.len()as u64).to_le_bytes());dig.update(&f.pixels);}
 need(hot.poll().state==2&&!hot.diagnostic_resources().0&&hot.diagnostic_cache().0<=16*1024*1024,"digest sweep resource regression")?;drop(hot);
 need(hash(&path)?==raw_sha,"hot reads rewrote raw file")?;
 let value=json!({"coat":COAT,"scale":SCALE,"frames":ids.len(),"raw_bytes":bytes,"raw_sha256":raw_sha,"frame_digest":format!("{:x}",dig.finalize()),"sidecar_exists":path.with_extension("ccri").is_file(),"raw_visible_ms":raw,"sidecar_visible_ms":side,"full_ready_ms":ready_ms,"coordinator_elapsed_ms":pool.2,"cold_cycles":cold_cycles,"attach_ms":attach_ms,"attach_cycles":attach_cycles,"misses":miss,"hits":hits,"physical_win11_tested":false});
 fs::write(&output,serde_json::to_vec_pretty(&value).unwrap()).map_err(|e|e.to_string())?;println!("PROFILEPROBE {}",value);Ok(())
}
