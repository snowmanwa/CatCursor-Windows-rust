//! Faithful golden retriever hook port from MIT upstream rig/retriever_exact.h.
//! Copyright (c) 2026 CatCursor contributors. See project LICENSE.
#![allow(non_snake_case,dead_code)]
use crate::{rig_engine::*,draw_sink::DrawSink};
use std::sync::OnceLock;
const SK:[f64;3]=[26.4,21.6,21.2];
const BODY_M:[[f64;2];4]=[[15.,19.2],[14.8,19.2],[16.8,18.6],[14.,15.6]];
const BODY_FRONT:[f64;2]=[7.4,6.4];const BODY_BACK:[[f64;2];2]=[[8.6,12.],[7.2,9.5]];
const PAW_R:f64=6.;const BODY_FOOT:f64=5.;
#[derive(Clone,Copy,Debug)]struct UEll{x:f64,y:f64,z:f64,r:[f64;3]}
const fn ev(x:f64,y:f64,z:f64,rx:f64,ry:f64,rz:f64)->UEll{UEll{x,y,z,r:[rx,ry,rz]}}
const UPPER:[UEll;3]=[ev(0.,-6.4,11.,15.,9.6,9.),ev(0.,-7.2,21.,13.,9.4,8.6),ev(0.,-7.6,30.,11.2,8.2,7.)];
const NOSE_E:UEll=ev(0.,-2.8,35.6,5.4,4.,3.1);const CORNER_E:UEll=ev(0.,-9.6,18.,7.4,1.6,2.6);const LIP_E:UEll=ev(0.,-10.4,29.,9.2,2.8,5.);
const JAW_HY:f64=-9.;const JAW_HZ:f64=10.;const JAW_Y:f64=-2.;const JAW_Z:f64=17.;const JAW_R:f64=9.2;const JAW_LIP:f64=7.2;
const EAR_X:f64=21.4;const EAR_Y:f64=10.4;const EAR_Z:f64=-3.4;const EAR_LEN:f64=25.;const EAR_FLARE:f64=0.1;
const EAR_THICK:[f64;5]=[2.6,3.4,3.8,3.6,3.];const EAR_WIDE:[f64;5]=[6.4,9.6,10.4,8.8,5.2];
const PLUME_LEN:f64=22.;const PLUME_POW:f64=3.4;const FRINGE_FROM:usize=2;const FRINGE_HANG:f64=14.;const FRINGE_R:f64=8.;
const MANE_OUT:f64=13.;const TAIL_R0:f64=6.;const TAIL_R1:f64=7.6;const TAIL_N:f64=12.;
static COS_TABLE:OnceLock<[f64;24]>=OnceLock::new();static SIN_TABLE:OnceLock<[f64;24]>=OnceLock::new();
fn ctab()->&'static [f64;24]{COS_TABLE.get_or_init(||std::array::from_fn(|i|(i as f64/24.*TAU).cos()))}
fn stab()->&'static [f64;24]{SIN_TABLE.get_or_init(||std::array::from_fn(|i|(i as f64/24.*TAU).sin()))}
fn addS(a:Vec3,b:Vec3,s:f64)->Vec3{v3(a.x+b.x*s,a.y+b.y*s,a.z+b.z*s)}
fn mulS(a:Vec3,s:f64)->Vec3{v3(a.x*s,a.y*s,a.z*s)}
fn lerp3(a:Vec3,b:Vec3,t:f64)->Vec3{v3(a.x+(b.x-a.x)*t,a.y+(b.y-a.y)*t,a.z+(b.z-a.z)*t)}
fn bez3(a:Vec3,b:Vec3,c:Vec3,t:f64)->Vec3{let e=1.-t;v3(a.x*e*e+b.x*2.*e*t+c.x*t*t,a.y*e*e+b.y*2.*e*t+c.y*t*t,a.z*e*e+b.z*2.*e*t+c.z*t*t)}
// libstdc++ 3-argument hypot scales by the largest magnitude before the sum.
fn hyp3(x:f64,y:f64,z:f64)->f64{let x=x.abs();let y=y.abs();let z=z.abs();let m=x.max(y).max(z);if m==0.{0.}else{let x=x/m;let y=y/m;let z=z/m;m*(x*x+y*y+z*z).sqrt()}}
#[derive(Clone,Copy,Debug)]struct UPoint{p:Vec3,r:f64}
fn jawMove(K:f64)->UEll{let t=0.95*K;let c=t.cos();let s=t.sin();let y=JAW_HY+JAW_Y*c-JAW_Z*s;let z=JAW_HZ+JAW_Y*s+JAW_Z*c;ev(0.,y,z,JAW_R,3.5,5.)}
fn yq(K:f64)->[UEll;2]{[UPPER[1],jawMove(K)]}
fn dq(K:f64)->[UEll;4]{let j=jawMove(K);[CORNER_E,LIP_E,ev(0.,j.y+2.7,j.z+0.2,JAW_LIP,1.8,3.8),CORNER_E]}
fn tongueP(K:f64,tA:f64)->[UEll;3]{let j=jawMove(K);[ev(0.,j.y+2.2,j.z-3.,4.4,2.,4.),ev(0.,j.y+1.4-0.6*tA,j.z+3.4,4.5,1.9,2.6),ev(0.,j.y-1.-5.6*tA,j.z+3.6+1.5*tA,4.1,2.6,1.7)]}
#[derive(Clone,Debug,Default)]struct UShape{PX:[f64;24],PY:[f64;24],H:[f64;24]}
fn xq(p:Vec3,r:f64)->UShape{let g=project(p);let mut s=UShape::default();let (va,pq)=(ctab(),stab());for i in 0..24{s.PX[i]=g.x+r*va[i];s.PY[i]=g.y+r*pq[i];s.H[i]=s.PX[i]*va[i]+s.PY[i]*pq[i];}s}
fn shapeOval(sk:&Skeleton,cx:f64,cy:f64,cz:f64,hw:f64,hh:f64,th:f64,a:f64,b:f64,off:f64,M:f64)->UShape{
 let(k,F,L)=(sk.hx,sk.hy,sk.hz);let gA=project(sk.hp(cx,cy,cz));let(mA,AA,Iq,Jq)=(a.cos(),a.sin(),b.cos(),b.sin());
 let rows=[[Iq,Jq,0.,hw],[-mA*Jq,mA*Iq,AA,hh],[AA*Jq,-AA*Iq,mA,th]];
 let(mut tV,mut q,mut Hq)=(0.,0.,0.);
 for r in rows{let(pA,lV,jq,gq)=(r[0],r[1],r[2],r[3]);let aq=k.x*pA+F.x*lV+L.x*jq;let yy=k.y*pA+F.y*lV+L.y*jq;let zz=k.z*pA+F.z*lV+L.z*jq;let xA=aq*gq*M;let vq=(zz*SE-yy*CE)*gq*M;tV+=xA*xA;q+=xA*vq;Hq+=vq*vq;}
 let mut s=UShape::default();let(va,pq)=(ctab(),stab());for i in 0..24{let(lV,jq)=(va[i],pq[i]);let gq=tV*lV+q*jq;let aq=q*lV+Hq*jq;let mut d=(gq*lV+aq*jq).max(0.).sqrt();if d==0.{d=1e-6}s.PX[i]=gA.x+gq/d+off*lV;s.PY[i]=gA.y+aq/d+off*jq;s.H[i]=s.PX[i]*lV+s.PY[i]*jq;}s
}
fn kqShape(o:Vec3,i:Vec3,r:f64)->UShape{let M=project(o);let k=i.x;let F=i.z*SE-i.y*CE;let L=1.-k*k;let gA=-k*F;let P=1.-F*F;let mut s=UShape::default();let(va,pq)=(ctab(),stab());for j in 0..24{let(tv,qv)=(va[j],pq[j]);let Hq=L*tv+gA*qv;let Pq=gA*tv+P*qv;let Sq=(Hq*tv+Pq*qv).max(1e-4).sqrt();s.PX[j]=M.x+(r*Hq)/Sq;s.PY[j]=M.y+(r*Pq)/Sq;s.H[j]=s.PX[j]*tv+s.PY[j]*pq[j]}s}
fn blobPath(o:&mut DrawSink,a:&[UShape],off:f64){if a.is_empty(){return}let(va,pq)=(ctab(),stab());let n=a.len();for g in 0..(n-1).max(1){let M=&a[g];let k=&a[(g+1).min(n-1)];let F=if M.H[23]>=k.H[23]{M}else{k};let mut L=F.PX[23]+off*va[23];let mut gA=F.PY[23]+off*pq[23];for P in 0..=24{let mA=P%24;let AA=if M.H[mA]>=k.H[mA]{M}else{k};let Iq=AA.PX[mA]+off*va[mA];let Jq=AA.PY[mA]+off*pq[mA];if P!=0{o.quadraticCurveTo(L,gA,(L+Iq)*0.5,(gA+Jq)*0.5)}else{o.moveTo((L+Iq)*0.5,(gA+Jq)*0.5)}L=Iq;gA=Jq;}o.closePath()}}
fn zA(o:&mut DrawSink,color:u32,groups:&[Vec<UShape>]){if !groups.iter().any(|g|!g.is_empty()){return}o.setFill(0xff000000|color);o.beginPath();for g in groups{blobPath(o,g,0.)}o.fill()}
fn ellsToShapes(sk:&Skeleton,e:&[UEll],off:f64)->Vec<UShape>{e.iter().map(|e|shapeOval(sk,e.x,e.y,e.z,e.r[0],e.r[1],e.r[2],0.,0.,off,1.)).collect()}
fn headEllShape(sk:&Skeleton,off:f64,M:f64)->UShape{shapeOval(sk,0.,0.,0.,SK[0],SK[1],SK[2],0.,0.,off,M)}
fn bqOpen(P:&Pose)->f64{P.mouth.open.clamp(0.,1.1)}
fn BqFactor(P:&Pose,t:f64)->f64{let n=((t-0.12)/0.3).clamp(0.,1.);let g=1.-(P.fx.meow*10.).clamp(0.,1.);n*n*(3.-2.*n)*g}
fn plumeLumps(sk:&Skeleton,P:&Pose)->Vec<UPoint>{
 let l=12;let(Lq,rq,fA)=(sk.tail[l-1],sk.tail[l],sk.tail[l-2]);let yA=P.root.y;
 let(mut Yq,mut Rq,mut Vq)=(rq.x-Lq.x,rq.y-Lq.y,rq.z-Lq.z);let mut jA=rq;let(OA,q,B)=(Yq-(Lq.x-fA.x),Rq-(Lq.y-fA.y),Vq-(Lq.z-fA.z));let Z=TAIL_R1;let aA=PLUME_LEN/4.;let mut mq=Vec::new();
 for RA in 0..=4{let FA=RA as f64/4.;let oq=(Z*(1.-FA.powf(PLUME_POW))).max(0.9);if RA!=0{let mut cq=hyp3(Yq,Rq,Vq);if cq==0.{cq=1.}jA=v3(jA.x+(Yq/cq)*aA,(yA+oq).max(jA.y+(Rq/cq)*aA),jA.z+(Vq/cq)*aA);Yq+=OA*1.2;Rq+=q*1.2;Vq+=B*1.2;}mq.push(UPoint{p:jA,r:oq})}mq
}
fn fringeLumps(sk:&Skeleton,P:&Pose,plume:&[UPoint])->Vec<UPoint>{let mut Lq=sk.tail[FRINGE_FROM..=12].to_vec();Lq.extend(plume.iter().skip(1).map(|v|v.p));let rq=Lq.len()-1;let fA=P.root.y;let mut yA=Vec::new();for mq in 0..=rq{let Yq=Lq[mq.saturating_sub(1)];let Rq=Lq[(mq+1).min(rq)];let(Vq,jA,OA)=(Rq.x-Yq.x,Rq.y-Yq.y,Rq.z-Yq.z);let mut q=hyp3(Vq,jA,OA);if q==0.{q=1.}let B=mq as f64/rq as f64;let z=-jA/q;let Z=FRINGE_R*(PI*(0.02+0.9*B).min(1.)).sin().powf(0.8);let b=FRINGE_HANG*(PI*B.powf(0.8)).sin().powf(0.9);let px=Lq[mq].x-((z*-Vq)/q)*b;let py=(fA+Z).max(Lq[mq].y-(1.-(jA*jA)/q/q)*b);let pz=Lq[mq].z-((z*-OA)/q)*b;yA.push(UPoint{p:v3(px,py,pz),r:Z})}yA}
fn maneLumps(sk:&Skeleton,P:&Pose)->Vec<Vec<UPoint>>{let l=sk.up;let Lq=nrm(sk.dir(v3(0.,0.,1.)));let rq=nrm(sk.dir(v3(1.,0.,0.)));let fA=lerp3(sk.chest,sk.head,0.34);let yA=P.root.y;let mq=1.;let Yq=|jA:Vec3,OA:f64,q:f64,B:f64|{let z=addS(addS(jA,Lq,OA),rq,q);v3(z.x,z.y+B,z.z)};let Rq=MANE_OUT;let Vq=|j:Vec3,OA:f64|UPoint{p:v3(j.x,(yA+OA).max(j.y),j.z),r:OA};vec![vec![Vq(Yq(fA,Rq*0.35,-9.5,-1.),9.5),Vq(Yq(fA,Rq*0.8,0.,-4.),11.),Vq(Yq(fA,Rq*0.35,9.5,-1.),9.5)],vec![Vq(Yq(fA,Rq*0.8,0.,-4.),11.),Vq(Yq(sk.chest,Rq+1.,0.,-3.+3.*l),9.),Vq(Yq(sk.chest,Rq+1.-2.*l,0.,-13.),3.6*mq+0.4)]]}
fn legTufts(sk:&Skeleton,P:&Pose)->Vec<Vec<UPoint>>{let l=1.-ss(sk.up,0.05,0.4);let Lq=sk.dir(v3(0.,0.,1.));let rq=P.root.y;if l<0.05{return Vec::new()}let yv=[0.15,0.5,0.8];let mqv=[5.,8.,8.4];let Yq=[7.4,5.4,2.6];let mut out=Vec::new();for fA in [&sk.legBL,&sk.legBR]{let mut g=Vec::new();for i in 0..3{let Rq=addS(lerp3(fA.hip,fA.paw,yv[i]),Lq,-mqv[i]*l);g.push(UPoint{p:v3(Rq.x,(rq+Yq[i]).max(Rq.y),Rq.z),r:Yq[i]*l})}out.push(g)}out}
pub fn retrieverEars(side:i32,e:&Ear,hi:bool)->Vec<HookEar>{let side=side as f64;let Lq=if hi{17}else{8};let rq=20usize;let g=e.g;let yA=e.floor-2.6;let mq=1.5*e.splay;let Yq=1.1*e.pitch;let(mut Rq,mut Vq,mut jA)=(g[0]+side*(mq+EAR_FLARE),g[1]-0.25,clamp(g[2],-0.8,0.4)-Yq);
 {let mut b=hyp3(Rq,Vq,jA);if b==0.{b=1.}Rq/=b;Vq/=b;jA/=b;}
 let mut OA=vec![v3(side*EAR_X,EAR_Y,EAR_Z)];let(mut q,mut B,mut z)=(OA[0].x,OA[0].y,OA[0].z);
 for b in 1..=rq{let aA=ss(b as f64/rq as f64,0.,0.45);let mut RA=side*0.5*(1.-aA)+Rq*aA;let mut FA=-0.8*(1.-aA)+Vq*aA;let mut oq=jA*aA;let mut cq=q*g[0]+B*g[1]+z*g[2]-yA;if cq> -3.{let ee=ss(cq,-3.,0.);let r=(RA*g[0]+FA*g[1]+oq*g[2]).max(0.)*ee;RA+=side*0.35*ee-r*g[0];FA-=r*g[1];oq-=r*g[2];}let norm=hyp3(RA,FA,oq);let oV=EAR_LEN/rq as f64/if norm>0.{norm}else{1.};q+=RA*oV;B+=FA*oV;z+=oq*oV;cq=q*g[0]+B*g[1]+z*g[2]-yA;if cq>0.{q-=cq*g[0];B-=cq*g[1];z-=cq*g[2];}let Xq=hyp3(q/(SK[0]+1.6),B/(SK[1]+1.6),z/(SK[2]+1.6));if Xq<1.{q/=Xq;B/=Xq;z/=Xq;}OA.push(v3(q,B,z));}
 for _ in 0..14{let mut RA=OA[0];for aA in 1..rq{let(FA,oq)=(OA[aA],OA[aA+1]);OA[aA]=v3((RA.x+2.*FA.x+oq.x)/4.,(RA.y+2.*FA.y+oq.y)/4.,(RA.z+2.*FA.z+oq.z)/4.);RA=FA}}
 let mut Z=Vec::new();for b in 0..Lq{let aA=1.-b as f64/(Lq-1)as f64;let RA=(aA*rq as f64).floor()as usize;let RA=RA.min(rq-1);let FA=aA*rq as f64-RA as f64;let(oq,cq,oV,Xq)=(OA[RA],OA[RA+1],OA[RA.saturating_sub(1)],OA[(RA+2).min(rq)]);let(mut e,mut r,mut V)=(Xq.x-oV.x,Xq.y-oV.y,Xq.z-oV.z);let mut a=hyp3(e,r,V);if a==0.{a=1.}e/=a;r/=a;V/=a;let E=aA*4.;let I=(E.floor()as usize).min(3);let mixT=ss(E-I as f64,0.,1.);let R=|T:&[f64;5]|T[I]+(T[I+1]-T[I])*mixT;Z.push(HookEar{x:oq.x+(cq.x-oq.x)*FA,y:oq.y+(cq.y-oq.y)*FA,z:oq.z+(cq.z-oq.z)*FA,hw:R(&EAR_THICK),hh:3.6,th:R(&EAR_WIDE),a:clamp(-V,-0.96,0.96).asin(),b:e.atan2(-r)});}Z
}
pub fn headForward(K:&Pose)->Vec3{let(mut i,mut n,mut g)=(0.,-1.,0.);let mut k=|yaw:f64,pitch:f64,roll:f64|{let(mut L,mut gA)=(yaw.cos(),yaw.sin());let mut M=i*L-g*gA;g=i*gA+g*L;i=M;L=pitch.cos();gA=pitch.sin();M=n*L+g*gA;g=-n*gA+g*L;n=M;L=roll.cos();gA=roll.sin();M=i*L+n*gA;n=-i*gA+n*L;i=M;};k(K.root.yaw,K.root.pitch,K.root.roll);k(K.head.yaw,K.head.pitch,K.head.roll);v3(i,n,g)}
pub struct RetrieverExactHooks;pub static RETRIEVER:RetrieverExactHooks=RetrieverExactHooks;
impl AnimalHooks for RetrieverExactHooks{
 fn family(&self)->&'static str{"canine_upstream"}fn supports(&self)->u32{HK_EARS|HK_SKULL|HK_PAINT|HK_POSE|HK_LUMPS}
 fn pose(&self,K:&mut Pose,sp:&AnimalSpec){let l=headForward(K);let fA=&K.root;let yA=if fA.squash==0.{1.}else{fA.squash};let mq=fA.pivotY;let Yq=1./yA.sqrt();let Rq=|Z:f64,b:f64,aA:f64|(Z*Yq*fA.roll.sin()+(b*yA-mq)*fA.roll.cos())*fA.pitch.cos()-aA*Yq*fA.pitch.sin()+mq;let q=sp.headPull;let B=(8.-Rq(K.pelvis.x,K.pelvis.y,K.pelvis.z).min(Rq(K.chest.x,K.chest.y,K.chest.z))).max(0.);let z=(Rq(K.chest.x+(K.head.x-K.chest.x)*q,K.chest.y+(K.head.y-K.chest.y)*q,K.chest.z+(K.head.z-K.chest.z)*q)+B).max(hyp3(l.x*SK[0],l.y*SK[1],l.z*SK[2])*sp.headScale)/sp.headScale;for e in [&mut K.earL,&mut K.earR]{e.g=[l.x,l.y,l.z];e.floor=z;}}
 fn ears(&self,side:i32,e:&Ear,hi:bool,_:&AnimalSpec)->Option<Vec<HookEar>>{Some(retrieverEars(side,e,hi))}
 fn skull(&self,P:&Pose,_:&AnimalSpec)->Option<Vec<Vec<HookSkullLump>>>{let toL=|e:UEll|HookSkullLump{x:e.x,y:e.y,z:e.z,rx:e.r[0],ry:e.r[1],rz:e.r[2]};let mut out=vec![UPPER.into_iter().map(toL).collect(),vec![toL(UPPER[2]),toL(NOSE_E)]];let tA=bqOpen(P);if tA>0.02{let y=yq(tA);out.push(vec![toL(y[0]),toL(y[1])]);out.push(dq(tA).into_iter().map(toL).collect());let Lq=BqFactor(P,tA);if Lq>0.02{let t=tongueP(tA,Lq);out.push(vec![toL(t[1]),toL(t[2])]);}}Some(out)}
 fn lumps(&self,sk:&Skeleton,P:&Pose,_:&AnimalSpec)->Option<Vec<Vec<HookLump>>>{let toH=|g:&[UPoint]|g.iter().map(|p|HookLump{px:p.p.x,py:p.p.y,pz:p.p.z,r:p.r,free:true}).collect::<Vec<_>>();let plume=plumeLumps(sk,P);let fringe=fringeLumps(sk,P,&plume);let mut out=vec![toH(&plume),toH(&fringe)];for g in maneLumps(sk,P){out.push(toH(&g))}for g in legTufts(sk,P){out.push(toH(&g))}Some(out)}
 fn paint(&self,E:&mut RigEngine,o:&mut DrawSink,P:&Pose,hi:bool)->bool{paint(E,o,P,hi)}
}
#[derive(Clone,Copy)]struct PtD{x:f64,y:f64,depth:f64}
#[derive(Clone,Copy)]struct BC{x:f64,y:f64,depth:f64,r:f64}
fn probe(cs:&[BC],x:f64,y:f64)->f64{let mut best=-1e9f64;for c in cs{let Y=c.r*c.r-(x-c.x)*(x-c.x)-(y-c.y)*(y-c.y);if Y>0.{best=best.max(c.depth+Y.sqrt())}}best}
fn maskFor(parts:&[usize])->u32{let mut m=511;for &p in parts{m&=!(1<<p)}m}
const ALL_PARTS:[usize;6]=[0,1,2,3,4,5];
struct EarItem{L:Vec<HookEar>,f:f64}
struct ColorGroup{color:u32,shapes:Vec<UShape>}
struct PaintCtx<'a>{E:&'a RigEngine,sk:&'a Skeleton,P:&'a Pose,sp:&'a AnimalSpec,fur:u32,rim:u32,earC:u32,tan:u32,mouthC:u32,noseC:u32,tongueC:u32,mq:f64,Yq:Vec3,plume:Vec<UPoint>,fringe:Vec<UPoint>,bodyProbe:Vec<BC>,tailProbe:Vec<BC>,Xq:bool,a:f64}
impl<'a> PaintCtx<'a>{
 fn new(E:&'a RigEngine,P:&'a Pose)->Self{
  let sk=&E.sk;let sp=&E.spec;let fur=sp.colors.fur;let rim=sp.colors.rim;let earC=sp.colors.ear;let tan=sp.colors.tan;let mouthC=sp.colors.mouth;let noseC=sp.colors.nose;let tongueC=sp.colors.tongue;let mq=bqOpen(P);let Yq=v3(0.,SE,CE);let plume=plumeLumps(sk,P);let fringe=fringeLumps(sk,P,&plume);let oV=if plume.is_empty(){sk.tail[12]}else{plume[2].p};let Xq=oV.z*CE+oV.y*SE>sk.head.z*CE+sk.head.y*SE;
  let mut bodyProbe=Vec::new();let mut tailProbe=Vec::new();for i in 0..5{let f=i as f64*0.25;let e=1.-f;let rr=|c:usize|BODY_M[c][0]+(BODY_M[c][1]-BODY_M[c][0])*sk.up;let r=(e*e*rr(0)+2.*f*e*rr(1)+f*f*rr(2))*1.04;let pr=project(bez3(sk.pelvis,sk.mid,sk.chest,f));bodyProbe.push(BC{x:pr.x,y:pr.y,depth:pr.depth,r})}
  for l in plume.iter().chain(fringe.iter()){let pr=project(l.p);tailProbe.push(BC{x:pr.x,y:pr.y,depth:pr.depth,r:l.r})}
  let a=dot(sk.hz,Yq)/sp.headScale;Self{E,sk,P,sp,fur,rim,earC,tan,mouthC,noseC,tongueC,mq,Yq,plume,fringe,bodyProbe,tailProbe,Xq,a}
 }
 fn qPart(&self,part:usize,y:f64)->Vec<UShape>{
  let sk=self.sk;let mut out=Vec::new();
  if part==5{for v in 0..=12{let r=TAIL_R0+(TAIL_R1-TAIL_R0)*(v as f64/TAIL_N).powf(0.9)+y;out.push(xq(sk.tail[v],r))}for l in self.plume.iter().skip(1){out.push(xq(l.p,l.r+y))}for l in self.fringe.iter().rev(){out.push(xq(l.p,l.r+y))}return out}
  if part==0{for i in 0..5{let f=i as f64*0.25;let e=1.-f;let v=e*e;let S=2.*f*e;let d=f*f;let rr=|c:usize|BODY_M[c][0]+(BODY_M[c][1]-BODY_M[c][0])*sk.up;let r=(v*rr(0)+S*rr(1)+d*rr(2))*1.04+y;out.push(xq(bez3(sk.pelvis,sk.mid,sk.chest,f),r))}return out}
  let p=match part{1=>&sk.legFL,2=>&sk.legFR,3=>&sk.legBL,4=>&sk.legBR,_=>return out};let D=lerp3(p.hip,if p.front{sk.chest}else{sk.pelvis},0.22);let Jx=p.knee.x*1.7-(p.hip.x+p.paw.x)*0.35;let Jy=p.knee.y*1.7-(p.hip.y+p.paw.y)*0.35;let Jz=p.knee.z*1.7-(p.hip.z+p.paw.z)*0.35;let j=v3(Jx,Jy,Jz);
  let Y=if p.front{BODY_FRONT[0]}else{BODY_BACK[0][0]+(BODY_BACK[0][1]-BODY_BACK[0][0])*sk.up};let N=if p.front{BODY_FRONT[1]}else{BODY_BACK[1][0]+(BODY_BACK[1][1]-BODY_BACK[1][0])*sk.up};
  for i in 0..5{let f=i as f64*0.25;let e=1.-f;let r=e*e*Y+2.*f*e*N+f*f*PAW_R+y;out.push(xq(bez3(D,j,p.paw,f),r))}out.push(xq(p.foot,BODY_FOOT+y));out
 }
 fn depthB(&self,pt:PtD,y:&[usize])->f64{let mut p=-1e9f64;let D=y.iter().copied().filter(|&v|v!=0).collect::<Vec<_>>();if D.len()<y.len(){p=probe(&self.bodyProbe,pt.x,pt.y)}if y.contains(&5){p=p.max(probe(&self.tailProbe,pt.x,pt.y))}if !D.is_empty(){p=p.max(self.E.hq(pt.x,pt.y,maskFor(&D)))}p}
 fn aA(&self,o:&mut DrawSink,C:&[PtD],y:&[usize],pp:f64){let mut D=y.to_vec();let mut J=Vec::new();for &j in C{if D.is_empty(){continue}if self.depthB(j,y)>j.depth+1.{for W in D.clone(){if self.depthB(j,&[W])>j.depth+1.{J.push(W);D.retain(|&v|v!=W)}}}}if !J.is_empty(){let groups=J.into_iter().map(|part|self.qPart(part,pp)).collect::<Vec<_>>();zA(o,self.fur,&groups)}}
 fn FA(&self,o:&mut DrawSink,C:f64){let y=0.74+(1.-0.74)*ss(-C,-0.12,0.26);if C<0.12{zA(o,self.fur,&[vec![headEllShape(self.sk,0.,y)]])}}
 fn cq(&self,o:&mut DrawSink){if self.fringe.is_empty(){return}let Jsh=self.fringe.iter().map(|Y|xq(Y.p,Y.r-0.4)).collect::<Vec<_>>();let allTail=self.qPart(5,0.);let jsh=allTail[..allTail.len()-self.fringe.len()].to_vec();if self.Xq{let outer=self.fringe.iter().map(|Y|xq(Y.p,Y.r+2.)).collect();zA(o,self.fur,&[jsh.clone(),outer]);}zA(o,self.tan,&[Jsh]);zA(o,self.fur,&[jsh]);let mut W=Vec::new();for (i,l) in self.fringe.iter().enumerate(){if i%3==1{let mut pr=project(l.p);pr.depth+=l.r*0.5;W.push(PtD{x:pr.x,y:pr.y,depth:pr.depth})}}self.aA(o,&W,&[0,1,2,3,4],0.);if !self.Xq&&W.iter().any(|w|self.E.hq(w.x,w.y,maskFor(&[6]))>w.depth){zA(o,self.fur,&[vec![headEllShape(self.sk,1.2,1.)]])}}
 fn oqRim(&self,o:&mut DrawSink){
  #[derive(Clone,Copy)]struct PE{q:Proj,r:f64}
  #[derive(Clone,Copy)]struct RimP{x:f64,y:f64,on:f64}
  let sk=self.sk;let mut p=Vec::new();let Y=12;for idx in [8,10]{let q=project(sk.tail[idx]);p.push(PE{q,r:TAIL_R1*0.9+0.3})}for l in &self.plume{p.push(PE{q:project(l.p),r:l.r+0.3})}
  let nv=nrm(v3(self.plume[2].p.x-sk.tail[Y-3].x,self.plume[2].p.y-sk.tail[Y-3].y,self.plume[2].p.z-sk.tail[Y-3].z));let D=1.3*ss(dot(nv,self.Yq),0.3,0.6);if D<0.1{return}const Jn:usize=40;let mut j=Vec::new();
  for Y2 in 0..Jn{let N=(Y2 as f64/Jn as f64*TAU).cos();let f=(Y2 as f64/Jn as f64*TAU).sin();let mut S=-1e9;let mut v=0;for (H,d) in p.iter().enumerate(){let BA=d.q.x*N+d.q.y*f+d.r;if BA>S{S=BA;v=H}}let d=p[v];let x=d.q.x+d.r*N;let c=d.q.y+d.r*f;let qx=x+3.4*N;let qy=c+3.4*f;let GG=self.depthB(PtD{x:qx,y:qy,depth:0.},&[0,1,2,3,4]);j.push(RimP{x,y:c,on:if v>1&&GG> -1e8&&GG<d.q.depth+2.{1.}else{0.}})}
  let mut W=[0.;Jn];for Y2 in 0..Jn{let mut sum=0.;for v in -2..=2{sum+=j[((Y2 as isize+v+Jn as isize)%Jn as isize)as usize].on;}W[Y2]=j[Y2].on*D*sum/5.}
  o.st.stroke=0xff000000|self.rim;o.st.cap=1;for Y2 in 0..Jn{let f=(Y2+1)%Jn;let S=(W[Y2]+W[f])/2.;if j[Y2].on==0.||j[f].on==0.||S<0.1{continue}o.st.lw=S;o.beginPath();o.moveTo(j[Y2].x,j[Y2].y);o.lineTo(j[f].x,j[f].y);o.stroke()}
 }
 fn drawR(&self,o:&mut DrawSink){let mut C=Vec::<ColorGroup>::new();let shapesOf=|e:&[UEll],off|ellsToShapes(self.sk,e,off);let open=self.mq>0.02;if open{let E=yq(self.mq);C.push(ColorGroup{color:self.tan,shapes:shapesOf(&E,0.7)});let dd=dq(self.mq);C.push(ColorGroup{color:self.mouthC,shapes:shapesOf(&dd,0.2)});let I=BqFactor(self.P,self.mq);if I>0.02{let tt=tongueP(self.mq,I);C.push(ColorGroup{color:self.tongueC,shapes:shapesOf(&tt,0.2)})}}
  C.push(ColorGroup{color:self.tan,shapes:shapesOf(&UPPER[1..],0.7)});C.push(ColorGroup{color:self.noseC,shapes:shapesOf(&[NOSE_E],0.2)});if self.a< -0.1{let ng=C.pop().unwrap();let mut p=Vec::new();if C.len()>2&&C[2].color==self.tongueC{p.push(C.remove(2))}C.insert(0,ng);for(i,g)in p.into_iter().enumerate(){C.insert(i+1,g)}}let u=shapesOf(&UPPER[1..],2.2);zA(o,self.fur,&[u]);for g in C{zA(o,g.color,&[g.shapes])}
 }
 fn T(&self,o:&mut DrawSink){let mut y=Vec::new();for C in [UPPER[1],UPPER[2],NOSE_E]{let mut pr=project(self.sk.hp(C.x,C.y,C.z));pr.depth+=C.r[2]*0.6;y.push(PtD{x:pr.x,y:pr.y,depth:pr.depth})}self.aA(o,&y,&ALL_PARTS,0.)}
 fn ears(&self,hi:bool)->Vec<EarItem>{let mut ears=Vec::new();for side in [1,-1]{let y=retrieverEars(side,if side>0{&self.P.earL}else{&self.P.earR},hi);let(mut J,mut j,mut W)=(0.,0.,0.);let D=(y.len()>>1)+1;for N in 0..D{J+=y[N].x/SK[0];j+=y[N].y/SK[1];W+=y[N].z/SK[2];}let dirv=addS(addS(mulS(self.sk.hx,J),self.sk.hy,j),self.sk.hz,W);let norm=hyp3(J,j,W);let Y=dot(dirv,self.Yq)/self.sp.headScale/if norm>0.{norm}else{1.};ears.push(EarItem{L:y,f:Y})}ears.sort_by(|a,b|a.f.partial_cmp(&b.f).unwrap_or(std::cmp::Ordering::Equal));ears}
 fn earShapes(&self,C:&EarItem,off:f64)->Vec<UShape>{C.L.iter().map(|y|shapeOval(self.sk,y.x,y.y,y.z,y.hw,y.hh,y.th,y.a,y.b,off,1.)).collect()}
 fn rEar(&self,o:&mut DrawSink,C:&EarItem){zA(o,self.earC,&[self.earShapes(C,0.6)])}
 fn vEar(&self,o:&mut DrawSink,C:&EarItem){let mut y=Vec::new();for (J,D) in C.L.iter().enumerate(){if J%2!=0{continue}for jj in [-0.75,0.,0.75]{let wpt=addS(self.sk.hp(D.x,D.y,D.z),self.sk.hz,D.th*jj);let pr=project(wpt);y.push(PtD{x:pr.x,y:pr.y,depth:pr.depth+2.})}}self.aA(o,&y,&ALL_PARTS,0.)}
 fn paint(&self,o:&mut DrawSink,hi:bool){let ears=self.ears(hi);if !self.Xq{self.cq(o)}
  if dot(self.sk.dir(v3(0.,0.,1.)),self.Yq)> -0.3{let mg=maneLumps(self.sk,self.P);let mg=&mg[1];let mut y=Vec::new();let mut shapes=Vec::new();for g in mg{let mut pr=project(g.p);pr.depth+=g.r*0.6;y.push(PtD{x:pr.x,y:pr.y,depth:pr.depth});shapes.push(xq(g.p,g.r*0.86))}zA(o,self.tan,&[shapes]);self.aA(o,&y,&[3,4,5],0.);if y.iter().any(|pt|self.E.hq(pt.x,pt.y,maskFor(&[6]))>pt.depth){zA(o,self.fur,&[vec![headEllShape(self.sk,1.2,1.)]])}}
  if self.a<0.{self.drawR(o);self.FA(o,self.a)}for C in &ears{if C.f<0.12{self.rEar(o,C);self.vEar(o,C);self.FA(o,C.f)}}if self.a>=0.{self.drawR(o)}self.T(o);for C in &ears{if C.f>=0.12{self.rEar(o,C);self.vEar(o,C)}}if self.Xq{self.cq(o);if !self.plume.is_empty(){self.oqRim(o)}}
 }
}
fn paint(E:&mut RigEngine,o:&mut DrawSink,P:&Pose,hi:bool)->bool{PaintCtx::new(E,P).paint(o,hi);true}
