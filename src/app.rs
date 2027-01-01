//! Native Rust application entry point, UI-thread state, event dispatch and timing.
//! Native Rust runtime; original numerical rig and native Direct2D renderer.
use crate::{config::{Settings,PointerMode,RateMode,COAT_ZH,COAT_EN,COAT_COUNT},desktop_policy::{self,QUIET_POLL},cursor::{Cursor,Dot,Single},pet::{Pet,BakeStatus},audio_native::Volume,host::{self,Event,H},input::{InputState,InputAction,InputEffects,InputEvent},pump::{Scheduler,Wake,drain_messages},settings_ui::SettingAction,modern_settings::{self,SettingsWindow as SettingsDialog}};
use std::{ptr::null_mut,time::Duration,io::Write};
use windows::Win32::Foundation::{HWND,HINSTANCE,WPARAM,LPARAM,HANDLE};
#[link(name="ole32")] extern "system"{fn CoInitializeEx(res:H,flags:u32)->i32;fn CoUninitialize();}
struct Com;impl Com{fn new()->Result<Self,String>{let h=unsafe{CoInitializeEx(null_mut(),2)};if h<0{Err(format!("COM initialization failed: 0x{:08x}",h as u32))}else{Ok(Self)}}}impl Drop for Com{fn drop(&mut self){unsafe{CoUninitialize();}}}
use crate::installation::startup_state;
#[link(name="user32")] extern "system"{fn GetSystemMetrics(index:i32)->i32;fn GetDoubleClickTime()->u32;}
fn primary_swap()->bool{unsafe{GetSystemMetrics(23)!=0}}
fn double_click_seconds()->f64{f64::from(unsafe{GetDoubleClickTime()})/1000.}
#[derive(Clone,Copy,PartialEq,Eq)] enum Mode{Normal,Bench,Baked,Idle,Sleep,Fps30,Auto}
impl Mode{fn benchmark(self)->bool{self!=Self::Normal}}
#[derive(Default)] struct SleepProbe{sleep_first:Option<f64>,wake_trigger:Option<f64>,wake_first_ms:Option<f64>,last_wake_done:Option<f64>,wake_max_ms:f64,deep_samples:u64,deep_cache_max_bytes:usize,deep_cache_max_entries:usize}
impl SleepProbe{
 fn frame(&mut self,done:f64,start:f64,deep:bool,cache:(usize,usize)){
  if deep&&self.wake_trigger.is_none(){self.sleep_first.get_or_insert(done-start);self.deep_samples+=1;self.deep_cache_max_bytes=self.deep_cache_max_bytes.max(cache.0);self.deep_cache_max_entries=self.deep_cache_max_entries.max(cache.1);}
  if let Some(trigger)=self.wake_trigger{self.wake_first_ms.get_or_insert((done-trigger)*1000.);if let Some(prev)=self.last_wake_done.replace(done){self.wake_max_ms=self.wake_max_ms.max((done-prev)*1000.);}}
 }
}
// Slider input may post many WM_APP events per drag. Native appearance
// follows every event, but durable preferences need only the latest value.
const OPACITY_SAVE_DELAY:f64=0.15;
#[derive(Default)]
struct SaveDebounce{deadline:Option<f64>,failed:bool}
impl SaveDebounce{
 fn defer(&mut self,now:f64){self.deadline=Some(now+OPACITY_SAVE_DELAY);}
 fn due(&self,now:f64)->bool{self.deadline.is_some_and(|d|now>=d)}
 fn take(&mut self)->bool{self.deadline.take().is_some()}
 fn complete(&mut self,saved:bool){self.deadline=None;self.failed=!saved;}
 fn cap_wait(&self,now:f64,wait:Option<Duration>)->Option<Duration>{match self.deadline{Some(d)=>{let until=Duration::from_secs_f64((d-now).max(0.001));Some(wait.map_or(until,|w|w.min(until)))},None=>wait}}
}
// The selected appearance is durable, but native substitutions are suspended
// while manually paused, fullscreen-quiet, or holding the pet.
fn effective_pointer(pointer:PointerMode,inactive:bool,dragging:bool)->PointerMode{
 if inactive||dragging{PointerMode::System}else{pointer}
}
// Pure, localized explanation for the explicit selection path. Pause,
// resume and display repair must never open this informational dialog.
fn theme_limit_note(english:bool,installed:u32,skipped:u32,animated:u32)->Option<String>{
 const ZH:[&str;17]=["正常选择","链接选择","忙碌","后台运行","不可用","精确选择","文本选择","帮助选择","手写","备用选择","上下调整","左右调整","对角调整↘","对角调整↗","移动","位置选择","人员选择"];
 const EN:[&str;17]=["Normal","Link","Busy","Working in background","Unavailable","Precision","Text","Help","Handwriting","Alternate select","Vertical resize","Horizontal resize","Diagonal NW-SE","Diagonal NE-SW","Move","Location","Person"];
 let names=if english{&EN}else{&ZH};
 let list=|mask:u32|names.iter().enumerate().filter_map(|(i,n)|(mask&(1u32<<i)!=0).then_some(*n)).collect::<Vec<_>>().join(if english{", "}else{"、"});
 let mut parts=Vec::new();
 if skipped!=0{parts.push(format!("{}{}",if english{"Windows pointers retained: "}else{"以下角色继续使用 Windows 指针："},list(skipped)));}
 let static_roles=((1u32<<2)|(1u32<<3))&installed&!animated;
 if static_roles!=0{parts.push(format!("{}{}",if english{"Static cat pointers used: "}else{"以下角色使用静态猫系指针："},list(static_roles)));}
 if parts.is_empty(){None}else{Some(parts.join("\n"))}
}
fn appearance_action(a:SettingAction)->bool{matches!(a,SettingAction::Coat(_)|SettingAction::Size(_)|SettingAction::Opacity(_)|SettingAction::Pointer(_))}
fn cap_timeout(wait:Option<Duration>,pending:Option<Duration>)->Option<Duration>{match (wait,pending){(Some(a),Some(b))=>Some(a.min(b)),(Some(a),None)|(None,Some(a))=>Some(a),(None,None)=>None}}
fn fade_maintenance_deadline(render:Option<f64>,fade:Option<f64>)->Option<f64>{if fade.zip(render).is_some_and(|(d,r)|r<=d+0.008){None}else{fade}}
// Keep only frequently used shortcuts in the tray; detailed settings remain in SettingsWindow.
fn tray_items(settings:&Settings,paused:bool,startup:bool)->Vec<(usize,String,bool)>{
 let tr=|zh:&str,en:&str|if settings.english{en.to_owned()}else{zh.to_owned()};
 vec![(1,tr("设置…","Settings…"),false),
 (2,if paused{tr("恢复","Resume")}else{tr("暂停","Pause")},false),
 (0,String::new(),false),
 (44,tr("全屏/游戏自动静默","Auto-Quiet in Fullscreen/Games"),settings.auto_quiet),
 (45,tr("使用本地烘焙数据（低 CPU）","Use Local Baked Frames (Low CPU)"),settings.baked),
 (0,String::new(),false),
 (54,tr("检查更新…","Check for updates…"),false),
 (host::MENU_INFO_ID,format!("{} v{}",tr("当前版本","Current version"),crate::updates::INSTALLED_VERSION),false),
 (6,tr("开机静默自启","Launch at login"),startup),
 (0,String::new(),false),
 (8,tr("退出","Exit"),false)]
}
#[cfg(test)]
#[test]
fn tray_shortcuts_and_native_menu_contract(){
 for english in [false,true]{for on in [false,true]{
  let mut s=Settings::default();s.english=english;s.auto_quiet=on;s.baked=!on;
  let items=tray_items(&s,on,on);
  assert_eq!(items.iter().map(|x|x.0).collect::<Vec<_>>(),vec![1,2,0,44,45,0,54,host::MENU_INFO_ID,6,0,8]);
  assert_eq!(items[1].1,if on{if english{"Resume"}else{"恢复"}}else if english{"Pause"}else{"暂停"});
  assert_eq!((items[3].2,items[4].2,items[8].2),(on,!on,on));
  assert!(items[7].1.ends_with(concat!("v",env!("CARGO_PKG_VERSION"))));
  host::test_native_menu(&items);
 }}
}
struct App{
 // Field drop order keeps every native resource alive until its owner is released.
 dialog:Option<SettingsDialog>,update_checker:crate::updates::Checker,update_ui:crate::update_ui::Controller,volume:Option<Volume>,pet:Pet,dot:Dot,cursor:Cursor,scheduler:Scheduler,host:host::Host,
 settings:Settings,save_debounce:SaveDebounce,input:InputState,input_screen:Option<crate::motion::Screen>,input_swapped:bool,input_double_seconds:f64,mode:Mode,asset_init_ms:f64,paused:bool,quiet:bool,last_quiet_check:f64,rate_monitor:usize,display_hz:u32,dirty:bool,quit:bool,sleeping:bool,sleep_reclaim_at:Option<f64>,start:f64,last:f64,next:f64,next_probe:f64,last_repair:f64,last_tip:f64,last_ui_status:f64,measured_fps:Option<f64>,next_bake_poll:f64,bake:BakeStatus,frames:u64,total:u64,worst:f64,shortest:f64,sleep_frames:u64,rest_observed:bool,intervals:Vec<f64>,bench_drag:bool,bench_rolled:bool,sleep_probe:SleepProbe,
}
impl App{
 fn new(mode:Mode)->Result<Self,String>{
  let benchmark=mode.benchmark();let host=host::Host::new(benchmark)?;let mut pet=Pet::new(host.cat,host.yarn)?;let mut settings=if benchmark{Settings::default()}else{Settings::load().unwrap_or_else(|_|{let mut s=Settings::default();s.updates=false;s})};
  if benchmark{settings.pointer=PointerMode::System;settings.sounds=false;settings.updates=false;settings.baked=mode==Mode::Baked;settings.rate=if mode==Mode::Fps30{RateMode::Fps30}else if mode==Mode::Auto{RateMode::Auto}else{RateMode::Fps60};settings.auto_quiet=false;}
  pet.config(&settings)?;let dot=Dot::new(host.dot)?;let scheduler=Scheduler::new().map_err(|e|e.to_string())?;
  let volume=if benchmark{None}else{Volume::new(host.control)};pet.set_audible(volume.as_ref().map_or(false,|v|v.audible()));let t=host::now();let update_checker=crate::updates::Checker::new(host.control as usize,!benchmark&&settings.updates);let mut app=Self{dialog:None,update_checker,update_ui:crate::update_ui::Controller::new(),volume,pet,dot,cursor:Cursor::new(),scheduler,host,settings,save_debounce:SaveDebounce::default(),input:InputState::default(),input_screen:None,input_swapped:false,input_double_seconds:0.5,mode,asset_init_ms:0.,paused:false,quiet:false,last_quiet_check:-10.,rate_monitor:0,display_hz:60,dirty:true,quit:false,sleeping:false,sleep_reclaim_at:None,start:t,last:t-1./60.,next:t,next_probe:t,last_repair:t,last_tip:t,last_ui_status:t-2.,measured_fps:None,next_bake_poll:t,bake:BakeStatus::default(),frames:0,total:0,worst:0.,shortest:f64::INFINITY,sleep_frames:0,rest_observed:false,intervals:Vec::new(),bench_drag:false,bench_rolled:false,sleep_probe:SleepProbe::default()};
  app.input.set_enhanced(settings.enhanced_interaction);if settings.enhanced_interaction{app.input_swapped=primary_swap();app.input_double_seconds=double_click_seconds();}
   app.refresh_rate(true);if !benchmark{host::listen(true)?;app.update_auto_quiet(t,true);if !app.quiet{app.apply_pointer(false);app.tooltip("ready");}}Ok(app)
 }
 fn tr<'a>(&self,zh:&'a str,en:&'a str)->&'a str{if self.settings.english{en}else{zh}}
 fn tooltip(&mut self,state:&str){let coat=if self.settings.english{COAT_EN}else{COAT_ZH}[usize::from(self.settings.coat.min((COAT_COUNT-1) as u8))];self.host.tooltip(&format!("ChasePaw {} · {coat} · {state}",env!("CARGO_PKG_VERSION")));}
 fn hint(&self)->String{if self.quiet{return if self.paused{self.tr("全屏静默；退出后保持手动暂停。","Fullscreen quiet; manual pause remains after leaving.")}else{self.tr("全屏/游戏自动静默中","Auto-quiet in fullscreen/game")}.into()}match self.bake.state{1=>format!("{} {}/{} ({}%)",self.tr("本地烘焙","Local baking"),self.bake.done,self.bake.total,if self.bake.total>0{100*self.bake.done/self.bake.total}else{0}),2=>self.tr("本地缓存已就绪","Local cache ready").into(),3=>self.tr("烘焙失败，使用实时渲染","Baking failed; using live rendering").into(),_=>String::new()}}
 fn refresh_dialog(&mut self){if self.dialog.is_some(){let hint=self.hint();let startup=startup_state();let fps=if self.inactive()||self.sleeping{None}else{self.measured_fps};let elapsed=host::now()-self.start;if let Some(d)=self.dialog.as_mut(){d.refresh(&self.settings,self.paused,startup,&hint);d.set_save_failed(self.save_debounce.failed);d.set_status(fps,elapsed,self.quiet);}}}
 fn open_dialog(&mut self){if let Some(d)=self.dialog.as_ref().filter(|d|d.is_open()){d.focus();return}let hint=self.hint();match SettingsDialog::open(HINSTANCE(self.host.instance),HWND(self.host.control),&self.settings,self.paused,startup_state(),&hint){Ok(d)=>{self.dialog=Some(d);self.refresh_dialog();},Err(e)=>host::message(&format!("Settings: {e}"))}}
 fn apply_pointer(&mut self,force:bool){
  if self.mode.benchmark(){return}
  let mode=effective_pointer(self.settings.pointer,self.inactive(),self.input.dragging);
  let theme_related=mode==PointerMode::Theme||self.cursor.theme_installed();
  let result=if mode==PointerMode::Theme{self.cursor.apply_theme(true,force)}else{self.cursor.apply(mode==PointerMode::Laser,self.settings.shapes,force)};
  if let Err(e)=result{
   self.settings.pointer=PointerMode::System;
   let restored=self.cursor.restore();
   if theme_related{
    // A failed theme must not be reinstalled at the next resume/start.
    // Live settings will save immediately; other events use the existing
    // persistence deadline, including the final flush on exit.
    self.save_debounce.defer(host::now());
    if let Err(restore)=restored{
     // Never block on a modal error with a potentially half-installed
     // global cursor scheme. Exit while the recovery event is still armed.
     self.dot.hide();self.quit=true;
     // If the failure happened during a render/monitor transition rather
     // than a queued command, wake the message wait immediately.
     unsafe{host::PostMessageW(self.host.control,0x10,0,0);}
     eprintln!("Theme pointer restore failed; recovery remains armed: {e}; {restore}");
     return;
    }
   }
   if theme_related{host::message(&format!("{} {e}",self.tr("指针切换失败，已恢复系统指针。","Pointer change failed; system pointers restored.")));}
   else{host::message(&format!("Pointer unchanged or restored. {e}"));}
  }
  if self.inactive()||self.input.dragging||self.settings.pointer!=PointerMode::SystemDot{self.dot.hide()}
 }
 fn inactive(&self)->bool{self.paused||self.quiet}
 fn poll_update(&mut self){
  if self.mode.benchmark()||self.quiet||self.dialog.as_ref().is_some_and(|d|d.is_open()){return;}
  if let Some(p)=self.update_ui.take_ready(){
   match self.settings.save(){
    Ok(())=>{self.save_debounce.complete(true);self.update_checker.set_enabled(self.settings.updates);}
    Err(e)=>{self.save_debounce.complete(false);host::message(&format!("{}: {e}",self.tr("无法保存设置，更新未安装","Settings could not be saved; update not installed")));return;}
   }
   match p.stage.launch(&p.asset.tag,p.asset.size,p.asset.sha256){Ok(())=>{self.quit=true;return},Err(e)=>host::message(&format!("{}: {e}",self.tr("无法安装更新，原程序未替换","Update could not be installed; original retained")))}
  }
  if !self.inactive()&&!self.update_ui.busy(){
   if let Some(n)=self.update_checker.take_notice(){self.update_ui.start(self.host.control as usize,self.settings.english,Some(n),false);}
  }
 }
 fn check_update_manual(&mut self){
  if self.mode.benchmark(){return;}self.update_ui.start(self.host.control as usize,self.settings.english,None,true);
 }
 fn hz(&self)->u32{desktop_policy::effective_hz(self.settings.rate,self.display_hz,self.scheduler.high_resolution())}
 fn interval(&self)->f64{1./f64::from(self.hz())}
 fn refresh_rate(&mut self,force:bool){
  let key=self.pet.screen_key().filter(|&k|k!=0).unwrap_or_else(||host::cursor_pos().map(desktop_policy::monitor_at).unwrap_or(0));if !force&&key==self.rate_monitor{return;}
  // Reuse the established monitor transition; do not add a pointer timer.
  // Startup, periodic force checks, and display/resume keep their existing
  // ordering. The install layer returns immediately at the same size.
  let theme_monitor_changed=!force&&key!=0&&self.rate_monitor!=0&&key!=self.rate_monitor&&effective_pointer(self.settings.pointer,self.inactive(),self.input.dragging)==PointerMode::Theme;
  let old_hz=self.hz();self.rate_monitor=key;self.display_hz=desktop_policy::query_monitor_hz(key);let hz=self.hz();self.pet.set_cap_hz(hz);if hz!=old_hz&&!self.sleeping&&!self.inactive(){self.next=self.last+1./f64::from(hz);}
  if theme_monitor_changed{self.apply_pointer(false);}
 }
 fn refresh_status(&mut self){if self.paused{self.tooltip(self.tr("已暂停","Paused"));}else if self.quiet{self.tooltip(self.tr("全屏/游戏静默","Fullscreen quiet"));}else{self.tooltip(self.tr("运行中","Active"));}self.refresh_dialog();}
 // Both inactive states suppress all pet interaction and native cursor replacement.
 fn suspend(&mut self,t:f64){self.input_screen=None;self.measured_fps=None;self.input.set_paused(true);self.pet.drag(false,t);let _=host::listen(false);self.pet.cancel_bake();self.bake=BakeStatus::default();self.pet.hide();self.dot.hide();self.pet.stop();self.pet.reset();self.pet.clear();self.pet.release_render_resources();self.sleep_reclaim_at=None;self.scheduler.disarm();if let Err(e)=self.cursor.restore(){self.quit=true;host::message(&format!("Could not restore the system pointer; exiting safely: {e}"));}}
 fn resume_active(&mut self,t:f64){if self.inactive(){return;}if let Err(e)=host::listen(true){self.paused=true;self.suspend(t);host::message(&e);return;}self.input.set_paused(false);self.input_screen=None;self.pet.reset();if self.settings.enhanced_interaction{self.input_swapped=primary_swap();self.input_double_seconds=double_click_seconds();}self.refresh_rate(true);let hz=self.hz();self.pet.set_cap_hz(hz);self.last=t-self.interval();self.next=t;self.next_probe=t;self.next_bake_poll=t;self.last_tip=t;self.frames=0;self.worst=0.;self.dirty=true;self.sleeping=false;self.sleep_reclaim_at=None;self.refresh_audio(false);self.apply_pointer(false);self.poll_update();}
 fn update_auto_quiet(&mut self,t:f64,force:bool){if self.mode.benchmark(){return;}if !self.quiet&&(self.paused||!self.settings.auto_quiet){return;}if !force&&t-self.last_quiet_check<QUIET_POLL{return;}self.last_quiet_check=t;let fg=desktop_policy::observe_foreground();if let Some(on)=desktop_policy::quiet_transition(self.quiet,self.paused,self.settings.auto_quiet,fg){self.quiet=on;if on{self.suspend(t);}else if !self.paused{self.resume_active(t);}self.refresh_status();}}
 // Preserve the established fail-closed behavior when turning updates on:
 // no network check until the setting has been durably committed.
 fn persist_settings(&mut self,old_updates:bool){
  self.save_debounce.take();
  if self.mode.benchmark(){return;}
  match self.settings.save(){
   Ok(())=>{self.save_debounce.complete(true);self.update_checker.set_enabled(self.settings.updates);}
   Err(e)=>{
    self.save_debounce.complete(false);
    if !old_updates&&self.settings.updates{self.settings.updates=false;self.update_checker.set_enabled(false);}
    // A live setting may still be effective. A modern dialog exposes a persistent
    // unsaved warning and explicit retry, rather than blocking each slider event.
    if !self.dialog.as_ref().is_some_and(|d|d.is_open()&&d.is_modern()){
     host::message(&format!("{}: {e}",self.tr("部分设置仅在本次运行生效，保存失败。请打开设置重试。","Some settings are active for this session only. Open Settings to retry saving.")));
    }
   }
  }
  if let Some(d)=self.dialog.as_mut(){d.ack_save(self.save_debounce.failed);}
 }
 fn flush_pending_settings(&mut self){
  if self.save_debounce.take(){let old_updates=self.settings.updates;self.persist_settings(old_updates);}
 }
 fn apply_live(&mut self,a:SettingAction)->bool{
  let old=self.settings;let mut new=old;
  if !a.apply(&mut new){return true;}
  let result=match a{
   SettingAction::Opacity(_)=>self.pet.set_opacity_live(new.opacity),
   SettingAction::Pointer(_)=>Ok(()), // pointer replacement belongs to this App, not the rig
   _=>self.pet.config(&new),
  };
  if let Err(e)=result{
   if !matches!(a,SettingAction::Opacity(_)|SettingAction::Pointer(_)){let _=self.pet.config(&old);}
   host::message(&e);return false;
  }
  self.settings=new;
  if matches!(a,SettingAction::Pointer(_)){self.apply_pointer(false);}
  if matches!(a,SettingAction::Coat(_)|SettingAction::Size(_)){
    if self.settings.enhanced_interaction{self.cancel_enhanced_input(host::now());self.input_screen=None;}
   if self.inactive(){self.pet.cancel_bake();}
   self.bake=BakeStatus::default();self.next_bake_poll=host::now();
  }
  self.dirty=true;
  if matches!(a,SettingAction::Opacity(_)){self.save_debounce.defer(host::now());}
  else{self.persist_settings(old.updates);}
  if matches!(a,SettingAction::Pointer(PointerMode::Theme))&&self.settings.pointer==PointerMode::Theme{
   if let Some(status)=self.cursor.theme_status(){
    if let Some(message)=theme_limit_note(self.settings.english,status.installed_roles,status.skipped_roles,status.animated_roles){
     let text=host::wide(&message);let title=host::wide(self.tr("猫系指针","Cat theme"));
     unsafe{host::MessageBoxW(self.host.control,text.as_ptr(),title.as_ptr(),0x40);}
    }
   }
  }
  // Report actual state to the UI, including the recovery-to-System cursor path.
  self.settings==new
 }
 fn apply_settings(&mut self,new:Settings){let old=self.settings;if old==new{if self.save_debounce.failed{self.persist_settings(old.updates);}else{self.flush_pending_settings();}return;}let old_hz=self.hz();self.settings=new;if let Err(e)=self.pet.config(&self.settings){self.settings=old;let _=self.pet.config(&old);host::message(&e);self.refresh_status();return}if !self.settings.sounds{self.pet.stop()}
  if self.inactive(){self.pet.cancel_bake();self.bake=BakeStatus::default();}let hz=self.hz();self.pet.set_cap_hz(hz);if hz!=old_hz&&!self.sleeping&&!self.inactive(){self.next=self.last+1./f64::from(hz);}if !self.settings.updates{self.update_checker.set_enabled(false);self.update_ui.cancel_auto();}let now=host::now();if old.enhanced_interaction!=self.settings.enhanced_interaction{self.input.set_enhanced(self.settings.enhanced_interaction);self.pet.drag(false,now);self.pet.set_orbit_blocked(false,now);self.input_screen=None;if self.settings.enhanced_interaction{self.input_swapped=primary_swap();self.input_double_seconds=double_click_seconds();}}if !self.settings.auto_quiet&&self.quiet{self.quiet=false;if !self.paused{self.resume_active(now);}}else if self.settings.auto_quiet&&!old.auto_quiet{self.update_auto_quiet(now,true);}self.apply_pointer(false);self.persist_settings(old.updates);self.dirty=true;self.refresh_status();}
 fn pause(&mut self){if self.mode.benchmark(){return;}let t=host::now();self.paused=!self.paused;if self.paused{self.suspend(t);}else if !self.quiet{self.update_auto_quiet(t,true);if !self.quiet{self.resume_active(t);}}self.refresh_status();}
 // Enhanced input state owns no OS capture. The real physical button and DPI
 // are sampled only when needed, and any stale hold is cancelled across
 // monitor, system button-policy, pause or pet identity transitions.
 fn cancel_enhanced_input(&mut self,t:f64){self.input.reset();self.pet.drag(false,t);self.pet.cancel_orbit(t);self.pet.set_orbit_blocked(false,t);self.apply_pointer(false);self.dirty=true;}
 fn refresh_button_policy(&mut self,t:f64){if !self.settings.enhanced_interaction{return}let swap=primary_swap();if swap!=self.input_swapped{self.input_swapped=swap;self.cancel_enhanced_input(t);}self.input_double_seconds=double_click_seconds();}
 fn input_dpi(&mut self,p:(i32,i32),t:f64)->f64{
  // Monitor geometry is cached until the cursor actually crosses a boundary
  // or WM_DISPLAYCHANGE/resume invalidates it. Avoid querying DPI per packet.
  if self.input_screen.is_none_or(|q|p.0<q.left||p.0>=q.right||p.1<q.top||p.1>=q.bottom){let sc=crate::pet::screen(p);if self.input_screen.is_some_and(|q|q!=sc){self.cancel_enhanced_input(t);}self.input_screen=Some(sc);}
  self.input_screen.map_or(1.,|q|q.dpi)
 }
 fn raw_input(&mut self,e:InputEvent,p:(i32,i32),t:f64){
  let f=if self.settings.enhanced_interaction{if e.is_left_or_right_button(){self.refresh_button_policy(t);}let dpi=self.input_dpi(p,t);if e!=InputEvent::Move{self.pet.cancel_orbit(t);}self.input.apply_with_context_buttons(e,t,p,dpi,self.input_double_seconds,self.input_swapped)}else{self.input.apply(e,t,p)};self.effects(f,t);
 }
 fn poll_input(&mut self,p:(i32,i32),t:f64,probe:bool){
  let f=if self.settings.enhanced_interaction{let dpi=self.input_dpi(p,t);let key=if self.input_swapped{2}else{1};self.input.sample_with_context_button_check(p,t,dpi,||(unsafe{host::GetAsyncKeyState(key)})<0)}else if probe{self.input.sample(p,None)}else{self.input.sample_with_button_check(p,||(unsafe{host::GetAsyncKeyState(1)})<0)};self.effects(f,t);
 }
 fn effects(&mut self,e:InputEffects,t:f64){self.dirty|=e.dirty;for a in e.actions{match a{InputAction::PawLeft=>self.pet.play(8,t),InputAction::PawRight=>self.pet.play(9,t),InputAction::PawBoth|InputAction::DoubleTap=>self.pet.play(10,t),InputAction::Roll=>self.pet.play(15,t),InputAction::DragStart=>{self.pet.drag(true,t);self.apply_pointer(false);},InputAction::Drop=>{self.pet.drag(false,t);self.apply_pointer(false);}}}if self.settings.enhanced_interaction{self.pet.set_orbit_blocked(self.input.held||self.input.dragging,t);}}
 fn repair_overlay(&mut self){
  if self.inactive(){return;}self.host.repair();if self.total==0{return}
  let cat_missing=!host::is_visible(self.host.cat);
  let dot_missing=self.settings.pointer==PointerMode::SystemDot&&!self.input.dragging&&!host::is_visible(self.host.dot);
  if cat_missing{self.pet.reset();self.dirty=true;}if dot_missing{self.dot.hide();self.dirty=true;}
 }
 // Repair only failed registrations (not routine audio/volume polling).
 // A real device change or wake also rebuilds a possibly invalidated mixer.
 fn refresh_audio(&mut self,rebind:bool){
  if self.mode.benchmark(){return}
  if let Some(v)=self.volume.as_mut(){if rebind{v.reattach()}else{v.maintain()}}else{self.volume=Volume::new(self.host.control);}
  if rebind{self.pet.reset_audio_device();}
  self.pet.set_audible(self.volume.as_ref().map_or(false,|v|v.audible()));
  self.pet.trim_audio();
 }
 fn event(&mut self,e:Event){match e{
   Event::Quit=>self.quit=true,Event::Pause=>self.pause(),Event::Menu=>self.menu(),Event::Input(e,p,t)=>{if !self.inactive(){self.raw_input(e,p,t)}},
   Event::Repair=>{self.update_auto_quiet(host::now(),true);self.repair_overlay()},Event::Resume|Event::Display=>{if matches!(e,Event::Resume){self.refresh_audio(true);}self.pet.reset();self.input.reset();self.input_screen=None;self.pet.drag(false,host::now());self.pet.set_orbit_blocked(false,host::now());self.refresh_rate(true);self.update_auto_quiet(host::now(),true);self.dirty=true;self.dot.hide();if !self.inactive(){self.apply_pointer(true);self.host.repair()}},
   Event::TrayRestart=>{self.host.restore_tray();self.refresh_status();self.dirty=true},Event::Volume(up,g)=>{if !self.inactive()&&self.volume.as_ref().is_some_and(|v|v.accepts(g)){let audible=self.volume.as_ref().map_or(false,|v|v.audible());self.pet.volume(up,audible,host::now());self.dirty=true}},Event::Mute(g)=>{if self.volume.as_ref().is_some_and(|v|v.accepts(g)){self.pet.stop();self.pet.set_audible(self.volume.as_ref().map_or(false,|v|v.audible()));}},Event::Device=>self.refresh_audio(true),Event::Bake=>{if !self.inactive(){self.poll_bake()}},
   Event::Update=>self.poll_update(),
   Event::Settings(w,l)=>{
    if w==modern_settings::PREVIEW_SOUND{
     if (0..COAT_COUNT as isize).contains(&l)&&!self.inactive()&&!self.mode.benchmark(){self.refresh_audio(false);self.pet.preview_sound(l as u8,host::now());}return;
    }
    if w==modern_settings::LIVE_MODERN{
     if let Some((action,value,serial))=modern_settings::decode_live(l){
      if let Some(a)=SettingAction::decode(WPARAM(action),LPARAM(value)).filter(|a|appearance_action(*a)){
       let success=self.apply_live(a);
       if let Some(d)=self.dialog.as_mut(){d.ack_live(serial,action,&self.settings,success);}
       // Avoid full UI sync/tray work for every slider step.
       if !matches!(a,SettingAction::Opacity(_)){self.refresh_status();}
      }
     }return;
    }
    if w==modern_settings::RETRY_SAVE&&l==0{if self.save_debounce.failed||self.save_debounce.deadline.is_some(){self.persist_settings(self.settings.updates);}else if let Some(d)=self.dialog.as_mut(){d.ack_save(false);}return;}
     if w==modern_settings::APPLY_MODERN{
     if let Some(draft)=modern_settings::decode_apply(l){
      self.apply_settings(self.settings.with_preferences_from(draft));
      if let Some(d)=self.dialog.as_mut(){d.ack_preferences(&self.settings);}
     }return;
    }
    if let Some(a)=SettingAction::decode(WPARAM(w),LPARAM(l)){
     match a{
      SettingAction::Pause=>self.pause(),
      SettingAction::Startup(on)=>{if let Err(e)=crate::installation::set_startup(on,self.dialog.as_ref().map(|d|d.hwnd()).unwrap_or(HWND(self.host.control)),self.settings.english){host::message(&e)}if let Some(d)=self.dialog.as_mut(){d.ack_startup(startup_state());}self.refresh_dialog()},
      SettingAction::Closed(hwnd)=>{if self.dialog.as_ref().map(|d|d.hwnd())==Some(hwnd){self.flush_pending_settings();self.dialog=None;self.poll_update();}},
      _ if appearance_action(a)=>{self.apply_live(a);self.refresh_status();},
      _=>{let mut new=self.settings;if a.apply(&mut new){self.apply_settings(new)}}
     }
    }
   },
 }}
 fn menu(&mut self){
  let items=tray_items(&self.settings,self.paused,startup_state());
  match self.host.show_menu(&items){
   Some(1)=>self.open_dialog(),Some(2)=>self.pause(),
   Some(6)=>{if let Err(e)=crate::installation::set_startup(!startup_state(),HWND(self.host.control),self.settings.english){host::message(&e)}self.refresh_dialog()},
   Some(54)=>self.check_update_manual(),Some(8)=>self.quit=true,
   Some(id @44..=45)=>{let mut s=self.settings;if id==44{s.auto_quiet=!s.auto_quiet}else{s.baked=!s.baked}self.apply_settings(s)},
   _=>{}
  }
 }
 fn poll_bake(&mut self){let before=self.bake;self.bake=self.pet.poll_bake();if before.state!=self.bake.state||before.done!=self.bake.done{if self.bake.state==2{self.dirty=true}if !self.mode.benchmark(){self.refresh_dialog()}}}
 fn benchmark_position(&mut self,t:f64)->(i32,i32){let u=t-self.start;if self.mode==Mode::Idle{return (if u>=18.{760}else{700},600)}if self.mode==Mode::Sleep{return (if self.sleep_probe.wake_trigger.is_some(){760}else{700},600)}let drag=(3.0..6.0).contains(&u);if drag!=self.bench_drag{self.bench_drag=drag;self.pet.drag(drag,t);}if u>=8.&&!self.bench_rolled{self.bench_rolled=true;self.pet.play(15,t)}((700.+350.*(u*4.).sin()) as i32,(600.+210.*(u*6.).sin()) as i32)}
 fn benchmark_finish(&self,t:f64)->Result<(),String>{let mut f=std::fs::File::create("benchmark.txt").map_err(|e|e.to_string())?;let mut intervals=self.intervals.clone();intervals.sort_by(|a,b|a.total_cmp(b));let pct=|q:f64|if intervals.is_empty(){0.}else{intervals[((intervals.len()-1)as f64*q).round()as usize]*1000.};writeln!(f,"seconds {:.4} frames {} fps {:.4} minimum_interval_ms {:.4}\np95_ms {:.4} p99_ms {:.4}\nmax_interval_ms {:.4}\nsleep_frames {}\nrest_observed {}\nbaked_state {} (0 off, 1 baking, 2 ready, 3 failed)\nrate_mode {}\ndisplay_hz {}\ncap_hz {}\nhigh_res_timer {}",t-self.start,self.total,self.total as f64/(t-self.start),self.shortest*1000.,pct(0.95),pct(0.99),pct(1.0),self.sleep_frames,self.rest_observed,self.bake.state,self.settings.rate.key(),self.display_hz,self.hz(),self.scheduler.high_resolution()).map_err(|e|e.to_string())?;writeln!(f,"asset_init_ms {:.4}",self.asset_init_ms).map_err(|e|e.to_string())?;if self.total==0||self.total as f64/(t-self.start)>f64::from(self.hz())+1.||self.mode==Mode::Idle&&(!self.rest_observed||self.pet.state().x!=760){return Err("benchmark invariants failed".into())}if self.mode==Mode::Sleep{let p=&self.sleep_probe;
  writeln!(f,"sleep_observed {}\nsleep_first_s {:.6}\nwake_first_ms {:.6}\nwake_max_interval_ms {:.6}\ndeep_samples {}\ndeep_cache_max_bytes {}\ndeep_cache_max_entries {}",p.sleep_first.is_some(),p.sleep_first.unwrap_or(-1.),p.wake_first_ms.unwrap_or(-1.),p.wake_max_ms,p.deep_samples,p.deep_cache_max_bytes,p.deep_cache_max_entries).map_err(|e|e.to_string())?;
  if p.sleep_first.is_none()||p.wake_first_ms.is_none()||p.deep_samples==0||self.pet.state().x!=760||self.pet.deep_sleep(){return Err("sleep benchmark did not observe deep sleep and wake".into())}
 }Ok(())}
 fn run(&mut self,mut update_health:Option<&str>)->Result<(),String>{
  loop{
   let dialog=self.dialog.as_ref().filter(|d|d.is_open()).map(|d|d.hwnd());if drain_messages(64,dialog){self.quit=true;}self.update_auto_quiet(host::now(),false);for e in host::events(){self.event(e)}if self.quit{break}
   let t=host::now();if self.save_debounce.due(t){self.flush_pending_settings();}if t-self.last_ui_status>=1.{self.last_ui_status=t;let fps=if self.inactive()||self.sleeping{None}else{self.measured_fps};let elapsed=t-self.start;if let Some(d)=self.dialog.as_mut(){d.set_status(fps,elapsed,self.quiet);}}if self.mode.benchmark()&&t-self.start>=(match self.mode{Mode::Idle=>20.,Mode::Sleep=>65.,_=>10.}){return self.benchmark_finish(t)}
   if !self.inactive()&&(t>=self.next_bake_poll||self.pet.bake_delay_remaining().is_some_and(|d|d.is_zero())){self.next_bake_poll=t+0.25;self.poll_bake()}
   if !self.mode.benchmark()&&!self.cursor.alive(){let _=self.cursor.restore();return Err("cursor recovery stopped; application exits safely".into())}
   if !self.inactive(){
    let maintenance_text=t-self.last_repair>=2.;if maintenance_text{self.repair_overlay();self.refresh_rate(true);self.refresh_audio(false);if self.settings.enhanced_interaction{self.refresh_button_policy(t);}self.last_repair=t;}
     if self.settings.enhanced_interaction&&self.input.hold_deadline().is_some_and(|d|t>=d){if let Some(p)=host::cursor_pos(){self.poll_input(p,t,false);}else{self.cancel_enhanced_input(t);}}
    if self.sleeping&&self.sleep_reclaim_at.is_some_and(|deadline|t>=deadline){self.pet.release_render_resources();self.sleep_reclaim_at=Some(f64::INFINITY);}
    if self.sleeping&&t>=self.next_probe{self.next_probe=t+1.;if self.mode==Mode::Idle {if t-self.start>=18.{self.dirty=true}}else if !self.mode.benchmark(){if let Some(p)=host::cursor_pos(){if self.input.cursor_changed(p){self.poll_input(p,t,true);}}}}
    if self.mode==Mode::Sleep&&self.sleep_probe.wake_trigger.is_none()&&t-self.start>=60.{self.sleep_probe.wake_trigger=Some(host::now());self.dirty=true;}
    if self.dirty{if self.sleeping{self.frames=0;self.last_tip=t;self.worst=0.;self.sleeping=false;}self.next=self.next.min(self.last+self.interval());self.dirty=false;}
    let render_now=!self.sleeping&&t>=self.next;
     // A stationary text-role change or fade deadline reuses the retained
     // layered DIB. A regular frame uses the same newly sampled factor once.
     if self.settings.enhanced_interaction&&!render_now&&(maintenance_text||self.pet.next_fade_deadline().is_some_and(|d|t>=d)){
      // Do not submit a second ULW just before the scheduled frame. A nearly
      // due render samples the fresh cursor role and composes it once.
      if self.sleeping||self.next>t+0.008{self.pet.observe_text(t,true)?;}
     }
     if render_now{
     let p=if self.mode.benchmark(){self.benchmark_position(t)}else{host::cursor_pos().unwrap_or_else(||{let p=self.pet.state();(p.x,p.y)})};
     if !self.mode.benchmark(){self.poll_input(p,t,false);if self.settings.enhanced_interaction{self.pet.observe_text(t,false)?;}}
     self.pet.set_audible(self.volume.as_ref().map_or(false,|v|v.audible()));let dt=(t-self.last).clamp(0.001,0.1);let slot=self.next;if self.mode==Mode::Idle&&(9.0..18.0).contains(&(t-self.start)){self.sleep_frames+=1;self.rest_observed|=self.pet.rest_observed();}let period=self.pet.render(p,t,dt)?;if self.settings.baked&&self.bake.state==0{self.poll_bake();}if self.mode==Mode::Sleep{self.sleep_probe.frame(host::now(),self.start,self.pet.deep_sleep(),self.pet.diagnostic_cache());}self.refresh_rate(false);
     if !self.mode.benchmark()&&self.settings.pointer==PointerMode::SystemDot&&!self.input.dragging{self.dot.show(p)?}else{self.dot.hide()}
     if self.total>0{let gap=t-self.last;self.shortest=self.shortest.min(gap);self.worst=self.worst.max(gap);if self.mode.benchmark(){self.intervals.push(gap)}}
     self.total+=1;self.frames+=1;self.last=t;self.next=desktop_policy::advance_deadline(slot,self.interval(),period,host::now());self.dirty=false;
     if period==0.{self.measured_fps=None;self.sleeping=true;let reloaded=self.pet.settle_static_sleep();
       // Keep the original 30s reclaim under tiny moves. If size/monitor
       // changes actually recreate a native frame after reclamation,
       // arm a new deadline, without renewing it on subsequent jitter.
       self.sleep_reclaim_at=desktop_policy::settled_reclaim_deadline(self.sleep_reclaim_at,t,reloaded);
       self.next_probe=t+1.;self.scheduler.disarm();if !self.mode.benchmark(){self.tooltip(self.tr("熟睡中","Sleeping"));}}
     else {self.sleep_reclaim_at=None;}
     if period!=0.&&!self.mode.benchmark()&&t-self.last_tip>=2.{self.measured_fps=Some(self.frames as f64/(t-self.last_tip));let tip=if self.bake.state==1{self.hint()}else{format!("{:.1} FPS · {:.0}ms",self.frames as f64/(t-self.last_tip),self.worst*1000.)};self.tooltip(&tip);self.frames=0;self.worst=0.;self.last_tip=t;}
    }
   }
   // Acknowledge a replacement only after the initialized UI has survived
   // a pump/first rendered frame (or valid fullscreen-quiet startup).
   if self.total>0||self.inactive(){if let Some(nonce)=update_health.take(){crate::update_install::signal_health(nonce);}}
    let now=host::now();let extra=self.cursor.guard_handle();let active=!self.inactive();
    let render_deadline=(active&&!self.sleeping).then_some(self.next);
     let enhanced=active&&self.settings.enhanced_interaction;
     let fade_deadline=if enhanced{fade_maintenance_deadline(render_deadline,self.pet.next_fade_deadline())}else{None};
    let bake_wait=if active{self.pet.bake_delay_remaining()}else{None};
    let deferred=cap_timeout(self.save_debounce.cap_wait(now,None),bake_wait).map(|d|now+d.as_secs_f64());
    // A multi-second static rest can delay neither the fullscreen fallback
    // nor bake handoff/repair. These wakes do not request a rendered frame.
    let maintenance=[
     (!self.mode.benchmark()&&(self.quiet||(!self.paused&&self.settings.auto_quiet))).then_some(self.last_quiet_check+QUIET_POLL),
     (active&&self.settings.baked&&self.bake.state<=1).then_some(self.next_bake_poll),
     active.then_some(self.last_repair+2.),
     (active&&self.sleeping).then_some(self.next_probe),
     if active&&self.sleeping{self.sleep_reclaim_at}else{None},
     self.dialog.as_ref().filter(|d|d.is_open()).map(|_|self.last_ui_status+1.),
     (self.mode==Mode::Sleep&&self.sleep_probe.wake_trigger.is_none()).then_some(self.start+60.),
     deferred,
      if enhanced{self.input.hold_deadline()}else{None},
      fade_deadline,
    ];
    // The original eight maintenance entries alone determine classic
    // scheduling. Enhanced-only deadlines cannot alter default wake order.
    let relevant=if enhanced{&maintenance[..]}else{&maintenance[..maintenance.len()-2]};
    let (render_timer,timeout)=desktop_policy::plan_wait(now,render_deadline,relevant);
    let wake=if render_timer{self.scheduler.wait(timeout,extra.as_slice())}else{self.scheduler.wait_idle(timeout,extra.as_slice())}.map_err(|e|e.to_string())?;
   if matches!(wake,Wake::External(_)){let _=self.cursor.restore();return Err("cursor recovery exited".into())}
  }self.flush_pending_settings();Ok(())
 }
}
impl Drop for App{fn drop(&mut self){self.dialog.take();self.volume.take();let _=host::listen(false);self.pet.cancel_bake();self.pet.stop();self.pet.hide();self.dot.hide();let _=self.cursor.restore();self.update_checker.shutdown();self.flush_pending_settings();}}
pub fn entry()->i32{
 let args:Vec<String>=std::env::args().skip(1).collect();if let Some(code)=crate::update_install::helper_entry(&args){return code;}let update_health=crate::update_install::health_arg(&args);if args.first().map(String::as_str)==Some("--guard"){return crate::cursor::guard_entry(&args[1..])}if args.first().map(String::as_str)==Some("--restore"){return if crate::cursor::restore_scheme(){0}else{1}}
 let mode=match args.first().map(String::as_str){Some("--benchmark")=>Mode::Bench,Some("--benchmark-baked"|"--benchmark-30")=>Mode::Baked,Some("--benchmark-idle")=>Mode::Idle,Some("--benchmark-sleep")=>Mode::Sleep,Some("--benchmark-fps30")=>Mode::Fps30,Some("--benchmark-auto")=>Mode::Auto,Some("--cc-update-health") if update_health.is_some()=>Mode::Normal,Some("--startup"|"--elevated")|None=>Mode::Normal,_=>{host::message("Unknown command. Use --benchmark, --benchmark-baked, --benchmark-idle, --benchmark-sleep, --benchmark-fps30, --benchmark-auto, or --restore.");return 2}};
 let run=||->Result<(),String>{
  let handoff=update_health.as_deref().map(crate::update_install::validate_health).transpose()?;
  let reuse=handoff.as_ref().is_some_and(|h|h.reuse_instance);
  crate::update_install::startup_gate(reuse)?;
  let _single=if reuse{Single::join_verified_update()?}else{Single::get(mode.benchmark(),args.first().map(String::as_str)==Some("--elevated")||handoff.is_some())?};
  crate::update_install::startup_gate(reuse)?;
  if !mode.benchmark()&&handoff.is_none()&&crate::update_install::recover_interrupted()?{return Ok(())}
  // Restore/guard commands returned above: those safety paths are independent
  // of even a damaged asset. For the desktop path, fail before creating host
  // windows, mutating the pointer, loading preferences or starting network.
  let asset_started=std::time::Instant::now();
  let validated_pack=crate::initialize_asset_runtime()?;
  let asset_init_ms=asset_started.elapsed().as_secs_f64()*1000.;
  let _com=Com::new()?;
  let mut app=App::new(mode)?;
  // Do not keep a second strong Pack owner throughout the desktop lifetime.
  // A live RenderSession/actual bake holds its own Arc if needed. Warm cache
  // retains only compact metadata after this temporary validation owner drops.
  drop(validated_pack);
  app.asset_init_ms=asset_init_ms;
  if !mode.benchmark()&&update_health.is_none(){let _=std::thread::Builder::new().name("catcursor-update-cleanup".into()).spawn(crate::update_install::cleanup_finished);}
  app.run(update_health.as_deref())
 };
 match std::panic::catch_unwind(run){Ok(Ok(()))=>0,Ok(Err(e))=>{if mode.benchmark(){let _=std::fs::write("benchmark-error.txt",&e);}else if update_health.is_none(){host::message(&e)}1},Err(_)=>{if !mode.benchmark()&&update_health.is_none(){host::message("ChasePaw stopped safely. Cursor recovery is armed when needed.")}1}}
}

