//! Exact port of upstream rig/panda_hooks.h (MIT). Panda + Maodie.
#![allow(non_snake_case)]
use crate::rig_engine::*;
use crate::draw_sink::DrawSink;
use crate::rig_draw::{makeSampler,fillMapped,drawDecalStroke,FaceSampler,Surfel};
use crate::pose::{Pose,Ear};
use std::cell::RefCell;
const INK:u32=0xFF202127;const MILK:u32=0xFFFFFCF6;const GINGER:u32=0xFFF2B463;const CREAM:u32=0xFFFFF1D8;const STEM:u32=0xFF51802C;const PEEL:u32=0xFF255F39;const EDGE:u32=0xFFD4E97C;const MELON:u32=0xFF92BC49;const SILVER:u32=0xFF918C96;const FOG:u32=0xFFE0DEE3;
const S:f64=4.;const W:usize=880;const H:usize=840;const X:f64=440.;const Y:f64=540.;
thread_local!{static BUF:RefCell<(Vec<f32>,Vec<u8>,Vec<u32>)>=RefCell::new((vec![-1e6;W*H],vec![0;W*H],vec![0;W*H]));}
pub struct PandaHooks{pub panda:bool}pub static PANDA:PandaHooks=PandaHooks{panda:true};pub static MAODIE:PandaHooks=PandaHooks{panda:false};
fn ear(x:f64,y:f64,z:f64,a:f64,b:f64,hw:f64,hh:f64,th:f64)->HookEar{HookEar{x,y,z,a,b,hw,hh,th}}
fn skull_lump(x:f64,y:f64,z:f64,rx:f64,ry:f64,rz:f64)->HookSkullLump{HookSkullLump{x,y,z,rx,ry,rz}}
impl AnimalHooks for PandaHooks{
 fn family(&self)->&'static str{if self.panda{"panda"}else{"maodie"}}
 fn supports(&self)->u32{if self.panda{29}else{21}}
 fn ears(&self,side:i32,e:&Ear,_:bool,_:&AnimalSpec)->Option<Vec<HookEar>>{let side=side as f64;Some(if self.panda{vec![ear(side*(23.+2.*e.splay),18.2,-6.+5.*e.pitch,0.,0.,9.5,10.3,8.),ear(side*17.,13.,-4.,0.,0.,6.,6.,6.)]}else{let fold=e.fold;vec![ear(side*(24.-3.*fold),11.-5.*fold,-9.,0.,-side*0.8,5.,4.,5.),ear(side*18.,10.,-5.,0.,0.,7.,5.,6.)]})}
 fn skull(&self,_:&Pose,_:&AnimalSpec)->Option<Vec<Vec<HookSkullLump>>>{if !self.panda{return None;}Some(vec![vec![skull_lump(0.,25.,0.,2.1,3.,2.1),skull_lump(1.8,29.,0.,2.,3.,2.),skull_lump(4.4,31.,0.,2.6,1.55,1.75)]])}
 fn paint(&self,e:&mut RigEngine,o:&mut DrawSink,_:&Pose,_hi:bool)->bool{
 BUF.with(|buf|{let mut q=buf.borrow_mut();let(depths,parts,pixels)=&mut *q;depths.fill(-1e6);parts.fill(0);pixels.fill(0);
 let(mut x0,mut y0,mut x1,mut y1)=(W as i32,H as i32,0i32,0i32);
 for j in 0..e.Z{let(cx,cy,depth)=(e.kA_[j],e.PA_[j],e.Uq_[j]);let(xx,yy,a,b,c)=(e.Bq_[j],e.xq_[j],e.lV_[j],e.RV_[j],e.eV_[j]);let(dx,dy,dd)=(e.MV_[j],e.M_[j],e.min_[j]);let part=e.partOf[j];let rx=xx.max(0.).sqrt();let ry=yy.max(0.).sqrt();
 let left=((X+S*(cx-rx-1.)).floor()as i32).max(0);let right=((X+S*(cx+rx+1.)).ceil()as i32).min(W as i32);let top=((Y+S*(cy-ry-1.)).floor()as i32).max(0);let bottom=((Y+S*(cy+ry+1.)).ceil()as i32).min(H as i32);if left>=right||top>=bottom{continue;}x0=x0.min(left);x1=x1.max(right);y0=y0.min(top);y1=y1.max(bottom);
 for j in top..bottom{let v=(j as f64+0.5-Y)/S-cy;let depth_d=depth+dy*v;let k=1.-c*v*v;let l=2.*b*v;for i in left..right{let u=(i as f64+0.5-X)/S-cx;let m=k-u*(u*a+l);if m<0.{continue;}let z=depth_d+dx*u+(m*dd).sqrt();let idx=j as usize*W+i as usize;if z>depths[idx] as f64{depths[idx]=z as f32;parts[idx]=part as u8;}}}}
 let sk=&e.sk;let(hx,hy,hz)=(sk.hx,sk.hy,sk.hz);let det=dot(hx,cross(hy,hz));let inv=|a:Vec3,b:Vec3|{let v=cross(a,b);[v.x/det,(v.z*SE-v.y*CE)/det,(v.z*CE+v.y*SE)/det]};let(ax,ay,az)=(inv(hy,hz),inv(hz,hx),inv(hx,hy));let head=project(sk.head);let spine=norm3(sk.chest-sk.pelvis,v3(0.,0.,1.));let shoulder=project(qbez(sk.pelvis,sk.mid,sk.chest,0.65));let legs=[&sk.legFL,&sk.legFR,&sk.legBL,&sk.legBR];let base:Vec<_>=legs.iter().map(|l|project(l.paw)).collect();let up:Vec<_>=legs.iter().map(|l|project(norm3(l.knee-l.paw,v3(0.,-1.,0.)))).collect();let fore=project(spine);let back=project(sk.back);
 for j in y0..y1{for i in x0..x1{let n=j as usize*W+i as usize;let d=depths[n] as f64;let pt=parts[n] as usize;if d< -1e5{pixels[n]=0;continue;}let u=(i as f64+0.5-X)/S;let v=(j as f64+0.5-Y)/S;let mut color=if self.panda{MILK}else{GINGER};if pt==6{let a=u-head.x;let b=v-head.y;let c=d-head.depth;let hx=(ax[0]*a+ax[1]*b+ax[2]*c).abs();let hy=ay[0]*a+ay[1]*b+ay[2]*c;let hz=az[0]*a+az[1]*b+az[2]*c;if self.panda{let brim=hy-(2.6+0.39*hz-0.005*hx*hx);let phi=hx.atan2(hz);let wave=(12.*phi+0.23*(hy*1.8).sin()+0.24*(hy*0.69).sin()).cos();if brim>0.{color=if hy>25.4{STEM}else if brim<0.9{PEEL}else if brim<2.7{EDGE}else if wave>0.24{PEEL}else{MELON};}else if hz>6.{if(hy>2.&&hx<1.5+0.18*hy)||(hy>5.&&(hx-4.5-0.18*hy).abs()<1.5){color=SILVER;}else if hy>0.||(hy> -8.&&hx>16.){color=FOG;}}}else{if hz>0.&&(hy< -8.-0.025*hx*hx||((hx-7.)/8.9).powf(2.)+((hy+5.)/6.4).powf(2.)<1.){color=CREAM;}if hz>12.&&((hx-7.4)/3.35).powf(2.)+((hy+3.7)/2.4).powf(2.)<1.{color=GINGER;}}
 }else if pt>=7{color=if self.panda{INK}else{GINGER};}else if pt==0{let a=u-shoulder.x;let b=v-shoulder.y;let c=d-shoulder.depth;let f=a*fore.x+b*fore.y+c*fore.depth;let h=a*back.x+b*back.y+c*back.depth;if if self.panda{f>2.}else{h< -13.+12.0f64.min(0.0f64.max(f-1.)*0.76)}{color=if self.panda{INK}else{CREAM};}}else if pt==5{color=if self.panda{INK}else{GINGER};}else if self.panda{color=INK;}else if(1..=4).contains(&pt){let bs=&base[pt-1];let uu=&up[pt-1];if(u-bs.x)*uu.x+(v-bs.y)*uu.y+(d-bs.depth)*uu.depth<1.9{color=CREAM;}}pixels[n]=color;}}
 for step in 1..=6{for j in y0+1..y1-1{for i in x0+1..x1-1{let n=j as usize*W+i as usize;if pixels[n]!=0{continue;}let threshold=(-1000-step)as f32;let k=if depths[n-W]>threshold{Some(n-W)}else if depths[n+W]>threshold{Some(n+W)}else if depths[n-1]>threshold{Some(n-1)}else if depths[n+1]>threshold{Some(n+1)}else{None};if let Some(k)=k{pixels[n]=pixels[k];depths[n]=threshold;}}}}
 o.drawImageRGBA(pixels,W as i32,H as i32,-110.,-135.,220.,210.);
 });true
 }
 fn face(&self,e:&mut RigEngine,o:&mut DrawSink,p:&Pose,_f:f64,_hi:bool)->bool{
 let alpha=o.st.alpha;o.st.cap=1;o.st.join=1;o.st.alpha=alpha;let reaction=p.reaction;let outline=if self.panda{0xFF251F29}else{0xFF542418};
 for side in [-1.0f64,1.0]{let eye=makeSampler(e,side*(if self.panda{0.48}else{0.51}),if self.panda{0.045}else{0.14},0.65);let op=p.eyes.open.clamp(0.,1.);let width=if self.panda{7.7+reaction}else{6.4};let slope=if self.panda{0.13}else{0.26};let height=op*(if self.panda{6.8+reaction}else{5.25-3.5*reaction});
 if p.eyes.dizzy>0.5{let mut pts=Vec::new();for i in 0..30{let a=i as f64*0.45+p.eyes.phase;pts.push([side*a.cos()*i as f64*0.23,a.sin()*i as f64*0.23]);}line(e,o,&eye,&pts,outline,2.3,alpha);}
 else if op<0.18||p.eyes.happy>0.5{line(e,o,&eye,&[[-6.,-0.3],[-3.,1.],[0.,1.5],[3.,1.],[6.,-0.3]],outline,2.,alpha);}
 else{let almond=|w:f64,h:f64|loop_path(|t|{let u=t.cos();let v=t.sin();[side*w*u,height*v*h*(1.-0.34*u*u)+slope*u*w]});fillMapped(o,e,&eye,&almond(width+1.25,1.13),outline);fillMapped(o,e,&eye,&almond(width,1.),if self.panda{0xFFA0ADB0}else{0xFFE6B258});fillMapped(o,e,&eye,&almond(width*0.82,0.98),if self.panda{0xFF10101A}else{0xFF291815});if height>3.{oval(e,o,&eye,-1.65,height*0.44,1.35,1.35,0xFFFFFEFE);}if self.panda{oval(e,o,&eye,2.6,-height*0.43,0.78,0.76,0xFFB9C7DA);}}
 let cheek=makeSampler(e,side*0.62,-0.215,0.8);for k in [-1.,1.]{line(e,o,&cheek,&[[side*(-2.),k*1.8],[side*2.,k*2.],[side*7.,k*2.5+1.1]],if self.panda{0xFF9D9698}else{0xFFCA7B3D},1.35,alpha);}}
 let at=makeSampler(e,0.,if self.panda{-0.24}else{-0.105},0.8);
 if reaction>0.04{let jaw=makeSampler(e,0.,if self.panda{-0.46}else{-0.415},0.9);let wide=(if self.panda{7.}else{14.8})*reaction.sqrt();let h=(if self.panda{5.2}else{10.8})*reaction;let gap=if self.panda{-1.}else{3.6-6.6*reaction};let mouth=loop_path(|t|{let u=t.cos();let v=t.sin();[wide*u*(1.+0.23*v),gap+h*(v*(if v>0.{0.78}else{1.})-0.12*u*u)]});fillMapped(o,e,&jaw,&mouth,if self.panda{0xFF442129}else{0xFF491320});if reaction>0.3{oval(e,o,&jaw,0.,gap-h*0.59,wide*0.57,h*0.34,0xFFF18693);if !self.panda{for sign in [-1.,1.]{let x=sign*wide;fillMapped(o,e,&jaw,&[[x*0.76,gap+h*0.56],[x*0.36,gap+h*0.70],[x*0.51,gap-h*0.17]],0xFFFFFFF7);fillMapped(o,e,&jaw,&[[x*0.52,gap-h*0.75],[x*0.35,gap-h*0.87],[x*0.42,gap-h*0.45]],0xFFFFF6DF);}}}}
 else{for s in [-1.,1.]{line(e,o,&at,&[[0.,-1.],[0.,-3.],[s*2.,-4.],[s*5.,-4.6]],outline,1.35,alpha);}}
 let nose=[[-4.7,1.5],[-3.4,2.6],[3.4,2.6],[4.7,1.5],[1.,-2.45],[0.,-2.8],[-1.,-2.45]];fillMapped(o,e,&at,&nose,outline);let nose2:Vec<_>=nose.iter().map(|p|[p[0]*0.7,p[1]*0.62+0.18]).collect();fillMapped(o,e,&at,&nose2,if self.panda{0xFFDD9596}else{0xFFFB9185});o.st.alpha=alpha;true
 }
}
fn loop_path<F:FnMut(f64)->[f64;2]>(mut f:F)->Vec<[f64;2]>{(0..36).map(|i|f(std::f64::consts::TAU*i as f64/36.)).collect()}
fn line(e:&RigEngine,o:&mut DrawSink,at:&FaceSampler<'_>,pts:&[[f64;2]],color:u32,w:f64,alpha:f64){let ss:Vec<Surfel>=pts.iter().map(|p|at.sample(p[0],p[1])).collect();o.setStroke(color);o.st.alpha=alpha;drawDecalStroke(e,o,&ss,false,w,0.75);}
fn oval(e:&RigEngine,o:&mut DrawSink,at:&FaceSampler<'_>,x:f64,y:f64,w:f64,h:f64,color:u32){fillMapped(o,e,at,&loop_path(|t|[x+w*t.cos(),y+h*t.sin()]),color);}
#[cfg(test)]mod tests{use super::*;#[test]fn hook_masks_and_skull_geometry(){assert_eq!(PANDA.supports(),29);assert_eq!(MAODIE.supports(),21);let s=AnimalSpec::default();let p=Pose::default();let lumps=PANDA.skull(&p,&s).unwrap();assert_eq!(lumps.len(),1);assert_eq!(lumps[0].len(),3);assert_eq!(lumps[0][2].x,4.4);assert!(MAODIE.skull(&p,&s).is_none());}}
