//! Optional, exact on-demand frame cache. Never opens/decodes/writes files on the
//! UI thread. Complete v9 baked packs and their sidecars are NOT touched.
use super::{Frame,Record,Target,encode,decode,lower_bake_priority,STAGING_SEQ,StagingGuard,ioerr};
use super::cache_codec::{Xpress,DEMAND_RAW_MAX as RAW_MAX,DEMAND_ENCODED_MAX as ENCODED_MAX};
use crate::m2::embedded::EMBEDDED_PACK_SHA256;
use std::collections::{HashMap,HashSet};
use std::fs::{self,File,OpenOptions};
use std::io::{Read,Write};
use std::path::{Path,PathBuf};
use std::sync::{Arc,Mutex,mpsc::{self,SyncSender,Receiver,TrySendError,TryRecvError},atomic::{AtomicU64,AtomicUsize,AtomicBool,Ordering}};
use std::thread;
use std::time::{SystemTime,Duration};

const MAGIC:&[u8;8]=b"CCOD0001";
const HEADER:usize=128;
const PNG:u32=1;
const XPRESS:u32=2;
// This switch is set only on the basis of the independent native experiment.
// If Windows compression is unavailable or fails, retain exact PNG fallback.
const USE_XPRESS:bool=true; // measured on Windows x64 and ARM64: 720 exact frames each; 21.79% fewer bytes, 29–34% faster decode
const MAX_DISK:u64=64*1024*1024;
const MAX_FILES:usize=4096;
const SCAN_LIMIT:usize=MAX_FILES*2+64;
const QUEUE:usize=4;
const READY:usize=4;
const QUEUE_BYTES:usize=1024*1024;
const READY_BYTES:usize=1024*1024;
const WARM:usize=12;
const MAX_DIM:u32=1024;

