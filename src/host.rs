//! Rust-owned Win32 host. The WndProc only consumes ephemeral input and queues
//! typed events; no App pointer is borrowed across dispatch or reentrant APIs.
use crate::{input::{InputEvent,RawInput},pump::*};
use std::{cell::RefCell, collections::VecDeque, ffi::c_void, mem::{size_of,zeroed}, ptr::{null,null_mut}, sync::{OnceLock,atomic::{AtomicIsize,Ordering}},time::Instant};
use windows::Win32::{Foundation::{HWND,HANDLE},UI::Input::HRAWINPUT};
pub type H=*mut c_void;
const CLASS:&str="CatCursorRust.Native.v1";
const WM_SETTINGCHANGE:u32=0x1a;const SPI_SETCURSORS:usize=0x57;
const WM_INPUT:u32=0xff;const WM_INPUT_DEVICE_CHANGE:u32=0xfe;const WM_CLOSE:u32=0x10;const WM_ENDSESSION:u32=0x16;const WM_DISPLAYCHANGE:u32=0x7e;const WM_DPICHANGED:u32=0x2e0;const WM_POWERBROADCAST:u32=0x218;const WM_WTSSESSION_CHANGE:u32=0x2b1;
const WM_NCHITTEST:u32=0x84;const WM_ERASEBKGND:u32=0x14;const WM_RBUTTONUP:isize=0x205;const WM_LBUTTONDBLCLK:isize=0x203;
const WS_POPUP:u32=0x80000000;const WS_EX_TOOLWINDOW:u32=0x80;const OVERLAY:u32=0x08000000|0x20|0x80000|8;
const SWP_NOCHANGE:u32=0x1|0x2|0x10|0x200|0x400;
static CLOCK:OnceLock<Instant>=OnceLock::new();static CONTROL:AtomicIsize=AtomicIsize::new(0);static TASKBAR:std::sync::atomic::AtomicU32=std::sync::atomic::AtomicU32::new(0);
pub fn now()->f64{CLOCK.get_or_init(Instant::now).elapsed().as_secs_f64()}
pub fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain(Some(0)).collect()}
pub fn err(label:&str)->String{format!("{label}: {}",std::io::Error::last_os_error())}
#[repr(C)] #[derive(Clone,Copy,Default)] pub struct Point{pub x:i32,pub y:i32}
#[repr(C)] struct WndClass{style:u32,proc:Option<unsafe extern "system" fn(H,u32,usize,isize)->isize>,cls_extra:i32,wnd_extra:i32,instance:H,icon:H,cursor:H,background:H,menu:*const u16,class:*const u16}
#[repr(C)] struct IconData{size:u32,window:H,id:u32,flags:u32,callback:u32,icon:H,tip:[u16;128],state:u32,state_mask:u32,info:[u16;256],version:u32,info_title:[u16;64],info_flags:u32,guid:[u8;16],balloon_icon:H}
#[repr(C)] struct CommonControls{size:u32,classes:u32}
#[link(name="user32")] extern "system" {
 fn RegisterClassW(c:*const WndClass)->u16;fn UnregisterClassW(c:*const u16,i:H)->i32;
 fn CreateWindowExW(ex:u32,c:*const u16,title:*const u16,style:u32,x:i32,y:i32,w:i32,h:i32,parent:H,menu:H,i:H,p:H)->H;
 fn DefWindowProcW(w:H,msg:u32,wp:usize,lp:isize)->isize;fn DestroyWindow(w:H)->i32;
 pub fn GetCursorPos(p:*mut Point)->i32;pub fn GetAsyncKeyState(key:i32)->i16;pub fn ShowWindow(w:H,cmd:i32)->i32;
 fn IsWindowVisible(w:H)->i32;fn SetWindowPos(w:H,after:H,x:i32,y:i32,w2:i32,h:i32,flags:u32)->i32;fn LoadIconW(i:H,name:*const u16)->H;
 fn RegisterWindowMessageW(name:*const u16)->u32;fn GetForegroundWindow()->H;fn IsWindow(w:H)->i32;fn SetForegroundWindow(w:H)->i32;pub fn PostMessageW(w:H,m:u32,wp:usize,lp:isize)->i32;
 fn CreatePopupMenu()->H;fn AppendMenuW(menu:H,flags:u32,id:usize,text:*const u16)->i32;fn TrackPopupMenu(menu:H,flags:u32,x:i32,y:i32,res:i32,w:H,r:*const c_void)->u32;fn DestroyMenu(menu:H)->i32;
 fn SetWinEventHook(event_min:u32,event_max:u32,module:H,callback:Option<unsafe extern "system" fn(H,u32,H,i32,i32,u32,u32)>,process:u32,thread:u32,flags:u32)->H;fn UnhookWinEvent(h:H)->i32;
 pub fn MessageBoxW(w:H,text:*const u16,title:*const u16,flags:u32)->i32;
}
#[link(name="kernel32")] extern "system" {fn GetModuleHandleW(name:*const u16)->H;}
#[link(name="shell32")] extern "system" {fn Shell_NotifyIconW(op:u32,data:*mut IconData)->i32;pub fn ShellExecuteW(w:H,verb:*const u16,file:*const u16,args:*const u16,dir:*const u16,show:i32)->H;}
#[link(name="wtsapi32")] extern "system" {fn WTSRegisterSessionNotification(w:H,flags:u32)->i32;fn WTSUnRegisterSessionNotification(w:H)->i32;}
#[link(name="comctl32")] extern "system" {fn InitCommonControlsEx(c:*const CommonControls)->i32;}
#[derive(Debug,Clone,Copy)] pub enum Event{HotkeyPause,Input(InputEvent,(i32,i32),f64),Menu,Pause,Quit,Repair,Resume,Display,Volume(bool,usize),Device,Mute(usize),Bake,Settings(usize,isize),Update,TrayRestart,ThemeSession{locked:bool,resume_follows:bool},ThemeSchemeChanged}
struct State{raw:Option<RawInput>,events:VecDeque<Event>}
thread_local!{static STATE:RefCell<State>=RefCell::new(State{raw:None,events:VecDeque::new()});}
fn push_event(q:&mut VecDeque<Event>,event:Event){
 let moving=matches!(event,Event::Input(InputEvent::Move,_,_));
 if moving&&matches!(q.back(),Some(Event::Input(InputEvent::Move,_,_))){if let Some(last)=q.back_mut(){*last=event;}return;}
 if q.len()>=8192{if moving{return;}if let Some(index)=q.iter().position(|x|matches!(x,Event::Input(InputEvent::Move,_,_))){q.remove(index);}else if let Some(i)=q.iter().position(|x|!matches!(x,Event::Quit)){q.remove(i);}else{return;}}
 q.push_back(event);
}
fn enqueue(event:Event){STATE.with(|s|{if let Ok(mut s)=s.try_borrow_mut(){push_event(&mut s.events,event)}});}
pub fn events()->Vec<Event>{STATE.with(|s|s.borrow_mut().events.drain(..).collect())}
pub fn is_visible(w:H)->bool{unsafe{IsWindowVisible(w)!=0}}
pub fn cursor_pos()->Option<(i32,i32)>{let mut p=Point::default();if unsafe{GetCursorPos(&mut p)}!=0{Some((p.x,p.y))}else{None}}
pub fn listen(on:bool)->Result<(),String>{STATE.with(|s|{let mut s=s.borrow_mut();if !on{s.events.retain(|e|!matches!(e,Event::Input(..)));}match s.raw.as_mut(){Some(r)=>r.listen(on).map_err(|e|e.to_string()),None if !on=>Ok(()),None=>Err("raw input not initialized".into())}})}
unsafe extern "system" fn foreground(_:H,_:u32,_:H,_:i32,_:i32,_:u32,_:u32){let h=CONTROL.load(Ordering::Relaxed) as H;if !h.is_null(){PostMessageW(h,MSG_REPAIR,0,0);}}
unsafe extern "system" fn wnd_proc(w:H,msg:u32,wp:usize,lp:isize)->isize{
 // Never unwind through Win32. Raw input must be read before DefWindowProc.
 let result=std::panic::catch_unwind(||{
   if w as isize!=CONTROL.load(Ordering::Relaxed){if msg==WM_NCHITTEST{return Some(-1)}if msg==WM_ERASEBKGND{return Some(1)}return None;}
   match msg{
    WM_INPUT=>{let pos=cursor_pos();let t=now();STATE.with(|cell|{if let Ok(mut s)=cell.try_borrow_mut(){if let (Some(raw),Some(p))=(s.raw.as_mut(),pos){let input=raw.dispatch(HRAWINPUT(lp as H),t);for e in input{push_event(&mut s.events,Event::Input(e,p,t));}}}});None},
    WM_INPUT_DEVICE_CHANGE=>{STATE.with(|cell|{if let Ok(mut s)=cell.try_borrow_mut(){if let Some(raw)=s.raw.as_mut(){raw.device_change(HANDLE(lp as H));}}});Some(0)},
    0x0312 if crate::fun_native::is_pause_hotkey(wp,lp)=>{enqueue(Event::HotkeyPause);Some(0)},
    WM_CLOSE=>{enqueue(Event::Quit);Some(0)},WM_ENDSESSION=>{if wp!=0{enqueue(Event::Quit)}Some(0)},
    WM_DISPLAYCHANGE|WM_DPICHANGED=>{enqueue(Event::Display);None},
    // A direct cursor-scheme notification only. Never dereference the
    // sender's LPARAM, poll a registry key, or intercept legacy behavior.
    WM_SETTINGCHANGE if wp==SPI_SETCURSORS=>{enqueue(Event::ThemeSchemeChanged);None},
    WM_WTSSESSION_CHANGE=>{
      // The existing Unlock/Resume event stays exactly where it was; the
      // additional notification is consumed ONLY by opted-in theme safety.
      match wp{
       2|4|6|7=>enqueue(Event::ThemeSession{locked:true,resume_follows:false}),
       1|3|5=>enqueue(Event::ThemeSession{locked:false,resume_follows:false}),
       8=>{enqueue(Event::ThemeSession{locked:false,resume_follows:true});enqueue(Event::Resume)},
       _=>{}
      }None
    },
    WM_POWERBROADCAST=>{if wp==7||wp==18{enqueue(Event::Resume)}None},
    MSG_TRAY=>{if lp==WM_RBUTTONUP{enqueue(Event::Menu)}else if lp==WM_LBUTTONDBLCLK{enqueue(Event::Pause)}Some(0)},
    MSG_REPAIR=>{enqueue(Event::Repair);Some(0)}, MSG_BAKE=>{enqueue(Event::Bake);Some(0)},
    MSG_VOLUME=>{enqueue(Event::Volume(wp!=0,lp as usize));Some(0)},MSG_DEVICE=>{enqueue(Event::Device);Some(0)},MSG_MUTE=>{enqueue(Event::Mute(lp as usize));Some(0)},
    MSG_SETTINGS=>{enqueue(Event::Settings(wp,lp));Some(0)},MSG_UPDATE=>{enqueue(Event::Update);Some(0)},
    x if x==TASKBAR.load(Ordering::Relaxed)&&x!=0=>{enqueue(Event::TrayRestart);Some(0)},
    _=>None,
   }
 });match result{Ok(Some(v))=>v,Ok(None)=>DefWindowProcW(w,msg,wp,lp),Err(_)=>{enqueue(Event::Quit);DefWindowProcW(w,msg,wp,lp)}}
}
pub struct Host{pub instance:H,pub control:H,pub cat:H,pub yarn:H,pub dot:H,hook:H,registered:bool,wts:bool,tray:Option<IconData>}
impl Host{
 pub fn new(benchmark:bool)->Result<Self,String>{unsafe{
  let instance=GetModuleHandleW(null());if instance.is_null(){return Err(err("GetModuleHandleW"));}
  let c=wide(CLASS);let class=WndClass{style:0,proc:Some(wnd_proc),cls_extra:0,wnd_extra:0,instance,icon:null_mut(),cursor:null_mut(),background:null_mut(),menu:null(),class:c.as_ptr()};
  if RegisterClassW(&class)==0{return Err(err("RegisterClassW"));}
  let mut host=Self{instance,control:null_mut(),cat:null_mut(),yarn:null_mut(),dot:null_mut(),hook:null_mut(),registered:true,wts:false,tray:None};
  let title=wide("ChasePaw");let make=|ex|CreateWindowExW(WS_EX_TOOLWINDOW|ex,c.as_ptr(),title.as_ptr(),WS_POPUP,0,0,1,1,null_mut(),null_mut(),instance,null_mut());
  host.control=make(0);if host.control.is_null(){return Err(err("control window"));}CONTROL.store(host.control as isize,Ordering::Relaxed);
  host.yarn=make(OVERLAY);host.cat=make(OVERLAY);host.dot=make(OVERLAY);if [host.yarn,host.cat,host.dot].iter().any(|w|w.is_null()){return Err(err("overlay window"));}
  let cc=CommonControls{size:size_of::<CommonControls>() as u32,classes:0x4|0x4000};let _=InitCommonControlsEx(&cc);
  if !benchmark{
   STATE.with(|s|s.borrow_mut().raw=Some(RawInput::new(HWND(host.control))));
   host.wts=WTSRegisterSessionNotification(host.control,0)!=0;
   TASKBAR.store(RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()),Ordering::Relaxed);
   host.hook=SetWinEventHook(3,3,null_mut(),Some(foreground),0,0,2);
   let mut tray:IconData=zeroed();tray.size=size_of::<IconData>() as u32;tray.window=host.control;tray.id=1;tray.flags=1|2|4;tray.callback=MSG_TRAY;tray.icon=LoadIconW(instance,101usize as *const u16);set_wide(&mut tray.tip,"ChasePaw");
   if Shell_NotifyIconW(0,&mut tray)==0{return Err(err("tray icon"));}host.tray=Some(tray);
  }
  Ok(host)
 }}
 pub fn create_decoration(&self)->Result<H,String>{let w=unsafe{CreateWindowExW(WS_EX_TOOLWINDOW|OVERLAY,wide(CLASS).as_ptr(),wide("ChasePaw decoration").as_ptr(),WS_POPUP,0,0,1,1,null_mut(),null_mut(),self.instance,null_mut())};if w.is_null(){Err(err("decoration window"))}else{Ok(w)}}
 pub fn tooltip(&mut self,text:&str){if let Some(t)=self.tray.as_mut(){set_wide(&mut t.tip,text);unsafe{Shell_NotifyIconW(1,t);}}}
 pub fn restore_tray(&mut self){if let Some(t)=self.tray.as_mut(){unsafe{Shell_NotifyIconW(0,t);}}}
 pub fn repair(&self){unsafe{for w in [self.yarn,self.cat,self.dot]{if !w.is_null()&&IsWindowVisible(w)!=0{SetWindowPos(w,-1isize as H,0,0,0,0,SWP_NOCHANGE);}}}}
 pub fn show_menu(&self,items:&[(usize,String,bool)])->Option<usize>{self.show_menu_nested(items,&[])}
 pub fn show_menu_nested(&self,items:&[(usize,String,bool)],groups:&[(usize,Vec<(usize,String,bool)>)])->Option<usize>{unsafe{
  let m=build_popup_menu(items,groups);if m.is_null(){return None}
  let p=cursor_pos().unwrap_or((0,0));let previous=GetForegroundWindow();SetForegroundWindow(self.control);let selected=TrackPopupMenu(m,0x100|0x80|2,p.0,p.1,0,self.control,null());DestroyMenu(m);PostMessageW(self.control,0,0,0);if selected!=0&&!previous.is_null()&&previous!=self.control&&IsWindow(previous)!=0{SetForegroundWindow(previous);}if selected==0{None}else{Some(selected as usize)}
 }}
}
pub const MENU_INFO_ID:usize=usize::MAX;
unsafe fn build_popup_menu(items:&[(usize,String,bool)],groups:&[(usize,Vec<(usize,String,bool)>)])->H{
 let m=CreatePopupMenu();if m.is_null(){return m}
 for(id,label,checked)in items{
  let ok=if *id==0{AppendMenuW(m,0x800,0,null())}
  else if *id==MENU_INFO_ID{AppendMenuW(m,0x1|0x2,0,wide(label).as_ptr())}
  else if let Some((_,group))=groups.iter().find(|(key,_)|key==id){
   let sub=CreatePopupMenu();if sub.is_null(){DestroyMenu(m);return null_mut()}
   for(i,text,on)in group{if AppendMenuW(sub,if *on{8}else{0},*i,wide(text).as_ptr())==0{DestroyMenu(sub);DestroyMenu(m);return null_mut()}}
   let added=AppendMenuW(m,0x10,sub as usize,wide(label).as_ptr());if added==0{DestroyMenu(sub);}added
  }else{AppendMenuW(m,if *checked{8}else{0},*id,wide(label).as_ptr())};
  if ok==0{DestroyMenu(m);return null_mut()}
 }
 m
}
#[cfg(test)]
#[link(name="user32")]extern "system"{
 fn GetMenuItemCount(menu:H)->i32;
 fn GetMenuItemID(menu:H,pos:i32)->u32;
 fn GetMenuState(menu:H,id:u32,flags:u32)->u32;
 fn GetMenuStringW(menu:H,id:u32,text:*mut u16,max:i32,flags:u32)->i32;
}
#[cfg(test)]
pub fn test_native_menu(items:&[(usize,String,bool)]){
 unsafe{
  let menu=build_popup_menu(items,&[]);assert!(!menu.is_null());
  assert_eq!(GetMenuItemCount(menu),items.len() as i32);
  for (pos,(id,label,checked)) in items.iter().enumerate(){
   let state=GetMenuState(menu,pos as u32,0x400);assert_ne!(state,u32::MAX);
   if *id==0{assert_ne!(state&0x800,0);continue}
   assert_eq!(GetMenuItemID(menu,pos as i32),if *id==MENU_INFO_ID{0}else{*id as u32});
   assert_eq!(state&3!=0,*id==MENU_INFO_ID);
   assert_eq!(state&8!=0,*checked);
   let mut buf=[0u16;256];let n=GetMenuStringW(menu,pos as u32,buf.as_mut_ptr(),buf.len() as i32,0x400);
   assert_eq!(String::from_utf16_lossy(&buf[..n as usize]),*label);
  }
  DestroyMenu(menu);
 }
}
fn set_wide<const N:usize>(out:&mut[u16;N],s:&str){out.fill(0);for(i,c)in s.encode_utf16().take(N-1).enumerate(){out[i]=c;}}
impl Drop for Host{fn drop(&mut self){let _=listen(false);STATE.with(|s|{let mut s=s.borrow_mut();s.raw=None;s.events.clear();});unsafe{
 if !self.hook.is_null(){UnhookWinEvent(self.hook);}if self.wts{WTSUnRegisterSessionNotification(self.control);}if let Some(mut t)=self.tray.take(){Shell_NotifyIconW(2,&mut t);}CONTROL.store(0,Ordering::Relaxed);
 for w in [self.dot,self.cat,self.yarn,self.control]{if !w.is_null(){DestroyWindow(w);}}if self.registered{UnregisterClassW(wide(CLASS).as_ptr(),self.instance);}
}}}
pub fn destroy_decoration(w:H){if !w.is_null(){unsafe{DestroyWindow(w);}}}
pub fn message(text:&str){unsafe{MessageBoxW(null_mut(),wide(text).as_ptr(),wide("ChasePaw").as_ptr(),0x10);}}
