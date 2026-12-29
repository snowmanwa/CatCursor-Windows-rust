//! Pure Rust motion, interaction and timing port based on the upstream MIT Pet state machine.
//! Rendering and OS presentation are supplied separately so behavior is testable on Linux.
use std::{f64::consts::{PI,TAU},rc::Rc};
use crate::{gesture::{Kind,ShakeDetector},render::{self,Clip,Frame}};
#[derive(Debug,Clone,Copy,PartialEq)] pub struct Screen{pub key:usize,pub left:i32,pub top:i32,pub right:i32,pub bottom:i32,pub dpi:f64}
impl Screen{pub fn scale(&self,size:u16)->f64{self.dpi.clamp(0.5,8.)*f64::from(size)/200.}}
#[derive(Debug,Clone,Copy)] struct Action{clip:Clip,start:f64,duration:f64}
#[derive(Debug,Default,Clone,Copy,PartialEq,Eq)] pub struct SoundCue{pub stop_happy:bool,pub start_happy:bool}
pub struct Draw{pub id:u32,pub scale:f64,pub frame:Rc<Frame>,pub x:f64,pub y:f64,pub alpha:u8}
pub struct Step{pub cat:Draw,pub yarn:Option<Draw>,pub period:f64,pub clip:Clip,pub cues:SoundCue}
pub struct Motion{
 pub last:(i32,i32),pub drag:bool,pub dpi:f64,
 screen:Option<Screen>,x:f64,y:f64,angle:f64,phase:f64,last_move:f64,action:Option<Action>,ball_x:f64,ball_y:f64,vx:f64,vy:f64,spin:f64,released:f64,wake:f64,flipped:bool,
 shake:ShakeDetector,gesture:Option<(f64,f64,f64)>,gesture_ready:f64,turn_sound:bool,
}
impl Default for Motion{fn default()->Self{Self{last:(0,0),drag:false,dpi:1.,screen:None,x:0.,y:0.,angle:-PI/4.,phase:0.,last_move:0.,action:None,ball_x:0.,ball_y:0.,vx:0.,vy:0.,spin:0.,released:-10.,wake:-10.,flipped:false,shake:ShakeDetector::default(),gesture:None,gesture_ready:-10.,turn_sound:false}}}
fn bounded(v:f64,a:f64,b:f64)->f64{if a<=b{v.clamp(a,b)}else{(a+b)*0.5}}
// std::remainder uses the nearest integer with ties-to-even, not signed modulo.
fn wrap(v:f64)->f64{v-TAU*(v/TAU).round_ties_even()}
fn active(a:Option<Action>,t:f64)->bool{a.is_some_and(|a|t-a.start<a.duration)}
impl Motion{
 pub fn reset_screen(&mut self){self.screen=None;self.reset_gesture();self.released=-10.;}
 fn reset_gesture(&mut self){self.shake.reset();self.gesture=None;self.gesture_ready=-10.;}
 pub fn stop_happy(&mut self){self.turn_sound=false;}
 pub fn play(&mut self,clip:Clip,duration:f64,t:f64)->SoundCue{let stop=self.turn_sound&&clip!=Clip::Purr360;if stop{self.turn_sound=false;}self.action=Some(Action{clip,start:t,duration});self.last_move=t;self.wake=-10.;SoundCue{stop_happy:stop,start_happy:false}}
 // The desktop app's actual input durations differ from some nominal rig clip lengths.
 // Loading is baked/preview-only upstream, not a hidden user input action.
 pub fn trigger(&mut self,action:i32,t:f64)->Option<SoundCue>{
  if !t.is_finite(){return None}
  let(clip,seconds)=match action{8=>(Clip::PawLeft,0.42),9=>(Clip::PawRight,0.42),10=>(Clip::PawBoth,0.52),14=>(Clip::Meow,1.1),15=>(Clip::Roll,0.64),_=>return None};
  if action==8{self.reset_gesture();}
  if clip==Clip::Roll&&self.action.is_some_and(|a|a.clip==Clip::Roll&&t-a.start<a.duration){return None}
  Some(self.play(clip,seconds,t))
 }
 pub fn set_drag(&mut self,held:bool,t:f64){if !held&&self.drag{self.drag=false;self.released=t;self.last_move=t;self.reset_gesture();}else if held&&!self.drag{self.drag=true;self.shake.reset();self.gesture=None;}}
 pub fn tick<F>(&mut self,p:(i32,i32),t:f64,dt:f64,screen:Screen,coat:u8,size:u16,opacity:u8,voice:bool,mut frame:F)->Result<Step,String> where F:FnMut(u32,f64)->Result<Rc<Frame>,String>{
  if !t.is_finite()||!dt.is_finite()||!screen.dpi.is_finite()||screen.dpi<=0.||coat>=12||!matches!(size,55|78|116){return Err("invalid animation clock, screen or settings".into());}let dt=dt.clamp(0.001,0.1);let mut cues=SoundCue::default();let changed=self.screen!=Some(screen);self.screen=Some(screen);self.dpi=screen.dpi.clamp(0.5,8.);let s=self.dpi*f64::from(size)/100.;let scale=s/2.;
  let px=f64::from(p.0);let py=f64::from(p.1);
  if changed{self.x=px+36.*s;self.y=py-10.*s;self.last=p;self.last_move=t;self.released=-10.;self.vx=0.;self.vy=0.;}
  let dx=px-f64::from(self.last.0);let dy=py-f64::from(self.last.1);
  if dx!=0.||dy!=0.{if t-self.last_move>4.4{self.wake=t}self.last_move=t;if self.drag{self.shake.reset();self.gesture=None;}else{
    let lx=px/self.dpi;let ly=py/self.dpi;let ms=t*1000.;if let Some((gx,gy,gt))=self.gesture{if (lx-gx).hypot(ly-gy)>150.&&ms-gt>70.{self.shake.reset();}}
    self.gesture=Some((lx,ly,ms));if self.shake.add(lx,ly,ms){let kind=self.shake.read(ms);let spinning=active(self.action,t)&&self.action.is_some_and(|a|a.clip==Clip::SpinFall);let purring=active(self.action,t)&&self.action.is_some_and(|a|a.clip==Clip::Purr360);
     if kind!=Kind::None&&t>=self.gesture_ready&&!spinning&&!(kind==Kind::Soft&&purring){self.gesture_ready=t+1.2;match kind{Kind::Hard=>{let c=self.play(Clip::SpinFall,2.2,t);cues.stop_happy|=c.stop_happy},Kind::Soft=>{let c=self.play(Clip::Purr360,2.6,t);cues.stop_happy|=c.stop_happy;if voice{self.turn_sound=true;cues.start_happy=true}},Kind::None=>{}}self.shake.reset();self.gesture=None;}
    }
   }}
  self.last=p;let quiet=t-self.last_move;let ax=px-self.x;let ay=py-self.y;let dist=ax.hypot(ay);let mut desired=self.angle;if dist>6.*s{desired=ax.atan2(ay/0.55)}if quiet>0.35&&!self.drag{desired=-PI/4.}self.angle=wrap(self.angle+wrap(desired-self.angle).clamp(-14.*dt,14.*dt));
  let ex=self.angle.sin();let ey=0.42*self.angle.cos();let el=ex.hypot(ey);let nx=ex/el;let ny=ey/el;
  let ball_dist=if self.drag{20.4*s+12.*self.dpi+1.5}else{0.};let bcx=px-ball_dist*nx;let bcy=py-ball_dist*ny;let gap=if self.drag{0.}else{36.*s};
  let tx=bounded(if self.drag{bcx-48.*s*ex}else{px-gap*ex},f64::from(screen.left)+32.*s,f64::from(screen.right)-32.*s);
  let interactive=self.drag||active(self.action,t);if self.turn_sound&&!(active(self.action,t)&&self.action.is_some_and(|a|a.clip==Clip::Purr360)){self.turn_sound=false;cues.stop_happy=true;}
  let ty0=if self.drag{bcy-48.*s*ey}else{py-gap*ey};let ty=if interactive{bounded(ty0,f64::from(screen.top)+80.*s,f64::from(screen.bottom)-12.*s)}else{ty0.min(f64::from(screen.bottom)-12.*s)};
  let radius=12.*self.dpi+0.5;let min_top=f64::from(screen.top)+44.*self.dpi;let mut ntx=tx;let mut nty=ty;
  let mut clip=Clip::Idle;let mut hz=60.;let mut speed=0.;let mut id=None;let mut moving=false;let mut anchored=false;let mut next_phase=self.phase;
  for _ in 0..3{
   if !interactive{if let Some(i)=id{let f=frame(i,scale)?;let q=render::place(&f,(px,py),(ntx,nty),radius,min_top);ntx=q.0;nty=q.1;anchored=true;}}
   speed=(ntx-self.x).hypot(nty-self.y)/s;clip=Clip::Idle;let mut progress=(t/4.).rem_euclid(1.);hz=60.;moving=false;
   if self.drag{clip=Clip::Stretch;progress=(t/2.8).rem_euclid(1.);}
   else if let Some(a)=self.action.filter(|a|t-a.start<a.duration){clip=a.clip;progress=(t-a.start)/a.duration;}
   else if t-self.wake<0.32&&speed<45.{clip=Clip::Wake;progress=(t-self.wake)/0.32;}
   else if quiet>=4.4{clip=Clip::Sleep;let settled=quiet>=8.;progress=if settled{0.}else{(quiet-4.4)/3.6};hz=if settled{0.}else{10.};}
   else if quiet>=2.3{clip=Clip::LieDown;progress=(quiet-2.3)/2.1;hz=20.;}
   else if quiet>=1.1{clip=Clip::Sit;progress=(quiet-1.1)/4.;hz=12.;}
   else if speed>2.5{clip=if speed>20.{Clip::Run}else{Clip::Walk};moving=true;next_phase=(self.phase+dt*if speed>20.{2.27}else{1.39}).rem_euclid(1.);progress=next_phase;}
   else if quiet>0.85{hz=15.;}
   let nid=render::sprite_id(coat,clip,self.angle,progress);if id==Some(nid){break}id=Some(nid);anchored=false;
  }
  if moving{self.phase=next_phase}let id=id.ok_or("animation selected no frame")?;let f=frame(id,scale)?;
  if !interactive&&!anchored{let q=render::place(&f,(px,py),(ntx,nty),radius,min_top);ntx=q.0;nty=q.1;speed=(ntx-self.x).hypot(nty-self.y)/s;}
  let follow=1.-(-dt*if self.drag{28.}else{15.}).exp();if changed{self.x=ntx;self.y=nty;}else{self.x+=(ntx-self.x)*follow;self.y+=(nty-self.y)*follow;if speed<0.3{self.x=ntx;self.y=nty;}}
  if !interactive{let q=render::place(&f,(px,py),(self.x,self.y),radius,min_top);self.x=q.0;self.y=q.1;}
  let alpha=((u32::from(opacity.clamp(10,100))*255+50)/100)as u8;let cat=Draw{id,scale,frame:f,x:self.x,y:self.y,alpha};
  let yarn=if self.drag||t-self.released<0.9{if self.drag{self.vx=(0.65*self.vx+0.35*dx/dt).clamp(-1100.*s,1100.*s);self.vy=(0.65*self.vy+0.35*dy/dt).clamp(-1100.*s,1100.*s);if self.angle.sin()>0.08{self.flipped=true}else if self.angle.sin()< -0.08{self.flipped=false;}self.ball_x=bcx;self.ball_y=bcy+15.75*s;}
   else{self.vx*=(-5.*dt).exp();self.vy*=(-5.*dt).exp();self.ball_x+=self.vx*dt;self.ball_y+=self.vy*dt;}
   self.spin=(self.spin+self.vx.hypot(self.vy)*dt/(TAU*17.*s)).rem_euclid(1.);let a=if self.drag{255}else{(255.*((0.9-t+self.released)*2.).clamp(0.,1.)) as u32};let a=((a*u32::from(alpha)+127)/255)as u8;let clip=if self.flipped{Clip::BallFlip}else{Clip::Ball};let id=render::sprite_id(0,clip,0.,self.spin);let f=frame(id,scale)?;hz=60.;Some(Draw{id,scale,frame:f,x:self.ball_x,y:self.ball_y,alpha:a})
  }else{None};
  Ok(Step{cat,yarn,period:if hz==0.{0.}else{1./hz},clip,cues})
 }
}
#[cfg(all(test,windows))] mod tests{
 use super::*;
 fn screen()->Screen{Screen{key:1,left:0,top:0,right:1920,bottom:1080,dpi:1.}}
 fn run(m:&mut Motion,p:(i32,i32),t:f64)->Step{m.tick(p,t,1./60.,screen(),0,78,100,false,|id,scale|render::render(id,scale).map(Rc::new)).unwrap()}
 #[test]fn sleep_wake_drag_and_release(){let mut m=Motion::default();assert!(matches!(run(&mut m,(300,300),0.).clip,Clip::Idle|Clip::Walk|Clip::Run));assert_eq!(run(&mut m,(300,300),1.2).clip,Clip::Sit);assert_eq!(run(&mut m,(300,300),2.4).clip,Clip::LieDown);let q=run(&mut m,(300,300),8.1);assert_eq!(q.clip,Clip::Sleep);assert_eq!(q.period,0.);let r=run(&mut m,(301,300),8.2);assert_eq!(r.clip,Clip::Wake);assert!(r.period>0.);m.set_drag(true,8.3);let q=run(&mut m,(350,300),8.3);assert_eq!(q.clip,Clip::Stretch);assert!(q.yarn.is_some());m.set_drag(false,8.4);assert!(run(&mut m,(350,300),8.5).yarn.is_some());assert!(run(&mut m,(350,300),9.5).yarn.is_none());}
 #[test]fn negative_monitor_and_clearance(){let mut m=Motion::default();let screen=Screen{key:2,left:-1920,top:-1080,right:0,bottom:0,dpi:1.5};let p=(-1800,-1060);let d=m.tick(p,0.,1./60.,screen,4,78,100,false,|id,scale|render::render(id,scale).map(Rc::new)).unwrap().cat;
  let f=&d.frame;let mut min_y=f64::INFINITY;let mut radius=f64::INFINITY;for j in 0..f.height{for i in 0..f.width{if f.pixels[((j*f.width+i)*4+3)as usize]>=16{let x=d.x+f.x as f64+i as f64+0.5;let y=d.y+f.y as f64+j as f64+0.5;min_y=min_y.min(y);radius=radius.min((x-p.0 as f64).hypot(y-p.1 as f64));}}}assert!(min_y.is_finite());assert!(min_y>=screen.top as f64+44.*screen.dpi-1.,"top clearance {min_y}");assert!(radius>=12.*screen.dpi-1.,"pointer clearance {radius}");}
 #[test]fn actions_progress_and_timeouts(){let mut m=Motion::default();run(&mut m,(400,400),0.);m.play(Clip::PawLeft,0.42,0.1);let a=run(&mut m,(400,400),0.11);let b=run(&mut m,(400,400),0.3);assert_eq!(a.clip,Clip::PawLeft);assert_eq!(b.clip,Clip::PawLeft);assert_ne!(a.cat.id,b.cat.id);assert_ne!(run(&mut m,(400,400),0.7).clip,Clip::PawLeft);}
}
