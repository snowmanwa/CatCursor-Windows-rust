//! Rust owns cursor mode and recovery lifecycle. The original rasterizer only creates pixels/cursors;
//! no C++ code installs system cursors. Normal default is the untouched system pointer.
use crate::{cursor_art,cursor_theme_format,host::{self,H,Point}};
use std::{mem::{size_of,zeroed},ptr::{null,null_mut},time::Duration};
use windows::Win32::Foundation::HANDLE;
const SPI_SETCURSORS:u32=0x57;const SYNCHRONIZE:u32=0x100000;const INFINITE:u32=0xffffffff;const WAIT_OBJECT_0:u32=0;const WAIT_ABANDONED:u32=0x80;const WAIT_TIMEOUT:u32=258;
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
 #[cfg(test)] fn GetIconInfo(icon:H,info:*mut IconInfo)->i32;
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
fn acquire(m:H,timeout:u32)->bool{matches!(unsafe{WaitForSingleObject(m,timeout)},WAIT_OBJECT_0|WAIT_ABANDONED)}
pub fn guard_entry(args:&[String])->i32{
 if args.len()!=3{return 2}let parse=|s:&str|usize::from_str_radix(s,16).ok().filter(|x|*x!=0).map(|x|x as H);
 let (Some(parent),Some(active),Some(ready))=(parse(&args[0]),parse(&args[1]),parse(&args[2]))else{return 2};
 unsafe{let lock=match Handle::take(CreateMutexW(null(),0,host::wide(RECOVERY).as_ptr())){Ok(h)=>h,Err(_)=>return 3};if !acquire(lock.0,10000){return 3}if SetEvent(ready)==0{ReleaseMutex(lock.0);return 3}
  let dead=WaitForSingleObject(parent,INFINITE)==WAIT_OBJECT_0;let must_restore=dead&&WaitForSingleObject(active,0)==WAIT_OBJECT_0;let mut ok=!must_restore;if must_restore{for _ in 0..5{if restore_scheme(){ok=true;break}std::thread::sleep(Duration::from_millis(200));}}
  ReleaseMutex(lock.0);if ok{0}else{4}
 }
}
struct Recovery{active:Handle,process:Handle}
impl Recovery{
 fn new()->Result<Self,String>{unsafe{
  // A new instance waits for any prior crash recovery to finish before changing pointers.
  let lock=Handle::take(CreateMutexW(null(),0,host::wide(RECOVERY).as_ptr()))?;if !acquire(lock.0,12000){return Err("prior cursor recovery still active".into())}ReleaseMutex(lock.0);
  let sec=Sec{size:size_of::<Sec>() as u32,descriptor:null_mut(),inherit:1};let active=Handle::take(CreateEventW(&sec,1,0,null()))?;let ready=Handle::take(CreateEventW(&sec,1,0,null()))?;let parent=Handle::take(OpenProcess(SYNCHRONIZE,1,GetCurrentProcessId()))?;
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

 // Theme art ordinals are deliberately independent of the legacy laser shape
 // ordinals. The 13 standard OCR roles are documented SetSystemCursor
 // targets; HELP/PEN/PIN/PERSON are additional resources (not universally
 // available). Probe optional resources without changing the current scheme.
 const THEME_ROLE_IDS:[u32;17]=[
  32512,32649,32514,32650,32648,32515,32513,32651,32631,32516,
  32645,32644,32642,32643,32646,32671,32672,
 ];
 fn optional_theme_role(role:usize)->bool{matches!(role,7|8|15|16)}
 const THEME_ANIMATION_ENABLED:bool=true; // Owned single-size ANI is verified by native QA; unsupported hosts fall back.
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
 struct PreparedThemeItem{role:usize,primary:OwnedThemeCursor,static_backup:Option<OwnedThemeCursor>}
 struct PreparedTheme{items:Vec<PreparedThemeItem>,status:ThemeStatus}
 fn prepare_theme(n:i32)->Result<PreparedTheme,String>{
  let mut status=ThemeStatus{size:n,installed_roles:0,skipped_roles:0,animated_roles:0};
  // Query only system resources that already exist. Optional unavailable
  // roles stay exactly as the user's scheme provides them.
  let mut scratch=ThemeScratch::new()?;let mut items=Vec::with_capacity(THEME_ROLE_IDS.len());
  for (role,&id) in THEME_ROLE_IDS.iter().enumerate(){
   let existing=unsafe{LoadCursorW(null_mut(),id as usize as *const u16)};
   if existing.is_null(){
    if optional_theme_role(role){status.skipped_roles|=1<<role;continue;}
    return Err(format!("required Windows cursor role {id} is unavailable"));
   }
   // Static fallback is also independently prepared for the two animated
   // roles. No file access or allocation of a replacement handle occurs after
   // the first system-cursor change.
   let bytes=cursor_theme_format::encode_cur(role,&[n])?;
   let static_cursor=scratch.load(role,false,n,&bytes).map_err(ThemeLoadError::message)?;
   drop(bytes);
   let (primary,static_backup)=if THEME_ANIMATION_ENABLED&&cursor_theme_format::is_animated(role){
    let bytes=cursor_theme_format::encode_ani(role,&[n],cursor_theme_format::DEFAULT_JIF_RATE)?;
    match scratch.load(role,true,n,&bytes){
     Ok(h)=>(h,Some(static_cursor)),
     // The exact first frame remains available even on a platform whose
     // native loader cannot handle the generated ANI.
     Err(ThemeLoadError::Native(_))=>(static_cursor,None),
     Err(e)=>return Err(e.message()),
    }
   }else{(static_cursor,None)};
   status.installed_roles|=1<<role;items.push(PreparedThemeItem{role,primary,static_backup});
  }
  // scratch drops here; only owned native handles remain, no pixel caches.
  Ok(PreparedTheme{items,status})
 }

 // Read the installed Windows system object, not the .ani bytes. DrawIconEx
 // exposes native animated cursor step selection without changing the actual
 // pointer position or adding a rendering timer. A non-animated copy ignores
 // its step index: in that case frame 0 and all 7 subsequent draws match.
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
 fn native_animation_present(id:u32,n:i32,probe:&mut CursorProbe,first:&mut[u32])->bool{
  let h=unsafe{LoadCursorW(null_mut(),id as usize as *const u16)};
  if h.is_null(){return false}
  let Ok(pixels)=probe.draw(h,0)else{return false};first.copy_from_slice(pixels);
  let mut changed=false;
  debug_assert_eq!(probe.n,n);
  for frame in 1..cursor_theme_format::ANIMATION_FRAMES as u32{
   let Ok(pixels)=probe.draw(h,frame)else{return false};
   changed|=pixels!=&*first;
  }
  changed
 }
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

pub struct Cursor{guard:Option<Recovery>,installed:bool,adaptive:bool,shapes:Vec<H>,theme_size:Option<i32>,theme_status:Option<ThemeStatus>,#[cfg(test)] fail_theme_before:Option<usize>,#[cfg(test)] theme_preparations:u32}
impl Cursor{
 pub fn new()->Self{Self{guard:None,installed:false,adaptive:true,shapes:Vec::new(),theme_size:None,theme_status:None,#[cfg(test)]fail_theme_before:None,#[cfg(test)]theme_preparations:0}}
 fn ensure_shapes(&mut self)->Result<(),String>{if !self.shapes.is_empty(){return Ok(())}let n=unsafe{GetSystemMetrics(13)}.clamp(16,256);for shape in 0..cursor_art::SHAPE_COUNT{match create_cursor(shape as i32,n){Ok(h)=>self.shapes.push(h),Err(e)=>{for h in self.shapes.drain(..){unsafe{DestroyCursor(h);}}return Err(e)}}}Ok(())}
 pub fn restore(&mut self)->Result<(),String>{
  if !self.installed{return Ok(())}
  if !restore_scheme(){return Err(host::err("restore system pointer"))}
  // Reload the *current* registered Windows user scheme, not a captured
  // stale per-role copy. A failed reset leaves the guard armed for exit.
  if let Some(g)=self.guard.as_ref(){if unsafe{ResetEvent(g.active.0)}==0{return Err(host::err("disarm cursor recovery"));}}
  self.installed=false;self.theme_size=None;self.theme_status=None;Ok(())
 }
 pub fn theme_installed(&self)->bool{self.installed&&self.theme_size.is_some()}
 pub(crate) fn theme_status(&self)->Option<ThemeStatus>{self.theme_status}
 fn theme_failure(&mut self,e:String)->Result<(),String>{
  match self.restore(){Ok(())=>Err(e),Err(r)=>Err(format!("{e}; recovery remains armed: {r}"))}
 }
 pub fn apply_theme(&mut self,enabled:bool,force:bool)->Result<(),String>{
  if !enabled{return self.restore()}
  let n=match effective_theme_size(){Ok(n)=>n,Err(e)=>return self.theme_failure(e)};
  if self.theme_installed()&&self.theme_size==Some(n)&&self.theme_status.is_some()&&!force{return Ok(())}
  let PreparedTheme{items,mut status}=match prepare_theme(n){Ok(t)=>t,Err(e)=>return self.theme_failure(e)};
  #[cfg(test)] {self.theme_preparations+=1;}
  // Probe DIB/buffer are temporary and allocated before any role changes.
  // If a native frame cannot be inspected, use the prepared static fallback.
  let mut probe=if items.iter().any(|i|i.static_backup.is_some()){CursorProbe::new(n).ok()}else{None};
  let mut first=if probe.is_some(){vec![0u32;(n*n) as usize]}else{Vec::new()};
  // Preparation never touched the shared cursor objects. Reload the user's
  // scheme before a real transition/rebuild (old laser may have other roles).
  if self.installed{self.restore()?;}
  if self.guard.is_none(){self.guard=Some(Recovery::new()?)}
  let g=self.guard.as_ref().unwrap();
  if unsafe{WaitForSingleObject(g.process.0,0)}!=WAIT_TIMEOUT{return Err("cursor recovery unavailable; pointer unchanged".into())}
  // No role changes until all native handles are prepared and the actual
  // process-death guard is armed. Any failure leaves rollback to the SAME
  // SPI_SETCURSORS path used for explicit restore/exit.
  if unsafe{SetEvent(g.active.0)}==0{return Err(host::err("arm cursor recovery"))}
  self.installed=true;self.theme_size=Some(n);self.theme_status=None;
  for (index,PreparedThemeItem{role,primary,static_backup}) in items.into_iter().enumerate(){
   #[cfg(test)] if self.fail_theme_before==Some(index){self.fail_theme_before=None;return self.theme_failure(format!("injected failure before theme role {}",THEME_ROLE_IDS[role]));}
   #[cfg(not(test))] let _=index;
   let id=THEME_ROLE_IDS[role];
   if let Err(e)=set_owned_theme_cursor(id,primary){return self.theme_failure(e)}
   if let Some(backup)=static_backup{
    if probe.as_mut().is_some_and(|p|native_animation_present(id,n,p,&mut first)){
     status.animated_roles|=1<<role;
    }else if let Err(e)=set_owned_theme_cursor(id,backup){return self.theme_failure(e)}
   }
  }
  self.theme_status=Some(status);
  // Do not keep the now-unneeded laser template handles alive in theme mode.
  for h in self.shapes.drain(..){unsafe{DestroyCursor(h);}}
  Ok(())
 }
 pub fn apply(&mut self,laser:bool,adaptive:bool,force:bool)->Result<(),String>{
  if !laser{return self.restore()}if self.installed&&self.theme_size.is_none()&&self.adaptive==adaptive&&!force{return Ok(())}
  if let Err(e)=self.ensure_shapes(){if self.theme_installed(){return self.theme_failure(e)}return Err(e);}
  if self.theme_installed(){self.restore()?;}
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
 use sha2::{Sha256,Digest};
 use std::time::Instant;
 #[link(name="kernel32")] extern "system"{fn GetCurrentProcess()->H;}
 #[link(name="user32")] extern "system"{fn GetGuiResources(process:H,flags:u32)->u32;fn GetCursorInfo(info:*mut NativeCursorInfo)->i32;}
 #[repr(C)] struct NativeCursorInfo{size:u32,flags:u32,cursor:H,pos:Point}
 #[derive(PartialEq,Eq)]
 struct Signature{hot:(u32,u32),pixels:Vec<u32>}
 fn sign(h:H,probe:&mut CursorProbe,step:u32)->Signature{
  let mut info:IconInfo=unsafe{zeroed()};
  assert_ne!(unsafe{GetIconInfo(h,&mut info)},0,"GetIconInfo: {}",host::err("cursor signature"));
  if !info.mask.is_null(){unsafe{DeleteObject(info.mask);}}if !info.color.is_null(){unsafe{DeleteObject(info.color);}}
  assert_eq!(info.icon,0,"native cursor must be a cursor");
  Signature{hot:(info.hot_x,info.hot_y),pixels:probe.draw(h,step).unwrap().to_vec()}
 }
 fn digest(sig:&Signature)->String{
  let mut h=Sha256::new();h.update(sig.hot.0.to_le_bytes());h.update(sig.hot.1.to_le_bytes());for &p in &sig.pixels{h.update(p.to_le_bytes());}format!("{:x}",h.finalize())
 }
 fn same(a:&Signature,b:&Signature,label:&str,role:usize){
  if a!=b{
   let first=a.pixels.iter().zip(&b.pixels).position(|(x,y)|x!=y);
   panic!("{label} role {} id {} hotspot {:?}/{:?}, SHA {}/{}, first pixel difference {:?}",role,THEME_ROLE_IDS[role],a.hot,b.hot,digest(a),digest(b),first);
  }
 }
 fn shared(id:u32)->H{unsafe{LoadCursorW(null_mut(),id as usize as *const u16)}}
 fn snapshot(probe:&mut CursorProbe)->Vec<Option<Signature>>{
  THEME_ROLE_IDS.iter().map(|&id|{let h=shared(id);(!h.is_null()).then(||sign(h,probe,0))}).collect()
 }
 fn same_scheme(before:&[Option<Signature>],after:&[Option<Signature>],label:&str){
  for (role,(a,b)) in before.iter().zip(after).enumerate(){match(a,b){
   (Some(a),Some(b))=>same(a,b,label,role),(None,None)=>{},_=>panic!("{label} role {role} availability changed")
  }}
 }
 fn gui()->(u32,u32){unsafe{let p=GetCurrentProcess();(GetGuiResources(p,0),GetGuiResources(p,1))}}
 fn scratch_paths()->Vec<std::ffi::OsString>{
  let prefix=format!("ChasePaw-theme-{}-",std::process::id());let mut out=std::fs::read_dir(std::env::temp_dir()).unwrap().filter_map(Result::ok).map(|e|e.file_name()).filter(|n|n.to_string_lossy().starts_with(&prefix)).collect::<Vec<_>>();out.sort();out
 }
 fn verify_installed(c:&Cursor,probe:&mut CursorProbe,before:&[Option<Signature>],n:i32){
  let status=c.theme_status().unwrap();
  assert_eq!(status.installed_roles|status.skipped_roles,(1<<17)-1);
  assert_eq!(status.installed_roles&status.skipped_roles,0);
  assert_eq!(status.animated_roles&!(status.installed_roles&0x0c),0);
  let required=THEME_ROLE_IDS.iter().enumerate().filter(|(i,_)|!optional_theme_role(*i)).fold(0u32,|x,(i,_)|x|1<<i);
  assert_eq!(status.installed_roles&required,required);
  let prepared=prepare_theme(n).unwrap();let mut checked=0;
  for PreparedThemeItem{role,primary,static_backup} in prepared.items{
   let is_ani=status.animated_roles&(1<<role)!=0;
   let expected=if is_ani{&primary}else{static_backup.as_ref().unwrap_or(&primary)};
   let actual=shared(THEME_ROLE_IDS[role]);assert!(!actual.is_null());
   let count=if is_ani{cursor_theme_format::ANIMATION_FRAMES}else{1};
   for frame in 0..count as u32{
    let expected=sign(expected.0,probe,frame);let found=sign(actual,probe,frame);same(&expected,&found,"installed built-in exact native draw",role);
    if frame==0{println!("theme role {role} id {} hotspot {:?} {}x{} DrawIconEx SHA256 {}",THEME_ROLE_IDS[role],found.hot,n,n,digest(&found));}
    checked+=1;
   }
  }
  let now=snapshot(probe);
  for role in 0..17{if status.skipped_roles&(1<<role)!=0{
   match(&before[role],&now[role]){(Some(a),Some(b))=>same(a,b,"optional role unchanged",role),(None,None)=>{},_=>panic!("optional role changed availability")}
  }}
  // Role labels remain independent system objects; text_fade's current
  // LoadCursorW(IDC_IBEAM) handle comparison remains valid for a real I-beam.
  let beam=shared(32513);let arrow=shared(32512);assert!(!beam.is_null()&&!arrow.is_null()&&beam!=arrow);
  let mut info=NativeCursorInfo{size:size_of::<NativeCursorInfo>() as u32,flags:0,cursor:null_mut(),pos:Point::default()};
  let visible_ibeam=unsafe{GetCursorInfo(&mut info)}!=0&&info.flags&1!=0&&info.flags&2==0&&info.cursor==beam;
  if visible_ibeam{let role=crate::text_fade::sample_cursor_role();let stable=unsafe{GetCursorInfo(&mut info)}!=0&&info.cursor==beam&&info.flags&1!=0&&info.flags&2==0;if stable{assert_eq!(role,crate::text_fade::CursorTextRole::Text);println!("live native I-beam classification observed");}else{println!("I-beam changed during native observation: UNOBSERVED");}}
  else{println!("Live I-beam UNOBSERVED in test desktop; distinct role handles/actual native art proved, no claim of foreground cursor observation");}
  println!("theme verification: installed={:05x} skipped={:05x} animated={:05x}, exact {} frame draw/hotspot signatures",status.installed_roles,status.skipped_roles,status.animated_roles,checked);
 }
 #[test]fn theme_size_contract_and_role_ids(){
  assert_eq!(THEME_ROLE_IDS.len(),cursor_theme_format::ROLE_COUNT);let mut ids=THEME_ROLE_IDS.to_vec();ids.sort_unstable();ids.dedup();assert_eq!(ids.len(),17);
  assert_eq!(THEME_ROLE_IDS[6],32513);assert_eq!(THEME_ROLE_IDS[2],32514);assert_eq!(THEME_ROLE_IDS[3],32650);
  for(role,id) in [(7,32651),(8,32631),(15,32671),(16,32672)]{assert_eq!(THEME_ROLE_IDS[role],id);assert!(optional_theme_role(role));}
  assert_eq!(checked_theme_size(48,48).unwrap(),48);assert_eq!(checked_theme_size(16,16).unwrap(),16);assert_eq!(checked_theme_size(256,256).unwrap(),256);
  for(w,h) in [(0,32),(32,0),(-1,32),(32,257),(32,48),(8,8),(257,257)]{assert!(checked_theme_size(w,h).is_err());}
  for dpi in [96,120,144,168,192]{let(w,h)=unsafe{(GetSystemMetricsForDpi(13,dpi),GetSystemMetricsForDpi(14,dpi))};println!("reported cursor metrics dpi {dpi}: {w}x{h}");}
 }
 #[test]
 #[ignore="changes global cursors on isolated native QA runner; supply exact production guard executable"]
 fn theme_native_transaction_rollback_restore(){
  let exe=std::env::var_os("CHASEPAW_NATIVE_CURSOR_THEME_QA_GUARD").map(std::path::PathBuf::from).expect("explicit built production guard");
  assert!(exe.is_absolute()&&exe.is_file(),"missing exact production EXE guard");
  let n=effective_theme_size().unwrap();let mut probe=CursorProbe::new(n).unwrap();let original=snapshot(&mut probe);
  // Must have a usable registered scheme. Runner may configure its own
  // disposable custom scheme beforehand. Production code never writes it.
  assert!(original[0].is_some()&&original[6].is_some(),"native desktop scheme unavailable");
  let original_beam=shared(32513);let scratch_before=scratch_paths();
  let mut c=Cursor::new();c.apply(false,true,false).unwrap();same_scheme(&original,&snapshot(&mut probe),"System default untouched");
  let start=Instant::now();c.apply_theme(true,false).unwrap();println!("first native theme activation incl guard ms {:.3}",start.elapsed().as_secs_f64()*1e3);
  assert!(c.theme_installed()&&c.alive());assert_eq!(unsafe{WaitForSingleObject(c.guard.as_ref().unwrap().active.0,0)},WAIT_OBJECT_0);
  verify_installed(&c,&mut probe,&original,n);println!("I-beam system object handle stable across replacement: {}",shared(32513)==original_beam);
  let prep=c.theme_preparations;let theme_snap=snapshot(&mut probe);let start=Instant::now();c.apply_theme(true,false).unwrap();let no_op_elapsed=start.elapsed().as_secs_f64()*1e3;
  assert_eq!(c.theme_preparations,prep);same_scheme(&theme_snap,&snapshot(&mut probe),"same size/theme no op");println!("same-key apply_theme no-op ms {:.4}",no_op_elapsed);
  c.apply_theme(true,true).unwrap();assert_eq!(c.theme_preparations,prep+1);same_scheme(&theme_snap,&snapshot(&mut probe),"forced theme rebuild");
  c.apply(true,true,false).unwrap();assert!(!c.theme_installed()&&c.installed);c.apply_theme(true,false).unwrap();assert!(c.theme_installed());
  same_scheme(&theme_snap,&snapshot(&mut probe),"theme to legacy laser to theme");
  c.apply(false,true,false).unwrap();assert!(!c.installed&&!c.theme_installed());same_scheme(&original,&snapshot(&mut probe),"switch to System/pause/quiet/drag restore");
  assert_eq!(unsafe{WaitForSingleObject(c.guard.as_ref().unwrap().active.0,0)},WAIT_TIMEOUT);
  // Fail first role before mutation, then midway through the real sequence.
  for fail_before in [0,3,12]{
   c.fail_theme_before=Some(fail_before);
   assert!(c.apply_theme(true,false).unwrap_err().contains("injected failure"));
   assert!(!c.installed&&!c.theme_installed()&&c.theme_status().is_none());assert_eq!(unsafe{WaitForSingleObject(c.guard.as_ref().unwrap().active.0,0)},WAIT_TIMEOUT);
   same_scheme(&original,&snapshot(&mut probe),"partial failure full rollback");
  }
  // One preparation at each supported default DPI/accessibility size,
  // no system mutation and no retained templates. Do not extrapolate timings
  // from this isolated host to a physical desktop.
  for size in [32,48,64,96,128,256]{let g=gui();let start=Instant::now();let p=prepare_theme(size).unwrap();let ms=start.elapsed().as_secs_f64()*1e3;drop(p);assert_eq!(scratch_paths(),scratch_before);let after=gui();assert!(after.0<=g.0&&after.1<=g.1,"preparation handles retained {size}: {g:?}->{after:?}");println!("prepare-only {size}x{size} ms {ms:.3}, native GDI/USER {g:?}->{after:?}");}
  // None of the source handles or scratch files survive a finished transaction.
  let before=gui();let mut times=Vec::new();
  for i in 0..20{let t=Instant::now();c.apply_theme(true,false).unwrap();c.apply_theme(false,false).unwrap();times.push(t.elapsed().as_secs_f64()*1e3);same_scheme(&original,&snapshot(&mut probe),"repeated toggle restore");println!("toggle {} GDI/USER {:?}",i,gui());}
  let after=gui();println!("20 repeat toggle/restore native GUI handles before {before:?} after {after:?}, ms {times:?}");
  assert!(after.0<=before.0&&after.1<=before.1,"retained handle leak {before:?}->{after:?}");
  assert_eq!(scratch_paths(),scratch_before,"scratch files retained");
  c.apply_theme(true,false).unwrap();drop(c);same_scheme(&original,&snapshot(&mut probe),"Cursor Drop restored scheme");
  println!("actual scheme restored on explicit mode restore, three injected failures, 20 toggles, Drop; same process test used production guard child; actual user/custom scheme depends on runner setup");
 }
}
