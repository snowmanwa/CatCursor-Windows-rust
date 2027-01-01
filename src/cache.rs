//! Versioned independent pure-Rust frame cache. Baking never runs on UI thread.
use crate::render::{self, Frame, frame_ids};
#[path="cache_codec.rs"] mod cache_codec;
#[path="cache_demand.rs"] mod cache_demand;
use std::{collections::HashMap,fs::{self,File,OpenOptions},io::{Read,Write,Seek,SeekFrom,BufWriter},path::{Path,PathBuf},rc::Rc,sync::{Arc,Mutex,Condvar,atomic::{AtomicU64,AtomicUsize,AtomicBool,Ordering}},thread,time::{Duration,Instant}};
// v0.9 uses the official spec-v1.0 pack, whose f32 source poses are not
// byte-identical to the legacy procedural f64 rig. Never consume, prune or
// overwrite v7/v8 caches, including historical rabbit order-independent
// pixels. A different pack digest has a different namespace AND header;
// changing renderer semantics independently of the pack requires a new REV.
use crate::m2::embedded::EMBEDDED_PACK_SHA256;
use sha2::{Digest,Sha256};
// Keep x64 cache identity byte-for-byte compatible. ARM64 uses a distinct
// raster-cache namespace and magic; never mix native and emulated D2D pixels.
#[cfg(not(target_arch="aarch64"))]
const MAGIC:&[u8;8]=b"CCRP0009";
#[cfg(target_arch="aarch64")]
const MAGIC:&[u8;8]=b"CCRA0009";
const REV:&str="frame-cache-v9";
const HEADER_BYTES:u64=24+64;
// Optional, disposable index; canonical v9 pack bytes remain unchanged.
const INDEX_MAGIC:&[u8;8]=b"CCRI0001";
const INDEX_FIXED:u64=8+8+8+4+HEADER_BYTES+32;
const INDEX_RECORD:u64=32;
pub fn cache_namespace()->String{if cfg!(target_arch="aarch64"){format!("{REV}-{EMBEDDED_PACK_SHA256}-arm64")}else{format!("{REV}-{EMBEDDED_PACK_SHA256}")}}
const MAX_IMAGE:u32=1024;
const MAX_ENCODED:usize=5*1024*1024;
const MAX_FILE:u64=128*1024*1024;
const MAX_DISK:u64=160*1024*1024;
const MAX_MEM:usize=32*1024*1024;
// Use the original real-time 32 MiB pixel budget; baked mode accounts for actual retained capacity.
const MAX_BAKED_MEM:usize=16*1024*1024;
const MAX_ENTRIES:usize=512;
const SLEEP_MEM:usize=8*1024*1024;
const SLEEP_ENTRIES:usize=128;
const MAX_BAKE_WORKERS:usize=6;
const COLD_SIZE_GRACE:Duration=Duration::from_millis(200);
static STAGING_SEQ:AtomicU64=AtomicU64::new(0);
#[derive(Clone,Copy,Debug,Default)] pub struct BakeStatus {pub state:i32,pub total:i32,pub done:i32,pub coat:i32,pub scale:f64}
/// mode 1: current complete pack logical bytes. mode 2: independent demand
/// namespace indexed logical bytes and candidate count (per-record CRC on
/// read; NOT a percentage or assertion that a whole animal was baked).
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct DiskCacheStats{pub mode:u8,pub index_ready:bool,pub frames:u32,pub bytes:u64,pub pending:u32}
#[derive(Clone,Copy,Debug,Hash,PartialEq,Eq)] struct Target{coat:u8,scale:u64}
impl Target{fn new(coat:u8,scale:f64)->Option<Self>{if coat>14||!scale.is_finite()||scale<=0.||scale>20.{return None}Some(Self{coat,scale:scale.to_bits()})}fn value(self)->f64{f64::from_bits(self.scale)}fn file(self)->String{format!("cat-{}-{:016x}.ccrp",self.coat,self.scale)}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] struct Record{x:i32,y:i32,w:u32,h:u32,off:u64,len:u32}
// The same validated read-only descriptor serves all LRU misses. A ready
// Disk always owns its reader; only the coordinator's rare sharing fallback
// temporarily drops it before publication. Cancel/target switch drops it.
struct Disk{path:PathBuf,records:HashMap<u32,Record>,reader:Option<File>,packed_bytes:u64}
struct Entry{frame:Rc<Frame>,used:u64,bytes:usize}
struct Memory{entries:HashMap<(u32,u64),Entry>,bytes:usize,clock:u64,baked:bool,sleep:bool}
impl Memory{
 fn new()->Self{Self{entries:HashMap::new(),bytes:0,clock:0,baked:false,sleep:false}}
 fn clear(&mut self){self.entries=HashMap::new();self.bytes=0;self.clock=0;}
 fn cost(f:&Frame,baked:bool)->usize{if baked{f.allocated_bytes().saturating_add(std::mem::size_of::<Entry>()).saturating_add(std::mem::size_of::<(u32,u64)>())}else{f.pixels.len()}}
 fn limit(&self)->usize{if self.sleep{SLEEP_MEM}else if self.baked{MAX_BAKED_MEM}else{MAX_MEM}}
 fn entry_limit(&self)->usize{if self.sleep{SLEEP_ENTRIES}else{MAX_ENTRIES}}
 fn set_sleep(&mut self,on:bool){if self.sleep==on{return}self.sleep=on;if on{self.clear();}}
 fn evict_oldest(&mut self)->bool{let Some(k)=self.entries.iter().min_by_key(|(_,v)|v.used).map(|(k,_)|*k)else{return false};if let Some(old)=self.entries.remove(&k){self.bytes=self.bytes.saturating_sub(old.bytes);true}else{false}}
 fn set_baked(&mut self,on:bool){
  if self.baked==on{return}self.baked=on;
  // Re-account existing entries in-place. Preserve the hot LRU entries and their timestamps.
  self.bytes=0;for e in self.entries.values_mut(){e.bytes=Self::cost(&e.frame,on);self.bytes=self.bytes.saturating_add(e.bytes);}
  let limit=self.limit();while self.bytes>limit||self.entries.len()>self.entry_limit(){if !self.evict_oldest(){break}}
 }
 fn get(&mut self,key:(u32,u64))->Option<Rc<Frame>>{self.clock=self.clock.wrapping_add(1);let e=self.entries.get_mut(&key)?;e.used=self.clock;Some(e.frame.clone())}
 fn put(&mut self,key:(u32,u64),frame:Rc<Frame>){
  let n=Self::cost(&frame,self.baked);let limit=self.limit();if n>limit{return}
  if let Some(old)=self.entries.remove(&key){self.bytes=self.bytes.saturating_sub(old.bytes)}
  while self.bytes.saturating_add(n)>limit||self.entries.len()>=self.entry_limit(){if !self.evict_oldest(){break}}
  self.clock=self.clock.wrapping_add(1);self.bytes+=n;self.entries.insert(key,Entry{frame,used:self.clock,bytes:n});
 }
}
#[derive(Clone,Copy)] struct Job{generation:u64,target:Target,workers:usize,repair:bool,not_before:Option<Instant>}
struct Signal{pending:Option<Job>,stop:bool,status:BakeStatus,ready:Option<(u64,Disk)>}
struct Shared{generation:AtomicU64,signal:Mutex<Signal>,wake:Condvar,chosen:AtomicUsize,live:AtomicUsize,elapsed_ms:AtomicU64,running:AtomicBool}
fn lock(s:&Shared)->std::sync::MutexGuard<'_,Signal>{s.signal.lock().unwrap_or_else(|e|e.into_inner())}
fn active(s:&Shared,j:Job)->bool{s.generation.load(Ordering::Acquire)==j.generation}
fn root_dir()->Option<PathBuf>{std::env::var_os("LOCALAPPDATA").filter(|v|!v.is_empty()).map(|p|PathBuf::from(p).join("CatCursorPure").join(cache_namespace()))}
fn demand_root_dir()->Option<PathBuf>{root_dir().map(|p|p.with_file_name(cache_demand::namespace()))}
fn ioerr(e:std::io::Error)->String{e.to_string()}
fn read_u32(f:&mut impl Read)->Result<u32,String>{let mut b=[0;4];f.read_exact(&mut b).map_err(ioerr)?;Ok(u32::from_le_bytes(b))}
fn write_u32(f:&mut impl Write,v:u32)->Result<(),String>{f.write_all(&v.to_le_bytes()).map_err(ioerr)}
fn read_u64(f:&mut impl Read)->Result<u64,String>{let mut b=[0;8];f.read_exact(&mut b).map_err(ioerr)?;Ok(u64::from_le_bytes(b))}
fn write_u64(f:&mut impl Write,v:u64)->Result<(),String>{f.write_all(&v.to_le_bytes()).map_err(ioerr)}
fn write_header(f:&mut impl Write,t:Target,count:usize)->Result<(),String>{
 f.write_all(MAGIC).map_err(ioerr)?;write_u32(f,t.coat as u32)?;write_u64(f,t.scale)?;write_u32(f,count as u32)?;
 f.write_all(EMBEDDED_PACK_SHA256.as_bytes()).map_err(ioerr)
}
fn valid_dims(w:u32,h:u32)->bool{w>0&&h>0&&w<=MAX_IMAGE&&h<=MAX_IMAGE}
fn png_size(data:&[u8],w:u32,h:u32)->bool{data.len()>=24&&data[..8]==[137,80,78,71,13,10,26,10]&&data[8..16]==[0,0,0,13,73,72,68,82]&&data[16..20]==w.to_be_bytes()&&data[20..24]==h.to_be_bytes()}
fn encode(frame:&Frame)->Result<Vec<u8>,String>{if !valid_dims(frame.width,frame.height)||frame.pixels.len()!=frame.width as usize*frame.height as usize*4{return Err("invalid renderer frame".into())}let mut rgba=frame.pixels.clone();for p in rgba.chunks_exact_mut(4){p.swap(0,2)}let size=tiny_skia::IntSize::from_wh(frame.width,frame.height).ok_or("invalid frame size")?;let pix=tiny_skia::Pixmap::from_vec(rgba,size).ok_or("invalid pixel buffer")?;let bytes=pix.encode_png().map_err(|e|e.to_string())?;if bytes.len()>MAX_ENCODED{return Err("frame PNG too large".into())}Ok(bytes)}
fn decode_tiny_skia(data:&[u8],r:Record)->Result<Frame,String>{if !valid_dims(r.w,r.h)||!png_size(data,r.w,r.h){return Err("invalid cached PNG".into())}let pix=tiny_skia::Pixmap::decode_png(data).map_err(|e|e.to_string())?;if pix.width()!=r.w||pix.height()!=r.h{return Err("cache dimension mismatch".into())}let mut bgra=pix.take();for p in bgra.chunks_exact_mut(4){p.swap(0,2)}Frame::from_pixels(r.w,r.h,r.x,r.y,bgra)}
// Only the canonical 8-bit RGBA encoding made by encode() uses this
// fast path. The exact prior decoder remains the fallback, including errors.
fn decode_rgba8_fast(data:&[u8],r:Record)->Option<Vec<u8>>{
 if data.get(24)!=Some(&8)||data.get(25)!=Some(&6){return None}
 let mut decoder=png::Decoder::new(data);
 decoder.set_transformations(png::Transformations::normalize_to_color8());
 let mut reader=decoder.read_info().ok()?;
 let expected=r.w as usize*r.h as usize*4;
 if reader.output_buffer_size()!=expected{return None}
 let mut bytes=vec![0u8;expected];
 let info=reader.next_frame(&mut bytes).ok()?;
 if info.width!=r.w||info.height!=r.h||info.bit_depth!=png::BitDepth::Eight||info.color_type!=png::ColorType::Rgba||info.buffer_size()!=expected{return None}
 // Exactly tiny-skia 0.11.4 color.rs::premultiply_u8, but combine swap
 // and premultiply in one pass; transparent and opaque shortcuts are exact.
 #[inline]fn premul(c:u8,a:u8)->u8{let v=u32::from(c)*u32::from(a)+128;((v+(v>>8))>>8)as u8}
 for p in bytes.chunks_exact_mut(4){let a=p[3];if a==255{p.swap(0,2)}else if a==0{p[0]=0;p[1]=0;p[2]=0}else{let b=premul(p[2],a);let g=premul(p[1],a);let r=premul(p[0],a);p.copy_from_slice(&[b,g,r,a]);}}
 Some(bytes)
}
fn decode(data:&[u8],r:Record)->Result<Frame,String>{
 if !valid_dims(r.w,r.h)||!png_size(data,r.w,r.h){return Err("invalid cached PNG".into())}
 if let Some(bgra)=decode_rgba8_fast(data,r){return Frame::from_pixels(r.w,r.h,r.x,r.y,bgra)}
 decode_tiny_skia(data,r)
}
// The sidecar is bound to the real v9 header, size, and modification timestamp.
// Its checksum detects torn/corrupt writes, not adversarial authentication.
// Each actual requested record and PNG still undergoes validation.
fn stamp(f:&File)->Result<(u64,u64,u32),String>{
 let m=f.metadata().map_err(ioerr)?;let t=m.modified().map_err(ioerr)?.duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?;
 Ok((m.len(),t.as_secs(),t.subsec_nanos()))
}
fn index_path(path:&Path)->PathBuf{path.with_extension("ccri")}
fn header(f:&mut impl Read,t:Target,count:usize,size:u64)->Result<(),String>{
 if !(24..=MAX_FILE).contains(&size){return Err("invalid cache length".into())}
 let mut magic=[0;8];f.read_exact(&mut magic).map_err(ioerr)?;
 if &magic!=MAGIC||size<HEADER_BYTES||read_u32(f)?!=t.coat as u32||read_u64(f)?!=t.scale||read_u32(f)?!=count as u32{return Err("unsupported cache header".into())}
 let mut digest=[0u8;64];f.read_exact(&mut digest).map_err(ioerr)?;
 if digest.as_slice()!=EMBEDDED_PACK_SHA256.as_bytes(){return Err("cache pack identity mismatch".into())}Ok(())
}
fn record(f:&mut impl Read,expected:u32,off:u64,size:u64)->Result<Record,String>{
 let mut b=[0u8;24];f.read_exact(&mut b).map_err(ioerr)?;let u=|i:usize|u32::from_le_bytes(b[i*4..i*4+4].try_into().unwrap());let id=u(0);let x=u(1) as i32;let y=u(2) as i32;let w=u(3);let h=u(4);let len=u(5);
 let end=off.checked_add(len as u64).ok_or("cache overflow")?;
 if id!=expected||!valid_dims(w,h)||x.unsigned_abs()>4096||y.unsigned_abs()>4096||len<24||len as usize>MAX_ENCODED||end>size{return Err("invalid cache record".into())}
 Ok(Record{x,y,w,h,off,len})
}
fn inspect(path:&Path,t:Target)->Result<Disk,String>{inspect_checked(path,t,None)}
fn inspect_checked(path:&Path,t:Target,job:Option<(&Shared,Job)>)->Result<Disk,String>{
 if job.is_some_and(|(s,j)|!active(s,j)){return Err("cancelled".into())}
 let mut f=File::open(path).map_err(ioerr)?;let size=f.metadata().map_err(ioerr)?.len();let ids=frame_ids(t.coat);header(&mut f,t,ids.len(),size)?;
 let mut records=HashMap::with_capacity(ids.len());let mut pos=HEADER_BYTES;
 for (i,id) in ids.into_iter().enumerate(){if i%64==0&&job.is_some_and(|(s,j)|!active(s,j)){return Err("cancelled".into())}let r=record(&mut f,id,pos+24,size)?;let mut h=[0;24];f.read_exact(&mut h).map_err(ioerr)?;
  if !png_size(&h,r.w,r.h){return Err("invalid cache PNG header".into())}
  pos=r.off+u64::from(r.len);f.seek(SeekFrom::Start(pos)).map_err(ioerr)?;records.insert(id,r);
 }
 if pos!=size{return Err("unexpected cache trailing data".into())}Ok(Disk{path:path.to_owned(),records,reader:Some(f),packed_bytes:size})
}
fn inspect_index(path:&Path,t:Target)->Result<Disk,String>{
 let mut f=File::open(path).map_err(ioerr)?;let actual=stamp(&f)?;let ids=frame_ids(t.coat);
 header(&mut f,t,ids.len(),actual.0)?;
 let expected=INDEX_FIXED+INDEX_RECORD*ids.len() as u64;
 let idx=File::open(index_path(path)).map_err(ioerr)?;
 if idx.metadata().map_err(ioerr)?.len()!=expected{return Err("invalid cache index size".into())}
 let mut bytes=Vec::with_capacity(expected as usize);idx.take(expected+1).read_to_end(&mut bytes).map_err(ioerr)?;
 if bytes.len()!=expected as usize{return Err("invalid cache index length".into())}
 let (body,digest)=bytes.split_at(bytes.len()-32);
 if &Sha256::digest(body)[..]!=digest{return Err("cache index checksum mismatch".into())}
 let mut input=std::io::Cursor::new(body);
 let mut magic=[0;8];input.read_exact(&mut magic).map_err(ioerr)?;
 if &magic!=INDEX_MAGIC||(read_u64(&mut input)?,read_u64(&mut input)?,read_u32(&mut input)?)!=actual{return Err("cache index identity mismatch".into())}
 header(&mut input,t,ids.len(),actual.0)?;
 let mut records=HashMap::with_capacity(ids.len());let mut pos=HEADER_BYTES;
 for id in ids{let off=read_u64(&mut input)?;if off!=pos+24{return Err("noncanonical cache index offset".into())}
  let r=record(&mut input,id,off,actual.0)?;pos=r.off+u64::from(r.len);records.insert(id,r);}
 if pos!=actual.0||input.position()!=body.len() as u64||stamp(&f)?!=actual{return Err("stale cache index".into())}
 Ok(Disk{path:path.to_owned(),records,reader:Some(f),packed_bytes:actual.0})
}
fn save_index(d:&Disk,t:Target)->Result<(),String>{
 let f=d.reader.as_ref().ok_or("cache reader absent")?;let (size,sec,nano)=stamp(f)?;
 let ids=frame_ids(t.coat);let mut out=Vec::with_capacity((INDEX_FIXED+INDEX_RECORD*ids.len() as u64) as usize);
 out.extend_from_slice(INDEX_MAGIC);write_u64(&mut out,size)?;write_u64(&mut out,sec)?;write_u32(&mut out,nano)?;write_header(&mut out,t,ids.len())?;
 let mut pos=HEADER_BYTES;
 for id in ids{let r=d.records.get(&id).ok_or("missing index record")?;
  if r.off!=pos+24{return Err("noncanonical cache index".into())}
  write_u64(&mut out,r.off)?;for v in [id,r.x as u32,r.y as u32,r.w,r.h,r.len]{write_u32(&mut out,v)?}pos=r.off+u64::from(r.len);
 }
 if pos!=size||stamp(f)?!=(size,sec,nano){return Err("cache changed while indexing".into())}
 let digest=Sha256::digest(&out);out.extend_from_slice(&digest);
 let seq=STAGING_SEQ.fetch_add(1,Ordering::Relaxed);let tmp=d.path.with_extension(format!("idx-{}-{seq}.tmp",std::process::id()));
 let mut guard=StagingGuard(None);
 let mut out_file=OpenOptions::new().write(true).create_new(true).open(&tmp).map_err(ioerr)?;guard.0=Some(tmp.clone());
 out_file.write_all(&out).map_err(ioerr)?;out_file.sync_all().map_err(ioerr)?;drop(out_file);
 fs::rename(&tmp,index_path(&d.path)).map_err(ioerr)?;
 guard.0=None;Ok(())
}
#[cfg(test)]fn inspect_and_index(path:&Path,t:Target)->Result<Disk,String>{inspect_and_index_checked(path,t,None)}
fn inspect_and_index_checked(path:&Path,t:Target,job:Option<(&Shared,Job)>)->Result<Disk,String>{
 if job.is_some_and(|(s,j)|!active(s,j)){return Err("cancelled".into())}
 if let Ok(d)=inspect_index(path,t){return Ok(d)}
 let d=inspect_checked(path,t,job)?;
 if job.is_some_and(|(s,j)|!active(s,j)){return Err("cancelled".into())}
 // Index failure must not invalidate a good legacy pack.
 let _=save_index(&d,t);Ok(d)
}
impl Disk{
 fn load(&mut self,id:u32)->Result<Option<Frame>,String>{
  let Some(r)=self.records.get(&id).copied()else{return Ok(None)};
  let f=self.reader.as_mut().ok_or("validated cache reader absent")?;
  f.seek(SeekFrom::Start(r.off.checked_sub(24).ok_or("cache record offset")?)).map_err(ioerr)?;
  let mut data=vec![0;24+r.len as usize];f.read_exact(&mut data).map_err(ioerr)?;
  if record(&mut &data[..24],id,r.off,MAX_FILE)?!=r{return Err("cache record changed".into())}
  decode(&data[24..],r).map(Some)
 }
}
fn prune_guarded(dir:&Path,keep:&Path,job:Option<(&Shared,Job)>){
 let Ok(entries)=fs::read_dir(dir)else{return};let mut items:Vec<_>=entries.flatten().filter_map(|e|{let p=e.path();let n=p.file_name()?.to_str()?;if !n.starts_with("cat-")||!n.ends_with(".ccrp"){return None}let m=e.metadata().ok()?;if !m.is_file(){return None}let index_bytes=fs::metadata(index_path(&p)).ok().filter(|x|x.is_file()).map_or(0,|x|x.len());Some((m.modified().ok(),m.len().saturating_add(index_bytes),p))}).collect();
 items.sort_by_key(|e|e.0);let mut bytes=items.iter().map(|x|x.1).sum::<u64>();let mut n=items.len();
 for (_,size,path) in items{
  if bytes<=MAX_DISK&&n<=8{break}if path==keep{continue}
  // Enumerating and sorting never holds the UI signal lock. Guard each unlink
  // separately so obsolete work cannot evict the newly selected target.
  let _lock=job.map(|(s,_)|lock(s));if job.is_some_and(|(s,j)|!active(s,j)){break}
  if fs::remove_file(&path).is_ok(){let _=fs::remove_file(index_path(&path));bytes=bytes.saturating_sub(size);n-=1}
 }
}
#[cfg(test)]fn prune(dir:&Path,keep:&Path){prune_guarded(dir,keep,None)}
// Once a staging file is created, remove it on every error/cancellation/panic.
// The worker's catch_unwind keeps the UI state coherent and accepts the next job.
struct StagingGuard(Option<PathBuf>);
impl Drop for StagingGuard{fn drop(&mut self){if let Some(path)=self.0.take(){let _=fs::remove_file(path);}}}
// Keep the on-disk order required by inspect() without holding a whole pack in
// RAM. Each independently rendering worker can have at most one completed PNG
// waiting for its turn; the write mutex is never held across raster/encode.
fn worker_count(hardware:Option<usize>)->usize{match hardware{None|Some(0)=>2,Some(1|2)=>1,Some(n)=>(n-1).min(MAX_BAKE_WORKERS)}}
fn default_workers()->usize{worker_count(thread::available_parallelism().ok().map(|n|n.get()))}
#[cfg(windows)]
fn lower_bake_priority()->Result<(),String>{
 #[link(name="kernel32")]extern "system"{fn GetCurrentThread()->*mut std::ffi::c_void;fn SetThreadPriority(thread:*mut std::ffi::c_void,priority:i32)->i32;}
 if unsafe{SetThreadPriority(GetCurrentThread(),-1)}==0{Err(format!("could not lower bake worker priority: {}",std::io::Error::last_os_error()))}else{Ok(())}
}
#[cfg(not(windows))]
fn lower_bake_priority()->Result<(),String>{Ok(())}
struct LiveWorker<'a>(&'a AtomicUsize);
impl<'a> LiveWorker<'a>{fn new(n:&'a AtomicUsize)->Self{n.fetch_add(1,Ordering::AcqRel);Self(n)}}
impl Drop for LiveWorker<'_>{fn drop(&mut self){self.0.fetch_sub(1,Ordering::AcqRel);}}
struct Stage{file:BufWriter<File>,next:usize,bytes:u64,failure:Option<String>}
type OrderedStage=(Mutex<Stage>,Condvar);
fn stage_lock(stage:&OrderedStage)->std::sync::MutexGuard<'_,Stage>{stage.0.lock().unwrap_or_else(|e|e.into_inner())}
fn fail_stage(stage:&OrderedStage,err:String){let mut a=stage_lock(stage);if a.failure.is_none(){a.failure=Some(err)}stage.1.notify_all();}
fn append_ordered(s:&Shared,j:Job,stage:&OrderedStage,index:usize,header:[u32;6],data:&[u8])->Result<usize,String>{
 let mut a=stage_lock(stage);
 while a.next!=index&&a.failure.is_none()&&active(s,j){
  if index<a.next{return Err("duplicate staging record".into())}
  // Cancellation is generation-based; this bounded wait also handles a
  // target switch when all surviving workers are waiting on an old job.
  a=stage.1.wait_timeout(a,Duration::from_millis(20)).unwrap_or_else(|e|e.into_inner()).0;
 }
 if !active(s,j){return Err("cancelled".into())}
 if let Some(e)=&a.failure{return Err(e.clone())}
 let end=a.bytes.checked_add(24+data.len() as u64).ok_or("baked data length overflow")?;
 if end>MAX_FILE{return Err("baked data exceeds disk limit".into())}
 for v in header{write_u32(&mut a.file,v)?}a.file.write_all(data).map_err(ioerr)?;
 a.bytes=end;a.next+=1;let done=a.next;
 stage.1.notify_all();Ok(done)
}
fn render_worker(s:&Shared,j:Job,stage:&OrderedStage,next:&AtomicUsize,ids:&[u32])->Result<(),String>{
 if !active(s,j){return Err("cancelled".into())}lower_bake_priority()?;
 // The native factory is SINGLE_THREADED. Construct, use and release each
 // RenderSession strictly on this worker; no native object crosses threads.
 let mut session=render::RenderSession::new()?;
 while active(s,j){
  if stage_lock(stage).failure.is_some(){break}
  let i=next.fetch_add(1,Ordering::Relaxed);
  let Some(&id)=ids.get(i)else{break};
  let frame=session.render(id,j.target.value())?;
  let data=encode(&frame)?;
  let header=[id,frame.x as u32,frame.y as u32,frame.width,frame.height,data.len() as u32];
  drop(frame);
  let done=append_ordered(s,j,stage,i,header,&data)?;
  {let mut a=lock(s);if active(s,j){a.status.done=a.status.done.max(done as i32)}}
 }
 Ok(())
}
fn bake(s:&Shared,j:Job,dir:&Path)->Result<Disk,String>{
 if !active(s,j){return Err("cancelled".into())}
 fs::create_dir_all(dir).map_err(ioerr)?;
 let path=dir.join(j.target.file());
 if !j.repair{if let Ok(d)=inspect_and_index_checked(&path,j.target,Some((s,j))){return Ok(d)}}
 // A legacy candidate can be validated right away, but a failed validation
 // must not bypass the user's 200ms trailing grace for cold rendering.
 if let Some(until)=j.not_before{while active(s,j)&&Instant::now()<until{
  thread::sleep(until.saturating_duration_since(Instant::now()).min(Duration::from_millis(20)));
 }}
 let ids=frame_ids(j.target.coat);
 let n=j.workers.clamp(1,MAX_BAKE_WORKERS).min(ids.len());if n==0{return Err("empty frame list".into())}
 // Cold-only asset ownership. Hold one validated immutable pack through
 // worker launch/join so independent sessions cannot repeatedly decode even
 // if a worker exits early. The weak loader retains no strong reference;
 // valid warm disk hits returned above without touching the full asset data.
 if !active(s,j){return Err("cancelled".into())}
 let pack_guard=crate::m2::embedded::embedded_pack()?;
 {let _a=lock(s);if !active(s,j){return Err("cancelled".into())}s.chosen.store(n,Ordering::Release);}
 let seq=STAGING_SEQ.fetch_add(1,Ordering::Relaxed);
 let temp=dir.join(format!("staging-{}-{}-{seq}.tmp",std::process::id(),j.generation));
 let mut staging=StagingGuard(None);
 let f=OpenOptions::new().write(true).create_new(true).open(&temp).map_err(ioerr)?;
 staging.0=Some(temp.clone());
 let mut f=BufWriter::with_capacity(64*1024,f);
 write_header(&mut f,j.target,ids.len())?;
 let stage=(Mutex::new(Stage{file:f,next:0,bytes:HEADER_BYTES,failure:None}),Condvar::new());
 let next=AtomicUsize::new(0);
 thread::scope(|scope|{
  let mut workers=Vec::with_capacity(n);
  for i in 0..n{
   if !active(s,j)||stage_lock(&stage).failure.is_some(){break}
   let ids=&ids;let stage=&stage;let next=&next;
   match thread::Builder::new().name(format!("catcursor-bake-worker-{i}")).spawn_scoped(scope,move||{
    let _live=LiveWorker::new(&s.live);
    let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||render_worker(s,j,stage,next,ids))).unwrap_or_else(|_|Err("renderer panicked in parallel bake".into()));
    if let Err(e)=result{fail_stage(stage,e)}
   }){
    Ok(h)=>workers.push(h),
    Err(e)=>{fail_stage(stage,format!("bake thread creation failed: {e}"));break}
   }
  }
  for h in workers{if h.join().is_err(){fail_stage(&stage,"bake worker panicked".into())}}
 });
 // All workers are joined: no native worker or coordinator pack reference
 // survives ready/cancel. A legitimate active foreground session can still
 // own the shared Arc until FrameCache observes ready and drops it.
 drop(pack_guard);
 let mut a=stage.0.into_inner().unwrap_or_else(|e|e.into_inner());
 if !active(s,j){return Err("cancelled".into())}
 if let Some(e)=a.failure.take(){return Err(e)}
 if a.next!=ids.len(){return Err("incomplete staging cache".into())}
 a.file.flush().map_err(ioerr)?;a.file.get_ref().sync_all().map_err(ioerr)?;drop(a);
 let mut d=inspect_checked(&temp,j.target,Some((s,j)))?;
 // A marked-bad target must skip reusing a body with a valid header but
 // invalid IDAT. For an ordinary duplicate, validate outside the gate.
 if !j.repair{if let Ok(existing)=inspect_and_index_checked(&path,j.target,Some((s,j))){return Ok(existing)}}
 // Only the generation check and atomic rename hold the UI signal lock.
 {let _a=lock(s);if !active(s,j){return Err("cancelled".into())}
  if let Err(e)=fs::rename(&temp,&path){
   if cfg!(windows)&&matches!(e.raw_os_error(),Some(5|32)){
    d.reader.take();
    fs::rename(&temp,&path).map_err(ioerr)?;
   }else{return Err(ioerr(e))}
  }
 }
 staging.0=None;
 d.path=path;
 if d.reader.is_none(){d=inspect_checked(&d.path,j.target,Some((s,j)))?}
 let _=save_index(&d,j.target);
 prune_guarded(dir,&d.path,Some((s,j)));
 Ok(d)
}
fn worker(s:Arc<Shared>,dir:Option<PathBuf>){
 loop{
  let j={let mut g=lock(&s);while g.pending.is_none()&&!g.stop{g=s.wake.wait(g).unwrap_or_else(|e|e.into_inner())}if g.stop{return}s.running.store(true,Ordering::Release);g.pending.take().unwrap()};
  let start=Instant::now();
  let d=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||dir.as_deref().ok_or_else(||"LOCALAPPDATA unavailable".to_string()).and_then(|p|bake(&s,j,p)))).unwrap_or_else(|_|Err("background bake coordinator panicked".into()));
  let mut g=lock(&s);s.running.store(false,Ordering::Release);if !active(&s,j){continue}
  s.elapsed_ms.store(start.elapsed().as_millis().min(u64::MAX as u128) as u64,Ordering::Release);
  match d{Ok(d)=>{g.status.state=2;g.status.done=g.status.total;g.ready=Some((j.generation,d))},Err(_)=>{g.status.state=3;g.ready=None}}
 }
}
pub struct FrameCache{mem:Memory,baked:bool,on_demand:bool,demand:cache_demand::DemandCache,target:Option<Target>,disk:Option<Disk>,shared:Arc<Shared>,worker_started:bool,worker_handle:Option<thread::JoinHandle<()>>,session:Option<render::RenderSession>,transient_session:Option<render::RenderSession>,canvas_history:(f64,i32),qa_workers:Option<usize>,repair_attempted:bool,bad_targets:std::collections::HashSet<Target>,defer_until:Option<Instant>,delayed:Option<(Target,Option<PathBuf>)>}
impl Default for FrameCache{fn default()->Self{Self::new()}}
impl FrameCache{
 pub fn new()->Self{Self{mem:Memory::new(),baked:false,on_demand:false,demand:cache_demand::DemandCache::new(),target:None,disk:None,shared:Arc::new(Shared{generation:AtomicU64::new(0),signal:Mutex::new(Signal{pending:None,stop:false,status:BakeStatus::default(),ready:None}),wake:Condvar::new(),chosen:AtomicUsize::new(0),live:AtomicUsize::new(0),elapsed_ms:AtomicU64::new(0),running:AtomicBool::new(false)}),worker_started:false,worker_handle:None,session:None,transient_session:None,canvas_history:(0.,0),qa_workers:None,repair_attempted:false,bad_targets:std::collections::HashSet::new(),defer_until:None,delayed:None}}
 /// Both toggles cancel stale work. Re-enable lazily at the next set_target
 /// from an active render, not from the old size/DPI before a settings edit.
 pub fn set_baked(&mut self,on:bool){if self.baked==on{return}self.baked=on;if on{self.on_demand=false;}self.mem.set_baked(on||self.on_demand);self.cancel();}
 /// Optional on-demand disk cache, never overrides the legacy full-bake mode.
 /// Keep actual accounted LRU memory bounded as in baked mode.
 pub fn set_on_demand(&mut self,on:bool){let on=on&&!self.baked;if self.on_demand==on{return}self.on_demand=on;self.mem.set_baked(self.baked||on);self.cancel();}
 fn drain_demand(&mut self){
  if !self.on_demand{return}
  let mem=&mut self.mem;
  self.demand.drain(|key,frame|{if !mem.sleep&&!mem.entries.contains_key(&key){mem.put(key,Rc::new(frame));}});
 }
 /// No filesystem access or worker wait from settings status.
 pub fn disk_cache_stats(&self)->DiskCacheStats{
  if self.baked{let d=self.disk.as_ref();DiskCacheStats{mode:1,index_ready:d.is_some(),frames:d.map_or(0,|x|x.records.len()as u32),bytes:d.map_or(0,|x|x.packed_bytes),pending:0}}
  else if self.on_demand{let d=self.demand.stats();DiskCacheStats{mode:2,index_ready:d.index_ready,frames:d.frames,bytes:d.bytes,pending:d.pending}}
  else{DiskCacheStats::default()}
 }
 /// Size selection starts a trailing grace period for cold work only.
 /// A valid committed exact-key pack bypasses this delay.
 pub fn defer_cold_bake(&mut self){self.defer_cold_bake_at(Instant::now());}
 fn defer_cold_bake_at(&mut self,now:Instant){self.defer_until=Some(now+COLD_SIZE_GRACE);}
 /// Remaining debounce time while an active target is waiting for cold work.
 pub fn bake_delay_remaining(&self)->Option<Duration>{
  if self.delayed.is_none(){return None}
  self.defer_until.map(|until|until.saturating_duration_since(Instant::now()))
 }
 fn start_at(&mut self,t:Target,dir:Option<PathBuf>){
  if !self.baked{return}
  let generation={let _g=lock(&self.shared);self.shared.chosen.store(0,Ordering::Release);self.shared.elapsed_ms.store(0,Ordering::Release);self.shared.generation.fetch_add(1,Ordering::AcqRel)+1};
  let total=frame_ids(t.coat).len() as i32;
  // An exact committed pack can be read even while cancelled workers drain.
  // Cancel/publication/retention share a lock, so an old generation cannot
  // invalidate this lookup by publishing and pruning after the switch.
  // Install before the first requested frame, then preserve the public ready
  // contract (state 2 means all prior workers joined) via a warm handoff.
  let repair=self.bad_targets.contains(&t);
  let not_before=if repair{None}else{self.defer_until};
  let existing=dir.as_deref().is_some_and(|p|p.join(t.file()).is_file());
  let mut warm=false;
  if let Some(d)=dir.as_deref().filter(|_|!repair).and_then(|p|inspect_index(&p.join(t.file()),t).ok()){
   self.disk=Some(d);self.drop_session();warm=true;self.defer_until=None;self.delayed=None;
   let mut g=lock(&self.shared);
   if !self.shared.running.load(Ordering::Acquire){
    g.pending=None;g.ready=None;
    g.status=BakeStatus{state:2,total,done:total,coat:t.coat as i32,scale:t.value()};return
   }
   // A single queued coordinator job revalidates the already-installed key
   // after the cancelled generation joins. No baking occurs for a valid pack.
  }
  // A cold size miss remains in immediate realtime mode until the trailing
  // deadline, with no coordinator/worker job queued. A hot pack skips it.
  if !warm&&!existing&&!repair&&self.defer_until.is_some_and(|until|Instant::now()<until){
   self.delayed=Some((t,dir));
   let mut g=lock(&self.shared);g.pending=None;g.ready=None;
   g.status=BakeStatus{state:1,total,done:0,coat:t.coat as i32,scale:t.value()};return
  }
  self.defer_until=None;self.delayed=None;
  if !self.worker_started{
   let s=self.shared.clone();match thread::Builder::new().name("catcursor-bake".into()).spawn(move||worker(s,dir)){
    Ok(h)=>{self.worker_handle=Some(h);self.worker_started=true;},
    Err(_)=>{lock(&self.shared).status=BakeStatus{state:3,total,done:0,coat:t.coat as i32,scale:t.value()};return}
   }
  }
  let mut g=lock(&self.shared);g.status=BakeStatus{state:1,total,done:if warm{total}else{0},coat:t.coat as i32,scale:t.value()};g.ready=None;g.pending=Some(Job{generation,target:t,workers:self.qa_workers.unwrap_or_else(default_workers),repair,not_before});self.shared.wake.notify_one();
 }
 pub fn set_target(&mut self,coat:u8,scale:f64){
  let Some(t)=Target::new(coat,scale)else{return};
  if self.target==Some(t){return}
  if self.baked{self.set_target_at(t,root_dir());}
  else if self.on_demand{self.set_demand_target_at(t,demand_root_dir());}
 }
 fn set_demand_target_at(&mut self,t:Target,dir:Option<PathBuf>){
  if !self.on_demand||self.baked||self.target==Some(t){return}
  self.cancel();self.target=Some(t);self.demand.activate(t,dir);
 }
 fn set_target_at(&mut self,t:Target,dir:Option<PathBuf>){
  if !self.baked||self.target==Some(t){return}
  let grace=self.defer_until;self.cancel();self.defer_until=grace;self.target=Some(t);self.start_at(t,dir);
 }
 fn drop_session(&mut self){if let Some(s)=self.session.take(){self.canvas_history=s.canvas_history();drop(s);}}
 fn start_deferred_at(&mut self,now:Instant){
  if !self.defer_until.is_some_and(|until|now>=until){return}
  if let Some((t,dir))=self.delayed.take(){
   self.defer_until=None;
   if self.baked&&self.target==Some(t){self.start_at(t,dir)}
  }
 }
 pub fn poll(&mut self)->BakeStatus{
  if self.on_demand{self.drain_demand();}
  self.start_deferred_at(Instant::now());
  let (ready,status)={let mut g=lock(&self.shared);(g.ready.take(),g.status)};
  if let Some((generation,d))=ready{if generation==self.shared.generation.load(Ordering::Acquire){self.disk=Some(d);if let Some(t)=self.target{self.bad_targets.remove(&t);}self.drop_session();}}
  status
 }
 /// Read-only diagnostic for native-resource handoff QA: (foreground session, worker thread, disk).
 #[allow(dead_code)] pub fn diagnostic_resources(&self)->(bool,bool,bool){(self.session.is_some()||self.transient_session.is_some(),self.worker_started,self.disk.is_some())}
 /// LRU accounting diagnostic: retained bytes and entries (native memory is separate).
 #[allow(dead_code)] pub fn diagnostic_cache(&self)->(usize,usize){(self.mem.bytes,self.mem.entries.len())}
 pub fn cancel(&mut self){self.demand.cancel();self.end_gait_transition();self.target=None;self.disk=None;self.repair_attempted=false;self.defer_until=None;self.delayed=None;let mut g=lock(&self.shared);self.shared.generation.fetch_add(1,Ordering::AcqRel);self.shared.chosen.store(0,Ordering::Release);self.shared.elapsed_ms.store(0,Ordering::Release);g.pending=None;g.ready=None;g.status=BakeStatus::default();}
 pub fn clear(&mut self){self.mem.clear();}
 /// Deep rest uses a smaller budget; clear only on entry, restore lazily on wake.
 pub fn set_sleep_cache(&mut self,on:bool){self.mem.set_sleep(on);}
 /// Explicit QA-only configuration; no UI, environment or release setting uses this.
 #[doc(hidden)] #[allow(dead_code)] pub fn set_qa_worker_count(&mut self,n:usize)->Result<(),String>{if n<1||n>MAX_BAKE_WORKERS||self.worker_started||self.target.is_some(){return Err("invalid QA worker count or cache already started".into())}self.qa_workers=Some(n);Ok(())}
 /// Chosen count for current cold job, currently live workers, finished job elapsed ms.
 #[doc(hidden)] #[allow(dead_code)] pub fn diagnostic_bake_pool(&self)->(usize,usize,u64){(self.shared.chosen.load(Ordering::Acquire),self.shared.live.load(Ordering::Acquire),self.shared.elapsed_ms.load(Ordering::Acquire))}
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
 /// Quarantine a known corrupt target in-process, preserving its file until
 /// an atomic replacement exists. At most one automatic repair per active
 /// selection; a failed repair leaves realtime rendering available.
 fn repair_bad_disk(&mut self){
  let dir=self.disk.take().and_then(|d|d.path.parent().map(Path::to_owned));
  let Some(t)=self.target else{return};
  self.bad_targets.insert(t);self.mem.clear();self.end_gait_transition();
  if self.repair_attempted||!self.baked{
   // If a warm handoff is in flight, invalidate it as well: it may own a
   // validated header pointing at the same corrupt record.
   let mut g=lock(&self.shared);self.shared.generation.fetch_add(1,Ordering::AcqRel);g.pending=None;g.ready=None;g.status.state=3;return
  }
  self.repair_attempted=true;self.defer_until=None;self.delayed=None;
  self.start_at(t,dir.or_else(root_dir));
 }
 pub fn frame(&mut self,id:u32,scale:f64)->Result<Rc<Frame>,String>{let t=Target::new(0,scale).ok_or("invalid scale")?;let key=(id,t.scale);if self.baked&&self.disk.is_none(){self.poll();}if self.on_demand{self.drain_demand();}if let Some(f)=self.mem.get(key){if self.on_demand&&!self.mem.sleep{self.demand.offer(id,t.scale,&f);}return Ok(f)}if self.baked{if self.target.map(|a|a.scale)==Some(t.scale){if let Some(d)=self.disk.as_mut(){match d.load(id){Ok(Some(f))=>{let f=Rc::new(f);self.mem.put(key,f.clone());return Ok(f)},Ok(None)=>{},Err(_)=>{self.repair_bad_disk();}}}}}// An uncommon cache miss while a transient native session exists reuses it.
  // Avoid owning two foreground renderers simultaneously.
  let f=if let Some(s)=self.transient_session.as_mut(){Rc::new(s.render(id,t.value())?)}else{
   if self.session.is_none(){self.session=Some(render::RenderSession::with_canvas_history(self.canvas_history)?);}
   Rc::new(self.session.as_mut().unwrap().render(id,t.value())?)
  };if self.on_demand&&!self.mem.sleep{self.demand.offer(id,t.scale,&f);}self.mem.put(key,f.clone());Ok(f)}
}
impl Drop for FrameCache{fn drop(&mut self){self.cancel();{let mut g=lock(&self.shared);g.stop=true;self.shared.wake.notify_one();}if let Some(h)=self.worker_handle.take(){let _=h.join();}self.session.take();}}
#[cfg(test)] mod tests{use super::*;
 fn pack_count(dir:&Path)->usize{fs::read_dir(dir).unwrap().flatten().filter(|e|e.path().extension().and_then(|x|x.to_str())==Some("ccrp")).count()}
 fn wait_ready(c:&mut FrameCache)->BakeStatus{let start=Instant::now();loop{let st=c.poll();if st.state==2{return st}assert_eq!(st.state,1,"unexpected bake status {st:?}");assert!(start.elapsed()<Duration::from_secs(180),"cache timed out");thread::sleep(Duration::from_millis(10));}}
 #[test]fn bake_worker_count_bounds(){assert_eq!(worker_count(None),2);for n in [0,1,2,3,4,7,8,64]{assert_eq!(worker_count(Some(n)),match n{0=>2,1|2=>1,_=>(n-1).min(6)});}let mut c=FrameCache::new();assert!(c.set_qa_worker_count(0).is_err());assert!(c.set_qa_worker_count(7).is_err());assert!(c.set_qa_worker_count(6).is_ok());assert_eq!(c.diagnostic_bake_pool(),(0,0,0));}
 #[test]fn sleep_budget_once_and_restore(){let mut m=Memory::new();for i in 0..150{m.put((i,0),Rc::new(Frame::from_pixels(1,1,0,0,vec![0;4]).unwrap()));}m.set_sleep(true);assert_eq!(m.entries.len(),0);for i in 0..150{m.put((i,0),Rc::new(Frame::from_pixels(1,1,0,0,vec![0;4]).unwrap()));}assert_eq!(m.entries.len(),SLEEP_ENTRIES);assert_eq!(m.limit(),SLEEP_MEM);m.set_sleep(true);assert_eq!(m.entries.len(),SLEEP_ENTRIES);m.set_sleep(false);assert_eq!(m.limit(),MAX_MEM);m.set_baked(true);m.set_sleep(true);assert_eq!(m.limit(),SLEEP_MEM);m.set_sleep(false);assert_eq!(m.limit(),MAX_BAKED_MEM);}

 fn fake_shared()->Shared{Shared{generation:AtomicU64::new(1),signal:Mutex::new(Signal{pending:None,stop:false,status:BakeStatus::default(),ready:None}),wake:Condvar::new(),chosen:AtomicUsize::new(0),live:AtomicUsize::new(0),elapsed_ms:AtomicU64::new(0),running:AtomicBool::new(false)}}
 fn fake_stage(label:&str)->(StagingGuard,OrderedStage){let p=std::env::temp_dir().join(format!("ccr-stage-{label}-{}-{}.tmp",std::process::id(),STAGING_SEQ.fetch_add(1,Ordering::Relaxed)));let f=OpenOptions::new().write(true).create_new(true).open(&p).unwrap();(StagingGuard(Some(p)),(Mutex::new(Stage{file:BufWriter::new(f),next:0,bytes:0,failure:None}),Condvar::new()))}
 #[test]fn ordered_writer_reverse_completion(){let s=fake_shared();let j=Job{generation:1,target:Target::new(0,0.275).unwrap(),workers:2,repair:false,not_before:None};let (_guard,stage)=fake_stage("order");
  thread::scope(|scope|{let a=scope.spawn(||append_ordered(&s,j,&stage,1,[20,0,0,1,1,1],&[2]));thread::sleep(Duration::from_millis(30));assert_eq!(stage_lock(&stage).next,0);assert_eq!(append_ordered(&s,j,&stage,0,[10,0,0,1,1,1],&[1]).unwrap(),1);assert_eq!(a.join().unwrap().unwrap(),2);});
  let mut a=stage_lock(&stage);a.file.flush().unwrap();let bytes=fs::read(_guard.0.as_ref().unwrap()).unwrap();assert_eq!(bytes.len(),50);assert_eq!(u32::from_le_bytes(bytes[0..4].try_into().unwrap()),10);assert_eq!(bytes[24],1);assert_eq!(u32::from_le_bytes(bytes[25..29].try_into().unwrap()),20);assert_eq!(bytes[49],2);
 }
 #[test]fn ordered_writer_cancel_and_failure(){let s=fake_shared();let j=Job{generation:1,target:Target::new(0,0.275).unwrap(),workers:2,repair:false,not_before:None};let (_guard,stage)=fake_stage("cancel");
  thread::scope(|scope|{let a=scope.spawn(||append_ordered(&s,j,&stage,1,[20,0,0,1,1,1],&[2]));thread::sleep(Duration::from_millis(30));{let _l=lock(&s);s.generation.fetch_add(1,Ordering::AcqRel);}assert_eq!(a.join().unwrap().unwrap_err(),"cancelled");});
  assert_eq!(stage_lock(&stage).next,0);
  let j=Job{generation:2,..j};{stage_lock(&stage).bytes=MAX_FILE;}let err=append_ordered(&s,j,&stage,0,[10,0,0,1,1,1],&[1]).unwrap_err();assert_eq!(err,"baked data exceeds disk limit");fail_stage(&stage,err.clone());assert_eq!(append_ordered(&s,j,&stage,1,[20,0,0,1,1,1],&[2]).unwrap_err(),err);assert_eq!(stage_lock(&stage).next,0);
 }
 #[cfg(windows)] #[test]fn native_pool_smoke_two_workers(){
  let root=std::env::temp_dir().join(format!("ccr-native-pool-{}-{}",std::process::id(),STAGING_SEQ.fetch_add(1,Ordering::Relaxed)));
  let t=Target::new(2,0.275).unwrap();let mut c=FrameCache::new();c.set_qa_worker_count(2).unwrap();c.set_baked(true);c.target=Some(t);c.start_at(t,Some(root.clone()));
  let started=Instant::now();loop{let st=c.poll();if st.state==2{assert_eq!(st.done,1698);break}assert_eq!(st.state,1);assert!(started.elapsed()<Duration::from_secs(180),"pool timed out");thread::sleep(Duration::from_millis(20));}
  let(n,live,elapsed)=c.diagnostic_bake_pool();assert_eq!(n,2);assert_eq!(live,0);assert!(elapsed>0);assert_eq!(c.diagnostic_resources(),(false,true,true));
  for id in frame_ids(2){assert!(!c.frame(id,t.value()).unwrap().pixels.is_empty());assert_eq!(c.poll().state,2);assert!(c.diagnostic_cache().0<=MAX_BAKED_MEM)}
  assert_eq!(c.diagnostic_resources(),(false,true,true));drop(c);
  assert_eq!(pack_count(&root),1);assert!(index_path(&root.join(t.file())).is_file());fs::remove_dir_all(root).unwrap();
 }
 #[test]fn exact_dpi_scale_key(){for dpi in [1.,1.25,1.5,1.75,2.]{for sz in [55.,78.,116.]{let k=Target::new(0,dpi*sz/200.).unwrap();assert_eq!(k.value().to_bits(),(dpi*sz/200.).to_bits());}}assert_ne!(Target::new(0,0.34375),Target::new(0,0.3438));assert_eq!(MAGIC,if cfg!(target_arch="aarch64"){b"CCRA0009"}else{b"CCRP0009"});assert_eq!(cache_namespace().ends_with("-arm64"),cfg!(target_arch="aarch64"));assert_eq!(REV,"frame-cache-v9");assert_eq!(EMBEDDED_PACK_SHA256.len(),64);assert!(EMBEDDED_PACK_SHA256.bytes().all(|b|b.is_ascii_hexdigit()&&!b.is_ascii_uppercase()));assert!(Target::new(14,0.275).is_some());assert!(Target::new(15,0.275).is_none());}
 #[test]fn ids_match_upstream(){
  // Pinned C++ frameIds order: legacy 1634, coat-specific new clips, shared
  // new clips, then coat-independent yarn/flip interleaved (64).
  for coat in 0..15u8{let ids=frame_ids(coat);let expected=match coat{0|1=>5192,12=>5554,13=>5531,14=>5520,_=>1698};
   assert_eq!(ids.len(),expected,"coat {coat}");assert_eq!(ids.iter().copied().collect::<std::collections::HashSet<_>>().len(),expected);assert_eq!(ids[0],(coat as u32)<<12);assert_eq!(*ids.last().unwrap(),17<<16|31);assert_eq!(ids[expected-64],16<<16);assert_eq!(ids[expected-63],17<<16);}
  assert!(frame_ids(15).is_empty());
 }
 #[test]fn old_magic_rejected_even_on_same_path(){
  let t=Target::new(14,0.275).unwrap();
  for (label,magic) in [("v7",b"CCRP0007"),("v8",b"CCRP0008")]{
   let p=std::env::temp_dir().join(format!("catcursor-cache-old-{label}-{}-{:?}.ccrp",std::process::id(),std::thread::current().id()));
   let mut f=OpenOptions::new().write(true).create_new(true).open(&p).unwrap();f.write_all(magic).unwrap();write_u32(&mut f,14).unwrap();write_u64(&mut f,t.scale).unwrap();write_u32(&mut f,frame_ids(14).len() as u32).unwrap();drop(f);
   let original=fs::read(&p).unwrap();let bad=inspect(&p,t).err().unwrap();assert_eq!(fs::read(&p).unwrap(),original);
   fs::remove_file(&p).unwrap();assert_eq!(bad,"unsupported cache header");
  }
 }
 #[test]fn cache_v9_digest_must_match_even_on_same_path(){
  let p=std::env::temp_dir().join(format!("catcursor-cache-foreign-digest-{}-{:?}.ccrp",std::process::id(),std::thread::current().id()));
  let t=Target::new(0,0.275).unwrap();let mut f=OpenOptions::new().write(true).create_new(true).open(&p).unwrap();
  write_header(&mut f,t,frame_ids(t.coat).len()).unwrap();f.seek(SeekFrom::Start(24)).unwrap();f.write_all(&[b'0';64]).unwrap();drop(f);
  assert_eq!(fs::metadata(&p).unwrap().len(),HEADER_BYTES);
  let bad=inspect(&p,t).err().unwrap();fs::remove_file(&p).unwrap();assert_eq!(bad,"cache pack identity mismatch");
 }
 #[test]fn gait_pose_lookup_is_pure(){let c=FrameCache::new();for coat in 0..15u8{
  let id=(coat as u32)<<12;let p=c.gait_pose(id,0.275).unwrap();assert!(p.iter().all(|v|v.is_finite()),"coat {coat}");
 }assert_eq!(c.diagnostic_resources(),(false,false,false));assert_eq!(c.diagnostic_cache(),(0,0));assert!(c.gait_pose(16<<16,0.275).is_err());}
 #[test]fn png_roundtrip(){let f=Frame::from_pixels(2,1,-2,3,vec![20,40,60,255,0,0,0,0]).unwrap();let raw=encode(&f).unwrap();let r=Record{x:f.x,y:f.y,w:f.width,h:f.height,off:0,len:raw.len() as u32};let q=decode(&raw,r).unwrap();assert_eq!((q.width,q.height,q.x,q.y,q.pixels),(2,1,-2,3,f.pixels));assert!(decode(&raw[..24],r).is_err());}
 #[cfg(windows)] #[test]fn rendered_alpha_png_exact(){let mut alpha_pixels=0usize;for coat in 0..15u8{for clip in [render::Clip::Idle,render::Clip::Walk,render::Clip::Purr360,render::Clip::Ball]{for scale in [0.39,0.78]{let id=render::sprite_id(coat,clip,0.7,0.3);let f=render::render(id,scale).unwrap();alpha_pixels+=f.pixels.chunks_exact(4).filter(|p|p[3]>0&&p[3]<255).count();let raw=encode(&f).unwrap();let r=Record{x:f.x,y:f.y,w:f.width,h:f.height,off:0,len:raw.len() as u32};let q=decode(&raw,r).unwrap();assert_eq!((q.width,q.height,q.x,q.y),(f.width,f.height,f.x,f.y));assert_eq!(q.pixels,f.pixels,"coat {coat}, clip {clip:?}, scale {scale}, id {id}");}}}assert!(alpha_pixels>0);}
 #[test]fn staging_cleanup_on_unwind(){let p=std::env::temp_dir().join(format!("catcursor-pure-test-cleanup-{}-{:?}.tmp",std::process::id(),std::thread::current().id()));let r=std::panic::catch_unwind(||{let mut guard=StagingGuard(None);let _f=OpenOptions::new().write(true).create_new(true).open(&p).unwrap();guard.0=Some(p.clone());panic!("test failure");});assert!(r.is_err());assert!(!p.exists());}
 #[test]fn lru_is_bounded(){let mut m=Memory::new();for i in 0..600{let f=Rc::new(Frame::from_pixels(1,1,0,0,vec![0;4]).unwrap());m.put((i,10000),f);}assert_eq!(m.entries.len(),MAX_ENTRIES);assert_eq!(m.bytes,MAX_ENTRIES*4);assert!(m.get((0,10000)).is_none());assert!(m.get((599,10000)).is_some());m.clear();assert_eq!(m.bytes,0);}
 #[test]fn baked_budget_reweights_hot_entries(){let mut m=Memory::new();for i in 0..30{let mut px=Vec::with_capacity(1024*1024);px.extend_from_slice(&[0;4]);let f=Rc::new(Frame::from_pixels(1,1,0,0,px).unwrap());m.put((i,10000),f);}assert_eq!(m.bytes,120);assert_eq!(m.entries.len(),30);m.set_baked(true);let n=m.entries.len();assert!(n>0&&n<30&&m.bytes<=MAX_BAKED_MEM);assert!(m.get((0,10000)).is_none());assert!(m.get((29,10000)).is_some());m.set_baked(false);assert_eq!(m.entries.len(),n);assert_eq!(m.bytes,n*4);}
 #[test]fn live_target_latest_and_duplicate_suppression(){
  // No native worker runs in this unit test. Control the coordinator signal
  // directly to exercise pending replacement and token invalidation.
  let mut c=FrameCache::new();c.worker_started=true;
  let a=Target::new(2,0.275).unwrap();let b=Target::new(2,0.39).unwrap();
  let z=Target::new(14,0.58).unwrap();
  c.set_target_at(a,None);assert!(c.target.is_none());assert!(lock(&c.shared).pending.is_none());
  c.set_baked(true);assert!(lock(&c.shared).pending.is_none());
  c.set_target_at(a,None);let first=lock(&c.shared).pending.unwrap();
  c.set_target_at(a,None);assert_eq!(lock(&c.shared).pending.unwrap().generation,first.generation);
  c.set_baked(true);assert_eq!(lock(&c.shared).pending.unwrap().generation,first.generation);
  c.set_target_at(b,None);assert!(!active(&c.shared,first));let second=lock(&c.shared).pending.unwrap();
  c.set_target_at(z,None);assert!(!active(&c.shared,second));
  assert_eq!(lock(&c.shared).pending.unwrap().target,z);
  assert_eq!(c.poll().coat,14);assert_eq!(c.poll().scale.to_bits(),z.scale);
  c.set_baked(false);assert!(c.target.is_none());assert!(lock(&c.shared).pending.is_none());assert_eq!(c.poll().state,0);
  c.set_baked(true);assert!(lock(&c.shared).pending.is_none());assert!(c.target.is_none());
  c.set_target_at(b,None);assert_eq!(lock(&c.shared).pending.unwrap().target,b);
 }
 #[test]fn live_size_debounce_is_trailing_and_cold_only(){
  let mut c=FrameCache::new();c.worker_started=true;c.set_baked(true);
  let a=Target::new(2,0.275).unwrap();let b=Target::new(2,0.39).unwrap();
  // Future logical clock avoids wall-time test flakiness; expiry is driven
  // through the same deterministic helper used by poll().
  let now=Instant::now()+Duration::from_secs(60);
  c.defer_cold_bake_at(now);c.set_target_at(a,None);
  assert_eq!(c.delayed.as_ref().map(|x|x.0),Some(a));assert!(c.bake_delay_remaining().is_some());assert!(lock(&c.shared).pending.is_none());
  c.start_deferred_at(now+Duration::from_millis(199));assert!(lock(&c.shared).pending.is_none());
  let second_click=now+Duration::from_millis(150);
  c.defer_cold_bake_at(second_click);c.set_target_at(b,None);
  assert_eq!(c.delayed.as_ref().map(|x|x.0),Some(b));
  c.start_deferred_at(now+COLD_SIZE_GRACE);assert!(lock(&c.shared).pending.is_none());
  c.start_deferred_at(second_click+COLD_SIZE_GRACE);assert_eq!(lock(&c.shared).pending.unwrap().target,b);
  assert!(c.delayed.is_none());assert!(c.bake_delay_remaining().is_none());
  c.set_baked(false);assert!(lock(&c.shared).pending.is_none());
  c.set_baked(true);c.defer_cold_bake_at(now);c.set_target_at(a,None);c.cancel();
  c.start_deferred_at(now+COLD_SIZE_GRACE);assert!(lock(&c.shared).pending.is_none());assert!(c.delayed.is_none());
 }
 #[test]fn live_hot_targets_reused_without_worker(){
  // Synthetic valid pack records test scheduling/metadata and preservation,
  // not renderer equivalence. Native full pack SHA regression is separate.
  let root=std::env::temp_dir().join(format!("ccr-hot-live-{}-{}",std::process::id(),STAGING_SEQ.fetch_add(1,Ordering::Relaxed)));
  fs::create_dir_all(&root).unwrap();
  let a=Target::new(2,0.275).unwrap();let b=Target::new(6,0.39).unwrap();
  let data=encode(&Frame::from_pixels(1,1,0,0,vec![0;4]).unwrap()).unwrap();
  for t in [a,b]{
   let mut f=BufWriter::new(File::create(root.join(t.file())).unwrap());let ids=frame_ids(t.coat);
   write_header(&mut f,t,ids.len()).unwrap();
   for id in ids{for v in [id,0,0,1,1,data.len() as u32]{write_u32(&mut f,v).unwrap()}f.write_all(&data).unwrap()}
   f.flush().unwrap();drop(f);let d=inspect_and_index(&root.join(t.file()),t).unwrap();drop(d);
  }
  let original=fs::read(root.join(a.file())).unwrap();let stamp=fs::metadata(root.join(a.file())).unwrap().modified().unwrap();
  let mut c=FrameCache::new();c.set_baked(true);
  for t in [a,b,a]{
   c.defer_cold_bake();c.set_target_at(t,Some(root.clone()));assert!(c.bake_delay_remaining().is_none());assert_eq!(c.poll().state,2);assert_eq!(c.poll().coat,t.coat as i32);
   assert_eq!(c.diagnostic_resources(),(false,false,true));assert!(!c.worker_started);
   let generation=c.shared.generation.load(Ordering::Acquire);c.set_target_at(t,Some(root.clone()));assert_eq!(c.shared.generation.load(Ordering::Acquire),generation);
   assert_eq!(c.frame(frame_ids(t.coat)[0],t.value()).unwrap().pixels,vec![0;4]);
  }
  // Simulate a cold predecessor still draining while returning to A.
  // The exact disk is installed immediately, yet state 2 is withheld until
  // the prior worker group has joined.
  c.worker_started=true;c.shared.running.store(true,Ordering::Release);
  let cold=Target::new(6,0.58).unwrap();
  c.set_target_at(cold,Some(root.clone()));let prior=lock(&c.shared).pending.unwrap();
  c.set_target_at(a,Some(root.clone()));assert!(!active(&c.shared,prior));
  assert!(c.disk.is_some());assert_eq!(c.poll().state,1);assert_eq!(c.poll().done,c.poll().total);
  let queued=lock(&c.shared).pending.unwrap();assert_eq!(queued.target,a);
  c.clear();assert_eq!(c.frame(frame_ids(a.coat)[0],a.value()).unwrap().pixels,vec![0;4]);
  assert!(!c.diagnostic_resources().0); // true disk read, no fallback renderer
  c.shared.running.store(false,Ordering::Release);
  // Simulated coordinator returns the valid index, instead of fabricating render evidence.
  let disk=inspect(&root.join(a.file()),a).unwrap();
  {let mut g=lock(&c.shared);g.pending=None;g.ready=Some((queued.generation,disk));g.status.state=2;}
  assert_eq!(c.poll().state,2);
  assert_eq!(fs::read(root.join(a.file())).unwrap(),original);assert_eq!(fs::metadata(root.join(a.file())).unwrap().modified().unwrap(),stamp);
  assert_eq!(pack_count(&root),2);drop(c);fs::remove_dir_all(root).unwrap();
 }
 // Synthetic exact-format packs exercise persisted PNG bytes and ownership,
 // not the independent real-render SHA oracle (the native QA owns that).
 fn io_fixture(label:&str)->(PathBuf,Target,Vec<u32>){
  let root=std::env::temp_dir().join(format!("ccr-io-{label}-{}-{}",std::process::id(),STAGING_SEQ.fetch_add(1,Ordering::Relaxed)));
  fs::create_dir_all(&root).unwrap();let t=Target::new(2,0.275).unwrap();let ids=frame_ids(t.coat);
  let pngs=[encode(&Frame::from_pixels(2,1,-2,3,vec![11,22,33,255,44,55,66,255]).unwrap()).unwrap(),encode(&Frame::from_pixels(2,1,4,-5,vec![77,88,99,255,100,110,120,255]).unwrap()).unwrap()];
  let mut f=BufWriter::new(File::create(root.join(t.file())).unwrap());write_header(&mut f,t,ids.len()).unwrap();
  for (i,&id) in ids.iter().enumerate(){let k=i%2;let (x,y)=if k==0{(-2i32,3i32)}else{(4,-5)};let data=&pngs[k];for v in [id,x as u32,y as u32,2,1,data.len() as u32]{write_u32(&mut f,v).unwrap()}f.write_all(data).unwrap();}
  f.flush().unwrap();drop(f);(root,t,ids)
 }
 #[test]fn persistent_reader_matches_independent_reopens_and_rejects_corruption(){
  let (root,t,ids)=io_fixture("seek");let path=root.join(t.file());let mut disk=inspect(&path,t).unwrap();
  assert!(disk.reader.is_some());assert!(disk.load(u32::MAX).unwrap().is_none());
  // Read all exact bytes out of order; compare against prior open/seek path.
  for &id in ids.iter().rev().chain(ids.iter()){
   let r=disk.records[&id];let mut old=File::open(&path).unwrap();old.seek(SeekFrom::Start(r.off)).unwrap();let mut bytes=vec![0;r.len as usize];old.read_exact(&mut bytes).unwrap();let expected=decode(&bytes,r).unwrap();let actual=disk.load(id).unwrap().unwrap();
   assert_eq!((actual.x,actual.y,actual.width,actual.height),(expected.x,expected.y,expected.width,expected.height));assert_eq!(actual.pixels,expected.pixels);
  }
  // Corruption in the held inode (not only a replaced path) still fails.
  let id=ids[0];let r=disk.records[&id];let mut writer=OpenOptions::new().write(true).open(&path).unwrap();writer.seek(SeekFrom::Start(r.off)).unwrap();writer.write_all(&[0]).unwrap();writer.sync_all().unwrap();drop(writer);
  assert_eq!(disk.load(id).err().unwrap(),"invalid cached PNG");assert!(inspect(&path,t).is_err());
  drop(disk);fs::remove_dir_all(root).unwrap();
 }
 #[test]fn persistent_reader_rename_replacement_delete_and_prune(){
  let (root,t,ids)=io_fixture("rename");let path=root.join(t.file());let staged=root.join("staging-test.tmp");
  // Validate a staging reader, then transfer across an ordinary publication.
  fs::rename(&path,&staged).unwrap();let mut d=inspect(&staged,t).unwrap();let expected=d.load(ids[0]).unwrap().unwrap().pixels;
  fs::rename(&staged,&path).unwrap();d.path=path.clone();assert_eq!(d.load(ids[0]).unwrap().unwrap().pixels,expected);
  // Same descriptor keeps immutable bytes when the name is replaced.
  let moved=root.join("old-valid.tmp");fs::rename(&path,&moved).unwrap();fs::write(&path,b"not a cache").unwrap();
  assert!(inspect(&path,t).is_err());assert_eq!(d.load(ids[0]).unwrap().unwrap().pixels,expected);
  fs::remove_file(&path).unwrap();fs::remove_file(&moved).unwrap();assert_eq!(d.load(ids[0]).unwrap().unwrap().pixels,expected);
  drop(d);
  // Retention must not be blocked by our reader on Windows (share-delete).
  let (pr,t2,keys)=io_fixture("prune");let old=pr.join(t2.file());let mut d=inspect(&old,t2).unwrap();let expected=d.load(keys[0]).unwrap().unwrap().pixels;
  OpenOptions::new().write(true).open(&old).unwrap().set_times(std::fs::FileTimes::new().set_modified(std::time::UNIX_EPOCH+Duration::from_secs(10_000))).unwrap();
  let mut keep=PathBuf::new();for i in 0..8{let p=pr.join(format!("cat-prune-{i}.ccrp"));fs::write(&p,b"unused fixture").unwrap();keep=p;}
  prune(&pr,&keep);
  assert!(File::open(&old).is_err());assert_eq!(d.load(keys[0]).unwrap().unwrap().pixels,expected);
  drop(d);assert_eq!(fs::read_dir(&pr).unwrap().count(),8);fs::remove_dir_all(pr).unwrap();fs::remove_dir_all(root).unwrap();
 }
 #[test]fn persistent_reader_lifecycle_switch_cancel_and_drop(){
  let (root,a,ids)=io_fixture("lifecycle");drop(inspect_and_index(&root.join(a.file()),a).unwrap());let mut c=FrameCache::new();c.set_baked(true);c.set_target_at(a,Some(root.clone()));assert_eq!(c.poll().state,2);assert!(c.disk.as_ref().unwrap().reader.is_some());assert!(!c.diagnostic_resources().0);
  c.frame(ids[0],a.value()).unwrap();let other=Target::new(a.coat,0.39).unwrap();let mut bytes=fs::read(root.join(a.file())).unwrap();bytes[12..20].copy_from_slice(&other.scale.to_le_bytes());fs::write(root.join(other.file()),bytes).unwrap();drop(inspect_and_index(&root.join(other.file()),other).unwrap());
  c.set_target_at(other,Some(root.clone()));assert_eq!(c.poll().state,2);assert_eq!(c.disk.as_ref().unwrap().path,root.join(other.file()));
  // Switch and cancel release the former descriptor: opening a Windows
  // delete-denying exclusive handle after cancellation must succeed.
  fs::remove_file(root.join(a.file())).unwrap();c.frame(ids[0],other.value()).unwrap();c.cancel();assert!(c.disk.is_none());assert_eq!(c.poll().state,0);
  #[cfg(windows)] {use std::os::windows::fs::OpenOptionsExt;let _exclusive=OpenOptions::new().read(true).share_mode(0).open(root.join(other.file())).unwrap();}
  fs::remove_file(root.join(other.file())).unwrap();drop(c);fs::remove_dir_all(root).unwrap();
 }
 #[test]fn legacy_migrates_without_render_workers_and_next_attach_is_immediate(){
  let(root,t,ids)=io_fixture("migration");let path=root.join(t.file());let before=fs::read(&path).unwrap();
  let modified=fs::metadata(&path).unwrap().modified().unwrap();assert!(!index_path(&path).exists());
  let mut c=FrameCache::new();c.set_baked(true);c.set_target_at(t,Some(root.clone()));assert!(c.worker_started);
  let ready=wait_ready(&mut c);assert_eq!(ready.done,ids.len() as i32);let(chosen,live,_)=c.diagnostic_bake_pool();assert_eq!((chosen,live),(0,0));assert_eq!(c.diagnostic_resources(),(false,true,true));
  assert!(index_path(&path).is_file());assert_eq!(fs::read(&path).unwrap(),before);assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(),modified);drop(c);
  let mut hot=FrameCache::new();hot.set_baked(true);hot.defer_cold_bake();hot.set_target_at(t,Some(root.clone()));assert_eq!(hot.poll().state,2);assert_eq!(hot.diagnostic_resources(),(false,false,true));assert!(hot.bake_delay_remaining().is_none());
  let mut independent=inspect(&path,t).unwrap();
  for id in ids{let a=hot.frame(id,t.value()).unwrap();let b=independent.load(id).unwrap().unwrap();assert_eq!((a.x,a.y,a.width,a.height),(b.x,b.y,b.width,b.height));assert_eq!(a.pixels,b.pixels);assert!(hot.diagnostic_cache().0<=MAX_BAKED_MEM);}
  assert!(!hot.diagnostic_resources().0);drop((hot,independent));fs::remove_dir_all(root).unwrap();
 }
 #[test]fn sidecar_is_bounded_and_rechecks_actually_requested_record(){
  let(root,t,ids)=io_fixture("index");let path=root.join(t.file());drop(inspect_and_index(&path,t).unwrap());
  let idx=index_path(&path);let original=fs::read(&idx).unwrap();let mut damaged=original.clone();damaged[4]^=0x80;fs::write(&idx,&damaged).unwrap();assert!(inspect_index(&path,t).is_err());
  // Even a syntactically consistent sidecar with recomputed checksum is
  // untrusted for crop fields. The actual record must match on access.
  let mut forged=original.clone();let first_x=(INDEX_FIXED as usize-32)+8+4;forged[first_x..first_x+4].copy_from_slice(&33u32.to_le_bytes());
  let n=forged.len()-32;let hash=Sha256::digest(&forged[..n]);forged[n..].copy_from_slice(&hash);fs::write(&idx,&forged).unwrap();
  let mut d=inspect_index(&path,t).unwrap();assert_eq!(d.load(ids[0]).unwrap_err(),"cache record changed");drop(d);
  fs::write(&idx,&original).unwrap();let other=Target::new(t.coat,t.value()+0.01).unwrap();assert!(inspect_index(&path,other).is_err());
  let mut bad=original.clone();bad.push(0);fs::write(&idx,bad).unwrap();assert!(inspect_index(&path,t).is_err());
  let mut d=inspect_and_index(&path,t).unwrap();assert!(d.load(ids[0]).unwrap().is_some());drop(d);assert!(inspect_index(&path,t).is_ok());
  fs::remove_dir_all(root).unwrap();
 }
 fn damage_idat(path:&Path,r:Record){
  let mut file=OpenOptions::new().read(true).write(true).open(path).unwrap();
  file.seek(SeekFrom::Start(r.off)).unwrap();let mut bytes=vec![0;r.len as usize];file.read_exact(&mut bytes).unwrap();
  let mut i=8;let mut changed=false;
  while i+12<=bytes.len(){let n=u32::from_be_bytes(bytes[i..i+4].try_into().unwrap())as usize;
   if i+12+n>bytes.len(){break}
   if &bytes[i+4..i+8]==b"IDAT"&&n>0{bytes[i+8]^=0x80;changed=true;break}i+=12+n;
  }
  assert!(changed);assert!(png_size(&bytes,r.w,r.h));
  file.seek(SeekFrom::Start(r.off)).unwrap();file.write_all(&bytes).unwrap();file.sync_all().unwrap();
 }
 #[test]fn obsolete_generation_cannot_prune_or_scan_successor_target(){
  let(root,t,_)=io_fixture("retention-cancel");let path=root.join(t.file());
  for i in 0..8{fs::write(root.join(format!("cat-test-{i}.ccrp")),b"fixture").unwrap();}
  let s=fake_shared();let stale=Job{generation:1,target:t,workers:1,repair:false,not_before:None};
  s.generation.store(2,Ordering::Release);
  assert_eq!(inspect_checked(&path,t,Some((&s,stale))).err().unwrap(),"cancelled");
  prune_guarded(&root,&path,Some((&s,stale)));assert_eq!(pack_count(&root),9);
  let current=Job{generation:2,..stale};prune_guarded(&root,&path,Some((&s,current)));assert_eq!(pack_count(&root),8);assert!(path.is_file());
  fs::remove_dir_all(root).unwrap();
 }
 #[test]fn damaged_body_queues_one_repair_without_switch_or_restart(){
  let(root,t,ids)=io_fixture("repair-queue");let path=root.join(t.file());
  let mut d=inspect_and_index(&path,t).unwrap();damage_idat(&path,d.records[&ids[0]]);assert!(inspect(&path,t).is_ok());assert!(d.load(ids[0]).is_err());
  let mut c=FrameCache::new();c.baked=true;c.mem.set_baked(true);c.target=Some(t);c.disk=Some(d);c.worker_started=true;
  c.repair_bad_disk();let job=lock(&c.shared).pending.unwrap();assert!(job.repair);assert_eq!(job.target,t);assert!(c.disk.is_none());assert!(c.bad_targets.contains(&t));assert_eq!(c.poll().state,1);
  c.set_target_at(t,Some(root.clone()));assert_eq!(lock(&c.shared).pending.unwrap().generation,job.generation);
  // A second failed read in the same activation cannot create an endless
  // repair job and cannot reattach a previously queued stale Ready.
  c.disk=Some(inspect(&path,t).unwrap());c.repair_bad_disk();assert!(!active(&c.shared,job));assert!(lock(&c.shared).pending.is_none());assert_eq!(c.poll().state,3);
  let other=Target::new(t.coat,t.value()+0.01).unwrap();c.set_target_at(other,Some(root.clone()));assert!(!lock(&c.shared).pending.unwrap().repair);
  c.set_target_at(t,Some(root.clone()));assert!(lock(&c.shared).pending.unwrap().repair);assert!(c.disk.is_none());
  drop(c);fs::remove_dir_all(root).unwrap();
 }
 #[cfg(windows)]#[test]fn native_corrupt_idat_repair_is_byte_and_frame_exact(){
  let root=std::env::temp_dir().join(format!("ccr-native-repair-{}-{}",std::process::id(),STAGING_SEQ.fetch_add(1,Ordering::Relaxed)));
  let t=Target::new(6,0.275).unwrap();let path=root.join(t.file());let ids=frame_ids(t.coat);
  let mut c=FrameCache::new();c.set_qa_worker_count(2).unwrap();c.set_baked(true);c.set_target_at(t,Some(root.clone()));wait_ready(&mut c);
  let before=Sha256::digest(fs::read(&path).unwrap());let record=c.disk.as_ref().unwrap().records[&ids[0]];
  damage_idat(&path,record);assert_ne!(Sha256::digest(fs::read(&path).unwrap()),before);assert!(inspect(&path,t).is_ok());c.clear();
  let fallback=c.frame(ids[0],t.value()).unwrap();let mut oracle=render::RenderSession::new().unwrap();let expected=oracle.render(ids[0],t.value()).unwrap();
  assert_eq!((fallback.x,fallback.y,fallback.width,fallback.height),(expected.x,expected.y,expected.width,expected.height));assert_eq!(fallback.pixels,expected.pixels);
  wait_ready(&mut c);assert_eq!(c.diagnostic_bake_pool().1,0);assert!(!c.diagnostic_resources().0);assert!(!c.bad_targets.contains(&t));assert_eq!(Sha256::digest(fs::read(&path).unwrap()),before);
  c.clear();for id in ids{let a=c.frame(id,t.value()).unwrap();let b=oracle.render(id,t.value()).unwrap();assert_eq!((a.x,a.y,a.width,a.height),(b.x,b.y,b.width,b.height));assert_eq!(a.pixels,b.pixels);assert!(c.diagnostic_cache().0<=MAX_BAKED_MEM);}
  assert!(!c.diagnostic_resources().0);drop((c,oracle));assert_eq!(pack_count(&root),1);assert!(index_path(&path).is_file());fs::remove_dir_all(root).unwrap();
 }
 #[test]fn disabling_cancels_without_disk(){let mut c=FrameCache::new();c.set_target(3,1.0);assert_eq!(c.poll().state,0);assert!(!c.worker_started);c.cancel();assert_eq!(c.poll().state,0);}
}

