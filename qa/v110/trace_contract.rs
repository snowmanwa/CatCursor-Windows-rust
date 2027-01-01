//! Independent v1.1 interaction regression; compiled only in QA after actual EXE build.
//! baseline_input.rs is fetched from the immutable v1.0.1 Git object in CI.
#[path="baseline_input.rs"] mod old;
use crate::input::{InputEvent as E, InputState as S};
#[derive(Clone,Copy,Debug)] enum Event { Move,Down,Up,Right,Middle,Wheel(i16,bool),Touch,Sample(Option<bool>),Pause(bool),Reset }
fn current(e:Event)->E{ match e {Event::Move=>E::Move,Event::Down=>E::LeftDown,Event::Up=>E::LeftUp,Event::Right=>E::RightDown,Event::Middle=>E::MiddleDown,Event::Wheel(delta,horizontal)=>E::Wheel{delta,horizontal},Event::Touch=>E::TouchScroll,_=>unreachable!()} }
fn prior(e:Event)->old::InputEvent{use old::InputEvent as B;match e {Event::Move=>B::Move,Event::Down=>B::LeftDown,Event::Up=>B::LeftUp,Event::Right=>B::RightDown,Event::Middle=>B::MiddleDown,Event::Wheel(delta,horizontal)=>B::Wheel{delta,horizontal},Event::Touch=>B::TouchScroll,_=>unreachable!()} }
fn names<T:std::fmt::Debug>(a:T)->String{format!("{a:?}")}
fn apply(s:&mut S,e:Event,t:f64,p:(i32,i32),dpi:f64)->crate::input::InputEffects{
    match e{Event::Sample(pressed)=>s.sample_with_context(p,t,dpi,pressed),Event::Pause(v)=>{s.set_paused(v);Default::default()},Event::Reset=>{s.reset();Default::default()},_=>s.apply_with_context_buttons(current(e),t,p,dpi,0.5,false)}
}
fn apply_old(s:&mut old::InputState,e:Event,t:f64,p:(i32,i32))->old::InputEffects{
    match e{Event::Sample(pressed)=>s.sample(p,pressed),Event::Pause(v)=>{s.set_paused(v);Default::default()},Event::Reset=>{s.reset();Default::default()},_=>s.apply(prior(e),t,p)}
}
fn assert_off(s:&mut S,b:&mut old::InputState,e:Event,t:f64,p:(i32,i32),dpi:f64,n:usize){
    let a=apply(s,e,t,p,dpi);let o=apply_old(b,e,t,p);
    assert_eq!((a.dirty,names(&a.actions),s.held,s.dragging,s.paused),(o.dirty,names(&o.actions),b.held,b.dragging,b.paused),"classic v1.0.1 step {n}: {e:?} {t} {p:?} dpi={dpi}");
    assert_eq!(s.hold_deadline(),None,"classic must not schedule new maintenance");
}
#[test] fn classic_trace_exact(){
    let mut s=S::default();let mut b=old::InputState::default();s.set_enhanced(false);
    let all=[Event::Move,Event::Down,Event::Up,Event::Right,Event::Middle,Event::Wheel(120,false),Event::Wheel(-1,true),Event::Wheel(0,false),Event::Touch,Event::Sample(Some(true)),Event::Sample(Some(false)),Event::Sample(None),Event::Pause(true),Event::Pause(false),Event::Reset];
    let mut seed=0xc4c6ad8a_u32;
    for n in 0..6000usize{
      seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);let e=all[(seed as usize)%all.len()];
      seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);let dx=((seed>>12)%17)as i32-8;
      seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);let dy=((seed>>16)%17)as i32-8;
      let origin=match n/400%3{0=>(-1920,80),1=>(1920,-240),_=>(700,300)};
      let p=(origin.0+dx,origin.1+dy);let dpi=[1.,1.25,1.5,1.75,2.][n/100%5];
      assert_off(&mut s,&mut b,e,n as f64*0.011,p,dpi,n);
    }
    // Directed missed raw release, drag threshold and repeated down.
    for (i,(e,p)) in [(Event::Reset,(0,0)),(Event::Down,(0,0)),(Event::Sample(Some(true)),(2,0)),(Event::Sample(Some(true)),(3,0)),(Event::Sample(Some(false)),(3,0)),(Event::Up,(3,0))].into_iter().enumerate(){
      assert_off(&mut s,&mut b,e,70.+i as f64*0.025,p,2.,6000+i);
    }
    println!("QA_V110_CLASSIC_EXACT 6006 events; raw action order/dirty/held/drag/paused match v1.0.1, no new deadline");
}
fn scene(dpi:f64,seq:&[(Event,f64,(i32,i32),&str)])->S{
 let mut s=S::default();s.set_enhanced(true);
 for (i,&(e,t,p,expected)) in seq.iter().enumerate(){
   let a=apply(&mut s,e,t,p,dpi);
   assert_eq!(names(a.actions),expected,"enhanced step {i}: {e:?}, t={t}, p={p:?}, DPI={dpi}");
   println!("TRACE {dpi} {i} {e:?} {t:.3} {p:?} {expected} deadline={:?} held={} drag={}",s.hold_deadline(),s.held,s.dragging);
 }
 s
}
#[test]fn enhanced_tap_grip_and_lost_input(){
 use Event::*;
 for dpi in [1.0_f64,1.25,1.5,1.75,2.]{
  let p=(1000,300);let below=(p.0+(4.*dpi).floor() as i32,p.1);let over=(p.0+(5.*dpi).ceil() as i32,p.1);
  // release-latency single + double; duplicate/no-pending Up inert.
  let s=scene(dpi,&[(Down,1.,p,"[]"),(Down,1.01,p,"[]"),(Up,1.08,p,"[PawLeft]"),(Up,1.09,p,"[]"),(Down,1.25,p,"[]"),(Up,1.32,p,"[DoubleTap]"),(Down,1.40,p,"[]"),(Up,1.48,p,"[PawLeft]")]);
  assert!(!s.held&&!s.dragging);
  // proper static grip uses observed button state at actual hold deadline.
  let s=scene(dpi,&[(Down,2.,p,"[]"),(Sample(Some(true)),2.17,p,"[]"),(Sample(Some(true)),2.181,p,"[DragStart]"),(Sample(Some(true)),2.4,p,"[]"),(Up,2.42,p,"[Drop]"),(Up,2.44,p,"[]")]);assert!(!s.held&&!s.dragging&&s.hold_deadline().is_none());
  // Out and back trajectory must stay grip; release-only or duplicated Up must not replay a tap.
  scene(dpi,&[(Down,3.,p,"[]"),(Move,3.02,below,"[]"),(Move,3.04,over,"[DragStart]"),(Move,3.06,p,"[]"),(Up,3.08,p,"[Drop]"),(Up,3.12,p,"[]")]);
  scene(dpi,&[(Down,4.,p,"[]"),(Up,4.2,p,"[]"),(Down,4.3,p,"[]"),(Up,4.32,over,"[]")]);
  // Missing raw release repaired by queried button; delayed pending release does not manufacture a tap.
  scene(dpi,&[(Down,5.,p,"[]"),(Sample(Some(false)),5.04,p,"[]"),(Sample(Some(false)),5.081,p,"[]"),(Down,5.3,p,"[]"),(Sample(Some(true)),5.481,p,"[DragStart]"),(Sample(Some(false)),5.50,p,"[Drop]"),(Up,5.52,p,"[]")]);
  // Pause resets pending; right/middle/wheel still dispatch normal interactions.
  scene(dpi,&[(Down,6.,p,"[]"),(Pause(true),6.01,p,"[]"),(Up,6.02,p,"[]"),(Pause(false),6.03,p,"[]"),(Up,6.04,p,"[]"),(Right,6.1,p,"[PawRight]"),(Middle,6.2,p,"[PawBoth]"),(Wheel(-120,true),6.3,p,"[Roll]"),(Touch,6.4,p,"[Roll]")]);
 }
 // Held logical primary on swapped-button system, no change to system mouse.
 let mut s=S::default();s.set_enhanced(true);
 let p=(20,20);let a=s.apply_with_context_buttons(E::RightDown,10.,p,1.,0.5,true);assert_eq!(names(a.actions),"[]");
 let a=s.apply_with_context_buttons(E::RightUp,10.05,p,1.,0.5,true);assert_eq!(names(a.actions),"[PawLeft]");
 assert!(s.hold_deadline().is_none());
 println!("QA_V110_ENHANCED_TRACE five DPI scales; single/double, hold, motion, duplicate/missing Up, pause, secondary/roll and swapped primary");
}

