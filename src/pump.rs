//! Distinct UI-thread messages and event-driven timer. No worker dereferences App.
const APP_BASE:u32=0x8000;
pub const MSG_TRAY:u32=APP_BASE+1;pub const MSG_REPAIR:u32=APP_BASE+2;pub const MSG_BAKE:u32=APP_BASE+3;pub const MSG_UPDATE:u32=APP_BASE+4;pub const MSG_VOLUME:u32=APP_BASE+5;pub const MSG_DEVICE:u32=APP_BASE+6;pub const MSG_MUTE:u32=APP_BASE+7;pub const MSG_SETTINGS:u32=APP_BASE+8;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum Wake{Deadline,Message,External(usize)}
#[cfg(windows)]mod win{
use super::Wake;use std::time::Duration;
use windows::{core::{Result,Error,HRESULT,PCWSTR},Win32::{Foundation::{HANDLE,HWND,CloseHandle,WAIT_OBJECT_0,WAIT_TIMEOUT,WAIT_FAILED},System::Threading::{CreateWaitableTimerExW,CreateWaitableTimerW,SetWaitableTimer,CancelWaitableTimer,TIMER_ALL_ACCESS,CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,INFINITE},UI::WindowsAndMessaging::*}};
fn bad_arg()->Error{Error::from_hresult(HRESULT(0x80070057u32 as i32))}
fn bad_wait()->Error{Error::from_hresult(HRESULT(0x80004005u32 as i32))}
fn ms(d:Duration)->u32{(d.as_nanos().saturating_add(999_999)/1_000_000).min(u128::from(INFINITE-1))as u32}
pub struct Scheduler{timer:HANDLE,armed:bool,high_res:bool}
impl Scheduler{
pub fn new()->Result<Self>{let high=unsafe{CreateWaitableTimerExW(None,PCWSTR::null(),CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,TIMER_ALL_ACCESS.0)};let high_res=high.is_ok();let timer=high.or_else(|_|unsafe{CreateWaitableTimerW(None,false,PCWSTR::null())})?;Ok(Self{timer,armed:false,high_res})}
pub fn high_resolution(&self)->bool{self.high_res}
pub fn disarm(&mut self){if self.armed{let _=unsafe{CancelWaitableTimer(self.timer)};self.armed=false;}}
fn result(result:u32,has_timer:bool,n:usize)->Result<Wake>{if result==WAIT_FAILED.0{return Err(Error::from_win32());}if result==WAIT_TIMEOUT.0{return Ok(Wake::Deadline);}let idx=result.checked_sub(WAIT_OBJECT_0.0).ok_or_else(bad_wait)? as usize;let offset=has_timer as usize;if has_timer&&idx==0{return Ok(Wake::Deadline);}if idx>=offset&&idx<n+offset{return Ok(Wake::External(idx-offset));}if idx==n+offset{return Ok(Wake::Message);}Err(bad_wait())}
pub fn wait(&mut self,delay:Option<Duration>,extra:&[HANDLE])->Result<Wake>{let Some(delay)=delay else{return self.wait_idle(None,extra);};if extra.len()>62{return Err(bad_arg());}if delay.is_zero(){self.disarm();return Ok(Wake::Deadline);}let ticks=delay.as_nanos().saturating_add(99)/100;let due=-(ticks.max(1).min(i64::MAX as u128)as i64);unsafe{SetWaitableTimer(self.timer,&due,0,None,None,false)}?;self.armed=true;let handles:Vec<HANDLE>=std::iter::once(self.timer).chain(extra.iter().copied()).collect();let result=unsafe{MsgWaitForMultipleObjectsEx(Some(&handles),INFINITE,QS_ALLINPUT,MWMO_INPUTAVAILABLE)};if result==WAIT_OBJECT_0{self.armed=false;}Self::result(result.0,true,extra.len())}
pub fn wait_idle(&mut self,delay:Option<Duration>,extra:&[HANDLE])->Result<Wake>{self.disarm();if extra.len()>63{return Err(bad_arg());}let handles=if extra.is_empty(){None}else{Some(extra)};let result=unsafe{MsgWaitForMultipleObjectsEx(handles,delay.map(ms).unwrap_or(INFINITE),QS_ALLINPUT,MWMO_INPUTAVAILABLE)};Self::result(result.0,false,extra.len())}
}
impl Drop for Scheduler{fn drop(&mut self){self.disarm();let _=unsafe{CloseHandle(self.timer)};}}
pub fn drain_messages(limit:usize,dialog:Option<HWND>)->bool{let mut msg=MSG::default();for _ in 0..limit{if !unsafe{PeekMessageW(&mut msg,HWND::default(),0,0,PM_REMOVE)}.as_bool(){break;}if msg.message==WM_QUIT{return true;}if let Some(w)=dialog{if unsafe{IsDialogMessageW(w,&msg)}.as_bool(){continue;}}unsafe{let _=TranslateMessage(&msg);let _=DispatchMessageW(&msg);}}false}
}
#[cfg(windows)]pub use win::{Scheduler,drain_messages};
#[cfg(test)]mod tests{use super::*;#[test]fn unique_ids(){let mut ids=[MSG_TRAY,MSG_REPAIR,MSG_BAKE,MSG_UPDATE,MSG_VOLUME,MSG_DEVICE,MSG_MUTE,MSG_SETTINGS];ids.sort();assert!(ids.windows(2).all(|w|w[0]!=w[1]));assert!(ids.iter().all(|&id|id>=0x8000&&id<=0xbfff));}}
