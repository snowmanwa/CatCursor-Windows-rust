//! Port of upstream Windows/native/cursors.h (MIT, libook/CatCursor-Windows).
//! Premultiplied BGRA in u32 little-endian words; top-down rows. No Win32 side effects.
use std::sync::OnceLock;
pub const SHAPE_COUNT:usize=10;
pub const DOT:i32=0;pub const IBEAM:i32=1;pub const SIZEWE:i32=2;pub const SIZENS:i32=3;pub const SIZENWSE:i32=4;pub const SIZENESW:i32=5;pub const SIZEALL:i32=6;pub const CROSS:i32=7;pub const NO:i32=8;pub const HAND:i32=9;
const HAND_X:f64=2.6;const HAND_Y:f64=2.6;const MAX_SIZE:i32=512;
type Point=[f64;2];
fn clamp01(v:f64)->f64{v.clamp(0.,1.)}
fn valid(shape:i32,n:i32)->bool{(0..SHAPE_COUNT as i32).contains(&shape)&&(1..=MAX_SIZE).contains(&n)}
fn sd_segment(px:f64,py:f64,ax:f64,ay:f64,bx:f64,by:f64)->f64{
 let vx=bx-ax;let vy=by-ay;let wx=px-ax;let wy=py-ay;let t=clamp01((vx*wx+vy*wy)/(vx*vx+vy*vy+1e-12));let dx=wx-t*vx;let dy=wy-t*vy;(dx*dx+dy*dy).sqrt()
}
fn sd_triangle(px:f64,py:f64,ax:f64,ay:f64,bx:f64,by:f64,cx:f64,cy:f64)->f64{
 let(e0x,e0y,e1x,e1y,e2x,e2y)=(bx-ax,by-ay,cx-bx,cy-by,ax-cx,ay-cy);let(v0x,v0y,v1x,v1y,v2x,v2y)=(px-ax,py-ay,px-bx,py-by,px-cx,py-cy);
 let pq=|vx:f64,vy:f64,ex:f64,ey:f64|{let t=clamp01((vx*ex+vy*ey)/(ex*ex+ey*ey+1e-12));(vx-ex*t,vy-ey*t)};
 let(q0x,q0y)=pq(v0x,v0y,e0x,e0y);let(q1x,q1y)=pq(v1x,v1y,e1x,e1y);let(q2x,q2y)=pq(v2x,v2y,e2x,e2y);
 let s=if e0x*e2y-e0y*e2x>=0.{1.}else{-1.};let d0=q0x*q0x+q0y*q0y;let d1=q1x*q1x+q1y*q1y;let d2=q2x*q2x+q2y*q2y;let s0=s*(v0x*e0y-v0y*e0x);let s1=s*(v1x*e1y-v1y*e1x);let s2=s*(v2x*e2y-v2y*e2x);
 let d=d0.min(d1.min(d2));let sg=s0.min(s1.min(s2));-d.sqrt()*if sg<0.{-1.}else{1.}
}
fn hand_screen(u:f64,v:f64)->Point{const K:f64=0.7071067811865476;[HAND_X+(u-v)*K,HAND_Y+(u+v)*K]}
fn catmull(pts:&mut Vec<Point>,c:&[Point]){
 for i in 0..c.len()-1{let p0=c[i.saturating_sub(1)];let p1=c[i];let p2=c[i+1];let p3=c[if i+2<c.len(){i+2}else{i+1}];for k in 0..14{let t=f64::from(k)/14.;let t2=t*t;let t3=t2*t;let cr=|d:usize|0.5*(2.*p1[d]+(-p0[d]+p2[d])*t+(2.*p0[d]-5.*p1[d]+4.*p2[d]-p3[d])*t2+(-p0[d]+3.*p1[d]-3.*p2[d]+p3[d])*t3);pts.push(hand_screen(cr(0),cr(1)));}}
 let p=c[c.len()-1];pts.push(hand_screen(p[0],p[1]));
}
fn hand_outline()->&'static [Vec<Point>]{static OUTLINE:OnceLock<Vec<Vec<Point>>>=OnceLock::new();OUTLINE.get_or_init(||{
 let body_up=[[0.,0.],[4.8,-1.9],[10.6,-4.7],[15.4,-4.0],[19.2,0.]];let body_dn=[[19.2,0.],[16.6,3.3],[11.2,4.9],[5.4,2.6],[0.,0.]];
 let tail_up=[[19.2,0.],[21.2,-2.1],[23.7,-3.5],[25.8,-3.9],[27.8,-3.9]];let tail_dn=[[27.8,3.9],[25.8,3.9],[23.7,3.5],[21.2,2.1],[19.2,0.]];
 let mut body=Vec::new();catmull(&mut body,&body_up);catmull(&mut body,&body_dn);let mut tail=Vec::new();catmull(&mut tail,&tail_up);tail.push(hand_screen(27.8,-3.9));tail.push(hand_screen(27.8,3.9));catmull(&mut tail,&tail_dn);vec![body,tail]
 })}
