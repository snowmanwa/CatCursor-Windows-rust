//! Pure Rust procedural animal sprite renderer (Tiny-Skia). No embedded frames.
//! Clip/coat IDs and nominal palette follow the MIT CatCursor upstream.
//! This is a new projected-vector rig, not a line-for-line port of its SDF engine.
use std::f32::consts::{PI,TAU};
use tiny_skia::{Pixmap,Paint,Path,PathBuilder,Transform,FillRule,Stroke,LineCap,LineJoin,Color,GradientStop,LinearGradient,Point,SpreadMode,Mask};
#[repr(u8)]
#[derive(Clone,Copy,Debug,Eq,PartialEq,Hash)]
pub enum Clip {Idle,Walk,Run,Sit,Loading,LieDown,Sleep,Wake,PawLeft,PawRight,PawBoth,SpinFall,Purr360,Stretch,Meow,Roll,Ball,BallFlip}
pub const CLIPS:[Clip;18]=[Clip::Idle,Clip::Walk,Clip::Run,Clip::Sit,Clip::Loading,Clip::LieDown,Clip::Sleep,Clip::Wake,Clip::PawLeft,Clip::PawRight,Clip::PawBoth,Clip::SpinFall,Clip::Purr360,Clip::Stretch,Clip::Meow,Clip::Roll,Clip::Ball,Clip::BallFlip];
const META:[(u32,u32,bool);18]=[(16,6,true),(16,24,true),(16,20,true),(1,18,true),(1,18,true),(1,40,false),(1,36,true),(1,26,false),(8,15,false),(8,15,false),(8,18,false),(1,74,false),(1,56,false),(16,8,true),(1,28,false),(1,26,true),(1,32,true),(1,32,true)];
pub fn sprite_id(coat:u8,clip:Clip,yaw:f64,progress:f64)->u32{
 let k=clip as u32;let (dirs,count,_)=META[k as usize];
 let y=if yaw.is_finite(){yaw % std::f64::consts::TAU}else{0.};
 let d=if dirs>1{(y*dirs as f64/std::f64::consts::TAU).round().rem_euclid(dirs as f64) as u32}else{0};
 let p=if progress.is_finite(){progress.clamp(0.,1.)}else{0.};let f=((p*count as f64) as u32).min(count-1);
 (k<<16)|((if k>=16{0}else{coat.min(11) as u32})<<12)|(d*count+f)
}
pub fn frame_ids(coat:u8)->Vec<u32>{let mut out=Vec::new();if coat>=12{return out}for (k,(d,n,_)) in META.iter().copied().enumerate(){for i in 0..d*n{out.push(((k as u32)<<16)|((if k>=16{0}else{coat as u32})<<12)|i)}}out}
#[derive(Clone,Debug)]
pub struct Frame {pub width:u32,pub height:u32,pub x:i32,pub y:i32,pub pixels:Vec<u8>,edge:Vec<(f32,f32)>,top:f32}
impl Frame{
 pub fn from_pixels(width:u32,height:u32,x:i32,y:i32,pixels:Vec<u8>)->Result<Self,String>{
  if width==0||height==0||width>2048||height>2048||pixels.len()!=width as usize*height as usize*4{return Err("invalid frame dimensions".into())}
  if pixels.chunks_exact(4).any(|p|p[0]>p[3]||p[1]>p[3]||p[2]>p[3]){return Err("non-premultiplied BGRA frame".into())}
  let mut edge=Vec::new();let mut top=f32::INFINITY;let (w,h)=(width as usize,height as usize);let op=|a:usize,b:usize|pixels[(b*w+a)*4+3]>=16;
  for j in 0..h{for i in 0..w{if !op(i,j){continue}top=top.min(y as f32+j as f32);if i==0||j==0||i+1==w||j+1==h||!op(i-1,j)||!op(i+1,j)||!op(i,j-1)||!op(i,j+1){edge.push((x as f32+i as f32+0.5,y as f32+j as f32+0.5));}}}
  Ok(Self{width,height,x,y,pixels,edge,top})
 }
}
pub fn place(frame:&Frame,pointer:(f64,f64),anchor:(f64,f64),radius:f64,min_top:f64)->(f64,f64){
 if frame.edge.is_empty()||!radius.is_finite()||radius<=0.||![pointer.0,pointer.1,anchor.0,anchor.1,min_top].iter().all(|v|v.is_finite()){return anchor}
 let (px,py)=pointer;let (mut ax,mut ay)=anchor;let (dx,dy)=(ax-px,ay-py);let len=dx.hypot(dy);let (ux,uy)=if len>1e-6{(dx/len,dy/len)}else{(0.,1.)};let r2=radius*radius;let mut lam=len;
 for &(x,y) in &frame.edge{let(x,y)=(x as f64,y as f64);let b=ux*x+uy*y;let pp=x*x+y*y-b*b;if pp<r2{lam=lam.max(-b+(r2-pp).max(0.).sqrt())}}
 ax=px+ux*lam;ay=py+uy*lam;
 if ay+(frame.top as f64)<min_top{ay=min_top-frame.top as f64;let sy=ay-py;let side=if ax>=px{1.}else{-1.};let mut need=(ax-px).abs();for &(x,y) in &frame.edge{let yy=sy+y as f64;let rem=r2-yy*yy;if rem>0.{let r=rem.sqrt();need=need.max(if side>0.{-(x as f64)+r}else{x as f64+r})}}ax=px+side*need;}
 (ax,ay)
}
#[derive(Clone,Copy,Debug)]struct V{ x:f32,y:f32,z:f32 }
fn v(x:f32,y:f32,z:f32)->V{V{x,y,z}}
#[derive(Clone,Copy,Debug)]struct P{ x:f32,y:f32 }
fn p(x:f32,y:f32)->P{P{x,y}}
fn mix(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
fn smooth(t:f32)->f32{let t=t.clamp(0.,1.);t*t*(3.-2.*t)}
fn rgb(c:u32,a:u8)->Color{Color::from_rgba8((c>>16) as u8,(c>>8) as u8,c as u8,a)}
fn blend(a:u32,b:u32,t:f32)->u32{let q=|s:u32|mix(((a>>s)&255u32) as f32,((b>>s)&255u32) as f32,t).round().clamp(0.,255.) as u32;(q(16)<<16)|(q(8)<<8)|q(0)}
fn ellipse(q:P,rx:f32,ry:f32,angle:f32)->Path{
 let (s,c)=angle.sin_cos();let f=|x:f32,y:f32|p(q.x+x*rx*c-y*ry*s,q.y+x*rx*s+y*ry*c);let mut b=PathBuilder::new();let a=f(1.,0.);b.move_to(a.x,a.y);let k=0.55228475;
 for (a,d,e) in [((1.,k),(k,1.),(0.,1.)),((-k,1.),(-1.,k),(-1.,0.)),((-1.,-k),(-k,-1.),(0.,-1.)),((k,-1.),(1.,-k),(1.,0.))]{let a=f(a.0,a.1);let d=f(d.0,d.1);let e=f(e.0,e.1);b.cubic_to(a.x,a.y,d.x,d.y,e.x,e.y)}b.close();b.finish().unwrap()
}
fn curve(a:P,b:P,c:P,d:P)->Path{let mut q=PathBuilder::new();q.move_to(a.x,a.y);q.cubic_to(b.x,b.y,c.x,c.y,d.x,d.y);q.finish().unwrap()}
struct Camera{s:f32,c:f32}
impl Camera {
 fn new(yaw:f32)->Self{let(s,c)=yaw.sin_cos();Self{s,c}}
 fn proj(&self,a:V)->P{p(self.c*a.x+self.s*a.y,0.53*(-self.s*a.x+self.c*a.y)-a.z)}
 fn depth(&self,a:V)->f32{-self.s*a.x+self.c*a.y+0.47*a.z}
 fn projected(&self,a:V,r:V)->(P,f32,f32,f32){
  let u=(self.c*r.x,self.s*r.y,0.);let w=(-0.53*self.s*r.x,0.53*self.c*r.y,-r.z);
  let aa=u.0*u.0+u.1*u.1;let bb=w.0*w.0+w.1*w.1+w.2*w.2;let ab=u.0*w.0+u.1*w.1;
  let d=((aa-bb)*(aa-bb)+4.*ab*ab).sqrt();let theta=0.5*(2.*ab).atan2(aa-bb);
  (self.proj(a),((aa+bb+d)*0.5).max(0.01).sqrt(),((aa+bb-d)*0.5).max(0.01).sqrt(),theta)
 }
 fn shape(&self,a:V,r:V)->Path{let(q,rx,ry,angle)=self.projected(a,r);ellipse(q,rx,ry,angle)}
 fn side_order(&self)->[f32;2]{if self.s<0.{[-1.,1.]}else{[1.,-1.]}}
}
struct Painter{pix:Pixmap,xf:Transform}
impl Painter {
 fn fill(&mut self,path:&Path,c:u32,alpha:u8,mask:Option<&Mask>){let mut paint=Paint::default();paint.set_color(rgb(c,alpha));paint.anti_alias=true;self.pix.fill_path(path,&paint,FillRule::Winding,self.xf,mask);}
 fn solid(&mut self,path:&Path,c:u32){self.fill(path,c,255,None)}
 fn gradient(&mut self,path:&Path,q:P,ry:f32,top:u32,bottom:u32){let mut paint=Paint::default();paint.anti_alias=true;
  if let Some(sh)=LinearGradient::new(Point::from_xy(q.x,q.y-ry),Point::from_xy(q.x,q.y+ry),vec![GradientStop::new(0.,rgb(top,255)),GradientStop::new(1.,rgb(bottom,255))],SpreadMode::Pad,Transform::identity()){paint.shader=sh;self.pix.fill_path(path,&paint,FillRule::Winding,self.xf,None);}else{self.solid(path,top)}
 }
 fn oval(&mut self,q:P,rx:f32,ry:f32,a:f32,c:u32){self.solid(&ellipse(q,rx.max(0.05),ry.max(0.05),a),c)}
 fn line(&mut self,path:&Path,c:u32,width:f32,alpha:u8,mask:Option<&Mask>){let mut paint=Paint::default();paint.set_color(rgb(c,alpha));paint.anti_alias=true;let stroke=Stroke{width,line_cap:LineCap::Round,line_join:LineJoin::Round,..Stroke::default()};self.pix.stroke_path(path,&paint,&stroke,self.xf,mask);}
 fn mask(&self,path:&Path)->Mask{let mut m=Mask::new(self.pix.width(),self.pix.height()).unwrap();m.fill_path(path,FillRule::Winding,true,self.xf);m}
 fn ball(&mut self,cam:&Camera,a:V,r:V,c:u32){self.solid(&cam.shape(a,r),c)}
 fn shade_ball(&mut self,cam:&Camera,a:V,r:V,c:u32,shade:u32,strong:f32)->Path{let(q,rx,ry,angle)=cam.projected(a,r);let path=ellipse(q,rx,ry,angle);self.gradient(&path,q,rx.max(ry),blend(c,0xffffff,strong*0.6),blend(c,shade,strong));path}
 fn capsule(&mut self,cam:&Camera,a:V,b:V,r:f32,c:u32){let a=cam.proj(a);let b=cam.proj(b);let mut q=PathBuilder::new();q.move_to(a.x,a.y);q.line_to(b.x,b.y);if let Some(path)=q.finish(){self.line(&path,c,r*2.,255,None)}self.oval(b,r,r*0.86,0.,c)}
}
#[derive(Clone,Copy)]
struct Spec{fur:u32,rim:u32,eye:u32,ink:u32,tan:u32,ear:u32,body:V,head:V,leg:f32,tail:f32,tail_r:f32,kind:u8}
fn spec(coat:u8)->Spec{
 let (fur,rim,eye,ink,tan,ear,body,head,leg,tail,tail_r,kind)=match coat{
  0=>(0x050505,0x414141,0xeab73c,0x080707,0x050505,0x080808,v(14.8,20.,15.),v(15.8,12.5,14.6),16.,52.,4.5,0),
  1=>(0xee8e35,0xb4520f,0xfff3d6,0x1d0d04,0xeeb15d,0xee8e35,v(14.8,20.,15.),v(15.8,12.5,14.6),16.,52.,4.5,0),
  2=>(0xf2e9dc,0x776a60,0xd88a34,0x1d1714,0xfaf0dc,0x25211f,v(14.8,20.,15.),v(15.8,12.5,14.6),16.,52.,4.5,0),
  3=>(0xe7caa5,0xb58f69,0x92a68e,0x19211f,0xfff6e5,0xe0c29d,v(15.4,21.,16.),v(16.5,13.8,15.2),15.,49.,6.5,0),
  4=>(0xfffcf6,0x726872,0xf6f5ff,0x20202a,0xfffcf6,0x20232a,v(17.5,18.,17.),v(19.1,14.8,16.2),13.,11.,5.8,1),
  5=>(0xf2b463,0xb46c38,0x553521,0x29190e,0xfff3dc,0xe1a15a,v(15.7,20.,15.),v(19.,14.1,16.5),13.,52.,4.6,2),
  6=>(0x93603c,0x56331e,0xffe9c6,0x1d0d04,0xefcb99,0x56331e,v(15.,22.,15.4),v(17.0,13.9,15.8),15.,36.,5.3,3),
  7=>(0xd8c2a0,0x46362f,0xffe9c6,0x1d0d04,0x46362f,0x46362f,v(17.4,20.,16.4),v(18.2,14.,15.3),12.,30.,5.3,4),
  8=>(0x2d221e,0x584336,0xffe9c6,0x1d0d04,0xcb8742,0x584336,v(14.0,29.,12.2),v(16.0,14.,14.1),8.,40.,4.2,5),
  9=>(0xdfa850,0xa66f2c,0xffe9c6,0x1d0d04,0xf8e4bc,0xb87a32,v(16.3,23.,17.),v(17.7,14.2,16.2),15.,34.,7.0,6),
 10=>(0xedbb72,0xd99f52,0xfff6e2,0x1d0d04,0xfff3dc,0xf2a79b,v(17.8,18.,18.7),v(18.2,14.4,16.),7.,9.,3.,7),
 _=>(0x98a2af,0x78828f,0xffffff,0x14171b,0xedeff2,0xf0a9ac,v(15.,20.,16.7),v(14.3,12.8,14.5),10.,12.,5.6,8),
 };Spec{fur,rim,eye,ink,tan,ear,body,head,leg,tail,tail_r,kind}
}
#[derive(Clone,Copy)]struct Pose{yaw:f32,body:V,br:V,head:V,hr:V,sit:f32,lie:f32,stride:f32,step:f32,lift:f32,stretch:f32,raise_l:f32,raise_r:f32,blink:f32,mouth:f32,tail_wag:f32,roll:f32,breathe:f32}
fn posture(s:Spec,clip:Clip,f:f32,mut yaw:f32)->Pose{
 let (mut sit,mut lie,mut stride,mut lift,mut stretch,mut raise_l,mut raise_r,mut blink,mut mouth,mut roll)=(0.,0.,0.,0.,0.,0.,0.,0.,0.,0.);
 let wave=(f*TAU).sin();let bounce;let breathe=(f*TAU).sin();
 match clip{
  Clip::Idle=>{sit=0.52;bounce=0.5*breathe;blink=if f>0.79{0.95}else{0.};}
  Clip::Walk=>{stride=10.;lift=4.;bounce=0.8*(2.*f*TAU).sin();blink=0.;}
  Clip::Run=>{stride=17.;lift=7.;stretch=0.18;bounce=3.1*(f*TAU).sin().abs();}
  Clip::Sit=>{sit=1.;bounce=0.45*breathe;blink=if f>0.82&&f<0.95{0.95}else{0.};}
  Clip::Loading=>{sit=1.;bounce=0.8*breathe;blink=0.25+0.2*wave.abs();}
  Clip::LieDown=>{sit=1.-smooth(f);lie=smooth(f);bounce=0.;blink=smooth(f);}
  Clip::Sleep=>{lie=1.;bounce=0.5*breathe;blink=1.;}
  Clip::Wake=>{lie=1.-smooth(f);stretch=(f*PI).sin()*0.34;bounce=0.;blink=(1.-f).powi(2);mouth=(f*PI).sin()*0.51;}
  Clip::PawLeft|Clip::PawRight|Clip::PawBoth=>{sit=0.66;bounce=2.2*(f*PI).sin();let a=(f*PI).sin().max(0.).powf(0.65);if clip!=Clip::PawRight{raise_l=a}if clip!=Clip::PawLeft{raise_r=a}mouth=a*0.36;}
  Clip::SpinFall=>{yaw+=f*TAU*2.0;lie=smooth((f-0.65)/0.35);roll=(f*TAU*2.).sin()*0.29+lie*0.85;bounce=(f*PI).sin()*5.;blink=0.5;}
  Clip::Purr360=>{yaw+=f*TAU;sit=0.55;bounce=(f*PI).sin()*1.6;blink=(f*PI).sin().clamp(0.,1.)*0.93;}
  Clip::Stretch=>{stretch=0.68+wave*0.12;lie=0.12;bounce=0.4*wave;blink=0.15;}
  Clip::Meow=>{sit=0.8;bounce=1.9*(f*PI).sin();mouth=(f*PI).sin().max(0.).powf(0.55);blink=if f>0.9{0.9}else{0.};}
  Clip::Roll=>{lie=0.72;roll=TAU*f;bounce=2.*(f*TAU).sin().abs();blink=0.18;}
  _=>{bounce=0.;}
 }
 let sit=sit*(1.-lie);let body_z=mix(s.leg+s.body.z*0.75,s.body.z*0.39,lie)-sit*4.0+bounce;
 let br=v(s.body.x*(1.+0.08*lie),s.body.y*(1.+stretch*0.28-0.23*sit),s.body.z*(1.+0.40*sit-0.37*lie)+breathe*0.18);
 let body=v(0.,-3.+sit*1.5,body_z);let head=v(0.,mix(s.body.y*0.81+stretch*12.,s.body.y*0.25,sit)+lie*s.body.y*0.51,mix(body_z+s.body.z*0.88+3.,s.head.z*0.72,lie)+sit*9.+bounce*0.25);
 Pose{yaw,body,br,head,hr:s.head,sit,lie,stride,step:f*TAU,lift,stretch,raise_l,raise_r,blink,mouth,tail_wag:wave,roll,breathe}
}
fn paw_color(coat:u8,s:Spec)->u32{match coat{4=>0x20232a,5=>0xfff3dc,8=>0xcb8742,10=>0xf2a79b,11=>0x98a2af,_=>s.fur}}
fn limb(w:&mut Painter,cam:&Camera,s:Spec,pose:&Pose,coat:u8,side:f32,front:bool,near:bool){
 let r=if s.kind==7{3.5}else if s.kind==8&&!front{6.8}else if front{4.9}else{6.2};
 let color=if coat==4{0x20232a}else if near{s.fur}else{blend(s.fur,s.rim,0.20)};
 let pcol=if near{paw_color(coat,s)}else{blend(paw_color(coat,s),s.rim,0.16)};
 let y=if front{pose.body.y+pose.br.y*0.66}else{pose.body.y-pose.br.y*0.67};
 let a=v(side*s.body.x*0.61,y,pose.body.z-pose.br.z*0.36);
 let phase=pose.step+if (side<0.)==front{0.}else{PI};
 let delta=pose.stride*phase.sin();let lift=pose.lift*phase.cos().max(0.);
 let raise=if front{if side<0.{pose.raise_l}else{pose.raise_r}}else{0.};
 let l=pose.lie;
 let mut end=v(side*s.body.x*mix(0.66,0.91,l),y+delta+if front{pose.stretch*16.+l*18.+raise*12.}else{pose.sit*10.-l*8.},r*0.55+lift+raise*18.);
 if !front&&pose.sit>0.15{end.y=y+pose.sit*14.;}
 let knee=v(mix(a.x,end.x,0.55),mix(a.y,end.y,0.52)+(if front{-2.}else{3.}),mix(a.z,end.z,0.57)+pose.sit*(if front{0.}else{3.}));
 if !front&&(!near||pose.sit<0.55){w.ball(cam,v(a.x,y,a.z+1.),v(r+1.,r+2.,r+2.5),color)}
 w.capsule(cam,a,knee,r,color);w.capsule(cam,knee,end,r*0.77,color);
 w.ball(cam,end,v(r*0.98,r*1.16,r*0.69),pcol);
 if near&&coat!=0&&coat!=4&&pose.sit>0.4{let q=cam.proj(a);let e=cam.proj(knee);let path=curve(p(q.x-1.,q.y+1.),p(q.x-2.,mix(q.y,e.y,0.3)),p(e.x-1.,mix(q.y,e.y,0.72)),p(e.x,e.y+1.));w.line(&path,s.rim,0.72,120,None);}
}
fn tail(w:&mut Painter,cam:&Camera,s:Spec,pose:&Pose,coat:u8){
 let root=v(0.,pose.body.y-pose.br.y*0.78,pose.body.z+pose.br.z*0.04);
 if matches!(s.kind,1|7|8){let r=s.tail_r;w.ball(cam,v(0.,root.y-4.,root.z-2.),v(r*1.03,r*1.1,r),if coat==11{0xedeff2}else{s.fur});return}
 if s.kind==4{let q=cam.proj(root);let mut prev=p(q.x,q.y);for i in 1..=18{let f=i as f32/18.;let a=f*TAU*1.12;let at=p(q.x+cam.s*5.+(a.cos()-1.)*7.,q.y-a.sin()*7.-5.*f);let mut b=PathBuilder::new();b.move_to(prev.x,prev.y);b.line_to(at.x,at.y);if let Some(path)=b.finish(){w.line(&path,s.fur,6.5*(1.-0.3*f),255,None)}prev=at;}return}
 let mut a=cam.proj(root);for i in 1..=30{let f=i as f32/30.;let sit=pose.sit.max(pose.lie);let curl=(f*PI*0.83).sin();let x=pose.tail_wag*3.*f+sit*f*(1.-0.34*f)*s.tail*0.57;let y=root.y-s.tail*f*(1.-sit*0.32);let z=mix(root.z,4.+f*1.0,sit)+(1.-sit)*curl*16.+pose.tail_wag*f*3.;let b=cam.proj(v(x,y,z));let c=match coat{1=>if (i/4)%3==1{0xc55f14}else{s.fur},2=>if i<10{0xd88b3c}else if i<17||i>=25{0x25211f}else{s.fur},3=>blend(s.fur,0x927460,f),5=>if (i/3)%3==1{0xdc8a40}else{s.fur},6=>if f>0.81{s.tan}else{s.fur},_=>s.fur};
 let rad=s.tail_r*(if s.kind==6{0.8+0.2*curl}else if coat==3{1.-0.16*f}else{1.-0.58*f});let mut q=PathBuilder::new();q.move_to(a.x,a.y);q.line_to(b.x,b.y);if let Some(path)=q.finish(){w.line(&path,c,2.*rad,255,None)}a=b;
 }
}
fn patch(w:&mut Painter,mask:&Mask,q:P,rx:f32,ry:f32,c:u32,tilt:f32){w.fill(&ellipse(q,rx,ry,tilt),c,255,Some(mask))}
fn body(w:&mut Painter,cam:&Camera,s:Spec,pose:&Pose,coat:u8){
 let (q,rx,ry,_)=cam.projected(pose.body,pose.br);
 let path=w.shade_ball(cam,pose.body,pose.br,s.fur,s.rim,match coat{0=>0.025,3=>0.44,2|4=>0.,_=>0.10});
 if matches!(coat,1|2|3|4|5|8|9|10|11){let m=w.mask(&path);let fore=cam.proj(v(0.,pose.body.y+pose.br.y*0.65,pose.body.z));
  match coat{
   2=>{patch(w,&m,p(q.x-rx*0.35,q.y-ry*0.48),rx*0.82,ry*0.64,0xe38e40,cam.s*0.48);patch(w,&m,p(q.x+rx*0.58,q.y+ry*0.12),rx*0.62,ry*0.63,0x282421,-0.36);},
   4=>{patch(w,&m,p(q.x,q.y-ry*0.42),rx*1.0,ry*0.58,0x20232a,cam.s*0.12);patch(w,&m,p(q.x-rx*0.66,q.y+ry*0.45),rx*0.43,ry*0.45,0x20232a,0.1);},
   3|5|9|10|11=>{if cam.c>-0.35{patch(w,&m,p(fore.x,fore.y+1.),rx*if coat==10{0.76}else{0.45},ry*0.73,s.tan,cam.s*0.42);}},
   8=>{if cam.c>0.1{patch(w,&m,p(fore.x,fore.y+ry*0.63),rx*0.52,ry*0.28,s.tan,cam.s*0.33);}},
   _=>{}
  }
  if coat==1||coat==5{let col=if coat==1{0xc55f14}else{0xdc8a40};let side=if cam.s<0.{1.}else{-1.};for i in 0..4{let x=q.x+side*rx*(0.15+0.20*i as f32);let a=p(x-side*rx*0.10,q.y-ry*0.72+ry*i as f32*0.20);let d=p(x-side*rx*0.32,q.y+ry*0.38+ry*i as f32*0.10);let path=curve(a,p(x+side*rx*0.23,a.y+ry*0.32),p(x+side*rx*0.12,d.y-ry*0.13),d);w.line(&path,col,1.6,190,Some(&m));}}
 }
 let neck=v(0.,mix(pose.body.y+pose.br.y*0.55,pose.head.y,0.58),mix(pose.body.z+pose.br.z*0.34,pose.head.z,0.44));
 w.ball(cam,neck,v(s.body.x*0.72,s.body.x*0.74,s.head.z*0.74),if coat==4{0xfffcf6}else if matches!(coat,3|5|9|10|11)&&cam.c>0.15{s.tan}else{s.fur});
}
fn ear_one(w:&mut Painter,cam:&Camera,s:Spec,pose:&Pose,coat:u8,side:f32){
 let h=pose.head;let r=pose.hr;let view=-cam.s*side*0.68+cam.c*0.70;
 match s.kind{
  0=>{let a=cam.proj(v(side*r.x*0.26,h.y-r.y*0.12,h.z+r.z*0.62));let b=cam.proj(v(side*r.x*0.71,h.y-3.-pose.lie*9.,h.z+r.z+8.-pose.lie*6.));let c=cam.proj(v(side*r.x*1.03,h.y-r.y*0.12,h.z+r.z*0.24));let mut q=PathBuilder::new();q.move_to(a.x,a.y);q.cubic_to(mix(a.x,b.x,0.39),a.y-7.,b.x-side*3.,b.y-1.4,b.x,b.y);q.cubic_to(b.x+side*5.,b.y+1.2,c.x+side*1.4,c.y-5.,c.x,c.y);q.quad_to(mix(c.x,a.x,0.5),mix(c.y,a.y,0.5)+3.,a.x,a.y);q.close();let path=q.finish().unwrap();let col=if coat==2&&side<0.{0x25211f}else if coat==2{0xe38e40}else{s.ear};w.solid(&path,col);if coat==3&&view>0.1{let inn=curve(p(mix(a.x,b.x,0.45),mix(a.y,b.y,0.45)),p(b.x,b.y+4.),p(mix(c.x,b.x,0.53),mix(c.y,b.y,0.53)),p(mix(c.x,b.x,0.4),mix(c.y,b.y,0.4)));w.line(&inn,0xc79d87,1.1,120,None);}},
  1=>{w.ball(cam,v(side*r.x*0.78,h.y-r.y*0.18,h.z+r.z*0.76),v(6.9,5.5,7.2),0x20232a)},
  2=>{w.ball(cam,v(side*r.x*0.76,h.y+r.y*0.12,h.z+r.z*0.65),v(6.4,5.6,3.7),s.ear)},
  3|4|5|6=>{let a=v(side*r.x*0.88,h.y-0.6,h.z+if s.kind==4{2.5}else{-2.0});let er=v(if s.kind==4{5.5}else{6.1},if s.kind==5{6.5}else{5.8},match s.kind{4=>6.8,5=>14.5,6=>11.6,_=>12.0});w.shade_ball(cam,a,er,s.ear,s.rim,0.08);},
  7=>{let a=v(side*r.x*0.79,h.y-r.y*0.14,h.z+r.z*0.82);w.ball(cam,a,v(6.5,5.2,7.1),s.fur);if view>-0.1{w.ball(cam,v(a.x,h.y+r.y*0.15,a.z),v(4.0,3.,4.4),s.ear)}},
  8=>{let a=v(side*r.x*0.37,h.y,h.z+r.z*0.62);let b=v(side*r.x*0.54,h.y-3.-pose.lie*20.,h.z+r.z+24.-pose.lie*13.);let a2=cam.proj(a);let b2=cam.proj(b);let d=p(b2.x-a2.x,b2.y-a2.y);let len=d.x.hypot(d.y);let ang=d.y.atan2(d.x);let center=p((a2.x+b2.x)*0.5,(a2.y+b2.y)*0.5);w.oval(center,len*0.56+4.,4.3,ang,s.fur);if view>-0.08{let q=p(center.x+cam.s*1.0,center.y-0.7);w.oval(q,len*0.42,2.15,ang,s.ear)}},
  _=>{}
 }
}
fn face(w:&mut Painter,cam:&Camera,s:Spec,pose:&Pose,coat:u8){
 let h=pose.head;let r=pose.hr;let dog=matches!(s.kind,3|4|5|6);
 let sides=cam.side_order();if !dog{for side in sides{ear_one(w,cam,s,pose,coat,side)}}
 let (q,rx,ry,_)=cam.projected(h,r);let shape=w.shade_ball(cam,h,r,s.fur,s.rim,match coat{0=>0.025,3=>0.38,_=>0.07});let m=w.mask(&shape);
 if coat==2{let left=cam.proj(v(-r.x*0.75,h.y,h.z+r.z*0.43));let right=cam.proj(v(r.x*0.77,h.y,h.z+r.z*0.5));patch(w,&m,left,rx*0.77,ry*0.89,0x282421,-0.26);patch(w,&m,right,rx*0.77,ry*0.83,0xe38e40,0.36);}
 if matches!(coat,3|5|10|11)&&cam.c>-0.4{let mu=cam.proj(v(0.,h.y+r.y*0.75,h.z-r.z*0.56));patch(w,&m,mu,rx*if coat==10{0.82}else{0.56},ry*0.48,s.tan,cam.s*0.24);}
 if coat==1||coat==5||coat==3{let col=if coat==1{0xc55f14}else if coat==5{0xdc8a40}else{0xc3a287};for i in -1..=1{let a=cam.proj(v(i as f32*4.0,h.y+r.y*0.63,h.z+r.z*0.80));let d=cam.proj(v(i as f32*3.1,h.y+r.y*0.92,h.z+r.z*0.39));let path=curve(a,p(a.x-1.,mix(a.y,d.y,0.38)),p(d.x-0.5,mix(a.y,d.y,0.75)),d);w.line(&path,col,if coat==3{1.7}else{2.1},205,Some(&m));}}
 if coat==4{let cap=cam.proj(v(0.,h.y+r.y*0.06,h.z+r.z*0.78));let mut b=PathBuilder::new();b.move_to(cap.x-rx*0.88,cap.y+3.);b.cubic_to(cap.x-rx*0.83,cap.y-9.,cap.x-rx*0.25,cap.y-15.,cap.x,cap.y-13.);b.cubic_to(cap.x+rx*0.50,cap.y-15.,cap.x+rx*0.91,cap.y-7.,cap.x+rx*0.92,cap.y+4.);b.quad_to(cap.x,cap.y-5.,cap.x-rx*0.88,cap.y+3.);b.close();let cap_path=b.finish().unwrap();w.gradient(&cap_path,cap,13.,0x8ec44a,0x367b33);let cm=w.mask(&cap_path);for i in -2..=2{let x=i as f32*5.4;let a=p(cap.x+x*0.36,cap.y-14.);let d=p(cap.x+x*1.38,cap.y+4.);let path=curve(a,p(a.x+x*0.22,a.y+5.),p(d.x-x*0.5,d.y-3.),d);w.line(&path,0x276036,2.2,255,Some(&cm));}w.oval(p(cap.x,cap.y-12.7),1.9,3.1,0.65,0x2f7239);}
 if dog{for side in sides{ear_one(w,cam,s,pose,coat,side)}}
 let front=cam.c> -0.28;
 if front&&dog{let ctr=v(0.,h.y+r.y*0.82,h.z-r.z*0.31);w.ball(cam,ctr,v(if s.kind==4{10.2}else{8.8},if s.kind==4{5.3}else{7.2},if s.kind==4{8.4}else{6.7}),s.tan);}
 if front&&matches!(coat,5|10){for side in sides{let cr=cam.proj(v(side*r.x*0.40,h.y+r.y*0.81,h.z-r.z*0.30));w.oval(cr,if coat==10{7.2}else{4.6},if coat==10{5.4}else{3.5},cam.s*0.25,s.tan);}}
 for side in sides{
  let view=-cam.s*side*0.55+cam.c*0.835+0.045;if view<=0.06{continue}
  let pos=cam.proj(v(side*r.x*0.43,h.y+r.y*0.86,h.z+r.z*0.09));let ew=match coat{4|5=>5.3,7|10=>5.0,_=>4.3};let fx=(view+0.18).clamp(0.35,1.0);let ew=ew*fx;let eh=match coat{4|5=>5.4,10=>5.1,_=>4.75};
  if coat==4{w.oval(pos,ew*1.5,eh*1.42,side*0.28,0x30313e);}
  if coat==8{w.oval(p(pos.x,pos.y-7.),ew*0.62,2.0,side*0.12,s.tan);}
  if pose.blink>0.8{let path=curve(p(pos.x-ew*0.76,pos.y-0.3),p(pos.x-ew*0.35,pos.y+2.4),p(pos.x+ew*0.35,pos.y+2.4),p(pos.x+ew*0.76,pos.y-0.3));w.line(&path,if coat==0{0xeab73c}else if coat==4{0xdddce6}else{s.ink},1.15,255,None);continue}
  let eheight=eh*(1.-pose.blink*0.88);w.oval(pos,ew,eheight,0.,if coat==5{0xffe4ba}else{s.eye});w.oval(p(pos.x,pos.y+0.13),ew*(if coat==0{0.67}else{0.79}),eheight*(if coat==0{0.70}else{0.80}),0.,s.ink);
  if coat!=0&&pose.blink<0.5{w.oval(p(pos.x-ew*0.22,pos.y-eheight*0.30),ew*0.17,eheight*0.17,0.,0xffffff);}
 }
 if front{
  let n=cam.proj(v(0.,h.y+r.y*(if dog{1.39}else{1.01}),h.z-r.z*(if dog{0.35}else{0.37})));let muzzle_w=cam.c.abs()*0.65+0.35;
  if dog{w.oval(n,4.65*muzzle_w,3.2,cam.s*0.15,0x17100d);}else if coat!=0{let nose=if coat==10{0xd9695f}else if coat==11{0xe07c86}else if coat==4||coat==5{0xb96769}else{blend(s.rim,0x79444a,0.35)};w.oval(n,2.05*muzzle_w,1.55,0.,nose);}
  let lip=p(n.x,n.y+if dog{5.3}else{3.6});
  if pose.mouth>0.18{w.oval(lip,2.0+2.6*pose.mouth,1.2+3.3*pose.mouth,0.,if coat==0{0xa32a38}else{0x522d32});if pose.mouth>0.47{w.oval(p(lip.x,lip.y+1.5),1.4+pose.mouth,1.0+pose.mouth,0.,0xf08c91);}}
  else if matches!(coat,4|5|10|11){let a=curve(p(lip.x-3.,lip.y-0.3),p(lip.x-1.0,lip.y+1.2),p(lip.x,lip.y-1.),p(lip.x,lip.y-1.5));let b=curve(p(lip.x,lip.y-1.5),p(lip.x,lip.y-0.5),p(lip.x+1.0,lip.y+1.2),p(lip.x+3.,lip.y-0.3));w.line(&a,s.ink,0.75,230,None);w.line(&b,s.ink,0.75,230,None);}
  if coat==11&&pose.mouth>0.3{w.oval(p(lip.x-0.9,lip.y-0.7),0.9,1.1,0.,0xfff9f6);w.oval(p(lip.x+0.9,lip.y-0.7),0.9,1.1,0.,0xfff9f6);}
  if coat==1||coat==5||coat==4{for side in sides{let view=-cam.s*side+cam.c;if view<0.03{continue}let a=cam.proj(v(side*r.x*0.51,h.y+r.y*0.81,h.z-r.z*0.22));for i in 0..2{let d=p(a.x+side*(5.0+1.5*i as f32)*muzzle_w,a.y+(i as f32-0.3)*2.2);let path=curve(a,p(mix(a.x,d.x,0.38),a.y+0.6),p(mix(a.x,d.x,0.78),d.y-0.2),d);w.line(&path,if coat==4{0x5b5961}else{0xfff0d2},0.75,220,None);}}}
 }
}
fn draw_yarn(w:&mut Painter,f:f32,flipped:bool){
 let (va,z)=(22.0f32*PI/180.).sin_cos();let r=17.0f32;let sign=if flipped{-1.}else{1.};let c=p(0.,-r*z);
 for i in 0..6{let rx=r*(1.22-i as f32*0.12);w.fill(&ellipse(p(sign*r*0.5,r*0.1),rx,rx*va,0.),0x000000,8,None);}
 let mut pts=[p(0.,0.);16];pts[0]=p(0.,-2.);for i in 0..15{pts[i+1]=p(sign*i as f32*3.4,7.*(i as f32*0.62+TAU*f).sin()*va-1.5);}
 let mut b=PathBuilder::new();b.move_to(pts[0].x,pts[0].y);for i in 1..15{b.quad_to(pts[i].x,pts[i].y,(pts[i].x+pts[i+1].x)*0.5,(pts[i].y+pts[i+1].y)*0.5)}b.line_to(pts[15].x,pts[15].y);if let Some(tail)=b.finish(){w.line(&tail,0xf6f6f3,r*0.135+5.,255,None);w.solid(&ellipse(c,r+3.4,r+3.4,0.),0xf6f6f3);w.line(&tail,0xe9b53a,r*0.135,255,None);}
 let ball=ellipse(c,r,r,0.);w.solid(&ball,0xe9b53a);let mask=w.mask(&ball);
 let (si,co)=(TAU*(f+1./32.)).sin_cos();let m=[0.8,0.36,0.48,-0.6,0.48,0.64,0.,-0.8,0.6];let d=[co*m[0]+si*m[3],co*m[1]+si*m[4],co*m[2]+si*m[5],-si*m[0]+co*m[3],-si*m[1]+co*m[4],-si*m[2]+co*m[5],m[6],m[7],m[8]];
 let mut lines=PathBuilder::new();for e in 0..3{for s in [1.0f32,-1.0]{for uu in -2..=2{let j=(e+1)%3;let h=uu as f32*0.27;let l=(1.-h*h).sqrt();let mut pen=false;for k in -9..=9{let a=k as f32/9.*0.86;let mut n=[0.0f32;3];n[j]=h;n[e]=s*l*a.cos();n[3-e-j]=l*a.sin();if n[e].abs()<n[j].abs().max(n[3-e-j].abs())-0.03{continue}let v=d[0]*n[0]+d[1]*n[1]+d[2]*n[2];let b=d[3]*n[0]+d[4]*n[1]+d[5]*n[2];let u=d[6]*n[0]+d[7]*n[1]+d[8]*n[2];if u*z+b*va<0.{pen=false;continue}let pt=p(sign*v*r,c.y+(u*va-b*z)*r);if pen{lines.line_to(pt.x,pt.y)}else{lines.move_to(pt.x,pt.y);pen=true;}}}}}
 if let Some(path)=lines.finish(){w.line(&path,0xb98717,(r*0.085).max(1.3),255,Some(&mask));}
}
pub fn render(id:u32,scale:f64)->Result<Frame,String>{std::panic::catch_unwind(||render_impl(id,scale)).unwrap_or_else(|_|Err(format!("sprite rasterization failed: {id:#x}")))}
fn sticker_outline(pix:&mut Pixmap,factor:f32){
 let n=pix.width() as usize;let h=pix.height() as usize;let radius=(2.6*factor).clamp(0.8,14.0);let halo=(radius+0.5).ceil() as isize;let side=2*halo+1;
 let mut taps=Vec::with_capacity((side*side) as usize);for dy in -halo..=halo{for dx in -halo..=halo{let d=((dx*dx+dy*dy) as f32).sqrt();let a=((radius+0.5-d).clamp(0.,1.)*255.).round() as u8;if a>0{taps.push((dx,dy,a));}}}
 let src=pix.data();let opaque=|x:usize,y:usize|src[(y*n+x)*4+3]>=16;let mut mask=vec![0u8;n*h];
 for y in 0..h{for x in 0..n{if !opaque(x,y){continue}if x>0&&x+1<n&&y>0&&y+1<h&&opaque(x-1,y)&&opaque(x+1,y)&&opaque(x,y-1)&&opaque(x,y+1){continue}for &(dx,dy,a) in &taps{let xx=x as isize+dx;let yy=y as isize+dy;if xx<0||yy<0||xx>=n as isize||yy>=h as isize{continue}let j=yy as usize*n+xx as usize;mask[j]=mask[j].max(a);}}}
 for (i,q) in pix.data_mut().chunks_exact_mut(4).enumerate(){if mask[i]==0||q[3]==255{continue}let under=(u16::from(mask[i])*u16::from(255-q[3])+127)/255;let alpha=u16::from(q[3])+under;for j in 0..3{let c=if j==2{243}else{246};q[j]=(u16::from(q[j])+(c*under+127)/255).min(alpha) as u8;}q[3]=alpha as u8;}
}
fn render_impl(id:u32,scale:f64)->Result<Frame,String>{
 if !scale.is_finite()||scale<=0.||scale>4.{return Err("invalid sprite scale".into())}
 let kind=(id>>16) as usize;if kind>=CLIPS.len(){return Err("invalid clip ID".into())}let coat=((id>>12)&15) as u8;let local=id&4095;let (dirs,count,looping)=META[kind];if local>=dirs*count||coat>=12||(kind>=16&&coat!=0){return Err("invalid sprite ID".into())}
 let clip=CLIPS[kind];let f=(local%count) as f32/(if looping{count}else{count-1}.max(1)) as f32;let yaw=if dirs==1{-PI/4.}else{(local/count) as f32*TAU/dirs as f32};let factor=(2.*scale) as f32;
 let canvas=(260.*factor).ceil().clamp(128.,2048.) as u32;let origin=(canvas/2) as f32;let pix=Pixmap::new(canvas,canvas).ok_or("could not allocate sprite canvas")?;
 let mut w=Painter{pix,xf:Transform::from_row(factor,0.,0.,factor,origin,origin)};
 if kind>=16{draw_yarn(&mut w,f,clip==Clip::BallFlip)}else{
  let s=spec(coat);let pose=posture(s,clip,f,yaw);let cam=Camera::new(pose.yaw);
  let ground=cam.proj(v(0.,pose.body.y,0.));w.fill(&ellipse(ground,s.body.x*1.25+s.body.y*cam.s.abs()*0.50,4.3,0.),0x241d18,12,None);
  if pose.roll!=0.{let (si,co)=pose.roll.sin_cos();let pivot=p(0.,-pose.body.z*0.78);let tx=origin+factor*(pivot.x-co*pivot.x+si*pivot.y);let ty=origin+factor*(pivot.y-si*pivot.x-co*pivot.y);w.xf=Transform::from_row(factor*co,factor*si,-factor*si,factor*co,tx,ty);}
  let [far,near]=cam.side_order();tail(&mut w,&cam,s,&pose,coat);
  limb(&mut w,&cam,s,&pose,coat,far,false,false);limb(&mut w,&cam,s,&pose,coat,far,true,false);
  if cam.depth(pose.head)<cam.depth(pose.body)&&cam.c< -0.35{face(&mut w,&cam,s,&pose,coat);body(&mut w,&cam,s,&pose,coat);limb(&mut w,&cam,s,&pose,coat,near,false,true);limb(&mut w,&cam,s,&pose,coat,near,true,true);}else{body(&mut w,&cam,s,&pose,coat);limb(&mut w,&cam,s,&pose,coat,near,false,true);limb(&mut w,&cam,s,&pose,coat,near,true,true);face(&mut w,&cam,s,&pose,coat);}
 }
 if kind<16{sticker_outline(&mut w.pix,factor);}
 let src=w.pix.data();let n=canvas as usize;let(mut x0,mut y0,mut x1,mut y1)=(n,n,0,0);for j in 0..n{for i in 0..n{if src[(j*n+i)*4+3]!=0{x0=x0.min(i);y0=y0.min(j);x1=x1.max(i);y1=y1.max(j);}}}if x0==n{return Frame::from_pixels(1,1,0,0,vec![0;4])}
 if x0==0||y0==0||x1+1>=n||y1+1>=n{return Err("sprite clipped at canvas boundary".into())}
 let width=x1-x0+1;let height=y1-y0+1;let mut pixels=Vec::with_capacity(width*height*4);for j in y0..=y1{for i in x0..=x1{let k=(j*n+i)*4;pixels.extend_from_slice(&[src[k+2],src[k+1],src[k],src[k+3]]);}}
 Frame::from_pixels(width as u32,height as u32,x0 as i32-origin as i32,y0 as i32-origin as i32,pixels)
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn all_coats_and_clips(){let mut distinct=std::collections::HashSet::new();for coat in 0..12{let f=render(sprite_id(coat,Clip::Sit,-0.8,0.25),0.78).unwrap();assert!(f.width>20&&f.height>20&&!f.edge.is_empty());assert!(distinct.insert(f.pixels));for clip in CLIPS{for yaw in [-0.78,0.,1.57,3.14]{let a=render(sprite_id(coat,clip,yaw,0.27),0.39).unwrap();assert!(!a.edge.is_empty());}}}assert_eq!(distinct.len(),12);}
 #[test]fn animation_changes(){for c in [Clip::Walk,Clip::Run,Clip::Sit,Clip::LieDown,Clip::Sleep,Clip::Wake,Clip::PawLeft,Clip::PawRight,Clip::PawBoth,Clip::SpinFall,Clip::Purr360,Clip::Stretch,Clip::Meow,Clip::Roll,Clip::Ball,Clip::BallFlip]{let a=render(sprite_id(1,c,0.5,0.14),0.78).unwrap();let b=render(sprite_id(1,c,0.5,0.65),0.78).unwrap();assert_ne!(a.pixels,b.pixels,"{:?}",c)}}
 #[test]fn bounds_and_clearance(){let f=render(sprite_id(3,Clip::Sit,0.,0.25),0.78).unwrap();let a=place(&f,(12.,40.),(12.,40.),16.,44.);for &(x,y) in &f.edge{assert!((a.0+x as f64-12.).hypot(a.1+y as f64-40.)>=15.999)}assert!(a.1+f.top as f64>=43.999);assert!(render(u32::MAX,0.39).is_err());assert!(Frame::from_pixels(1,1,0,0,vec![255,1,1,0]).is_err());assert_eq!(frame_ids(0).len(),1698);}
}
