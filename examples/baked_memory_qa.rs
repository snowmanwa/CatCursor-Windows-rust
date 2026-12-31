#![allow(dead_code,non_snake_case)]
// Actual cache lifecycle/PrivateUsage probe. Never touches desktop cursor/audio/window.
// Copy to examples/baked_memory_qa.rs on top of baked-lifecycle.patch.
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
#[cfg(not(windows))]fn main(){eprintln!("Windows only");std::process::exit(2);}

#[cfg(windows)]mod qa {
use super::{cache::{BakeStatus,FrameCache},render::{Frame,frame_ids},clip_index::META};
use std::{ffi::c_void,fs::{self,File},io::{Write,Read},path::{Path,PathBuf},rc::Rc,thread,time::{Instant,Duration,SystemTime,UNIX_EPOCH}};
type Q<T>=Result<T,String>;
const MARKER:&str="catcursor-baked-memory-qa-v7";
const BUDGET:usize=16*1024*1024;
fn expected_count(coat:u8)->usize{match coat{0|1=>5192,12=>5554,13=>5531,14=>5520,2..=11=>1698,_=>0}}
fn io<T>(r:std::io::Result<T>)->Q<T>{r.map_err(|e|e.to_string())}
fn check(b:bool,msg:impl Into<String>)->Q<()>{if b{Ok(())}else{Err(msg.into())}}
#[repr(C)]#[derive(Default)]struct Pmc{cb:u32,page_faults:u32,peak_ws:usize,ws:usize,qp:usize,p:usize,qnp:usize,np:usize,pagefile:usize,peak_pagefile:usize,private:usize}
#[link(name="kernel32")]extern "system"{fn GetCurrentProcess()->*mut c_void;fn K32GetProcessMemoryInfo(h:*mut c_void,c:*mut Pmc,size:u32)->i32;}
#[link(name="user32")]extern "system"{fn GetGuiResources(h:*mut c_void,flags:u32)->u32;}
#[link(name="kernel32")]extern "system"{fn GetProcessHandleCount(h:*mut c_void,n:*mut u32)->i32;}
fn gui_handles()->Q<(u32,u32,u32)>{let h=unsafe{GetCurrentProcess()};let mut n=0;check(unsafe{GetProcessHandleCount(h,&mut n)}!=0,"GetProcessHandleCount failed")?;Ok((unsafe{GetGuiResources(h,0)},unsafe{GetGuiResources(h,1)},n))}
fn memory()->Q<Pmc>{let mut p=Pmc::default();p.cb=std::mem::size_of::<Pmc>() as u32;let ok=unsafe{K32GetProcessMemoryInfo(GetCurrentProcess(),&mut p,std::mem::size_of::<Pmc>()as u32)};check(ok!=0,"K32GetProcessMemoryInfo failed")?;Ok(p)}
fn csv(path:&Path)->Q<File>{let mut f=io(File::create(path))?;io(writeln!(f,"phase,elapsed_ms,private_bytes,private_mib,working_set_bytes,foreground_native,worker_started,disk_ready,lru_bytes,lru_entries,bake_state,bake_done,gdi,user,handles"))?;Ok(f)}
fn measure(f:&mut File,t:Instant,label:&str,c:&FrameCache,s:BakeStatus)->Q<()>{
 let m=memory()?;let(n,w,d)=c.diagnostic_resources();let(b,e)=c.diagnostic_cache();let (gdi,user,handles)=gui_handles()?;
 io(writeln!(f,"{label},{:.3},{},{:.3},{},{n},{w},{d},{b},{e},{},{},{gdi},{user},{handles}",t.elapsed().as_secs_f64()*1000.,m.private,m.private as f64/1048576.,m.ws,s.state,s.done))
}
fn equal(a:&Frame,b:&Frame)->bool{(a.width,a.height,a.x,a.y)==(b.width,b.height,b.x,b.y)&&a.pixels==b.pixels}
fn new_run(parent:&Path)->Q<PathBuf>{io(fs::create_dir_all(parent))?;let p=io(parent.canonicalize())?;let n=SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos();let run=p.join(format!("baked-memory-{}-{n}",std::process::id()));io(fs::create_dir(&run))?;io(fs::write(run.join("marker.txt"),MARKER))?;io(fs::create_dir(run.join("localappdata")))?;Ok(run)}
fn isolate(run:&Path)->Q<PathBuf>{check(run.file_name().and_then(|p|p.to_str()).map_or(false,|p|p.starts_with("baked-memory-")),"not an exclusive QA run directory")?;check(io(fs::read_to_string(run.join("marker.txt")))?==MARKER,"bad marker")?;let p=io(run.join("localappdata").canonicalize())?;std::env::set_var("LOCALAPPDATA",&p);Ok(p.join("CatCursorPure").join("frame-cache-v7"))}
fn pack(root:&Path,coat:u8,scale:f64)->PathBuf{root.join(format!("cat-{coat}-{:016x}.ccrp",scale.to_bits()))}
fn staged(root:&Path)->Q<usize>{if !root.exists(){return Ok(0)}let mut n=0;for e in io(fs::read_dir(root))?{let e=io(e)?;if e.file_name().to_string_lossy().starts_with("staging-"){n+=1;}}Ok(n)}
fn wait_ready(c:&mut FrameCache)->Q<BakeStatus>{let start=Instant::now();loop{let s=c.poll();if s.state==2{check(expected_count(s.coat as u8)>0&&s.done==expected_count(s.coat as u8) as i32&&s.total==s.done,"incomplete pack")?;return Ok(s)}check(s.state==1,format!("bake failed: {s:?}"))?;check(start.elapsed()<Duration::from_secs(20*60),"bake timeout")?;thread::sleep(Duration::from_millis(20));}}
fn wait_active(c:&mut FrameCache)->Q<BakeStatus>{let t=Instant::now();loop{let s=c.poll();if s.state==1&&s.done>0&&s.done<s.total{return Ok(s)}check(s.state==1&&t.elapsed()<Duration::from_secs(120),format!("could not observe active bake {s:?}"))?;thread::sleep(Duration::from_millis(1));}}
fn wait_staged_clean(root:&Path)->Q<()>{let t=Instant::now();while staged(root)?>0{check(t.elapsed()<Duration::from_secs(60),"staging cleanup timeout")?;thread::sleep(Duration::from_millis(20));}Ok(())}
fn sample_id(i:usize,coat:u8)->u32{let ids=frame_ids(coat);ids[i*(ids.len()-1)/95]}
// Actual cat and yarn requests share the precise native size/DPI scale.
fn samples(c:&mut FrameCache,path:&Path,scale:f64,coat:u8)->Q<()>{
 let mut out=io(File::create(path))?;
 for i in 0..96{let id=sample_id(i,coat);let f=c.frame(id,scale)?;for v in [id,f.width,f.height,f.x as u32,f.y as u32,f.pixels.len()as u32]{io(out.write_all(&v.to_le_bytes()))?;}io(out.write_all(&f.pixels))?;check(!c.diagnostic_resources().0&&c.poll().state==2,"ready pack fell back to native renderer")?;}
 io(out.flush())
}
fn files_equal(a:&Path,b:&Path)->Q<bool>{let mut a=io(File::open(a))?;let mut b=io(File::open(b))?;let(mut x,mut y)=([0u8;65536],[0u8;65536]);loop{let n=io(a.read(&mut x))?;let m=io(b.read(&mut y))?;if n!=m||x[..n]!=y[..m]{return Ok(false)}if n==0{return Ok(true)}}}
fn assert_budget(c:&FrameCache)->Q<()>{let(b,n)=c.diagnostic_cache();check(b<=BUDGET&&n<=512,format!("baked LRU budget exceeded {b} bytes {n} entries"))}
fn warm(run:&Path,scale:f64,coat:u8)->Q<()>{
 let t=Instant::now();let root=isolate(run)?;let path=pack(&root,coat,scale);let old=io(fs::metadata(&path))?;let old_mtime=io(old.modified())?;let old_len=old.len();
 let mut log=csv(&run.join("warm-memory.csv"))?;let mut c=FrameCache::new();let s=c.poll();measure(&mut log,t,"startup",&c,s)?;
 let start=Instant::now();c.set_baked(true);c.set_target(coat,scale);
 let s=c.poll();check(s.state==2&&s.done==expected_count(coat) as i32&&c.diagnostic_resources()==(false,false,true),"warm pack was not immediately ready without worker/native")?;
 measure(&mut log,t,"warm_pack_ready",&c,s)?;println!("warm exact pack inspection {:.3}ms",start.elapsed().as_secs_f64()*1000.);
 samples(&mut c,&run.join("warm-samples.bin"),scale,coat)?;assert_budget(&c)?;let s=c.poll();measure(&mut log,t,"warm_96_disk_frames",&c,s)?;
 check(files_equal(&run.join("cold-samples.bin"),&run.join("warm-samples.bin"))?,"cold/warm raw cropped BGRA mismatch")?;
 // Toggle the real-time path on in the same process. Force one genuine miss,
 // then re-enable baked mode with already-committed pack. The live hot entry
 // remains the same Rc; foreground RenderSession must be completely dropped.
 c.set_baked(false);c.clear();let id=sample_id(0,coat);let f=c.frame(id,scale)?;check(c.diagnostic_resources()==(true,false,false),"realtime miss did not create front session")?;
 let s=c.poll();measure(&mut log,t,"switch_realtime",&c,s)?;
 c.set_baked(true);c.set_target(coat,scale);let s=c.poll();
 check(c.diagnostic_resources()==(false,false,true)&&s.state==2,"warm toggle retained front native or started worker")?;
 let same=c.frame(id,scale)?;check(Rc::ptr_eq(&f,&same),"hot logical cache entry discarded on warm toggle")?;drop(f);drop(same);
 assert_budget(&c)?;let s=c.poll();measure(&mut log,t,"switch_back_warm",&c,s)?;
 // Real active worker cancellation, switched to existing pack on same thread.
 let other=if coat==1{0}else{1};c.set_target(other,scale);let active=wait_active(&mut c)?;measure(&mut log,t,"cold_other_coat_active",&c,active)?;
 c.set_target(coat,scale);let s=c.poll();check(s.state==2&&c.diagnostic_resources()==(false,true,true),"existing pack not immediately adopted during active cancellation")?;
 wait_staged_clean(&root)?;thread::sleep(Duration::from_secs(5));
 check(!pack(&root,other,scale).exists(),"cancelled coat published final pack")?;let s=c.poll();measure(&mut log,t,"cancelled_worker_idle_5s",&c,s)?;
 check(io(fs::metadata(&path))?.len()==old_len&&io(io(fs::metadata(&path))?.modified())?==old_mtime,"warm reads rewrote committed pack")?;
 assert_budget(&c)?;check(staged(&root)?==0,"orphan staging after warm switch")?;
 println!("PASS warm: immediate disk-ready, no initial worker/native, exact 96 frames, hot entry retained, cancellation clean.");
 // Repeated production target switching: render every coat once each round,
 // then return to the previously committed selected small-size cache.
 // This exercises real renderer and worker cancellation, not dummy allocations.
 let initial=gui_handles()?;let mut passes=Vec::new();
 for pass in 0..3{
  for next in 0..15u8{c.set_target(next,scale);let f=c.frame(sample_id(0,next),scale)?;check(f.width>0&&f.height>0,"empty switched skin")?;drop(f);
   c.set_target(coat,scale);let s=c.poll();check(s.state==2&&!c.diagnostic_resources().0,"switch back to ready cache retained foreground native")?;assert_budget(&c)?;
   let f=c.frame(sample_id(1,coat),scale)?;drop(f);check(!c.diagnostic_resources().0,"warm frame fallback during switch")?;
  }
  wait_staged_clean(&root)?;thread::sleep(Duration::from_secs(5));
  let s=c.poll();measure(&mut log,t,&format!("all15_round{}_settled",pass+1),&c,s)?;
  passes.push(memory()?.private as f64/1048576.);
 }
 // Record settled private memory distribution after real 45 coat changes.
 // This process is an isolated module probe; it is not the desktop app.
 let mut total=0.;let mut max=0.0f64;
 for _ in 0..40{let s=c.poll();let m=memory()?.private as f64/1048576.;total+=m;max=max.max(m);measure(&mut log,t,"all15_post_switch_steady",&c,s)?;thread::sleep(Duration::from_millis(250));}
 let handles=gui_handles()?;assert_budget(&c)?;check(!c.diagnostic_resources().0,"steady after all15 switch retained native renderer")?;
 check(staged(&root)?==0,"orphan staging after all skin switches")?;
 check(io(fs::metadata(&path))?.len()==old_len&&io(io(fs::metadata(&path))?.modified())?==old_mtime,"switch rewrote committed pack")?;
 println!("PASS actual renders for all 15 coats x3; settled private MiB {:?}; steady40 mean={:.3}, peak={max:.3}; GDI/USER/handles initial={initial:?}, final={handles:?}; no foreground session and LRU <=16MiB",passes,total/40.);
 Ok(())
}
fn cold(parent:&Path,scale:f64,coat:u8)->Q<()>{
 let t=Instant::now();let run=new_run(parent)?;println!("run={}",run.display());let root=isolate(&run)?;
 let mut log=csv(&run.join("cold-memory.csv"))?;let mut c=FrameCache::new();let s=c.poll();measure(&mut log,t,"startup",&c,s)?;
 c.set_baked(true);c.set_target(coat,scale);
 let id=sample_id(0,coat);let seed=c.frame(id,scale)?;let s=c.poll();
 check(s.state==1&&c.diagnostic_resources()==(true,true,false),"cold start did not exercise realtime+worker")?;
 measure(&mut log,t,"cold_first_front_frame",&c,s)?;
 let active=wait_active(&mut c)?;measure(&mut log,t,"cold_background_active",&c,active)?;
 let s=wait_ready(&mut c)?;check(c.diagnostic_resources()==(false,true,true),"cold ready retained native or lost worker")?;
 let cached=c.frame(id,scale)?;check(Rc::ptr_eq(&seed,&cached),"cold ready unexpectedly cleared logical cache")?;drop(cached);
 measure(&mut log,t,"cold_ready_native_dropped",&c,s)?;
 thread::sleep(Duration::from_secs(5));let s=c.poll();measure(&mut log,t,"cold_ready_idle_5s",&c,s)?;
 // QA-only clear to force independent persisted decoding. Production handoff
 // leaves hot entries intact; the check above proves this.
 c.clear();let disk=c.frame(id,scale)?;check(equal(&seed,&disk),"actual cold front and committed exact frame differ")?;drop(seed);drop(disk);
 samples(&mut c,&run.join("cold-samples.bin"),scale,coat)?;assert_budget(&c)?;let s=c.poll();measure(&mut log,t,"cold_96_disk_frames",&c,s)?;
 drop(c);check(staged(&root)?==0,"orphan cold staging file")?;
 let exe=io(std::env::current_exe())?;let status=io(std::process::Command::new(exe).arg("--warm").arg(&run).arg(scale.to_string()).arg(coat.to_string()).status())?;
 check(status.success(),"warm child failed")?;println!("PASS cold+warm scale={scale:.8} size=55 (DPI factor {:.4})",scale*200./55.);Ok(())
}
pub fn main()->Q<()>{
 let a:Vec<String>=std::env::args().collect();
 check((3..=5).contains(&a.len()),"usage: baked_memory_qa output-parent small-55-DPI-scale [coat] OR --warm run-directory scale coat")?;
 let (scale,coat) = if a.len()==5&&a[1]=="--warm"{(&a[3],a[4].parse::<u8>().map_err(|_|"invalid coat")?)}else if a.len()==4{(&a[2],a[3].parse::<u8>().map_err(|_|"invalid coat")?)}else{(&a[2],0)};
 let scale:f64=scale.parse().map_err(|_|"invalid scale")?;check(scale.is_finite()&&scale>0.&&scale<=4.64,"scale out of range")?;
 check(expected_count(coat)>0&&frame_ids(coat).len()==expected_count(coat),"wrong coat/frame count")?;
 if a.len()==5&&a[1]=="--warm"{warm(Path::new(&a[2]),scale,coat)}else if a.len()==3||a.len()==4{cold(Path::new(&a[1]),scale,coat)}else{Err("bad arguments".into())}
}
}
#[cfg(windows)]fn main(){{let asset=m2::embedded::embedded_pack().expect("embedded CatPack");clip_index::initialize_runtime(&asset).expect("pack runtime index");}if let Err(e)=qa::main(){eprintln!("BAKED LIFECYCLE QA FAIL: {e}");std::process::exit(1);}}
