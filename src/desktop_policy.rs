//! Local-only fullscreen quiet policy and monitor-derived animation cap.
//! Original 1.6: libook/CatCursor-Windows@7b6ddb85/src/auto_quiet.cpp, main.cpp.
//! No window names/content retained, no network, no injection; only foreground state/geometry.
pub use crate::config::RateMode;
pub const QUIET_POLL:f64=0.3;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Foreground{Own,Fullscreen,Other}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]#[repr(C)]pub struct Rect{pub left:i32,pub top:i32,pub right:i32,pub bottom:i32}
#[derive(Clone,Copy,Debug,Default)]pub struct FullscreenFacts{pub valid:bool,pub visible:bool,pub iconic:bool,pub own:bool,pub shell:bool,pub cloaked:bool,pub caption:bool,pub maximized:bool,pub bounds:Rect,pub monitor:Rect}
pub fn covers_monitor(r:Rect,m:Rect)->bool{r.right>r.left&&r.bottom>r.top&&m.right>m.left&&m.bottom>m.top&&i64::from(r.left)<=i64::from(m.left)+2&&i64::from(r.top)<=i64::from(m.top)+2&&i64::from(r.right)>=i64::from(m.right)-2&&i64::from(r.bottom)>=i64::from(m.bottom)-2}
pub fn is_fullscreen_window(f:FullscreenFacts)->bool{f.valid&&f.visible&&!f.iconic&&!f.own&&!f.shell&&!f.cloaked&&!(f.caption&&f.maximized)&&covers_monitor(f.bounds,f.monitor)}
/// Some(true) enter; Some(false) leave. Manual pause and own UI never cause false wake.
pub fn quiet_transition(quiet:bool,paused:bool,enabled:bool,fg:Foreground)->Option<bool>{if !enabled{return quiet.then_some(false)}if fg==Foreground::Own{return None}if quiet{(fg!=Foreground::Fullscreen).then_some(false)}else{(!paused&&fg==Foreground::Fullscreen).then_some(true)}}
pub fn normalize_refresh(hz:u32)->u32{if !(24..=500).contains(&hz){60}else if (55..=65).contains(&hz){60}else{hz.clamp(30,120)}}
pub fn effective_hz(rate:RateMode,display_hz:u32,high_res:bool)->u32{match rate{RateMode::Fps30=>30,RateMode::Fps60=>60,RateMode::Auto=>if high_res{normalize_refresh(display_hz)}else{60}}}
/// Upstream slot-based scheduling. Skip missed slots; never replay missed frames.
pub fn advance_deadline(slot:f64,interval:f64,period:f64,now_after:f64)->f64{let step=interval.max(period);let mut next=slot+step;if next<=now_after+0.0005{let missed=((now_after-next)/step).floor()+1.;next+=missed*step;}next}
// Outside Auto mode the App uses effective_hz unmodified. In Auto, prefer
// the native monitor cap and only step down if actual rendering repeatedly
// consumes a whole slot. Scheduler lateness by itself is not render pressure.
// The integer divisor ladder approximates whole-refresh cadence (120→60→40→30).
// Recovery uses the *next faster* slot budget, with hysteresis. No clocks,
// sleeps, allocations, motion/asset reads or OS calls in this controller.
#[derive(Clone,Copy,Debug)]
pub struct AutoPacer{base:u32,divisor:u32,over:u8,under:u8,down:u64,up:u64}
impl Default for AutoPacer{fn default()->Self{Self{base:60,divisor:1,over:0,under:0,down:0,up:0}}}
impl AutoPacer{
 const DOWN_STREAK:u8=8;
 const UP_STREAK:u8=48;
 pub fn cap(&self,base:u32)->u32{
  let base=base.clamp(30,120);
  if base!=self.base{base}else{(base/self.divisor.max(1)).max(30)}
 }
 pub fn reset(&mut self,base:u32){
  self.base=base.clamp(30,120);self.divisor=1;self.over=0;self.under=0;
 }
 pub fn sync_base(&mut self,base:u32){
  if self.base!=base.clamp(30,120){self.reset(base);}
 }
 pub fn adjustments(&self)->(u64,u64){(self.down,self.up)}
 pub fn observe(&mut self,base:u32,cost:f64,missed_slot:bool,active:bool)->u32{
  self.sync_base(base);
  if !active{self.reset(base);return self.cap(base)}
  let current=self.cap(base);
  if !cost.is_finite()||cost<0.{self.over=0;self.under=0;return current}
  let budget=1./f64::from(current);
  // Same 0.5 ms guard as advance_deadline. Require BOTH actual missed
  // scheduling slot and sustained native rendering cost, not timer jitter.
  if current>30&&missed_slot&&cost>=budget-0.0005{
   self.over=self.over.saturating_add(1);self.under=0;
   if self.over>=Self::DOWN_STREAK{
    self.divisor=self.divisor.saturating_add(1);
    self.over=0;self.down=self.down.saturating_add(1);
   }
   return self.cap(base)
  }
  self.over=0;
  if self.divisor>1{
   let faster=(self.base/(self.divisor-1)).max(30);
   // Require sufficient margin to render at the next higher rate. A short
   // stall or a single cold frame cannot keep the mode lowered permanently.
   if cost<=1./f64::from(faster)-0.00075{
    self.under=self.under.saturating_add(1);
    if self.under>=Self::UP_STREAK{
     self.divisor-=1;self.under=0;self.up=self.up.saturating_add(1);
    }
   }else{self.under=0;}
  }else{self.under=0;}
  self.cap(base)
 }
}

