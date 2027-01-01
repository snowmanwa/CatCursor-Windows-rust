//! Native opt-in Windows integrations only. No hooks, text/keyboard reading,
//! simulated clicks, cursor replacement, or capture promises outside WDA.
use crate::{config::Settings,host::{self,H}};
use std::ptr::{null,null_mut};
pub const PAUSE_HOTKEY_ID:usize=0x4350;
const MODS:u32=0x4000|0x0001|0x0002;const VK_P:u32=0x50;
const WDA_NONE:u32=0;const WDA_EXCLUDEFROMCAPTURE:u32=0x11;
#[repr(C)]struct OsVersion{size:u32,major:u32,minor:u32,build:u32,platform:u32,csd:[u16;128]}
#[link(name="ntdll")]extern "system"{fn RtlGetVersion(v:*mut OsVersion)->i32;}
#[link(name="user32")]extern "system"{
 fn RegisterHotKey(w:H,id:i32,mods:u32,key:u32)->i32;
 fn UnregisterHotKey(w:H,id:i32)->i32;
 fn SetWindowDisplayAffinity(w:H,affinity:u32)->i32;
 fn GetWindowDisplayAffinity(w:H,affinity:*mut u32)->i32;
 fn GetWindowThreadProcessId(w:H,pid:*mut u32)->u32;
 fn GetAncestor(w:H,flags:u32)->H;
}
#[link(name="kernel32")]extern "system"{fn GetCurrentProcessId()->u32;}
fn supports_exclusion()->bool{unsafe{let mut v=OsVersion{size:std::mem::size_of::<OsVersion>()as u32,major:0,minor:0,build:0,platform:0,csd:[0;128]};RtlGetVersion(&mut v)>=0&&(v.major>10||(v.major==10&&v.build>=19041))}}
pub fn is_pause_hotkey(wp:usize,lp:isize)->bool{wp==PAUSE_HOTKEY_ID&&((lp as u32)>>16)==VK_P&&(lp as u32&0x3fff)==(MODS&0x3fff)}
#[derive(Default)]pub struct NativeExtras{window:H,hotkey:bool,capture:bool}
impl NativeExtras{
 pub fn new(window:H)->Self{Self{window,hotkey:false,capture:false}}
 pub fn pause_hotkey_registered(&self)->bool{self.hotkey}
 fn set_hotkey(&mut self,want:bool)->Result<(),String>{if self.hotkey==want{return Ok(())}
  if self.window.is_null(){return Err("Missing hotkey host window".into())}
  let ok=unsafe{if want{RegisterHotKey(self.window,PAUSE_HOTKEY_ID as i32,MODS,VK_P)}else{UnregisterHotKey(self.window,PAUSE_HOTKEY_ID as i32)}};
  if ok==0{return Err(host::err(if want{"Ctrl+Alt+P registration (possibly occupied)"}else{"Unregister Ctrl+Alt+P"}))}
  self.hotkey=want;Ok(())
 }
 fn affinity(w:H)->Result<u32,String>{unsafe{
  let mut pid=0;let mut v=0;
  if w.is_null()||GetWindowThreadProcessId(w,&mut pid)==0||pid!=GetCurrentProcessId()||GetAncestor(w,2)!=w{return Err("Capture exclusion target must be our own top-level overlay".into())}
  if GetWindowDisplayAffinity(w,&mut v)==0{return Err(host::err("GetWindowDisplayAffinity"))}Ok(v)
 }}
 fn set_affinity(w:H,value:u32)->Result<(),String>{if Self::affinity(w)?==value{return Ok(())}
  if unsafe{SetWindowDisplayAffinity(w,value)}==0{return Err(host::err("SetWindowDisplayAffinity"))}
  if Self::affinity(w)?!=value{return Err("Capture affinity readback differs".into())}Ok(())
 }
 /// Apply only the application's designated pet/prop/decoration windows.
 /// Preflight readbacks precede mutation; rollback every attempted window on
 /// failure, verify restoration, and report instead of pretending protection.
 fn set_capture(&mut self,want:bool,windows:&[H])->Result<(),String>{
  if self.capture==want{return Ok(())}
  if want&&!supports_exclusion(){return Err("Capture exclusion needs Windows 10 2004 or newer".into())}
  let values=windows.iter().map(|w|Self::affinity(*w)).collect::<Result<Vec<_>,_>>()?;
  let target=if want{WDA_EXCLUDEFROMCAPTURE}else{WDA_NONE};
  for(i,w)in windows.iter().enumerate(){if let Err(e)=Self::set_affinity(*w,target){
    let mut failed=false;for j in 0..=i{failed|=Self::set_affinity(windows[j],values[j]).is_err();}
    if failed{return Err(format!("{e}; capture exclusion rollback could not be verified"))}
    return Err(e)
  }}
  self.capture=want;Ok(())
 }
 /// A newly created optional decoration is excluded before it becomes visible.
 pub fn prepare_decoration(&self,w:H)->Result<(),String>{
  if self.capture{Self::set_affinity(w,WDA_EXCLUDEFROMCAPTURE)}else{Ok(())}
 }
 /// Actual success or the still-effective previous value is reflected in the
 /// Settings ACK, never an optimistic checkbox. Other options are untouched.
 pub fn reconcile(&mut self,s:&mut Settings,windows:&[H])->Vec<String>{
  let mut errors=vec![];
  if let Err(e)=self.set_hotkey(s.pause_hotkey){s.pause_hotkey=self.hotkey;errors.push(e);}
  if let Err(e)=self.set_capture(s.hide_capture,windows){s.hide_capture=self.capture;errors.push(e);}
  errors
 }
 pub fn shutdown(&mut self){let _=self.set_hotkey(false);}
}
impl Drop for NativeExtras{fn drop(&mut self){self.shutdown();}}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn exact_hotkey_contract(){assert!(is_pause_hotkey(PAUSE_HOTKEY_ID,((VK_P<<16)|3)as isize));assert!(!is_pause_hotkey(0,((VK_P<<16)|3)as isize));assert!(!is_pause_hotkey(PAUSE_HOTKEY_ID,((VK_P<<16)|2)as isize));}
 #[test]fn actual_registration_failure_does_not_claim_enabled(){
  // A hidden/null HWND cannot establish a product host registration.
  let mut s=Settings::default();s.pause_hotkey=true;s.hide_capture=true;let mut w=NativeExtras::new(null_mut());
  let errors=w.reconcile(&mut s,&[null_mut()]);assert_eq!(errors.len(),2);assert!(!s.pause_hotkey&&!s.hide_capture);assert!(!w.pause_hotkey_registered());
 }
}
