#![allow(dead_code,non_snake_case)]
//! Native upgrade cache compatibility fixture. Build this exact example once
//! against the published v0.9.5 production source and once against v1.0.0.
//! No desktop HWND, pointer replacement, input hook, audio or network.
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
#[cfg(not(windows))]
fn main(){eprintln!("Windows native Direct2D required");std::process::exit(2);}
#[cfg(windows)]
fn main(){if let Err(e)=run(){eprintln!("UPGRADE_CACHE_FAIL: {e}");std::process::exit(1);}}
#[cfg(windows)]
fn run()->Result<(),String>{
 use std::{fs::{self,File},io::Read,path::{Path,PathBuf},time::{Duration,Instant},thread};
 use sha2::{Digest,Sha256};
 fn need(ok:bool,m:&str)->Result<(),String>{if ok{Ok(())}else{Err(m.into())}}
 fn sha_file(p:&Path)->Result<String,String>{
  let mut f=File::open(p).map_err(|e|e.to_string())?;
  let mut h=Sha256::new();let mut b=[0u8;65536];
  loop{let n=f.read(&mut b).map_err(|e|e.to_string())?;if n==0{break;}h.update(&b[..n]);}
  Ok(format!("{:x}",h.finalize()))
 }
 need(std::env::var("GITHUB_ACTIONS").ok().as_deref()==Some("true") &&
      std::env::var("RUNNER_ENVIRONMENT").ok().as_deref()==Some("github-hosted") &&
      std::env::var("CHASEPAW_CACHE_QA").ok().as_deref()==Some("upgrade-v095-v100"),
      "disposable GitHub-hosted explicit QA marker required")?;
 let args:Vec<String>=std::env::args().collect();
 need(args.len()==2 && matches!(args[1].as_str(),"cold"|"warm"),"usage: fixture cold|warm")?;
 let cold=args[1]=="cold";
 const COAT:u8=6; const SCALE:f64=0.275;
 let arch=if cfg!(target_arch="aarch64"){"arm64"}else{"x64"};
 let magic=if cfg!(target_arch="aarch64"){b"CCRA0009"}else{b"CCRP0009"};
 let root=PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("missing LOCALAPPDATA")?);
 let namespace=cache::cache_namespace();
 let path=root.join("CatCursorPure").join(&namespace).join(format!("cat-{COAT}-{:016x}.ccrp",SCALE.to_bits()));
 if cold{need(!path.exists(),"cold target already exists")?;}else{need(path.is_file(),"old committed cache missing")?;}
 let existing=if cold{None}else{Some(sha_file(&path)?)};
 {let asset=m2::embedded::embedded_pack()?;clip_index::initialize_runtime(&asset)?;}
 need(!m2::embedded::embedded_pack_is_loaded(),"expanded asset retained")?;
 let ids=render::frame_ids(COAT);
 need(ids.len()==1698,"unexpected original coat6 frame count")?;
 let start=Instant::now();let mut c=cache::FrameCache::new();
 c.set_baked(true);c.set_target(COAT,SCALE);
 let mut ready=c.poll();
 if !cold{
  need(ready.state==2 && c.diagnostic_resources()==(false,false,true) && c.diagnostic_bake_pool().1==0,
       "existing old cache did not attach immediately without worker or renderer")?;
 }else{
  let mut shown=0;
  while ready.state==1{
   need(start.elapsed()<Duration::from_secs(300),"actual native cold bake timed out")?;
   if ready.done>=shown+250{shown=ready.done;eprintln!("cold progress {}/{}",ready.done,ready.total);}
   thread::sleep(Duration::from_millis(50));ready=c.poll();
  }
 }
 need(ready.state==2 && ready.coat==COAT as i32 && ready.scale.to_bits()==SCALE.to_bits() &&
      ready.total==1698 && ready.done==1698 && c.diagnostic_bake_pool().1==0,"cache incomplete or target changed")?;
 let ready_ms=start.elapsed().as_secs_f64()*1000.;
 need(!c.diagnostic_resources().0 && c.diagnostic_resources().2,"no disk-only cache after ready")?;
 let sha_before=sha_file(&path)?;
 if let Some(old)=existing{need(old==sha_before,"warm attach changed old file bytes")?;}
 let mut file=File::open(&path).map_err(|e|e.to_string())?;let mut head=[0u8;88];file.read_exact(&mut head).map_err(|e|e.to_string())?;drop(file);
 need(&head[..8]==magic && u32::from_le_bytes(head[8..12].try_into().unwrap())==COAT as u32 &&
      u64::from_le_bytes(head[12..20].try_into().unwrap())==SCALE.to_bits() &&
      u32::from_le_bytes(head[20..24].try_into().unwrap())==1698 &&
      &head[24..88]==m2::embedded::EMBEDDED_PACK_SHA256.as_bytes(),"unexpected exact v9 header")?;
 let mut digest=Sha256::new();
 for id in ids{
  let f=c.frame(id,SCALE)?;
  need(c.poll().state==2&&!c.diagnostic_resources().0,"cache read fell back to native renderer")?;
  for v in [id,f.width,f.height,f.x as u32,f.y as u32]{digest.update(v.to_le_bytes());}
  digest.update((f.pixels.len()as u64).to_le_bytes());digest.update(&f.pixels);
 }
 drop(c);
 let sha_after=sha_file(&path)?;
 need(sha_before==sha_after,"actual frame reads rewrote old cache")?;
 let size=fs::metadata(&path).map_err(|e|e.to_string())?.len();
 println!("{}",serde_json::json!({"mode":args[1],"architecture":arch,"coat":COAT,"scale":SCALE,
  "scale_bits":format!("{:016x}",SCALE.to_bits()),"frames":1698,"namespace":namespace,
  "pack_sha256":sha_after,"pack_bytes":size,"asset_sha256":m2::embedded::EMBEDDED_PACK_SHA256,
  "path":path,"frames_bgra_crop_sha256":format!("{:x}",digest.finalize()),
  "ready_ms":ready_ms,"native_renderer_fallback":false,"file_unchanged_by_reads":true}));
 Ok(())
}
