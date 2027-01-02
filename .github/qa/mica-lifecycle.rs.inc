// QA-only: injected into a scratch build of app.rs (never distributed). No IPC entry point.
#[cfg(windows)]
mod mica_lifecycle_probe {
 use super::*;
 use std::{io::Write, mem::{self,size_of}, time::Instant};
 #[repr(C)] struct Counters { cb:u32, faults:u32, peak_ws:usize, ws:usize, peak_paged:usize,paged:usize,peak_nonpaged:usize,nonpaged:usize,pagefile:usize,peak_pagefile:usize,private:usize }
 #[link(name="psapi")] extern "system" {fn GetProcessMemoryInfo(h:H,c:*mut Counters,n:u32)->i32;}
 #[link(name="kernel32")] extern "system" {fn GetCurrentProcess()->H;}
 #[link(name="user32")] extern "system" {fn GetGuiResources(h:H,flags:u32)->u32; fn GetDpiForWindow(w:H)->u32;fn IsWindow(w:H)->i32;}
 #[link(name="dwmapi")] extern "system" {fn DwmGetWindowAttribute(w:H,attr:u32,val:*mut i32,n:u32)->i32;}
 pub(super) struct Probe { file:std::fs::File, stage:u8, cycle:u8, started:Instant, changed:Instant, hwnd:H, dpi:u32, dwm_hr:i32, dwm:i32, active:bool }
 impl Probe {
  pub(super) fn new()->Result<Self,String>{
   let path=std::env::var_os("CHASEPAW_MICA_QA_CSV").ok_or("missing private QA path")?;
   let mut file=std::fs::File::create(path).map_err(|e|e.to_string())?;
   writeln!(file,"pid,cycle,phase,t_seconds,seconds_since_transition,private_bytes,working_set_bytes,gdi_handles,user_handles,settings_open,hwnd_alive,actual_dpi,backdrop_active_when_open,dwm_attr38_hr,dwm_attr38_when_open,bake_state").map_err(|e|e.to_string())?;
   let now=Instant::now();Ok(Self{file,stage:0,cycle:0,started:now,changed:now,hwnd:std::ptr::null_mut(),dpi:0,dwm_hr:-1,dwm:-1,active:false})
  }
  fn row(&mut self,a:&App,stage:&str)->Result<(),String>{unsafe{
   let p=GetCurrentProcess();let mut c:Counters=mem::zeroed();c.cb=size_of::<Counters>()as u32;
   let n=c.cb;if GetProcessMemoryInfo(p,&mut c,n)==0{return Err(format!("memory counters: {}",std::io::Error::last_os_error()));}
   let open=a.dialog.as_ref().is_some_and(|d|d.is_open());
   writeln!(self.file,"{},{},{},{:.3},{:.3},{},{},{},{},{},{},{},{},{},{},{}",std::process::id(),self.cycle,stage,self.started.elapsed().as_secs_f64(),self.changed.elapsed().as_secs_f64(),c.private,c.ws,GetGuiResources(p,0),GetGuiResources(p,1),open,!self.hwnd.is_null()&&IsWindow(self.hwnd)!=0,self.dpi,self.active,self.dwm_hr,self.dwm,a.bake.state).map_err(|e|e.to_string())?;
   self.file.flush().map_err(|e|e.to_string())?;Ok(())
  }}
  fn mark(&mut self){self.changed=Instant::now();}
  pub(super) fn tick(&mut self,a:&mut App)->Result<(),String>{
   let elapsed=self.changed.elapsed().as_secs_f64();
   match self.stage{
    0=>{if !a.settings.baked||a.settings.coat!=0||a.settings.size!=78||a.settings.updates||a.settings.cursor_theme{return Err("isolated fixture not loaded".into());}if a.bake.state==3||self.started.elapsed().as_secs()>360{return Err(format!("bake not READY (state {})",a.bake.state));}if a.bake.state==2{self.mark();self.stage=1;}}
    1 if elapsed>=8.=>{self.cycle+=1;self.row(a,"before_open")?;a.open_dialog();let d=a.dialog.as_ref().filter(|d|d.is_modern()&&d.is_open()).ok_or("modern HWND not created")?;self.hwnd=d.hwnd().0;self.active=d.backdrop_active_for_test();unsafe{self.dpi=GetDpiForWindow(self.hwnd);self.dwm=-1;self.dwm_hr=DwmGetWindowAttribute(self.hwnd,38,&mut self.dwm,4);}self.mark();self.stage=2;}
    2 if elapsed>=8.=>{self.row(a,"open_8s")?;if unsafe{host::PostMessageW(self.hwnd,0x10,0,0)}==0{return Err("WM_CLOSE failed".into());}self.mark();self.stage=3;}
    3=>{if !a.dialog.as_ref().is_some_and(|d|d.is_open()) && unsafe{IsWindow(self.hwnd)}==0{self.mark();self.row(a,"closed_now")?;self.stage=4;}else if elapsed>10.{return Err("HWND still alive after close".into());}}
    4 if elapsed>=30.=>{self.row(a,"closed_30s")?;self.stage=5;}
    5 if elapsed>=60.=>{self.row(a,"closed_60s")?;if self.cycle>=3{self.stage=6;a.quit=true;}else{self.stage=1;self.hwnd=std::ptr::null_mut();self.active=false;self.dpi=0;self.dwm=-1;self.dwm_hr=-1;self.mark();}}
    _=>{}
   }
   Ok(())
  }
 }
}
