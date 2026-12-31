//! MIT CatCursor-Windows rig_engine.h: native Rust numerical port.
#![allow(non_snake_case)]
use std::ops::{Add,Sub,Mul,Div,AddAssign,SubAssign,MulAssign,Neg};
pub use crate::pose::{Pose,Root,Leg,Ear,PI,TAU,DEG,clamp,lerp,ss};
use crate::draw_sink::DrawSink;
#[derive(Debug,Clone,Copy,Default,PartialEq)] pub struct Vec3{pub x:f64,pub y:f64,pub z:f64}
pub fn v3(x:f64,y:f64,z:f64)->Vec3{Vec3{x,y,z}}
impl Add for Vec3{type Output=Self;fn add(self,b:Self)->Self{v3(self.x+b.x,self.y+b.y,self.z+b.z)}}
impl Sub for Vec3{type Output=Self;fn sub(self,b:Self)->Self{v3(self.x-b.x,self.y-b.y,self.z-b.z)}}
impl Mul<f64> for Vec3{type Output=Self;fn mul(self,s:f64)->Self{v3(self.x*s,self.y*s,self.z*s)}}
impl Mul<Vec3> for f64{type Output=Vec3;fn mul(self,a:Vec3)->Vec3{a*self}}
impl Div<f64> for Vec3{type Output=Self;fn div(self,s:f64)->Self{v3(self.x/s,self.y/s,self.z/s)}}
impl Neg for Vec3{type Output=Self;fn neg(self)->Self{v3(-self.x,-self.y,-self.z)}}
impl AddAssign for Vec3{fn add_assign(&mut self,b:Self){*self=*self+b}}
impl SubAssign for Vec3{fn sub_assign(&mut self,b:Self){*self=*self-b}}
impl MulAssign<f64> for Vec3{fn mul_assign(&mut self,b:f64){*self=*self*b}}
pub fn dot(a:Vec3,b:Vec3)->f64{a.x*b.x+a.y*b.y+a.z*b.z}
pub fn cross(a:Vec3,b:Vec3)->Vec3{v3(a.y*b.z-a.z*b.y,a.z*b.x-a.x*b.z,a.x*b.y-a.y*b.x)}
// The platform STL overloads evaluate the same norm in different f64 orders.
// Keep libstdc++ order on non-Windows for the frozen Linux independent reference.
// Match MSVC STL _Hypot3 on Windows (maximum component moved to X first).
#[cfg(not(windows))]
pub fn hypot3(x:f64,y:f64,z:f64)->f64{let x=x.abs();let y=y.abs();let z=z.abs();let a=if x<y{if y<z{z}else{y}}else if x<z{z}else{x};if a!=0.{a*((x/a)*(x/a)+(y/a)*(y/a)+(z/a)*(z/a)).sqrt()}else{0.}}
#[cfg(windows)]
pub fn hypot3(x:f64,y:f64,z:f64)->f64 {
    let (mut x,mut y,mut z)=(x.abs(),y.abs(),z.abs());
    if x.is_infinite() || y.is_infinite() || z.is_infinite(){return f64::INFINITY;}
    if x.is_nan() || y.is_nan() || z.is_nan(){return f64::NAN;}
    if y>x{std::mem::swap(&mut x,&mut y);}
    if z>x{std::mem::swap(&mut x,&mut z);}
    if x*f64::EPSILON>=y && x*f64::EPSILON>=z{return x;}
    let a=y/x;let b=z/x;
    x*(1.0+a*a+b*b).sqrt()
}
pub fn len3(a:Vec3)->f64{(a.x*a.x+a.y*a.y+a.z*a.z).sqrt()}
pub fn norm3(a:Vec3,fallback:Vec3)->Vec3{let l=len3(a);if l>1e-6{a/l}else{fallback}}
pub fn nrm(a:Vec3)->Vec3{norm3(a,v3(0.,0.,1.))}
pub fn mix3(a:Vec3,b:Vec3,t:f64)->Vec3{v3(lerp(a.x,b.x,t),lerp(a.y,b.y,t),lerp(a.z,b.z,t))}
pub fn qbez(a:Vec3,b:Vec3,c:Vec3,t:f64)->Vec3{let k=1.-t;a*(k*k)+b*(2.*k*t)+c*(t*t)}
pub fn rotAxis(o:Vec3,q:Vec3,y:f64)->Vec3{let f=y.cos();let j=y.sin();let g=dot(o,q)*(1.-f);o*f+cross(q,o)*j+q*g}
#[derive(Debug,Clone,Copy,Default)]pub struct Proj{pub x:f64,pub y:f64,pub depth:f64}
pub const ELEV:f64=22.*DEG;pub const SE:f64=0.37460659341591201476;pub const CE:f64=0.92718385456678740081;
pub fn project(p:Vec3)->Proj{Proj{x:p.x,y:p.z*SE-p.y*CE,depth:p.z*CE+p.y*SE}}
#[derive(Debug,Clone,Copy,Default)]pub struct Col{pub r:f64,pub g:f64,pub b:f64}
pub fn rgbHex(v:u32)->Col{Col{r:((v>>16)&255) as f64,g:((v>>8)&255) as f64,b:(v&255) as f64}}
#[derive(Debug,Clone,Copy)] pub struct ColorSpec{pub fur:u32,pub rim:u32,pub eye:u32,pub lid:u32,pub mouth:u32,pub sticker:u32,pub ink:u32,pub hasPupil:bool,pub pupil:u32,pub spin0:u32,pub spin1:u32,pub hasStripe:bool,pub stripe:u32,pub socks:bool,pub ear:u32,pub tan:u32,pub cream:u32,pub pink:u32,pub light:u32,pub nose:u32,pub tongue:u32,pub back:u32,pub tip:u32}
impl Default for ColorSpec{fn default()->Self{Self{fur:0x050505,rim:0x414141,eye:0xeab73c,lid:0xeab73c,mouth:0xa32a38,sticker:0xf6f6f3,ink:0x050505,hasPupil:false,pupil:0,spin0:0xffffff,spin1:0x3e3e3e,hasStripe:false,stripe:0,socks:false,ear:0,tan:0,cream:0,pink:0,light:0,nose:0,tongue:0,back:0,tip:0}}}
#[derive(Debug,Clone,Copy)]pub struct AnimalSpec{pub skull:Vec3,pub thigh:f64,pub shin:f64,pub upper:f64,pub fore:f64,pub tailN:f64,pub tailLen:f64,pub tailR0:f64,pub tailR1:f64,pub outline:f64,pub eyeAz:f64,pub eyeEl:f64,pub eyeR:f64,pub eyeW:f64,pub spinEl:f64,pub spinR:f64,pub spokeL:f64,pub spokeW:f64,pub pelvisR:[f64;2],pub midR:[f64;2],pub chestR:[f64;2],pub neckR:[f64;2],pub frontR:[f64;2],pub backR:[[f64;2];2],pub pawR:f64,pub footR:[f64;3],pub earMelt:f64,pub headScale:f64,pub headPull:f64,pub word:&'static str,pub kind:&'static str,pub scale:f64,pub eyes:bool,pub mouth:bool,pub earLoose:bool,pub bubble:f64,pub limbDefinition:f64,pub legSegments:f64,pub floorBridges:bool,pub pupilCloseAt:f64,pub colors:ColorSpec}
impl Default for AnimalSpec{fn default()->Self{Self{skull:v3(26.,20.,21.5),thigh:11.5,shin:11.,upper:10.5,fore:10.5,tailN:12.,tailLen:52.,tailR0:4.5,tailR1:1.7,outline:3.1,eyeAz:0.485,eyeEl:0.12,eyeR:5.6,eyeW:1.5,spinEl:0.99,spinR:7.4,spokeL:5.4,spokeW:3.5,pelvisR:[14.8,19.],midR:[14.4,19.],chestR:[14.6,16.4],neckR:[10.6,12.6],frontR:[7.4,6.4],backR:[[8.6,12.],[7.2,9.5]],pawR:5.1,footR:[4.5,7.,5.2],earMelt:2.,headScale:0.8,headPull:0.85,word:"MEOW",kind:"",scale:1.,eyes:true,mouth:true,earLoose:false,bubble:0.,limbDefinition:0.,legSegments:0.,floorBridges:true,pupilCloseAt:1e9,colors:ColorSpec::default()}}}
pub const HK_FACE:u32=1<<0;pub const HK_FACE_UNDER:u32=1<<1;pub const HK_EARS:u32=1<<2;pub const HK_SKULL:u32=1<<3;pub const HK_PAINT:u32=1<<4;pub const HK_POSE:u32=1<<5;pub const HK_LUMPS:u32=1<<6;pub const HK_TAIL_PAINT:u32=1<<7;pub const HK_TAIL_SHAPE:u32=1<<8;pub const HK_TAIL_RADIUS:u32=1<<9;
#[derive(Debug,Clone,Copy,Default)]pub struct HookEar{pub x:f64,pub y:f64,pub z:f64,pub a:f64,pub b:f64,pub hw:f64,pub hh:f64,pub th:f64}
#[derive(Debug,Clone,Copy,Default)]pub struct HookSkullLump{pub x:f64,pub y:f64,pub z:f64,pub rx:f64,pub ry:f64,pub rz:f64}
#[derive(Debug,Clone,Copy,Default)]pub struct HookLump{pub px:f64,pub py:f64,pub pz:f64,pub r:f64,pub free:bool}
pub trait AnimalHooks:Sync{
 fn family(&self)->&'static str{"standard"}fn supports(&self)->u32{0}
 fn pose(&self,_p:&mut Pose,_spec:&AnimalSpec){}
 fn ears(&self,_side:i32,_p:&Ear,_hi:bool,_spec:&AnimalSpec)->Option<Vec<HookEar>>{None}
 fn skull(&self,_p:&Pose,_spec:&AnimalSpec)->Option<Vec<Vec<HookSkullLump>>>{None}
 fn lumps(&self,_sk:&Skeleton,_p:&Pose,_spec:&AnimalSpec)->Option<Vec<Vec<HookLump>>>{None}
 fn paint(&self,_e:&mut RigEngine,_o:&mut DrawSink,_p:&Pose,_hi:bool)->bool{false}
 fn faceUnder(&self,_e:&mut RigEngine,_o:&mut DrawSink,_p:&Pose,_F:f64,_hi:bool)->bool{false}
 fn face(&self,_e:&mut RigEngine,_o:&mut DrawSink,_p:&Pose,_F:f64,_hi:bool)->bool{false}
 // Tail-radius hook is a pure function (only Longhair upstream, spec-independent).
 fn tailRadius(&self)->Option<fn(f64)->f64>{None}
 fn tailShape(&self,_sk:&mut Skeleton,_p:&Pose,_spec:&AnimalSpec)->bool{false}
 fn tailPaint(&self,_e:&mut RigEngine,_o:&mut DrawSink,_p:&Pose){}
}
pub fn blackCatSpec(coat:&str)->AnimalSpec{let mut s=AnimalSpec::default();if coat=="orange"{let c=&mut s.colors;c.fur=0xee8e35;c.rim=0xb4520f;c.eye=0xfff3d6;c.lid=0x4a1f06;c.hasPupil=true;c.pupil=0x1d0d04;c.spin0=0xffffff;c.spin1=0xbe5c14;c.hasStripe=true;c.stripe=0xc55f14;c.mouth=0x6b1420;}s}
#[derive(Debug,Clone,Copy)]pub struct RootXf{pub lift:f64,pub kx:f64,pub sq:f64,pub cy:f64,pub sy:f64,pub cp:f64,pub sp:f64,pub cr:f64,pub sr:f64,pub px:f64,pub py:f64,pub pz:f64,pub pivotY:f64}
impl Default for RootXf{fn default()->Self{Self{lift:0.,kx:1.,sq:1.,cy:1.,sy:0.,cp:1.,sp:0.,cr:1.,sr:0.,px:0.,py:0.,pz:0.,pivotY:0.}}}
impl RootXf{pub fn rot(&self,p:f64,T:f64,R:f64)->Vec3{let iA=p*self.cr-T*self.sr;let W=p*self.sr+T*self.cr;let b=W*self.cp-R*self.sp;let qA=W*self.sp+R*self.cp;v3(iA*self.cy+qA*self.sy,b,-iA*self.sy+qA*self.cy)}
 pub fn dir(&self,p:Vec3)->Vec3{self.rot(p.x,p.y,p.z)}
 pub fn vec(&self,p:Vec3)->Vec3{self.rot(p.x*self.kx,p.y*self.sq,p.z*self.kx)}
 pub fn pt(&self,p:Vec3)->Vec3{let t=self.rot(p.x*self.kx,p.y*self.sq-self.pivotY,p.z*self.kx);v3(t.x+self.px,t.y+self.pivotY+self.py+self.lift,t.z+self.pz)}
}
pub fn makeRootXf(r:&Root)->RootXf{let sq=clamp(if r.squash==0.{1.}else{r.squash},0.4,2.);RootXf{sq,kx:1./sq.sqrt(),pivotY:r.pivotY,cy:r.yaw.cos(),sy:r.yaw.sin(),cp:r.pitch.cos(),sp:r.pitch.sin(),cr:r.roll.cos(),sr:r.roll.sin(),px:r.x,py:r.y,pz:r.z,lift:0.}}
#[derive(Debug,Clone,Copy)]pub struct LegNode{pub hip:Vec3,pub knee:Vec3,pub paw:Vec3,pub foot:Vec3,pub toe:Vec3,pub dir:Vec3,pub floor:Vec3,pub side:i32,pub front:bool}
impl Default for LegNode{fn default()->Self{Self{hip:Vec3::default(),knee:Vec3::default(),paw:Vec3::default(),foot:Vec3::default(),toe:Vec3::default(),dir:Vec3::default(),floor:Vec3::default(),side:1,front:true}}}
#[derive(Debug,Clone,Copy,Default)]pub struct EarNode{pub base:Vec3,pub tip:Vec3}
#[derive(Debug,Clone,Copy)]pub struct Skeleton{pub F:RootXf,pub root:Vec3,pub pelvis:Vec3,pub spine:Vec3,pub chest:Vec3,pub neck:Vec3,pub mid:Vec3,pub neckCtl:Vec3,pub back:Vec3,pub head:Vec3,pub hx:Vec3,pub hy:Vec3,pub hz:Vec3,pub up:f64,pub sl:f64,pub chestAt:f64,pub tail:[Vec3;13],pub earL:EarNode,pub earR:EarNode,pub legFL:LegNode,pub legFR:LegNode,pub legBL:LegNode,pub legBR:LegNode,pub tailR0:f64,pub tailR1:f64,pub tailN:f64,pub tail_radius:Option<fn(f64)->f64>}
impl Default for Skeleton{fn default()->Self{let q=Vec3::default();Self{F:RootXf::default(),root:q,pelvis:q,spine:q,chest:q,neck:q,mid:q,neckCtl:q,back:q,head:q,hx:q,hy:q,hz:q,up:0.,sl:0.,chestAt:0.,tail:[q;13],earL:EarNode::default(),earR:EarNode::default(),legFL:LegNode::default(),legFR:LegNode::default(),legBL:LegNode::default(),legBR:LegNode::default(),tailR0:4.5,tailR1:1.7,tailN:12.,tail_radius:None}}}
impl Skeleton{pub fn dir(&self,p:Vec3)->Vec3{self.F.dir(p)}pub fn hp(&self,x:f64,y:f64,z:f64)->Vec3{self.head+self.hx*x+self.hy*y+self.hz*z}pub fn tr(&self,n:f64)->f64{let u=clamp(n,0.,self.tailN)/self.tailN;if let Some(h)=self.tail_radius{let r=h(u);if r>= -0.5{return r;}}lerp(self.tailR0,self.tailR1,u.powf(0.9))}}
#[derive(Debug,Clone,Copy)]pub struct IKResult{pub knee:Vec3,pub paw:Vec3}
pub fn legIK(o:Vec3,Q:Vec3,mut y:f64,mut F:f64,J:Vec3)->IKResult{
 let mut G=Q-o;let mut X=len3(G);let A=(y+F)*0.985;let mut e=Q;if X>A{let R=(X/A).min(1.7);y*=R;F*=R;if X>A*1.7{e=o+G*((A*1.7)/X);G=e-o;X=A*1.7;}}
 let a=norm3(G,v3(0.,-1.,0.));let c=X.max((y-F).abs()+0.5);let mut h=J+a*(-dot(J,a));if len3(h)<0.05{h=v3(0.,1.,0.)+a*(-a.y)}h=norm3(h,v3(0.,1.,0.));let p=clamp((y*y-F*F+c*c)/(2.*c),-y,y);let T=(y*y-p*p).max(0.).sqrt();IKResult{knee:o+a*p+h*T,paw:e}
}
#[derive(Debug,Clone,Copy)]pub struct EarShape{pub x:f64,pub y:f64,pub z:f64,pub hw:f64,pub th:f64,pub a:f64,pub b:f64}
pub fn earShape(side:f64,pitch:f64,splay:f64,y:f64)->EarShape{
 let A_=|o:f64,Q:f64,yy:f64|{let x=(o/34.).min(1.);Q*(1.-(1.-x).powf(yy)).powf(0.86)};let fo=1.+A_(y,10.4,1.9);let fi=1.+A_(y,12.5,1.6);let th=1.+A_(y,9.5,1.5);let J=ss(-y,-34.,-10.);let G=15.5+(fo-fi)/2.;let X=41.-y;let A=-2.5+0.06*y;let(e,a,c)=(15.,13.,-2.);let h=-pitch*J;let p=-splay*J;let(mut T,mut R,mut iA)=(G-e,X-a,A-c);let W=R*h.cos()-iA*h.sin();iA=R*h.sin()+iA*h.cos();R=W;let W=T*p.cos()-R*p.sin();R=T*p.sin()+R*p.cos();T=W;EarShape{x:side*(e+T),y:a+R,z:c+iA,hw:(fo+fi)/2.,th,a:h,b:side*p}
}
pub fn solveSkeleton(Q:&Pose,spec:&AnimalSpec,hooks:Option<&dyn AnimalHooks>)->Skeleton{
 let mut o=Skeleton::default();let mut y=makeRootXf(&Q.root);let F=v3(Q.pelvis.x,Q.pelvis.y,Q.pelvis.z);let J=v3(Q.chest.x,Q.chest.y,Q.chest.z);let G=J-F;let X=nrm(G);let A=len3(G);let e=ss(X.y,0.05,0.85);let a=nrm(v3(G.x,0.,G.z.max(-6.)+9.+6.*e));let c=v3(a.z,0.,-a.x);
 let hfun=|Yq:Vec3,CA:f64,sq:f64,Vq:f64,Mq:f64,Jq:f64|{let sV=Jq.cos();let CV=Jq.sin();let cV=CA*sq;let UV=-Vq;let dV=cV*sV-UV*CV;let GV=cV*CV+UV*sV;Yq+v3(0.,GV,0.)+c*dV+a*Mq};
 let p0=v3(-a.x*e,1.-e,-a.z*e);let p=norm3(p0-X*dot(p0,X),v3(0.,1.,0.));let mid=mix3(F,J,0.5);let T=clamp(1.5+(28.-A)*0.35,-2.,7.);let R=mid+p*T;let iA=8.-(y.pt(F).y-y.py).min(y.pt(J).y-y.py);y.lift=iA.max(0.);
 let W=v3(Q.head.x,Q.head.y,Q.head.z);let b=Q.head.yaw.cos();let qA=Q.head.yaw.sin();let i=Q.head.pitch.cos();let I=Q.head.pitch.sin();let E=Q.head.roll.cos();let S=Q.head.roll.sin();let U=|Yq:f64,CA:f64,sq:f64|{let Vq=Yq*E-CA*S;let Mq=Yq*S+CA*E;let Jq=Mq*i-sq*I;let sV=Mq*I+sq*i;v3(Vq*b+sV*qA,Jq,-Vq*qA+sV*b)};
 let m=spec.headScale;let D=y.vec(U(m,0.,0.));let u=y.vec(U(0.,m,0.));let k=y.vec(U(0.,0.,m));let mut f=y.pt(mix3(J,W,spec.headPull));let v=spec.skull;let BA=hypot3(D.y*v.x,u.y*v.y,k.y*v.z);f.y+=(BA-(f.y-y.py)).max(0.);let uA=|x:f64,yy:f64,z:f64|f+D*x+u*yy+k*z;
 let solveLeg=|Vq:&Leg,side:i32,front:bool|{let z=side as f64;let Mq=if front{hfun(J,z,8.6,5.+e,1.+9.5*e,Q.chest.roll)}else{hfun(F,z,9.2+2.*e,5.-4.*e,2.5*e,Q.pelvis.roll)};let Jq=ss(Vq.y,4.,16.);let sV=clamp(Vq.curl,0.,1.);let CV=nrm(v3(0.1*z,0.,1.)+a*0.6);let cV=v3(Vq.x,Vq.y+4.6,Vq.z);let UV=norm3(cV-Mq,v3(0.,-1.,0.));let dV=cross(UV,c);let GV=if front{-1.}else{1.};let FV=nrm(dV*GV+(if front{v3(0.,1.,0.)}else{a})*(0.7*GV*dot(UV,c)*dot(UV,c))+c*(0.28*z));let KV=if front{legIK(Mq,cV,spec.upper,spec.fore,FV)}else{legIK(Mq,cV,spec.thigh,spec.shin,FV)};let LV=nrm(norm3(KV.paw-KV.knee,v3(0.,-1.,0.))+a*(if front{0.9}else{0.}));let mut fV=norm3(mix3(CV,LV,Jq*0.85),CV);fV=norm3(mix3(fV,v3(0.,-1.,-0.25),sV*0.8),CV);let mut TV=KV.paw+fV*1.8;TV.y-=0.2;LegNode{hip:y.pt(Mq),knee:y.pt(KV.knee),paw:y.pt(KV.paw),foot:y.pt(TV),toe:y.pt(TV+fV*6.5),dir:fV,side,front,floor:y.pt(cV)}};
 o.legFL=solveLeg(&Q.legFL,1,true);o.legFR=solveLeg(&Q.legFR,-1,true);o.legBL=solveLeg(&Q.legBL,1,false);o.legBR=solveLeg(&Q.legBR,-1,false);
 o.tailR0=spec.tailR0;o.tailR1=spec.tailR1;o.tailN=spec.tailN;o.tail_radius=hooks.and_then(|h|h.tailRadius());
 let O=&Q.tail;let H=(spec.tailN.round() as usize).clamp(1,12);let aA=spec.tailLen/H as f64;let mut MA=v3(-a.x*O.lift.cos(),O.lift.sin(),-a.z*O.lift.cos());let mut x=v3(a.x*O.lift.sin(),O.lift.cos(),a.z*O.lift.sin());MA=rotAxis(MA,v3(0.,1.,0.),-O.side);x=rotAxis(x,v3(0.,1.,0.),-O.side);let gA=F+X*(-9.-e)+a*(-3.-7.*e)+p*(3.*(1.-e));MA=y.dir(MA);x=y.dir(x);let mut TA=[Vec3::default();13];TA[0]=y.pt(gA);let NA=Q.root.y;let Cq=clamp(O.ground,0.,1.);if Cq!=0.{TA[0].y=TA[0].y.max(lerp(TA[0].y,NA+spec.tailR0,Cq));}let mut sA=0.;let Yq=y.dir(rotAxis(v3(-a.x,0.,-a.z),v3(0.,1.,0.),-O.side));let cax=Yq.x.hypot(Yq.z);let mut dAx=if cax>0.05{Yq.x/cax}else{0.};let mut dAz=if cax>0.05{Yq.z/cax}else{1.};
 for n in 1..=H{let CA=cross(x,MA);let sq=n as f64/H as f64;let Vq=O.wave*(O.phase-3.6*sq).sin()*(0.15+0.85*sq);let Mq=O.curlSide/H as f64+(Vq-sA);let Jq=O.curlUp/H as f64;sA=Vq;let sV=nrm(MA+CA*(-clamp(Mq,-1.2,1.2).tan()));let CV=v3(sV.x*Jq.cos(),sV.y*Jq.cos(),sV.z*Jq.cos())+x*Jq.sin();x=nrm(x+sV*(-Jq.sin()/0.2f64.max(Jq.cos())));MA=nrm(CV);x=nrm(x-MA*dot(x,MA));let cV=TA[n-1];let mut UV=cV+MA*aA;let dV=NA+o.tr(n as f64);
  if Cq!=0.&&UV.y<dV{let GV=UV;let FV=x;let KV=clamp((dV-UV.y)/aA,0.,1.);let LV=lerp(UV.y,dV,Cq);let fV=clamp(LV-cV.y,-aA,aA);let TV=0.05f64.max(aA*aA-fV*fV).sqrt();let ZV=0.0f64.max(0.45-(MA.x*dAx+MA.z*dAz));let mut zV=MA.x+dAx*ZV;let mut WV=MA.z+dAz*ZV;let jV=zV.hypot(WV);zV/=jV;WV/=jV;UV=v3(cV.x+zV*TV,LV,cV.z+WV*TV);MA=nrm(UV-cV);x+=v3(0.,1.,0.)*(3.*KV*Cq);x=norm3(x-MA*dot(x,MA),v3(0.,1.,0.));if Cq<1.{UV=mix3(GV,UV,Cq);MA=nrm(UV-cV);x=mix3(FV,x,Cq);x=norm3(x-MA*dot(x,MA),FV);}}
  let GV=MA.x.hypot(MA.z);let FV=dAx*(1.-GV)+MA.x;let KV=dAz*(1.-GV)+MA.z;let mut LV=FV.hypot(KV);if LV==0.{LV=1.;}dAx=FV/LV;dAz=KV/LV;TA[n]=UV;
 }
 o.tail=TA;if let Some(h)=hooks{h.tailShape(&mut o,Q,spec);}
 o.tailR0=spec.tailR0;o.tailR1=spec.tailR1;o.tailN=spec.tailN;o.F=y;o.root=v3(Q.root.x,Q.root.y,Q.root.z);o.pelvis=y.pt(F);o.chest=y.pt(J);o.spine=y.pt(mix3(mix3(F,J,0.5),R,0.5));let Dq=J+X*6.;o.mid=y.pt(R);o.neckCtl=y.pt(Dq);o.back=y.dir(p);o.up=e;o.sl=A;o.chestAt=0.;o.neck=mix3(y.pt(Dq),f,0.45);o.head=f;o.hx=D;o.hy=u;o.hz=k;
 let solveEar=|side:i32,pe:&Ear|{if let Some(v)=hooks.and_then(|h|h.ears(side,pe,false,spec)){if let(Some(tip),Some(base))=(v.first(),v.last()){return EarNode{base:uA(base.x,base.y,base.z),tip:uA(tip.x,tip.y,tip.z)};}}let b=earShape(side as f64,pe.pitch,pe.splay,25.);let t=earShape(side as f64,pe.pitch,pe.splay,0.);EarNode{base:uA(b.x,b.y,b.z),tip:uA(t.x,t.y,t.z)}};
 o.earL=solveEar(1,&Q.earL);o.earR=solveEar(-1,&Q.earR);o
}
#[derive(Debug,Clone,Copy)]pub struct Surface{pub part:usize,pub a:usize,pub b:usize,pub rim:usize}
pub type Poly=Vec<f64>;
pub struct RigEngine{
 pub spec:AnimalSpec,pub hooks:Option<&'static dyn AnimalHooks>,pub sk:Skeleton,
 pub Z:usize,pub segs:Vec<Surface>,pub partOf:Vec<usize>,
 pub kA_:Vec<f64>,pub PA_:Vec<f64>,pub pq_:Vec<f64>,pub Uq_:Vec<f64>,pub Bq_:Vec<f64>,pub qsh_:Vec<f64>,pub xq_:Vec<f64>,pub wq_:Vec<f64>,
 pub lV_:Vec<f64>,pub RV_:Vec<f64>,pub eV_:Vec<f64>,pub MV_:Vec<f64>,pub M_:Vec<f64>,pub min_:Vec<f64>,pub Pq_:Vec<f64>,
 pub shX_:Vec<f64>,pub shZ_:Vec<f64>,pub shDA_:Vec<f64>,pub shN_:Vec<f64>,pub shY_:Vec<f64>,pub shS_:Vec<f64>,
 pub vr:Vec<f64>,pub vg:Vec<f64>,pub vC:Vec<f64>,pub vw:Vec<f64>,pub cosL:[f64;48],pub sinL:[f64;48],
 pub uq:f64,pub mq:f64,pub qV:f64,pub FA:usize,pub pA:usize,pub fld:[Vec<f32>;9],pub xA:Vec<f32>,pub eA:Vec<f32>,pub yA:std::cell::RefCell<Vec<f32>>,pub tq:std::cell::RefCell<Vec<i32>>,pub bufCap:usize,pub chestAt:usize,
 pub shadowF:f64,pub shadowJ:f64,pub shadowArgb:u32,pub partUsed:[bool;9],
 pub frontSeparation:f64,pub adjustTail:Option<[Vec3;13]>,
}
impl Default for RigEngine{fn default()->Self{Self::new()}}
impl RigEngine{
 pub const MAXS:usize=200;pub const L:usize=48;pub const XA:f64=7.;pub const Sq:f64=30.;
 pub fn new()->Self{let S=||vec![0.;Self::MAXS];let V=||vec![0.;Self::MAXS*Self::L];let mut cosL=[0.;48];let mut sinL=[0.;48];for i in 0..Self::L{let a=i as f64/Self::L as f64*TAU;cosL[i]=a.cos();sinL[i]=a.sin();}Self{spec:AnimalSpec::default(),hooks:None,sk:Skeleton::default(),Z:0,segs:Vec::new(),partOf:vec![0;Self::MAXS],kA_:S(),PA_:S(),pq_:S(),Uq_:S(),Bq_:S(),qsh_:S(),xq_:S(),wq_:S(),lV_:S(),RV_:S(),eV_:S(),MV_:S(),M_:S(),min_:S(),Pq_:S(),shX_:S(),shZ_:S(),shDA_:S(),shN_:S(),shY_:S(),shS_:S(),vr:V(),vg:V(),vC:V(),vw:V(),cosL,sinL,uq:1.,mq:0.,qV:0.,FA:0,pA:0,fld:std::array::from_fn(|_|Vec::new()),xA:Vec::new(),eA:Vec::new(),yA:std::cell::RefCell::new(Vec::new()),tq:std::cell::RefCell::new(Vec::new()),bufCap:0,chestAt:0,shadowF:0.,shadowJ:1.,shadowArgb:0,partUsed:[false;9],frontSeparation:0.,adjustTail:None}}
 pub fn with_spec(s:&AnimalSpec)->Self{let mut e=Self::new();e.spec=*s;e}
 pub fn setSpec(&mut self,s:&AnimalSpec,h:Option<&'static dyn AnimalHooks>){self.spec=*s;self.hooks=h;}
 pub fn jq(&mut self,part:usize,Q:Vec3,mut y:f64,mut F:f64,mut J:f64,mut G:f64,mut X:f64,mut A:f64,e:f64,hasFloor:bool)->usize{
  let a=self.Z;assert!(a<Self::MAXS&&part<9,"upstream surface bound");self.Z+=1;
  if hasFloor{let E=G.max(0.).sqrt();let S=Q.y-e;if S<E{let U=0.3f64.max(S/E);let m=U.powf(-0.22);F*=U*m;X*=U*m;G*=U*U;y*=m*m;J*=m*m;A*=m*m;}}
  self.partOf[a]=part;self.pq_[a]=Q.y;self.kA_[a]=Q.x;self.PA_[a]=Q.z*SE-Q.y*CE;self.Uq_[a]=Q.z*CE+Q.y*SE;
  let c=y;let h=J*SE-F*CE;let p=A*SE*SE-2.*X*SE*CE+G*CE*CE;let T=J*CE+F*SE;let R=A*SE*CE+X*(SE*SE-CE*CE)-G*SE*CE;let iA=A*CE*CE+2.*X*SE*CE+G*SE*SE;
  self.Bq_[a]=c;self.qsh_[a]=h;self.xq_[a]=p;let W=(c*p-h*h).max(1e-6);self.lV_[a]=p/W;self.RV_[a]=-h/W;self.eV_[a]=c/W;self.MV_[a]=self.lV_[a]*T+self.RV_[a]*R;self.M_[a]=self.RV_[a]*T+self.eV_[a]*R;self.min_[a]=(iA-(self.MV_[a]*T+self.M_[a]*R)).max(0.);self.Pq_[a]=c+p;self.wq_[a]=((c+p)/2.).sqrt();
  let bb=(-Q.y.max(0.)/34.).exp();let qA=0.34*bb;let i=0.13*bb;let I=34.*(1.-bb);self.shX_[a]=Q.x+0.34*I;self.shZ_[a]=Q.z+0.13*I;self.shDA_[a]=y+2.*qA*F+qA*qA*G;self.shN_[a]=J+qA*X+i*F+qA*i*G;self.shY_[a]=A+2.*i*X+i*i*G;
  let E=(self.shDA_[a]+self.shY_[a])/2.;let S=((self.shDA_[a]-self.shY_[a])/2.).hypot(self.shN_[a]);self.shS_[a]=(if part>=7{E+S}else{E-S}).max(0.).sqrt();a
 }
 fn sphere(&mut self,part:usize,O:Vec3,H:f64,p:[f64;6],floor:f64,hasFloor:bool){let MA=H*H;self.jq(part,O,p[0]*MA,p[1]*MA,p[2]*MA,p[3]*MA,p[4]*MA,p[5]*MA,floor,hasFloor);}
 fn ellipsoid(&mut self,N:usize,O:Vec3,H1:Vec3,H2:Vec3,H3:Vec3,x:f64,gA:f64,TA:f64){let NA=x*x;let Cq=gA*gA;let K=TA*TA;self.jq(N,O,H1.x*H1.x*NA+H2.x*H2.x*Cq+H3.x*H3.x*K,H1.x*H1.y*NA+H2.x*H2.y*Cq+H3.x*H3.y*K,H1.x*H1.z*NA+H2.x*H2.z*Cq+H3.x*H3.z*K,H1.y*H1.y*NA+H2.y*H2.y*Cq+H3.y*H3.y*K,H1.y*H1.z*NA+H2.y*H2.z*Cq+H3.y*H3.z*K,H1.z*H1.z*NA+H2.z*H2.z*Cq+H3.z*H3.z*K,0.,false);}
 fn segment(&mut self,part:usize,a:usize,b:usize,rim:usize){assert!(a<=b&&b<self.Z,"invalid upstream surface segment");self.segs.push(Surface{part,a,b,rim});}
 pub fn YA(&mut self,o:&Skeleton,Q:&Pose,hi:bool){
  self.Z=0;self.segs.clear();let spec=self.spec;let hooks=self.hooks;let J=o.F;let G=o.up;let X=Q.root.y;let A=J.vec(v3(1.,0.,0.));let e=J.vec(v3(0.,1.,0.));let a=J.vec(v3(0.,0.,1.));let p0=dot(A,A);let p1=dot(A,e);let p2=dot(A,a);let p3=dot(e,e);let p4=dot(e,a);let p5=dot(a,a);let p=[p0,p1,p2,p3,p4,p5];
  let mut b=self.Z;let qA=clamp((28./o.sl.max(8.)).powf(0.25),0.93,1.13);let I=lerp(spec.pelvisR[0],spec.pelvisR[1],G)*qA;let E=lerp(spec.midR[0],spec.midR[1],G)*qA;let S=lerp(spec.chestR[0],spec.chestR[1],G)*qA;let U=lerp(spec.neckR[0],spec.neckR[1],G);let m=if hi{10}else{5};let D=if hi{8}else{3};
  for N in 0..=m{let O=N as f64/m as f64;self.sphere(0,qbez(o.pelvis,o.mid,o.chest,O),(1.-O)*(1.-O)*I+2.*O*(1.-O)*E+O*O*S,p,X,true);}
  for N in 1..=D{let O=N as f64/D as f64;self.sphere(0,qbez(o.chest,o.neckCtl,o.head,O),lerp(S,U,O.sqrt()),p,X,true);}
  self.segment(0,b,self.Z-1,0);self.chestAt=b+m;
  for (O,H) in [&o.legFL,&o.legFR,&o.legBL,&o.legBR].into_iter().enumerate(){let front=H.front;let aA=mix3(H.hip,if front{o.chest}else{o.pelvis},0.22);b=self.Z;let MA_=H.knee*1.7-(H.hip+H.paw)*0.35;let x=if front{spec.frontR[0]}else{lerp(spec.backR[0][0],spec.backR[0][1],G)};let gA=if front{spec.frontR[1]}else{lerp(spec.backR[1][0],spec.backR[1][1],G)};let TA=spec.pawR;let NA=if spec.legSegments>0.{spec.legSegments}else if hi{8.}else{4.};
   for Dq in 0..=(NA as usize){let bq=Dq as f64/NA;self.sphere(1+O,qbez(aA,MA_,H.paw,bq),(1.-bq)*(1.-bq)*x+2.*bq*(1.-bq)*gA+bq*bq*TA,p,X,true);}
   let Cq=J.vec(H.dir);let K=spec.footR[0]*spec.footR[0];let sA=spec.footR[1]*spec.footR[1]-K;let KA=spec.footR[2]*spec.footR[2]-K;let dA=norm3(cross(v3(0.,1.,0.),H.dir),v3(1.,0.,0.));let dAv=J.vec(dA);
   self.jq(1+O,H.foot,p0*K+Cq.x*Cq.x*sA+dAv.x*dAv.x*KA,p1*K+Cq.x*Cq.y*sA+dAv.x*dAv.y*KA,p2*K+Cq.x*Cq.z*sA+dAv.x*dAv.z*KA,p3*K+Cq.y*Cq.y*sA+dAv.y*dAv.y*KA,p4*K+Cq.y*Cq.z*sA+dAv.y*dAv.z*KA,p5*K+Cq.z*Cq.z*sA+dAv.z*dAv.z*KA,X,true);self.segment(1+O,b,self.Z-1,1);
  }
  b=self.Z;let u=(spec.tailN.round() as usize).clamp(1,12);for N in 0..=u{self.sphere(5,o.tail[N],o.tr(N as f64),p,X,false);if hi&&N<u{let O_=o.tail[N.saturating_sub(1)];let H_=o.tail[N];let aA=o.tail[N+1];let MA_=o.tail[(N+2).min(u)];self.sphere(5,(O_*(-1.)+H_*9.+aA*9.+MA_*(-1.))*(1./16.),o.tr(N as f64+0.5),p,X,false);}}
  self.segment(5,b,self.Z-1,1);let(hX,hY,hZ)=(o.hx,o.hy,o.hz);b=self.Z;self.ellipsoid(6,o.head,hX,hY,hZ,spec.skull.x,spec.skull.y,spec.skull.z);let mut iA=0;
  if let Some(groups)=hooks.and_then(|h|h.skull(Q,&spec)){for group in groups{self.segment(6,b,self.Z-1,if iA==0{2}else{0});iA+=1;b=self.Z;for L in group{self.ellipsoid(6,o.hp(L.x,L.y,L.z),hX,hY,hZ,L.rx,L.ry,L.rz);}}}
  self.segment(6,b,self.Z-1,if iA==0{2}else{0});
  if let Some(groups)=hooks.and_then(|h|h.lumps(o,Q,&spec)){for group in groups{b=self.Z;for L in group{self.jq(0,v3(L.px,L.py,L.pz),p0*L.r*L.r,p1*L.r*L.r,p2*L.r*L.r,p3*L.r*L.r,p4*L.r*L.r,p5*L.r*L.r,if L.free{0.}else{X},!L.free);}self.segment(0,b,self.Z-1,0);}}
  for (part,side,pose) in [(7,1,&Q.earL),(8,-1,&Q.earR)]{b=self.Z;let custom=hooks.and_then(|h|h.ears(side,pose,hi,&spec));let useCustom=custom.is_some();let MA=custom.as_ref().map_or(if hi{12}else{6},Vec::len);
   for x in 0..MA{let (NA,hh)=if let Some(v)=custom.as_ref(){let NA=v[x];(NA,NA.hh)}else{let gA=if MA>1{x as f64/(MA-1) as f64}else{0.};let TA=25.*(0.4*gA+0.6*gA*gA);let es=earShape(side as f64,pose.pitch,pose.splay,TA);(HookEar{x:es.x,y:es.y,z:es.z,a:es.a,b:es.b,hw:es.hw,hh:0.,th:es.th},1.+0.03*TA)};
    let Cq=NA.a.cos();let K=NA.a.sin();let sA=NA.b.cos();let dA=NA.b.sin();let Bf=|KA:f64,Dq:f64,bq:f64|{let QV=Dq*Cq-bq*K;let hV=Dq*K+bq*Cq;let Yq=KA*sA-QV*dA;let CA=KA*dA+QV*sA;hX*Yq+hY*CA+hZ*hV};let H1=Bf(1.,0.,0.);let H2=Bf(0.,1.,0.);let H3=Bf(0.,0.,1.);self.ellipsoid(part,o.hp(NA.x,NA.y,NA.z),H1,H2,H3,NA.hw,hh,NA.th);
   }
   self.segment(part,b,self.Z-1,3);if !(useCustom&&spec.earLoose){let b2=self.Z-1;self.ellipsoid(6,o.head,hX,hY,hZ,spec.skull.x*0.995,spec.skull.y*0.995,spec.skull.z*0.995);self.segment(part,b2,self.Z-1,0);}
  }
 }
 pub fn vq(&mut self,step:usize){assert!(step>0);for Q in 0..self.Z{let y=self.Bq_[Q];let F=self.qsh_[Q];let J=self.xq_[Q];let G=self.kA_[Q];let X=self.PA_[Q];let A=Q*Self::L;for e in (0..Self::L).step_by(step){let a=self.cosL[e];let c=self.sinL[e];let h=y*a+F*c;let p=F*a+J*c;let T=(h*a+p*c).max(0.).sqrt();self.vr[A+e]=G+h/T;self.vg[A+e]=X+p/T;self.vC[A+e]=G*a+X*c+T;}}}
 pub fn hq(&self,x:f64,y:f64,mask:u32)->f64{let mut F=-1e9;for J in 0..self.Z{if (mask>>self.partOf[J])&1!=0{continue}let G=x-self.kA_[J];let X=y-self.PA_[J];if G*G+X*X>self.Pq_[J]{continue}let A=1.-(G*G*self.lV_[J]+2.*G*X*self.RV_[J]+X*X*self.eV_[J]);if A<=0.{continue}let e=self.Uq_[J]+self.MV_[J]*G+self.M_[J]*X+(A*self.min_[J]).max(0.).sqrt();if e>F{F=e;}}F}
 /// Filter only the provably non-intersecting surfaces for a scanline.
 /// X is the same subtraction used by hq(); X*X > Pq implies the existing
 /// G*G + X*X > Pq rejection at every finite x. Keep original index order.
 pub fn hq_leg_row(&self,y:f64,out:&mut Vec<(usize,f64)>){
  out.clear();
  for J in 0..self.Z{let X=y-self.PA_[J];if X*X>self.Pq_[J]{continue}out.push((J,X));}
 }
 /// Return exact depth maxima of five disjoint surface groups at x. Leg
 /// shading previously rescanned all surfaces with masks 30 and
 /// 511^leg_mask; preserve f64 expressions and strict > per group.
 pub fn hq_leg_groups(&self,x:f64,row:&[(usize,f64)])->[f64;5]{
  let mut depths=[-1e9;5];
  for &(J,X) in row{
   let G=x-self.kA_[J];
   if G*G+X*X>self.Pq_[J]{continue}
   let A=1.-(G*G*self.lV_[J]+2.*G*X*self.RV_[J]+X*X*self.eV_[J]);if A<=0.{continue}
   let e=self.Uq_[J]+self.MV_[J]*G+self.M_[J]*X+(A*self.min_[J]).max(0.).sqrt();
   let part=self.partOf[J];let group=if (1..=4).contains(&part){part}else{0};
   if e>depths[group]{depths[group]=e;}
  }
  depths
 }
 /// Ear lining requests a surface and all its occluders at the same point.
 /// One traversal, two independent maxima with the original strict ordering.
 pub fn hq_split(&self,x:f64,y:f64,part:usize)->(f64,f64){
  let(mut surface,mut occluder)=(-1e9,-1e9);
  for J in 0..self.Z{
   let G=x-self.kA_[J];let X=y-self.PA_[J];
   if G*G+X*X>self.Pq_[J]{continue}
   let A=1.-(G*G*self.lV_[J]+2.*G*X*self.RV_[J]+X*X*self.eV_[J]);if A<=0.{continue}
   let e=self.Uq_[J]+self.MV_[J]*G+self.M_[J]*X+(A*self.min_[J]).max(0.).sqrt();
   let v=if self.partOf[J]==part{&mut surface}else{&mut occluder};
   if e>*v{*v=e;}
  }
  (surface,occluder)
 }
 pub fn prepShadow(&mut self,Q:&Pose){self.shadowF=clamp(Q.shadow.alpha,0.,1.)*0.16;self.shadowJ=Q.shadow.scale;if self.shadowF<=0.002{return}let G=8;let e=4;let X=Q.root.x;let A=Q.root.z;
  for a in 0..self.Z{let c=a*Self::L;let h=X+(self.shX_[a]-X)*self.shadowJ;let p=A+(self.shZ_[a]-A)*self.shadowJ;let T=self.shDA_[a]*self.shadowJ*self.shadowJ;let R=self.shN_[a]*self.shadowJ*self.shadowJ;let iA=self.shY_[a]*self.shadowJ*self.shadowJ;for W in (0..Self::L).step_by(e){let b=self.cosL[W];let qA=self.sinL[W];let i=T*b+R*qA;let I=R*b+iA*qA;let E=(i*b+I*qA).max(0.).sqrt();self.vr[c+W]=h+i/E;self.vg[c+W]=p+I/E;self.vC[c+W]=h*b+p*qA+E;self.vw[c+W]=E*0.95;}}
  let alpha=1.-(1.-self.shadowF).powf(1./G as f64);let alpha=(alpha*1e5).round()/1e5;self.shadowArgb=DrawSink::rgba(0.,0.,0.,alpha);
 }
 pub fn drawShadow(&self,ctx:&mut DrawSink){if self.shadowF<=0.002{return}let G=8;let e=4;ctx.save();ctx.transform(1.,0.,0.,SE,0.,0.);ctx.setFill(self.shadowArgb);for a in 0..G{let c=lerp(-4.5,4.5,a as f64/(G-1) as f64);ctx.beginPath();for h in &self.segs{let p=if h.part>=7&&h.b>h.a{h.b-h.a}else if h.a==h.b{1}else if h.part==5{2}else{1};let T=h.b.max(h.a+1);for R in (h.a..T).step_by(p){let iA=(R+p).min(h.b);let W=R*Self::L;let b=iA*Self::L;let qA=c*(0.55+self.pq_[R].max(0.)/38.);let i=c*(0.55+self.pq_[iA].max(0.)/38.);if !(qA< -self.shS_[R]&&i< -self.shS_[iA]){for I in (0..Self::L).step_by(e){let E=self.cosL[I];let S=self.sinL[I];let U=self.vC[W+I];let m=self.vC[b+I];let D=qA.max(-self.vw[W+I]);let u=i.max(-self.vw[b+I]);let k=U+D>=m+u;let f=(if k{W}else{b})+I;let v=if k{D}else{u};if I!=0{ctx.lineTo(self.vr[f]+E*v,self.vg[f]+S*v);}else{ctx.moveTo(self.vr[f]+E*v,self.vg[f]+S*v);}}ctx.closePath();}}}ctx.fill();}ctx.restore();}
 pub fn mA(&mut self,o:f64){let mut Q=1e9f64;let mut y=1e9f64;let mut F=-1e9f64;let mut J=-1e9f64;for X in 0..self.Z{let A=self.Bq_[X].max(0.).sqrt();let e=self.xq_[X].max(0.).sqrt();Q=Q.min(self.kA_[X]-A);F=F.max(self.kA_[X]+A);y=y.min(self.PA_[X]-e);J=J.max(self.PA_[X]+e);}self.uq=if o>3.{0.55}else{clamp(3.2/o,1.,1.25)};self.mq=((Q-Self::XA)/self.uq).floor()*self.uq;self.qV=((y-Self::XA)/self.uq).floor()*self.uq;self.FA=((F+Self::XA-self.mq)/self.uq).ceil() as usize+1;self.pA=((J+Self::XA-self.qV)/self.uq).ceil() as usize+1;let G=self.FA*self.pA;if G>self.bufCap{self.bufCap=(G as f64*1.3).ceil() as usize;for i in 0..9{self.fld[i].resize(self.bufCap,0.);}self.xA.resize(self.bufCap,0.);self.eA.resize(self.bufCap,0.);}}
 pub fn bA(&self,o:&mut [f32],Q:usize,y:usize,F:usize,J:f64,G:f64){
  let X=Q*Self::L;let A=y*Self::L;let mut e=[0.;Self::L];let a=Self::L/8;assert!(F>0&&a%F==0);
  for D in (0..Self::L).step_by(F){e[D]=self.vC[X+D].max(self.vC[A+D])-G;}
  let c=0.0f64.max(((-e[Self::L/2]-Self::XA-self.mq)/self.uq).floor());let h=((self.FA-1) as f64).min(((e[0]+Self::XA-self.mq)/self.uq).ceil());let p=0.0f64.max(((-e[Self::L*3/4]-Self::XA-self.qV)/self.uq).floor());let T=((self.pA-1) as f64).min(((e[Self::L/4]+Self::XA-self.qV)/self.uq).ceil());
  let R=e[0];let iA=e[a];let W=e[2*a];let b=e[3*a];let qA=e[4*a];let i=e[5*a];let I=e[6*a];let E=e[7*a];let S=(self.kA_[Q]+self.kA_[y])/2.;let U=(self.PA_[Q]+self.PA_[y])/2.;
  let m=(self.Bq_[Q].max(self.xq_[Q])*1.+self.qsh_[Q].abs()).max(0.).sqrt().max((self.Bq_[y].max(self.xq_[y])+self.qsh_[y].abs()).max(0.).sqrt())+(self.kA_[Q]-self.kA_[y]).hypot(self.PA_[Q]-self.PA_[y])/2.-G;
  let(c0,h0,p0,T0)=(c as i32,h as i32,p as i32,T as i32);
  for D in p0..=T0{let u=self.qV+D as f64*self.uq;let k=(u-U)*(u-U);for f in c0..=h0{let v=self.mq+f as f64*self.uq;let BA=D as usize*self.FA+f as usize;let uA=o[BA] as f64;if uA< -7.{continue}let AA=m+(if uA+J<Self::XA{uA+J}else{Self::XA});if AA<0.||(v-S)*(v-S)+k>AA*AA{continue}
   let N=(v+u)*0.70710678118654752440;let O_=(u-v)*0.70710678118654752440;let mut H=v-R;let mut MA=N-iA;let mut aA=0;if MA>H{H=MA;aA=a;}MA=u-W;if MA>H{H=MA;aA=2*a;}MA=O_-b;if MA>H{H=MA;aA=3*a;}MA=-v-qA;if MA>H{H=MA;aA=4*a;}MA=-N-i;if MA>H{H=MA;aA=5*a;}MA=-u-I;if MA>H{H=MA;aA=6*a;}MA=-O_-E;if MA>H{H=MA;aA=7*a;}if H>uA+J||H>Self::XA{continue}
   let mut x=(aA+F)%Self::L;let mut gA=v*self.cosL[x]+u*self.sinL[x]-e[x];x=(aA+Self::L-F)%Self::L;let mut TA=v*self.cosL[x]+u*self.sinL[x]-e[x];
   if gA>H{loop{TA=H;H=gA;aA=(aA+F)%Self::L;x=(aA+F)%Self::L;gA=v*self.cosL[x]+u*self.sinL[x]-e[x];if gA<=H{break}}}
   else{while TA>H{gA=H;H=TA;aA=(aA+Self::L-F)%Self::L;x=(aA+Self::L-F)%Self::L;TA=v*self.cosL[x]+u*self.sinL[x]-e[x];}}
   let NA=2.*H-TA-gA;if NA>1e-6{H+=(gA-TA)*(gA-TA)/(8.*NA);if J!=0.{let Cq=(J-(H-uA).abs()).max(0.)/J;o[BA]=(H.min(uA)-(Cq*Cq*J)/4.) as f32;}else if H<uA{o[BA]=H as f32;}}else if H<uA{o[BA]=H as f32;}
  }}
 }
 pub fn Xq(&self,o:&mut [f32],Q:usize,bx:[i32;4]){let F=if bx[0]<0{0}else{bx[0] as usize};let J=if bx[1]<0{0}else{bx[1] as usize};let G=if bx[2]<0{self.FA-1}else{bx[2] as usize};let X=if bx[3]<0{self.pA-1}else{bx[3] as usize};if Q==0||F>G||J>X{return}assert!(G<self.FA&&X<self.pA);let mut yA=self.yA.borrow_mut();yA.resize(o.len(),0.0f32);
  for _ in 0..Q{for A in J..=X{let e=A*self.FA+F;let a=A*self.FA+G;yA[e]=o[e];yA[a]=o[a];for c in e+1..a{yA[c]=(o[c-1]+2.*o[c]+o[c+1])*0.25;}}
   for A in J+1..X{for e in A*self.FA+F..=A*self.FA+G{o[e]=(yA[e-self.FA]+2.*yA[e]+yA[e+self.FA])*0.25;}}
  }
 }
 fn sdf_to_part(&mut self,part:usize,Q:usize,y:usize,F:usize,J:f64,G:f64){let mut fld=std::mem::take(&mut self.fld[part]);self.bA(&mut fld,Q,y,F,J,G);self.fld[part]=fld;}
 pub fn Aq(&mut self,o:f64,ssStep:usize,Q:&Pose,y:&Skeleton){
  self.mA(o);let Jn=self.FA*self.pA;self.partUsed=[false;9];
  let segs=self.segs.clone();for h in &segs{if !self.partUsed[h.part]{self.partUsed[h.part]=true;self.fld[h.part][..Jn].fill(Self::Sq as f32);}let Ei=h.b.max(h.a+1);let S=h.rim==1&&h.part!=5;for U in h.a..Ei{let u2=(U+1).min(h.b);self.sdf_to_part(h.part,U,u2,ssStep,if S&&U==Ei-1{2.5}else{0.},0.);}}
  let X=Q.root.y;let A=y.up;let e=(1.-ss(y.pelvis.y-X,17.,24.))*(1.-ss(Q.root.roll.abs(),0.2,0.6));if e>0.02&&self.spec.floorBridges{let rl:Vec<_>=segs.iter().filter(|h|h.rim==1&&h.part!=5).take(4).map(|h|(h.b,(self.pq_[h.b]-X-5.).max(0.))).collect();for I in 0..rl.len(){for E in I+1..rl.len(){self.sdf_to_part(0,rl[I].0,rl[E].0,ssStep,0.,14.*(1.-e)+1.2*rl[I].1.max(rl[E].1)+(if I==0&&E==1{self.frontSeparation*36.}else{0.}));}if I<2&&A>0.05{self.sdf_to_part(0,self.chestAt,rl[I].0,ssStep,0.,14.*(1.-e*A)+1.2*rl[I].1+self.frontSeparation*11.);}}}
  let a=0.5+4.5*(1.-e)*(1.-self.spec.limbDefinition*0.72);let hfun=|i:f64,I:f64,E:f64|{let S=E-(i-I).abs();(if i<I{i}else{I})-(if S>0.{S*S/E/4.}else{0.})};let uq=self.uq;let pfun=|i:f64|((2.*i*i)/(uq*uq)).round() as usize;
  for i in 1..=4{if self.partUsed[i]{let bx=self.Zq(i);let mut fld=std::mem::take(&mut self.fld[i]);self.Xq(&mut fld,pfun(1.1),bx);self.fld[i]=fld;}}
  let T=&self.fld[6];let R=&self.fld[7];let iA=&self.fld[8];let c=&self.fld[0];for i in 0..Jn{let I=c[i] as f64;let mut E=hfun(I,T[i] as f64,4.);for S in 1..=4{let U=hfun(I,self.fld[S][i] as f64,a);if U<E{E=U;}}self.xA[i]=E.min(hfun(T[i] as f64,R[i].min(iA[i]) as f64,self.spec.earMelt)) as f32;}
  self.eA.resize(Jn,0.);self.eA.copy_from_slice(&self.xA[..Jn]);let mut xA=std::mem::take(&mut self.xA);self.Xq(&mut xA,pfun(1.7),[-1;4]);let b=project(y.earL.tip);let qA=project(y.earR.tip);let mut I=0;for i in 0..self.pA{for E in 0..self.FA{let S=self.mq+E as f64*self.uq;let U=self.qV+i as f64*self.uq;let m=(S-b.x)*(S-b.x)+(U-b.y)*(U-b.y);let D=(S-qA.x)*(S-qA.x)+(U-qA.y)*(U-qA.y);let u=m.min(D);if u<144.{xA[I]=lerp(self.eA[I] as f64,xA[I] as f64,ss(u.sqrt(),4.,12.)) as f32;}xA[I]=hfun(xA[I] as f64,self.fld[5][I] as f64,5.) as f32;I+=1;}}
  self.Xq(&mut xA,1,[-1;4]);self.xA=xA;
 }
 pub fn Zq(&self,o:usize)->[i32;4]{let mut Q=1e9f64;let mut y=1e9f64;let mut F=-1e9f64;let mut J=-1e9f64;for G in 0..self.Z{if self.partOf[G]==o||(o>=7&&self.partOf[G]==6){let X=self.wq_[G]*1.5+4.;Q=Q.min(self.kA_[G]-X);F=F.max(self.kA_[G]+X);y=y.min(self.PA_[G]-X);J=J.max(self.PA_[G]+X);}}
  [0.max(((Q-self.mq)/self.uq).floor() as i32),0.max(((y-self.qV)/self.uq).floor() as i32),((self.FA-1) as i32).min(((F-self.mq)/self.uq).ceil() as i32),((self.pA-1) as i32).min(((J-self.qV)/self.uq).ceil() as i32)]
 }
 pub fn zq(&self,o:&[f32],Q:f64,y:usize,out:&mut Vec<Poly>,bx:[i32;4]){
  let J=self.FA*self.pA;let mut tq=self.tq.borrow_mut();tq.resize(J*2,-1i32);tq.fill(-1);let X=if bx[0]<0{0}else{bx[0] as usize};let A=if bx[1]<0{0}else{bx[1] as usize};let e=if bx[2]<0{self.FA-1}else{bx[2] as usize};let a=if bx[3]<0{self.pA-1}else{bx[3] as usize};if X>=e||A>=a{return}assert!(e<self.FA&&a<self.pA&&o.len()>=J);
  for c in A..a{for h in c*self.FA+X..c*self.FA+e{let T=(((o[h] as f64)<Q) as u8)|((((o[h+1] as f64)<Q) as u8)<<1)|((((o[h+self.FA+1] as f64)<Q) as u8)<<2)|((((o[h+self.FA] as f64)<Q) as u8)<<3);if T==0||T==15{continue}let R=h*2;let iA=(h+1)*2+1;let W=(h+self.FA)*2;let b=h*2+1;
   match T{1=>tq[b]=R as i32,2=>tq[R]=iA as i32,3=>tq[b]=iA as i32,4=>tq[iA]=W as i32,6=>tq[R]=W as i32,7=>tq[b]=W as i32,8=>tq[W]=b as i32,9=>tq[W]=R as i32,11=>tq[W]=iA as i32,12=>tq[iA]=b as i32,13=>tq[iA]=R as i32,14=>tq[R]=b as i32,5=>{tq[b]=R as i32;tq[iA]=W as i32;},10=>{tq[R]=iA as i32;tq[W]=b as i32;},_=>{}}
  }}
  let c0=A*self.FA*2;let h0=J.min((a+1)*self.FA)*2;for c in c0..h0{if tq[c]<0{continue}let mut p=Poly::new();let mut T=c as i32;while T>=0&&tq[T as usize]>=0{let t=T as usize;let R=t>>1;let iA=t&1;let W=o[R] as f64;let b=o[if iA!=0{R+self.FA}else{R+1}] as f64;let qA=clamp((Q-W)/(b-W),0.,1.);let i=R%self.FA;let I=(R-i)/self.FA;p.push(self.mq+(i as f64+if iA!=0{0.}else{qA})*self.uq);p.push(self.qV+(I as f64+if iA!=0{qA}else{0.})*self.uq);let E=tq[t];tq[t]=-1;T=E;}
   if p.len()<12{continue}for _ in 0..y{let R=p.len();let mut iA=vec![0.;R];for W in 0..R{iA[W]=(p[(W+R-2)%R]+2.*p[W]+p[(W+2)%R])/4.;}p=iA;}out.push(p);
  }
 }
 pub fn Nq(o:&mut DrawSink,polys:&[Poly]){o.beginPath();for y in polys{let F=y.len();if F<2{continue}o.moveTo((y[F-2]+y[0])/2.,(y[F-1]+y[1])/2.);for J in (0..F).step_by(2){let G=(J+2)%F;o.quadraticCurveTo(y[J],y[J+1],(y[J]+y[G])/2.,(y[J+1]+y[G+1])/2.);}o.closePath();}}
 // Rim occlusion and interpolated strip geometry. Original projected slopes
 // and depth masks, not a screen-space stroke approximation.
 pub fn dq(&self,o:&mut DrawSink,Q:f64){
  let F=0.85f64.max(1./Q);o.setFill(0xff000000|self.spec.colors.rim);o.beginPath();
  for J in &self.segs{if J.rim==0{continue}let G=J.rim;let X=1u32<<J.part;let A=if G==1{X}else if G==2{X|(1<<7)|(1<<8)}else{X|(1<<6)};let limb=if G==1&&J.part!=5{self.spec.limbDefinition}else{0.};let e=if G==3{5.}else if G==2{0.8}else{0.6-1.55*limb};let a=if G==3{14.}else if G==2{5.}else{3.6-1.45*limb};let hasC=G==3;let c=if hasC{project(if J.part==7{self.sk.earL.tip}else{self.sk.earR.tip})}else{Proj::default()};let mut polys=Vec::<Poly>::new();self.zq(&self.fld[J.part],0.,3,&mut polys,self.Zq(J.part));
   for h in polys{let p=h.len()/2;let mut T=vec![0.0f32;p];let mut R=vec![0.0f32;p];let mut iA=vec![0.0f32;p];let mut W=false;
    for I in 0..p{let E=(I+p-2)%p;let S=(I+2)%p;let U=h[S*2]-h[E*2];let m=h[S*2+1]-h[E*2+1];let mut D=U.hypot(m);if D==0.{D=1.;}R[I]=(m/D) as f32;iA[I]=(-U/D) as f32;let u=h[I*2];let k=h[I*2+1];let mut f=0.;let mut v=0.;
     for AA in J.a..=J.b{let N=u-self.kA_[AA];let O=k-self.PA_[AA];let H=N.hypot(O)-self.wq_[AA];if H>12.{continue}let aA=if H>0.{(-H/1.5).exp()}else{1.};f+=aA*(self.Uq_[AA]+self.MV_[AA]*N+self.M_[AA]*O);v+=aA;}if v<1e-9{continue}f/=v;
     let BA=self.hq(u+R[I] as f64*0.6,k+iA[I] as f64*0.6,A);
     let gi=(((k-self.qV)/self.uq).round() as i32).clamp(0,self.pA as i32-1) as usize*self.FA+(((u-self.mq)/self.uq).round() as i32).clamp(0,self.FA as i32-1) as usize;
     let uA=-(self.xA[gi] as f64);if BA> -1e8&&BA<f+0.4+limb{let mut val=ss(f-BA,e,a)*ss(uA,0.8-0.6*limb,2.6-0.6*limb);if hasC{val*=1.-ss((u-c.x).hypot(k-c.y),7.,15.);}T[I]=val as f32;if T[I]>0.{W=true;}}
    }
    if !W{continue}let b=1.0f64.max((2.6/self.uq).round()) as i32;
    let wrap=|s:usize,m:i32|((s as i32+m).rem_euclid(p as i32)) as usize;
    for mode in [0,1,1,0]{let mut E=vec![0.0f32;p];for S in 0..p{let mut U=T[S];for m in -b..=b{let v=T[wrap(S,m)];U=if mode==0{U.max(v)}else{U.min(v)};}E[S]=U;}T=E;}
    for _ in 0..2{let mut E=vec![0.0f32;p];for S in 0..p{let mut U=0.0f32;for m in -b..=b{U+=T[wrap(S,m)];}E[S]=U/(2*b+1) as f32;}T=E;}
    let mut i=0;while i<p&&T[i]>0.04{i+=1;}if i==p{i=0;}let mut I=0;while I<p{if T[(i+I)%p]<=0.04{I+=1;continue}let mut E=I;let mut S=0.;let mut U=0.0f32;while E<p&&T[(i+E)%p]>0.04{let m=(i+E)%p;let D=(m+1)%p;S+=(h[D*2]-h[m*2]).hypot(h[D*2+1]-h[m*2+1]);U=U.max(T[m]);E+=1;}
     if S>9.-3.*limb&&U>0.45{for m in I..E{let D=(i+m)%p;if m==I{o.moveTo(h[D*2],h[D*2+1]);}else{o.lineTo(h[D*2],h[D*2+1]);}}for m in (I..E).rev(){let D=(i+m)%p;let u=T[D] as f64*(F+limb*0.38);o.lineTo(h[D*2]-R[D] as f64*u,h[D*2+1]-iA[D] as f64*u);}o.closePath();}
     I=E;
    }
   }
  }
  o.fill();
 }
}

#[cfg(test)]
mod depth_group_tests {
 use super::*;
 #[test]
 fn grouped_and_scanline_depths_match_independent_masks_bitwise(){
  let mut e=RigEngine::new();
  // Elliptical, overlapping and coincident surfaces, all part numbers.
  // Multiple equal depths exercise the original strict, first-wins tie.
  for part in 0..9 {for i in 0..4{
   let x=(part%3) as f64*4.5+i as f64*0.25;
   let y=(part/3) as f64*3.25+2.;
   let z=if i==3{1.25}else{i as f64-1.};
   e.jq(part,v3(x,y,z),9.+i as f64,0.25,0.5,4.+i as f64,0.2,6.,0.,false);
  }}
  let mut row=Vec::new();
  for j in -36..=36{
   let y=j as f64*0.5;e.hq_leg_row(y,&mut row);
   for i in -20..=50{
    let x=i as f64*0.5;let got=e.hq_leg_groups(x,&row);
    assert_eq!(got[0].to_bits(),e.hq(x,y,30).to_bits());
    for part in 1..=4{assert_eq!(got[part].to_bits(),e.hq(x,y,511^(1<<part)).to_bits());}
    for part in [7,8] {
     let (on,off)=e.hq_split(x,y,part);
     assert_eq!(on.to_bits(),e.hq(x,y,511^(1<<part)).to_bits());
     assert_eq!(off.to_bits(),e.hq(x,y,1<<part).to_bits());
    }
   }
  }
 }
}
