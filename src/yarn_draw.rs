//! Faithful Rust port of the MIT upstream rig/yarn_draw.h.
//! Copyright (c) 2026 CatCursor contributors. See project LICENSE.
use std::sync::OnceLock;
use crate::draw_sink::DrawSink;
const PI:f64=std::f64::consts::PI;
const TAU:f64=2.0*PI;
static STRIPES:OnceLock<Vec<Vec<[f64;3]>>>=OnceLock::new();
fn stripes()->&'static Vec<Vec<[f64;3]>>{
 STRIPES.get_or_init(||{
  let mut out=Vec::new();
  for e in 0..3usize{for s in [1.,-1.]{for u0 in -2..=2{
   let m=(e+1)%3;
   let d=u0 as f64*0.27;let u=(1.-d*d).sqrt();
   let mut line=Vec::new();
   for f in -9..=9{
    let v=f as f64/9.*0.86;let mut b=[0.;3];
    b[m]=d;b[e]=s*u*v.cos();b[3-e-m]=u*v.sin();
    if b[e].abs()>=b[m].abs().max(b[3-e-m].abs())-0.03{line.push(b)}
   }
   if line.len()>1{out.push(line)}
  }}}
  out
 })
}
fn tail_path(ctx:&mut DrawSink,pts:&[[f64;2];16]){
 ctx.beginPath();ctx.moveTo(pts[0][0],pts[0][1]);
 for m in 1..15{ctx.quadraticCurveTo(pts[m][0],pts[m][1],(pts[m][0]+pts[m+1][0])*0.5,(pts[m][1]+pts[m+1][1])*0.5)}
 ctx.lineTo(pts[15][0],pts[15][1]);
}
pub fn draw_yarn(ctx:&mut DrawSink,frame:i32,count:i32,flipped:bool){
 const ELEV:f64=22.0*PI/180.0;
 let (va,z)=(ELEV.sin(),ELEV.cos());
 const R:f64=17.0;let(cx,cy)=(0.0,-R*z);
 ctx.save();if flipped{ctx.scale(-1.0,1.0)}
 ctx.st.cap=1;ctx.st.join=1;
 ctx.setFill(DrawSink::rgba(0.,0.,0.,0.03));
 for d in 0..6{
  let rx=R*(1.22-d as f64*0.12);
  ctx.save();ctx.translate(R*0.5,R*0.1);ctx.scale(1.0,va);ctx.beginPath();
  ctx.arc(0.,0.,rx,0.,TAU,false);ctx.fill();ctx.restore();
 }
 let mut pts=[[0.;2];16];pts[0]=[0.,-2.];
 for i in 0..15{pts[i+1]=[i as f64*3.4,7.*(i as f64*0.62+TAU*frame as f64/count as f64).sin()*va-1.5]}
 tail_path(ctx,&pts);ctx.st.lw=R*0.135+5.;ctx.setStroke(0xfff6f6f3);ctx.stroke();
 ctx.beginPath();ctx.arc(cx,cy,R+3.4,0.,TAU,false);ctx.setFill(0xfff6f6f3);ctx.fill();
 tail_path(ctx,&pts);ctx.st.lw=R*0.135;ctx.setStroke(0xffe9b53a);ctx.stroke();
 ctx.beginPath();ctx.arc(cx,cy,R,0.,TAU,false);ctx.setFill(0xffe9b53a);ctx.fill();ctx.clip(false);
 let phase=TAU*(frame+1)as f64/count.max(1)as f64;
 let(co,si)=(phase.cos(),phase.sin());let m0=[0.8,0.36,0.48,-0.6,0.48,0.64,0.0,-0.8,0.6];
 let d=[co*m0[0]+si*m0[3],co*m0[1]+si*m0[4],co*m0[2]+si*m0[5],
   -si*m0[0]+co*m0[3],-si*m0[1]+co*m0[4],-si*m0[2]+co*m0[5],m0[6],m0[7],m0[8]];
 ctx.setStroke(0xffb98717);ctx.st.lw=1.3f64.max(R*0.085);ctx.beginPath();
 for line in stripes(){let mut pen=false;for p in line{
  let v=d[0]*p[0]+d[1]*p[1]+d[2]*p[2];
  let b=d[3]*p[0]+d[4]*p[1]+d[5]*p[2];
  let u=d[6]*p[0]+d[7]*p[1]+d[8]*p[2];
  if u*z+b*va<0.{pen=false;continue}
  let x=cx+v*R;let y=cy+(u*va-b*z)*R;
  if pen{ctx.lineTo(x,y)}else{ctx.moveTo(x,y)}pen=true;
 }}
 ctx.stroke();ctx.restore();
}
#[allow(non_snake_case)]pub fn drawYarn(ctx:&mut DrawSink,frame:i32,count:i32,flipped:bool){draw_yarn(ctx,frame,count,flipped)}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn full_phase_mirror(){
  let mut a=DrawSink::new();let mut b=DrawSink::new();
  for frame in 0..32{a.reset(300.,300.,0.78);b.reset(300.,300.,0.78);draw_yarn(&mut a,frame,32,false);draw_yarn(&mut b,frame,32,true);assert!(a.buf.iter().all(|v|v.is_finite()));assert_eq!(&a.buf[..7],&b.buf[..7]);assert_eq!(&b.buf[7..10],&[5.,-1.,1.]);assert_eq!(&a.buf[7..],&b.buf[10..]);assert_eq!(a.M,b.M);assert!(a.images.is_empty()&&b.images.is_empty());}
 }
}
