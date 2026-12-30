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
#[path="../src/yarn_draw.rs"]mod yarn_draw;
#[path="../src/rig_render.rs"]mod rig_render;
#[path="../src/render.rs"]mod render;
#[path="../src/cache.rs"]mod cache;
#[cfg(windows)]#[path="../src/d2d.rs"]mod d2d;

#[cfg(not(windows))]
fn main(){eprintln!("Windows Direct2D is required. No cache QA run was performed.");std::process::exit(2);}

#[cfg(windows)]
mod qa{
use super::{cache::{FrameCache,BakeStatus},render::{Frame,RenderSession,frame_ids},clip_index::META,pose,animal_hooks,animals_gen};
use std::{fs::{self,File,OpenOptions},io::{Read,Write,Seek,SeekFrom,BufReader,BufWriter,BufRead},path::{Path,PathBuf},thread,time::{Duration,Instant,SystemTime,UNIX_EPOCH}};
fn expected_count(coat:u8)->usize{match coat{0|1=>5192,12=>5554,13=>5531,14=>5520,2..=11=>1698,_=>0}}
fn legacy_ids(coat:u8)->Vec<u32>{let mut ids=Vec::new();for kind in 0..16{let m=META[kind];for local in 0..m.count*m.dirs{ids.push((kind as u32)<<16|(coat as u32)<<12|local);}}for f in 0..32{ids.push(16<<16|f);ids.push(17<<16|f);}ids}
const SCALE:f64=0.34375; // Actual 55px/200 at 125% DPI: v0.5 rounded this to .3438.
const MAGIC:&[u8;8]=b"CCRP0007";
const MARKER:&str="CatCursor-production-cache-QA-v7";
const TIMEOUT:Duration=Duration::from_secs(20*60);
type Q<T>=Result<T,String>;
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

fn new_run(parent:&Path)->Q<PathBuf>{
 io(fs::create_dir_all(parent))?;let parent=io(parent.canonicalize())?;
 let n=SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos();
 let run=parent.join(format!("cache-qa-{}-{n}",std::process::id()));
 io(fs::create_dir(&run))?;
 io(fs::write(run.join("qa-marker.txt"),MARKER))?;
 io(fs::create_dir(run.join("localappdata")))?;
 Ok(run)
}
fn isolate(run:&Path)->Q<PathBuf>{
 check(run.file_name().and_then(|s|s.to_str()).map_or(false,|s|s.starts_with("cache-qa-")),"Not a cache QA run directory")?;
 check(io(fs::read_to_string(run.join("qa-marker.txt")))?==MARKER,"Invalid/missing QA marker")?;
 let isolated=io(run.join("localappdata").canonicalize())?;
 let real=std::env::var_os("LOCALAPPDATA").and_then(|p|PathBuf::from(p).canonicalize().ok());
 // Warm child inherits already-isolated environment. Never choose a user's actual cache path.
 if real.as_ref()==Some(&isolated){check(std::env::var_os("CATCURSOR_CACHE_QA_CHILD").as_deref()==Some(std::ffi::OsStr::new(MARKER)),"Expected isolated child env")?;}
 std::env::set_var("LOCALAPPDATA",&isolated);
 check(std::env::var_os("LOCALAPPDATA").map(PathBuf::from)==Some(isolated.clone()),"Unable to isolate process-local cache root")?;
 Ok(isolated.join("CatCursorPure").join("frame-cache-v7"))
}
fn pack_path(root:&Path,coat:u8,scale:f64)->PathBuf{root.join(format!("cat-{coat}-{:016x}.ccrp",scale.to_bits()))}
fn staged(root:&Path)->Q<usize>{
 if !root.exists(){return Ok(0);}let mut n=0;for e in io(fs::read_dir(root))?{let e=io(e)?;let name=e.file_name();if name.to_str().map_or(false,|s|s.starts_with("staging-")&&s.ends_with(".tmp")){n+=1;}}Ok(n)
}
fn wait_clean(root:&Path)->Q<()>{let start=Instant::now();while staged(root)?>0{if start.elapsed()>Duration::from_secs(60){return Err("cancelled staging files persisted >60s".into());}thread::sleep(Duration::from_millis(20));}Ok(())}
fn ready(c:&mut FrameCache,coat:u8,scale:f64,label:&str)->Q<(BakeStatus,f64)>{
 let start=Instant::now();let mut last=0;
 loop{let s=c.poll();check(s.coat==coat as i32&&s.scale.to_bits()==scale.to_bits()&&s.total==expected_count(coat) as i32,format!("{label}: wrong bake target/status {s:?}"))?;
 match s.state{2=>{check(s.done==expected_count(coat) as i32,"ready with incomplete frame count")?;return Ok((s,start.elapsed().as_secs_f64()));},1=>{},_=>return Err(format!("{label}: bake not ready, state {s:?}"))}
 if s.done>=last+100{println!("{label}: {}/{}",s.done,s.total);last=s.done;}
 if start.elapsed()>TIMEOUT{return Err(format!("{label}: timeout {s:?}"));}thread::sleep(Duration::from_millis(20));}
}
fn in_progress(c:&mut FrameCache,coat:u8,scale:f64)->Q<BakeStatus>{
 let start=Instant::now();
 loop{let s=c.poll();check(s.coat==coat as i32&&s.scale.to_bits()==scale.to_bits()&&s.total==expected_count(coat) as i32,format!("wrong active target {s:?}"))?;
 if s.state==1&&s.done>0&&s.done<s.total{return Ok(s);}
 if s.state!=1{return Err(format!("could not observe real ongoing bake {s:?}"));}
 if start.elapsed()>Duration::from_secs(120){return Err(format!("no real frame bakes within 120s {s:?}"));}thread::sleep(Duration::from_millis(1));}
}

fn put_u32(w:&mut impl Write,v:u32)->Q<()>{io(w.write_all(&v.to_le_bytes()))}
fn read_u32(r:&mut impl Read)->Q<u32>{let mut x=[0u8;4];io(r.read_exact(&mut x))?;Ok(u32::from_le_bytes(x))}
fn read_u64(r:&mut impl Read)->Q<u64>{let mut x=[0u8;8];io(r.read_exact(&mut x))?;Ok(u64::from_le_bytes(x))}
fn old_pack(p:&Path,magic:&[u8;8])->Q<()>{
 // Structurally valid v0.2/v0.3 old cache format with deliberate marker pixels,
 // complete 1698 records. It is a test sentinel, not an old game's rendered frames.
 let mut f=BufWriter::new(io(OpenOptions::new().write(true).create_new(true).open(p))?);
 let x=tiny_skia::Pixmap::from_vec(vec![255,0,255,255],tiny_skia::IntSize::from_wh(1,1).unwrap()).ok_or("old sentinel PNG")?;
 let png=x.encode_png().map_err(|e|e.to_string())?;
 io(f.write_all(magic))?;put_u32(&mut f,0)?;
 if magic==b"CCRP0006"{io(f.write_all(&SCALE.to_bits().to_le_bytes()))?;}else{put_u32(&mut f,(SCALE*10000.).round()as u32)?;}
 put_u32(&mut f,1698)?;
 for id in legacy_ids(0){for v in[id,0,0,1,1,png.len()as u32]{put_u32(&mut f,v)?;}io(f.write_all(&png))?;}io(f.flush())?;Ok(())
}
struct Pack{r:BufReader<File>,size:u64}
impl Pack{
 fn open(p:&Path,coat:u8,scale:f64)->Q<Self>{
  let f=io(File::open(p))?;let size=io(f.metadata())?.len();let mut r=BufReader::new(f);let mut m=[0;8];io(r.read_exact(&mut m))?;
  check(&m==MAGIC,"not a v7 pack")?;check(read_u32(&mut r)?==coat as u32,"pack coat mismatch")?;
  check(read_u64(&mut r)?==scale.to_bits(),"pack scale bits mismatch")?;check(read_u32(&mut r)?==expected_count(coat) as u32,"pack frame count")?;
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
fn alpha(f:&Frame)->[u64;256]{let mut h=[0u64;256];for p in f.pixels.chunks_exact(4){h[p[3]as usize]+=1;}h}
fn aggregate_alpha(h:&[u64;256])->(u64,u64,u64,u64){(h[0],h[1..255].iter().sum(),h[255],h.iter().sum())}
fn write_hist(p:&Path,h:&[u64;256])->Q<()>{
 let mut w=BufWriter::new(io(File::create(p))?);io(writeln!(w,"alpha,count"))?;for(i,c)in h.iter().enumerate(){io(writeln!(w,"{i},{c}"))?;}io(w.flush())
}
struct PixelStats{hist:[u64;256],pixels:u64,bytes:u64,frames:u32,alpha_frames:u32}
impl PixelStats{
 fn new()->Self{Self{hist:[0;256],pixels:0,bytes:0,frames:0,alpha_frames:0}}
 fn add(&mut self,f:&Frame)->[u64;256]{let h=alpha(f);for i in 0..256{self.hist[i]+=h[i];}let(_,partial,_,total)=aggregate_alpha(&h);self.pixels+=total;self.bytes+=f.pixels.len()as u64;self.frames+=1;if partial>0{self.alpha_frames+=1;}h}
}

fn compare(c:&mut FrameCache,run:&Path,path:&Path,coat:u8)->Q<(PixelStats,f64,f64,f64)>{
 // Production cache's public API: no changes to its implementation.
 // poll() took published Disk; clear() guarantees no previous memory entries;
 // independent Pack checks every on-disk ID and readable PNG. A production
 // Disk read error sets state=3, which is checked after every frame.
 let mut p=Pack::open(path,coat,SCALE)?;let mut w=BufWriter::new(io(File::create(run.join("frame-sha256.csv")))?);
 io(writeln!(w,"id,kind,dir,frame,width,height,x,y,bgra_bytes,alpha0,alpha1to254,alpha16,alpha36,alpha255,direct_sha256,disk_png_sha256,cache_api_sha256"))?;
 let mut s=RenderSession::new()?;c.clear();
 let mut stats=PixelStats::new();let(mut render_s,mut persisted_s,mut cache_s)=(0.,0.,0.);
 for(i,id)in frame_ids(coat).into_iter().enumerate(){
  let t=Instant::now();let direct=s.render(id,SCALE)?;render_s+=t.elapsed().as_secs_f64();
  let t=Instant::now();let disk=p.frame(id)?;persisted_s+=t.elapsed().as_secs_f64();
  let t=Instant::now();let cached=c.frame(id,SCALE)?;cache_s+=t.elapsed().as_secs_f64();
  eq(&direct,&disk,id,"independent persisted PNG")?;eq(&direct,&cached,id,"production FrameCache read")?;
  check(c.poll().state==2&&!c.diagnostic_resources().0,"unexpected cache failure/fallback/native session")?;let(b,n)=c.diagnostic_cache();check(b<=16*1024*1024&&n<=512,"16 MiB / 512-entry cache budget exceeded")?;
  let h=stats.add(&direct);let(z,partial,opaque,_)=aggregate_alpha(&h);
  let kind=(id>>16)as usize;let local=id&4095;let m=crate::clip_index::ALL_CLIPS[kind].meta_for(((id>>12)&15)as u8).ok_or("invalid coat/clip")?;
  io(writeln!(w,"{id:08x},{},{},{},{},{},{},{},{},{z},{partial},{},{},{opaque},{},{},{}",m.key,local/m.count,local%m.count,direct.width,direct.height,direct.x,direct.y,direct.pixels.len(),h[16],h[36],sha(&direct.pixels),sha(&disk.pixels),sha(&cached.pixels)))?;
  if (i+1)%100==0{println!("full realtime/disk/API compare {}/{}",i+1,expected_count(coat));}
 }
 p.finished()?;io(w.flush())?;check(stats.frames==expected_count(coat) as u32&&stats.alpha_frames>0,"incomplete full comparison/no alpha coverage")?;
 write_hist(&run.join("alpha-histogram.csv"),&stats.hist)?;
 Ok((stats,render_s,persisted_s,cache_s))
}

fn warm(run:&Path,coat:u8)->Q<()>{
 sha_selftest()?;let root=isolate(run)?;let path=pack_path(&root,coat,SCALE);
 let expected=io(fs::read_to_string(run.join("cache-sha.txt")))?;check(file_sha(&path)?==expected.trim(),"restart input pack SHA mismatch")?;let before_mtime=io(io(fs::metadata(&path))?.modified())?;
 let mut c=FrameCache::new();let t=Instant::now();c.set_baked(true);c.set_target(coat,SCALE);let(_,wait_s)=ready(&mut c,coat,SCALE,"restart inspect")?;let init_s=t.elapsed().as_secs_f64();check(c.diagnostic_resources()==(false,false,true),"warm startup unexpectedly creates native session/worker")?;c.clear();
 let mut all=Pack::open(&path,coat,SCALE)?;let mut csv=BufReader::new(io(File::open(run.join("frame-sha256.csv")))?).lines();csv.next().ok_or("missing comparison CSV header")?.map_err(|e|e.to_string())?;
 let mut out=BufWriter::new(io(File::create(run.join("warm-sha256.csv")))?);io(writeln!(out,"id,width,height,x,y,bgra_sha256"))?;
 let(mut api_s,mut raw_s)=(0.,0.);let mut frames=0;let mut s=PixelStats::new();
 for id in frame_ids(coat){
  let line=csv.next().ok_or("missing cold expected row")?.map_err(|e|e.to_string())?;let row:Vec<_>=line.split(',').collect();check(row.len()==17&&u32::from_str_radix(row[0],16).ok()==Some(id),"cold row format/order")?;
  let t=Instant::now();let cached=c.frame(id,SCALE)?;api_s+=t.elapsed().as_secs_f64();
  let t=Instant::now();let disk=all.frame(id)?;raw_s+=t.elapsed().as_secs_f64();
  eq(&disk,&cached,id,"fresh process disk/API")?;
  let digest=sha(&cached.pixels);check(digest==row[14]&&digest==row[15]&&digest==row[16],format!("warm SHA mismatch {id:#x}"))?;
  check(row[4].parse::<u32>().ok()==Some(cached.width)&&row[5].parse::<u32>().ok()==Some(cached.height)&&row[6].parse::<i32>().ok()==Some(cached.x)&&row[7].parse::<i32>().ok()==Some(cached.y),"warm shape mismatch")?;
  check(c.poll().state==2&&c.diagnostic_resources()==(false,false,true),"warm read cache failed/fell back/created native resource")?;let(b,n)=c.diagnostic_cache();check(b<=16*1024*1024&&n<=512,"warm 16 MiB cache budget exceeded")?;s.add(&cached);frames+=1;
  io(writeln!(out,"{id:08x},{},{},{},{},{digest}",cached.width,cached.height,cached.x,cached.y))?;
 }
 all.finished()?;check(csv.next().is_none()&&frames==expected_count(coat),"warm restart incomplete count")?;io(out.flush())?;
 // Test exact vector pose mixing with no retained native session in a ready baked cache.
 // Use explicit target gait frame, shorten yaw seam via upstream advance_gait_pose.
 let legacy=(coat as u32)<<12;let prev=legacy|(1<<16)|(15*24);let target=legacy|(1<<16);
 let before_stats=c.diagnostic_cache();let mut mixed=c.gait_pose(prev,SCALE)?;let wanted=c.gait_pose(target,SCALE)?;
 check(c.diagnostic_resources()==(false,false,true),"raw gait pose unexpectedly creates native resources")?;
 crate::clip_index::advance_gait_pose(&mut mixed,&wanted,0.5);
 let smooth=c.smoothed_frame(target,&mixed,SCALE)?;
 check(c.diagnostic_resources()==(true,false,true)&&c.diagnostic_cache()==before_stats,"smoothed gait did not use transient-only native/no-LRU path")?;
 let mut independent=RenderSession::new()?;let drawn=independent.render_smoothed_gait(target,&mixed,SCALE)?;eq(&smooth,&drawn,target,"transient vector raster")?;
 let mut transient_csv=BufWriter::new(io(File::create(run.join("transient-gait-sha256.csv")))?);io(writeln!(transient_csv,"coat,target,scale,pose_channels,transient_bgra_sha256,direct_bgra_sha256"))?;
 io(writeln!(transient_csv,"{coat},{target:08x},{SCALE},70,{},{}",sha(&smooth.pixels),sha(&drawn.pixels)))?;io(transient_csv.flush())?;drop(independent);drop(drawn);drop(smooth);
 c.end_gait_transition();check(c.diagnostic_resources()==(false,false,true)&&c.diagnostic_cache()==before_stats,"transient native/entries leaked after pose transition")?;
 let stable=c.frame(target,SCALE)?;drop(stable);check(c.diagnostic_resources()==(false,false,true),"steady target recreated native session after transition")?;
 println!("PASS transient gait exact BGRA and immediate native release, no retained synthetic frame");
 drop(c);check(staged(&root)?==0,"warm reader generated staging cache")?;check(file_sha(&path)?==expected.trim(),"warm reading rewrote pack")?;check(io(io(fs::metadata(&path))?.modified())?==before_mtime,"warm reader modified pack timestamp")?;
 write_hist(&run.join("warm-alpha-histogram.csv"),&s.hist)?;
 io(fs::write(run.join("warm-summary.json"),format!("{{\"frames\":{frames},\"pixels\":{},\"bgra_bytes\":{},\"restart_inspect_seconds\":{wait_s:.6},\"restart_start_seconds\":{init_s:.6},\"warm_api_read_seconds\":{api_s:.6},\"independent_png_read_seconds\":{raw_s:.6},\"pack_unchanged\":true,\"disk_ready\":2,\"pixel_differences\":0}}\n",s.pixels,s.bytes)))?;
 println!("Warm process reopened {frames} actual disk frames, API {:.3}s",api_s);Ok(())
}

fn extra_samples(run:&Path,coat:u8)->Q<(usize,usize)>{
 // These exact scales are live-only samples, not extra full bakes.
 // Compare production FrameCache realtime-miss path against explicit renderer.
 let mut c=FrameCache::new();let mut sess=RenderSession::new()?;let mut w=BufWriter::new(io(File::create(run.join("extra-scales-sha256.csv")))?);
 io(writeln!(w,"scale,scale_bits,id,width,height,x,y,direct_sha256,cache_realtime_sha256"))?;
 let ids=frame_ids(coat);let mut sample:Vec<_>=[0,23,95,96,127,480,799,820,845,957,1180,1400,1490,1600,1633].iter().map(|&i|ids[i]).collect();
 // Include first/middle/last new rest/push frames and yarn tail, if present.
 if ids.len()>1698{for i in [1634,1634+(ids.len()-1698)/2,ids.len()-65]{sample.push(ids[i]);}}
 for i in [ids.len()-64,ids.len()-32,ids.len()-1]{sample.push(ids[i]);}let mut n=0;
 for scale in [0.48125,0.78,0.3438,SCALE]{
  for &id in &sample{let direct=sess.render(id,scale)?;let live=c.frame(id,scale)?;eq(&direct,&live,id,"unquantized realtime cache miss")?;io(writeln!(w,"{scale:.8},{:016x},{id:08x},{},{},{},{},{},{}",scale.to_bits(),direct.width,direct.height,direct.x,direct.y,sha(&direct.pixels),sha(&live.pixels)))?;n+=1;}
 }
 io(w.flush())?;
 // Probe source's stateful Rabbit lastFold independently. This does NOT imply
 // any arbitrary prior-frame ordering pixel equivalence; report differences.
 let coat=11u8;let skin=animals_gen::skin_at(coat as usize).ok_or("rabbit skin missing")?;
 let hook=animal_hooks::hooks_for_skin(skin).ok_or("rabbit hook missing")?;
 let ids=frame_ids(coat);let mut lo=(f64::INFINITY,0u32);let mut hi=(f64::NEG_INFINITY,0u32);
 for &id in &ids{let kind=(id>>16)as usize;if kind>=16{continue;}let m=META[kind];let local=id&4095;let yaw=if m.dirs==1{-pose::PI/4.}else{pose::TAU*(local/m.count)as f64/m.dirs as f64};let mut p=pose::make_frame_pose(m.key,local%m.count,m.count,yaw,Some(skin.coat));hook.pose(&mut p,&skin.spec);if p.rabTip<lo.0{lo=(p.rabTip,id);}if p.rabTip>hi.0{hi=(p.rabTip,id);}}
 check(lo.0.is_finite()&&hi.0.is_finite()&&lo.0<hi.0,"rabbit predecessor pose extremes missing")?;
 let mut w=BufWriter::new(io(File::create(run.join("rabbit-order-probe.csv")))?);io(writeln!(w,"target,prior_min_id,prior_min_fold,prior_max_id,prior_max_fold,shape_equal,bgra_equal,differing_pixels,min_sha256,max_sha256"))?;
 let(mut changed,mut total)=(0,0);
 for i in [0,23,95,96,127,480,799,820,845,957,1180,1400,1490,1600,1633]{
  let id=ids[i];sess.render(lo.1,SCALE)?;let a=sess.render(id,SCALE)?;sess.render(lo.1,SCALE)?;let a2=sess.render(id,SCALE)?;eq(&a,&a2,id,"same rabbit predecessor repeatability")?;
  sess.render(hi.1,SCALE)?;let b=sess.render(id,SCALE)?;
  let shape_ok=shape(&a)==shape(&b);let bgra_ok=a.pixels==b.pixels;let delta=if shape_ok{a.pixels.chunks_exact(4).zip(b.pixels.chunks_exact(4)).filter(|(x,y)|x!=y).count().to_string()}else{"NA".into()};
  if !shape_ok||!bgra_ok{changed+=1;}total+=1;
  io(writeln!(w,"{id:08x},{:08x},{:.17},{:08x},{:.17},{shape_ok},{bgra_ok},{delta},{},{}",lo.1,lo.0,hi.1,hi.0,sha(&a.pixels),sha(&b.pixels)))?;
 }
 io(w.flush())?;println!("Rabbit prior-frame order probe: {changed}/{total} differ (reported separately, not hidden)");Ok((n,changed))
}

pub fn run(parent:&Path,coat:u8)->Q<()>{
 sha_selftest()?;let run=new_run(parent)?;println!("QA output directory {}",run.display());let root=isolate(&run)?;io(fs::create_dir_all(&root))?;
 check(expected_count(coat)>0 && frame_ids(coat).len()==expected_count(coat),"wrong selected coat frame count")?;
 let old3=root.parent().unwrap().join("frame-cache-v3");let old5=root.parent().unwrap().join("frame-cache-v5");let old6=root.parent().unwrap().join("frame-cache-v6");io(fs::create_dir(&old3))?;io(fs::create_dir(&old5))?;io(fs::create_dir(&old6))?;
 let old_name=format!("cat-0-{}.ccrp",(SCALE*10000.).round()as u32);let p3=old3.join(&old_name);let p5=old5.join(&old_name);
 let p6=pack_path(&old6,0,SCALE);old_pack(&p3,b"CCRP0003")?;old_pack(&p5,b"CCRP0005")?;old_pack(&p6,b"CCRP0006")?;
 let h3=file_sha(&p3)?;let h5=file_sha(&p5)?;let h6=file_sha(&p6)?;
 let path=pack_path(&root,coat,SCALE);io(fs::copy(&p6,&path))?;let wrong_magic_sha=file_sha(&path)?;
 let mut c=FrameCache::new();c.set_baked(true);
 // Real active target switch: wait for actual first progress, not only pending status.
 let other=if coat==1{0}else{1};c.set_target(other,SCALE);let first=in_progress(&mut c,other,SCALE)?;
 c.set_target(coat,SCALE);let second=in_progress(&mut c,coat,SCALE)?;
 check(!pack_path(&root,other,SCALE).exists(),"cancelled other target published a final pack")?;
 c.cancel();check(c.poll().state==0,"cancel did not clear visible status")?;wait_clean(&root)?;
 check(!pack_path(&root,other,SCALE).exists(),"cancelled target left final pack")?;
 check(file_sha(&path)?==wrong_magic_sha,"cancelled selected attempt replaced committed old-magic sentinel")?;
 println!("Actual target switch and cancel: other {} frames, selected {} frames; clean staging",first.done,second.done);
 // Restart the same cancelled target, now complete its full pinned frame group.
 let begin=Instant::now();c.set_target(coat,SCALE);let(_,cold_wait_s)=ready(&mut c,coat,SCALE,"cold bake")?;let cold_s=begin.elapsed().as_secs_f64();
 check(staged(&root)?==0,"ready with orphan staging files")?;
 let hash=file_sha(&path)?;check(hash!=wrong_magic_sha,"old-magic target was not replaced")?;check(file_sha(&p3)?==h3&&file_sha(&p5)?==h5&&file_sha(&p6)?==h6,"old cache dirs changed")?;
 io(fs::write(run.join("cache-sha.txt"),format!("{hash}\n")))?;
 let size=io(fs::metadata(&path))?.len();
 let(stats,render_s,png_s,api_s)=compare(&mut c,&run,&path,coat)?;
 drop(c);check(file_sha(&path)?==hash,"full verification altered cache")?;
 // Spawn a wholly new process; it imports production cache state only via disk.
 let exe=io(std::env::current_exe())?;
 let status=io(std::process::Command::new(exe).arg("--warm").arg(&run).arg(coat.to_string()).env("CATCURSOR_CACHE_QA_CHILD",MARKER).status())?;
 check(status.success(),"fresh-process warm read failed")?;
 check(file_sha(&path)?==hash&&file_sha(&p3)?==h3&&file_sha(&p5)?==h5&&file_sha(&p6)?==h6,"warm restart touched old/cold cache files")?;
 let warmh=io(fs::read(run.join("warm-alpha-histogram.csv")))?;check(warmh==io(fs::read(run.join("alpha-histogram.csv")))?,"warm alpha histogram mismatch")?;
 let(extra,rabbit_changed)=extra_samples(&run,coat)?;
 let(z,partial,opaque,total)=aggregate_alpha(&stats.hist);
 check(total==stats.pixels&&partial>0,"alpha stats inconsistency")?;
 check(staged(&root)?==0,"orphan staging after all checks")?;
 io(fs::write(run.join("summary.json"),format!(concat!(
 "{{\"version\":\"CCRP0007\",\"coat\":{},\"scale\":{:.8},\"scale_bits\":\"{:016x}\",\"frames\":{},",
 "\"bgra_bytes\":{},\"pixels\":{},\"alpha0\":{},\"alpha1to254\":{},\"alpha16\":{},\"alpha36\":{},\"alpha255\":{},\"alpha_frames\":{},",
 "\"cold_bake_seconds\":{:.6},\"cold_ready_wait_seconds\":{:.6},\"realtime_render_seconds\":{:.6},\"independent_png_read_seconds\":{:.6},\"cache_api_read_seconds\":{:.6},",
 "\"cache_file_bytes\":{},\"cache_sha256\":\"{}\",\"cancelled_orange_done\":{},\"cancelled_black_done\":{},",
 "\"ready_state\":2,\"pixel_differences\":0,\"metadata_differences\":0,\"old_v3_unchanged\":true,\"old_v5_unchanged\":true,\"old_v6_unchanged\":true,\"wrong_magic_replaced\":true,\"staging_clean\":true,",
 "\"warm_child_ok\":true,\"extra_live_scale_samples\":{},\"rabbit_probe_cases\":15,\"rabbit_order_dependent_cases\":{} }}\n"),
 coat,SCALE,SCALE.to_bits(),stats.frames,stats.bytes,stats.pixels,z,partial,stats.hist[16],stats.hist[36],opaque,stats.alpha_frames,cold_s,cold_wait_s,render_s,png_s,api_s,size,hash,first.done,second.done,extra,rabbit_changed)))?;
 println!("PASS: full actual coat={coat} bake/disk/restart {} frames, {} BGRA bytes, partial alpha {}, cache {} bytes",stats.frames,stats.bytes,partial,size);Ok(())
}
pub fn speed(parent:&Path,coat:u8)->Q<()>{
 check(matches!(coat,0|14),"speed matrix coats 0/14 only")?;
 let run=new_run(parent)?;let root=isolate(&run)?;io(fs::create_dir_all(&root))?;
 let mut c=FrameCache::new();c.set_baked(true);
 let mut rows=BufWriter::new(io(File::create(run.join("speed.csv")))?);
 io(writeln!(rows,"coat,size_px,scale,frame_count,request_ms,wall_s,realtime_render_s,png_encode_s,pack_bytes,pack_sha256"))?;
 let mut hashes=vec![];
 for size in [55,78]{
  let scale=size as f64/200.;let path=pack_path(&root,coat,scale);
  let start=Instant::now();c.set_target(coat,scale);let request=start.elapsed().as_secs_f64()*1000.;
  let(_,wall)=ready(&mut c,coat,scale,"cold speed bake")?;
  check(staged(&root)?==0,"staging persisted after speed bake")?;
  let hash=file_sha(&path)?;let bytes=io(fs::metadata(&path))?.len();
  let mut direct=RenderSession::new()?;let mut pack=Pack::open(&path,coat,scale)?;
  let(mut render_s,mut encode_s)=(0.,0.);
  let mut exact=BufWriter::new(io(File::create(run.join(format!("size-{size}-exact.csv"))))?);
  io(writeln!(exact,"coat,size,id,width,height,x,y,live_sha256,cached_sha256"))?;
  for id in frame_ids(coat){
   let begin=Instant::now();let f=direct.render(id,scale)?;render_s+=begin.elapsed().as_secs_f64();
   let t=Instant::now();let mut rgba=f.pixels.clone();for p in rgba.chunks_exact_mut(4){p.swap(0,2)}let pix=tiny_skia::Pixmap::from_vec(rgba,tiny_skia::IntSize::from_wh(f.width,f.height).ok_or("dims")?).ok_or("pixmap")?;let png=pix.encode_png().map_err(|e|e.to_string())?;encode_s+=t.elapsed().as_secs_f64();check(!png.is_empty(),"empty PNG")?;
   let disk=pack.frame(id)?;eq(&f,&disk,id,"speed persisted pixels")?;
   let live=c.frame(id,scale)?;eq(&f,&live,id,"speed cache API pixels")?;
   check(c.poll().state==2&&!c.diagnostic_resources().0,"ready fell back to foreground native")?;
   let(b,n)=c.diagnostic_cache();check(b<=16*1024*1024&&n<=512,"LRU budget regressed")?;
   io(writeln!(exact,"{coat},{size},{id:08x},{},{},{},{},{},{}",f.width,f.height,f.x,f.y,sha(&f.pixels),sha(&live.pixels)))?;
  }
  pack.finished()?;io(exact.flush())?;
  io(writeln!(rows,"{coat},{size},{scale:.8},{},{request:.3},{wall:.6},{render_s:.6},{encode_s:.6},{bytes},{hash}",expected_count(coat)))?;
  println!("SPEED coat={coat} size={size} request_ms={request:.3} wall={wall:.6} render_probe={render_s:.6} PNG_probe={encode_s:.6} pack_bytes={bytes} SHA={hash}");
  hashes.push((path,hash));
 }
 let start=Instant::now();c.set_target(coat,0.275);check(c.poll().state==2&&!c.diagnostic_resources().0,"55-to-78-to-55 exact pack not warm")?;
 println!("SPEED switch 55->78->55 warm_ms={:.3}",start.elapsed().as_secs_f64()*1000.);
 drop(c);let start=Instant::now();let mut restarted=FrameCache::new();restarted.set_baked(true);restarted.set_target(coat,0.275);check(restarted.poll().state==2&&restarted.diagnostic_resources()==(false,false,true),"warm restart allocated native resources")?;
 println!("SPEED new FrameCache 55 warm_ms={:.3}",start.elapsed().as_secs_f64()*1000.);
 for(path,hash)in hashes{check(file_sha(&path)?==hash,"previous size pack modified/evicted")?;}
 io(rows.flush())?;Ok(())
}
pub fn main()->Q<()>{
 let a:Vec<_>=std::env::args_os().collect();
 if a.len()==4&&a[1]=="--speed"{let coat=a[3].to_string_lossy().parse::<u8>().map_err(|_|"bad coat")?;return speed(&PathBuf::from(&a[2]),coat);}
 if a.len()==4&&a[1]=="--warm"{let coat=a[3].to_string_lossy().parse::<u8>().map_err(|_|"bad coat")?;return warm(&PathBuf::from(&a[2]),coat);}
 if a.len()==2||a.len()==3{let coat=if a.len()==3{a[2].to_string_lossy().parse::<u8>().map_err(|_|"bad coat")?}else{0};return run(&PathBuf::from(&a[1]),coat);}
 Err("Usage: cache_qa.exe <output-parent-directory> [coat 0..14]".into())
}
}

#[cfg(windows)]fn main(){if let Err(e)=qa::main(){eprintln!("CACHE QA FAIL: {e}");std::process::exit(1);}}
