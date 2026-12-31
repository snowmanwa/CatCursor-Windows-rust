#![allow(dead_code,non_snake_case)]
//! Windows-only production background cache QA. This example never creates
//! the desktop pet HWND, installs a system cursor, registers RawInput or
//! writes to the user's real LOCALAPPDATA. All files live under an exclusive
//! new QA run directory. Only original production renderer and cache execute.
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
fn main(){eprintln!("Windows Direct2D is required. No cache QA run was performed.");std::process::exit(2);}


#[cfg(windows)]mod qa{
use super::{cache::{FrameCache,BakeStatus},render::{Frame,RenderSession,frame_ids}};
use std::{collections::BTreeMap,ffi::c_void,fs::{self,File,OpenOptions},io::{Read,Write,Seek,BufReader,BufWriter},path::{Path,PathBuf},thread,time::{Duration,Instant,SystemTime,UNIX_EPOCH}};
type Q<T>=Result<T,String>;
#[cfg(not(target_arch="aarch64"))]const MAGIC:&[u8;8]=b"CCRP0009";
#[cfg(target_arch="aarch64")]const MAGIC:&[u8;8]=b"CCRA0009";
const BUDGET:usize=16*1024*1024;
const TIMEOUT:Duration=Duration::from_secs(20*60);
fn expected_count(coat:u8)->usize{match coat{0|1=>5192,12=>5554,13=>5531,14=>5520,2..=11=>1698,_=>0}}
fn io<T>(x:std::io::Result<T>)->Q<T>{x.map_err(|e|e.to_string())}
fn check(ok:bool,msg:impl Into<String>)->Q<()>{if ok{Ok(())}else{Err(msg.into())}}
const K:[u32;64]=[
 0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,
 0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,
 0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,
 0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,
 0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,
 0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,
 0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,
 0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2];
struct Sha{h:[u32;8],block:[u8;64],used:usize,bytes:u64}
impl Sha{
 fn new()->Self{Self{h:[0x6a09e667,0xbb67ae85,0x3c6ef372,0xa54ff53a,0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19],block:[0;64],used:0,bytes:0}}
 fn compress(&mut self){
  let mut w=[0u32;64];for(i,c)in self.block.chunks_exact(4).enumerate(){w[i]=u32::from_be_bytes(c.try_into().unwrap());}
  for i in 16..64{let a=w[i-15];let b=w[i-2];let s0=a.rotate_right(7)^a.rotate_right(18)^(a>>3);let s1=b.rotate_right(17)^b.rotate_right(19)^(b>>10);w[i]=w[i-16].wrapping_add(s0).wrapping_add(w[i-7]).wrapping_add(s1);}
  let[mut a,mut b,mut c,mut d,mut e,mut f,mut g,mut h]=self.h;
  for i in 0..64{let s1=e.rotate_right(6)^e.rotate_right(11)^e.rotate_right(25);let ch=(e&f)^(!e&g);let t1=h.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);let s0=a.rotate_right(2)^a.rotate_right(13)^a.rotate_right(22);let maj=(a&b)^(a&c)^(b&c);let t2=s0.wrapping_add(maj);h=g;g=f;f=e;e=d.wrapping_add(t1);d=c;c=b;b=a;a=t1.wrapping_add(t2);}
  for(i,x)in[a,b,c,d,e,f,g,h].into_iter().enumerate(){self.h[i]=self.h[i].wrapping_add(x);}
 }
 fn update(&mut self,mut x:&[u8]){self.bytes+=x.len()as u64;while !x.is_empty(){let n=(64-self.used).min(x.len());self.block[self.used..self.used+n].copy_from_slice(&x[..n]);self.used+=n;x=&x[n..];if self.used==64{self.compress();self.used=0;}}}
 fn finish(mut self)->String{let bits=self.bytes*8;self.update(&[0x80]);while self.used!=56{self.update(&[0]);}self.update(&bits.to_be_bytes());let mut s=String::new();for h in self.h{use std::fmt::Write;write!(s,"{h:08x}").unwrap();}s}
}
fn sha(x:&[u8])->String{let mut s=Sha::new();s.update(x);s.finish()}
fn file_sha(p:&Path)->Q<String>{let mut f=io(File::open(p))?;let mut s=Sha::new();let mut b=[0u8;65536];loop{let n=io(f.read(&mut b))?;if n==0{break;}s.update(&b[..n]);}Ok(s.finish())}
fn sha_selftest()->Q<()>{
 check(sha(b"")=="e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","SHA-256 empty known vector")?;
 check(sha(b"abc")=="ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","SHA-256 abc known vector")?;
 let mut s=Sha::new();for _ in 0..1000{s.update(&[b'a';1000]);}
 check(s.finish()=="cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0","SHA-256 million-a known vector")
}

