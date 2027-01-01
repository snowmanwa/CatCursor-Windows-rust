//! QA-only: compare exact v1.0.1 and frozen v1.1 classic Motion execution in one process.
//! Pure supply returns one immutable premultiplied BGRA crop; no pixel renderer, OS input,
//! GDI presentation, audio, cache I/O, asset mutation or full-app CPU claims.
use crate::{motion as new, v110_old_motion as old, render::Frame};
use std::{rc::Rc,time::Instant,hint::black_box};
#[derive(Clone,Copy)]struct Sample{p:(i32,i32),t:f64,dt:f64,monitor:usize,dpi:f64,size:u16,opacity:u8,cmd:i32}
fn trace(n:usize)->Vec<Sample>{(0..n).map(|i|{
 let t=i as f64/60.;let segment=i/(n/3).max(1);let (monitor,base,dpi,size)=match segment{0=>(1,0,1.,78),1=>(2,-1920,1.5,55),_=>(3,1920,2.,116)};
 let p=(base+960+(550.*(2.3*t).sin()).round()as i32,540+(300.*(4.1*t).cos()).round()as i32);
 let cmd=match i%180{15=>8,37=>9,60=>10,80=>100,110=>101,130=>15,155=>14,_=>0};
 Sample{p,t,dt:1./60.,monitor,dpi,size,opacity:[10,55,100][i/47%3],cmd}
}).collect()}
fn screen(q:Sample)->new::Screen{let left=if q.monitor==1{0}else if q.monitor==2{-1920}else{1920};new::Screen{key:q.monitor,left,top:0,right:left+1920,bottom:1080,dpi:q.dpi}}
fn crop()->Rc<Frame>{
 let(w,h)=(140,100);let mut pixels=vec![0u8;w*h*4];for y in 0..h{for x in 0..w{let u=(x as f64-70.)/69.;let v=(y as f64-50.)/49.;if u*u+v*v<1.{let k=(y*w+x)*4;pixels[k..k+4].copy_from_slice(&[25,50,75,255]);}}}
 Rc::new(Frame::from_pixels(w as u32,h as u32,-70,-82,pixels).unwrap())
}
#[derive(Default,Debug,PartialEq)]struct Counts{frame:u64,pose:u64,smooth:u64,end:u64}
struct OldFrames{f:Rc<Frame>,c:Counts}struct NewFrames{f:Rc<Frame>,c:Counts}
impl old::MotionFrames for OldFrames{
 fn frame(&mut self,_:u32,_:f64)->Result<Rc<Frame>,String>{self.c.frame+=1;Ok(Rc::clone(&self.f))}
 fn gait_pose(&mut self,_:u32,_:f64)->Result<[f64;70],String>{self.c.pose+=1;Ok([0.;70])}
 fn smoothed_frame(&mut self,_:u32,_:&[f64;70],_:f64)->Result<Rc<Frame>,String>{self.c.smooth+=1;Ok(Rc::clone(&self.f))}
 fn end_transition(&mut self){self.c.end+=1;}
}
impl new::MotionFrames for NewFrames{
 fn frame(&mut self,_:u32,_:f64)->Result<Rc<Frame>,String>{self.c.frame+=1;Ok(Rc::clone(&self.f))}
 fn gait_pose(&mut self,_:u32,_:f64)->Result<[f64;70],String>{self.c.pose+=1;Ok([0.;70])}
 fn smoothed_frame(&mut self,_:u32,_:&[f64;70],_:f64)->Result<Rc<Frame>,String>{self.c.smooth+=1;Ok(Rc::clone(&self.f))}
 fn end_transition(&mut self){self.c.end+=1;}
}
fn old_step(m:&mut old::Motion,f:&mut OldFrames,coat:u8,q:Sample)->old::Step{
 match q.cmd{0=>{},100=>m.set_drag(true,q.t),101=>m.set_drag(false,q.t),n=>{let _=m.trigger(n,q.t);}}
 let s=screen(q);m.tick_with_frames(q.p,q.t,q.dt,old::Screen{key:s.key,left:s.left,top:s.top,right:s.right,bottom:s.bottom,dpi:s.dpi},coat,q.size,q.opacity,false,f).unwrap()
}
fn new_step(m:&mut new::Motion,f:&mut NewFrames,coat:u8,q:Sample)->new::Step{
 match q.cmd{0=>{},100=>m.set_drag(true,q.t),101=>m.set_drag(false,q.t),n=>{let _=m.trigger(n,q.t);}}
 m.tick_with_frames(q.p,q.t,q.dt,screen(q),coat,q.size,q.opacity,false,f).unwrap()
}
type DrawKey=(u32,u64,u64,u64,u8,bool);
fn old_draw(d:&old::Draw)->DrawKey{(d.id,d.scale.to_bits(),d.x.to_bits(),d.y.to_bits(),d.alpha,d.transient)}
fn new_draw(d:&new::Draw)->DrawKey{(d.id,d.scale.to_bits(),d.x.to_bits(),d.y.to_bits(),d.alpha,d.transient)}
fn run_old(trace:&[Sample],f:&Rc<Frame>)->f64{
 let start=Instant::now();for coat in 0..15u8{let mut m=old::Motion::default();let mut frames=OldFrames{f:Rc::clone(f),c:Counts::default()};for &q in trace{let d=old_step(&mut m,&mut frames,coat,black_box(q));black_box((d.cat.id,d.cat.x,d.cat.y,d.period,d.yarn.as_ref().map(|y|y.id)));}black_box(frames.c);}
 start.elapsed().as_secs_f64()*1000.
}
fn run_new(trace:&[Sample],f:&Rc<Frame>)->f64{
 let start=Instant::now();for coat in 0..15u8{let mut m=new::Motion::default();let mut frames=NewFrames{f:Rc::clone(f),c:Counts::default()};for &q in trace{let d=new_step(&mut m,&mut frames,coat,black_box(q));black_box((d.cat.id,d.cat.x,d.cat.y,d.period,d.yarn.as_ref().map(|y|y.id)));}black_box(frames.c);}
 start.elapsed().as_secs_f64()*1000.
}
#[test]fn motion_hotpath_diagnosis(){
 let _=crate::initialize_asset_runtime().unwrap();let points=trace(720);let f=crop();
 let(mut oldc,mut newc)=(Counts::default(),Counts::default());
 for coat in 0..15u8{let mut o=old::Motion::default();let mut v=new::Motion::default();let mut a=OldFrames{f:Rc::clone(&f),c:Counts::default()};let mut b=NewFrames{f:Rc::clone(&f),c:Counts::default()};
  for (i,&q) in points.iter().enumerate(){let x=old_step(&mut o,&mut a,coat,q);let y=new_step(&mut v,&mut b,coat,q);
   assert_eq!((x.clip,x.period.to_bits(),old_draw(&x.cat),x.yarn.as_ref().map(old_draw),x.cues.start_happy,x.cues.stop_happy),(y.clip,y.period.to_bits(),new_draw(&y.cat),y.yarn.as_ref().map(new_draw),y.cues.start_happy,y.cues.stop_happy),"classic motion differs coat {coat} tick {i}");
   assert!(Rc::ptr_eq(&x.cat.frame,&y.cat.frame));
  }
  assert_eq!(a.c,b.c,"frame/pose/transition work changed coat {coat}");
  oldc.frame+=a.c.frame;oldc.pose+=a.c.pose;oldc.smooth+=a.c.smooth;oldc.end+=a.c.end;newc.frame+=b.c.frame;newc.pose+=b.c.pose;newc.smooth+=b.c.smooth;newc.end+=b.c.end;
 }
 println!("QA_MOTION_EXACT ticks={} coats=15 supply_old={oldc:?} supply_new={newc:?} old_struct_bytes={} new_struct_bytes={}",15*points.len(),std::mem::size_of::<old::Motion>(),std::mem::size_of::<new::Motion>());
 black_box(run_old(&points,&f));black_box(run_new(&points,&f));let(mut old_ms,mut new_ms)=(Vec::new(),Vec::new());
 for i in 0..10{let(a,b)=if i%2==0{(run_old(&points,&f),run_new(&points,&f))}else{let b=run_new(&points,&f);let a=run_old(&points,&f);(a,b)};println!("QA_MOTION_PAIR {} old_ms={a:.6} new_ms={b:.6} delta_ms={:.6}",i+1,b-a);old_ms.push(a);new_ms.push(b);}
 old_ms.sort_by(f64::total_cmp);new_ms.sort_by(f64::total_cmp);let a=(old_ms[4]+old_ms[5])/2.;let b=(new_ms[4]+new_ms[5])/2.;
 println!("QA_MOTION_MEDIAN old_ms={a:.6} new_ms={b:.6} delta_us_per_tick={:.6} pct={:.3} scope=motion_only",(b-a)*1000./(15*points.len())as f64,(b/a-1.)*100.);
}

// Baseline module carries its historical Windows-only tests; their trait
// identity differs from the current module. Compile those unused tests
// against the same cache implementation, without running them in diagnosis.
#[cfg(windows)] impl old::MotionFrames for crate::cache::FrameCache{
 fn frame(&mut self,id:u32,scale:f64)->Result<Rc<Frame>,String>{<Self as new::MotionFrames>::frame(self,id,scale)}
 fn gait_pose(&mut self,id:u32,scale:f64)->Result<[f64;70],String>{<Self as new::MotionFrames>::gait_pose(self,id,scale)}
 fn smoothed_frame(&mut self,id:u32,p:&[f64;70],scale:f64)->Result<Rc<Frame>,String>{<Self as new::MotionFrames>::smoothed_frame(self,id,p,scale)}
 fn end_transition(&mut self){<Self as new::MotionFrames>::end_transition(self)}
}
