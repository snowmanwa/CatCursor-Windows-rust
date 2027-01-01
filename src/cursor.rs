//! Rust owns cursor mode and recovery lifecycle. The original rasterizer only creates pixels/cursors;
//! no C++ code installs system cursors. Normal default is the untouched system pointer.
use crate::{cursor_art,cursor_theme_art,cursor_theme_format,cursor_recovery::{self,Actor,Outcome,Purpose},host::{self,H,Point}};
use sha2::{Sha256,Digest};
pub(crate) use crate::cursor_recovery::RestoreChoice;
use std::{mem::{size_of,zeroed},ptr::{null,null_mut},time::Duration};
use windows::Win32::Foundation::HANDLE;
const SPI_SETCURSORS:u32=0x57;const SYNCHRONIZE:u32=0x100000;const PROCESS_QUERY_LIMITED:u32=0x1000;const INFINITE:u32=0xffffffff;const WAIT_OBJECT_0:u32=0;const WAIT_ABANDONED:u32=0x80;const WAIT_TIMEOUT:u32=258;
const RECOVERY:&str="Local\\CatCursorRust.Recovery.v1";
#[repr(C)] struct Sec{size:u32,descriptor:H,inherit:i32}
#[repr(C)] struct Startup{size:u32,reserved:*mut u16,desktop:*mut u16,title:*mut u16,x:u32,y:u32,xsize:u32,ysize:u32,xchars:u32,ychars:u32,fill:u32,flags:u32,show:u16,reserved2:u16,p2:*mut u8,input:H,output:H,error:H}
#[repr(C)] struct StartupEx{s:Startup,attrs:H}
#[repr(C)] struct ProcessInfo{process:H,thread:H,pid:u32,tid:u32}
#[repr(C)] struct BitmapHeader{size:u32,w:i32,h:i32,planes:u16,bpp:u16,compression:u32,image_size:u32,xppm:i32,yppm:i32,used:u32,important:u32}
#[repr(C)] struct BitmapInfo{header:BitmapHeader,color:u32}
#[repr(C)] struct Size{w:i32,h:i32}
#[repr(C)] struct Blend{op:u8,flags:u8,alpha:u8,format:u8}
#[repr(C)] struct IconInfo{icon:i32,hot_x:u32,hot_y:u32,mask:H,color:H}
#[link(name="kernel32")] extern "system"{
 fn CreateEventW(s:*const Sec,manual:i32,initial:i32,name:*const u16)->H;fn SetEvent(e:H)->i32;fn ResetEvent(e:H)->i32;
 fn OpenProcess(access:u32,inherit:i32,id:u32)->H;fn GetCurrentProcessId()->u32;
 fn CreateMutexW(s:*const Sec,owner:i32,name:*const u16)->H;fn ReleaseMutex(m:H)->i32;fn GetLastError()->u32;
 fn WaitForSingleObject(h:H,ms:u32)->u32;fn CloseHandle(h:H)->i32;
 fn InitializeProcThreadAttributeList(list:H,count:u32,flags:u32,size:*mut usize)->i32;
 fn UpdateProcThreadAttribute(list:H,flags:u32,attribute:usize,value:H,size:usize,previous:H,ret:*mut usize)->i32;
 fn DeleteProcThreadAttributeList(list:H);
 fn CreateProcessW(app:*const u16,cmd:*mut u16,ps:*const Sec,ts:*const Sec,inherit:i32,flags:u32,env:H,dir:*const u16,startup:*mut Startup,pi:*mut ProcessInfo)->i32;
}
#[link(name="user32")] extern "system"{
 fn SystemParametersInfoW(action:u32,param:u32,p:H,flags:u32)->i32;fn GetSystemMetrics(i:i32)->i32;fn CopyIcon(h:H)->H;fn DestroyCursor(h:H)->i32;fn SetSystemCursor(h:H,id:u32)->i32;
 fn CreateIconIndirect(info:*const IconInfo)->H;
 fn LoadImageW(instance:H,name:*const u16,kind:u32,cx:i32,cy:i32,flags:u32)->H;
 fn LoadCursorW(instance:H,name:*const u16)->H;
 fn GetCursorPos(pos:*mut Point)->i32;fn MonitorFromPoint(p:Point,flags:u32)->H;fn GetSystemMetricsForDpi(index:i32,dpi:u32)->i32;
 fn DrawIconEx(dc:H,x:i32,y:i32,icon:H,cx:i32,cy:i32,step:u32,brush:H,flags:u32)->i32;
 fn GetIconInfo(icon:H,info:*mut IconInfo)->i32;
 fn UpdateLayeredWindow(w:H,dc:H,p:*const Point,size:*const Size,src_dc:H,src:*const Point,key:u32,blend:*const Blend,flags:u32)->i32;
}
#[link(name="shcore")] extern "system"{fn GetDpiForMonitor(monitor:H,kind:i32,x:*mut u32,y:*mut u32)->i32;}
#[link(name="gdi32")] extern "system"{
 fn CreateCompatibleDC(dc:H)->H;fn DeleteDC(dc:H)->i32;fn SelectObject(dc:H,o:H)->H;fn DeleteObject(o:H)->i32;
 fn CreateBitmap(w:i32,h:i32,planes:u32,bpp:u32,bits:*const u8)->H;
 fn GdiFlush()->i32;
 fn CreateDIBSection(dc:H,info:*const BitmapInfo,usage:u32,bits:*mut H,section:H,offset:u32)->H;
}
struct Handle(H);impl Handle{fn take(h:H)->Result<Self,String>{if h.is_null(){Err(host::err("Win32 handle"))}else{Ok(Self(h))}}}impl Drop for Handle{fn drop(&mut self){if !self.0.is_null(){unsafe{CloseHandle(self.0);}}}}
pub struct Single{_handle:Handle}
impl Single{pub fn get(_benchmark:bool,elevated:bool)->Result<Self,String>{let name=host::wide("Local\\CatCursor.Windows");for _ in 0..if elevated{150}else{1}{unsafe{let h=Handle::take(CreateMutexW(null(),0,name.as_ptr()))?;if GetLastError()!=183{return Ok(Self{_handle:h})}}std::thread::sleep(Duration::from_millis(40));}Err("ChasePaw is already running. Close the other instance first.".into())}
 // Only called after validate_health authenticated the exact stage, version,
 // PE fingerprint, Health event, and live transaction gates. CreateMutexW
 // returns a handle to the existing instance mutex held by the update helper.
 pub(crate) fn join_verified_update()->Result<Self,String>{let name=host::wide("Local\\CatCursor.Windows");unsafe{let h=Handle::take(CreateMutexW(null(),0,name.as_ptr()))?;if GetLastError()!=183{return Err("Update instance gate disappeared before health handoff".into())}Ok(Self{_handle:h})}}
}
pub fn restore_scheme()->bool{unsafe{SystemParametersInfoW(SPI_SETCURSORS,0,null_mut(),0)!=0}}
pub(super) fn create_recovery_mutex(name:&str)->Result<H,String>{let m=unsafe{CreateMutexW(null(),0,host::wide(name).as_ptr())};if m.is_null(){Err(host::err("cursor recovery journal lock"))}else{Ok(m)}}
fn acquire(m:H,timeout:u32)->bool{matches!(unsafe{WaitForSingleObject(m,timeout)},WAIT_OBJECT_0|WAIT_ABANDONED)}
pub fn guard_entry(args:&[String])->i32{
 if args.len()!=3{return 2}let parse=|s:&str|usize::from_str_radix(s,16).ok().filter(|x|*x!=0).map(|x|x as H);
 let (Some(parent),Some(active),Some(ready))=(parse(&args[0]),parse(&args[1]),parse(&args[2]))else{return 2};
 unsafe{let lock=match Handle::take(CreateMutexW(null(),0,host::wide(RECOVERY).as_ptr())){Ok(h)=>h,Err(_)=>return 3};if !acquire(lock.0,10000){return 3}
  // Verify the real inherited parent identity before acknowledging guard
  // readiness, so an immediate kill after readiness remains recoverable.
  let owner=cursor_recovery::guard_parent_owner(parent);
  if owner.is_err(){ReleaseMutex(lock.0);return 3}
  if SetEvent(ready)==0{ReleaseMutex(lock.0);return 3}
  let dead=WaitForSingleObject(parent,INFINITE)==WAIT_OBJECT_0;let active=dead&&WaitForSingleObject(active,0)==WAIT_OBJECT_0;
  let code=if !dead{4}else{match cursor_recovery::pending(){
   Ok(true)=>match owner{
    Ok(owner) if cursor_recovery::journal_matches_owner(owner)==Ok(false)=>{
     // A journal in another session is not this legacy Laser guard's property.
     // Restore only our session's existing laser runtime state; never edit that journal.
     if active{if restore_scheme(){0}else{4}}else{0}
    },
    Ok(owner)=>match cursor_recovery::recover(Actor::Guard(owner),Purpose::Interrupted,None){
     Ok(Outcome::Conflict)=>2,
     Ok(Outcome::ConflictUnrestored(_))=>4,
     Ok(_)=>0,
     Err(_)=>4,
    },
    Err(_)=>4,
   },
   Ok(false) if active=>{let mut ok=false;for _ in 0..5{if restore_scheme(){ok=true;break}std::thread::sleep(Duration::from_millis(200));}if ok{0}else{4}},
   Ok(false)=>0,
   Err(_)=>{ // Corrupt/unreadable journal: never write a registry value or clear it.
    if active{let _=cursor_recovery::restore_current_unverified();}
    3
   },
  }};
  ReleaseMutex(lock.0);code
 }
}
struct Recovery{active:Handle,process:Handle}
impl Recovery{
 fn new()->Result<Self,String>{unsafe{
  // A new instance waits for any prior crash recovery to finish before changing pointers.
  let lock=Handle::take(CreateMutexW(null(),0,host::wide(RECOVERY).as_ptr()))?;if !acquire(lock.0,12000){return Err("prior cursor recovery still active".into())}ReleaseMutex(lock.0);
  let sec=Sec{size:size_of::<Sec>() as u32,descriptor:null_mut(),inherit:1};let active=Handle::take(CreateEventW(&sec,1,0,null()))?;let ready=Handle::take(CreateEventW(&sec,1,0,null()))?;let parent=Handle::take(OpenProcess(SYNCHRONIZE|PROCESS_QUERY_LIMITED,1,GetCurrentProcessId()))?;
  let exe=std::env::current_exe().map_err(|e|e.to_string())?;
  // The ignored native transaction test uses the already built production guard,
  // never the Rust test harness (which cannot accept --guard). Production has
  // no override; this environment lookup is compiled out of the application.
  #[cfg(test)] let exe=std::env::var_os("CHASEPAW_NATIVE_CURSOR_THEME_QA_GUARD").map(std::path::PathBuf::from).unwrap_or(exe);
  use std::os::windows::ffi::OsStrExt;let mut app:Vec<u16>=exe.as_os_str().encode_wide().chain(Some(0)).collect();let mut cmd:Vec<u16>=vec!['"' as u16];cmd.extend(exe.as_os_str().encode_wide());cmd.extend(host::wide(&format!("\" --guard {:x} {:x} {:x}",parent.0 as usize,active.0 as usize,ready.0 as usize)));
  // Inherit exactly these three required handles, not all other process handles.
  let mut need=0usize;InitializeProcThreadAttributeList(null_mut(),1,0,&mut need);if need==0{return Err(host::err("guard handle list"));}let mut mem=vec![0usize;(need+size_of::<usize>()-1)/size_of::<usize>()];let attrs=mem.as_mut_ptr().cast();if InitializeProcThreadAttributeList(attrs,1,0,&mut need)==0{return Err(host::err("guard handle list init"));}
  let mut inherited=[parent.0,active.0,ready.0];let valid=UpdateProcThreadAttribute(attrs,0,0x00020002,inherited.as_mut_ptr().cast(),size_of::<[H;3]>(),null_mut(),null_mut());if valid==0{DeleteProcThreadAttributeList(attrs);return Err(host::err("guard handle list populate"));}
  let mut start:StartupEx=zeroed();start.s.size=size_of::<StartupEx>() as u32;start.attrs=attrs;let mut pi:ProcessInfo=zeroed();let mut retry_cmd=cmd.clone();let mut ok=CreateProcessW(app.as_mut_ptr(),cmd.as_mut_ptr(),null(),null(),1,0x00080000|0x01000000,null_mut(),null(),&mut start.s,&mut pi);if ok==0{ok=CreateProcessW(app.as_mut_ptr(),retry_cmd.as_mut_ptr(),null(),null(),1,0x00080000,null_mut(),null(),&mut start.s,&mut pi);}DeleteProcThreadAttributeList(attrs);if ok==0{return Err(host::err("spawn cursor recovery"));}CloseHandle(pi.thread);let process=Handle::take(pi.process)?;
  if WaitForSingleObject(ready.0,5000)!=WAIT_OBJECT_0{return Err("cursor recovery did not acknowledge readiness; pointer unchanged".into());}
  Ok(Self{active,process})
 }}
}
fn create_cursor(shape:i32,n:i32)->Result<H,String>{unsafe{
 let info=BitmapInfo{header:BitmapHeader{size:size_of::<BitmapHeader>() as u32,w:n,h:-n,planes:1,bpp:32,compression:0,image_size:0,xppm:0,yppm:0,used:0,important:0},color:0};let mut bits=null_mut();let color=CreateDIBSection(null_mut(),&info,0,&mut bits,null_mut(),0);
 if color.is_null()||bits.is_null(){if !color.is_null(){DeleteObject(color);}return Err(host::err("cursor color DIB"))}
 let pixels=std::slice::from_raw_parts_mut(bits.cast::<u32>(),(n*n) as usize);if let Err(e)=cursor_art::rasterize(shape,n,pixels){DeleteObject(color);return Err(e);}
 let mask_bytes=vec![0u8;(((n+15)/16)*2*n) as usize];let mask=CreateBitmap(n,n,1,1,mask_bytes.as_ptr());if mask.is_null(){DeleteObject(color);return Err(host::err("cursor mask"));}let (hot_x,hot_y)=cursor_art::hotspot(shape,n);let icon=IconInfo{icon:0,hot_x,hot_y,mask,color};let h=CreateIconIndirect(&icon);DeleteObject(mask);DeleteObject(color);if h.is_null(){Err(host::err("CreateIconIndirect"))}else{Ok(h)}
}}

 // Full theme: every role is required. Never quietly skip unsupported
 // system resources or flatten an animation. The old legacy laser ordinals
 // remain entirely independent of these art ordinals.
 const THEME_ROLE_IDS:[u32;17]=[
  32512,32649,32514,32650,32648,32515,32513,32651,32631,32516,
  32645,32644,32642,32643,32646,32671,32672,
 ];
 #[derive(Clone,Copy,Debug,PartialEq,Eq)]
 pub(crate) struct ThemeStatus{
  pub size:i32,pub installed_roles:u32,pub skipped_roles:u32,pub animated_roles:u32,
 }
 // Every handle below is nonshared and owned. SetSystemCursor consumes an
 // installed handle; all other preparation/rollback paths destroy our copies.
 struct OwnedThemeCursor(H);
 impl OwnedThemeCursor{
  fn take(mut self)->H{let h=self.0;self.0=null_mut();h}
 }
 impl Drop for OwnedThemeCursor{fn drop(&mut self){if !self.0.is_null(){unsafe{DestroyCursor(self.0);}}}}
 // Generate only built-in Rust art, in a fresh random per-installation temporary
 // directory. No external paths/assets or registry edits are accepted. Only
 // files created by this instance are removed; there is no persistent cache.
 struct ThemeScratch{dir:std::path::PathBuf,files:Vec<std::path::PathBuf>}
 enum ThemeLoadError{File(String),Native(String)}
 impl ThemeLoadError{fn message(self)->String{match self{Self::File(e)|Self::Native(e)=>e}}}
 impl ThemeScratch{
  fn new()->Result<Self,String>{
   use std::{sync::atomic::{AtomicU64,Ordering},hash::BuildHasher,collections::hash_map::RandomState};
   static NEXT:AtomicU64=AtomicU64::new(0);
   let root=std::env::temp_dir();let root=if root.is_absolute(){root}else{std::env::current_dir().map_err(|e|e.to_string())?.join(root)};
   let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
   for _ in 0..16{
    let seq=NEXT.fetch_add(1,Ordering::Relaxed);let nonce=RandomState::new().hash_one((stamp,seq,std::process::id()));let dir=root.join(format!("ChasePaw-theme-{}-{nonce:016x}",std::process::id()));
    match std::fs::create_dir(&dir){
     Ok(())=>return Ok(Self{dir,files:Vec::new()}),
     Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>{},
     Err(e)=>return Err(format!("create cursor theme scratch: {e}")),
    }
   }
   Err("cannot create unique cursor theme scratch".into())
  }
  fn load(&mut self,role:usize,animated:bool,n:i32,bytes:&[u8])->Result<OwnedThemeCursor,ThemeLoadError>{
   use std::{io::{Read,Write},os::windows::{ffi::OsStrExt,fs::OpenOptionsExt}};
   let path=self.dir.join(format!("role-{role}.{}",if animated{"ani"}else{"cur"}));
   let mut file=std::fs::OpenOptions::new().write(true).create_new(true).share_mode(1).open(&path).map_err(|e|ThemeLoadError::File(format!("create cursor theme file: {e}")))?;
   self.files.push(path.clone());
   file.write_all(bytes).map_err(|e|ThemeLoadError::File(format!("write cursor theme file: {e}")))?;drop(file);
   // Verify the exact built-in bytes under a read-only no-write/no-delete
   // share lock, then keep it held during the native path-based load. This
   // narrows the same-user path replacement window without touching ACLs.
   let mut lock=std::fs::OpenOptions::new().read(true).share_mode(1).open(&path).map_err(|e|ThemeLoadError::File(format!("lock cursor theme file: {e}")))?;
   let mut actual=Vec::with_capacity(bytes.len().saturating_add(1));
   (&mut lock).take(bytes.len() as u64+1).read_to_end(&mut actual).map_err(|e|ThemeLoadError::File(format!("verify cursor theme file: {e}")))?;
   if actual.as_slice()!=bytes{return Err(ThemeLoadError::File("cursor theme scratch bytes changed".into()))}drop(actual);
   let wide:Vec<u16>=path.as_os_str().encode_wide().chain(Some(0)).collect();
   // IMAGE_CURSOR, LR_LOADFROMFILE, explicitly no LR_SHARED. Unlike
   // LoadCursorFromFile, this supplies a handle owned by this process,
   // which may legally be consumed by SetSystemCursor.
   let raw=unsafe{LoadImageW(null_mut(),wide.as_ptr(),2,n,n,0x10)};
   let loaded=if raw.is_null(){Err(ThemeLoadError::Native(host::err("LoadImageW cursor theme")))}else{Ok(OwnedThemeCursor(raw))};
   // Never retain a loaded image's backing file. If Windows cannot release
   // that file, abandon preparation and destroy the handle instead.
   drop(lock);
   std::fs::remove_file(&path).map_err(|e|ThemeLoadError::File(format!("remove cursor theme scratch: {e}")))?;
   self.files.pop();
   loaded
  }
 }
 impl Drop for ThemeScratch{fn drop(&mut self){for path in self.files.drain(..){let _=std::fs::remove_file(path);}let _=std::fs::remove_dir(&self.dir);}}
 struct PreparedThemeItem{role:usize,owned:OwnedThemeCursor,signatures:Vec<[u8;32]>}
 struct PreparedTheme{items:Vec<PreparedThemeItem>,status:ThemeStatus,probe:CursorProbe}
 fn cursor_signatures(h:H,role:usize,n:i32,probe:&mut CursorProbe)->Result<Vec<[u8;32]>,String>{
  let count=if cursor_theme_format::is_animated(role){cursor_theme_format::ANIMATION_FRAMES}else{1};
  let wanted=cursor_theme_art::hotspot(role,n);let mut hashes=Vec::with_capacity(count);
  let mut info:IconInfo=unsafe{zeroed()};
  if unsafe{GetIconInfo(h,&mut info)}==0{return Err(host::err("cursor theme hotspot inspection"))}
  if !info.mask.is_null(){unsafe{DeleteObject(info.mask);}}if !info.color.is_null(){unsafe{DeleteObject(info.color);}}
  if info.icon!=0||(info.hot_x,info.hot_y)!=wanted{return Err(format!("cursor theme hotspot mismatch in role {}",THEME_ROLE_IDS[role]))}
  for frame in 0..count as u32{
   let pixels=probe.draw(h,frame)?;let mut digest=Sha256::new();
   digest.update(info.hot_x.to_le_bytes());digest.update(info.hot_y.to_le_bytes());
   for &p in pixels{digest.update(p.to_le_bytes());}
   let hash:[u8;32]=digest.finalize().into();
   if count>1&&hashes.contains(&hash){return Err(format!("cursor theme animation is not eight distinct native frames in role {}",THEME_ROLE_IDS[role]))}
   hashes.push(hash);
  }
  Ok(hashes)
 }
 fn prepare_theme(n:i32)->Result<PreparedTheme,String>{
  if cursor_theme_format::ROLE_COUNT!=THEME_ROLE_IDS.len(){return Err("cursor theme role registry mismatch".into())}
  let mut status=ThemeStatus{size:n,installed_roles:0,skipped_roles:0,animated_roles:0};
  let mut scratch=ThemeScratch::new()?;let mut probe=CursorProbe::new(n)?;let mut items=Vec::with_capacity(THEME_ROLE_IDS.len());
  for (role,&id) in THEME_ROLE_IDS.iter().enumerate(){
   let existing=unsafe{LoadCursorW(null_mut(),id as usize as *const u16)};
   if existing.is_null(){return Err(format!("required Windows cursor role {id} is unavailable; no partial theme installed"))}
   let animated=cursor_theme_format::is_animated(role);
   let bytes=if animated{cursor_theme_format::encode_ani(role,&[n],cursor_theme_format::DEFAULT_JIF_RATE)?}else{cursor_theme_format::encode_cur(role,&[n])?};
   let owned=scratch.load(role,animated,n,&bytes).map_err(ThemeLoadError::message)?;
   drop(bytes);
   let signatures=cursor_signatures(owned.0,role,n,&mut probe)?;
   status.installed_roles|=1<<role;
   // Native signatures are checked again after SetSystemCursor, before the
   // transaction can report success. No permitted static approximation.
   items.push(PreparedThemeItem{role,owned,signatures});
  }
  Ok(PreparedTheme{items,status,probe})
 }
 // DrawIconEx exposes native animated cursor step selection without changing
 // the actual pointer position or adding a rendering timer. Owned cursor
 // signatures and actual installed shared role signatures must match.
 struct CursorProbe{dc:H,bitmap:H,old:H,bits:H,n:i32}
 impl CursorProbe{
  fn new(n:i32)->Result<Self,String>{unsafe{
   let dc=CreateCompatibleDC(null_mut());if dc.is_null(){return Err(host::err("cursor probe DC"))}
   let mut probe=Self{dc,bitmap:null_mut(),old:null_mut(),bits:null_mut(),n};
   let info=BitmapInfo{header:BitmapHeader{size:size_of::<BitmapHeader>() as u32,w:n,h:-n,planes:1,bpp:32,compression:0,image_size:0,xppm:0,yppm:0,used:0,important:0},color:0};
   probe.bitmap=CreateDIBSection(null_mut(),&info,0,&mut probe.bits,null_mut(),0);
   if probe.bitmap.is_null()||probe.bits.is_null(){return Err(host::err("cursor probe DIB"))}
   let old=SelectObject(dc,probe.bitmap);if old.is_null()||old as isize==-1{return Err(host::err("cursor probe bitmap selection"))}probe.old=old;
   Ok(probe)
  }}
  fn draw(&mut self,h:H,step:u32)->Result<&[u32],String>{unsafe{
   let count=(self.n*self.n) as usize;
   std::slice::from_raw_parts_mut(self.bits.cast::<u32>(),count).fill(0xff29303d);
   if DrawIconEx(self.dc,0,0,h,self.n,self.n,step,null_mut(),3)==0||GdiFlush()==0{return Err(host::err("DrawIconEx cursor probe"))}
   Ok(std::slice::from_raw_parts(self.bits.cast::<u32>(),count))
  }}
 }
 impl Drop for CursorProbe{fn drop(&mut self){unsafe{if !self.old.is_null(){SelectObject(self.dc,self.old);}if !self.bitmap.is_null(){DeleteObject(self.bitmap);}DeleteDC(self.dc);}}}
 fn set_owned_theme_cursor(id:u32,cursor:OwnedThemeCursor)->Result<(),String>{
  let h=cursor.take();
  if unsafe{SetSystemCursor(h,id)}!=0{return Ok(())}
  let e=host::err(&format!("SetSystemCursor theme role {id}"));
  // Success consumes the handle. A rejected target can leave it owned;
  // destroy immediately if still valid. Never touch shared role handles.
  unsafe{DestroyCursor(h);}
  Err(e)
 }
 fn effective_theme_size()->Result<i32,String>{
  let (w,h)=unsafe{
   let mut p=Point::default();let mut dx=0u32;let mut dy=0u32;
   let monitor=if GetCursorPos(&mut p)!=0{MonitorFromPoint(p,2)}else{null_mut()};
   if !monitor.is_null()&&GetDpiForMonitor(monitor,0,&mut dx,&mut dy)>=0&&dx>0&&dy>0{
    let w=GetSystemMetricsForDpi(13,dx);let h=GetSystemMetricsForDpi(14,dy);
    if w>0&&h>0{(w,h)}else{(GetSystemMetrics(13),GetSystemMetrics(14))}
   }else{(GetSystemMetrics(13),GetSystemMetrics(14))}
  };
  checked_theme_size(w,h)
 }
 fn checked_theme_size(w:i32,h:i32)->Result<i32,String>{
  if w!=h||!(16..=256).contains(&w){return Err(format!("unsupported system cursor size {w} x {h}; use the Windows system pointer"))}
  Ok(w)
 }