#[cfg(target_arch="aarch64")] const ARCH:u32=0xaa64;
#[cfg(not(target_arch="aarch64"))] const ARCH:u32=0x8664;
pub(super) fn namespace()->String{format!("frame-demand-v1-{}-{:04x}",EMBEDDED_PACK_SHA256,ARCH)}
#[derive(Copy,Clone,Debug,Eq,PartialEq,Hash)]
struct Key{id:u32,scale:u64}
impl Key{
 fn new(id:u32,scale:u64)->Option<Self>{let s=f64::from_bits(scale);if id==u32::MAX||!s.is_finite()||s<=0.||s>20.{None}else{Some(Self{id,scale})}}
 fn name(self)->String{format!("f-{:08x}-{:016x}.ccod",self.id,self.scale)}
 fn parse(name:&str)->Option<Self>{
  let s=name.strip_prefix("f-")?.strip_suffix(".ccod")?;let (a,b)=s.split_once('-')?;
  if a.len()!=8||b.len()!=16{return None}
  let k=Self::new(u32::from_str_radix(a,16).ok()?,u64::from_str_radix(b,16).ok()?)?;
  (k.name()==name).then_some(k)
 }
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
struct Shape{x:i32,y:i32,w:u32,h:u32}
impl Shape{
 fn from_frame(f:&Frame)->Self{Self{x:f.x,y:f.y,w:f.width,h:f.height}}
 fn raw(self)->Option<usize>{
  if self.w==0||self.h==0||self.w>MAX_DIM||self.h>MAX_DIM||self.x.unsigned_abs()>4096||self.y.unsigned_abs()>4096{return None}
  let n=(self.w as usize).checked_mul(self.h as usize)?.checked_mul(4)?;
  (n<=RAW_MAX).then_some(n)
 }
 fn make(self,pixels:Vec<u8>)->Result<Frame,String>{
  if self.raw()!=Some(pixels.len()){return Err("demand raw length".into())}
  Frame::from_pixels(self.w,self.h,self.x,self.y,pixels)
 }
}
fn u32at(h:&[u8],i:usize)->u32{u32::from_le_bytes(h[i..i+4].try_into().unwrap())}
fn u64at(h:&[u8],i:usize)->u64{u64::from_le_bytes(h[i..i+8].try_into().unwrap())}
fn put32(h:&mut [u8],i:usize,v:u32){h[i..i+4].copy_from_slice(&v.to_le_bytes())}
fn put64(h:&mut [u8],i:usize,v:u64){h[i..i+8].copy_from_slice(&v.to_le_bytes())}
fn crc(x:&[u8])->u32{crc32fast::hash(x)}
fn head(k:Key,s:Shape,raw:&[u8],encoded:&[u8],codec:u32)->Result<[u8;HEADER],String>{
 if s.raw()!=Some(raw.len())||encoded.is_empty()||encoded.len()>ENCODED_MAX||!matches!(codec,PNG|XPRESS){return Err("invalid demand frame".into())}
 let mut h=[0u8;HEADER];h[..8].copy_from_slice(MAGIC);put32(&mut h,8,ARCH);h[12..76].copy_from_slice(EMBEDDED_PACK_SHA256.as_bytes());
 put32(&mut h,76,k.id);put64(&mut h,80,k.scale);put32(&mut h,88,s.x as u32);put32(&mut h,92,s.y as u32);put32(&mut h,96,s.w);put32(&mut h,100,s.h);
 for (i,v) in [(104,raw.len()as u32),(108,encoded.len()as u32),(112,codec),(116,crc(raw)),(120,crc(encoded))]{put32(&mut h,i,v)}
 let check=crc(&h[..124]);put32(&mut h,124,check);Ok(h)
}
struct Meta{s:Shape,raw:usize,encoded:usize,codec:u32,raw_crc:u32,encoded_crc:u32}
fn parse_head(h:&[u8;HEADER],k:Key,file_len:u64)->Result<Meta,String>{
 if &h[..8]!=MAGIC||u32at(h,8)!=ARCH||&h[12..76]!=EMBEDDED_PACK_SHA256.as_bytes()||u32at(h,76)!=k.id||u64at(h,80)!=k.scale||u32at(h,124)!=crc(&h[..124]){return Err("demand identity/header checksum".into())}
 let s=Shape{x:u32at(h,88)as i32,y:u32at(h,92)as i32,w:u32at(h,96),h:u32at(h,100)};
 let raw=u32at(h,104)as usize;let encoded=u32at(h,108)as usize;let codec=u32at(h,112);
 if s.raw()!=Some(raw)||encoded==0||encoded>ENCODED_MAX||file_len!=(HEADER+encoded)as u64||!matches!(codec,PNG|XPRESS){return Err("demand dimensions/length/codec".into())}
 Ok(Meta{s,raw,encoded,codec,raw_crc:u32at(h,116),encoded_crc:u32at(h,120)})
}
fn safe_file(m:&fs::Metadata)->bool{
 if !m.is_file()||m.file_type().is_symlink(){return false}
 #[cfg(windows)]{use std::os::windows::fs::MetadataExt;if m.file_attributes()&0x400!=0{return false}}
 true
}
fn safe_dir(p:&Path)->Result<(),String>{
 let m=fs::symlink_metadata(p).map_err(ioerr)?;
 if !m.is_dir()||m.file_type().is_symlink(){return Err("demand cache directory is not regular".into())}
 #[cfg(windows)]{use std::os::windows::fs::MetadataExt;if m.file_attributes()&0x400!=0{return Err("demand cache directory is a reparse point".into())}}
 Ok(())
}
fn make_root(p:&Path)->Result<(),String>{
 let parent=p.parent().ok_or("demand root parent")?;
 if !parent.exists(){fs::create_dir_all(parent).map_err(ioerr)?}
 safe_dir(parent)?;
 if !p.exists(){match fs::create_dir(p){Ok(())=>{},Err(e)if e.kind()==std::io::ErrorKind::AlreadyExists=>{},Err(e)=>return Err(ioerr(e))}}
 safe_dir(p)
}
fn open_regular(path:&Path)->Result<File,String>{
 if !safe_file(&fs::symlink_metadata(path).map_err(ioerr)?){return Err("demand cache not regular file".into())}
 let mut o=OpenOptions::new();o.read(true);
 #[cfg(windows)]{use std::os::windows::fs::OpenOptionsExt;o.custom_flags(0x00200000);}// FILE_FLAG_OPEN_REPARSE_POINT
 let f=o.open(path).map_err(ioerr)?;
 if !safe_file(&f.metadata().map_err(ioerr)?){return Err("demand file reparse point".into())}
 Ok(f)
}
fn remove_regular(path:&Path)->bool{
 fs::symlink_metadata(path).is_ok_and(|m|safe_file(&m))&&fs::remove_file(path).is_ok()
}
fn absent(p:&Path)->bool{matches!(fs::symlink_metadata(p),Err(e) if e.kind()==std::io::ErrorKind::NotFound)}
#[cfg(windows)]
fn publish_new(tmp:&Path,dest:&Path)->Result<(),String>{
 use std::os::windows::ffi::OsStrExt;
 #[link(name="kernel32")]extern "system"{fn MoveFileExW(from:*const u16,to:*const u16,flags:u32)->i32;}
 let a:Vec<_>=tmp.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
 let b:Vec<_>=dest.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
 // WRITE_THROUGH without REPLACE_EXISTING: a racing path is never overwritten.
 if unsafe{MoveFileExW(a.as_ptr(),b.as_ptr(),8)}==0{return Err(ioerr(std::io::Error::last_os_error()))}Ok(())
}
#[cfg(not(windows))]
fn publish_new(tmp:&Path,dest:&Path)->Result<(),String>{fs::hard_link(tmp,dest).map_err(ioerr)?;fs::remove_file(tmp).map_err(ioerr)?;Ok(())}
const CODEC_UNAVAILABLE:&str="XPRESS unavailable for existing demand record";
fn load_file(path:&Path,k:Key,codec:&mut Option<Xpress>)->Result<Frame,String>{
 let mut f=open_regular(path)?;let size=f.metadata().map_err(ioerr)?.len();
 if !(HEADER as u64+1..=(HEADER+ENCODED_MAX)as u64).contains(&size){return Err("demand record size".into())}
 let mut h=[0u8;HEADER];f.read_exact(&mut h).map_err(ioerr)?;
 let m=parse_head(&h,k,size)?;
 let mut encoded=vec![0u8;m.encoded];f.read_exact(&mut encoded).map_err(ioerr)?;
 let mut end=[0u8;1];if f.read(&mut end).map_err(ioerr)?!=0||crc(&encoded)!=m.encoded_crc{return Err("demand encoded checksum/trailing data".into())}
 let frame=match m.codec{
  PNG=>decode(&encoded,Record{x:m.s.x,y:m.s.y,w:m.s.w,h:m.s.h,off:0,len:m.encoded as u32})?,
  XPRESS=>{let c=codec.as_mut().ok_or(CODEC_UNAVAILABLE)?;m.s.make(c.decode(&encoded,m.raw)?)?},
  _=>return Err("unknown demand codec".into())
 };
 if Shape::from_frame(&frame)!=m.s||frame.pixels.len()!=m.raw||crc(&frame.pixels)!=m.raw_crc{return Err("demand decoded checksum/geometry".into())}
 Ok(frame)
}
fn encoded_frame(s:Shape,raw:&[u8],codec:&mut Option<Xpress>)->Result<(u32,Vec<u8>),String>{
 if s.raw()!=Some(raw.len()){return Err("demand raw shape".into())}
 if USE_XPRESS{if let Some(c)=codec.as_mut(){if let Ok(v)=c.encode(raw){if !v.is_empty()&&v.len()<=ENCODED_MAX{return Ok((XPRESS,v))}}}}
 let p=encode(&s.make(raw.to_vec())?)?;
 if p.len()>ENCODED_MAX{return Err("demand PNG too large".into())}Ok((PNG,p))
}
fn active(c:&Control,g:u64)->bool{c.generation.load(Ordering::Acquire)==g&&!c.stop.load(Ordering::Acquire)}
struct Permit{counter:Arc<AtomicUsize>,n:usize}
impl Permit{
 fn reserve(counter:&Arc<AtomicUsize>,n:usize,limit:usize)->Option<Self>{
  if n==0||n>limit{return None}let mut old=counter.load(Ordering::Acquire);
  loop{let new=old.checked_add(n)?;if new>limit{return None}
   match counter.compare_exchange_weak(old,new,Ordering::AcqRel,Ordering::Acquire){Ok(_)=>return Some(Self{counter:counter.clone(),n}),Err(v)=>old=v}
  }
 }
}
impl Drop for Permit{fn drop(&mut self){self.counter.fetch_sub(self.n,Ordering::AcqRel);}}
#[derive(Default)]
struct Known{generation:u64,keys:HashSet<Key>,inflight:HashSet<(u64,Key)>}
struct Control{
 generation:AtomicU64,selection:Mutex<Option<Target>>,known:Mutex<Known>,stop:AtomicBool,
 queued_bytes:Arc<AtomicUsize>,ready_bytes:Arc<AtomicUsize>,pending:AtomicUsize,
 disk_bytes:AtomicU64,frames:AtomicUsize,index_ready:AtomicBool,
}
impl Control{
 fn new()->Self{Self{generation:AtomicU64::new(0),selection:Mutex::new(None),known:Mutex::new(Known::default()),stop:AtomicBool::new(false),queued_bytes:Arc::new(AtomicUsize::new(0)),ready_bytes:Arc::new(AtomicUsize::new(0)),pending:AtomicUsize::new(0),disk_bytes:AtomicU64::new(0),frames:AtomicUsize::new(0),index_ready:AtomicBool::new(false)}}
 fn select(&self,t:Option<Target>)->u64{
  let mut selected=self.selection.lock().unwrap_or_else(|e|e.into_inner());*selected=t;
  let g=self.generation.fetch_add(1,Ordering::AcqRel)+1;
  let mut known=self.known.lock().unwrap_or_else(|e|e.into_inner());known.generation=g;if t.is_none(){known.keys=HashSet::new();}else{known.keys.clear();}
  // Old in-flight records remain keyed by epoch until their own RAII drop.
  g
 }
 fn snapshot(&self)->(u64,Option<Target>){let s=self.selection.lock().unwrap_or_else(|e|e.into_inner());(self.generation.load(Ordering::Acquire),*s)}
 fn mark_known(&self,g:u64,k:Key){
  let mut known=self.known.lock().unwrap_or_else(|e|e.into_inner());
  if known.generation==g&&known.keys.len()<MAX_FILES{known.keys.insert(k);}
 }
 fn forget(&self,k:Key){self.known.lock().unwrap_or_else(|e|e.into_inner()).keys.remove(&k);}
}
struct Pending{control:Arc<Control>,g:u64,k:Key}
impl Drop for Pending{
 fn drop(&mut self){self.control.known.lock().unwrap_or_else(|e|e.into_inner()).inflight.remove(&(self.g,self.k));self.control.pending.fetch_sub(1,Ordering::AcqRel);}
}
struct Offer{g:u64,k:Key,s:Shape,pixels:Vec<u8>,_bytes:Permit,_pending:Pending}
enum Command{Wake,Offer(Offer)}
struct Ready{g:u64,k:Key,frame:Frame,_bytes:Permit}
struct IndexEntry{bytes:u64,used:u64,modified:SystemTime}
struct Index{map:HashMap<Key,IndexEntry>,bytes:u64,seq:u64}
impl Index{
 fn new()->Self{Self{map:HashMap::new(),bytes:0,seq:0}}
 fn report(&self,c:&Control){c.disk_bytes.store(self.bytes,Ordering::Release);c.frames.store(self.map.len(),Ordering::Release)}
 fn add(&mut self,k:Key,bytes:u64,modified:SystemTime){self.seq=self.seq.wrapping_add(1);if let Some(old)=self.map.insert(k,IndexEntry{bytes,used:self.seq,modified}){self.bytes=self.bytes.saturating_sub(old.bytes)}self.bytes=self.bytes.saturating_add(bytes)}
 fn touch(&mut self,k:Key){self.seq=self.seq.wrapping_add(1);if let Some(e)=self.map.get_mut(&k){e.used=self.seq;}}
 fn drop_key(&mut self,k:Key,root:&Path,c:&Control)->bool{
  if safe_dir(root).is_err(){return false}
  let p=root.join(k.name());
  if !absent(&p)&&!remove_regular(&p){return false}
  if let Some(e)=self.map.remove(&k){self.bytes=self.bytes.saturating_sub(e.bytes)}
  c.forget(k);self.report(c);true
 }
 fn fit(&mut self,root:&Path,c:&Control,g:u64,extra:u64,count:usize)->bool{
  if extra>MAX_DISK||count>MAX_FILES{return false}
  while self.bytes.saturating_add(extra)>MAX_DISK||self.map.len().saturating_add(count)>MAX_FILES{
   if !active(c,g){return false}
   let Some(k)=self.map.iter().min_by_key(|(_,e)|(e.used,e.modified)).map(|(k,_)|*k)else{return false};
   if !self.drop_key(k,root,c){return false}
  }true
 }
}
fn scan(root:&Path,c:&Control,g:u64)->Result<Index,String>{
 make_root(root)?;
 let mut ix=Index::new();let mut rows=Vec::new();
 for (i,e) in fs::read_dir(root).map_err(ioerr)?.enumerate(){
  if i>=SCAN_LIMIT{return Err("demand directory enumeration limit (real-time remains available)".into())}
  if !active(c,g){return Err("cancelled".into())}
  let Ok(e)=e else{continue};let p=e.path();let Some(name)=e.file_name().to_str().map(str::to_owned)else{continue};
  let Ok(m)=fs::symlink_metadata(&p)else{continue};if !safe_file(&m){continue}
  if let Some(k)=Key::parse(&name){rows.push((m.modified().unwrap_or(std::time::UNIX_EPOCH),k,m.len()));}
  else if name.starts_with("demand-stage-")&&name.ends_with(".tmp")&&m.modified().ok().and_then(|t|t.elapsed().ok()).is_some_and(|age|age>Duration::from_secs(86400)){
   // Only our uniquely named staging files in the independent namespace.
   let inner=&name["demand-stage-".len()..name.len()-4];if inner.split('-').count()==3&&inner.split('-').all(|x|!x.is_empty()&&x.bytes().all(|b|b.is_ascii_digit())){let _=remove_regular(&p);}
  }
 }
 rows.sort_by_key(|(t,_,_)|*t);
 for (mtime,k,n) in rows{ix.add(k,n,mtime);}
 if !ix.fit(root,c,g,0,0){return Err("demand disk prune failed".into())}
 ix.report(c);Ok(ix)
}
fn write_offer(root:&Path,c:&Control,ix:&mut Index,o:&Offer,codec:&mut Option<Xpress>)->Result<(),String>{
 if !active(c,o.g){return Err("cancelled".into())}
 safe_dir(root)?;
 let p=root.join(o.k.name());
 if ix.map.contains_key(&o.k){
  match load_file(&p,o.k,codec){
   Ok(f) if Shape::from_frame(&f)==o.s&&f.pixels==o.pixels=>{
    ix.touch(o.k);c.mark_known(o.g,o.k);return Ok(())
   },
   Err(e) if e==CODEC_UNAVAILABLE=>{c.mark_known(o.g,o.k);return Ok(())}, // preserve valid records for later native availability
   Ok(_)|Err(_)=>{if !active(c,o.g)||!ix.drop_key(o.k,root,c){return Err("cannot repair demand record".into())}}
  }
 }
 // Refuse an unknown path (symlink or racing writer) rather than overwrite.
 if !absent(&p){return Err("unexpected existing demand path".into())}
 let (kind,payload)=encoded_frame(o.s,&o.pixels,codec)?;
 let h=head(o.k,o.s,&o.pixels,&payload,kind)?;
 let n=(HEADER+payload.len())as u64;
 if !active(c,o.g)||!ix.fit(root,c,o.g,n,1){return Err("demand disk limit/cancel".into())}
 // All expensive work is outside UI locks; the exact key is immutable.
 let seq=STAGING_SEQ.fetch_add(1,Ordering::Relaxed);
 let tmp=root.join(format!("demand-stage-{}-{}-{seq}.tmp",std::process::id(),o.g));
 let mut guard=StagingGuard(None);
 let mut f=OpenOptions::new().write(true).create_new(true).open(&tmp).map_err(ioerr)?;guard.0=Some(tmp.clone());
 f.write_all(&h).map_err(ioerr)?;f.write_all(&payload).map_err(ioerr)?;f.flush().map_err(ioerr)?;
 // Sync the committed exact record; worker not UI. Do not publish a partial record.
 f.sync_all().map_err(ioerr)?;drop(f);
 if !active(c,o.g){return Err("cancelled".into())}
 if !absent(&p){return Err("demand path changed before commit".into())}
 // One already-in-flight atomic rename may finish exactly at a cancellation
 // boundary. This immutable old-key record is safe to reuse; no obsolete
 // result is delivered and no old selection can begin more work.
 publish_new(&tmp,&p)?;guard.0=None;
 ix.add(o.k,n,SystemTime::now());ix.report(c);if active(c,o.g){c.mark_known(o.g,o.k);}Ok(())
}
fn selection_key(t:Target,k:Key,ids:&HashSet<u32>)->bool{k.scale==t.scale&&ids.contains(&k.id)}
fn old_frame(old:&mut Option<super::Disk>,id:u32)->Option<Frame>{
 let d=old.as_mut()?;let r=d.records.get(&id)?;let s=Shape{x:r.x,y:r.y,w:r.w,h:r.h};if s.raw().is_none(){return None}let result=d.load(id);
 match result{Ok(f)=>f,Err(_)=>{*old=None;None}} // never repair/delete an old full pack in demand mode
}
fn warm_read(root:&Path,c:&Control,ix:&mut Index,g:u64,k:Key,codec:&mut Option<Xpress>,old:&mut Option<super::Disk>,tx:&SyncSender<Ready>,prefetched:&mut HashSet<Key>){
 if !active(c,g)||prefetched.contains(&k)||prefetched.len()>=MAX_FILES{return}
 // Read at most one bounded record on the worker. A valid old complete
 // v9 pack is optional read-only backing; it is never rewritten here.
 let from_demand=ix.map.contains_key(&k);
 let result=if from_demand{if safe_dir(root).is_err(){return}load_file(&root.join(k.name()),k,codec)}else{match old_frame(old,k.id){Some(f) if Shape::from_frame(&f).raw()==Some(f.pixels.len())=>Ok(f),_=>return}};
 match result{
  Ok(frame)=>{
   if !active(c,g){return}
   let Some(bytes)=Permit::reserve(&c.ready_bytes,frame.allocated_bytes(),READY_BYTES)else{return};
   match tx.try_send(Ready{g,k,frame,_bytes:bytes}){
    Ok(())=>{prefetched.insert(k);ix.touch(k);c.mark_known(g,k);},
    Err(TrySendError::Full(_))|Err(TrySendError::Disconnected(_))=>{}
   }
  }
  Err(e) if e==CODEC_UNAVAILABLE=>{prefetched.insert(k);c.mark_known(g,k);},
  Err(_)=>{if from_demand&&active(c,g){let _=ix.drop_key(k,root,c);}}
 }
}
fn worker(c:Arc<Control>,root:PathBuf,rx:Receiver<Command>,tx:SyncSender<Ready>){
 if lower_bake_priority().is_err(){return}
 let mut ix:Option<Index>=None;let mut codec:Option<Xpress>=None;
 let mut epoch=u64::MAX;let mut selected=None;let mut ids=HashSet::<u32>::new();let mut prefetched=HashSet::<Key>::new();let mut old:Option<super::Disk>=None;
 while let Ok(command)=rx.recv(){
  if c.stop.load(Ordering::Acquire){break}
  let (g,t)=c.snapshot();
  if epoch!=g{
   epoch=g;selected=t;ids.clear();prefetched.clear();old=None;
   if let Some(target)=t{
    if USE_XPRESS&&codec.is_none(){codec=Xpress::new().ok();}
    ids.extend(super::frame_ids(target.coat));
    if ix.is_none(){
     c.index_ready.store(false,Ordering::Release);
     ix=scan(&root,&c,g).ok();
     c.index_ready.store(ix.is_some(),Ordering::Release);
    }
    // Reuse the exact existing full pack without modifying it, including
    // legacy packs without a sidecar. This inspection is background-only.
    if active(&c,g){if let Some(parent)=root.parent(){
     let path=parent.join(super::cache_namespace()).join(target.file());
     if path.is_file(){let existing=super::inspect_index(&path,target).or_else(|_|super::inspect(&path,target));
      if active(&c,g){old=existing.ok();}
     }
    }}
    if let Some(index)=ix.as_mut(){
     // Most recently observed exact frames for the selected scale/coat.
     // Collect only a bounded prefetch list, never a second pixel store.
     let mut warm:Vec<_>=index.map.iter().filter(|(k,_)|selection_key(target,**k,&ids)).map(|(k,e)|(e.used,*k)).collect();
     warm.sort_unstable_by_key(|(used,_)|std::cmp::Reverse(*used));warm.truncate(WARM);
     if warm.len()<WARM&&old.is_some(){for id in super::frame_ids(target.coat).into_iter().take(WARM){
      let k=Key{id,scale:target.scale};if !warm.iter().any(|(_,x)|*x==k){warm.push((0,k));}if warm.len()>=WARM{break}
     }}
     for (_,k) in warm{
      if !active(&c,g){break}
      warm_read(&root,&c,index,g,k,&mut codec,&mut old,&tx,&mut prefetched);
     }
    }
   }else{
    // Explicit disable, pause, or quiet selection: release background
    // compressor/decompressor, index and accepted-id allocations. No
    // periodic wake or polling; a later active generation rescans lazily.
    ix=None;codec=None;ids=HashSet::new();prefetched=HashSet::new();
    c.index_ready.store(false,Ordering::Release);
   }
  }
  if let Command::Offer(o)=command{
   if active(&c,o.g)&&o.g==epoch&&selected.is_some_and(|t|selection_key(t,o.k,&ids)){
    if let (Some(index),Some(target))=(ix.as_mut(),selected){
     let _=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{
      let mut reused=false;
      if let Some(f)=old_frame(&mut old,o.k.id){
       if Shape::from_frame(&f)==o.s&&f.pixels==o.pixels{c.mark_known(o.g,o.k);reused=true}
       else{old=None;} // exact old-pack mismatch: leave it untouched and use live pixels
      }
      if reused||write_offer(&root,&c,index,&o,&mut codec).is_ok(){
       // Exact-key neighbour prefetch only; choosing what to prefetch does
       // not change the actual requested ID or animation/direction precision.
       for offset in 1..=2{if let Some(id)=o.k.id.checked_add(offset){if let Some(k)=Key::new(id,o.k.scale){
        if k.id>>16==o.k.id>>16&&selection_key(target,k,&ids){warm_read(&root,&c,index,epoch,k,&mut codec,&mut old,&tx,&mut prefetched);}
       }}}
      }
     }));
    }
   }
  }
 }
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub(super) struct Stats{pub index_ready:bool,pub frames:u32,pub bytes:u64,pub pending:u32}
struct Actor{control:Arc<Control>,tx:SyncSender<Command>,rx:Receiver<Ready>,handle:Option<thread::JoinHandle<()>>}
impl Actor{
 fn new(root:PathBuf)->Option<Self>{
  let control=Arc::new(Control::new());let actor=control.clone();
  let (tx,rx)=mpsc::sync_channel(QUEUE);let (out,ready)=mpsc::sync_channel(READY);
  let handle=thread::Builder::new().name("chasepaw-demand-cache".into()).spawn(move||worker(actor,root,rx,out)).ok()?;
  Some(Self{control,tx,rx:ready,handle:Some(handle)})
 }
 fn select(&self,t:Option<Target>){self.control.select(t);let _=self.tx.try_send(Command::Wake);}
}
impl Drop for Actor{
 fn drop(&mut self){
  self.control.stop.store(true,Ordering::Release);self.control.select(None);
  let _=self.tx.try_send(Command::Wake);
  // Only application destruction joins. During settings changes, sleep
  // and DPI/coat switches the worker is cancelled without waiting.
  if let Some(h)=self.handle.take(){let _=h.join();}
 }
}
pub(super) struct DemandCache{actor:Option<Actor>,selection:Option<Target>}
impl DemandCache{
 pub fn new()->Self{Self{actor:None,selection:None}}
 pub fn activate(&mut self,t:Target,root:Option<PathBuf>){
  if self.selection==Some(t){return}
  self.selection=Some(t);
  if self.actor.is_none(){if let Some(root)=root{self.actor=Actor::new(root)}}
  if let Some(a)=&self.actor{a.select(Some(t));}
 }
 pub fn cancel(&mut self){
  if self.selection.take().is_some(){if let Some(a)=&self.actor{a.select(None);while a.rx.try_recv().is_ok(){}}}
 }
 pub fn stats(&self)->Stats{
  self.actor.as_ref().map_or(Stats::default(),|a|Stats{
   index_ready:a.control.index_ready.load(Ordering::Acquire),
   frames:a.control.frames.load(Ordering::Acquire).min(u32::MAX as usize)as u32,
   bytes:a.control.disk_bytes.load(Ordering::Acquire),
   pending:a.control.pending.load(Ordering::Acquire).min(u32::MAX as usize)as u32
  })
 }
 pub fn drain(&self,mut receive:impl FnMut((u32,u64),Frame)){
  let Some(a)=&self.actor else{return};let Some(t)=self.selection else{return};
  let g=a.control.generation.load(Ordering::Acquire);
  for _ in 0..READY{
   match a.rx.try_recv(){
    Ok(r)=>{if r.g==g&&r.k.scale==t.scale{receive((r.k.id,r.k.scale),r.frame)}},
    Err(TryRecvError::Empty)|Err(TryRecvError::Disconnected)=>break
   }
  }
 }
 pub fn offer(&self,id:u32,scale:u64,frame:&Frame){
  let (Some(a),Some(t),Some(k))=(&self.actor,self.selection,Key::new(id,scale))else{return};
  if k.scale!=t.scale{return}
  let s=Shape::from_frame(frame);if s.raw()!=Some(frame.pixels.len()){return}
  let g=a.control.generation.load(Ordering::Acquire);
  // No blocking on a contended worker lock and no cloning when the byte
  // budget or dedup reservation is exhausted.
  let Ok(mut known)=a.control.known.try_lock()else{return};
  if known.generation!=g||known.keys.contains(&k)||known.inflight.contains(&(g,k))||known.inflight.len()>=QUEUE{return}
  let Some(bytes)=Permit::reserve(&a.control.queued_bytes,frame.pixels.len(),QUEUE_BYTES)else{return};
  known.inflight.insert((g,k));a.control.pending.fetch_add(1,Ordering::AcqRel);drop(known);
  let pending=Pending{control:a.control.clone(),g,k};
  let o=Offer{g,k,s,pixels:frame.pixels.clone(),_bytes:bytes,_pending:pending};
  let _=a.tx.try_send(Command::Offer(o));
 }
}


