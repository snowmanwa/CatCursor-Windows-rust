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
// The production desktop has zero or one extra wait handle (cursor guard).
// Keep that ordered list on the stack; unusual callers with two or more
// handles preserve the former vector path, never truncate or reorder it.
#[inline]
fn with_wait_handles<T>(timer:HANDLE,extra:&[HANDLE],f:impl FnOnce(&[HANDLE])->T)->T{
 match extra{
  []=>f(std::slice::from_ref(&timer)),
  [one]=>f(&[timer,*one]),
  _=>{let handles:Vec<HANDLE>=std::iter::once(timer).chain(extra.iter().copied()).collect();f(&handles)}
 }
}
pub struct Scheduler{timer:HANDLE,armed:bool,high_res:bool}
impl Scheduler{
pub fn new()->Result<Self>{let high=unsafe{CreateWaitableTimerExW(None,PCWSTR::null(),CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,TIMER_ALL_ACCESS.0)};let high_res=high.is_ok();let timer=high.or_else(|_|unsafe{CreateWaitableTimerW(None,false,PCWSTR::null())})?;Ok(Self{timer,armed:false,high_res})}
pub fn high_resolution(&self)->bool{self.high_res}
pub fn disarm(&mut self){if self.armed{let _=unsafe{CancelWaitableTimer(self.timer)};self.armed=false;}}
fn result(result:u32,has_timer:bool,n:usize)->Result<Wake>{if result==WAIT_FAILED.0{return Err(Error::from_win32());}if result==WAIT_TIMEOUT.0{return Ok(Wake::Deadline);}let idx=result.checked_sub(WAIT_OBJECT_0.0).ok_or_else(bad_wait)? as usize;let offset=has_timer as usize;if has_timer&&idx==0{return Ok(Wake::Deadline);}if idx>=offset&&idx<n+offset{return Ok(Wake::External(idx-offset));}if idx==n+offset{return Ok(Wake::Message);}Err(bad_wait())}
pub fn wait(&mut self,delay:Option<Duration>,extra:&[HANDLE])->Result<Wake>{let Some(delay)=delay else{return self.wait_idle(None,extra);};if extra.len()>62{return Err(bad_arg());}if delay.is_zero(){self.disarm();return Ok(Wake::Deadline);}let ticks=delay.as_nanos().saturating_add(99)/100;let due=-(ticks.max(1).min(i64::MAX as u128)as i64);unsafe{SetWaitableTimer(self.timer,&due,0,None,None,false)}?;self.armed=true;let result=with_wait_handles(self.timer,extra,|handles|unsafe{MsgWaitForMultipleObjectsEx(Some(handles),INFINITE,QS_ALLINPUT,MWMO_INPUTAVAILABLE)});if result==WAIT_OBJECT_0{self.armed=false;}Self::result(result.0,true,extra.len())}
pub fn wait_idle(&mut self,delay:Option<Duration>,extra:&[HANDLE])->Result<Wake>{self.disarm();if extra.len()>63{return Err(bad_arg());}let handles=if extra.is_empty(){None}else{Some(extra)};let result=unsafe{MsgWaitForMultipleObjectsEx(handles,delay.map(ms).unwrap_or(INFINITE),QS_ALLINPUT,MWMO_INPUTAVAILABLE)};Self::result(result.0,false,extra.len())}
}
impl Drop for Scheduler{fn drop(&mut self){self.disarm();let _=unsafe{CloseHandle(self.timer)};}}
#[cfg(test)]
mod wait_tests{
 use super::*;
 use windows::Win32::System::Threading::CreateEventW;
 #[test]
 fn small_wait_lists_preserve_count_order_and_fallback(){
    let h=|i:usize|HANDLE(i as *mut core::ffi::c_void);
    for n in [0,1,2,62]{
      let extra=(0..n).map(|i|h(i+2)).collect::<Vec<_>>();
      with_wait_handles(h(1),&extra,|actual|{
        assert_eq!(actual.len(),n+1);assert_eq!(actual[0],h(1));assert_eq!(&actual[1..],extra.as_slice());
      });
    }
    println!("wait_list lengths=1,2,3,63 ordered fallback=2/62 extras");
 }
 #[test]
 fn native_wait_preserves_deadline_and_external_indices(){
    let mut scheduler=Scheduler::new().unwrap();
    assert!(!drain_messages(64,None));
    let delay=Some(Duration::from_secs(2));
    let a=unsafe{CreateEventW(None,true,false,PCWSTR::null())}.unwrap();
    let b=unsafe{CreateEventW(None,true,true,PCWSTR::null())}.unwrap();
    // One and two extra handles exercise common stack and fallback paths;
    // active and idle wait result interpretation is unchanged.
    assert_eq!(scheduler.wait(delay,&[b]).unwrap(),Wake::External(0));
    assert_eq!(scheduler.wait(delay,&[a,b]).unwrap(),Wake::External(1));
    assert_eq!(scheduler.wait_idle(delay,&[a,b]).unwrap(),Wake::External(1));
    assert_eq!(scheduler.wait(Some(Duration::ZERO),&[]).unwrap(),Wake::Deadline);
    assert_eq!(scheduler.wait(Some(Duration::from_millis(2)),&[]).unwrap(),Wake::Deadline);
    assert!(scheduler.wait(delay,&[a;63]).is_err());
    // Create the queue before posting a thread message, then verify a
    // future deadline does not block message delivery.
    let mut msg=MSG::default();
    unsafe{
      let _=PeekMessageW(&mut msg,HWND::default(),0,0,PM_NOREMOVE);
      let thread=windows::Win32::System::Threading::GetCurrentThreadId();
      PostThreadMessageW(thread,WM_APP+0x123,windows::Win32::Foundation::WPARAM(0),windows::Win32::Foundation::LPARAM(0)).unwrap();
    }
    assert_eq!(scheduler.wait(delay,&[]).unwrap(),Wake::Message);
    assert!(unsafe{PeekMessageW(&mut msg,HWND::default(),WM_APP+0x123,WM_APP+0x123,PM_REMOVE)}.as_bool());
    unsafe{CloseHandle(a).unwrap();CloseHandle(b).unwrap();}
    println!("native_wait external0,external1,idle external1,zero deadline,armed deadline,63-extra rejection,message wake");
 }
 #[test]
 #[ignore="native handle-list microbenchmark; run alone on a disposable Windows runner"]
 fn native_wait_list_microbenchmark(){
    use std::{hint::black_box,time::Instant};
    const N:usize=1_000_000;
    let timer=HANDLE(1usize as *mut core::ffi::c_void);let guard=HANDLE(2usize as *mut core::ffi::c_void);
    // Only measure the isolated list-preparation work; the real native
    // MsgWaitForMultipleObjectsEx result contract is tested above.
    for extra in [&[][..],&[guard][..]]{
      let measure=|stack:bool|{
        let start=Instant::now();for _ in 0..N{
          let extra=black_box(extra);
          if stack{with_wait_handles(timer,extra,|handles|{black_box(handles);});}
          else{let handles:Vec<HANDLE>=std::iter::once(timer).chain(extra.iter().copied()).collect();black_box(handles.as_slice());}
        }start.elapsed().as_secs_f64()*1e6
      };
      black_box(measure(false));black_box(measure(true));
      let(mut old,mut new)=(Vec::new(),Vec::new());
      for i in 0..8{
        let(a,b)=if i%2==0{(measure(false),measure(true))}else{let b=measure(true);(measure(false),b)};
        println!("native_wait_list extras={} pair={} eager_us={a:.3} stack_us={b:.3} preparations_per_path={N}",extra.len(),i+1);old.push(a);new.push(b);
      }
      old.sort_by(f64::total_cmp);new.sort_by(f64::total_cmp);let(a,b)=((old[3]+old[4])*0.5,(new[3]+new[4])*0.5);
      println!("native_wait_list extras={} median_eager_us={a:.3} median_stack_us={b:.3} preparations_per_variant={}",extra.len(),N*8);
      assert!(b<a,"no observable stack list microbenchmark improvement");
    }
 }
}
pub fn drain_messages(limit:usize,dialog:Option<HWND>)->bool{let mut msg=MSG::default();for _ in 0..limit{if !unsafe{PeekMessageW(&mut msg,HWND::default(),0,0,PM_REMOVE)}.as_bool(){break;}if msg.message==WM_QUIT{return true;}if let Some(w)=dialog{if unsafe{IsDialogMessageW(w,&msg)}.as_bool(){continue;}}unsafe{let _=TranslateMessage(&msg);let _=DispatchMessageW(&msg);}}false}
}
#[cfg(windows)]pub use win::{Scheduler,drain_messages};
#[cfg(test)]mod tests{use super::*;#[test]fn unique_ids(){let mut ids=[MSG_TRAY,MSG_REPAIR,MSG_BAKE,MSG_UPDATE,MSG_VOLUME,MSG_DEVICE,MSG_MUTE,MSG_SETTINGS];ids.sort();assert!(ids.windows(2).all(|w|w[0]!=w[1]));assert!(ids.iter().all(|&id|id>=0x8000&&id<=0xbfff));}}