fn put_u32(w:&mut impl Write,v:u32)->Q<()>{io(w.write_all(&v.to_le_bytes()))}
fn read_u32(r:&mut impl Read)->Q<u32>{let mut x=[0u8;4];io(r.read_exact(&mut x))?;Ok(u32::from_le_bytes(x))}
fn read_u64(r:&mut impl Read)->Q<u64>{let mut x=[0u8;8];io(r.read_exact(&mut x))?;Ok(u64::from_le_bytes(x))}
struct Pack{r:BufReader<File>,size:u64}
impl Pack{
 fn open(p:&Path,coat:u8,scale:f64)->Q<Self>{
  let f=io(File::open(p))?;let size=io(f.metadata())?.len();let mut r=BufReader::new(f);let mut m=[0;8];io(r.read_exact(&mut m))?;
  check(&m==MAGIC,"not a v9 pack")?;check(read_u32(&mut r)?==coat as u32,"pack coat mismatch")?;
  check(read_u64(&mut r)?==scale.to_bits(),"pack scale bits mismatch")?;check(read_u32(&mut r)?==expected_count(coat) as u32,"pack frame count")?;
  let mut asset_sha=[0u8;64];io(r.read_exact(&mut asset_sha))?;
  check(asset_sha.as_slice()==crate::m2::embedded::EMBEDDED_PACK_SHA256.as_bytes(),"pack asset SHA mismatch")?;
  Ok(Self{r,size})
 }
 fn frame(&mut self,expected:u32)->Q<Frame>{
  let id=read_u32(&mut self.r)?;let x=read_u32(&mut self.r)? as i32;let y=read_u32(&mut self.r)? as i32;let w=read_u32(&mut self.r)?;let h=read_u32(&mut self.r)?;let n=read_u32(&mut self.r)? as usize;
  check(id==expected,format!("pack order mismatch: {id:#x} != {expected:#x}"))?;
  check(w>0&&h>0&&w<=1024&&h<=1024&&n>=24&&n<=5*1024*1024&&x.unsigned_abs()<=4096&&y.unsigned_abs()<=4096,"bad pack record bounds")?;
  check(io(self.r.stream_position())?+n as u64<=self.size,"truncated pack data")?;
  let mut png=vec![0;n];io(self.r.read_exact(&mut png))?;
  check(png[..8]==[137,80,78,71,13,10,26,10]&&png[16..20]==w.to_be_bytes()&&png[20..24]==h.to_be_bytes(),"wrong PNG head")?;
  let p=tiny_skia::Pixmap::decode_png(&png).map_err(|e|e.to_string())?;
  check(p.width()==w&&p.height()==h,"decoded PNG size mismatch")?;
  let mut bgra=p.data().to_vec();for c in bgra.chunks_exact_mut(4){c.swap(0,2);}
  Frame::from_pixels(w,h,x,y,bgra)
 }
 fn finished(&mut self)->Q<()>{check(io(self.r.stream_position())?==self.size,"unparsed cache trailing bytes")}
}
fn shape(f:&Frame)->(u32,u32,i32,i32){(f.width,f.height,f.x,f.y)}
fn eq(a:&Frame,b:&Frame,id:u32,what:&str)->Q<()>{check(shape(a)==shape(b),format!("{what} shape mismatch id={id:#x}: {:?} != {:?}",shape(a),shape(b)))?;check(a.pixels==b.pixels,format!("{what} BGRA mismatch id={id:#x}; live={} other={}",sha(&a.pixels),sha(&b.pixels)))}