#[cfg(test)] mod live_settings_tests{
 use super::*;
 #[test]fn debounce_latest_value_and_paused_wake_deadline(){
  let mut d=SaveDebounce::default();assert_eq!(d.cap_wait(1.,None),None);
  d.defer(1.);d.defer(1.1);assert!(!d.due(1.16));assert!(d.due(1.26));
  let capped=d.cap_wait(1.15,None).unwrap();assert!((capped.as_secs_f64()-0.1).abs()<1e-9);
  assert_eq!(d.cap_wait(1.15,Some(Duration::from_millis(10))),Some(Duration::from_millis(10)));
  assert!(d.take());assert!(!d.take());assert_eq!(d.cap_wait(2.,None),None);
   d.complete(false);assert!(d.failed);assert!(!d.due(3.));d.defer(3.);assert!(d.failed);assert!(d.due(3.16));d.complete(true);assert!(!d.failed);assert!(!d.due(4.));
 }
 #[test]fn pending_bake_caps_idle_wait_without_changing_quiet_policy(){
  let delay=Some(Duration::from_millis(200));
  assert_eq!(cap_timeout(None,delay),delay);
  assert_eq!(cap_timeout(Some(Duration::from_secs(1)),delay),delay);
  assert_eq!(cap_timeout(Some(Duration::from_millis(10)),delay),Some(Duration::from_millis(10)));
  assert_eq!(cap_timeout(None,None),None);
 }
 #[test]fn fade_deadline_coalesces_only_with_near_render(){
   assert_eq!(fade_maintenance_deadline(None,Some(1.)),Some(1.));
   assert_eq!(fade_maintenance_deadline(Some(1.007),Some(1.)),None);
   assert_eq!(fade_maintenance_deadline(Some(0.9),Some(1.)),None);
   assert_eq!(fade_maintenance_deadline(Some(1.02),Some(1.)),Some(1.));
   assert_eq!(fade_maintenance_deadline(Some(1.02),None),None);
  }
  #[test]fn pointer_modes_suspend_without_changing_the_selected_setting(){
  for mode in [PointerMode::Laser,PointerMode::System,PointerMode::SystemDot,PointerMode::Theme]{
   assert_eq!(effective_pointer(mode,false,false),mode);
   for (inactive,dragging) in [(true,false),(false,true),(true,true)]{
    assert_eq!(effective_pointer(mode,inactive,dragging),PointerMode::System);
   }
  }
  assert!(appearance_action(SettingAction::Pointer(PointerMode::Theme)));
 }
 #[test]fn theme_fallback_explains_only_the_actual_roles(){
  const ALL:u32=(1<<17)-1;const ANIM:u32=(1<<2)|(1<<3);
  assert_eq!(theme_limit_note(false,ALL,0,ANIM),None);
  let skipped=1<<15;let note=theme_limit_note(false,ALL&!skipped,skipped,1<<2).unwrap();
  assert_eq!(note,"以下角色继续使用 Windows 指针：位置选择\n以下角色使用静态猫系指针：后台运行");
  assert_eq!(theme_limit_note(true,ALL&!ANIM,ANIM,0).unwrap(),"Windows pointers retained: Busy, Working in background");
 }
 #[test]fn only_four_appearance_actions(){
  assert!(appearance_action(SettingAction::Coat(0)));assert!(appearance_action(SettingAction::Size(55)));
  assert!(appearance_action(SettingAction::Opacity(50)));assert!(appearance_action(SettingAction::Pointer(PointerMode::System)));
  assert!(!appearance_action(SettingAction::Pause));assert!(!appearance_action(SettingAction::Startup(true)));
  assert!(!appearance_action(SettingAction::Baked(true)));assert!(!appearance_action(SettingAction::Tight(0,true)));
 }
}