// Measurements of real active render-start intervals, not theoretical
// target Hz. One rolling two-second window for both P95 and worst. At most
// 256 entries cover the 120 Hz maximum, no heap allocation per frame.
// Intentionally slow rest, sleep, pause, monitor changes and wake clear it.
const TIMING_CAPACITY:usize=256;
const TIMING_WINDOW:f64=2.;
#[derive(Clone,Copy,Default)]struct TimingSample{at:f64,gap_ms:f64}
pub struct FrameTiming{samples:[TimingSample;TIMING_CAPACITY],next:usize,len:usize,last:Option<f64>}
impl Default for FrameTiming{
 fn default()->Self{Self{samples:[TimingSample::default();TIMING_CAPACITY],next:0,len:0,last:None}}
}
impl FrameTiming{
 pub fn clear(&mut self){self.next=0;self.len=0;self.last=None;}
 pub fn note(&mut self,now:f64,active:bool){
  if !active||!now.is_finite(){self.clear();return}
  let Some(previous)=self.last.replace(now)else{return};
  let gap=now-previous;
  if !gap.is_finite()||gap<=0.{self.clear();self.last=Some(now);return}
  self.samples[self.next]=TimingSample{at:now,gap_ms:gap*1000.};
  self.next=(self.next+1)%TIMING_CAPACITY;
  self.len=(self.len+1).min(TIMING_CAPACITY);
 }
 pub fn snapshot(&self,now:f64)->Option<(f64,f64)>{
  if !now.is_finite(){return None}
  let mut values=[0.;TIMING_CAPACITY];let mut n=0usize;
  for sample in &self.samples[..self.len]{
   if sample.at<=now&&now-sample.at<=TIMING_WINDOW{
    values[n]=sample.gap_ms;n+=1;
   }
  }
  // Avoid displaying an isolated sample as a meaningful percentile.
  if n<3{return None}
  values[..n].sort_unstable_by(f64::total_cmp);
  let rank=((95*n+99)/100).max(1)-1;Some((values[rank],values[n-1]))
 }
}

