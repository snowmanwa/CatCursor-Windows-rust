//! QA-only trace for the actual normal app and real baked mode transition.
//! No user paths, coordinates, personal data, or frame contents saved.
//! Explicit command line only. Never compiled into a release.
use std::{sync::{Mutex,OnceLock},time::Instant,io::Write,fs::OpenOptions,ffi::c_void};
#[derive(Clone,Copy)] pub struct Plan{pub cold:bool,pub x:i32,pub y:i32,pub seconds:f64}
struct State{start:Instant,last:f64,toggled:bool,ready_at:Option<f64>}
static PLAN:OnceLock<Plan>=OnceLock::new();
static STATE:OnceLock<Mutex<State>>=OnceLock::new();
static ONCE:OnceLock<Mutex<std::collections::HashSet<&'static str>>>=OnceLock::new();
pub fn configure(args:&[String])->Result<(),String>{
 let cold=match args.first().map(String::as_str){Some("--qa-small-bake-cold")=>true,Some("--qa-small-bake-warm")=>false,_=>return Ok(())};
 if args.len()!=4{return Err("qa mode requires monitor-center x y seconds".into())}
 let x=args[1].parse::<i32>().map_err(|_|"invalid monitor x")?;
 let y=args[2].parse::<i32>().map_err(|_|"invalid monitor y")?;
 let seconds=args[3].parse::<f64>().map_err(|_|"invalid seconds")?;
 if !seconds.is_finite()||!(10.0..=900.0).contains(&seconds){return Err("invalid duration".into())}
 let _=PLAN.set(Plan{cold,x,y,seconds});
 let _=STATE.set(Mutex::new(State{start:Instant::now(),last:-1.,toggled:false,ready_at:None}));
 std::fs::write("memory-startup.csv","label,elapsed,private_mib,working_mib,cpu_s,handles\n").map_err(|e|e.to_string())?;
 std::fs::write("bake-lifecycle.csv","seconds,phase,baked_enabled,baked_state,done,total,dpi,scale,frames,private_mib,working_mib,cpu_s,handles,cache_entries,cache_pixel_bytes,cache_alloc_bytes,live_session,disk_ready\n").map_err(|e|e.to_string())?;
 mark("process-entry");Ok(())
}
pub fn config()->Option<Plan>{PLAN.get().copied()}
pub fn pointer(t:f64)->Option<(i32,i32)>{let p=config()?;Some((p.x+(145.*(t*4.).sin())as i32,p.y+(95.*(t*6.).sin())as i32))}
#[repr(C)]#[derive(Default)]struct Counters{cb:u32,faults:u32,peak_ws:usize,ws:usize,peak_paged:usize,paged:usize,peak_nonpaged:usize,nonpaged:usize,pagefile:usize,peak_pagefile:usize,private:usize}
#[repr(C)]#[derive(Default)]struct FileTime{lo:u32,hi:u32}
impl FileTime{fn secs(&self)->f64{(((self.hi as u64)<<32)|self.lo as u64)as f64/1e7}}
#[link(name="kernel32")]extern "system"{fn GetCurrentProcess()->*mut c_void;fn K32GetProcessMemoryInfo(p:*mut c_void,m:*mut Counters,n:u32)->i32;fn GetProcessHandleCount(p:*mut c_void,n:*mut u32)->i32;fn GetProcessTimes(p:*mut c_void,creation:*mut FileTime,exit:*mut FileTime,kernel:*mut FileTime,user:*mut FileTime)->i32;}
fn snapshot()->Option<(f64,f64,f64,u32)>{unsafe{let p=GetCurrentProcess();let mut m=Counters::default();m.cb=std::mem::size_of::<Counters>()as u32;let mut h=0;let(mut a,mut b,mut c,mut d)=(FileTime::default(),FileTime::default(),FileTime::default(),FileTime::default());if K32GetProcessMemoryInfo(p,&mut m,std::mem::size_of::<Counters>()as u32)==0||GetProcessTimes(p,&mut a,&mut b,&mut c,&mut d)==0||GetProcessHandleCount(p,&mut h)==0{return None}Some((m.private as f64/1048576.,m.ws as f64/1048576.,c.secs()+d.secs(),h))}}
pub fn mark(label:&'static str){if config().is_none(){return}if let Some(s)=STATE.get(){let guard=s.lock().unwrap_or_else(|e|e.into_inner());if let Some((p,w,c,h))=snapshot(){if let Ok(mut f)=OpenOptions::new().append(true).open("memory-startup.csv"){let _=writeln!(f,"{label},{:.3},{p:.3},{w:.3},{c:.5},{h}",guard.start.elapsed().as_secs_f64());}}}}
pub fn once(label:&'static str){if config().is_none(){return}let fresh=ONCE.get_or_init(||Mutex::new(std::collections::HashSet::new())).lock().unwrap_or_else(|e|e.into_inner()).insert(label);if fresh{mark(label)}}
pub fn tick(elapsed:f64,baked:bool,state:i32,done:i32,total:i32,dpi:f64,scale:f64,frames:u64,stats:impl FnOnce()->(usize,usize,usize,bool,bool))->(bool,bool){
 let Some(plan)=config()else{return(false,false)};let mut q=STATE.get().unwrap().lock().unwrap_or_else(|e|e.into_inner());
 let toggle=plan.cold&&!q.toggled&&elapsed>=20.;if toggle{q.toggled=true}
 let ready=baked&&state==2&&done==1698&&total==1698;if ready&&q.ready_at.is_none(){q.ready_at=Some(elapsed);}
 let phase=if plan.cold{if ready{"cold_ready"}else if q.toggled{"cold_baking"}else{"live"}}else if ready{"warm_ready"}else{"warm_wait"};
 let stop=if plan.cold{q.ready_at.is_some_and(|v|elapsed-v>=90.)||elapsed>=plan.seconds}else{q.ready_at.is_some_and(|v|elapsed-v>=plan.seconds)||elapsed>=plan.seconds+120.};
 if elapsed-q.last>=0.25||toggle||stop{q.last=elapsed;let stats=stats();if let Some((p,w,c,h))=snapshot(){if let Ok(mut f)=OpenOptions::new().append(true).open("bake-lifecycle.csv"){let _=writeln!(f,"{elapsed:.3},{phase},{},{state},{done},{total},{dpi},{scale},{frames},{p:.3},{w:.3},{c:.5},{h},{},{},{},{},{}",u8::from(baked),stats.0,stats.1,stats.2,u8::from(stats.3),u8::from(stats.4));}}}
 (toggle,stop)
}
