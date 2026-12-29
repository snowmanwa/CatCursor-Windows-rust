//! Real-time exact hamster/rabbit adapters from upstream Windows/native/rig/small_exact.h (MIT).
#![allow(non_snake_case,non_upper_case_globals,unused_variables,dead_code)]
use crate::rig_engine::*;
use crate::draw_sink::DrawSink;
use std::sync::LazyLock;
use std::cell::Cell;
#[inline] fn mn(a:f64,b:f64)->f64{if b<a{b}else{a}}
#[inline] fn mx(a:f64,b:f64)->f64{if a<b{b}else{a}}
#[inline] fn cl(v:f64)->f64{clamp(v,0.0,1.0)}
#[inline] fn iq(a:f64,b:f64,x:f64)->f64{ss(x,a,b)}
fn sv(a:Vec3,s:f64)->Vec3{v3(a.x*s,a.y*s,a.z*s)}
fn addv(a:Vec3,b:Vec3)->Vec3{v3(a.x+b.x,a.y+b.y,a.z+b.z)}
fn subv(a:Vec3,b:Vec3)->Vec3{v3(a.x-b.x,a.y-b.y,a.z-b.z)}
fn crossv(a:Vec3,b:Vec3)->Vec3{v3(a.y*b.z-a.z*b.y,a.z*b.x-a.x*b.z,a.x*b.y-a.y*b.x)}
fn lerpv(a:Vec3,b:Vec3,t:f64)->Vec3{v3(a.x+(b.x-a.x)*t,a.y+(b.y-a.y)*t,a.z+(b.z-a.z)*t)}
fn addScaled(a:Vec3,b:Vec3,s:f64)->Vec3{v3(a.x+b.x*s,a.y+b.y*s,a.z+b.z*s)}
fn nrm3(x:f64,y:f64,z:f64)->Vec3{let l=(x*x+y*y+z*z).sqrt();v3(x/l,y/l,z/l)}
#[derive(Clone,Copy)]
struct Basis{q:Vec3,e1:Vec3,e2:Vec3,s:Proj,t:[Proj;3],depth:f64}
impl Basis{
 fn at(&self,x:f64,y:f64,z:f64)->[f64;2]{[self.s.x+self.t[0].x*x+self.t[1].x*y+self.t[2].x*z,self.s.y+self.t[0].y*x+self.t[1].y*y+self.t[2].y*z]}
 fn rim(&self,ang:f64)->[f64;2]{let c=ang.cos();let sn=ang.sin();self.at(self.e1.x*c+self.e2.x*sn,self.e1.y*c+self.e2.y*sn,self.e1.z*c+self.e2.z*sn)}
}
fn makeBasis(center:Vec3,a0:Vec3,a1:Vec3,a2:Vec3)->Basis{
 let d=v3(0.0,SE,CE);let axes=[a0,a1,a2];let mut c=[0.0;3];for i in 0..3{c[i]=dot(axes[i],d)/mx(1e-12,dot(axes[i],axes[i]));}
 let nv=norm3(if c[0]==0.0&&c[1]==0.0&&c[2]==0.0{v3(0.,0.,1.)}else{v3(c[0],c[1],c[2])},v3(0.,0.,1.));
 let basis=if nv.y.abs()<0.9{v3(0.,1.,0.)}else{v3(1.,0.,0.)};
 let n=norm3(crossv(basis,nv),v3(1.,0.,0.));let Y=crossv(nv,n);let s=project(center);
 Basis{q:nv,e1:n,e2:Y,s,t:[project(axes[0]),project(axes[1]),project(axes[2])],depth:s.depth}
}
fn polyPath(o:&mut DrawSink,pts:&[[f64;2]]){
 for (i,p) in pts.iter().enumerate(){if i!=0{o.lineTo(p[0],p[1]);}else{o.moveTo(p[0],p[1]);}}
 o.closePath();
}
fn rimPath(o:&mut DrawSink,b:&Basis,n:i32){
 o.beginPath();for i in 0..n{let p=b.rim((i as f64/n as f64)*TAU);if i!=0{o.lineTo(p[0],p[1]);}else{o.moveTo(p[0],p[1]);}}o.closePath();
}
fn capFill(o:&mut DrawSink,b:&Basis,mut d:Vec3,DA:f64,color:u32,Y:f64){
 d=norm3(d,v3(0.,0.,1.));let s=b.q;let t=dot(d,s);let l=mx(0.0,1.0-DA*DA).sqrt();
 let q=subv(s,sv(d,t));let V=len3(q);
 let r=norm3(q,if d.y.abs()<0.9{norm3(v3(d.z,0.,-d.x),v3(1.,0.,0.))}else{v3(1.,0.,0.)});
 let g=crossv(d,r);let C=if V<1e-5{if t>0.{-2.}else{2.}}else{(-DA*t)/(l*V)};
 if C>=1.&&t<DA{return;}
 let mut w=Vec::new();
 let L=if C>=1.{0.}else if C<=-1.{PI}else{clamp(C,-1.,1.).acos()};
 let P=|EA:f64|{let Z=l*EA.cos();let IA=l*EA.sin();v3(d.x*DA+r.x*Z+g.x*IA,d.y*DA+r.y*Z+g.y*IA,d.z*DA+r.z*Z+g.z*IA)};
 o.setFill(color);o.beginPath();
 if L==0.{rimPath(o,b,40);}else{
  let EA=mx(6.,((Y*L)/PI).ceil()) as i32;
  for Z in 0..=EA{let v=P(L*((2.*Z as f64)/EA as f64-1.));w.push(b.at(v.x,v.y,v.z));}
  if L<PI{let Z=P(L);let IA=dot(Z,b.e2).atan2(dot(Z,b.e1));let zA=dot(d,b.e2).atan2(dot(d,b.e1))-IA;let rq=zA.sin().atan2(zA.cos());let nA=(rq.abs()*6.).ceil() as i32;for vA in 1..2*nA{w.push(b.rim(IA+(rq*vA as f64)/nA as f64));}}
  polyPath(o,&w);
 }o.fill();
}
fn makeProfile(patches:&[(Vec3,f64)],dirY:f64,dirZ:f64,smoothPasses:usize)->Vec<Vec3>{
 let q=nrm3(0.,dirY,dirZ);let V=v3(1.,0.,0.);let r=v3(0.,q.z,-q.y);
 let gp=|a:f64,w:f64|{let cw=w.cos();let sw=w.sin();let ca=a.cos();let sa=a.sin();v3(q.x*cw+(V.x*ca+r.x*sa)*sw,q.y*cw+(V.y*ca+r.y*sa)*sw,q.z*cw+(V.z*ca+r.z*sa)*sw)};
 let mut d=[0.;64];
 for l in 0..64{let mut w=1.6;while w>0.1{let p=gp((l as f64/64.)*TAU,w);let mut hit=false;for pt in patches{if dot(p,pt.0)>pt.1{hit=true;break;}}if hit{break;}w-=0.005;}d[l]=w;}
 for _ in 0..smoothPasses{let q0=d;for v in 0..64{d[v]=(q0[(v+63)%64]+2.*q0[v]+q0[(v+1)%64])/4.;}}
 (0..64).map(|i|gp((i as f64/64.)*TAU,d[i])).collect()
}
fn arcRim(t:&mut Vec<[f64;2]>,b:&Basis,g:f64,C:f64){
 let mut w=(C-g)%TAU;if w<0.{w+=TAU;}if w>PI*1.5{w-=TAU;}
 let L=(w.abs()*6.).ceil() as i32;for P in 1..L{t.push(b.rim(g+(w*P as f64)/L as f64));}
}
fn profileFill(o:&mut DrawSink,b:&Basis,prof:&[Vec3],color:u32){
 let n=prof.len();let Yv:Vec<_>=prof.iter().map(|p|dot(*p,b.q)).collect();let mut r=0;
 while r<n&&Yv[r]>0.{r+=1;}
 if r<n{let mut g=0;while g<n&&Yv[(r+g)%n]<=0.{g+=1;}if g==n{return;}}
 let mut t=Vec::new();let interp=|g:usize,C:usize|{let w=Yv[g]/(Yv[g]-Yv[C]);let L=lerpv(prof[g],prof[C],w);dot(L,b.e2).atan2(dot(L,b.e1))};
 let(mut first,mut second)=(0.,0.);let(mut hasFirst,mut hasSecond)=(false,false);
 for g in 0..n{let C=(r+g)%n;let w=(C+1)%n;if Yv[C]>0.{t.push(b.at(prof[C].x,prof[C].y,prof[C].z));}
 if (Yv[C]>0.)!=(Yv[w]>0.){let L=interp(C,w);if Yv[w]>0.{if hasFirst{arcRim(&mut t,b,first,L);}else{second=L;hasSecond=true;}}else{first=L;hasFirst=true;}t.push(b.rim(L));}}
 if hasFirst&&hasSecond{arcRim(&mut t,b,first,second);}
 o.setFill(color);o.beginPath();polyPath(o,&t);o.fill();
}
fn capsulePathXY(o:&mut DrawSink,x1:f64,y1:f64,r1:f64,x2:f64,y2:f64,r2:f64){
 let dx=x2-x1;let dy=y2-y1;let d=dx.hypot(dy);let ang=dy.atan2(dx);
 let s=clamp((r1-r2)/mx(d,0.001),-1.,1.).acos();
 if d<=(r1-r2).abs(){let(tx,ty,R)=if r1>r2{(x1,y1,r1)}else{(x2,y2,r2)};o.moveTo(tx+R,ty);o.arc(tx,ty,R,0.,TAU,false);return;}
 o.arc(x1,y1,r1,ang+s,ang-s+TAU,false);o.arc(x2,y2,r2,ang-s,ang+s,false);o.closePath();
}
fn capsulePath(o:&mut DrawSink,a:Proj,r1:f64,b:Proj,r2:f64){capsulePathXY(o,a.x,a.y,r1,b.x,b.y,r2);}
fn headLumpPath(o:&mut DrawSink,sk:&Skeleton,cx:f64,cy:f64,cz:f64,rx:f64,ry:f64,rz:f64){
 let a=project(sk.hp(cx,cy,cz));let c=[project(sk.hx),project(sk.hy),project(sk.hz)];let h=[rx,ry,rz];
 for p in 0..40{let T=(p as f64/40.)*TAU;let R=T.cos();let iA=T.sin();let mut qA:f64=0.;let mut ii=[0.;3];
 for E in 0..3{let S=(c[E].x*R+c[E].y*iA)*h[E];ii[E]=S;qA+=S*S;}
 if qA.abs()<1e-12{qA=1.;}
 let(mut W,mut b)=(0.,0.);for E in 0..3{W+=(c[E].x*h[E]*ii[E])/qA;b+=(c[E].y*h[E]*ii[E])/qA;}
 if p!=0{o.lineTo(a.x+W,a.y+b);}else{o.moveTo(a.x+W,a.y+b);}}
 o.closePath();
}
#[derive(Default,Clone,Copy)]
struct DecalPoint{u:f64,v:f64,f:f64,ok:bool}
struct Decal<'a>{h:Vec3,iA:Vec3,W:Vec3,J:[f64;3],head:f64,E:&'a RigEngine,F:f64}
impl Decal<'_>{
 fn sample(&self,b:f64,qA:f64)->DecalPoint{
  let sk=&self.E.sk;let J=self.J;let mut i=self.h.x+self.iA.x*b+self.W.x*qA;let mut I=self.h.y+self.iA.y*b+self.W.y*qA;let mut Ev=self.h.z+self.iA.z*b+self.W.z*qA;
  let den=(i/J[0])*(i/J[0])+(I/J[1])*(I/J[1])+(Ev/J[2])*(Ev/J[2]);let S=1./mx(den,1e-12).sqrt();i*=S;I*=S;Ev*=S;
  let U=i/(J[0]*J[0]);let m=I/(J[1]*J[1]);let D=Ev/(J[2]*J[2]);let u=(U*U+m*m+D*D).sqrt();
  let k=sk.hx.y*U+sk.hy.y*m+sk.hz.y*D;let f2=sk.hx.z*U+sk.hy.z*m+sk.hz.z*D;let v=sk.hp(i,I,Ev);let BA=(k*SE+f2*CE)/mx(u,1e-12)/self.head;
  let uA=v.x;let AA=v.z*SE-v.y*CE;let N=v.z*CE+v.y*SE;
  DecalPoint{u:uA,v:AA,f:BA,ok:BA>0.06&&self.E.hq(uA,AA,1<<6)<N+self.F}
 }
}
fn makeDecal(E:&RigEngine,Q:f64,y:f64,F:f64)->Decal<'_>{
 let J=[E.spec.skull.x,E.spec.skull.y,E.spec.skull.z];let head=E.spec.headScale;
 let A=Q.sin()*y.cos();let evv=y.sin();let a=Q.cos()*y.cos();let den=(A/J[0])*(A/J[0])+(evv/J[1])*(evv/J[1])+(a/J[2])*(a/J[2]);let c=1./mx(den,1e-12).sqrt();let(hh,p,T)=(A*c,evv*c,a*c);
 let R0=v3(hh/(J[0]*J[0]),p/(J[1]*J[1]),T/(J[2]*J[2]));let R=norm3(R0,v3(0.,0.,1.));let iA=norm3(v3(R.z,0.,-R.x),v3(1.,0.,0.));let W=crossv(R,iA);
 Decal{h:v3(hh,p,T),iA,W,J,head,E,F}
}
fn rabbitCheekPoints(sk:&Skeleton,cx:f64,cy:f64,cz:f64,r:[f64;3],DA:f64)->Vec<[f64;2]>{
 let V3=[project(sk.hx),project(sk.hy),project(sk.hz)];let s0=project(sk.hp(0.,cy*DA,cz*DA));let tx=V3[0].x*cx*DA;let ly=V3[0].y*cx*DA;let mut w=Vec::new();
 for L in 0..40{let P=(L as f64/40.)*TAU;let cc=P.cos();let sn=P.sin();let mut IA=[0.;3];for j in 0..3{IA[j]=(V3[j].x*cc+V3[j].y*sn)*r[j]*DA;}
 let mut zA=(IA[0]*IA[0]+IA[1]*IA[1]+IA[2]*IA[2]).sqrt();if zA==0.{zA=1.;}
 let rq=if tx*cc+ly*sn>0.{1.}else{-1.};let mut nA=s0.x+rq*tx;let mut vA=s0.y+rq*ly;for j in 0..3{nA+=(V3[j].x*r[j]*DA*IA[j])/zA;vA+=(V3[j].y*r[j]*DA*IA[j])/zA;}
 w.push([nA,vA]);}
 let mut area=0.;for i in 0..w.len(){let p=w[i];let q=w[(i+1)%w.len()];area+=p[0]*q[1]-q[0]*p[1];}if area<0.{w.reverse();}w
}
fn rabbitEarChain(side:i32,ear:&Ear,fold:f64,t:i32)->Vec<HookEar>{
 let side=side as f64;let mut out=Vec::new();let(mut qx,mut qy,mut qz)=(side*8.5,12.,-3.);let V=35./t as f64;
 for g in 0..=t{let C=g as f64/t as f64;let w=-(clamp(ear.pitch,-0.6,2.4)*lerp(0.8,1.06,C)+(0.12+fold)*C*C);let L=-(0.2+clamp(ear.splay,-0.7,2.2)-0.16*C)*side;
 let P=0.62+0.38*(mn(1.,C/0.62)*PI/2.).sin()-0.5*cl((C-0.62)/0.38).powf(2.);
 out.push(HookEar{x:qx,y:qy,z:qz,a:w,b:L,hw:6.6*P,hh:2.6+0.6*P,th:4.*P});let cw=w.cos();let sw=w.sin();qx+=-L.sin()*cw*V;qy+=L.cos()*cw*V;qz+=sw*V;
 }out
}
fn rabbitProfile()->&'static [Vec3]{
 static P:LazyLock<Vec<Vec3>>=LazyLock::new(||{makeProfile(&[(nrm3(0.3,-0.52,0.85),0.86),(nrm3(-0.3,-0.52,0.85),0.86)],-0.55,0.9,6)});&P
}
fn hamsterProfile()->&'static [Vec3]{
 static P:LazyLock<Vec<Vec3>>=LazyLock::new(||{makeProfile(&[(nrm3(0.62,-0.5,0.62),0.79),(nrm3(-0.62,-0.5,0.62),0.79),(nrm3(0.,-0.6,1.),0.82)],-0.62,1.,5)});&P
}
const EQ_BODY_R:f64=18.;const EQ_CX:f64=15.;const EQ_CY:f64=-8.5;const EQ_CZ:f64=6.;const EQ_EAR_X:f64=19.;const EQ_EAR_Y:f64=16.;const EQ_EAR_R:f64=7.2;const EQ_BZ:f64=0.55;const EQ_HY:f64=0.62;const EQ_HZ:f64=0.6;const EQ_HZ0:f64=4.;const EQ_BY:f64=10.5;const EQ_TL:f64=-40.;
#[derive(Clone,Copy)]struct EarGeom{x:f64,y:f64,z:f64,a:f64,b:f64,r:f64}
fn earGeom(M:f64,e:&Ear)->EarGeom{
 let hA=-clamp(e.pitch,-0.5,1.7)*0.8;let d=-0.52-0.5*clamp(e.splay,-0.6,1.);let DA=EQ_EAR_R;
 let(n,Y,s)=(EQ_EAR_X-4.,EQ_EAR_Y-5.,-2.);let t=DA*0.95*hA.cos();let l=DA*0.95*hA.sin();
 EarGeom{x:M*(n-t*d.sin()),y:Y+t*d.cos(),z:s+l,a:hA,b:M*d,r:DA}
}
pub struct HamsterExactHooks;
pub static HAMSTER:HamsterExactHooks=HamsterExactHooks;
pub struct RabbitExactHooks;
pub static RABBIT:RabbitExactHooks=RabbitExactHooks;
// Original lastFold is written by skull immediately before consumers' ears hook.
// Thread-local preserves original call-order behavior, prevents cross-baker races.
thread_local!{static RABBIT_LAST_FOLD:Cell<f64>=const{Cell::new(0.)};}
impl AnimalHooks for HamsterExactHooks{
 fn family(&self)->&'static str{"hamster"}
 fn supports(&self)->u32{HK_FACE|HK_EARS|HK_SKULL|HK_PAINT|HK_POSE}
 fn pose(&self,M:&mut Pose,_:&AnimalSpec){
  let hAy=M.pelvis.y;let dY=M.chest.y;let DAx=M.head.x;let DAy=M.head.y;let DAz=M.head.z;
  let n=DAx-M.chest.x;let Y=DAy-M.chest.y;let s=DAz-M.chest.z;let t=dY-hAy;
  M.pelvis.y=EQ_BY+1.+0.36*hAy;M.chest.y=M.pelvis.y-1.+0.62*t;M.pelvis.z*=EQ_BZ;M.chest.z*=EQ_BZ;
  M.head.x=M.chest.x+0.75*n;M.head.y=M.chest.y+EQ_HY*Y;M.head.z=M.chest.z+EQ_HZ*s+EQ_HZ0;
  let l=M.legFL;let q=M.legFR;let V=iq(0.,34.,mn(l.y,q.y))*iq(28.,38.,mn(l.z,q.z));
  M.chest.y+=11.*V;M.chest.z+=4.*V;M.head.y+=11.*V;M.head.z+=3.*V;
  if M.legBL.y>0.{M.legBL.y*=0.5;}if M.legBR.y>0.{M.legBR.y*=0.5;}
  let r=M.eyes.open;M.eyes.open=if r<0.42{0.1*r}else{lerp(0.042,mx(r,0.6),iq(0.42,0.5,r))};
  M.hamCheek=clamp(mx(M.tail.wave,M.spinner.alpha*(0.72+0.28*M.spinner.phase.sin())),0.,1.);
  M.hamNose=M.tail.phase.sin();let ground=clamp(M.tail.ground,0.,1.);
  M.tail.lift=lerp(180.,lerp(EQ_TL,35.,ss(t,4.,16.)),ground)*DEG;M.tail.curlUp=0.6;M.tail.side=0.4*clamp(M.tail.side,-0.6,0.6);M.tail.curlSide=0.;M.tail.wave=0.;M.tail.phase=0.;
 }
 fn skull(&self,Q:&Pose,_:&AnimalSpec)->Option<Vec<Vec<HookSkullLump>>>{
  let c=Q.hamCheek;let rx=EQ_CX+2.5*c;let r0=12.+3.4*c;let r1=10.+2.6*c;let r2=11.+2.*c;
  Some(vec![vec![HookSkullLump{x:rx,y:EQ_CY,z:EQ_CZ,rx:r0,ry:r1,rz:r2},HookSkullLump{x:-rx,y:EQ_CY,z:EQ_CZ,rx:r0,ry:r1,rz:r2}]])
 }
 fn ears(&self,side:i32,e:&Ear,_:bool,_:&AnimalSpec)->Option<Vec<HookEar>>{
  let side=side as f64;let h=earGeom(side,e);
  Some((0..3).map(|i|{let n=1.-i as f64*0.18;HookEar{x:h.x*n+side*(EQ_EAR_X-6.)*(1.-n),y:h.y*n+(EQ_EAR_Y-7.)*(1.-n),z:h.z*n-2.*(1.-n),hw:h.r,hh:h.r,th:h.r,a:h.a,b:h.b}}).collect())
 }
 fn paint(&self,E:&mut RigEngine,o:&mut DrawSink,P:&Pose,_:bool)->bool{hamsterPaint(E,o,P)}
 fn face(&self,E:&mut RigEngine,o:&mut DrawSink,P:&Pose,_:f64,_:bool)->bool{hamsterFace(E,o,P)}
}
impl AnimalHooks for RabbitExactHooks{
 fn family(&self)->&'static str{"rabbit"}
 fn supports(&self)->u32{HK_FACE|HK_EARS|HK_SKULL|HK_LUMPS|HK_PAINT|HK_POSE}
 fn pose(&self,M:&mut Pose,_:&AnimalSpec){
  let ox=M.head.x-M.chest.x;let oy=M.head.y-M.chest.y;let oz=M.head.z-M.chest.z;let g=M.chest.y-M.pelvis.y;
  M.pelvis.y=3.5+0.74*M.pelvis.y;M.chest.y=M.pelvis.y-2.+0.86*g;M.pelvis.z*=0.72;M.chest.z*=0.74;
  M.head.x=M.chest.x+0.85*ox;M.head.y=M.chest.y+0.76*oy;M.head.z=M.chest.z+0.66*oz+2.5;
  let C=M.legFL;let w=M.legFR;let L=iq(8.,34.,mn(C.y,w.y))*iq(28.,38.,mn(C.z,w.z));
  M.chest.y+=7.*L;M.chest.z+=5.*L;M.head.y+=7.*L;M.head.z+=4.*L;
  let P=M.eyes.open;M.eyes.open=if P<0.42{0.1*P}else{lerp(0.042,mx(P,0.6),iq(0.42,0.5,P))};
  M.rabTip=clamp(M.tail.wave,-1.6,2.2);M.rabNose=M.tail.phase.sin();
  let EA=clamp((M.chest.y-M.pelvis.y).atan2(mx(4.,(M.chest.x-M.pelvis.x).hypot(M.chest.z-M.pelvis.z))),-0.6,0.5)*(1.-iq(8.,18.,g));
  M.tail.lift=lerp(180.,lerp(-42.-22.*EA,12.,iq(8.,18.,g)),cl(M.tail.ground))*DEG;
  M.tail.curlUp=0.;M.tail.side=0.;M.tail.curlSide=0.;M.tail.wave=0.;M.tail.phase=0.;M.tail.ground=0.;
 }
 fn skull(&self,Q:&Pose,_:&AnimalSpec)->Option<Vec<Vec<HookSkullLump>>>{
  RABBIT_LAST_FOLD.with(|v|v.set(Q.rabTip));
  Some(vec![vec![HookSkullLump{x:12.,y:-8.,z:8.,rx:9.,ry:8.5,rz:9.5},HookSkullLump{x:-12.,y:-8.,z:8.,rx:9.,ry:8.5,rz:9.5}]])
 }
 fn ears(&self,side:i32,e:&Ear,hi:bool,_:&AnimalSpec)->Option<Vec<HookEar>>{
  let fold=RABBIT_LAST_FOLD.with(Cell::get);let mut out=rabbitEarChain(side,e,fold,if hi{12}else{7});out.reverse();Some(out)
 }
 fn lumps(&self,sk:&Skeleton,_:&Pose,_:&AnimalSpec)->Option<Vec<Vec<HookLump>>>{
  Some([&sk.legBL,&sk.legBR].into_iter().map(|L|{let p1=L.foot+L.dir*(-1.);let p2=L.foot+L.dir*7.;vec![HookLump{px:p1.x,py:p1.y,pz:p1.z,r:4.4,free:false},HookLump{px:p2.x,py:p2.y,pz:p2.z,r:3.9,free:false}]}).collect())
 }
 fn paint(&self,E:&mut RigEngine,o:&mut DrawSink,P:&Pose,_:bool)->bool{rabbitPaint(E,o,P)}
 fn face(&self,E:&mut RigEngine,o:&mut DrawSink,P:&Pose,_:f64,_:bool)->bool{rabbitFace(E,o,P)}
}
#[derive(Clone,Copy)]
struct HamLegDraw{depth:f64,overBody:f64,overHead:f64,isFront:bool,Sq:f64,jq:Proj,YA:Proj,oq:Basis,XA:Proj}
fn hamFurDraw(o:&mut DrawSink,ld:&HamLegDraw,fur:u32,uq:f64){
 if uq<=0.||ld.Sq<=0.{return;}o.setFill(fur);o.beginPath();if ld.isFront{capsulePath(o,ld.jq,5.*ld.Sq*uq,ld.YA,4.6*ld.Sq*uq);}else{capsulePath(o,ld.jq,8.2*uq,ld.YA,5.*uq);}o.fill();
}
fn hamPawDraw(o:&mut DrawSink,ld:&HamLegDraw,pink:u32,uq:f64){
 if uq<=0.{return;}o.setFill(pink);o.beginPath();let mut pts=Vec::new();for j in 0..20{let xA=ld.oq.rim((j as f64/20.)*TAU);pts.push([ld.XA.x+(xA[0]-ld.XA.x)*uq,ld.XA.y+(xA[1]-ld.XA.y)*uq]);}polyPath(o,&pts);o.fill();
}
fn hamZ(o:&mut DrawSink,EA:&[HamLegDraw],fur:u32,pink:u32,vA:impl Fn(&HamLegDraw)->f64){
 for ld in EA{hamFurDraw(o,ld,fur,vA(ld));}for ld in EA{hamPawDraw(o,ld,pink,vA(ld));}
}
struct Cheek{x:f64,y:f64,z:f64,r:[f64;3]}
fn hamCheekPath(o:&mut DrawSink,sk:&Skeleton,IA:&Cheek,DA:f64){
 let Yp=[project(sk.hx),project(sk.hy),project(sk.hz)];let s0=project(sk.hp(0.,IA.y*DA,IA.z*DA));let tx=Yp[0].x*IA.x*DA;let ly=Yp[0].y*IA.x*DA;let mut qpts=Vec::new();
 for Vn in 0..40{let rr=(Vn as f64/40.)*TAU;let cc=rr.cos();let sn=rr.sin();let mut ww=[0.;3];
 for zx in 0..3{ww[zx]=(Yp[zx].x*cc+Yp[zx].y*sn)*IA.r[zx]*DA;}let mut LL=(ww[0]*ww[0]+ww[1]*ww[1]+ww[2]*ww[2]).sqrt();if LL==0.{LL=1.;}
 let Pn2=if tx*cc+ly*sn>0.{1.}else{-1.};let mut EAx=s0.x+Pn2*tx;let mut Zy=s0.y+Pn2*ly;
 for zx in 0..3{EAx+=(Yp[zx].x*IA.r[zx]*DA*ww[zx])/LL;Zy+=(Yp[zx].y*IA.r[zx]*DA*ww[zx])/LL;}qpts.push([EAx,Zy]);
 }polyPath(o,&qpts);
}
fn hamRq(o:&mut DrawSink,sk:&Skeleton,skullR:[f64;3],IA:&Cheek,zA:&Basis,fur:u32,cream:u32,vA:f64){
 if vA<=0.{return;}o.save();o.beginPath();headLumpPath(o,sk,0.,0.,0.,skullR[0]*vA,skullR[1]*vA,skullR[2]*vA);hamCheekPath(o,sk,IA,vA);o.setFill(fur);o.fill();o.clip(false);profileFill(o,zA,hamsterProfile(),cream);o.restore();
}
fn hamsterPaint(E:&RigEngine,o:&mut DrawSink,P:&Pose)->bool{
 let sp=&E.spec;let sk=&E.sk;let fur=0xff000000|sp.colors.fur;let pink=0xff000000|sp.colors.pink;let cream=0xff000000|sp.colors.cream;
 let t=[sk.hx,sk.hy,sk.hz];let skullR=[sp.skull.x,sp.skull.y,sp.skull.z];let headDepth=project(sk.head).depth;
 let V=norm3(subv(sk.chest,sk.pelvis),v3(0.,1.,0.));let r=sk.back;let g=crossv(r,V);let C=len3(subv(sk.chest,sk.pelvis))/2.;let w=EQ_BODY_R+1.5;let L=sk.up;
 let Pn=makeBasis(lerpv(sk.pelvis,sk.chest,0.5),sv(g,w),sv(r,w),sv(V,C+w));
 let mut EA=Vec::new();
 for WA in [&sk.legFL,&sk.legFR,&sk.legBL,&sk.legBR]{
  let c1=if WA.front{lerpv(WA.hip,sk.chest,0.22)}else{WA.knee};let jq=project(c1);let YA=project(WA.paw);let vq=WA.dir;let hq=norm3(crossv(v3(0.,1.,0.),vq),v3(1.,0.,0.));
  let oq=makeBasis(WA.foot,sv(hq,5.4),sv(crossv(vq,hq),4.8),sv(vq,7.2));
  let Sq=if WA.front{ss(WA.paw.y-P.root.y,12.,26.)}else{1.};let FA=ss(oq.depth-Pn.depth,-7.,-1.);let pA=mn(FA,ss(oq.depth-headDepth,3.,9.));
  EA.push(HamLegDraw{depth:oq.depth,overBody:FA,overHead:pA,isFront:WA.front,Sq,jq,YA,oq,XA:project(WA.foot)});
 }
 EA.sort_by(|a,b|a.depth.partial_cmp(&b.depth).unwrap_or(std::cmp::Ordering::Equal));
 let cheek=P.hamCheek;let IA=Cheek{x:EQ_CX+2.5*cheek,y:EQ_CY,z:EQ_CZ,r:[12.+3.4*cheek,10.+2.6*cheek,11.+2.*cheek]};
 let zA=makeBasis(sk.head,sv(t[0],skullR[0]*1.14),sv(t[1],skullR[1]*1.06),sv(t[2],skullR[2]*1.05));
 let nA=ss(headDepth-Pn.depth,-8.,0.);
 hamZ(o,&EA,fur,pink,|ld|if ld.overBody<1.{1.}else{0.});
 if nA<1.{hamRq(o,sk,skullR,&IA,&zA,fur,cream,1.);}
 o.setFill(fur);o.beginPath();rimPath(o,&Pn,28);o.fill();
 let creamN=v3(0.,-1.,lerp(0.35,0.1,L));capFill(o,&Pn,creamN,lerp(0.56,0.42,L),cream,24.);
 hamZ(o,&EA,fur,pink,|ld|if ld.overHead<1.{ld.overBody}else{0.});
 if nA>0.{hamRq(o,sk,skullR,&IA,&zA,fur,cream,nA);}
 for side in [1.,-1.]{
  let ep=if side>0.{&P.earL}else{&P.earR};let WA=earGeom(side,ep);let ca=WA.a.cos();let sa=WA.a.sin();let cb=WA.b.cos();let sb=WA.b.sin();
  let oq=|pA:f64,mq2:f64,qV:f64|{let uq=mq2*ca-qV*sa;let yV=mq2*sa+qV*ca;let j=pA*cb-uq*sb;let xA=pA*sb+uq*cb;v3(t[0].x*j+t[1].x*xA+t[2].x*yV,t[0].y*j+t[1].y*xA+t[2].y*yV,t[0].z*j+t[1].z*xA+t[2].z*yV)};
  let XA=makeBasis(sk.hp(WA.x,WA.y,WA.z),oq(WA.r,0.,0.),oq(0.,WA.r,0.),oq(0.,0.,WA.r));let en=if side>0.{&sk.earL}else{&sk.earR};let Sq=project(en.tip);
  let FA=ss(Sq.depth+WA.r-E.hq(Sq.x,Sq.y,(1<<7)|(1<<8)|(1<<6)),2.,7.)*ss(XA.depth-headDepth,-16.,-9.);
  if FA>0.{capFill(o,&XA,v3(side*0.6,0.05,1.),lerp(1.,0.72,FA),pink,16.);}
 }
 hamZ(o,&EA,fur,pink,|ld|ld.overHead.powf(4.));hamZ(o,&EA,fur,pink,|ld|ld.overHead);true
}
fn Vdraw(o:&mut DrawSink,dec:&Decal<'_>,r:&[[f64;2]],color:u32){
 let mut C=Vec::new();for w in r{let p=dec.sample(w[0],w[1]);if p.ok{C.push([p.u,p.v]);}}
 if C.len()<3{return;}o.setFill(color);o.beginPath();polyPath(o,&C);o.fill();
}
fn hamsterFace(E:&RigEngine,o:&mut DrawSink,P:&Pose)->bool{
 let sp=&E.spec;let alpha0=o.st.alpha;let Y=clamp(P.mouth.open,0.,1.15);let globe=alpha0;let dec=makeDecal(E,0.,-0.2,0.4);let q=ss(dec.sample(0.,0.).f,0.05,0.22);
 if q<=0.{return true;}o.st.alpha=globe*q;
 if Y>0.03{let r=lerp(2.,6.,mn(1.,Y).sqrt());let g=10.5*Y;let Cc=-3.2;let mut mo=Vec::new();
  for L in 0..24{let EA=(L as f64/24.)*TAU;let Z=EA.sin();mo.push([EA.cos()*r*(if Z>0.{1.}else{1.-0.12*Z*Z}),Cc+Z*(if Z>0.{1.6}else{g})]);}
  Vdraw(o,&dec,&mo,0xff000000|sp.colors.mouth);let w=3.4*mn(1.,Y*1.5);Vdraw(o,&dec,&[[-2.3,Cc+1.4],[2.3,Cc+1.4],[2.,Cc-w],[-2.,Cc-w]],0xffffffff);
 }
 let t=P.hamNose;let mut no=Vec::new();for i in 0..16{let Cc=(i as f64/16.)*TAU;let w=Cc.sin();no.push([Cc.cos()*(2.7+0.25*t)*(if w<0.{1.+0.45*w}else{1.}),0.7*t+w*(if w>0.{1.5}else{2.1})]);}
 Vdraw(o,&dec,&no,0xff000000|sp.colors.nose);o.st.alpha=alpha0;true
}
struct RabLegDraw{over:f64,top:f64,front:bool,XA:Proj,Sq:Proj,FA:Proj}
fn drawRabLeg(o:&mut DrawSink,ld:&RabLegDraw,fur:u32,qV:f64){
 if qV<=0.{return;}o.setFill(fur);o.beginPath();if ld.front{capsulePath(o,ld.XA,5.2*qV,ld.Sq,4.8*qV);}else{capsulePath(o,ld.XA,9.5*qV,ld.Sq,5.*qV);}o.fill();o.beginPath();capsulePath(o,ld.Sq,4.8*qV,ld.FA,5.*qV);o.fill();
}
struct FP{p:Proj,r:f64}
struct EarPaint{depth:f64,face:f64,F:Vec<FP>,Pt:Vec<(Proj,Proj)>}
fn rabbitPaint(E:&RigEngine,o:&mut DrawSink,P:&Pose)->bool{
 let sp=&E.spec;let sk=&E.sk;let fur=0xff000000|sp.colors.fur;let pink=0xff000000|sp.colors.pink;let light=0xff000000|sp.colors.light;
 let(Cx,Cy,Cz)=(sk.hx,sk.hy,sk.hz);let w=[sp.skull.x,sp.skull.y,sp.skull.z];let L=project(sk.head).depth;let Pup=sk.up;
 let EA=norm3(subv(sk.chest,sk.pelvis),v3(0.,1.,0.));let Zb=sk.back;let IA=crossv(Zb,EA);let zA=len3(subv(sk.chest,sk.pelvis))/2.;let rq=17.5;
 let nA=makeBasis(lerpv(sk.pelvis,sk.chest,0.55),sv(IA,rq),sv(Zb,rq),sv(EA,zA+rq));
 let vA=1.-ss(P.rabTip,0.75,1.15);let WA=vA*mx(ss(Pup,0.5,0.9),ss(dot(nA.q,v3(0.,-1.,0.35)),0.3,0.6));
 if WA>0.{capFill(o,&nA,v3(0.,-1.,0.35),lerp(1.,0.5,WA),light,24.);}
 let mut jq=Vec::new();
 for oq in [&sk.legFL,&sk.legFR,&sk.legBL,&sk.legBR]{
  let XA=project(if oq.front{lerpv(oq.hip,sk.chest,0.22)}else{oq.knee});let Sq=project(oq.paw);let FA=project(oq.foot);
  let pA=if oq.front{mx(ss(oq.paw.y-P.root.y,12.,24.),1.-ss(Pup,0.35,0.55))}else{1.};let mq=vA*pA*ss(FA.depth-nA.depth,-16.,-8.);
  jq.push(RabLegDraw{over:mq,top:mn(mq,ss(FA.depth-L,6.,12.)),front:oq.front,XA,Sq,FA});
 }
 for ld in &jq{drawRabLeg(o,ld,fur,ld.over);}
 let YA=ss(L-nA.depth,-8.,0.);
 if YA>0.{let hq=makeBasis(sk.head,sv(Cx,w[0]*1.08),sv(Cy,w[1]*1.06),sv(Cz,w[2]*1.05));o.save();o.beginPath();headLumpPath(o,sk,0.,0.,0.,w[0]*YA,w[1]*YA,w[2]*YA);let fq=[9.,8.5,9.5];let pts=rabbitCheekPoints(sk,12.,-8.,8.,fq,YA);polyPath(o,&pts);o.setFill(fur);o.fill();o.clip(false);profileFill(o,&hq,rabbitProfile(),light);o.restore();}
 let mut vq=Vec::new();
 for side in [1.,-1.]{
  let ep=if side>0.{&P.earL}else{&P.earR};let XA=rabbitEarChain(side as i32,ep,P.rabTip,12);
  let mut hq=EarPaint{depth:0.,face:0.,F:Vec::new(),Pt:Vec::new()};
  let yA=|Nq:f64,Zq:f64,Aq:f64|v3(Cx.x*Nq+Cy.x*Zq+Cz.x*Aq,Cx.y*Nq+Cy.y*Zq+Cz.y*Aq,Cx.z*Nq+Cy.z*Zq+Cz.z*Aq);
  for(qV,mq)in XA.iter().enumerate(){
   let uq=mq.a.cos();let yV=mq.a.sin();let j=mq.b.cos();let xA=mq.b.sin();let eA=sk.hp(mq.x,mq.y,mq.z);let tq=yA(j,xA,0.);let mA=yA(xA*yV,-j*yV,uq);let bA:f64=0.5*side;
   let Xq=nrm(addScaled(sv(mA,bA.cos()),tq,bA.sin()));let zq=Xq.y*SE+Xq.z*CE;
   hq.F.push(FP{p:project(eA),r:mq.hw*0.84});
   if qV>1&&qV<12{let Nq=(PI*cl((qV as f64-1.)/11.4)).sin().powf(0.7)*0.56*ss(zq,0.02,0.4);hq.face=mx(hq.face,Nq);let Zq=addScaled(addScaled(eA,mA,mq.th*bA.cos()),tq,mq.hw*bA.sin()*0.7);let Aq=sv(tq,bA.cos());let dq=sv(mA,-bA.sin());let Lq=addv(Aq,dq);hq.Pt.push((project(addScaled(Zq,Lq,mq.hw*Nq)),project(addScaled(Zq,Lq,-mq.hw*Nq))));}
  }
  hq.depth=hq.F[8].p.depth;vq.push(hq);
 }
 vq.sort_by(|a,b|a.depth.partial_cmp(&b.depth).unwrap_or(std::cmp::Ordering::Equal));
 for(oq,hq) in vq.iter().enumerate(){
  if oq!=0&&vq[0].face>=0.05{ o.setFill(fur);for pA in 3..12{let r1=hq.F[pA].r*ss(hq.F[pA].p.depth-L,-12.,-4.);let r2=hq.F[pA+1].r*ss(hq.F[pA+1].p.depth-L,-12.,-4.);if r1>0.&&r2>0.{o.beginPath();capsulePath(o,hq.F[pA].p,r1,hq.F[pA+1].p,r2);o.fill();}}}
  if hq.face<0.05||hq.Pt.is_empty(){continue;}
  let mut XA=Vec::new();for pr in &hq.Pt{XA.push(pr.0);}for pr in hq.Pt.iter().rev(){XA.push(pr.1);}let Sq=XA.len();o.setFill(pink);o.beginPath();o.moveTo((XA[Sq-1].x+XA[0].x)/2.,(XA[Sq-1].y+XA[0].y)/2.);
  for pA in 0..Sq{let FA=XA[pA];let mq=XA[(pA+1)%Sq];o.quadraticCurveTo(FA.x,FA.y,(FA.x+mq.x)/2.,(FA.y+mq.y)/2.);}o.closePath();o.fill();
 }
 for ld in &jq{drawRabLeg(o,ld,fur,ld.top);}
 let oq=project(sk.tail[12]);let XA=ss(oq.depth+11.-E.hq(oq.x,oq.y,1<<5),0.,5.)*ss(oq.depth-project(sk.pelvis).depth,-17.5,-14.);
 if XA>0.{o.setFill(light);o.beginPath();o.arc(oq.x,oq.y,5.*XA,0.,TAU,false);o.fill();}
 true
}
fn rabbitFace(E:&RigEngine,o:&mut DrawSink,P:&Pose)->bool{
 let sp=&E.spec;let alpha0=o.st.alpha;let q=P.rabNose;let dec=makeDecal(E,0.,-0.17,0.4);let r=ss(dec.sample(0.,0.).f,0.05,0.22);
 if r<=0.{return true;}o.st.alpha=alpha0*r;let mut g=Vec::new();
 for w in 0..16{let L=(w as f64/16.)*TAU;let Pp=L.sin();let d=dec.sample(L.cos()*(2.8+0.3*q)*(if Pp<0.{1.+0.6*Pp}else{1.}),0.6*q+Pp*(if Pp>0.{1.4}else{2.3}));if d.ok{g.push([d.u,d.v]);}}
 if g.len()>2{o.setFill(0xff000000|sp.colors.nose);o.beginPath();polyPath(o,&g);o.fill();}o.st.alpha=alpha0;true
}