#[cfg(test)]
mod v140_cache_record_tests{
 use super::*;
 fn fixture(label:&str)->PathBuf{let p=std::env::temp_dir().join(format!("chasepaw-demand-{label}-{}-{}",std::process::id(),STAGING_SEQ.fetch_add(1,Ordering::Relaxed)));fs::create_dir(&p).unwrap();p}
 #[test] fn v140_cache_record_strict_identity_crc_and_limits(){
  let root=fixture("record");let _remove=super::super::StagingGuard(None);
  let k=Key::new(0,0.39f64.to_bits()).unwrap();let shape=Shape{x:-4,y:9,w:8,h:8};
  let mut raw=Vec::new();for i in 0..64u8{raw.extend_from_slice(&[i/2,i/3,i,i]);}
  let mut codec=Xpress::new().ok();
  let (kind,payload)=encoded_frame(shape,&raw,&mut codec).unwrap();
  if cfg!(windows){assert_eq!(kind,XPRESS);}
  let h=head(k,shape,&raw,&payload,kind).unwrap();let mut complete=h.to_vec();complete.extend_from_slice(&payload);
  let p=root.join(k.name());fs::write(&p,&complete).unwrap();
  let actual=load_file(&p,k,&mut codec).unwrap();assert_eq!(Shape::from_frame(&actual),shape);assert_eq!(actual.pixels,raw);
  let control=Control::new();let g=control.select(Some(Target::new(0,0.39).unwrap()));let mut index=Index::new();index.add(k,complete.len()as u64,SystemTime::now());
  let (tx,rx)=mpsc::sync_channel(1);let mut old=None;let mut prefetched=HashSet::new();
  warm_read(&root,&control,&mut index,g,k,&mut codec,&mut old,&tx,&mut prefetched);
  let r=rx.try_recv().unwrap();assert!(r.frame.allocated_bytes()>r.frame.pixels.len());
  assert_eq!(control.ready_bytes.load(Ordering::Acquire),r.frame.allocated_bytes());drop(r);assert_eq!(control.ready_bytes.load(Ordering::Acquire),0);
  assert!(Key::parse(&k.name()).is_some());assert!(Key::parse("f-00000000-0000000000000000.ccod").is_none());assert!(Key::parse("f-FFFFFFFF-3fd8f5c28f5c28f6.ccod").is_none());
  assert_ne!(Key::new(0,0.39f64.to_bits()),Key::new(0,0.39f64.to_bits()+1));
  let mut bad_cases=Vec::new();
  // Even a recomputed header CRC cannot change architecture, asset, key,
  // bounds, layout or length without being rejected by explicit contracts.
  for (at,v) in [(8,ARCH^1),(12,0),(76,1),(88,5000),(96,0),(100,1025),(104,RAW_MAX as u32+1),(108,ENCODED_MAX as u32+1),(112,99),(116,crc(&raw)^1),(120,crc(&payload)^1)]{
   let mut b=complete.clone();put32(&mut b,at,v);let c=crc(&b[..124]);put32(&mut b,124,c);bad_cases.push(b);
  }
  let mut b=complete.clone();put64(&mut b,80,k.scale+1);let c=crc(&b[..124]);put32(&mut b,124,c);bad_cases.push(b);
  let mut b=complete.clone();b[124]^=1;bad_cases.push(b);
  let mut b=complete.clone();b[HEADER]^=1;bad_cases.push(b);
  let mut b=complete.clone();b.pop();bad_cases.push(b);
  let mut b=complete.clone();b.push(0);bad_cases.push(b);
  for (i,b) in bad_cases.iter().enumerate(){fs::write(&p,b).unwrap();assert!(load_file(&p,k,&mut codec).is_err(),"accepted damaged case {i}");}
  assert!(Shape{x:0,y:0,w:1024,h:1024}.raw().is_none());
  if let Some(c)=codec.as_mut(){assert!(c.decode(&payload,RAW_MAX+1).is_err());assert!(c.decode(&[],64).is_err());assert!(c.decode(&payload,raw.len()+4).is_err());}
  let a=Arc::new(AtomicUsize::new(0));let p1=Permit::reserve(&a,QUEUE_BYTES,QUEUE_BYTES).unwrap();assert!(Permit::reserve(&a,4,QUEUE_BYTES).is_none());drop(p1);assert_eq!(a.load(Ordering::Acquire),0);
  fs::remove_dir_all(root).unwrap();println!("V140_RECORD_REJECTED {} damaged records; exact valid native codec {}; strict size+asset+architecture+key",bad_cases.len(),kind);
 }
 #[test] fn v140_cache_index_quota_and_unknown_files_preserved(){
  let parent=fixture("index");let root=parent.join(namespace());fs::create_dir(&root).unwrap();
  let c=Control::new();let g=c.select(Some(Target::new(0,0.39).unwrap()));
  let mut ix=Index::new();let mut keys=Vec::new();
  for id in 0..8{let k=Key::new(id,0.39f64.to_bits()).unwrap();fs::write(root.join(k.name()),[0u8;32]).unwrap();ix.add(k,MAX_DISK/4,SystemTime::now());keys.push(k);}
  fs::write(root.join("user-owned.txt"),"keep").unwrap();
  assert!(ix.fit(&root,&c,g,0,0));assert!(ix.bytes<=MAX_DISK);assert_eq!(ix.map.len(),4);assert!(root.join("user-owned.txt").is_file());
  // New generation cannot prune the previous selection after cancellation.
  let _next=c.select(Some(Target::new(1,0.39).unwrap()));assert!(!ix.fit(&root,&c,g,MAX_DISK,1));assert_eq!(ix.map.len(),4);
  fs::remove_dir_all(parent).unwrap();
 }
}
