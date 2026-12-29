//! Rust port of the upstream logical-pixel pointer reversal detector (MIT).
#[derive(Debug, Default,Clone,Copy,PartialEq,Eq)]
pub enum Kind{#[default]None,Soft,Hard}
#[derive(Debug, Default,Clone,Copy)] struct Point{x:f64,y:f64,t:f64}
#[derive(Debug, Default,Clone,Copy)] struct Active{px:f64,py:f64,pt:f64,ex:f64,ey:f64,et:f64,path:f64,path_e:f64}
#[derive(Debug,Clone,Copy)] struct Stroke{len:f64,dur:f64,path:f64,ux:f64,uy:f64,t0:f64,t:f64,mx:f64,my:f64}
#[derive(Debug,Default)] pub struct ShakeDetector{strokes:Vec<Stroke>,last:Option<Point>,active:Active}
fn dist(ax:f64,ay:f64,bx:f64,by:f64)->f64{(ax-bx).hypot(ay-by)}
impl ShakeDetector{
 pub fn reset(&mut self){self.strokes.clear();self.last=None;self.active=Active::default();}
 pub fn add(&mut self,x:f64,y:f64,t:f64)->bool{
  if !x.is_finite()||!y.is_finite()||!t.is_finite(){self.reset();return false;}
  let Some(last)=self.last else{self.last=Some(Point{x,y,t});self.active=Active{px:x,py:y,pt:t,ex:x,ey:y,et:t,path:0.,path_e:0.};return false;};
  if t<last.t{self.reset();return self.add(x,y,t)}let a=&mut self.active;let move_len=dist(x,y,last.x,last.y);
  if move_len<2.5{if dist(a.ex,a.ey,a.px,a.py)<4.{a.pt=t;}return false;}
  self.last=Some(Point{x,y,t});a.path+=move_len;
  let dx=a.ex-a.px;let dy=a.ey-a.py;let len=dx.hypot(dy);
  if len<4.{a.ex=x;a.ey=y;a.et=t;a.path_e=a.path;return false;}
  let along=((x-a.ex)*dx+(y-a.ey)*dy)/len;
  if along>=0.{a.ex=x;a.ey=y;a.et=t;a.path_e=a.path;return false;}
  if -along<5.0f64.max(0.1*len){return false;}
  self.strokes.push(Stroke{len,dur:0.004f64.max((a.et-a.pt)/1000.),path:a.path_e,ux:dx/len,uy:dy/len,t0:a.pt,t:a.et,mx:(a.ex+a.px)*0.5,my:(a.ey+a.py)*0.5});
  if self.strokes.len()>24{self.strokes.remove(0);}
  let remain=dist(x,y,a.ex,a.ey);*a=Active{px:a.ex,py:a.ey,pt:a.et,ex:x,ey:y,et:t,path:remain,path_e:remain};true
 }
 pub fn read(&self,t:f64)->Kind{
  if !t.is_finite(){return Kind::None}let mut chain:Vec<&Stroke>=Vec::new();
  for s in self.strokes.iter().rev(){if s.len<7.||s.dur>0.6||s.path/s.len>1.27+(if s.len<32.{4.5}else{1.5})/s.len{break}
   if let Some(n)=chain.last(){if s.ux*n.ux+s.uy*n.uy> -0.78||n.t0-s.t>60.{break}}chain.push(s);}
  if chain.is_empty()||t-chain[0].t>=420.{return Kind::None;}
  let sum=|from:usize,to:usize,length:bool|chain.iter().take(to).skip(from).map(|s|if length{s.len}else{s.dur}).sum::<f64>();
  let even=|n:usize|{let mut mn=f64::INFINITY;let mut mx=0.0f64;for s in chain.iter().take(n){mn=mn.min(s.len);mx=mx.max(s.len)}if mx>0.{mn/mx}else{0.}};
  if chain.len()>=4{let len=sum(0,4,true);let dur=sum(0,4,false);if dur<=1.&&len/4.>=55.&&len/dur>=1100.&&chain.iter().take(4).all(|s|s.len/s.dur>=420.)&&even(4)>=0.25{return Kind::Hard}}
  let prefix=chain.iter().take_while(|s|t-s.t0<2600.&&s.len<=200.&&s.dur>=0.06).count();
  if prefix>=3{let total=sum(0,prefix,true);let dur=sum(0,prefix,false);let avg=total/dur;let speed12=sum(0,2,true)/sum(0,2,false);let speed_rest=sum(2,prefix,true)/sum(2,prefix,false);let spread=dist(chain[0].mx,chain[0].my,chain[2].mx,chain[2].my);let tail_dur=0.03f64.max((self.active.et-self.active.pt)/1000.);let tail_len=dist(self.active.ex,self.active.ey,self.active.px,self.active.py);let spike=speed12>1.5*speed_rest||(tail_len>0.6*chain[0].len&&tail_len/tail_dur>1.5*1.25*avg);
   if (t-chain[prefix-1].t0)/1000.>=0.45&&dur/prefix as f64<=0.36&&(40.0..1100.).contains(&avg)&&speed12<1100.&&even(3)>=0.3&&spread<1.1*total/prefix as f64&&!spike{return Kind::Soft;}}
  Kind::None
 }
}
#[cfg(test)] mod tests{use super::*;#[test]fn straight_is_not_shake(){let mut d=ShakeDetector::default();for k in 0..100{d.add(k as f64*3.,0.,k as f64*10.);}assert_eq!(d.read(1000.),Kind::None)}#[test]fn fast_reversals(){let mut d=ShakeDetector::default();let mut t=0.;let mut found=false;for stroke in 0..7{for k in 0..8{let q=k as f64*12.;let x=if stroke%2==0{q}else{84.-q};if d.add(x,0.,t)&&d.read(t)==Kind::Hard{found=true}t+=8.;}}assert!(found);d.reset();assert_eq!(d.read(t),Kind::None)}#[test]fn gentle_reversals(){let mut d=ShakeDetector::default();let mut t=0.;let mut found=false;for stroke in 0..7{for k in 0..7{let q=k as f64*12.;let x=if stroke%2==0{q}else{72.-q};if d.add(x,0.,t)&&d.read(t)==Kind::Soft{found=true}t+=30.;}}assert!(found)}#[test]fn reset_on_bad_time(){let mut d=ShakeDetector::default();d.add(0.,0.,100.);d.add(80.,0.,50.);assert_eq!(d.read(50.),Kind::None)}}
