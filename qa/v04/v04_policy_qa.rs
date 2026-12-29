#![allow(dead_code,non_snake_case)]
// Independent integration probe. Imports candidate modules directly; no duplicate renderer,
// no fake frame, no actual system cursor modification, no audio or public network.
#[path="../src/config.rs"]mod config;
#[path="../src/desktop_policy.rs"]mod desktop_policy;
#[path="../src/input.rs"]mod input;
#[path="../src/pump.rs"]mod pump;
#[path="../src/host.rs"]mod host;
#[path="../src/gesture.rs"]mod gesture;
#[path="../src/motion.rs"]mod motion;
#[path="../src/cache.rs"]mod cache;
#[path="../src/draw_sink.rs"]mod draw_sink;
#[path="../src/pose.rs"]mod pose;
#[path="../src/rig_engine.rs"]mod rig_engine;
#[path="../src/rig_draw.rs"]mod rig_draw;
#[path="../src/standard_paint.rs"]mod standard_paint;
#[path="../src/animals_gen.rs"]mod animals_gen;
#[path="../src/animal_hooks.rs"]mod animal_hooks;
#[path="../src/species_hooks.rs"]mod species_hooks;
#[path="../src/panda_hooks.rs"]mod panda_hooks;
#[path="../src/dog_exact.rs"]mod dog_exact;
#[path="../src/retriever_exact.rs"]mod retriever_exact;
#[path="../src/small_exact.rs"]mod small_exact;
#[path="../src/clip_index.rs"]mod clip_index;
#[path="../src/yarn_draw.rs"]mod yarn_draw;
#[path="../src/rig_render.rs"]mod rig_render;
#[path="../src/render.rs"]mod render;
#[path="../src/d2d.rs"]mod d2d;
#[path="v04_qa_support/updates.rs"]mod updates;
use config::{Settings,RateMode,PointerMode};
use desktop_policy::{FullscreenFacts,Foreground,Rect,quiet_transition,is_fullscreen_window,effective_hz,normalize_refresh,advance_deadline};
use render::Clip;
use motion::{Motion,Screen,Step};
use std::{fs,path::Path};
fn rect(l:i32,t:i32,r:i32,b:i32)->Rect{Rect{left:l,top:t,right:r,bottom:b}}
fn settings(root:&Path){
 let old=root.join("legacy");let new=root.join("new/preferences.txt");
 let old_bytes=b"rabbit\r\n55\r\n0\r\nfps=30\r\nsounds=0\r\nopacity=42\r\npointer=2\r\nupdates=0\r\nlanguage=en\r\n";
 fs::write(&old,old_bytes).unwrap();
 let mut got=Settings::load_from_paths(&new,&old).unwrap();
 assert_eq!((got.coat,got.size,got.shapes,got.sounds,got.opacity,got.pointer,got.updates,got.english),(11,55,false,false,42,PointerMode::SystemDot,false,true));
 assert_eq!((got.rate,got.baked,got.auto_quiet),(RateMode::Fps60,true,true));
 assert!(!new.exists());assert_eq!(fs::read(&old).unwrap(),old_bytes);
 for rate in [RateMode::Auto,RateMode::Fps60,RateMode::Fps30]{for baked in [false,true]{for quiet in [false,true]{for updates in [false,true]{
  got.rate=rate;got.baked=baked;got.auto_quiet=quiet;got.updates=updates;
  got.save_to(&new).unwrap();assert_eq!(Settings::load_from_paths(&new,&old).unwrap(),got);
  assert_eq!(fs::read(&old).unwrap(),old_bytes);
 }}}}
 let s=Settings::parse("black\n78\n1\nfps=30\nbaked=0\nrate=30\nautoquiet=garbage\nupdates=0\n");
 assert_eq!((s.rate,s.baked,s.auto_quiet,s.updates),(RateMode::Fps30,false,true,false));
 assert!(Settings::load_from_paths(&root.join("absent"),&root.join("missing")).is_ok());
 let bad=root.join("bad");fs::write(&bad,[0xff,0x00]).unwrap();
 assert!(Settings::load_from_paths(&bad,&old).is_err());assert_eq!(fs::read(&bad).unwrap(),[0xff,0x00]);
 let too_big=root.join("too-big");fs::write(&too_big,vec![b'a';65537]).unwrap();assert!(Settings::load_from_paths(&too_big,&old).is_err());
 // Force a real save failure by using a file as the supposed parent directory.
 let occupied=root.join("occupied");fs::write(&occupied,b"keep").unwrap();
 assert!(got.save_to(&occupied.join("preferences.txt")).is_err());assert_eq!(fs::read(&occupied).unwrap(),b"keep");
 println!("PASS settings: 24 independent rate/bake/quiet/update combinations, exact old bytes, read/write and corruption/failure");
}
fn quiet(){
 // Deliberately negative x and y to exercise secondary monitor geometry.
 let m=rect(-2560,-1440,0,0);let f=FullscreenFacts{valid:true,visible:true,bounds:m,monitor:m,..Default::default()};
 assert!(is_fullscreen_window(f));assert!(is_fullscreen_window(FullscreenFacts{bounds:rect(-2558,-1438,-2,-2),..f}));
 assert!(!is_fullscreen_window(FullscreenFacts{bounds:rect(-2557,-1440,0,0),..f}));
 assert!(is_fullscreen_window(FullscreenFacts{caption:true,maximized:false,..f}));
 for bad in [FullscreenFacts{caption:true,maximized:true,..f},FullscreenFacts{cloaked:true,..f},FullscreenFacts{iconic:true,..f},FullscreenFacts{shell:true,..f},FullscreenFacts{own:true,..f},FullscreenFacts{visible:false,..f},FullscreenFacts{valid:false,..f},FullscreenFacts{monitor:rect(0,0,0,0),..f}]{
  assert!(!is_fullscreen_window(bad));
 }
 let mut q=false;let apply=|q:&mut bool,paused,enabled,fg|{if let Some(v)=quiet_transition(*q,paused,enabled,fg){*q=v;}};
 apply(&mut q,false,true,Foreground::Fullscreen);assert!(q);
 apply(&mut q,false,true,Foreground::Own);assert!(q);
 apply(&mut q,true,true,Foreground::Fullscreen);assert!(q);
 apply(&mut q,true,true,Foreground::Other);assert!(!q); // still manually paused by caller
 apply(&mut q,true,true,Foreground::Fullscreen);assert!(!q);
 apply(&mut q,false,true,Foreground::Fullscreen);assert!(q);
 apply(&mut q,false,false,Foreground::Own);assert!(!q);
 let actual=desktop_policy::observe_foreground();let mon=desktop_policy::monitor_at((-1,-1));let hz=desktop_policy::query_monitor_hz(mon);
 assert!((30..=120).contains(&hz));println!("PASS quiet: observed host foreground={actual:?}, display cap={hz}; real exclusive fullscreen not asserted");
}
fn pacing(){
 for (raw,want) in [(0,60),(23,60),(24,30),(29,30),(30,30),(54,54),(55,60),(65,60),(66,66),(90,90),(120,120),(121,120),(500,120),(501,60)]{
  assert_eq!(normalize_refresh(raw),want);
  assert_eq!(effective_hz(RateMode::Auto,raw,true),want);
  assert_eq!(effective_hz(RateMode::Auto,raw,false),60);
  assert_eq!(effective_hz(RateMode::Fps30,raw,true),30);
  assert_eq!(effective_hz(RateMode::Fps60,raw,false),60);
 }
 for hz in [30.,60.,120.]{
  let dt=1./hz;
  let slow=advance_deadline(100.,dt,dt,100.251);
  assert!(slow>100.251 && slow<=100.251+dt+1e-9);
  assert!((advance_deadline(100.,dt,0.2,100.01)-100.2).abs()<1e-9);
 }
 println!("PASS rate: 70 cap decisions, missed-slot and slow-clip cadence");
}
fn step(m:&mut Motion,c:&mut cache::FrameCache,s:Screen,p:(i32,i32),t:f64,dt:f64)->Step{
 m.tick(p,t,dt,s,0,78,100,false,|id,a|c.frame(id,a)).expect("actual production motion/render")
}
fn rest(c:&mut cache::FrameCache,screen:Screen,p:(i32,i32))->(Motion,Step,f64){
 let mut m=Motion::default();
 let mut last=step(&mut m,c,screen,p,0.,1./60.);
 for n in 1..=540{last=step(&mut m,c,screen,p,n as f64/60.,1./60.);}
 assert_eq!(last.clip,Clip::Sleep);assert_eq!(last.period,0.);
 (m,last,9.)
}
fn sleep(){
 let mut c=cache::FrameCache::new();let p=(-1400,-500);
 let s=Screen{key:1,left:-1920,top:-1080,right:0,bottom:0,dpi:1.};
 // Actual motion cadence must reflect cap on active clips, not just policy math.
 for hz in [30u32,60,120]{
  let mut active=Motion::default();active.set_cap_hz(hz);
  let first=step(&mut active,&mut c,s,p,0.,1./60.);
  assert!((first.period-1./f64::from(hz)).abs()<1e-12);
  let sit=step(&mut active,&mut c,s,p,1.2,0.1);assert_eq!(sit.clip,Clip::Sit);assert_eq!(sit.period,1./12.);
 }

 let(mut m,asleep,t)=rest(&mut c,s,p);
 // Move away from sleeping pet so native pointer-clearance correction cannot mask jitter policy.
 let sign=if asleep.cat.x>=p.0 as f64{-1}else{1};
 let tiny=step(&mut m,&mut c,s,(p.0+4*sign,p.1),t+0.25,0.1);
 assert_eq!(tiny.clip,Clip::Sleep);assert_eq!(tiny.period,0.);
 assert!((tiny.cat.x-asleep.cat.x).abs()<1e-8&&(tiny.cat.y-asleep.cat.y).abs()<1e-8,"tiny movement must not move sleeping pet");
 let mut q=tiny;for i in 5..=7{q=step(&mut m,&mut c,s,(p.0+i*sign,p.1),t+0.25+(i-4)as f64*0.1,0.1);}
 assert_eq!(q.clip,Clip::Wake);assert!(q.period>0.);
 let slow=step(&mut m,&mut c,s,(p.0+7*sign,p.1),t+1.10,0.1);assert_eq!(slow.clip,Clip::Wake,"slow wake retains full animation");
 let jump=step(&mut m,&mut c,s,(p.0+60*sign,p.1),t+1.12,0.02);assert_eq!(jump.clip,Clip::Wake);
 let after=step(&mut m,&mut c,s,(p.0+60*sign,p.1),t+1.48,0.1);assert_ne!(after.clip,Clip::Wake,"fast move upgrades slow wake");
 let(mut m,_,t)=rest(&mut c,s,p);
 let fast=step(&mut m,&mut c,s,(p.0+40,p.1),t+0.02,0.02);assert_eq!(fast.clip,Clip::Wake);
 let fast_end=step(&mut m,&mut c,s,(p.0+40,p.1),t+0.37,0.1);assert_ne!(fast_end.clip,Clip::Wake);
 let s2=Screen{dpi:2.,..s};let(mut m,a,t)=rest(&mut c,s2,p);
 let sign2=if a.cat.x>=p.0 as f64{-1}else{1};
 let logical4=step(&mut m,&mut c,s2,(p.0+8*sign2,p.1),t+0.5,0.1);assert_eq!(logical4.clip,Clip::Sleep);assert!((logical4.cat.x-a.cat.x).abs()<1e-8&&(logical4.cat.y-a.cat.y).abs()<1e-8);
 let logical6=step(&mut m,&mut c,s2,(p.0+12*sign2,p.1),t+0.8,0.1);assert_eq!(logical6.clip,Clip::Wake);
 assert!(m.trigger(14,t+0.9).is_some());let interrupted=step(&mut m,&mut c,s2,(p.0+12*sign2,p.1),t+0.91,0.01);
 assert_eq!(interrupted.clip,Clip::Meow,"explicit animation must interrupt waking");
 drop(c);println!("PASS sleep: 1x and 2x logical jitter, slow wake, fast wake, upgrade/interruption, actual crop animation");
}
fn main(){
 let root=std::env::args_os().nth(1).expect("exclusive fixture directory");
 let root=Path::new(&root);fs::create_dir(root).expect("exclusive fixture directory");
 settings(root);quiet();pacing();sleep();updates::qa_v04_injected(root);println!("V04_POLICY_QA_PASS");
}
