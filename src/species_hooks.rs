//! Exact port of upstream rig/species_hooks.h: CalicoHooks and GoldenHooks (MIT).
#![allow(non_snake_case)]
use crate::rig_engine::*;
use crate::draw_sink::{DrawSink,GradStop};
use crate::rig_draw::makeSampler;
use crate::pose::Pose;
const PAINT:u32=1<<4;
fn cl(v:f64)->f64{v.clamp(0.,1.)}
fn ss(v:f64,a:f64,b:f64)->f64{let t=cl((v-a)/(b-a));t*t*(3.-2.*t)}
fn irregular(x:f64,y:f64,z:f64,seed:f64)->f64{0.11*(5.*x+3.*y-2.*z+seed).sin()+0.065*(9.*y+4.*z-3.*x+seed*1.9).sin()+0.045*(13.*z+6.*x-2.*y+seed).cos()}
fn lobe(x:f64,y:f64,z:f64,cx:f64,cy:f64,cz:f64,rx:f64,ry:f64,rz:f64,seed:f64)->f64{1.-((x-cx)/rx).powf(2.)-((y-cy)/ry).powf(2.)-((z-cz)/rz).powf(2.)+irregular(x,y,z,seed)}
fn head_coat(x:f64,y:f64,z:f64)->usize{if y>1.06{return if x>0.05+0.10*(y*3.5).sin(){1}else{2};}if y< -0.42{return 0;}let ginger=lobe(x,y,z,0.68,0.64,0.18,1.00,0.89,1.46,1.).max(lobe(x,y,z,0.91,0.15,0.54,0.64,0.53,0.78,4.));let dark=lobe(x,y,z,-0.74,0.69,-0.10,0.76,0.88,1.37,6.).max(lobe(x,y,z,-0.89,0.36,0.61,0.56,0.60,0.72,3.));let blaze=0.12+0.11*((y+0.3)*2.7).sin()+0.06*(z*5.).sin();if z>0.32&&(x-blaze).abs()<0.18+0.16*cl(1.-y)&&y<0.76{return 0;}if ginger>0.&&ginger>dark{1}else if dark>0.{2}else{0}}
fn body_coat(x:f64,y:f64,z:f64)->usize{if y< -0.22{return 0;}let ginger=lobe(x,y,z,0.75,0.55,0.46,1.22,1.02,0.83,2.).max(lobe(x,y,z,-0.65,0.33,-0.75,0.56,0.66,0.56,7.)).max(lobe(x,y,z,0.40,0.91,-0.91,0.73,0.68,0.49,5.));let dark=lobe(x,y,z,-0.68,0.70,-0.10,1.10,1.16,0.94,3.).max(lobe(x,y,z,0.85,0.51,-0.69,0.65,0.78,0.58,4.)).max(lobe(x,y,z,-0.78,0.36,0.89,0.65,0.67,0.51,6.));if ginger>0.&&ginger>dark{1}else if dark>0.{2}else{0}}
struct TSeg{p:Vec3,d:Vec3,r:f64,inv:f64}
pub struct CalicoHooks;pub static CALICO:CalicoHooks=CalicoHooks;
impl AnimalHooks for CalicoHooks{
 fn family(&self)->&'static str{"calico"}fn supports(&self)->u32{PAINT}
 fn paint(&self,e:&mut RigEngine,o:&mut DrawSink,_:&Pose,hi:bool)->bool{
 let sk=&e.sk;let(hd,hx,hy,hz)=(sk.head,sk.hx,sk.hy,sk.hz);let(inv_x,inv_y,inv_z)=(1./dot(hx,hx),1./dot(hy,hy),1./dot(hz,hz));let skl=e.spec.skull;
 let right=norm3(sk.dir(v3(1.,0.,0.)),v3(1.,0.,0.));let up=norm3(sk.dir(v3(0.,1.,0.)),v3(0.,1.,0.));let forward=norm3(sk.chest-sk.pelvis,v3(0.,0.,1.));let center=(sk.chest+sk.pelvis)*0.5;
 let mut tail=Vec::with_capacity(12);for i in 0..12{let d=sk.tail[i+1]-sk.tail[i];tail.push(TSeg{p:sk.tail[i],d,r:sk.tr(i as f64),inv:1./0.001f64.max(dot(d,d))});}let nt=tail.len();
 let color=|p:Vec3|->usize{let h=p-hd;let x=dot(h,hx)*inv_x/skl.x;let y=dot(h,hy)*inv_y/skl.y;let z=dot(h,hz)*inv_z/skl.z;
 if x*x+y*y+z*z<1.15||(y>0.72&&y<2.65&&x.abs()<1.35&&z.abs()<1.05){return head_coat(x,y,z);}
 for i in (1..nt).rev(){let s=&tail[i];let v=p-s.p;let t=cl(dot(v,s.d)*s.inv);let w=v-s.d*t;if dot(w,w)>(s.r+0.8)*(s.r+0.8){continue;}let along=(i as f64+t)/nt as f64;if along>0.85{return 2;}return if (along*17.+1.2+w.x*0.28+w.y*0.15+w.z*0.23).sin()> -0.18{2}else{1};}
 let b=p-center;let bx=dot(b,right)/16.;let by=dot(b,up)/15.;let bz=dot(b,forward)/24.;if bx.abs()>1.35||bz.abs()>1.35{return 0;}body_coat(bx,by,bz)};
 let mut centers=vec![sk.pelvis,sk.chest,sk.head,sk.earL.tip,sk.earR.tip];centers.extend_from_slice(&sk.tail);for leg in [&sk.legFL,&sk.legFR,&sk.legBL,&sk.legBR]{centers.push(leg.paw);}
 let(mut x0,mut y0,mut x1,mut y1)=(1e9f64,1e9f64,-1e9f64,-1e9f64);for p in centers{let v=project(p);x0=x0.min(v.x);x1=x1.max(v.x);y0=y0.min(v.y);y1=y1.max(v.y);}x0-=22.;y0-=20.;x1+=22.;y1+=20.;let step=if hi{0.65}else{1.05};let w=((x1-x0)/step).ceil()as i32;let h=((y1-y0)/step).ceil()as i32;if w<=0||h<=0||(w as usize)*(h as usize)>4_000_000{o.restore();return true;}
 let count=w as usize*h as usize;let mut pixels=vec![0u32;count];let mut valid=vec![false;count];let pig=[0,0xFFDD883D,0xFF282523];for j in 0..h{let sy=y0+(j as f64+0.5)*step;for i in 0..w{let sx=x0+(i as f64+0.5)*step;let depth=e.hq(sx,sy,0);if depth<=-1e8{continue;}let at=(j*w+i)as usize;valid[at]=true;let tone=color(v3(sx,depth*SE-sy*CE,sy*SE+depth*CE));if tone!=0{pixels[at]=pig[tone];}}}
 for j in 1..h-1{for i in 1..w-1{let at=(j*w+i)as usize;if valid[at]{continue;}for d in [-1isize,1,-(w as isize),w as isize,-(w as isize)-1,-(w as isize)+1,w as isize-1,w as isize+1]{let nb=at as isize+d;if nb>=0&&(nb as usize)<count&&valid[nb as usize]&&pixels[nb as usize]>>24==255{pixels[at]=pixels[nb as usize];break;}}}}
 o.drawImageRGBA(&pixels,w,h,x0,y0,w as f64*step,h as f64*step);true
 }
}
pub struct GoldenHooks;pub static GOLDEN:GoldenHooks=GoldenHooks;
fn with_alpha(rgb:u32,a:u32)->u32{(a<<24)|(rgb&0xFFFFFF)}
fn wash(o:&mut DrawSink,p:Proj,radius:f64,rgb:u32,opacity:f64){o.st.alpha=cl(opacity);let stops=[GradStop{t:0.,argb:with_alpha(rgb,255)},GradStop{t:1.,argb:with_alpha(rgb,0)}];o.fillRectRadial(p.x-radius,p.y-radius,radius*2.,radius*2.,p.x,p.y,radius*0.25,radius,&stops);}
fn shade(e:&RigEngine,o:&mut DrawSink,point:Vec3,size:f64,radius:f64,col:u32,strength:f64,alpha:f64){let p=project(point);let gap=p.depth+size-e.hq(p.x,p.y,0);let visible=ss(gap,-6.,0.);if visible>0.{wash(o,p,radius,col,alpha*visible*strength);}}
impl AnimalHooks for GoldenHooks{
 fn family(&self)->&'static str{"golden_shaded"}fn supports(&self)->u32{PAINT}
 fn paint(&self,e:&mut RigEngine,o:&mut DrawSink,_:&Pose,_hi:bool)->bool{let sp=&e.spec;let sk=&e.sk;let alpha=o.st.alpha;let(cback,cfur,ccream,ctip)=(sp.colors.back,sp.colors.fur,sp.colors.cream,sp.colors.tip);let back=sk.back;let axis=project(back);let mid=project(sk.spine);let length2=axis.x*axis.x+axis.y*axis.y;
 if length2<0.001{o.st.fill=0xFF000000|(if axis.depth>0.{cback}else{ccream});o.st.alpha=alpha;o.fillRect(-150.,-150.,300.,300.);}else{let start=(20.-20.*axis.depth)/length2;let end=(-20.-20.*axis.depth)/length2;o.st.alpha=alpha;let stops=[GradStop{t:0.,argb:0xFF000000|cback},GradStop{t:0.52,argb:0xFF000000|cfur},GradStop{t:1.,argb:0xFF000000|ccream}];o.fillRectLinear(-150.,-150.,300.,300.,mid.x+axis.x*start,mid.y+axis.y*start,mid.x+axis.x*end,mid.y+axis.y*end,&stops);}
 shade(e,o,qbez(sk.pelvis,sk.mid,sk.chest,0.8)+back*(-18.),5.,29.,ccream,1.,alpha);for l in [&sk.legFL,&sk.legFR,&sk.legBL,&sk.legBR]{shade(e,o,l.foot,7.,15.,ccream,0.75,alpha);}let end=(sp.tailN.round()as i32).clamp(0,12);shade(e,o,sk.tail[(end-3).max(0)as usize],7.,19.,cback,1.,alpha);shade(e,o,sk.tail[end as usize],6.,16.,ctip,1.,alpha);let front=ss(project(sk.hz).depth,-0.25,0.5);shade(e,o,sk.head,25.,37.,cfur,1.,alpha);shade(e,o,sk.hp(0.,-16.,16.),6.,24.,ccream,front,alpha);o.st.alpha=alpha;
 for side in [-1.0,0.0,1.0]{let at=makeSampler(e,side*0.51,0.94,0.3);let mut pts=Vec::new();for i in 0..18{let a=i as f64*std::f64::consts::TAU/18.;let p=at.sample(a.cos()*1.9,a.sin()*(if side!=0.{5.8}else{7.3}));if p.ok{pts.push((p.u,p.v));}}if pts.len()>=3{o.setFill(0x709F724D);o.beginPath();for(i,(x,y))in pts.into_iter().enumerate(){if i!=0{o.lineTo(x,y);}else{o.moveTo(x,y);}}o.closePath();o.fill();}}
 true}
}
#[cfg(test)]mod tests{use super::*;#[test]fn coat_region_bounds(){assert_eq!(head_coat(0.,-0.5,0.),0);assert_eq!(body_coat(0.,-0.3,0.),0);assert_eq!(head_coat(1.,1.2,0.),1);assert_eq!(head_coat(-1.,1.2,0.),2);assert_eq!(CALICO.supports(),16);assert_eq!(GOLDEN.supports(),16);}}