#[test]fn orbit_independent_geometry(){
 use crate::orbit::{OrbitDetector,OrbitSignal};
 use std::f64::consts::TAU;
 let mut tested=0;
 for hz in [30.0_f64,60.,120.]{for size in [55.0_f64,78.,116.]{for target in [3u8,4,5]{for sign in [-1.,1.]{
   let mut d=OrbitDetector::with_target(target);
   let period=0.48;let radius=size*0.58;let mut hit=None;
   for i in 0..=((f64::from(target)+0.35)*period*hz).ceil() as usize{
     let t=i as f64/hz;let phase=TAU*t/period*sign;
     let point=(600.+radius*phase.cos(),460.+radius*phase.sin());
     if let OrbitSignal::Trigger{clockwise,laps}=d.sample(point,t,size){
      assert_eq!(laps,target);assert_eq!(clockwise,sign>0.);
      assert!(hit.is_none(),"repeat trigger");hit=Some(t/period);break;
     }
   }
   let lap=hit.expect("complete same-direction circle must trigger");
   assert!(lap>=f64::from(target)-0.18&&lap<=f64::from(target)+0.35,"trigger at {lap} instead of target {target}");
   println!("ORBIT {hz} {size} {target} {sign}: {lap:.3} laps");tested+=1;
 }}}}
 assert_eq!(tested,54);
 // No reaction from straight lines, rapid left-right, isolated two laps,
 // interrupted circle, reset/cross-monitor (host resets detector separately).
 for variant in 0..5{
  let mut d=OrbitDetector::with_target(3);
  for i in 0..220{
   let t=i as f64/60.;let phase=TAU*t/0.48;
   let point=match variant {
    0=>(300.+i as f64,300.),
    1=>(300.+42.*phase.sin(),300.),
    2=>{let v=phase.min(TAU*2.7);(300.+42.*v.cos(),300.+42.*v.sin())},
    3=>{if i%48==0{d.reset();}(300.+42.*phase.cos(),300.+42.*phase.sin())},
    _=>{let v=TAU*((t/0.48)%2.);let v=if v>TAU{2.*TAU-v}else{v};(300.+42.*v.cos(),300.+42.*v.sin())}
   };
   assert!(!matches!(d.sample(point,t,78.),OrbitSignal::Trigger{..}),"negative fixture {variant}, step {i}");
  }
 }
 println!("QA_V110_ORBIT_GEOMETRY 54 positive direction/size/timing fixtures and 5 independent negative trajectories");
}