#[cfg(test)] mod fast_png_cache_qa{
 use super::*;use std::{hint::black_box,time::Instant};
 fn fixture(w:u32,h:u32,pixels:&[u8],color:png::ColorType)->Vec<u8>{
  let mut bytes=Vec::new();{let mut e=png::Encoder::new(&mut bytes,w,h);e.set_color(color);e.set_depth(png::BitDepth::Eight);e.write_header().unwrap().write_image_data(pixels).unwrap();}bytes
 }
 fn record(w:u32,h:u32)->Record{Record{x:-22,y:-33,w,h,off:0,len:0}}
 fn eq(data:&[u8],r:Record){match(decode_tiny_skia(data,r),decode(data,r)){
  (Ok(a),Ok(b))=>{assert_eq!((a.width,a.height,a.x,a.y),(b.width,b.height,b.x,b.y));assert_eq!(a.pixels,b.pixels);}
  (Err(a),Err(b))=>assert_eq!(a,b),_=>panic!("decode acceptance mismatch"),}}
 #[test] fn fast_png_all_alphas_and_negative_cases(){
  let mut rgba=Vec::new();for a in 0u8..=255{for c in 0u8..=255{rgba.extend_from_slice(&[c,255-c,c.wrapping_add(37),a]);}}
  let p=fixture(256,256,&rgba,png::ColorType::Rgba);assert!(decode_rgba8_fast(&p,record(256,256)).is_some());eq(&p,record(256,256));
  for color in [png::ColorType::Grayscale,png::ColorType::GrayscaleAlpha,png::ColorType::Rgb]{let channels=match color{png::ColorType::Grayscale=>1,png::ColorType::GrayscaleAlpha=>2,_=>3};let raw=(0..32*19*channels).map(|i|i as u8).collect::<Vec<_>>();let q=fixture(32,19,&raw,color);assert!(decode_rgba8_fast(&q,record(32,19)).is_none());eq(&q,record(32,19));}
  eq(&p[..23],record(256,256));eq(&p[..p.len()/2],record(256,256));eq(&p,record(257,256));
  let mut broken=p.clone();let mid=broken.len()/2;broken[mid]^=128;eq(&broken,record(256,256));
 }
 #[test] fn fast_png_fixture_bench(){
   let Some(root)=std::env::var_os("CC_CACHE_AB_FIXTURES")else{eprintln!("SKIP fixture performance");return};
   let mut files=std::fs::read_dir(root).unwrap().map(|e|e.unwrap().path()).filter(|p|p.extension().and_then(|e|e.to_str())==Some("bgra")).collect::<Vec<_>>();files.sort();assert_eq!(files.len(),15);
   let mut cases=Vec::new();for f in files{let d=std::fs::read(&f).unwrap();assert_eq!(d.len(),600*600*4);let(mut x0,mut y0,mut x1,mut y1)=(600,600,0,0);for y in 0..600{for x in 0..600{if d[(y*600+x)*4+3]!=0{x0=x0.min(x);x1=x1.max(x+1);y0=y0.min(y);y1=y1.max(y+1);}}}assert!(x0<x1&&y0<y1);
    for step in [2,3,4]{let(w,h)=((x1-x0+step-1)/step,(y1-y0+step-1)/step);let mut p=Vec::with_capacity(w*h*4);for y in(y0..y1).step_by(step){for x in(x0..x1).step_by(step){p.extend_from_slice(&d[(y*600+x)*4..(y*600+x)*4+4]);}}let r=record(w as u32,h as u32);let frame=Frame::from_pixels(r.w,r.h,r.x,r.y,p).unwrap();let png=encode(&frame).unwrap();eq(&png,r);assert_eq!(decode(&png,r).unwrap().pixels,frame.pixels);cases.push((r,png));}
   }
   let run=|candidate:bool|{let t=Instant::now();let mut sum=0usize;for rep in 0..16{for i in 0..328{let(r,p)=&cases[(i*17+rep*7)%cases.len()];let f=if candidate{decode(p,*r)}else{decode_tiny_skia(p,*r)}.unwrap();sum+=black_box(f.pixels.len());black_box(f);}}(t.elapsed().as_secs_f64()*1000.0,sum)};
   let mut a=Vec::new();let mut b=Vec::new();let _=run(false);let _=run(true);for pair in 0..7{let(x,y)=if pair%2==0{(run(false),run(true))}else{let y=run(true);(run(false),y)};assert_eq!(x.1,y.1);println!("pair={} order={} tiny_skia_ms={:.6} direct_ms={:.6} checksum={}",pair+1,if pair%2==0{"AB"}else{"BA"},x.0,y.0,x.1);a.push(x.0);b.push(y.0);}
   a.sort_by(f64::total_cmp);b.sort_by(f64::total_cmp);println!("PNG decode + Frame build only; 45 representative fixtures, median ref_ms={:.6} cand_ms={:.6} normalized_wall_saved_ms_per_tick={:.9}",a[3],b[3],(a[3]-b[3])/(16.0*480.0));
 }
}


