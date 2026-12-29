//! Native Rust application entry point, UI-thread state, event dispatch and timing.
//! The C ABI is an in-process static animation engine, never a child application.
use crate::{config::{Settings,PointerMode,COAT_ZH,COAT_EN},cursor::{Cursor,Dot,Single},pet::{Pet,BakeStatus},audio_native::Volume,host::{self,Event,H},input::{InputState,InputAction,InputEffects},pump::{Scheduler,Wake,drain_messages},settings_ui::{SettingsDialog,SettingAction}};
use std::{ptr::{null,null_mut},time::Duration,io::Write};
use windows::Win32::Foundation::{HWND,HINSTANCE,WPARAM,LPARAM,HANDLE};
#[link(name="ole32")] extern "system"{fn CoInitializeEx(res:H,flags:u32)->i32;fn CoUninitialize();}
#[link(name="advapi32")] extern "system"{
 fn RegOpenKeyExW(key:H,sub:*const u16,opt:u32,access:u32,out:*mut H)->i32;
 fn RegCreateKeyExW(key:H,sub:*const u16,res:u32,class:*mut u16,opt:u32,access:u32,sec:H,out:*mut H,disp:*mut u32)->i32;
 fn RegQueryValueExW(key:H,name:*const u16,res:*mut u32,kind:*mut u32,data:*mut u8,bytes:*mut u32)->i32;
 fn RegSetValueExW(key:H,name:*const u16,res:u32,kind:u32,data:*const u8,bytes:u32)->i32;
 fn RegDeleteValueW(key:H,name:*const u16)->i32;fn RegCloseKey(key:H)->i32;
}
struct Com;impl Com{fn new()->Result<Self,String>{let h=unsafe{CoInitializeEx(null_mut(),2)};if h<0{Err(format!("COM initialization failed: 0x{:08x}",h as u32))}else{Ok(Self)}}}impl Drop for Com{fn drop(&mut self){unsafe{CoUninitialize();}}}
const RUN:&str="Software\\Microsoft\\Windows\\CurrentVersion\\Run";const RUN_NAME:&str="CatCursorPure";
fn hkcu()->H{0x80000001u32 as i32 as isize as H}
fn startup_cmd()->Option<Vec<u16>>{use std::os::windows::ffi::OsStrExt;let e=std::env::current_exe().ok()?;let mut cmd=vec!['"' as u16];cmd.extend(e.as_os_str().encode_wide());cmd.extend(host::wide("\" --startup"));Some(cmd)}
fn startup_state()->bool{unsafe{let mut k=null_mut();if RegOpenKeyExW(hkcu(),host::wide(RUN).as_ptr(),0,1,&mut k)!=0{return false}let mut data=[0u16;4096];let mut count=(data.len()*2) as u32;let mut kind=0;let r=RegQueryValueExW(k,host::wide(RUN_NAME).as_ptr(),null_mut(),&mut kind,data.as_mut_ptr().cast(),&mut count);RegCloseKey(k);if r!=0||kind!=1||count%2!=0||count as usize>data.len()*2{return false}let n=(count/2) as usize;startup_cmd().map_or(false,|cmd|cmd==data[..n])}}
fn write_startup(on:bool)->Result<(),String>{unsafe{let mut k=null_mut();let sub=host::wide(RUN);let name=host::wide(RUN_NAME);if on{let mut disp=0;let r=RegCreateKeyExW(hkcu(),sub.as_ptr(),0,null_mut(),0,2,null_mut(),&mut k,&mut disp);if r!=0{return Err(format!("startup registry: {r}"))}let cmd=startup_cmd().ok_or("cannot locate executable")?;let r=RegSetValueExW(k,name.as_ptr(),0,1,cmd.as_ptr().cast(),(cmd.len()*2) as u32);RegCloseKey(k);if r!=0{return Err(format!("startup registry write: {r}"))}}else{let r=RegOpenKeyExW(hkcu(),sub.as_ptr(),0,2,&mut k);if r==2{return Ok(())}if r!=0{return Err(format!("startup registry: {r}"))}let r=RegDeleteValueW(k,name.as_ptr());RegCloseKey(k);if r!=0&&r!=2{return Err(format!("startup registry delete: {r}"))}}Ok(())}}
#[derive(Clone,Copy,PartialEq,Eq)] enum Mode{Normal,Bench,Baked,Idle}
impl Mode{fn benchmark(self)->bool{self!=Self::Normal}}
struct App{
 // Field drop order keeps every native resource alive until its owner is released.
 dialog:Option<SettingsDialog>,volume:Option<Volume>,pet:Pet,dot:Dot,cursor:Cursor,scheduler:Scheduler,host:host::Host,
 settings:Settings,input:InputState,mode:Mode,paused:bool,dirty:bool,quit:bool,sleeping:bool,start:f64,last:f64,next:f64,next_probe:f64,last_repair:f64,last_tip:f64,next_bake_poll:f64,bake:BakeStatus,frames:u64,total:u64,worst:f64,shortest:f64,sleep_frames:u64,intervals:Vec<f64>,bench_drag:bool,bench_rolled:bool,
}
impl App{
 fn new(mode:Mode)->Result<Self,String>{
  let benchmark=mode.benchmark();let host=host::Host::new(benchmark)?;let mut pet=Pet::new(host.cat,host.yarn)?;let mut settings=if benchmark{Settings::default()}else{Settings::load().unwrap_or_default()};settings.updates=false;
  if benchmark{settings.pointer=PointerMode::System;settings.sounds=false;settings.baked=mode==Mode::Baked;}
  pet.config(&settings)?;let dot=Dot::new(host.dot)?;let scheduler=Scheduler::new().map_err(|e|e.to_string())?;
  let volume=if benchmark{None}else{Volume::new(host.control)};pet.set_audible(volume.as_ref().map_or(false,|v|v.audible()));let t=host::now();let mut app=Self{dialog:None,volume,pet,dot,cursor:Cursor::new(),scheduler,host,settings,input:InputState::default(),mode,paused:false,dirty:true,quit:false,sleeping:false,start:t,last:t-1./60.,next:t,next_probe:t,last_repair:t,last_tip:t,next_bake_poll:t,bake:BakeStatus::default(),frames:0,total:0,worst:0.,shortest:f64::INFINITY,sleep_frames:0,intervals:Vec::new(),bench_drag:false,bench_rolled:false};
  if !benchmark{host::listen(true)?;app.apply_pointer(false);app.tooltip("ready");}Ok(app)
 }
 fn tr<'a>(&self,zh:&'a str,en:&'a str)->&'a str{if self.settings.english{en}else{zh}}
 fn tooltip(&mut self,state:&str){let coat=if self.settings.english{COAT_EN}else{COAT_ZH}[usize::from(self.settings.coat.min(11))];self.host.tooltip(&format!("CatCursor Rust 0.2 · {coat} · {state}"));}
 fn hint(&self)->String{match self.bake.state{1=>format!("{} {}/{} ({}%)",self.tr("本地烘焙","Local baking"),self.bake.done,self.bake.total,if self.bake.total>0{100*self.bake.done/self.bake.total}else{0}),2=>self.tr("本地缓存已就绪","Local cache ready").into(),3=>self.tr("烘焙失败，使用实时渲染","Baking failed; using live rendering").into(),_=>String::new()}}
 fn refresh_dialog(&mut self){if self.dialog.is_some(){let hint=self.hint();let startup=startup_state();if let Some(d)=self.dialog.as_mut(){d.refresh(&self.settings,self.paused,startup,&hint);}}}
 fn open_dialog(&mut self){if let Some(d)=self.dialog.as_ref().filter(|d|d.is_open()){d.focus();return}let hint=self.hint();match SettingsDialog::open(HINSTANCE(self.host.instance),HWND(self.host.control),&self.settings,self.paused,startup_state(),&hint){Ok(d)=>self.dialog=Some(d),Err(e)=>host::message(&format!("Settings: {e}"))}}
 fn apply_pointer(&mut self,force:bool){if self.mode.benchmark(){return}let laser=!self.paused&&!self.input.dragging&&self.settings.pointer==PointerMode::Laser;if let Err(e)=self.cursor.apply(laser,self.settings.shapes,force){self.settings.pointer=PointerMode::System;let _=self.cursor.restore();host::message(&format!("Pointer unchanged or restored. {e}"));}if self.paused||self.input.dragging||self.settings.pointer!=PointerMode::SystemDot{self.dot.hide()}}
 fn apply_settings(&mut self,new:Settings){let mut new=new;new.updates=false;let old=self.settings;self.settings=new;if let Err(e)=self.pet.config(&self.settings){self.settings=old;let _=self.pet.config(&old);host::message(&e);return}if !self.settings.sounds{self.pet.stop()}self.apply_pointer(false);if let Err(e)=self.settings.save(){host::message(&format!("Settings could not be saved: {e}"));}self.dirty=true;self.refresh_dialog();}
 fn pause(&mut self){if self.mode.benchmark(){return}self.paused=!self.paused;self.input.set_paused(self.paused);self.pet.drag(false,host::now());if self.paused{let _=host::listen(false);self.pet.cancel_bake();self.pet.hide();self.pet.stop();self.pet.clear();self.dot.hide();self.scheduler.disarm();self.tooltip(self.tr("已暂停","Paused"));}else{if let Err(e)=host::listen(true){host::message(&e);self.paused=true;self.input.set_paused(true);}self.pet.reset();self.dirty=true;self.sleeping=false;}self.apply_pointer(false);self.refresh_dialog();}
 fn effects(&mut self,e:InputEffects,t:f64){self.dirty|=e.dirty;for a in e.actions{match a{InputAction::PawLeft=>self.pet.play(8,t),InputAction::PawRight=>self.pet.play(9,t),InputAction::PawBoth=>self.pet.play(10,t),InputAction::Roll=>self.pet.play(15,t),InputAction::DragStart=>{self.pet.drag(true,t);self.apply_pointer(false);},InputAction::Drop=>{self.pet.drag(false,t);self.apply_pointer(false);}}}}
 fn repair_overlay(&mut self){
  self.host.repair();if self.paused||self.total==0{return}
  let cat_missing=!host::is_visible(self.host.cat);
  let dot_missing=self.settings.pointer==PointerMode::SystemDot&&!self.input.dragging&&!host::is_visible(self.host.dot);
  if cat_missing{self.pet.reset();self.dirty=true;}if dot_missing{self.dot.hide();self.dirty=true;}
 }
 fn event(&mut self,e:Event){match e{
   Event::Quit=>self.quit=true,Event::Pause=>self.pause(),Event::Menu=>self.menu(),Event::Input(e,p,t)=>{if !self.paused{let f=self.input.apply(e,t,p);self.effects(f,t)}},
   Event::Repair=>self.repair_overlay(),Event::Resume|Event::Display=>{self.pet.reset();self.input.reset();self.pet.drag(false,host::now());self.dirty=true;self.dot.hide();self.apply_pointer(true);self.host.repair()},
   Event::TrayRestart=>{self.host.restore_tray();self.dirty=true},Event::Volume(up)=>{if !self.paused{let audible=self.volume.as_ref().map_or(false,|v|v.audible());self.pet.volume(up,audible,host::now());self.dirty=true}},Event::Mute=>{self.pet.set_audible(false);self.pet.stop()},Event::Device=>{if let Some(v)=self.volume.as_mut(){v.reattach()}self.pet.reset_audio_device();self.pet.set_audible(self.volume.as_ref().map_or(false,|v|v.audible()));},Event::Bake=>self.poll_bake(),
   Event::Settings(w,l)=>{if let Some(a)=SettingAction::decode(WPARAM(w),LPARAM(l)){match a{SettingAction::Pause=>self.pause(),SettingAction::Startup(on)=>{if let Err(e)=write_startup(on){host::message(&e)}self.refresh_dialog()},SettingAction::Closed(hwnd)=>{if self.dialog.as_ref().map(|d|d.hwnd())==Some(hwnd){self.dialog=None}},SettingAction::Updates(_)=>{},_=>{let mut new=self.settings;if a.apply(&mut new){self.apply_settings(new)}}}}},
 }}
 fn menu(&mut self){let mut a=vec![(1,self.tr("设置…","Settings…").into(),false),(2,if self.paused{self.tr("恢复","Resume")}else{self.tr("暂停","Pause")}.into(),false),(0,String::new(),false),(3,self.tr("激光光标","Laser cursor").into(),self.settings.pointer==PointerMode::Laser),(4,self.tr("系统指针","System pointer").into(),self.settings.pointer==PointerMode::System),(5,self.tr("系统指针和红点","System pointer + dot").into(),self.settings.pointer==PointerMode::SystemDot),(0,String::new(),false)];let names=if self.settings.english{COAT_EN}else{COAT_ZH};for(i,n)in names.iter().enumerate(){a.push((20+i,n.to_string(),self.settings.coat as usize==i));}a.extend([(0,String::new(),false),(6,self.tr("开机静默自启","Launch at login").into(),startup_state()),(7,self.tr("以管理员身份重启","Restart as administrator").into(),false),(8,self.tr("退出","Exit").into(),false)]);match self.host.show_menu(&a){Some(1)=>self.open_dialog(),Some(2)=>self.pause(),Some(id @ 3..=5)=>{let mut s=self.settings;s.pointer=PointerMode::from_index((id-3) as i32);self.apply_settings(s)},Some(6)=>{if let Err(e)=write_startup(!startup_state()){host::message(&e)}self.refresh_dialog()},Some(7)=>self.elevate(),Some(8)=>self.quit=true,Some(id @20..=31)=>{let mut s=self.settings;s.coat=(id-20)as u8;self.apply_settings(s)},_=>{}}}
 fn elevate(&mut self){use std::os::windows::ffi::OsStrExt;if let Ok(exe)=std::env::current_exe(){let path:Vec<u16>=exe.as_os_str().encode_wide().chain(Some(0)).collect();let r=unsafe{host::ShellExecuteW(self.host.control,host::wide("runas").as_ptr(),path.as_ptr(),host::wide("--elevated").as_ptr(),null(),1)};if r as usize>32{self.quit=true}}}
 fn poll_bake(&mut self){let before=self.bake;self.bake=self.pet.poll_bake();if before.state!=self.bake.state||before.done!=self.bake.done{if self.bake.state==2{self.dirty=true}if !self.mode.benchmark(){self.refresh_dialog()}}}
 fn benchmark_position(&mut self,t:f64)->(i32,i32){let u=t-self.start;if self.mode==Mode::Idle{return (if u>=18.{760}else{700},600)}let drag=(3.0..6.0).contains(&u);if drag!=self.bench_drag{self.bench_drag=drag;self.pet.drag(drag,t);}if u>=8.&&!self.bench_rolled{self.bench_rolled=true;self.pet.play(15,t)}((700.+350.*(u*4.).sin()) as i32,(600.+210.*(u*6.).sin()) as i32)}
 fn benchmark_finish(&self,t:f64)->Result<(),String>{let mut f=std::fs::File::create("benchmark.txt").map_err(|e|e.to_string())?;let mut intervals=self.intervals.clone();intervals.sort_by(|a,b|a.total_cmp(b));let pct=|q:f64|if intervals.is_empty(){0.}else{intervals[((intervals.len()-1)as f64*q).round()as usize]*1000.};writeln!(f,"seconds {:.4} frames {} fps {:.4} minimum_interval_ms {:.4}\np95_ms {:.4} p99_ms {:.4}\nmax_interval_ms {:.4}\nsleep_frames {}\nbaked_state {} (0 off, 1 baking, 2 ready, 3 failed)",t-self.start,self.total,self.total as f64/(t-self.start),self.shortest*1000.,pct(0.95),pct(0.99),pct(1.0),self.sleep_frames,self.bake.state).map_err(|e|e.to_string())?;if self.total==0||self.mode==Mode::Idle&&(self.sleep_frames!=0||self.pet.state().x!=760){return Err("benchmark invariants failed".into())}Ok(())}
 fn run(&mut self)->Result<(),String>{
  let interval: f64=1./60.;loop{
   let dialog=self.dialog.as_ref().filter(|d|d.is_open()).map(|d|d.hwnd());if drain_messages(64,dialog){self.quit=true;}for e in host::events(){self.event(e)}if self.quit{break}
   let t=host::now();if self.mode.benchmark()&&t-self.start>=(if self.mode==Mode::Idle{20.}else{10.}){return self.benchmark_finish(t)}
   if t>=self.next_bake_poll{self.next_bake_poll=t+0.25;self.poll_bake()}
   if !self.mode.benchmark()&&!self.cursor.alive(){let _=self.cursor.restore();return Err("cursor recovery stopped; application exits safely".into())}
   if !self.paused{
    if t-self.last_repair>=2.{self.repair_overlay();self.last_repair=t;}
    if self.sleeping&&t>=self.next_probe{self.next_probe=t+1.;if self.mode==Mode::Idle {if t-self.start>=18.{self.dirty=true}}else if !self.mode.benchmark(){if let Some(p)=host::cursor_pos(){if self.input.cursor_changed(p){let f=self.input.sample(p,None);self.effects(f,t);}}}}
    if self.dirty{if self.sleeping{self.frames=0;self.last_tip=t;self.worst=0.;self.next=t;self.sleeping=false;}self.dirty=false;}
    if !self.sleeping&&t>=self.next{
     let p=if self.mode.benchmark(){self.benchmark_position(t)}else{host::cursor_pos().unwrap_or_else(||{let p=self.pet.state();(p.x,p.y)})};
     if !self.mode.benchmark(){let pressed=unsafe{host::GetAsyncKeyState(1)}<0;let f=self.input.sample(p,Some(pressed));self.effects(f,t);}
     self.pet.set_audible(self.volume.as_ref().map_or(false,|v|v.audible()));let dt=(t-self.last).clamp(0.001,0.1);let period=self.pet.render(p,t,dt)?;
     if !self.mode.benchmark()&&self.settings.pointer==PointerMode::SystemDot&&!self.input.dragging{self.dot.show(p)?}else{self.dot.hide()}
     if self.total>0{let gap=t-self.last;self.shortest=self.shortest.min(gap);self.worst=self.worst.max(gap);if self.mode.benchmark(){self.intervals.push(gap)}}
     if self.mode==Mode::Idle&&(9.0..18.0).contains(&(t-self.start)){self.sleep_frames+=1}
     self.total+=1;self.frames+=1;self.last=t;self.next=t+interval.max(period);self.dirty=false;
     if period==0.{self.sleeping=true;self.next_probe=t+1.;self.pet.clear();self.scheduler.disarm();if !self.mode.benchmark(){self.tooltip(self.tr("熟睡中","Sleeping"));}}
     else if !self.mode.benchmark()&&t-self.last_tip>=2.{let tip=if self.bake.state==1{self.hint()}else{format!("{:.1} FPS · {:.0}ms",self.frames as f64/(t-self.last_tip),self.worst*1000.)};self.tooltip(&tip);self.frames=0;self.worst=0.;self.last_tip=t;}
    }
   }
   let now=host::now();let extra:Vec<HANDLE>=self.cursor.guard_handle().into_iter().collect();let wake=if self.paused||self.sleeping{
    // Active local bake polling only; truly idle pet uses ordinary one-second waits (no active timer).
    let timeout=if self.paused&&self.bake.state!=1{None}else if self.bake.state==1{Some(Duration::from_millis(250))}else{Some(Duration::from_secs(1))};self.scheduler.wait_idle(timeout,&extra)
   }else{self.scheduler.wait(Some(Duration::from_secs_f64((self.next-now).max(0.))),&extra)}.map_err(|e|e.to_string())?;
   if matches!(wake,Wake::External(_)){let _=self.cursor.restore();return Err("cursor recovery exited".into())}
  }Ok(())
 }
}
impl Drop for App{fn drop(&mut self){self.dialog.take();self.volume.take();let _=host::listen(false);self.pet.cancel_bake();self.pet.stop();self.pet.hide();self.dot.hide();let _=self.cursor.restore();}}
pub fn entry()->i32{
 let args:Vec<String>=std::env::args().skip(1).collect();if args.first().map(String::as_str)==Some("--guard"){return crate::cursor::guard_entry(&args[1..])}if args.first().map(String::as_str)==Some("--restore"){return if crate::cursor::restore_scheme(){0}else{1}}
 let mode=match args.first().map(String::as_str){Some("--benchmark")=>Mode::Bench,Some("--benchmark-baked"|"--benchmark-30")=>Mode::Baked,Some("--benchmark-idle")=>Mode::Idle,Some("--startup"|"--elevated")|None=>Mode::Normal,_=>{host::message("Unknown command. Use --benchmark, --benchmark-baked, --benchmark-idle, or --restore.");return 2}};
 let run=||->Result<(),String>{let _single=Single::get(mode.benchmark(),args.first().map(String::as_str)==Some("--elevated"))?;let _com=Com::new()?;let mut app=App::new(mode)?;app.run()};
 match std::panic::catch_unwind(run){Ok(Ok(()))=>0,Ok(Err(e))=>{if mode.benchmark(){let _=std::fs::write("benchmark-error.txt",&e);}else{host::message(&e)}1},Err(_)=>{if !mode.benchmark(){host::message("CatCursor Rust stopped safely. Cursor recovery is armed when needed.")}1}}
}
