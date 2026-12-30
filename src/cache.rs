//! Versioned independent pure-Rust frame cache. Baking never runs on UI thread.
use crate::render::{self, Frame, frame_ids};
use std::{collections::HashMap,fs::{self,File,OpenOptions},io::{Read,Write,Seek,SeekFrom,BufReader,BufWriter},path::{Path,PathBuf},rc::Rc,sync::{Arc,Mutex,Condvar,atomic::{AtomicU64,Ordering}},thread};
// Pinned upstream bd5ee05331306d9ee756cff795179d7a9453f1e2 changed the rig and frame lists.
// Never consume, prune or rewrite a v6 pack. Preferences are version-independent.
const MAGIC: &[u8;8]=b"CCRP0007";
const REV:&str="frame-cache-v7";
const MAX_IMAGE:u32=1024;
const MAX_ENCODED:usize=5*1024*1024;
const MAX_FILE:u64=128*1024*1024;
const MAX_DISK:u64=160*1024*1024;
const MAX_MEM:usize=32*1024*1024;
// Use the original real-time 32 MiB pixel budget; baked mode accounts for actual retained capacity.
const MAX_BAKED_MEM:usize=16*1024*1024;
const MAX_ENTRIES:usize=512;
#[derive(Clone,Copy,Debug,Default)] pub struct BakeStatus {pub state:i32,pub total:i32,pub done:i32,pub coat:i32,pub scale:f64}
#[derive(Clone,Copy,Debug,Hash,PartialEq,Eq)] struct Target{coat:u8,scale:u64}
impl Target{fn new(coat:u8,scale:f64)->Option<Self>{if coat>14||!scale.is_finite()||scale<=0.||scale>20.{return None}Some(Self{coat,scale:scale.to_bits()})}fn value(self)->f64{f64::from_bits(self.scale)}fn file(self)->String{format!("cat-{}-{:016x}.ccrp",self.coat,self.scale)}}
#[derive(Clone,Copy)] struct Record{x:i32,y:i32,w:u32,h:u32,off:u64,len:u32}
struct Disk{path:PathBuf,records:HashMap<u32,Record>}
struct Entry{frame:Rc<Frame>,used:u64,bytes:usize}
struct Memory{entries:HashMap<(u32,u64),Entry>,bytes:usize,clock:u64,baked:bool}
impl Memory{
 fn new()->Self{Self{entries:HashMap::new(),bytes:0,clock:0,baked:false}}
 fn clear(&mut self){self.entries=HashMap::new();self.bytes=0;self.clock=0;}
 fn cost(f:&Frame,baked:bool)->usize{if baked{f.allocated_bytes().saturating_add(std::mem::size_of::<Entry>()).saturating_add(std::mem::size_of::<(u32,u64)>())}else{f.pixels.len()}}
 fn limit(&self)->usize{if self.baked{MAX_BAKED_MEM}else{MAX_MEM}}
 fn evict_oldest(&mut self)->bool{let Some(k)=self.entries.iter().min_by_key(|(_,v)|v.used).map(|(k,_)|*k)else{return false};if let Some(old)=self.entries.remove(&k){self.bytes=self.bytes.saturating_sub(old.bytes);true}else{false}}
 fn set_baked(&mut self,on:bool){
  if self.baked==on{return}self.baked=on;
  // Re-account existing entries in-place. Preserve the hot LRU entries and their timestamps.
  self.bytes=0;for e in self.entries.values_mut(){e.bytes=Self::cost(&e.frame,on);self.bytes=self.bytes.saturating_add(e.bytes);}
  let limit=self.limit();while self.bytes>limit||self.entries.len()>MAX_ENTRIES{if !self.evict_oldest(){break}}
 }
 fn get(&mut self,key:(u32,u64))->Option<Rc<Frame>>{self.clock=self.clock.wrapping_add(1);let e=self.entries.get_mut(&key)?;e.used=self.clock;Some(e.frame.clone())}
 fn put(&mut self,key:(u32,u64),frame:Rc<Frame>){
  let n=Self::cost(&frame,self.baked);let limit=self.limit();if n>limit{return}
  if let Some(old)=self.entries.remove(&key){self.bytes=self.bytes.saturating_sub(old.bytes)}
  while self.bytes.saturating_add(n)>limit||self.entries.len()>=MAX_ENTRIES{if !self.evict_oldest(){break}}
  self.clock=self.clock.wrapping_add(1);self.bytes+=n;self.entries.insert(key,Entry{frame,used:self.clock,bytes:n});
 }
}
#[derive(Clone,Copy)] struct Job{generation:u64,target:Target}
struct Signal{pending:Option<Job>,stop:bool,status:BakeStatus,ready:Option<(u64,Disk)>}
struct Shared{generation:AtomicU64,signal:Mutex<Signal>,wake:Condvar}
fn lock(s:&Shared)->std::sync::MutexGuard<'_,Signal>{s.signal.lock().unwrap_or_else(|e|e.into_inner())}
fn active(s:&Shared,j:Job)->bool{s.generation.load(Ordering::Acquire)==j.generation}
fn root_dir()->Option<PathBuf>{std::env::var_os("LOCALAPPDATA").filter(|v|!v.is_empty()).map(|p|PathBuf::from(p).join("CatCursorPure").join(REV))}
fn ioerr(e:std::io::Error)->String{e.to_string()}
fn read_u32(f:&mut impl Read)->Result<u32,String>{let mut b=[0;4];f.read_exact(&mut b).map_err(ioerr)?;Ok(u32::from_le_bytes(b))}
fn write_u32(f:&mut impl Write,v:u32)->Result<(),String>{f.write_all(&v.to_le_bytes()).map_err(ioerr)}
fn read_u64(f:&mut impl Read)->Result<u64,String>{let mut b=[0;8];f.read_exact(&mut b).map_err(ioerr)?;Ok(u64::from_le_bytes(b))}
fn write_u64(f:&mut impl Write,v:u64)->Result<(),String>{f.write_all(&v.to_le_bytes()).map_err(ioerr)}
fn valid_dims(w:u32,h:u32)->bool{w>0&&h>0&&w<=MAX_IMAGE&&h<=MAX_IMAGE}
fn png_size(data:&[u8],w:u32,h:u32)->bool{data.len()>=24&&data[..8]==[137,80,78,71,13,10,26,10]&&data[8..16]==[0,0,0,13,73,72,68,82]&&data[16..20]==w.to_be_bytes()&&data[20..24]==h.to_be_bytes()}
fn encode(frame:&Frame)->Result<Vec<u8>,String>{if !valid_dims(frame.width,frame.height)||frame.pixels.len()!=frame.width as usize*frame.height as usize*4{return Err("invalid renderer frame".into())}let mut rgba=frame.pixels.clone();for p in rgba.chunks_exact_mut(4){p.swap(0,2)}let size=tiny_skia::IntSize::from_wh(frame.width,frame.height).ok_or("invalid frame size")?;let pix=tiny_skia::Pixmap::from_vec(rgba,size).ok_or("invalid pixel buffer")?;let bytes=pix.encode_png().map_err(|e|e.to_string())?;if bytes.len()>MAX_ENCODED{return Err("frame PNG too large".into())}Ok(bytes)}
fn decode(data:&[u8],r:Record)->Result<Frame,String>{if !valid_dims(r.w,r.h)||!png_size(data,r.w,r.h){return Err("invalid cached PNG".into())}let pix=tiny_skia::Pixmap::decode_png(data).map_err(|e|e.to_string())?;if pix.width()!=r.w||pix.height()!=r.h{return Err("cache dimension mismatch".into())}let mut bgra=pix.take();for p in bgra.chunks_exact_mut(4){p.swap(0,2)}Frame::from_pixels(r.w,r.h,r.x,r.y,bgra)}
fn inspect(path:&Path,t:Target)->Result<Disk,String>{let f=File::open(path).map_err(ioerr)?;let size=f.metadata().map_err(ioerr)?.len();let mut f=BufReader::with_capacity(64*1024,f);if size>MAX_FILE||size<24{return Err("invalid cache length".into())}let mut magic=[0;8];f.read_exact(&mut magic).map_err(ioerr)?;let ids=frame_ids(t.coat);if &magic!=MAGIC||read_u32(&mut f)?!=t.coat as u32||read_u64(&mut f)?!=t.scale||read_u32(&mut f)?!=ids.len() as u32{return Err("unsupported cache header".into())}let mut records=HashMap::with_capacity(ids.len());let mut next_offset=24u64;for expected in ids{let id=read_u32(&mut f)?;let x=read_u32(&mut f)? as i32;let y=read_u32(&mut f)? as i32;let w=read_u32(&mut f)?;let h=read_u32(&mut f)?;let len=read_u32(&mut f)?;let off=next_offset.checked_add(24).ok_or("cache offset overflow")?;let end=off.checked_add(len as u64).ok_or("cache overflow")?;if id!=expected||!valid_dims(w,h)||x.unsigned_abs()>4096||y.unsigned_abs()>4096||len<24||len as usize>MAX_ENCODED||end>size{return Err("invalid cache record".into())}let mut header=[0;24];f.read_exact(&mut header).map_err(ioerr)?;if !png_size(&header,w,h){return Err("invalid cache PNG header".into())}records.insert(id,Record{x,y,w,h,off,len});f.seek_relative((len-24) as i64).map_err(ioerr)?;next_offset=end;}if next_offset!=size{return Err("unexpected cache trailing data".into())}Ok(Disk{path:path.to_owned(),records})}
impl Disk{fn load(&self,id:u32)->Result<Option<Frame>,String>{let Some(r)=self.records.get(&id).copied()else{return Ok(None)};let mut f=File::open(&self.path).map_err(ioerr)?;f.seek(SeekFrom::Start(r.off)).map_err(ioerr)?;let mut data=vec![0;r.len as usize];f.read_exact(&mut data).map_err(ioerr)?;decode(&data,r).map(Some)}}
fn prune(dir:&Path,keep:&Path){let Ok(entries)=fs::read_dir(dir)else{return};let mut items:Vec<_>=entries.flatten().filter_map(|e|{let p=e.path();let n=p.file_name()?.to_str()?;if !n.starts_with("cat-")||!n.ends_with(".ccrp"){return None}let m=e.metadata().ok()?;if !m.is_file(){return None}Some((m.modified().ok(),m.len(),p))}).collect();items.sort_by_key(|e|e.0);let mut bytes=items.iter().map(|x|x.1).sum::<u64>();let mut n=items.len();for (_,size,path) in items{if bytes<=MAX_DISK&&n<=8{break}if path!=keep&&fs::remove_file(path).is_ok(){bytes=bytes.saturating_sub(size);n-=1}}}
// Once a staging file is created, remove it on every error/cancellation/panic.
// The worker's catch_unwind keeps the UI state coherent and accepts the next job.
struct StagingGuard(Option<PathBuf>);
impl Drop for StagingGuard{fn drop(&mut self){if let Some(path)=self.0.take(){let _=fs::remove_file(path);}}}
fn bake(s:&Shared,j:Job,dir:&Path,session:&mut Option<render::RenderSession>,history:(f64,i32))->Result<Disk,String>{fs::create_dir_all(dir).map_err(ioerr)?;let path=dir.join(j.target.file());if let Ok(d)=inspect(&path,j.target){return Ok(d)}let ids=frame_ids(j.target.coat);let temp=dir.join(format!("staging-{}-{}.tmp",std::process::id(),j.generation));let result=(||->Result<Disk,String>{let mut staging=StagingGuard(None);let raw=OpenOptions::new().write(true).create_new(true).open(&temp).map_err(ioerr)?;let mut f=BufWriter::with_capacity(64*1024,raw);staging.0=Some(temp.clone());let mut written=24u64;f.write_all(MAGIC).map_err(ioerr)?;write_u32(&mut f,j.target.coat as u32)?;write_u64(&mut f,j.target.scale)?;write_u32(&mut f,ids.len() as u32)?;for (i,id) in ids.into_iter().enumerate(){if !active(s,j){return Err("cancelled".into())}if session.is_none(){*session=Some(render::RenderSession::with_canvas_history(history)?);}let frame=session.as_mut().unwrap().render_bake(id,j.target.value())?;let data=encode(&frame)?;written=written.checked_add(24+data.len() as u64).ok_or("cache size overflow")?;if written>MAX_FILE{return Err("baked data exceeds disk limit".into())}for v in [id,frame.x as u32,frame.y as u32,frame.width,frame.height,data.len() as u32]{write_u32(&mut f,v)?}f.write_all(&data).map_err(ioerr)?;{let mut a=lock(s);if active(s,j){a.status.done=(i+1) as i32}}if i%8==7{thread::yield_now()}}f.flush().map_err(ioerr)?;f.get_ref().sync_all().map_err(ioerr)?;drop(f);if !active(s,j){return Err("cancelled".into())}let mut d=inspect(&temp,j.target)?;if !active(s,j){return Err("cancelled".into())}if path.exists(){if let Ok(d)=inspect(&path,j.target){return Ok(d)}fs::remove_file(&path).map_err(ioerr)?}fs::rename(&temp,&path).map_err(ioerr)?;d.path=path.clone();prune(dir,&path);Ok(d)})();result}
fn worker(s:Arc<Shared>,dir:Option<PathBuf>){
 let mut session:Option<render::RenderSession>=None;
 let mut history=(0.,0);
 loop {
  let j={let mut g=lock(&s);while g.pending.is_none()&&!g.stop{g=s.wake.wait(g).unwrap_or_else(|e|e.into_inner())}if g.stop{return}g.pending.take().unwrap()};
  let d=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||dir.as_deref().ok_or_else(||"LOCALAPPDATA unavailable".to_string()).and_then(|p|bake(&s,j,p,&mut session,history)))).unwrap_or_else(|_|{session=None;history=(0.,0);Err("renderer panicked in background bake".into())});
  // Finish/cancel: drop all device, rig, command and COM resources on their
  // owning worker thread BEFORE publishing ready. Keep only scalar canvas
  // history; retain this same thread (including Rabbit's intentional TLS).
  if let Some(r)=session.take(){history=r.canvas_history();drop(r);}
  let mut g=lock(&s);if !active(&s,j){continue}
  match d{Ok(d)=>{g.status.state=2;g.status.done=g.status.total;g.ready=Some((j.generation,d))},Err(_)=>{g.status.state=3;g.ready=None}}
 }
}
pub struct FrameCache{mem:Memory,baked:bool,target:Option<Target>,disk:Option<Disk>,shared:Arc<Shared>,worker_started:bool,worker_handle:Option<thread::JoinHandle<()>>,session:Option<render::RenderSession>,transient_session:Option<render::RenderSession>,canvas_history:(f64,i32)}
impl Default for FrameCache{fn default()->Self{Self::new()}}
impl FrameCache{
 pub fn new()->Self{Self{mem:Memory::new(),baked:false,target:None,disk:None,shared:Arc::new(Shared{generation:AtomicU64::new(0),signal:Mutex::new(Signal{pending:None,stop:false,status:BakeStatus::default(),ready:None}),wake:Condvar::new()}),worker_started:false,worker_handle:None,session:None,transient_session:None,canvas_history:(0.,0)}}
 pub fn set_baked(&mut self,on:bool){if self.baked==on{return}self.baked=on;self.mem.set_baked(on);let target=self.target;self.cancel();self.target=target;if on{if let Some(t)=target{self.start(t)}}}
 fn start(&mut self,t:Target){self.start_at(t,root_dir());}
 fn start_at(&mut self,t:Target,dir:Option<PathBuf>){
  if !self.baked{return}
  let generation=self.shared.generation.fetch_add(1,Ordering::AcqRel)+1;
  let total=frame_ids(t.coat).len() as i32;
  // A committed, exact-key pack is cheap to inspect (headers/index only, no
  // raster or PNG decode). Install it before the FIRST UI frame requests data.
  // Missing/invalid packs still use the original background bake + realtime fallback.
  if let Some(d)=dir.as_deref().and_then(|p|inspect(&p.join(t.file()),t).ok()){
   self.disk=Some(d);self.drop_session();
   let mut g=lock(&self.shared);g.pending=None;g.ready=None;
   g.status=BakeStatus{state:2,total,done:total,coat:t.coat as i32,scale:t.value()};return
  }
  if !self.worker_started{
   let s=self.shared.clone();match thread::Builder::new().name("catcursor-bake".into()).spawn(move||worker(s,dir)){
    Ok(h)=>{self.worker_handle=Some(h);self.worker_started=true;},
    Err(_)=>{lock(&self.shared).status=BakeStatus{state:3,total,done:0,coat:t.coat as i32,scale:t.value()};return}
   }
  }
  let mut g=lock(&self.shared);g.status=BakeStatus{state:1,total,done:0,coat:t.coat as i32,scale:t.value()};g.ready=None;g.pending=Some(Job{generation,target:t});self.shared.wake.notify_one();
 }
 pub fn set_target(&mut self,coat:u8,scale:f64){let Some(t)=Target::new(coat,scale)else{return};if self.target==Some(t){return}self.cancel();self.target=Some(t);self.start(t);}
 fn drop_session(&mut self){if let Some(s)=self.session.take(){self.canvas_history=s.canvas_history();drop(s);}}
 pub fn poll(&mut self)->BakeStatus{
  let (ready,status)={let mut g=lock(&self.shared);(g.ready.take(),g.status)};
  if let Some((generation,d))=ready{if generation==self.shared.generation.load(Ordering::Acquire){self.disk=Some(d);self.drop_session();}}
  status
 }
 /// Read-only diagnostic for native-resource handoff QA: (foreground session, worker thread, disk).
 #[allow(dead_code)] pub fn diagnostic_resources(&self)->(bool,bool,bool){(self.session.is_some()||self.transient_session.is_some(),self.worker_started,self.disk.is_some())}
 /// LRU accounting diagnostic: retained bytes and entries (native memory is separate).
 #[allow(dead_code)] pub fn diagnostic_cache(&self)->(usize,usize){(self.mem.bytes,self.mem.entries.len())}
 pub fn cancel(&mut self){self.end_gait_transition();self.shared.generation.fetch_add(1,Ordering::AcqRel);self.target=None;self.disk=None;let mut g=lock(&self.shared);g.pending=None;g.ready=None;g.status=BakeStatus::default();}
 pub fn clear(&mut self){self.mem.clear();}
 /// Return stable gait pose channels without constructing a native rasterizer, touching LRU or disk.
 pub fn gait_pose(&self,id:u32,scale:f64)->Result<[f64;70],String>{
  Target::new(0,scale).ok_or("invalid gait scale")?;
  crate::rig_render::LiveRig::gait_pose(id)
 }
 /// Upstream bd5ee05 pose-mixing rasters are transient: never LRU-cache or bake them.
 /// In baked-ready mode a native session exists only while the pose mixer is active;
 /// ordinary/warm cache requests still instantiate no foreground native resources.
 pub fn smoothed_frame(&mut self,id:u32,pose:&[f64;70],scale:f64)->Result<Rc<Frame>,String>{
  let t=Target::new(0,scale).ok_or("invalid gait scale")?;
  if self.baked&&self.disk.is_none(){self.poll();}
  if self.baked&&self.disk.is_some(){
   if self.transient_session.is_none(){
    // A prior unusual miss might already own a foreground session. Reuse it
    // rather than keep two native sessions while baked.
    self.transient_session=Some(match self.session.take(){Some(s)=>s,None=>render::RenderSession::with_canvas_history(self.canvas_history)?});
   }
   let result=self.transient_session.as_mut().unwrap().render_smoothed_gait(id,pose,t.value()).map(Rc::new);
   if result.is_err(){self.end_gait_transition();}
   result
  }else{
   // Cold/real-time paths already own the native session for ordinary frames.
   if self.session.is_none(){self.session=Some(match self.transient_session.take(){Some(s)=>s,None=>render::RenderSession::with_canvas_history(self.canvas_history)?});}
   self.session.as_mut().unwrap().render_smoothed_gait(id,pose,t.value()).map(Rc::new)
  }
 }
 /// Invoke when mixing ends, on coat/target changes, pause/sleep, cancellation or
 /// failed transition. Preserve scalar canvas history, not COM/GDI/rig allocations.
 pub fn end_gait_transition(&mut self){
  if let Some(s)=self.transient_session.take(){self.canvas_history=s.canvas_history();drop(s);}
 }
 pub fn release_native(&mut self){self.end_gait_transition();if let Some(s)=self.session.as_mut(){s.release_surface();}}
 pub fn frame(&mut self,id:u32,scale:f64)->Result<Rc<Frame>,String>{let t=Target::new(0,scale).ok_or("invalid scale")?;let key=(id,t.scale);if self.baked&&self.disk.is_none(){self.poll();}if let Some(f)=self.mem.get(key){return Ok(f)}if self.baked{if self.target.map(|a|a.scale)==Some(t.scale){if let Some(d)=self.disk.as_ref(){match d.load(id){Ok(Some(f))=>{let f=Rc::new(f);self.mem.put(key,f.clone());return Ok(f)},Ok(None)=>{},Err(_)=>{self.disk=None;lock(&self.shared).status.state=3;}}}}}// An uncommon cache miss while a transient native session exists reuses it.
  // Avoid owning two foreground renderers simultaneously.
  let f=if let Some(s)=self.transient_session.as_mut(){Rc::new(s.render(id,t.value())?)}else{
   if self.session.is_none(){self.session=Some(render::RenderSession::with_canvas_history(self.canvas_history)?);}
   Rc::new(self.session.as_mut().unwrap().render(id,t.value())?)
  };self.mem.put(key,f.clone());Ok(f)}
}
impl Drop for FrameCache{fn drop(&mut self){self.cancel();{let mut g=lock(&self.shared);g.stop=true;self.shared.wake.notify_one();}if let Some(h)=self.worker_handle.take(){let _=h.join();}self.session.take();}}
#[cfg(test)] mod tests{use super::*;
 #[test]fn exact_dpi_scale_key(){for dpi in [1.,1.25,1.5,1.75,2.]{for sz in [55.,78.,116.]{let k=Target::new(0,dpi*sz/200.).unwrap();assert_eq!(k.value().to_bits(),(dpi*sz/200.).to_bits());}}assert_ne!(Target::new(0,0.34375),Target::new(0,0.3438));assert_eq!(MAGIC,b"CCRP0007");assert_eq!(REV,"frame-cache-v7");assert!(Target::new(14,0.275).is_some());assert!(Target::new(15,0.275).is_none());}
 #[test]fn ids_match_upstream(){
  // Pinned C++ frameIds order: legacy 1634, coat-specific new clips, shared
  // new clips, then coat-independent yarn/flip interleaved (64).
  for coat in 0..15u8{let ids=frame_ids(coat);let expected=match coat{0|1=>5192,12=>5554,13=>5531,14=>5520,_=>1698};
   assert_eq!(ids.len(),expected,"coat {coat}");assert_eq!(ids.iter().copied().collect::<std::collections::HashSet<_>>().len(),expected);assert_eq!(ids[0],(coat as u32)<<12);assert_eq!(*ids.last().unwrap(),17<<16|31);assert_eq!(ids[expected-64],16<<16);assert_eq!(ids[expected-63],17<<16);}
  assert!(frame_ids(15).is_empty());
 }
 #[test]fn old_magic_rejected_even_on_same_path(){
  let p=std::env::temp_dir().join(format!("catcursor-cache-old-format-{}-{:?}.ccrp",std::process::id(),std::thread::current().id()));
  // Enough header and a valid exact scale/coat, but obsolete magic must fail.
  let t=Target::new(14,0.275).unwrap();let mut f=OpenOptions::new().write(true).create_new(true).open(&p).unwrap();f.write_all(b"CCRP0006").unwrap();write_u32(&mut f,14).unwrap();write_u64(&mut f,t.scale).unwrap();write_u32(&mut f,frame_ids(14).len() as u32).unwrap();drop(f);
  let bad=inspect(&p,t).err().unwrap();fs::remove_file(&p).unwrap();assert_eq!(bad,"unsupported cache header");
 }
 #[test]fn gait_pose_lookup_is_pure(){let c=FrameCache::new();for coat in 0..15u8{
  let id=(coat as u32)<<12;let p=c.gait_pose(id,0.275).unwrap();assert!(p.iter().all(|v|v.is_finite()),"coat {coat}");
 }assert_eq!(c.diagnostic_resources(),(false,false,false));assert_eq!(c.diagnostic_cache(),(0,0));assert!(c.gait_pose(16<<16,0.275).is_err());}
 #[test]fn png_roundtrip(){let f=Frame::from_pixels(2,1,-2,3,vec![20,40,60,255,0,0,0,0]).unwrap();let raw=encode(&f).unwrap();let r=Record{x:f.x,y:f.y,w:f.width,h:f.height,off:0,len:raw.len() as u32};let q=decode(&raw,r).unwrap();assert_eq!((q.width,q.height,q.x,q.y,q.pixels),(2,1,-2,3,f.pixels));assert!(decode(&raw[..24],r).is_err());}
 #[cfg(windows)] #[test]fn rendered_alpha_png_exact(){let mut alpha_pixels=0usize;for coat in 0..15u8{for clip in [render::Clip::Idle,render::Clip::Walk,render::Clip::Purr360,render::Clip::Ball]{for scale in [0.39,0.78]{let id=render::sprite_id(coat,clip,0.7,0.3);let f=render::render(id,scale).unwrap();alpha_pixels+=f.pixels.chunks_exact(4).filter(|p|p[3]>0&&p[3]<255).count();let raw=encode(&f).unwrap();let r=Record{x:f.x,y:f.y,w:f.width,h:f.height,off:0,len:raw.len() as u32};let q=decode(&raw,r).unwrap();assert_eq!((q.width,q.height,q.x,q.y),(f.width,f.height,f.x,f.y));assert_eq!(q.pixels,f.pixels,"coat {coat}, clip {clip:?}, scale {scale}, id {id}");}}}assert!(alpha_pixels>0);}
 #[test]fn staging_cleanup_on_unwind(){let p=std::env::temp_dir().join(format!("catcursor-pure-test-cleanup-{}-{:?}.tmp",std::process::id(),std::thread::current().id()));let r=std::panic::catch_unwind(||{let mut guard=StagingGuard(None);let _f=OpenOptions::new().write(true).create_new(true).open(&p).unwrap();guard.0=Some(p.clone());panic!("test failure");});assert!(r.is_err());assert!(!p.exists());}
 #[test]fn lru_is_bounded(){let mut m=Memory::new();for i in 0..600{let f=Rc::new(Frame::from_pixels(1,1,0,0,vec![0;4]).unwrap());m.put((i,10000),f);}assert_eq!(m.entries.len(),MAX_ENTRIES);assert_eq!(m.bytes,MAX_ENTRIES*4);assert!(m.get((0,10000)).is_none());assert!(m.get((599,10000)).is_some());m.clear();assert_eq!(m.bytes,0);}
 #[test]fn baked_budget_reweights_hot_entries(){let mut m=Memory::new();for i in 0..30{let mut px=Vec::with_capacity(1024*1024);px.extend_from_slice(&[0;4]);let f=Rc::new(Frame::from_pixels(1,1,0,0,px).unwrap());m.put((i,10000),f);}assert_eq!(m.bytes,120);assert_eq!(m.entries.len(),30);m.set_baked(true);let n=m.entries.len();assert!(n>0&&n<30&&m.bytes<=MAX_BAKED_MEM);assert!(m.get((0,10000)).is_none());assert!(m.get((29,10000)).is_some());m.set_baked(false);assert_eq!(m.entries.len(),n);assert_eq!(m.bytes,n*4);}
 #[test]fn disabling_cancels_without_disk(){let mut c=FrameCache::new();c.set_target(3,1.0);assert_eq!(c.poll().state,0);assert!(!c.worker_started);c.cancel();assert_eq!(c.poll().state,0);}
}