fn hand_sdf(x:f64,y:f64)->(f64,f64){let mut d=1e9f64;for path in hand_outline(){for p in path.windows(2){d=d.min(sd_segment(x,y,p[0][0],p[0][1],p[1][0],p[1][1]));}}(d-1.,(d-0.30).min((x-HAND_X).hypot(y-HAND_Y)-0.88))}
struct Sdf{x:f64,y:f64,body:f64,core:f64}
impl Sdf{
 fn cap(&mut self,ax:f64,ay:f64,bx:f64,by:f64,r:f64,cr:f64){let d=sd_segment(self.x,self.y,ax,ay,bx,by);self.body=self.body.min(d-r);self.core=self.core.min(d-cr);}
 fn tri(&mut self,ax:f64,ay:f64,bx:f64,by:f64,cx:f64,cy:f64){let d=sd_triangle(self.x,self.y,ax,ay,bx,by,cx,cy);self.body=self.body.min(d);}
 fn axis_arrow(&mut self,ux:f64,uy:f64){let rx=|a:f64,b:f64|a*ux-b*uy;let ry=|a:f64,b:f64|a*uy+b*ux;self.cap(rx(-7.2,0.),ry(-7.2,0.),rx(7.2,0.),ry(7.2,0.),1.15,0.5);for sgn in [1.,-1.]{self.tri(rx(sgn*12.,0.),ry(sgn*12.,0.),rx(sgn*6.,-4.4),ry(sgn*6.,-4.4),rx(sgn*6.,4.4),ry(sgn*6.,4.4));self.cap(rx(sgn*11.3,0.),ry(sgn*11.3,0.),rx(sgn*7.4,0.),ry(sgn*7.4,0.),0.55,0.55);}}
}
fn shape_sdf(shape:i32,x:f64,y:f64)->(f64,f64){let mut d=Sdf{x,y,body:1e9,core:1e9};match shape{
 IBEAM=>{d.cap(0.,-10.5,0.,10.5,1.3,0.55);d.cap(-5.2,-10.5,5.2,-10.5,1.3,0.55);d.cap(-5.2,10.5,5.2,10.5,1.3,0.55);},
 SIZEWE=>d.axis_arrow(1.,0.),SIZENS=>d.axis_arrow(0.,1.),SIZENWSE=>d.axis_arrow(0.70710678,0.70710678),SIZENESW=>d.axis_arrow(0.70710678,-0.70710678),
 SIZEALL=>{d.cap(-7.,0.,7.,0.,1.1,0.45);d.cap(0.,-7.,0.,7.,1.1,0.45);for(ux,uy)in[(1.,0.),(-1.,0.),(0.,1.),(0.,-1.)]{let vx=-uy;let vy=ux;d.tri(ux*12.,uy*12.,ux*6.+vx*3.8,uy*6.+vy*3.8,ux*6.-vx*3.8,uy*6.-vy*3.8);d.cap(ux*11.3,uy*11.3,ux*7.4,uy*7.4,0.55,0.55);}},
 CROSS=>{d.cap(-11.,0.,11.,0.,1.0,0.42);d.cap(0.,-11.,0.,11.,1.0,0.42);},
 NO=>{let r=x.hypot(y);d.body=d.body.min((r-9.).abs()-1.65);d.core=d.core.min((r-9.).abs()-0.5);d.cap(-5.9,-5.9,5.9,5.9,1.55,0.5);},_=>{}
 }(d.body,d.core)}
