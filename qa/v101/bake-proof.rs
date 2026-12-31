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

#[cfg(not(windows))] fn main(){panic!("Native Windows Direct2D required")}
#[cfg(windows)]
fn main(){
 if let Err(e)=run(){eprintln!("V101_BAKE_PROOF_FAILURE: {e}");std::process::exit(1);}
}
#[cfg(windows)]
fn run()->Result<(),String>{
 use std::{fs::{self,File,OpenOptions},io::{Read,Write,Seek,SeekFrom,BufWriter},path::{Path,PathBuf},time::{Duration,Instant},thread};
 use sha2::{Sha256,Digest};
 use serde_json::json;
 fn need(ok:bool,msg:impl Into<String>)->Result<(),String>{if ok{Ok(())}else{Err(msg.into())}}
 fn io<T>(r:std::io::Result<T>)->Result<T,String>{r.map_err(|e|e.to_string())}
 fn hash(p:&Path)->Result<String,String>{
  let mut f=io(File::open(p))?;let mut h=Sha256::new();let mut b=[0;65536];
  loop{let n=io(f.read(&mut b))?;if n==0{break;}h.update(&b[..n]);}
  Ok(format!("{:x}",h.finalize()))
 }
 fn eq(a:&render::Frame,b:&render::Frame,id:u32)->Result<(),String>{
  need((a.width,a.height,a.x,a.y)==(b.width,b.height,b.x,b.y),format!("crop geometry mismatch id={id:08x} actual {:?} expected {:?}",(a.width,a.height,a.x,a.y),(b.width,b.height,b.x,b.y)))?;
  if a.pixels!=b.pixels{
   let mut count=0;let mut max=0;let mut first=None;
   for (n,(x,y)) in a.pixels.chunks_exact(4).zip(b.pixels.chunks_exact(4)).enumerate(){
    if x!=y{count+=1;if first.is_none(){first=Some((n%a.width as usize,n/a.width as usize,x.to_vec(),y.to_vec()));}
     for (&x,&y) in x.iter().zip(y){max=max.max(x.abs_diff(y));}
    }
   }
   return Err(format!("BGRA mismatch id={id:08x} pixels={count} max_channel_delta={max} first={first:?}"));
  }
  Ok(())
 }
 fn wait(c:&mut cache::FrameCache,coat:u8,scale:f64,n:usize)->Result<cache::BakeStatus,String>{
  let started=Instant::now();let mut last=0;
  loop{
   let s=c.poll();need(s.coat==coat as i32&&s.scale.to_bits()==scale.to_bits()&&s.total==n as i32,format!("cache target changed: {s:?}"))?;
   need(s.done>=0&&s.done<=s.total,"invalid progress")?;
   if s.state==2{
    need(s.done==s.total&&c.diagnostic_bake_pool().1==0&&!c.diagnostic_resources().0&&c.diagnostic_resources().2,"ready before native resources released")?;
    return Ok(s);
   }
   need(s.state==1&&started.elapsed()<Duration::from_secs(480),format!("native bake failed or timed out: {s:?}"))?;
   if s.done>=last+500{last=s.done;eprintln!("coat {coat}: {}/{}",s.done,s.total);}
   thread::sleep(Duration::from_millis(15));
  }
 }
 fn new_cache(coat:u8,scale:f64)->cache::FrameCache{
  let mut c=cache::FrameCache::new();c.set_baked(true);c.set_target(coat,scale);c
 }
 let a:Vec<String>=std::env::args().collect();
 need(a.len()==5&&matches!(a[1].as_str(),"cold-old"|"cold"|"migrate"|"warm"|"repair"|"cancel"),
      "usage: proof <cold-old|cold|migrate|warm|repair|cancel> coat scale output-directory")?;
 need(std::env::var("GITHUB_ACTIONS").ok().as_deref()==Some("true") &&
      std::env::var("RUNNER_ENVIRONMENT").ok().as_deref()==Some("github-hosted") &&
      std::env::var("CHASEPAW_CACHE_QA").ok().as_deref()==Some("v101-disposable"),
      "disposable GitHub-hosted runner only")?;
 let mode=a[1].as_str();let coat=a[2].parse::<u8>().map_err(|e|e.to_string())?;let scale=a[3].parse::<f64>().map_err(|e|e.to_string())?;
 need(coat<15&&scale.is_finite()&&scale>0.&&scale<1.,"bad fixture target")?;
 let output=PathBuf::from(&a[4]);need(!output.exists(),"fresh evidence folder required")?;io(fs::create_dir_all(&output))?;
 let local=PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("missing LOCALAPPDATA")?);
 let runner=PathBuf::from(std::env::var_os("RUNNER_TEMP").ok_or("missing RUNNER_TEMP")?);
 let local=io(local.canonicalize())?;let runner=io(runner.canonicalize())?;
 need(local.starts_with(&runner)&&local!=runner,"fixture cache must be under RUNNER_TEMP")?;
 let root=local.join("CatCursorPure").join(cache::cache_namespace());
 let path=root.join(format!("cat-{coat}-{:016x}.ccrp",scale.to_bits()));let side=path.with_extension("ccri");
 let ids;
 {let p=m2::embedded::embedded_pack()?;clip_index::initialize_runtime(&p)?;ids=render::frame_ids(coat);}
 let expected=match coat{0|1=>5192,12=>5554,13=>5531,14=>5520,_=>1698};
 need(ids.len()==expected,"frame count differs from frozen asset")?;
 if mode=="cancel"{
  need(!path.exists()&&!side.exists(),"cancellation target must be cold")?;
  let mut c=new_cache(coat,scale);let t=Instant::now();
  loop{let s=c.poll();let live=c.diagnostic_bake_pool().1;
   if live>0 {break}
   need(s.state==1&&t.elapsed()<Duration::from_secs(30),"could not observe real native worker")?;
   thread::sleep(Duration::from_millis(3));
  }
  c.cancel();drop(c);
  need(!path.exists()&&!side.exists(),"cancelled generation published cache")?;
  let stem=path.file_stem().unwrap().to_string_lossy();
  if root.exists(){for e in io(fs::read_dir(&root))?{let e=io(e)?;
   need(!e.file_name().to_string_lossy().starts_with(&*stem),"cancelled generation left staging file")?;
  }}
  io(fs::write(output.join("summary.json"),json!({"mode":mode,"coat":coat,"scale":scale,"worker_observed":true,"cancelled_without_publication":true,"physical_win11_tested":false}).to_string()))?;
  return Ok(());
 }
 let existed=path.exists();
 if matches!(mode,"cold"|"cold-old"){need(!existed&&!side.exists(),"cold target not fresh")?;}
 else{need(existed,"existing cache absent")?;}
 if mode=="migrate" {need(!side.exists(),"old cache must not have compact index")?;}
 if matches!(mode,"warm"|"repair"){need(side.exists(),"expected existing compact index")?;}
 let original=if existed{Some(hash(&path)?)}else{None};
 let corrupt_id=ids[0];
 if mode=="repair"{
  // Corrupt only the first record PNG IDAT (not container metadata, PNG
  // signature/IHDR, size, or mtime). A stale permitted sidecar can never
  // make an undecodable record usable. Do not touch any user cache.
  let original_size=io(fs::metadata(&path))?.len();
  let mtime=io(fs::metadata(&path))?.modified().map_err(|e|e.to_string())?;
  let mut f=io(OpenOptions::new().read(true).write(true).open(&path))?;
  let mut header=[0u8;88];io(f.read_exact(&mut header))?;
  let mut rec=[0u8;24];io(f.read_exact(&mut rec))?;
  need(u32::from_le_bytes(rec[..4].try_into().unwrap())==corrupt_id,"record zero id mismatch")?;
  let len=u32::from_le_bytes(rec[20..24].try_into().unwrap()) as usize;
  need((24..=5*1024*1024).contains(&len),"record invalid length")?;
  let off=io(f.stream_position())?;let mut png=vec![0;len];io(f.read_exact(&mut png))?;
  let first24=png[..24].to_vec();
  let mut i=8;let mut corrupt=None;
  while i+12<=png.len(){
   let l=u32::from_be_bytes(png[i..i+4].try_into().unwrap())as usize;
   let end=i.checked_add(l+12).ok_or("PNG chunk overflow")?;
   need(end<=png.len(),"invalid PNG chunk")?;
   if &png[i+4..i+8]==b"IDAT" && l>0{corrupt=Some(i+8+l/2);break}
   i=end;
  }
  let p=corrupt.ok_or("no IDAT chunk")?;png[p]^=0x80;
  io(f.seek(SeekFrom::Start(off)))?;io(f.write_all(&png))?;io(f.flush())?;
  io(f.set_times(fs::FileTimes::new().set_modified(mtime)))?;drop(f);
  need(io(fs::metadata(&path))?.len()==original_size && png[..24]==first24 && Some(hash(&path)?)!=original,"corrupt fixture creation failed")?;
 }
 let t=Instant::now();let mut c=new_cache(coat,scale);let first=c.poll();
 if mode=="warm"{
  need(first.state==2&&c.diagnostic_resources()==(false,false,true)&&c.diagnostic_bake_pool()==(0,0,0),"indexed hot start spawned worker/native renderer")?;
 }
 if mode=="migrate"{
  need(c.diagnostic_bake_pool().0==0&&c.diagnostic_bake_pool().1==0,"old cache migration started render workers")?;
 }
 // The corrupted record must be recovered by the normal FrameCache path.
 if mode=="repair"{
  let got=c.frame(corrupt_id,scale)?;
  let want=render::RenderSession::new()?.render(corrupt_id,scale)?;
  eq(&got,&want,corrupt_id)?;
 }
 wait(&mut c,coat,scale,expected)?;
 let ready_ms=t.elapsed().as_secs_f64()*1000.;
 let pool=c.diagnostic_bake_pool();
 if mode=="migrate"{need(pool.0==0&&pool.1==0,"migration rebaked")?;}
 if mode!="cold-old"{need(side.is_file(),"compact index absent after ready")?;}
 if let Some(old)=&original{need(hash(&path)?==*old,"existing/repair pack != original exact bytes")?;}
 let ready_sha=hash(&path)?;
 let mut serial=render::RenderSession::new()?;let mut all=Sha256::new();
 let mut ledger=BufWriter::new(io(File::create(output.join("frames.csv")))?);
 io(writeln!(ledger,"id,width,height,x,y,baked_bgra_sha256,live_bgra_sha256"))?;
 for id in ids.iter().copied(){
  let a=c.frame(id,scale)?;let b=serial.render(id,scale)?;
  eq(&a,&b,id)?;
  need(c.poll().state==2&&!c.diagnostic_resources().0,"ready cache fell back to real time")?;
  let (bytes,entries)=c.diagnostic_cache();
  need(bytes<=16*1024*1024&&entries<=512,"bounded baked LRU regressed")?;
  let ah=format!("{:x}",Sha256::digest(&a.pixels));let bh=format!("{:x}",Sha256::digest(&b.pixels));
  io(writeln!(ledger,"{id:08x},{},{},{},{},{ah},{bh}",a.width,a.height,a.x,a.y))?;
  for v in [id,a.width,a.height,a.x as u32,a.y as u32]{all.update(v.to_le_bytes());}
  all.update((a.pixels.len()as u64).to_le_bytes());all.update(&a.pixels);
 }
 io(ledger.flush())?;drop(serial);drop(c);
 need(hash(&path)?==ready_sha,"actual cache reads rewrote committed file")?;
 let summary=json!({"mode":mode,"coat":coat,"scale":scale,"frames":expected,"architecture":std::env::consts::ARCH,
  "pack_sha256":ready_sha,"sidecar":if side.exists(){Some(hash(&side)?)}else{None},
  "pack_bytes":io(fs::metadata(&path))?.len(),"asset_sha256":m2::embedded::EMBEDDED_PACK_SHA256,
  "frames_bgra_crop_sha256":format!("{:x}",all.finalize()),"ready_ms":ready_ms,
  "pool_chosen":pool.0,"pool_live_at_ready":pool.1,"pool_elapsed_ms":pool.2,
  "first_state":first.state,"exact":expected,"physical_win11_tested":false});
 io(fs::write(output.join("summary.json"),serde_json::to_string_pretty(&summary).unwrap()))?;
 println!("{}",summary);Ok(())
}
