//! Rust owns cursor mode and recovery lifecycle. The original rasterizer only creates pixels/cursors;
//! no C++ code installs system cursors. Normal default is the untouched system pointer.
use crate::{cursor_art,host::{self,H,Point}};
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
 fn UpdateLayeredWindow(w:H,dc:H,p:*const Point,size:*const Size,src_dc:H,src:*const Point,key:u32,blend:*const Blend,flags:u32)->i32;
}
#[link(name="gdi32")] extern "system"{
 fn CreateCompatibleDC(dc:H)->H;fn DeleteDC(dc:H)->i32;fn SelectObject(dc:H,o:H)->H;fn DeleteObject(o:H)->i32;
 fn CreateBitmap(w:i32,h:i32,planes:u32,bpp:u32,bits:*const u8)->H;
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
  let exe=std::env::current_exe().map_err(|e|e.to_string())?;use std::os::windows::ffi::OsStrExt;let mut app:Vec<u16>=exe.as_os_str().encode_wide().chain(Some(0)).collect();let mut cmd:Vec<u16>=vec!['"' as u16];cmd.extend(exe.as_os_str().encode_wide());cmd.extend(host::wide(&format!("\" --guard {:x} {:x} {:x}",parent.0 as usize,active.0 as usize,ready.0 as usize)));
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
pub struct Cursor{guard:Option<Recovery>,installed:bool,adaptive:bool,shapes:Vec<H>}
impl Cursor{
 pub fn new()->Self{Self{guard:None,installed:false,adaptive:true,shapes:Vec::new()}}
 fn ensure_shapes(&mut self)->Result<(),String>{if !self.shapes.is_empty(){return Ok(())}let n=unsafe{GetSystemMetrics(13)}.clamp(16,256);for shape in 0..cursor_art::SHAPE_COUNT{match create_cursor(shape as i32,n){Ok(h)=>self.shapes.push(h),Err(e)=>{for h in self.shapes.drain(..){unsafe{DestroyCursor(h);}}return Err(e)}}}Ok(())}
 pub fn restore(&mut self)->Result<(),String>{if !self.installed{return Ok(())}if restore_scheme(){self.installed=false;if let Some(g)=self.guard.as_ref(){unsafe{ResetEvent(g.active.0);}}Ok(())}else{Err(host::err("restore system pointer"))}}
 pub fn apply(&mut self,laser:bool,adaptive:bool,force:bool)->Result<(),String>{
  if !laser{return self.restore()}if self.installed&&self.adaptive==adaptive&&!force{return Ok(())}
  self.ensure_shapes()?;if self.guard.is_none(){self.guard=Some(Recovery::new()?)}let g=self.guard.as_ref().unwrap();if unsafe{WaitForSingleObject(g.process.0,0)}!=WAIT_TIMEOUT{return Err("cursor recovery unavailable; pointer unchanged".into())}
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