// Render slots and maintenance are independent. Maintenance-only wakes use
// ordinary message waits; a static pose does not need a high-resolution timer.
pub fn plan_wait(now:f64,render:Option<f64>,maintenance:&[Option<f64>])->(bool,Option<std::time::Duration>){
 let render=render.filter(|d|d.is_finite());
 let maintenance=maintenance.iter().flatten().copied().filter(|d|d.is_finite()).min_by(f64::total_cmp);
 let delay=|d:f64|std::time::Duration::from_secs_f64((d-now).max(0.));
 match(render,maintenance){
  // Win32 ordinary timeout granularity can be ~15.6 ms. A maintenance
  // deadline close to an animation slot also needs the precise timer so
  // it cannot cause the upcoming display slot to be skipped.
  (Some(r),Some(m)) if m<r&&r-m<=0.020=> (true,Some(delay(m))),
  (Some(r),Some(m)) if m<r=> (false,Some(delay(m))),
  (Some(r),_)=> (true,Some(delay(r))),
  (None,Some(m))=> (false,Some(delay(m))),
  (None,None)=> (false,None),
 }
}
// Infinity is the already-reclaimed sentinel, distinct from an active
// deadline. Keep the original deadline through sub-threshold jitter.
pub fn settled_reclaim_deadline(previous:Option<f64>,now:f64,reloaded:bool)->Option<f64>{
 if previous.is_none()||(reloaded&&previous==Some(f64::INFINITY)){Some(now+30.)}else{previous}
}
#[cfg(windows)]mod win{
 use super::*;use crate::host::{H,Point};use std::{mem::size_of,ptr::null_mut};
 use windows::Win32::Graphics::Gdi::DEVMODEW;
 #[repr(C)]struct MonitorInfoEx{size:u32,monitor:Rect,work:Rect,flags:u32,device:[u16;32]}
 #[link(name="user32")]extern "system"{fn GetForegroundWindow()->H;fn IsWindow(w:H)->i32;fn IsIconic(w:H)->i32;fn IsWindowVisible(w:H)->i32;fn IsZoomed(w:H)->i32;fn GetAncestor(w:H,flags:u32)->H;fn GetShellWindow()->H;fn GetDesktopWindow()->H;fn GetWindowThreadProcessId(w:H,id:*mut u32)->u32;fn GetClassNameW(w:H,name:*mut u16,max:i32)->i32;fn GetWindowLongPtrW(w:H,index:i32)->isize;fn GetWindowRect(w:H,r:*mut Rect)->i32;fn MonitorFromWindow(w:H,flags:u32)->H;fn MonitorFromPoint(p:Point,flags:u32)->H;fn GetMonitorInfoW(m:H,info:*mut MonitorInfoEx)->i32;fn EnumDisplaySettingsExW(device:*const u16,mode:u32,dev:*mut DEVMODEW,flags:u32)->i32;}
 #[link(name="dwmapi")]extern "system"{fn DwmGetWindowAttribute(w:H,attribute:u32,out:H,bytes:u32)->i32;}
 #[link(name="shell32")]extern "system"{fn SHQueryUserNotificationState(state:*mut i32)->i32;}
 #[link(name="kernel32")]extern "system"{fn GetCurrentProcessId()->u32;}
 fn monitor_info(m:H)->Option<MonitorInfoEx>{if m.is_null(){return None}let mut i=MonitorInfoEx{size:size_of::<MonitorInfoEx>() as u32,monitor:Rect::default(),work:Rect::default(),flags:0,device:[0;32]};(unsafe{GetMonitorInfoW(m,&mut i)}!=0).then_some(i)}
 pub fn monitor_at(p:(i32,i32))->usize{unsafe{MonitorFromPoint(Point{x:p.0,y:p.1},2) as usize}}
 pub fn query_monitor_hz(key:usize)->u32{let m=if key!=0{key}else{crate::host::cursor_pos().map(monitor_at).unwrap_or(0)};let Some(i)=monitor_info(m as H)else{return 60};let mut d=DEVMODEW::default();d.dmSize=size_of::<DEVMODEW>() as u16;
  if unsafe{EnumDisplaySettingsExW(i.device.as_ptr(),u32::MAX,&mut d,0)}==0{return 60}normalize_refresh(if d.dmFields.0&0x0040_0000!=0{d.dmDisplayFrequency}else{0})}
 unsafe fn pid(w:H)->u32{let mut id=0;GetWindowThreadProcessId(w,&mut id);id}
 pub fn observe_foreground()->Foreground{unsafe{let h=GetForegroundWindow();if !h.is_null()&&pid(h)==GetCurrentProcessId(){return Foreground::Own}let mut qns=5i32;if SHQueryUserNotificationState(&mut qns)>=0&&qns==3{return Foreground::Fullscreen}if h.is_null()||IsWindow(h)==0||IsIconic(h)!=0||IsWindowVisible(h)==0{return Foreground::Other}let root=GetAncestor(h,2);let w=if root.is_null(){h}else{root};let owner=pid(w);if owner==GetCurrentProcessId(){return Foreground::Own}if owner==0{return Foreground::Other}let mut name=[0u16;64];let n=GetClassNameW(w,name.as_mut_ptr(),64).max(0) as usize;let shell=w==GetShellWindow()||w==GetDesktopWindow()||["Progman","WorkerW","Shell_TrayWnd","Shell_SecondaryTrayWnd"].iter().any(|s|s.encode_utf16().eq(name[..n.min(64)].iter().copied()));
  let mut cloaked=0i32;let cloak=DwmGetWindowAttribute(w,14,(&mut cloaked as *mut i32).cast(),4)>=0&&cloaked!=0;let style=GetWindowLongPtrW(w,-16);let mut r=Rect::default();if DwmGetWindowAttribute(w,9,(&mut r as *mut Rect).cast(),size_of::<Rect>() as u32)<0&&GetWindowRect(w,&mut r)==0{return Foreground::Other}let Some(m)=monitor_info(MonitorFromWindow(w,2))else{return Foreground::Other};
  let f=FullscreenFacts{valid:true,visible:true,iconic:false,own:false,shell,cloaked:cloak,caption:style&0x00c0_0000==0x00c0_0000,maximized:IsZoomed(w)!=0,bounds:r,monitor:m.monitor};if is_fullscreen_window(f){Foreground::Fullscreen}else{Foreground::Other}
 }}
}
#[cfg(windows)]pub use win::{monitor_at,query_monitor_hz,observe_foreground};
#[cfg(test)]mod tests{use super::*;fn rect(l:i32,t:i32,r:i32,b:i32)->Rect{Rect{left:l,top:t,right:r,bottom:b}}
 #[test]fn fullscreen_geometry(){let f=FullscreenFacts{valid:true,visible:true,bounds:rect(-1920,0,0,1080),monitor:rect(-1920,0,0,1080),..Default::default()};assert!(is_fullscreen_window(f));assert!(is_fullscreen_window(FullscreenFacts{bounds:rect(-1918,2,-2,1078),..f}));for x in [FullscreenFacts{caption:true,maximized:true,..f},FullscreenFacts{cloaked:true,..f},FullscreenFacts{own:true,..f},FullscreenFacts{shell:true,..f},FullscreenFacts{iconic:true,..f},FullscreenFacts{visible:false,..f},FullscreenFacts{bounds:rect(-1850,0,0,1080),..f}]{assert!(!is_fullscreen_window(x));}}
 #[test]fn manual_pause_is_independent(){assert_eq!(quiet_transition(false,false,true,Foreground::Fullscreen),Some(true));assert_eq!(quiet_transition(false,true,true,Foreground::Fullscreen),None);assert_eq!(quiet_transition(true,true,true,Foreground::Fullscreen),None);assert_eq!(quiet_transition(true,true,true,Foreground::Other),Some(false));assert_eq!(quiet_transition(true,false,true,Foreground::Own),None);assert_eq!(quiet_transition(true,true,false,Foreground::Own),Some(false));}
 #[test]fn mode_and_timer_cap(){for(raw,expected)in[(0,60),(23,60),(24,30),(59,60),(61,60),(75,75),(144,120),(240,120),(501,60)]{assert_eq!(normalize_refresh(raw),expected);assert_eq!(effective_hz(RateMode::Auto,raw,true),expected);}assert_eq!(effective_hz(RateMode::Auto,240,false),60);assert_eq!(effective_hz(RateMode::Fps60,240,true),60);assert_eq!(effective_hz(RateMode::Fps30,240,true),30);}
 #[test]fn adaptive_auto_stays_at_display_without_real_sustained_overrun(){
  let mut p=AutoPacer::default();p.reset(120);
  for _ in 0..200{assert_eq!(p.observe(120,0.002,true,true),120);}// missed by scheduler only
  assert_eq!(p.observe(120,0.020,true,true),120);
  for _ in 0..200{assert_eq!(p.observe(120,0.004,false,true),120);}
  for _ in 0..7{assert_eq!(p.observe(120,0.010,true,true),120);}
  assert_eq!(p.observe(120,0.010,true,true),60);
  assert_eq!(p.adjustments(),(1,0));
  for _ in 0..100{assert_eq!(p.observe(120,0.010,false,true),60);}
  for _ in 0..47{assert_eq!(p.observe(120,0.005,false,true),60);}
  assert_eq!(p.observe(120,0.005,false,true),120);
  assert_eq!(p.adjustments(),(1,1));
 }
 #[test]fn adaptive_divisor_floor_recovery_and_actual_idle_reset(){
  let mut p=AutoPacer::default();p.reset(120);
  for (before,after,cost) in [(120,60,0.011),(60,40,0.019),(40,30,0.029)]{
   for _ in 0..7{assert_eq!(p.observe(120,cost,true,true),before);}
   assert_eq!(p.observe(120,cost,true,true),after);
  }
  for _ in 0..100{assert_eq!(p.observe(120,0.040,true,true),30);}
  for next in [40,60,120]{for _ in 0..48{p.observe(120,0.002,false,true);}assert_eq!(p.cap(120),next);}
  p.reset(75);for _ in 0..8{p.observe(75,0.016,true,true);}
  assert_eq!(p.cap(75),37);assert_eq!(p.observe(75,0.1,true,false),75);
  p.reset(120);for _ in 0..8{p.observe(120,0.011,true,true);}
  assert_eq!(p.cap(120),60);p.sync_base(90);assert_eq!(p.cap(90),90);
  assert_eq!(effective_hz(RateMode::Fps30,240,true),30);assert_eq!(effective_hz(RateMode::Fps60,240,true),60);
 }
 #[test]fn adaptive_intervals_reject_invalid_single_stalls_and_do_not_count_rest(){
  let mut p=AutoPacer::default();p.reset(60);
  for _ in 0..7{p.observe(60,0.018,true,true);}
  for v in [f64::NAN,f64::INFINITY,-1.]{assert_eq!(p.observe(60,v,true,true),60);}
  for _ in 0..7{assert_eq!(p.observe(60,0.018,true,true),60);}
  assert_eq!(p.observe(60,0.018,true,true),30);
  assert_eq!(p.observe(60,0.300,true,false),60);
 }
 #[test]fn actual_timing_window_percentile_and_rest_boundary(){
  let mut t=FrameTiming::default();assert!(t.snapshot(0.).is_none());
  let mut now=1.;t.note(now,true);
  for i in 0..100{now+=if i==97{0.040}else{0.010};t.note(now,true);}
  let(p95,worst)=t.snapshot(now).unwrap();assert!((p95-10.).abs()<1e-6);assert!((worst-40.).abs()<1e-6);
  // Remove the earlier stall by filling a new real window.
  for _ in 0..300{now+=0.010;t.note(now,true);}
  let(p95,worst)=t.snapshot(now).unwrap();assert!((p95-10.).abs()<1e-6);assert!((worst-10.).abs()<1e-6);
  assert!(t.snapshot(now+3.).is_none());t.note(now+3.,false);assert!(t.snapshot(now+3.).is_none());
  now+=10.;t.note(now,true);t.note(now+0.01,true);assert!(t.snapshot(now+0.01).is_none());
  t.note(now+0.02,true);t.note(now+0.03,true);let(p95,worst)=t.snapshot(now+0.03).unwrap();assert!((p95-10.).abs()<1e-6);assert!((worst-10.).abs()<1e-6);
 }
 #[test]fn maintenance_waits_do_not_inherit_long_render_deadline(){
  use std::time::Duration;
  let ms=Duration::from_millis;
  assert_eq!(plan_wait(10.,Some(18.),&[Some(10.25),Some(10.5)]),(false,Some(ms(250))));
  assert_eq!(plan_wait(10.,Some(10.125),&[Some(10.25)]),(true,Some(ms(125))));
  assert_eq!(plan_wait(10.,Some(10.125),&[Some(10.109375)]),(true,Some(Duration::from_secs_f64(0.109375))));
  assert_eq!(plan_wait(10.,None,&[None,Some(f64::INFINITY)]),(false,None));
  assert_eq!(plan_wait(10.,None,&[Some(9.)]),(false,Some(Duration::ZERO)));
 }
 #[test]fn sleep_reclaim_is_not_postponed_by_jitter(){
  let first=settled_reclaim_deadline(None,1.,true);assert_eq!(first,Some(31.));
  assert_eq!(settled_reclaim_deadline(first,25.,true),first);
  assert_eq!(settled_reclaim_deadline(Some(f64::INFINITY),35.,false),Some(f64::INFINITY));
  assert_eq!(settled_reclaim_deadline(Some(f64::INFINITY),35.,true),Some(65.));
 }
 #[test]fn deadlines_skip_slow_frames(){assert!((advance_deadline(1.,1./60.,1./10.,1.005)-1.1).abs()<1e-9);let n=advance_deadline(1.,1./120.,1./120.,1.042);assert!(n>1.042&&n<1.052);assert!((advance_deadline(1.,1./30.,1./120.,1.002)-(1.+1./30.)).abs()<1e-9);}
}