#[repr(C)]#[derive(Default)]struct Pmc{cb:u32,page_faults:u32,peak_ws:usize,ws:usize,qp:usize,p:usize,qnp:usize,np:usize,pagefile:usize,peak_pagefile:usize,private:usize}
#[repr(C)]#[derive(Clone,Copy,Default)]struct Ft{lo:u32,hi:u32}
#[link(name="kernel32")]extern "system"{fn GetCurrentProcess()->*mut c_void;fn K32GetProcessMemoryInfo(h:*mut c_void,c:*mut Pmc,size:u32)->i32;fn GetProcessTimes(h:*mut c_void,creation:*mut Ft,exit:*mut Ft,kernel:*mut Ft,user:*mut Ft)->i32;fn GetProcessHandleCount(h:*mut c_void,n:*mut u32)->i32;}
#[link(name="user32")]extern "system"{fn GetGuiResources(h:*mut c_void,flags:u32)->u32;}
#[derive(Clone,Copy)]struct Sample{private:usize,ws:usize,cpu:f64,gdi:u32,user:u32,handles:u32}
fn sample()->Q<Sample>{
 let mut p=Pmc::default();p.cb=std::mem::size_of::<Pmc>()as u32;
 let mut h=0;let mut a=Ft::default();let mut b=a;let mut k=a;let mut u=a;
 let proc=unsafe{GetCurrentProcess()};let cb=p.cb;check(unsafe{K32GetProcessMemoryInfo(proc,&mut p,cb)}!=0,"process memory sample failed")?;
 check(unsafe{GetProcessTimes(proc,&mut a,&mut b,&mut k,&mut u)}!=0,"process CPU sample failed")?;
 check(unsafe{GetProcessHandleCount(proc,&mut h)}!=0,"process handle sample failed")?;
 let ticks=|t:Ft|((t.hi as u64)<<32)|(t.lo as u64);
 Ok(Sample{private:p.private,ws:p.ws,cpu:(ticks(k)+ticks(u))as f64/1e7,gdi:unsafe{GetGuiResources(proc,0)},user:unsafe{GetGuiResources(proc,1)},handles:h})
}
fn mib(b:usize)->f64{b as f64/1048576.}
fn new_run(parent:&Path)->Q<PathBuf>{
 io(fs::create_dir_all(parent))?;let n=SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos();
 let run=io(parent.canonicalize())?.join(format!("parallel-bake-{}-{n}",std::process::id()));io(fs::create_dir(&run))?;Ok(run)
}
fn isolate(run:&Path,label:&str)->Q<PathBuf>{
 // Exclusive local process variable; previous FrameCache must be dropped/joined.
 let home=run.join(label);io(fs::create_dir(&home))?;
 check(home.starts_with(run),"isolated path outside QA directory")?;
 std::env::set_var("LOCALAPPDATA",&home);
 Ok(home.join("CatCursorPure").join(crate::cache::cache_namespace()))
}
fn path(root:&Path,coat:u8,scale:f64)->PathBuf{root.join(format!("cat-{coat}-{:016x}.ccrp",scale.to_bits()))}
fn staging(root:&Path)->Q<usize>{
 if !root.is_dir(){return Ok(0)}
 let mut n=0;for e in io(fs::read_dir(root))?{let e=io(e)?;if e.file_name().to_string_lossy().starts_with("staging-"){n+=1;}}Ok(n)
}
fn budget(c:&FrameCache)->Q<()> {let(b,n)=c.diagnostic_cache();check(b<=BUDGET&&n<=512,format!("baked LRU budget exceeded {b} {n}"))}
fn status(c:&mut FrameCache,coat:u8,scale:f64)->Q<BakeStatus>{let s=c.poll();check(s.coat==coat as i32&&s.scale.to_bits()==scale.to_bits()&&s.total==expected_count(coat)as i32,format!("wrong target {s:?}"))?;check(s.done>=0&&s.done<=s.total,"invalid progress bounds")?;Ok(s)}
fn old_fixture(root:&Path,coat:u8,scale:f64)->Q<Vec<(PathBuf,String,SystemTime)>>{
 // Synthetic complete old-format sentinels, NOT previous-renderer evidence.
 // Production v9 must ignore/preserve both v7 and v8 regardless of key.
 let mut rows=Vec::new();
 for (version,magic) in [(7,b"CCRP0007"),(8,b"CCRP0008")]{
  let d=root.parent().unwrap().join(format!("frame-cache-v{version}"));io(fs::create_dir_all(&d))?;
  let p=path(&d,coat,scale);let mut f=BufWriter::new(io(OpenOptions::new().write(true).create_new(true).open(&p))?);
  let m=tiny_skia::Pixmap::from_vec(vec![255,0,255,255],tiny_skia::IntSize::from_wh(1,1).unwrap()).ok_or("fixture")?.encode_png().map_err(|e|e.to_string())?;
  io(f.write_all(magic))?;put_u32(&mut f,coat as u32)?;io(f.write_all(&scale.to_bits().to_le_bytes()))?;put_u32(&mut f,expected_count(coat)as u32)?;
  for id in frame_ids(coat){for x in [id,0,0,1,1,m.len()as u32]{put_u32(&mut f,x)?;}io(f.write_all(&m))?;}io(f.flush())?;drop(f);
  let stamp=io(io(fs::metadata(&p))?.modified())?;let hash=file_sha(&p)?;rows.push((p,hash,stamp));
 }
 Ok(rows)
}
fn old_unchanged(rows:&[(PathBuf,String,SystemTime)])->Q<()>{
 for f in rows{
  check(file_sha(&f.0)?==f.1&&io(io(fs::metadata(&f.0))?.modified())?==f.2,format!("old sentinel was changed or pruned: {}",f.0.display()))?;
 }
 Ok(())
}
#[derive(Clone,Debug,PartialEq,Eq)] struct Finger{w:u32,h:u32,x:i32,y:i32,hash:String}
fn finger(f:&Frame)->Finger{Finger{w:f.width,h:f.height,x:f.x,y:f.y,hash:sha(&f.pixels)}}
fn same(id:u32,a:&Finger,b:&Finger,context:&str)->Q<()>{check(a==b,format!("{context} first divergent {id:08x}: {a:?} versus {b:?}"))}
fn write_frame(w:&mut impl Write,id:u32,v:&Finger)->Q<()>{io(writeln!(w,"{id:08x},{},{},{},{},{}",v.w,v.h,v.x,v.y,v.hash))}
fn warm_sample(c:&mut FrameCache,coat:u8,scale:f64,expected:&BTreeMap<u32,Finger>)->Q<(f64,f64)>{
 c.clear();let ids=frame_ids(coat);
 for i in 0..96{
  let id=ids[i*(ids.len()-1)/95];let f=c.frame(id,scale)?;same(id,&expected[&id],&finger(&f),"warm sample")?;
  check(c.poll().state==2&&!c.diagnostic_resources().0,"ready cache fallback/native session")?;budget(c)?;
 }
 // Isolated module short steady window. Not a 20-minute physical desktop app.
 let mut avg=0.;let mut peak=0usize;
 for _ in 0..40{let s=sample()?;avg+=mib(s.private);peak=peak.max(s.private);thread::sleep(Duration::from_millis(100));}
 Ok((avg/40.,mib(peak)))
}
fn run_matrix(parent:&Path,coat:u8,scale:f64)->Q<()> {
 sha_selftest()?;let ids=frame_ids(coat);check(ids.len()==expected_count(coat)&&!ids.is_empty(),"unexpected target list")?;
 let root=new_run(parent)?;
 let mut summary=BufWriter::new(io(File::create(root.join("speed-summary.csv")))?);
 io(writeln!(summary,"coat,scale,scale_bits,count,logical_cores,requested_workers,observed_workers,max_live_workers,wall_seconds,internal_ms,pack_bytes,pack_sha256,process_cpu_seconds,process_cpu_one_core_pct,bake_start_private_mib,bake_peak_sampled_private_mib,bake_peak_sampled_working_mib,ready_private_mib,warm96_private_mean_mib,warm96_private_peak_mib,fresh_warm_ms,settled_handles,gdi,user"))?;
 let mut expected=BTreeMap::new();let mut pack_sha=String::new();
 for workers in [1usize,2,4,6] {
  let dir=isolate(&root,&format!("w{workers}"))?;let old=old_fixture(&dir,coat,scale)?;
  let p=path(&dir,coat,scale);check(!p.exists(),"not a cold exact-size bake")?;
  let mut c=FrameCache::new();c.set_qa_worker_count(workers)?;let base=sample()?;let start=Instant::now();
  c.set_baked(true);c.set_target(coat,scale);
  let(mut max_live,mut peak,mut peak_ws,mut prev,mut next_progress)=(0,base.private,base.ws,0,100);
  let mut timeline=BufWriter::new(io(File::create(root.join(format!("w{workers}-cold-samples.csv"))))?);
  io(writeln!(timeline,"wall_ms,done,total,state,chosen,live,private_mib,working_mib,cpu_s,handles,gdi,user"))?;
  let (ready,chosen,internal_ms,now)=loop{
   let s=status(&mut c,coat,scale)?;let(ch,n,ms)=c.diagnostic_bake_pool();let e=sample()?;
   max_live=max_live.max(n);peak=peak.max(e.private);peak_ws=peak_ws.max(e.ws);
   check(n<=workers&&s.done>=prev,"worker/progress contract violated")?;prev=s.done;
   io(writeln!(timeline,"{:.3},{},{},{},{ch},{n},{:.5},{:.5},{:.5},{},{},{}",start.elapsed().as_secs_f64()*1000.,s.done,s.total,s.state,mib(e.private),mib(e.ws),e.cpu,e.handles,e.gdi,e.user))?;
   if s.done>=next_progress{println!("w{workers} coat={coat} {}/{} live={n}",s.done,s.total);next_progress=s.done+100;}
   if s.state==2{check(n==0&&ch==workers&&s.done==s.total,"ready before all workers joined/full count or wrong pool size")?;break(s,ch,ms,e);}
   check(s.state==1&&start.elapsed()<TIMEOUT,format!("cold bake failed or timed out {s:?}"))?;
   thread::sleep(Duration::from_millis(20));
  };
  let wall=start.elapsed().as_secs_f64();io(timeline.flush())?;check(max_live==workers,format!("not all {workers} actual worker threads observed (max={max_live})"))?;
  check(c.diagnostic_resources()==(false,true,true),"native session/worker handoff after cold readiness")?;check(!crate::m2::embedded::embedded_pack_is_loaded(),"decoded asset retained after cold readiness")?;
  check(staging(&dir)?==0&&p.exists()&&ready.done==expected_count(coat)as i32,"incomplete publication or orphan staging")?;
  let hp=file_sha(&p)?;let bytes=io(fs::metadata(&p))?.len();if workers==1{pack_sha=hp.clone()}else{check(pack_sha==hp,format!("canonical pack order/PNG bytes differ at workers={workers}"))?;}
  let stamp=io(io(fs::metadata(&p))?.modified())?;let mut pack=Pack::open(&p,coat,scale)?;
  let mut frames=BufWriter::new(io(File::create(root.join(format!("w{workers}-frame-sha.csv"))))?);io(writeln!(frames,"id,width,height,x,y,bgra_sha256"))?;
  // At w1 independently run the real renderer in canonical order. All worker
  // variants decode *every* persisted PNG and compare shape+raw BGRA SHA.
  let mut direct=if workers==1{Some(RenderSession::new()?)}else{None};
  for id in ids.iter().copied(){
   let d=pack.frame(id)?;let f=finger(&d);
   if let Some(ref mut session)=direct{let q=session.render(id,scale)?;same(id,&finger(&q),&f,"w1 independent serial renderer")?;check(expected.insert(id,f.clone()).is_none(),"duplicate ID")?;}
   else{same(id,&expected[&id],&f,"parallel pack per-ID")?;}
   write_frame(&mut frames,id,&f)?;
   // Exercise actual cache API, independently of our parser.
   let a=c.frame(id,scale)?;same(id,&f,&finger(&a),"FrameCache actual disk path")?;check(c.poll().state==2&&!c.diagnostic_resources().0,"disk fallback unexpectedly rendered")?;budget(&c)?;
  }
  drop(direct);pack.finished()?;drop(pack);io(frames.flush())?;
  check(expected.len()==ids.len(),"independent coverage incomplete")?;old_unchanged(&old)?;
  // Drop worker coordinator before fresh warm entry; this probes hot startup
  // avoiding native renderer or thread pool, and file identity/mtime.
  drop(c);check(staging(&dir)?==0,"staging left after drop")?;
  let mut hot=FrameCache::new();let t=Instant::now();hot.set_baked(true);hot.set_target(coat,scale);
  let h=hot.poll();let hot_ms=t.elapsed().as_secs_f64()*1000.;
  check(h.state==2&&h.done==h.total&&hot.diagnostic_resources()==(false,false,true)&&hot.diagnostic_bake_pool().1==0,"fresh exact pack did not use immediate warm path")?;check(!crate::m2::embedded::embedded_pack_is_loaded(),"warm startup retained decoded asset")?;
  let(steady,steady_peak)=warm_sample(&mut hot,coat,scale,&expected)?;let settled=sample()?;
  drop(hot);check(file_sha(&p)?==hp&&io(io(fs::metadata(&p))?.modified())?==stamp,"warm reads altered pack")?;old_unchanged(&old)?;
  let logical=thread::available_parallelism().map(|n|n.get()).unwrap_or(0);
  let cpu=now.cpu-base.cpu;
  io(writeln!(summary,"{coat},{scale:.17},{:016x},{},{logical},{workers},{chosen},{max_live},{wall:.6},{internal_ms},{bytes},{hp},{cpu:.6},{:.5},{:.5},{:.5},{:.5},{:.5},{steady:.5},{steady_peak:.5},{hot_ms:.5},{},{},{}",scale.to_bits(),ids.len(),100.*cpu/wall,mib(base.private),mib(peak),mib(peak_ws),mib(now.private),settled.handles,settled.gdi,settled.user))?;
  io(summary.flush())?;
  println!("PASS coat={coat} workers={workers} n={} cold_wall={wall:.3}s cpu_seconds={cpu:.3} peak_private={:.2}MiB warm96_mean={steady:.2}MiB pack={hp}",ids.len(),mib(peak));
  // Preserve CSV, hashes and old sentinel; remove only our known generated
  // exact pack after validation to avoid exhausting hosted runner storage.
  io(fs::remove_file(&p))?;
 }
 if coat==11 {
  // Critical rabbit order independence: one session in reverse frame order,
  // another fresh session at shuffled order (fixed permutation).
  let mut a=RenderSession::new()?;let mut reverse=BufWriter::new(io(File::create(root.join("rabbit-reverse-sha.csv")))?);
  io(writeln!(reverse,"id,width,height,x,y,bgra_sha256"))?;
  for id in ids.iter().rev().copied(){let f=a.render(id,scale)?;let q=finger(&f);same(id,&expected[&id],&q,"rabbit reverse frame order")?;write_frame(&mut reverse,id,&q)?;}
  io(reverse.flush())?;drop(a);
  let mut a=RenderSession::new()?;let mut shuffle=BufWriter::new(io(File::create(root.join("rabbit-shuffle-sha.csv")))?);io(writeln!(shuffle,"id,width,height,x,y,bgra_sha256"))?;
  // 127 is coprime with 1698, covering all IDs once.
  check(ids.len()==1698,"unexpected rabbit count")?;
  for k in 0..ids.len(){let id=ids[(127*k)%ids.len()];let q=finger(&a.render(id,scale)?);same(id,&expected[&id],&q,"rabbit shuffled frame order")?;write_frame(&mut shuffle,id,&q)?;}
  io(shuffle.flush())?;
 }
 println!("PASS full 1/2/4/6 canonical pack, {} independent IDs per variant, v7 isolation, all decoded pixels/crops, hot reuse and 16 MiB LRU; coat={coat} scale={scale}",ids.len());Ok(())
}
fn wait_active(c:&mut FrameCache,coat:u8,scale:f64)->Q<BakeStatus>{
 let t=Instant::now();loop{let s=status(c,coat,scale)?;if s.state==1&&s.done>0&&s.done<s.total/2&&c.diagnostic_bake_pool().1>0{return Ok(s)}check(s.state==1&&t.elapsed()<Duration::from_secs(120),format!("couldn't observe true ongoing bake {s:?}"))?;thread::sleep(Duration::from_millis(1));}
}
fn wait_clean(c:&mut FrameCache,dir:&Path)->Q<()>{
 let t=Instant::now();loop{if c.diagnostic_bake_pool().1==0&&staging(dir)?==0{return Ok(())}check(t.elapsed()<Duration::from_secs(60),"workers or staging persisted when cancelled")?;thread::sleep(Duration::from_millis(20));}
}
fn wait_ready(c:&mut FrameCache,coat:u8,scale:f64)->Q<()>{
 let t=Instant::now();loop{let s=status(c,coat,scale)?;if s.state==2{check(s.done==s.total&&c.diagnostic_bake_pool().1==0,"premature ready")?;check(!crate::m2::embedded::embedded_pack_is_loaded(),"decoded pack retained after workers joined")?;return Ok(())}check(s.state==1&&t.elapsed()<TIMEOUT,format!("wait ready failure {s:?}"))?;thread::sleep(Duration::from_millis(20));}
}
fn lifecycle(parent:&Path)->Q<()>{
 let root=new_run(parent)?;let dir=isolate(&root,"lifecycle")?;let mut c=FrameCache::new(); // production default, no forcing.
 let old=old_fixture(&dir,0,0.275)?;
 let mut log=BufWriter::new(io(File::create(root.join("cancel-switch.csv")))?);
 io(writeln!(log,"switch,old_scale,new_scale,cancelled_done,set_target_ms,old_live_workers,old_chosen"))?;
 c.set_baked(true);let scales=[0.275,0.39,0.58,0.34375,0.4875,0.725,0.4125,0.585,0.87,0.48125,0.6825];
 c.set_target(0,scales[0]);let mut cancelled=Vec::new();
 for i in 0..10 {
  let s=wait_active(&mut c,0,scales[i])?;let(ch,live,_)=c.diagnostic_bake_pool();
  let logical=thread::available_parallelism().map(|n|n.get()).unwrap_or(0);let want=if logical==0{2}else{logical.saturating_sub(1).max(1).min(6)};check(ch==want,"default pool count mismatch")?;
  let t=Instant::now();c.set_target(0,scales[i+1]);let ms=t.elapsed().as_secs_f64()*1000.;
  io(writeln!(log,"{i},{:.17},{:.17},{},{ms:.4},{live},{ch}",scales[i],scales[i+1],s.done))?;
  cancelled.push(path(&dir,0,scales[i]));
 }
 wait_active(&mut c,0,scales[10])?;c.set_baked(false);cancelled.push(path(&dir,0,scales[10]));wait_clean(&mut c,&dir)?;drop(c);
 check(staging(&dir)?==0,"post-drop staging leak")?;for p in &cancelled{check(!p.exists(),format!("cancelled target committed {}",p.display()))?;}io(log.flush())?;old_unchanged(&old)?;
 // Valid default cold render with live foreground misses; then known scale reuse.
 let mut c=FrameCache::new();c.set_baked(true);c.set_target(6,0.275);
 let id=frame_ids(6)[0];let front=c.frame(id,0.275)?;wait_ready(&mut c,6,0.275)?;
 check(!c.diagnostic_resources().0,"foreground renderer not released at commit")?;
 c.clear();let disk=c.frame(id,0.275)?;eq(&front,&disk,id,"cold foreground vs committed determinate frame")?;drop(front);drop(disk);budget(&c)?;
 let pa=path(&dir,6,0.275);let ha=file_sha(&pa)?;let ta=io(io(fs::metadata(&pa))?.modified())?;
 c.set_target(6,0.39);wait_ready(&mut c,6,0.39)?;let pb=path(&dir,6,0.39);let hb=file_sha(&pb)?;
 let warm=Instant::now();c.set_target(6,0.275);check(c.poll().state==2&&!c.diagnostic_resources().0&&c.diagnostic_bake_pool().1==0,"old completed size must reuse immediately")?;let reuse_ms=warm.elapsed().as_secs_f64()*1000.;check(file_sha(&pa)?==ha&&file_sha(&pb)?==hb&&io(io(fs::metadata(&pa))?.modified())?==ta,"size reuse rewrote disk")?;
 let resources=sample()?;drop(c);old_unchanged(&old)?;
 // Fail real create_dir_all against private test file, no production hooks.
 let blocked=isolate(&root,"blocked")?;io(fs::create_dir_all(blocked.parent().unwrap()))?;io(fs::write(&blocked,b"QA blocking file"))?;
 let mut c=FrameCache::new();c.set_baked(true);c.set_target(6,0.275);let t=Instant::now();loop{let s=status(&mut c,6,0.275)?;if s.state==3{break}check(s.state==1&&t.elapsed()<Duration::from_secs(60),"disk failure not reported")?;thread::sleep(Duration::from_millis(10));}
 check(c.diagnostic_bake_pool().1==0&&io(fs::read(&blocked))?==b"QA blocking file","failed job touched blocking marker")?;
 c.cancel();io(fs::remove_file(&blocked))?;c.set_target(6,0.275);wait_ready(&mut c,6,0.275)?;
 check(path(&blocked,6,0.275).exists()&&staging(&blocked)?==0,"failed bake could not recover")?;drop(c);
 io(fs::write(root.join("lifecycle.json"),format!("{{\"cancelled_targets\":11,\"cancelled_final_files\":0,\"orphan_staging\":0,\"write_failure_reported\":true,\"recovered\":true,\"same_size_warm_ms\":{reuse_ms:.4},\"post_ready_handles\":{}}}\n",resources.handles)))?;
 println!("PASS default worker count, 10 in-flight target switches + disabled-bake cancellation, disk error and recovery, old v7/v8 untouched, 55->78->55 reused in {reuse_ms:.3} ms");Ok(())
}
pub fn main()->Q<()>{
 let a:Vec<String>=std::env::args().collect();
 if a.len()==3&&a[1]=="--lifecycle"{return lifecycle(Path::new(&a[2]))}
 check(a.len()==4,"usage: v08_parallel_bake_qa output-dir coat scale OR --lifecycle output-dir")?;
 let coat:u8=a[2].parse().map_err(|_|"bad coat")?;let scale:f64=a[3].parse().map_err(|_|"bad scale")?;
 check(coat<15&&scale.is_finite()&&scale>0.&&scale<=2.32,"bad target")?;
 run_matrix(Path::new(&a[1]),coat,scale)
}
}
#[cfg(windows)]fn main(){{let asset=m2::embedded::embedded_pack().expect("embedded CatPack");clip_index::initialize_runtime(&asset).expect("pack runtime index");}if let Err(e)=qa::main(){eprintln!("PARALLEL BAKE QA FAIL: {e}");std::process::exit(1);}}