#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum ThemeRecoveryState{Off,Active{animated_roles:u32},Conflict,Failed}
#[derive(Clone,Debug)]
pub(crate) struct StartupRecovery{pub state:ThemeRecoveryState,pub recovered_interrupted:bool,pub detail:Option<String>}
pub(crate) fn current_user_sid()->Result<String,String>{cursor_recovery::current_user_sid()}
pub(crate) fn interactive_default_desktop()->bool{cursor_recovery::interactive_default_desktop()}
pub(crate) fn ack_startup_recovery()->Result<(),String>{cursor_recovery::ack_recovered()}
fn local_gate<T>(action:impl FnOnce()->T)->Result<T,String>{unsafe{
 let m=Handle::take(CreateMutexW(null(),0,host::wide(RECOVERY).as_ptr()))?;
 if !acquire(m.0,12000){return Err("previous cursor guard still holds the recovery gate".into())}
 let result=action();ReleaseMutex(m.0);Ok(result)
}}
pub(crate) fn recover_theme_on_startup()->Result<StartupRecovery,String>{
 let pending=match cursor_recovery::pending(){
  Ok(v)=>v,
  Err(e)=>return Ok(StartupRecovery{state:ThemeRecoveryState::Failed,recovered_interrupted:false,detail:Some(e)}),
 };
 if !pending{return Ok(StartupRecovery{state:ThemeRecoveryState::Off,recovered_interrupted:false,detail:None})}
 let result=local_gate(||cursor_recovery::recover(Actor::Startup,Purpose::Interrupted,None))?;
 match result{
  Ok(Outcome::NoRecord)=>Ok(StartupRecovery{state:ThemeRecoveryState::Off,recovered_interrupted:false,detail:None}),
  Ok(Outcome::Cleared)=>Ok(StartupRecovery{state:ThemeRecoveryState::Off,recovered_interrupted:true,detail:None}),
  Ok(Outcome::RecoveredNeedsConfirm)=>Ok(StartupRecovery{state:ThemeRecoveryState::Off,recovered_interrupted:true,detail:None}),
  Ok(Outcome::Conflict)=>Ok(StartupRecovery{state:ThemeRecoveryState::Conflict,recovered_interrupted:false,detail:Some("Windows cursor recovery needs a choice; original backup retained, no new system scheme overwritten".into())}),
  Ok(Outcome::ConflictUnrestored(e))=>Ok(StartupRecovery{state:ThemeRecoveryState::Conflict,recovered_interrupted:false,detail:Some(format!("Current Windows cursor scheme could not be reloaded; original backup retained: {e}"))}),
  Err(e)=>Ok(StartupRecovery{state:ThemeRecoveryState::Failed,recovered_interrupted:false,detail:Some(e)}),
 }
}
pub(crate) fn restore_for_external(pending_only:bool)->i32{
 let pending=match cursor_recovery::pending(){Ok(p)=>p,Err(_)=>return 3};
 // The uninstaller's no-record path is a true no-op. Keep the old explicit
 // --restore semantics for existing installations and recovery instructions.
 if !pending{return if pending_only||restore_scheme(){0}else{1}}
 let purpose=if pending_only{Purpose::Uninstall}else{Purpose::Interrupted};
 match local_gate(||cursor_recovery::recover(Actor::External,purpose,None)){
  Ok(Ok(Outcome::NoRecord|Outcome::Cleared|Outcome::RecoveredNeedsConfirm))=>0,
  Ok(Ok(Outcome::Conflict))=>2,
  Ok(Ok(Outcome::ConflictUnrestored(_)))=>4,
  Ok(Err(_))=>4,Err(_)=>3,
 }
}
// Native QA-only proof for app-level drag policy. This is never called by
// the release build and does not change any cursor or registry record.
#[cfg(test)]
pub(crate) fn qa_signature_snapshot(theme:bool)->Result<Vec<[u8;32]>,String>{
 let n=effective_theme_size()?;let mut probe=CursorProbe::new(n)?;let mut out=Vec::new();
 for (role,&id) in THEME_ROLE_IDS.iter().enumerate(){
  let h=unsafe{LoadCursorW(null_mut(),id as usize as*const u16)};
  if h.is_null(){return Err(format!("native QA role {id} unavailable"))}
  if theme{out.extend(cursor_signatures(h,role,n,&mut probe)?);}
  else{
   let mut info:IconInfo=unsafe{zeroed()};
   if unsafe{GetIconInfo(h,&mut info)}==0{return Err(host::err("native original cursor hotspot"))}
   if !info.mask.is_null(){unsafe{DeleteObject(info.mask);}}
   if !info.color.is_null(){unsafe{DeleteObject(info.color);}}
   let mut digest=Sha256::new();digest.update(info.hot_x.to_le_bytes());digest.update(info.hot_y.to_le_bytes());
   for &p in probe.draw(h,0)?{digest.update(p.to_le_bytes());}
   out.push(digest.finalize().into());
  }
 }
 Ok(out)
}
pub struct Cursor{guard:Option<Recovery>,installed:bool,adaptive:bool,shapes:Vec<H>,theme_size:Option<i32>,theme_status:Option<ThemeStatus>,theme_owned:bool,state:ThemeRecoveryState,ack_needed:bool,#[cfg(test)] fail_theme_before:Option<usize>,#[cfg(test)] theme_preparations:u32}
impl Cursor{
 pub fn new()->Self{Self::with_recovery(ThemeRecoveryState::Off)}
 pub(crate) fn with_recovery(state:ThemeRecoveryState)->Self{Self{guard:None,installed:false,adaptive:true,shapes:Vec::new(),theme_size:None,theme_status:None,theme_owned:false,state,ack_needed:false,#[cfg(test)]fail_theme_before:None,#[cfg(test)]theme_preparations:0}}
 fn ensure_shapes(&mut self)->Result<(),String>{if !self.shapes.is_empty(){return Ok(())}let n=unsafe{GetSystemMetrics(13)}.clamp(16,256);for shape in 0..cursor_art::SHAPE_COUNT{match create_cursor(shape as i32,n){Ok(h)=>self.shapes.push(h),Err(e)=>{for h in self.shapes.drain(..){unsafe{DestroyCursor(h);}}return Err(e)}}}Ok(())}
 pub(crate) fn theme_recovery_state(&self)->ThemeRecoveryState{self.state}
 pub(crate) fn startup_ack_needed(&self)->bool{self.ack_needed}
 pub(crate) fn set_startup_ack_needed(&mut self,pending:bool){self.ack_needed=pending;}
 pub(crate) fn ack_recovery(&mut self)->Result<(),String>{ack_startup_recovery()?;self.ack_needed=false;Ok(())}
 pub fn theme_installed(&self)->bool{self.installed&&self.theme_size.is_some()}
 pub(crate) fn theme_status(&self)->Option<ThemeStatus>{self.theme_status}
 #[cfg(test)]pub(crate) fn qa_theme_preparations(&self)->u32{self.theme_preparations}
 pub(crate) fn check_theme_scheme(&mut self)->Result<(),String>{if !self.theme_installed(){return Ok(())}match cursor_recovery::verify_unchanged(){Ok(())=>Ok(()),Err(e)=>self.theme_failure(e)}}
 fn clear_runtime_theme(&mut self)->Result<(),String>{
  self.installed=false;self.theme_owned=false;self.theme_size=None;self.theme_status=None;
  if let Some(g)=self.guard.as_ref(){if unsafe{ResetEvent(g.active.0)}==0{return Err(host::err("disarm cursor recovery"));}}
  Ok(())
 }
 fn settle_theme(&mut self,result:Result<Outcome,String>)->Result<(),String>{
  let outcome=match result{Ok(Outcome::ConflictUnrestored(e))=>{self.state=ThemeRecoveryState::Conflict;return Err(format!("Current Windows scheme not restored; original backup retained: {e}"))},Ok(v)=>v,Err(e)=>{self.state=ThemeRecoveryState::Failed;return Err(e)}};
  if outcome==Outcome::NoRecord&&(self.theme_owned||matches!(self.state,ThemeRecoveryState::Conflict|ThemeRecoveryState::Failed)){
   // Missing journal cannot prove the original scheme. Safely reload the
   // present scheme only if its registered paths/desktop can be checked.
   let _=cursor_recovery::restore_current_unverified();
   self.state=ThemeRecoveryState::Failed;return Err("cursor theme recovery record disappeared; original scheme not confirmed".into())
  }
  if let Err(e)=self.clear_runtime_theme(){self.state=ThemeRecoveryState::Failed;return Err(e)}
  self.ack_needed=outcome==Outcome::RecoveredNeedsConfirm;
  self.state=if outcome==Outcome::Conflict{ThemeRecoveryState::Conflict}else{ThemeRecoveryState::Off};
  Ok(())
 }
 fn recover_theme(&mut self,purpose:Purpose,choice:Option<RestoreChoice>)->Result<(),String>{
  // Capture whether this Cursor owned a pending record before calling
  // recover. No cursor mutation may be acknowledged without that record.
  let result=cursor_recovery::recover(Actor::App,purpose,choice);self.settle_theme(result)
 }
 pub fn restore(&mut self)->Result<(),String>{
  if self.theme_owned||self.theme_installed(){return self.recover_theme(Purpose::Normal,None)}
  if !self.installed{return if self.state==ThemeRecoveryState::Failed{Err("cursor theme recovery is unresolved".into())}else{Ok(())}}
  // Old Laser restore is unchanged: no persistent theme journal, no registry writes.
  if restore_scheme(){self.installed=false;if let Some(g)=self.guard.as_ref(){unsafe{ResetEvent(g.active.0);}}Ok(())}else{Err(host::err("restore system pointer"))}
 }
 pub(crate) fn restore_theme_for_user(&mut self)->Result<(),String>{
  if self.installed&&!self.theme_installed()&&!self.theme_owned{self.restore()?;}
  if self.theme_owned||self.theme_installed()||self.state!=ThemeRecoveryState::Off||self.ack_needed{
   return self.recover_theme(Purpose::Explicit,None)
  }
  Ok(())
 }
 fn arm_recovery(&mut self)->Result<(),String>{
  if self.guard.is_none(){self.guard=Some(Recovery::new()?)}
  let g=self.guard.as_ref().unwrap();if unsafe{WaitForSingleObject(g.process.0,0)}!=WAIT_TIMEOUT{return Err("cursor recovery unavailable".into())}
  if unsafe{SetEvent(g.active.0)}==0{return Err(host::err("arm cursor recovery"))}Ok(())
 }
 pub(crate) fn resolve_theme_recovery(&mut self,choice:RestoreChoice)->Result<(),String>{
  if self.installed&&!self.theme_installed()&&!self.theme_owned{self.restore()?;}
  let claimed=match cursor_recovery::claim_explicit(){Ok(v)=>v,Err(e)=>{self.state=ThemeRecoveryState::Failed;return Err(e)}};
  if claimed{
   self.theme_owned=true;
   if let Err(e)=self.arm_recovery(){self.state=ThemeRecoveryState::Failed;return Err(e)}
  }
  self.recover_theme(Purpose::Explicit,Some(choice))
 }
 pub(crate) fn retry_theme_recovery(&mut self)->Result<(),String>{
  if self.installed&&!self.theme_installed()&&!self.theme_owned{self.restore()?;}
  let claimed=match cursor_recovery::claim_interrupted_intent(){Ok(v)=>v,Err(e)=>{self.state=ThemeRecoveryState::Failed;return Err(e)}};
  if claimed{self.theme_owned=true;if let Err(e)=self.arm_recovery(){self.state=ThemeRecoveryState::Failed;return Err(e)}}
  let purpose=if self.theme_owned&&!claimed{Purpose::Normal}else{Purpose::Interrupted};
  self.recover_theme(purpose,None)
 }
 fn theme_failure(&mut self,e:String)->Result<(),String>{
  match self.recover_theme(Purpose::Normal,None){
   Ok(())=>Err(if self.state==ThemeRecoveryState::Conflict{format!("{e}; newer Windows scheme preserved, recovery choice pending")}else{e}),
   Err(r)=>Err(format!("{e}; cursor recovery retained: {r}"))
  }
 }
 pub fn apply_theme(&mut self,enabled:bool,force:bool)->Result<(),String>{
  if !enabled{return self.restore()}
  if self.ack_needed||matches!(self.state,ThemeRecoveryState::Conflict|ThemeRecoveryState::Failed){return Err("resolve the saved Windows cursor scheme before enabling a theme".into())}
  if !interactive_default_desktop(){return Err("Windows input desktop unavailable for cursor theme".into())}
  let n=match effective_theme_size(){Ok(n)=>n,Err(e)=>return if self.theme_owned{self.theme_failure(e)}else if self.installed{match self.restore(){Ok(())=>Err(e),Err(r)=>Err(format!("{e}; {r}"))}}else{Err(e)}};
  if self.theme_installed()&&self.theme_size==Some(n)&&self.theme_status.is_some()&&!force{return Ok(())}
  let PreparedTheme{items,mut status,mut probe}=match prepare_theme(n){Ok(t)=>t,Err(e)=>return if self.theme_owned{self.theme_failure(e)}else if self.installed{match self.restore(){Ok(())=>Err(e),Err(r)=>Err(format!("{e}; {r}"))}}else{Err(e)}};
  #[cfg(test)] {self.theme_preparations+=1;}
  // Theme rebuild/mode transition first restores the old state, including
  // its existing journal. A conflict cannot authorize another replacement.
  if self.installed||self.theme_owned{self.restore()?;}
  if self.state!=ThemeRecoveryState::Off||self.ack_needed{return Err("previous pointer recovery is not resolved".into())}
  // Every one of the 17 owned native cursors and preinstall signatures is
  // ready. Persist the current HKCU scheme before arming the crash guard.
  if let Err(e)=cursor_recovery::begin(){
   match cursor_recovery::owned_by_current(){
    Ok(true)=>{self.theme_owned=true;return self.theme_failure(e)},
    Ok(false) if cursor_recovery::pending()==Ok(false)=>return Err(e),
    _=>{self.state=ThemeRecoveryState::Failed;return Err(e)},
   }
  }
  self.theme_owned=true;
  if self.guard.is_none(){match Recovery::new(){Ok(g)=>self.guard=Some(g),Err(e)=>return self.theme_failure(e)}}
  let g=self.guard.as_ref().unwrap();
  if unsafe{WaitForSingleObject(g.process.0,0)}!=WAIT_TIMEOUT{return self.theme_failure("cursor recovery unavailable".into())}
  if !interactive_default_desktop(){return self.theme_failure("input desktop changed before theme installation".into())}
  if unsafe{SetEvent(g.active.0)}==0{return self.theme_failure(host::err("arm cursor recovery"))}
  self.installed=true;self.theme_size=Some(n);self.theme_status=None;
  for (index,PreparedThemeItem{role,owned,signatures}) in items.into_iter().enumerate(){
   #[cfg(test)] if self.fail_theme_before==Some(index){self.fail_theme_before=None;return self.theme_failure(format!("injected failure before theme role {}",THEME_ROLE_IDS[role]));}
   #[cfg(not(test))] let _=index;
   let id=THEME_ROLE_IDS[role];
   if !interactive_default_desktop(){return self.theme_failure("input desktop changed during cursor theme installation".into())}
   if let Err(e)=set_owned_theme_cursor(id,owned){return self.theme_failure(e)}
   let actual=unsafe{LoadCursorW(null_mut(),id as usize as *const u16)};
   if actual.is_null(){return self.theme_failure(format!("installed cursor role {id} is unavailable"))}
   let checked=match cursor_signatures(actual,role,n,&mut probe){Ok(v)=>v,Err(e)=>return self.theme_failure(e)};
   if signatures!=checked{return self.theme_failure(format!("installed cursor role {id} did not preserve exact native frame signatures"))}
   if cursor_theme_format::is_animated(role){status.animated_roles|=1<<role;}
  }
  if let Err(e)=cursor_recovery::verify_unchanged(){return self.theme_failure(e)}
  if status.installed_roles!=(1<<17)-1||status.animated_roles!=0x0c{return self.theme_failure("incomplete 17-role cursor theme".into())}
  self.theme_status=Some(status);self.state=ThemeRecoveryState::Active{animated_roles:status.animated_roles};
  for h in self.shapes.drain(..){unsafe{DestroyCursor(h);}}
  Ok(())
 }
 pub fn apply(&mut self,laser:bool,adaptive:bool,force:bool)->Result<(),String>{
  if !laser{return self.restore()}if matches!(self.state,ThemeRecoveryState::Conflict|ThemeRecoveryState::Failed)||self.ack_needed{return Err("resolve the saved Windows cursor scheme before applying the laser".into())}
  if self.installed&&self.theme_size.is_none()&&self.adaptive==adaptive&&!force{return Ok(())}
  if let Err(e)=self.ensure_shapes(){if self.theme_installed(){return self.theme_failure(e)}return Err(e);}
  if self.theme_installed()||self.theme_owned{self.restore()?;}
  if matches!(self.state,ThemeRecoveryState::Conflict|ThemeRecoveryState::Failed)||self.ack_needed{return Err("resolve the saved Windows cursor scheme before applying the laser".into())}
  if self.guard.is_none(){self.guard=Some(Recovery::new()?)}let g=self.guard.as_ref().unwrap();if unsafe{WaitForSingleObject(g.process.0,0)}!=WAIT_TIMEOUT{return Err("cursor recovery unavailable; pointer unchanged".into())}
  // The recovery event is set before the first replacement; restoration failure leaves it active.
  if unsafe{SetEvent(g.active.0)}==0{return Err(host::err("arm cursor recovery"))}self.installed=true;self.adaptive=adaptive;
  for (id,shape) in [(32512,0),(32513,1),(32514,0),(32515,7),(32516,0),(32642,4),(32643,5),(32644,2),(32645,3),(32646,6),(32648,8),(32649,9),(32650,0),(32651,0)]{let h=unsafe{CopyIcon(self.shapes[if adaptive{shape}else{0}])};if h.is_null()||unsafe{SetSystemCursor(h,id)}==0{let _=self.restore();return Err(host::err("SetSystemCursor failed"));}}
  Ok(())
 }
 pub fn guard_handle(&self)->Option<HANDLE>{self.guard.as_ref().map(|g|HANDLE(g.process.0))}
 pub fn alive(&self)->bool{self.guard.as_ref().map_or(true,|g|unsafe{WaitForSingleObject(g.process.0,0)}==WAIT_TIMEOUT)}
}
impl Drop for Cursor{fn drop(&mut self){let _=self.restore();for h in self.shapes.drain(..){unsafe{DestroyCursor(h);}}}}
/// Actual original red-dot pixel raster, rendered with Win32 layered window, not a cursor substitution.
pub struct Dot{hwnd:H,dc:H,bitmap:H,old:H,n:i32,last:Option<(i32,i32)>}
impl Dot{
 pub fn new(hwnd:H)->Result<Self,String>{unsafe{let n=GetSystemMetrics(13).clamp(16,256);let dc=CreateCompatibleDC(null_mut());if dc.is_null(){return Err(host::err("dot DC"));}let mut s=Self{hwnd,dc,bitmap:null_mut(),old:null_mut(),n,last:None};let info=BitmapInfo{header:BitmapHeader{size:size_of::<BitmapHeader>() as u32,w:n,h:-n,planes:1,bpp:32,compression:0,image_size:0,xppm:0,yppm:0,used:0,important:0},color:0};let mut bits=null_mut();s.bitmap=CreateDIBSection(null_mut(),&info,0,&mut bits,null_mut(),0);if s.bitmap.is_null()||bits.is_null(){return Err(host::err("dot bitmap"));}cursor_art::rasterize(0,n,std::slice::from_raw_parts_mut(bits.cast::<u32>(),(n*n) as usize))?;s.old=SelectObject(s.dc,s.bitmap);if s.old.is_null()||s.old as isize==-1{s.old=null_mut();return Err(host::err("select dot bitmap"));}Ok(s)}}
 pub fn show(&mut self,p:(i32,i32))->Result<(),String>{if self.last==Some(p){return Ok(())}let dst=Point{x:p.0-self.n/2,y:p.1-self.n/2};let size=Size{w:self.n,h:self.n};let src=Point::default();let blend=Blend{op:0,flags:0,alpha:255,format:1};if unsafe{UpdateLayeredWindow(self.hwnd,null_mut(),&dst,&size,self.dc,&src,0,&blend,2)}==0{return Err(host::err("dot layer"));}if self.last.is_none(){unsafe{host::ShowWindow(self.hwnd,4);}}self.last=Some(p);Ok(())}
 pub fn hide(&mut self){if self.last.take().is_some(){unsafe{host::ShowWindow(self.hwnd,0);}}}
}
impl Drop for Dot{fn drop(&mut self){self.hide();unsafe{if !self.old.is_null(){SelectObject(self.dc,self.old);}if !self.bitmap.is_null(){DeleteObject(self.bitmap);}DeleteDC(self.dc);}}}


#[cfg(test)]
mod theme_native_tests{
 use super::*;
 #[link(name="kernel32")]extern "system"{fn GetCurrentProcess()->H;}
 #[link(name="user32")]extern "system"{fn GetGuiResources(process:H,flags:u32)->u32;}
 fn snapshot(probe:&mut CursorProbe)->Vec<([u32;2],[u8;32])>{
  THEME_ROLE_IDS.iter().map(|&id|{
   let h=unsafe{LoadCursorW(null_mut(),id as usize as *const u16)};assert!(!h.is_null(),"Windows role {id} unavailable");
   let mut info:IconInfo=unsafe{zeroed()};assert_ne!(unsafe{GetIconInfo(h,&mut info)},0);
   if !info.mask.is_null(){unsafe{DeleteObject(info.mask);}}if !info.color.is_null(){unsafe{DeleteObject(info.color);}}
   let mut digest=Sha256::new();for &p in probe.draw(h,0).unwrap(){digest.update(p.to_le_bytes());}
   ([info.hot_x,info.hot_y],digest.finalize().into())
  }).collect()
 }
 fn same(before:&[([u32;2],[u8;32])],after:&[([u32;2],[u8;32])],label:&str){
  assert_eq!(before.len(),after.len());
  for(i,(a,b))in before.iter().zip(after).enumerate(){assert_eq!(a,b,"{label}: native role {}",THEME_ROLE_IDS[i]);}
 }
 fn gui()->(u32,u32){unsafe{let p=GetCurrentProcess();(GetGuiResources(p,0),GetGuiResources(p,1))}}
 #[test]fn theme_unrestored_conflict_stays_guarded(){
  let mut c=Cursor::new();c.installed=true;c.theme_size=Some(32);c.theme_owned=true;c.state=ThemeRecoveryState::Active{animated_roles:12};
  assert!(c.settle_theme(Ok(Outcome::ConflictUnrestored("fixture".into()))).is_err());
  assert!(c.theme_installed()&&c.theme_owned);assert_eq!(c.theme_recovery_state(),ThemeRecoveryState::Conflict);assert!(!c.ack_needed);
  // Pure state test: do not perform a real recovery on Drop.
  c.installed=false;c.theme_owned=false;c.theme_size=None;c.state=ThemeRecoveryState::Off;
 }
 #[test]fn theme_size_contract_and_role_ids(){
  assert_eq!(THEME_ROLE_IDS.len(),cursor_theme_format::ROLE_COUNT);let mut ids=THEME_ROLE_IDS.to_vec();ids.sort_unstable();ids.dedup();assert_eq!(ids.len(),17);
  assert_eq!(THEME_ROLE_IDS[6],32513);assert_eq!(THEME_ROLE_IDS[2],32514);assert_eq!(THEME_ROLE_IDS[3],32650);
  assert_eq!(checked_theme_size(48,48).unwrap(),48);assert_eq!(checked_theme_size(16,16).unwrap(),16);assert_eq!(checked_theme_size(256,256).unwrap(),256);
  for(w,h)in [(0,32),(32,0),(-1,32),(32,257),(32,48),(8,8),(257,257)]{assert!(checked_theme_size(w,h).is_err());}
 }
 #[test]
 #[ignore="changes global cursors in isolated native QA with exact production guard"]
 fn theme_native_transaction_rollback_restore(){
  let exe=std::env::var_os("CHASEPAW_NATIVE_CURSOR_THEME_QA_GUARD").map(std::path::PathBuf::from).expect("explicit native production guard");
  assert!(exe.is_absolute()&&exe.is_file(),"missing exact production guard path");
  assert!(interactive_default_desktop(),"UNTESTED_ENVIRONMENT: default input desktop unavailable; did not change cursors");
  assert!(!cursor_recovery::pending().expect("check prior recovery"),"QA started with pending cursor recovery");
  let n=effective_theme_size().unwrap();let mut probe=CursorProbe::new(n).unwrap();let original=snapshot(&mut probe);
  let beam=unsafe{LoadCursorW(null_mut(),32513usize as *const u16)};
  let mut c=Cursor::new();let begin=std::time::Instant::now();c.apply_theme(true,false).unwrap();
  assert!(c.alive()&&c.theme_installed());assert_eq!(c.theme_recovery_state(),ThemeRecoveryState::Active{animated_roles:0x0c});
  let status=c.theme_status().unwrap();assert_eq!(status.installed_roles,0x1ffff);assert_eq!(status.animated_roles,0x0c);assert_eq!(status.skipped_roles,0);
  assert_eq!(beam,unsafe{LoadCursorW(null_mut(),32513usize as *const u16)},"I-beam system object identity changed");
  assert!(cursor_recovery::pending().unwrap());cursor_recovery::verify_unchanged().unwrap();
  println!("all 17 native role signatures including exact 8+8 animated frames verified by production path; durable journal unchanged HKCU; activation ms {:.2}",begin.elapsed().as_secs_f64()*1e3);
  let mut theme=snapshot(&mut probe);let count=c.theme_preparations;c.apply_theme(true,false).unwrap();assert_eq!(c.theme_preparations,count);same(&theme,&snapshot(&mut probe),"same checked key");
  c.apply(true,true,false).unwrap();assert!(!cursor_recovery::pending().unwrap()&&!c.theme_installed());
  c.apply(false,true,false).unwrap();same(&original,&snapshot(&mut probe),"legacy mode restoration");
  // Test failures before first replacement, after three and after twelve.
  for index in [0,3,12]{c.fail_theme_before=Some(index);assert!(c.apply_theme(true,false).unwrap_err().contains("injected failure"));
   assert!(!c.theme_installed()&&!cursor_recovery::pending().unwrap());same(&original,&snapshot(&mut probe),"partial install rollback");}
  c.apply_theme(true,false).unwrap();theme=snapshot(&mut probe);c.restore_theme_for_user().unwrap();
  assert!(c.startup_ack_needed()&&cursor_recovery::pending().unwrap());assert!(c.apply_theme(true,false).is_err());
  same(&original,&snapshot(&mut probe),"explicit restoration before durable preference acknowledge");c.ack_recovery().unwrap();assert!(!cursor_recovery::pending().unwrap());
  let old=gui();let mut times=Vec::new();
  for _ in 0..5{let t=std::time::Instant::now();c.apply_theme(true,false).unwrap();same(&theme,&snapshot(&mut probe),"repeated theme installation");c.restore().unwrap();times.push(t.elapsed().as_secs_f64()*1e3);assert!(!cursor_recovery::pending().unwrap());same(&original,&snapshot(&mut probe),"repeated verified restoration");}
  let new=gui();assert!(new.0<=old.0&&new.1<=old.1,"native cursor handle leak {old:?}->{new:?}");
  c.apply_theme(true,false).unwrap();drop(c);assert!(!cursor_recovery::pending().unwrap());same(&original,&snapshot(&mut probe),"normal Drop restoration");
  println!("native durable transaction proof: 17 roles and two 8-frame animations, all hot spots/pixels, three partial rollback positions, explicit recovered marker/ack, legacy mode interchange, five repeated restored states, GDI/USER {old:?}->{new:?}, ms {times:?}, no retained journal, normal Drop exact");
 }
}