#[cfg(all(test,windows))]
mod v140_cache_entry_tests{
 use super::*;
 use sha2::{Digest,Sha256};
 fn hash(f:&Frame)->String{let mut h=Sha256::new();for x in [f.width.to_le_bytes(),f.height.to_le_bytes(),f.x.to_le_bytes(),f.y.to_le_bytes()]{h.update(x);}h.update(&f.pixels);format!("{:x}",h.finalize())}
 fn wait(c:&mut FrameCache,what:impl Fn(&FrameCache)->bool){
  let start=Instant::now();while !what(c){c.poll();assert!(start.elapsed()<Duration::from_secs(30),"demand wait timeout {:?}",c.disk_cache_stats());thread::sleep(Duration::from_millis(10));}
 }
 fn proof_root()->PathBuf{let p=PathBuf::from(std::env::var_os("V140_PROOF_ROOT").expect("proof path"));fs::create_dir_all(&p).unwrap();p}
 fn names(p:&Path)->Vec<PathBuf>{fs::read_dir(p).unwrap().flatten().map(|e|e.path()).filter(|x|x.extension().and_then(|s|s.to_str())==Some("ccod")).collect()}
 #[test] fn v140_cache_native_exact_cold_restart_and_cancel(){
  let root=proof_root().join("instant-fresh");let dir=root.join(cache_demand::namespace());let mut c=FrameCache::new();c.set_on_demand(true);
  assert_eq!(c.disk_cache_stats().mode,2);assert_eq!(c.mem.limit(),MAX_BAKED_MEM);
  let mut expected=HashMap::new();
  for (coat,scale) in [(0,0.39),(11,0.58),(14,0.275),(0,f64::from_bits(0.39f64.to_bits()+1))]{
   let t=Target::new(coat,scale).unwrap();c.set_demand_target_at(t,Some(dir.clone()));
   wait(&mut c,|c|c.disk_cache_stats().index_ready);
   let ids=frame_ids(coat);for &id in ids.iter().take(8){
    let v=render::render(id,scale).unwrap();let f=c.frame(id,scale).unwrap();assert_eq!(hash(&f),hash(&v));assert_eq!(f.placement_geometry(),v.placement_geometry());
    expected.insert((id,scale.to_bits()),hash(&v));
    // At most four tasks and exact accounting with no extra scale rounding.
    assert!(c.disk_cache_stats().pending<=4);assert!(c.diagnostic_cache().0<=MAX_BAKED_MEM);
    let stored=dir.join(format!("f-{id:08x}-{:016x}.ccod",scale.to_bits()));let deadline=Instant::now();
    while !stored.is_file()||c.disk_cache_stats().pending!=0{c.frame(id,scale).unwrap();c.poll();assert!(deadline.elapsed()<Duration::from_secs(20),"async offer was not eventually committed");thread::sleep(Duration::from_millis(10));}
   }
   let before=c.disk_cache_stats().frames;let id=ids[0];for _ in 0..20{c.frame(id,scale).unwrap();}wait(&mut c,|c|c.disk_cache_stats().pending==0);assert_eq!(c.disk_cache_stats().frames,before,"repeated frame multiplied files");
  }
  let n=names(&dir);assert_eq!(n.len(),expected.len());assert!(n.iter().all(|p|fs::metadata(p).unwrap().len()>128));
  let sizes=n.iter().map(|p|fs::metadata(p).unwrap().len()).sum::<u64>();
  assert_eq!(c.disk_cache_stats().bytes,sizes);assert_eq!(c.disk_cache_stats().frames,n.len()as u32);drop(c);
  // Same disk location on a new runtime. Background read-ahead yields exact
  // frames before any foreground native session is constructed.
  let mut c=FrameCache::new();c.set_on_demand(true);let t=Target::new(0,0.39).unwrap();c.set_demand_target_at(t,Some(dir.clone()));
  wait(&mut c,|c|c.mem.entries.len()>0);
  let keys=c.mem.entries.keys().copied().collect::<Vec<_>>();assert!(!c.diagnostic_resources().0);
  for (id,bits) in keys{assert_eq!(bits,t.scale);let f=c.frame(id,t.value()).unwrap();assert_eq!(hash(&f),expected[&(id,bits)]);}
  assert!(!c.diagnostic_resources().0,"warm demand hit should avoid live renderer");
  c.cancel();assert_eq!(c.target,None);wait(&mut c,|c|!c.disk_cache_stats().index_ready);c.clear();c.set_on_demand(false);assert_eq!(c.disk_cache_stats().mode,0);drop(c);
  // Deliberately damaged own demand record. Restart cannot show corrupted
  // pixels; bad entry is removed/repaired in the async worker only.
  let id=frame_ids(0)[0];let path=dir.join(format!("f-{id:08x}-{:016x}.ccod",t.scale));let mut bad=fs::read(&path).unwrap();bad[128]^=0x80;fs::write(&path,&bad).unwrap();
  let mut c=FrameCache::new();c.set_on_demand(true);c.set_demand_target_at(t,Some(dir.clone()));wait(&mut c,|c|c.disk_cache_stats().index_ready);
  let f=c.frame(id,t.value()).unwrap();assert_eq!(hash(&f),expected[&(id,t.scale)]);
  wait(&mut c,|c|c.disk_cache_stats().pending==0);let start=Instant::now();
  loop{if fs::read(&path).ok().is_some_and(|b|b!=bad){break}c.frame(id,t.value()).unwrap();c.poll();assert!(start.elapsed()<Duration::from_secs(15));thread::sleep(Duration::from_millis(15));}
  // Generation change mid queued activity never consumes wrong-coat results.
  for id in frame_ids(0).into_iter().skip(40).take(30){c.frame(id,t.value()).unwrap();}
  c.cancel();c.clear();let next=Target::new(14,0.275).unwrap();c.set_demand_target_at(next,Some(dir.clone()));wait(&mut c,|c|c.disk_cache_stats().pending==0);
  c.poll();assert!(c.mem.entries.keys().all(|(id,bits)|*bits==next.scale&&((*id>>12)&15)==14));
  drop(c);assert!(fs::read_dir(&dir).unwrap().flatten().all(|e|e.path().extension().and_then(|s|s.to_str())!=Some("tmp")));
  println!("V140_DEMAND_LIFECYCLE exact_keys={} first_disk_bytes={} warm_restart_zero_live_session=true bad_payload_recovered=true cancellation_isolated=true",expected.len(),sizes);
 }
 #[test] fn v140_cache_native_legacy_full_pack_readonly_reuse(){
  let root=proof_root().join("legacy-root");let dir=root.join(cache_namespace());let t=Target::new(0,0.39).unwrap();
  let path=dir.join(t.file());let idx=index_path(&path);
  let expected_sha=if cfg!(target_arch="aarch64"){"9bd365ede67c56fdff5c18e73f9684a49379c9fc4225990778e8b37c92ca3827"}else{"833a27e6be5e7fa0a3264a90d0f23c7e907a9cddc7d9e7b6480e0458aa95c810"};
  assert_eq!(format!("{:x}",Sha256::digest(fs::read(&path).unwrap())),expected_sha,"prior v9 exact artifact");
  let expected_index=if cfg!(target_arch="aarch64"){"1284ddc69aba1e5e53954bf6531f2b07a8f140a7069764d2492d44fcaae3caef"}else{"0eaaef1349a2a0a7c385bde2c08746a62a99b532324c818a05a3b9e06761b28a"};
  assert_eq!(format!("{:x}",Sha256::digest(fs::read(&idx).unwrap())),expected_index,"prior v9 exact sidecar");
  let mut baked=FrameCache::new();baked.set_baked(true);let start=Instant::now();baked.set_target_at(t,Some(dir.clone()));
  let st=baked.poll();assert_eq!(st.state,2,"expected actual old artifact warm ready");let bake_ms=start.elapsed().as_millis();
  assert_eq!(baked.diagnostic_bake_pool(),(0,0,0),"must not rebuild previous complete pack");assert_eq!(st.total,5192);assert_eq!(st.done,st.total);assert_eq!(baked.disk_cache_stats().mode,1);assert!(!baked.diagnostic_resources().0);
  let full=fs::read(&path).unwrap();let m=fs::read(&idx).unwrap();assert_eq!(&full[..8],MAGIC);
  let psha=format!("{:x}",Sha256::digest(&full));let isha=format!("{:x}",Sha256::digest(&m));
  let ids=frame_ids(0);let expected:HashMap<_,_>=ids.iter().take(12).map(|id|(*id,hash(&baked.frame(*id,t.value()).unwrap()))).collect();drop(baked);
  let demand=root.join(cache_demand::namespace());let mut c=FrameCache::new();c.set_on_demand(true);c.set_demand_target_at(t,Some(demand.clone()));wait(&mut c,|c|c.mem.entries.len()>0);
  let keys=c.mem.entries.keys().copied().collect::<Vec<_>>();assert!(!c.diagnostic_resources().0);
  for (id,bits) in keys{assert_eq!(bits,t.scale);assert_eq!(hash(&c.frame(id,t.value()).unwrap()),expected[&id]);}
  assert!(!c.diagnostic_resources().0);
  // First use of a non-prefetched exact ID renders once, then sees the old
  // backing pack and avoids duplicate persistence for that frame.
  let late=ids[50];let f=c.frame(late,t.value()).unwrap();assert_eq!(hash(&f),hash(&render::render(late,t.value()).unwrap()));
  wait(&mut c,|c|c.disk_cache_stats().pending==0);
  assert!(names(&demand).is_empty(),"duplicate demand record despite intact old full pack");
  drop(c);assert_eq!(fs::read(&path).unwrap(),full);assert_eq!(fs::read(&idx).unwrap(),m);
  println!("V140_LEGACY_READONLY 5192 entries path={} bytes={} sha256={} index_path={} index_sha256={} warm_read_ms={} zero_duplicate_records=true",path.display(),full.len(),psha,idx.display(),isha,bake_ms);
 }
}