pub fn hotspot(shape:i32,n:i32)->(u32,u32){if !valid(shape,n){return(0,0);}if shape==HAND{((HAND_X*f64::from(n)/32.).round()as u32,(HAND_Y*f64::from(n)/32.).round()as u32)}else{(n as u32/2,n as u32/2)}}
fn pack(a:u32,w:u32)->u32{(a<<24)|(a<<16)|(w<<8)|w}
pub fn rasterize(shape:i32,n:i32,pixels:&mut[u32])->Result<(),String>{if !valid(shape,n){return Err("invalid cursor shape or size".into());}let size=n as usize;let count=size*size;if pixels.len()<count{return Err("cursor pixel buffer too small".into());}let nf=f64::from(n);let px=32./nf;
 for y in 0..n{for x in 0..n{let x0=f64::from(x);let y0=f64::from(y);let value=if shape==DOT{
 let r=(x0-nf/2.).hypot(y0-nf/2.)*32./nf;let a=if r<=5.{255}else{((12.-r).max(0.)*17.)as u32};let w=if r<1.1||(r>3.5&&r<=5.){a}else{0};pack(a,w)
 }else{let (lx,ly,glow_r,glow_a)=if shape==HAND{((x0+0.5)*px,(y0+0.5)*px,4.5,0.42)}else{((x0+0.5-nf/2.)*px,(y0+0.5-nf/2.)*px,7.,0.47)};let(body,core)=if shape==HAND{hand_sdf(lx,ly)}else{shape_sdf(shape,lx,ly)};let cov_body=clamp01(0.5-body/px);let cov_core=clamp01(0.5-core/px);let glow=clamp01(1.-body.max(0.)/glow_r)*glow_a;let a=cov_body.max(glow).max(cov_core);let w=cov_core.min(a);pack((a*255.).round()as u32,(w*255.).round()as u32)};
 pixels[y as usize*size+x as usize]=value;
 }}Ok(())}
#[cfg(test)]mod tests{use super::*;
 #[test]fn exact_dot_anchor_and_alpha(){let mut p=vec![0;32*32];rasterize(DOT,32,&mut p).unwrap();assert_eq!(hotspot(DOT,32),(16,16));assert_eq!(p[16*32+16],0xffffffff);assert_eq!(p[16*32+18],0xffff0000);assert_eq!(p[16*32+20],0xffffffff);assert_eq!(p[0],0);}
 #[test]fn all_shapes_and_sizes_have_correct_pm_alpha(){for n in [16i32,31,32,48,64,96,128]{for shape in 0..SHAPE_COUNT as i32{let mut p=vec![0; (n*n) as usize+1];p[(n*n)as usize]=0x12345678;rasterize(shape,n,&mut p).unwrap();let (x,y)=hotspot(shape,n);assert!(x<n as u32&&y<n as u32);assert!(p[..(n*n)as usize].iter().any(|&v|v>>24>0));for &bgra in &p[..(n*n)as usize]{let a=bgra>>24;let r=(bgra>>16)&255;let g=(bgra>>8)&255;let b=bgra&255;assert_eq!(r,a);assert_eq!(g,b);assert!(b<=a);}assert_eq!(p[(n*n)as usize],0x12345678);}}}
 #[test]fn fish_link_hotspot_matches_upstream_geometry(){assert_eq!(hotspot(HAND,32),(3,3));assert_eq!(hotspot(HAND,64),(5,5));assert_eq!(hotspot(HAND,96),(8,8));assert_eq!(hotspot(IBEAM,31),(15,15));let mut p=vec![0;1024];rasterize(HAND,32,&mut p).unwrap();assert_ne!(p[3*32+3],0);assert_eq!(hand_outline()[0].len(),114);assert_eq!(hand_outline()[1].len(),116);}
 #[test]fn invalid_does_not_mutate(){let mut p=[0x12345678;4];for(shape,n)in[(-1,2),(10,2),(DOT,0),(DOT,513),(DOT,3)]{assert!(rasterize(shape,n,&mut p).is_err());assert_eq!(p,[0x12345678;4]);}}
}
