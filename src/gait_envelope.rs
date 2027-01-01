//! Generated from libook/CatCursor-Windows bd5ee05331306d9ee756cff795179d7a9453f1e2 src/rig/gait_envelope_gen.h via literal conversion. MIT.
//! Existing exact envelope math is unchanged; optional bounded placement is separate.
#[path="gait_placement.rs"] mod placement;
pub(super) use placement::{Footprint,Placement,resolve_bounded};
use super::Screen;
const HULLS: [&[f32];15] = [
&[-161.00f32,-91.00f32,-159.00f32,-101.00f32,-157.00f32,-107.00f32,-153.00f32,-117.00f32,-149.00f32,-123.00f32,-135.00f32,-139.00f32,-127.00f32,-147.00f32,-123.00f32,-149.00f32,-65.00f32,-177.00f32,-59.00f32,-179.00f32,-37.00f32,-185.00f32,-11.00f32,-187.00f32,5.00f32,-187.00f32,35.00f32,-185.00f32,51.00f32,-181.00f32,63.00f32,-177.00f32,113.00f32,-155.00f32,117.00f32,-153.00f32,143.00f32,-133.00f32,147.00f32,-127.00f32,149.00f32,-123.00f32,161.00f32,-93.00f32,175.00f32,-1.00f32,175.00f32,3.00f32,165.00f32,23.00f32,163.00f32,25.00f32,133.00f32,43.00f32,129.00f32,45.00f32,81.00f32,57.00f32,29.00f32,61.00f32,13.00f32,61.00f32,-35.00f32,59.00f32,-89.00f32,47.00f32,-125.00f32,29.00f32,-129.00f32,25.00f32,-141.00f32,5.00f32,-161.00f32,-77.00f32],
&[-161.00f32,-91.00f32,-159.00f32,-101.00f32,-157.00f32,-107.00f32,-153.00f32,-117.00f32,-149.00f32,-123.00f32,-135.00f32,-139.00f32,-127.00f32,-147.00f32,-123.00f32,-149.00f32,-65.00f32,-177.00f32,-59.00f32,-179.00f32,-37.00f32,-185.00f32,-11.00f32,-187.00f32,5.00f32,-187.00f32,35.00f32,-185.00f32,51.00f32,-181.00f32,63.00f32,-177.00f32,113.00f32,-155.00f32,117.00f32,-153.00f32,143.00f32,-133.00f32,147.00f32,-127.00f32,149.00f32,-123.00f32,161.00f32,-93.00f32,175.00f32,-1.00f32,175.00f32,3.00f32,165.00f32,23.00f32,163.00f32,25.00f32,133.00f32,43.00f32,129.00f32,45.00f32,81.00f32,57.00f32,29.00f32,61.00f32,13.00f32,61.00f32,-35.00f32,59.00f32,-89.00f32,47.00f32,-125.00f32,29.00f32,-129.00f32,25.00f32,-141.00f32,5.00f32,-161.00f32,-77.00f32],
&[-161.00f32,-91.00f32,-159.00f32,-101.00f32,-157.00f32,-107.00f32,-153.00f32,-117.00f32,-149.00f32,-123.00f32,-135.00f32,-139.00f32,-127.00f32,-147.00f32,-123.00f32,-149.00f32,-67.00f32,-175.00f32,-51.00f32,-181.00f32,-43.00f32,-183.00f32,-25.00f32,-185.00f32,25.00f32,-185.00f32,43.00f32,-183.00f32,51.00f32,-181.00f32,67.00f32,-175.00f32,113.00f32,-155.00f32,117.00f32,-153.00f32,143.00f32,-133.00f32,147.00f32,-127.00f32,149.00f32,-123.00f32,161.00f32,-93.00f32,175.00f32,-1.00f32,175.00f32,3.00f32,165.00f32,23.00f32,163.00f32,25.00f32,133.00f32,43.00f32,129.00f32,45.00f32,81.00f32,57.00f32,29.00f32,61.00f32,13.00f32,61.00f32,-35.00f32,59.00f32,-89.00f32,47.00f32,-125.00f32,29.00f32,-129.00f32,25.00f32,-141.00f32,5.00f32,-161.00f32,-77.00f32],
&[-163.00f32,-97.00f32,-159.00f32,-109.00f32,-155.00f32,-117.00f32,-147.00f32,-129.00f32,-133.00f32,-145.00f32,-129.00f32,-149.00f32,-125.00f32,-151.00f32,-69.00f32,-177.00f32,-53.00f32,-183.00f32,-45.00f32,-185.00f32,-15.00f32,-189.00f32,15.00f32,-189.00f32,45.00f32,-185.00f32,53.00f32,-183.00f32,73.00f32,-175.00f32,115.00f32,-157.00f32,139.00f32,-139.00f32,147.00f32,-131.00f32,153.00f32,-119.00f32,163.00f32,-93.00f32,177.00f32,1.00f32,177.00f32,3.00f32,167.00f32,23.00f32,163.00f32,27.00f32,135.00f32,43.00f32,131.00f32,45.00f32,85.00f32,57.00f32,23.00f32,63.00f32,15.00f32,63.00f32,-41.00f32,59.00f32,-91.00f32,47.00f32,-97.00f32,45.00f32,-127.00f32,29.00f32,-131.00f32,25.00f32,-143.00f32,5.00f32,-163.00f32,-73.00f32],
&[-107.00f32,-109.00f32,-105.00f32,-115.00f32,-103.00f32,-119.00f32,-99.00f32,-125.00f32,-93.00f32,-133.00f32,-83.00f32,-143.00f32,-71.00f32,-153.00f32,-67.00f32,-155.00f32,-43.00f32,-163.00f32,-13.00f32,-167.00f32,15.00f32,-167.00f32,43.00f32,-163.00f32,67.00f32,-155.00f32,71.00f32,-153.00f32,87.00f32,-139.00f32,91.00f32,-135.00f32,103.00f32,-119.00f32,105.00f32,-115.00f32,107.00f32,-109.00f32,113.00f32,-1.00f32,113.00f32,3.00f32,111.00f32,9.00f32,109.00f32,13.00f32,105.00f32,17.00f32,97.00f32,23.00f32,93.00f32,25.00f32,75.00f32,31.00f32,61.00f32,35.00f32,43.00f32,37.00f32,19.00f32,39.00f32,15.00f32,39.00f32,-9.00f32,37.00f32,-27.00f32,35.00f32,-45.00f32,31.00f32,-53.00f32,29.00f32,-59.00f32,27.00f32,-81.00f32,19.00f32,-101.00f32,-1.00f32,-107.00f32,-83.00f32],
&[-163.00f32,-95.00f32,-159.00f32,-107.00f32,-155.00f32,-117.00f32,-151.00f32,-123.00f32,-137.00f32,-139.00f32,-125.00f32,-151.00f32,-85.00f32,-175.00f32,-73.00f32,-181.00f32,-65.00f32,-183.00f32,-43.00f32,-183.00f32,59.00f32,-181.00f32,87.00f32,-175.00f32,143.00f32,-135.00f32,147.00f32,-131.00f32,153.00f32,-119.00f32,163.00f32,-93.00f32,177.00f32,-1.00f32,177.00f32,3.00f32,167.00f32,23.00f32,163.00f32,27.00f32,135.00f32,43.00f32,131.00f32,45.00f32,85.00f32,57.00f32,25.00f32,63.00f32,17.00f32,63.00f32,-41.00f32,59.00f32,-91.00f32,47.00f32,-127.00f32,29.00f32,-131.00f32,25.00f32,-143.00f32,5.00f32,-163.00f32,-75.00f32],
&[-127.00f32,-89.00f32,-115.00f32,-119.00f32,-111.00f32,-127.00f32,-107.00f32,-133.00f32,-105.00f32,-135.00f32,-85.00f32,-149.00f32,-81.00f32,-151.00f32,-49.00f32,-161.00f32,-13.00f32,-165.00f32,-7.00f32,-165.00f32,33.00f32,-163.00f32,63.00f32,-157.00f32,69.00f32,-155.00f32,91.00f32,-145.00f32,95.00f32,-143.00f32,99.00f32,-139.00f32,113.00f32,-123.00f32,121.00f32,-107.00f32,127.00f32,-89.00f32,137.00f32,1.00f32,129.00f32,19.00f32,105.00f32,33.00f32,99.00f32,35.00f32,69.00f32,43.00f32,27.00f32,47.00f32,15.00f32,47.00f32,-23.00f32,45.00f32,-57.00f32,37.00f32,-63.00f32,35.00f32,-87.00f32,23.00f32,-91.00f32,19.00f32,-101.00f32,5.00f32,-127.00f32,-81.00f32],
&[-111.00f32,-81.00f32,-109.00f32,-87.00f32,-103.00f32,-99.00f32,-87.00f32,-117.00f32,-75.00f32,-129.00f32,-69.00f32,-133.00f32,-53.00f32,-141.00f32,-37.00f32,-145.00f32,-27.00f32,-147.00f32,25.00f32,-147.00f32,37.00f32,-145.00f32,51.00f32,-141.00f32,57.00f32,-139.00f32,61.00f32,-137.00f32,71.00f32,-131.00f32,77.00f32,-127.00f32,87.00f32,-117.00f32,103.00f32,-99.00f32,109.00f32,-87.00f32,111.00f32,-81.00f32,115.00f32,1.00f32,115.00f32,3.00f32,109.00f32,15.00f32,107.00f32,17.00f32,87.00f32,29.00f32,55.00f32,37.00f32,25.00f32,39.00f32,5.00f32,39.00f32,-25.00f32,37.00f32,-57.00f32,29.00f32,-77.00f32,17.00f32,-91.00f32,5.00f32,-95.00f32,1.00f32,-97.00f32,-7.00f32,-111.00f32,-75.00f32],
&[-153.00f32,-69.00f32,-137.00f32,-103.00f32,-135.00f32,-107.00f32,-127.00f32,-115.00f32,-105.00f32,-129.00f32,-101.00f32,-131.00f32,-59.00f32,-145.00f32,-29.00f32,-151.00f32,5.00f32,-153.00f32,15.00f32,-153.00f32,51.00f32,-147.00f32,89.00f32,-135.00f32,119.00f32,-121.00f32,123.00f32,-119.00f32,139.00f32,-99.00f32,143.00f32,-91.00f32,153.00f32,-69.00f32,157.00f32,-1.00f32,157.00f32,3.00f32,149.00f32,21.00f32,119.00f32,39.00f32,75.00f32,51.00f32,27.00f32,55.00f32,11.00f32,55.00f32,-41.00f32,51.00f32,-81.00f32,41.00f32,-87.00f32,39.00f32,-117.00f32,23.00f32,-127.00f32,3.00f32,-151.00f32,-57.00f32,-153.00f32,-63.00f32],
&[-173.00f32,-81.00f32,-171.00f32,-85.00f32,-151.00f32,-115.00f32,-141.00f32,-123.00f32,-127.00f32,-133.00f32,-63.00f32,-159.00f32,-57.00f32,-161.00f32,-41.00f32,-165.00f32,-31.00f32,-167.00f32,-9.00f32,-169.00f32,7.00f32,-169.00f32,31.00f32,-167.00f32,41.00f32,-165.00f32,55.00f32,-161.00f32,67.00f32,-157.00f32,101.00f32,-143.00f32,129.00f32,-131.00f32,133.00f32,-129.00f32,139.00f32,-125.00f32,153.00f32,-111.00f32,167.00f32,-93.00f32,173.00f32,-69.00f32,179.00f32,7.00f32,169.00f32,21.00f32,161.00f32,31.00f32,137.00f32,43.00f32,123.00f32,49.00f32,115.00f32,51.00f32,87.00f32,57.00f32,67.00f32,61.00f32,27.00f32,63.00f32,-7.00f32,63.00f32,-47.00f32,59.00f32,-61.00f32,57.00f32,-109.00f32,43.00f32,-113.00f32,41.00f32,-135.00f32,27.00f32,-143.00f32,19.00f32,-167.00f32,-47.00f32,-173.00f32,-67.00f32],
&[-95.00f32,-23.00f32,-81.00f32,-69.00f32,-79.00f32,-75.00f32,-75.00f32,-85.00f32,-57.00f32,-109.00f32,-51.00f32,-113.00f32,-39.00f32,-119.00f32,-33.00f32,-121.00f32,-25.00f32,-123.00f32,-7.00f32,-125.00f32,7.00f32,-125.00f32,23.00f32,-123.00f32,31.00f32,-121.00f32,43.00f32,-117.00f32,53.00f32,-111.00f32,61.00f32,-103.00f32,73.00f32,-87.00f32,79.00f32,-75.00f32,81.00f32,-69.00f32,95.00f32,-23.00f32,95.00f32,-5.00f32,89.00f32,7.00f32,81.00f32,15.00f32,75.00f32,19.00f32,65.00f32,23.00f32,53.00f32,27.00f32,27.00f32,31.00f32,-21.00f32,31.00f32,-47.00f32,27.00f32,-69.00f32,19.00f32,-77.00f32,15.00f32,-91.00f32,3.00f32,-95.00f32,-5.00f32],
&[-101.00f32,-25.00f32,-91.00f32,-95.00f32,-89.00f32,-101.00f32,-85.00f32,-109.00f32,-81.00f32,-115.00f32,-49.00f32,-159.00f32,-45.00f32,-163.00f32,-33.00f32,-169.00f32,-21.00f32,-173.00f32,-1.00f32,-175.00f32,3.00f32,-175.00f32,19.00f32,-173.00f32,35.00f32,-169.00f32,45.00f32,-163.00f32,49.00f32,-159.00f32,81.00f32,-115.00f32,91.00f32,-95.00f32,101.00f32,-25.00f32,101.00f32,-3.00f32,99.00f32,3.00f32,95.00f32,11.00f32,91.00f32,17.00f32,79.00f32,23.00f32,67.00f32,27.00f32,53.00f32,31.00f32,41.00f32,33.00f32,13.00f32,35.00f32,1.00f32,35.00f32,-27.00f32,33.00f32,-51.00f32,29.00f32,-57.00f32,27.00f32,-73.00f32,21.00f32,-85.00f32,15.00f32,-99.00f32,1.00f32,-101.00f32,-3.00f32],
&[-167.00f32,-93.00f32,-165.00f32,-103.00f32,-163.00f32,-109.00f32,-157.00f32,-121.00f32,-153.00f32,-127.00f32,-141.00f32,-141.00f32,-129.00f32,-153.00f32,-65.00f32,-183.00f32,-43.00f32,-189.00f32,-35.00f32,-191.00f32,-13.00f32,-193.00f32,11.00f32,-193.00f32,33.00f32,-191.00f32,59.00f32,-185.00f32,65.00f32,-183.00f32,119.00f32,-159.00f32,145.00f32,-139.00f32,149.00f32,-135.00f32,153.00f32,-129.00f32,165.00f32,-99.00f32,167.00f32,-93.00f32,183.00f32,-1.00f32,183.00f32,3.00f32,171.00f32,27.00f32,139.00f32,45.00f32,135.00f32,47.00f32,89.00f32,59.00f32,27.00f32,65.00f32,15.00f32,65.00f32,-43.00f32,61.00f32,-93.00f32,49.00f32,-99.00f32,47.00f32,-133.00f32,29.00f32,-135.00f32,27.00f32,-147.00f32,7.00f32,-149.00f32,3.00f32,-167.00f32,-77.00f32],
&[-203.00f32,-85.00f32,-195.00f32,-113.00f32,-185.00f32,-135.00f32,-179.00f32,-147.00f32,-159.00f32,-171.00f32,-157.00f32,-173.00f32,-113.00f32,-193.00f32,-53.00f32,-205.00f32,15.00f32,-207.00f32,21.00f32,-207.00f32,87.00f32,-199.00f32,139.00f32,-183.00f32,169.00f32,-161.00f32,173.00f32,-157.00f32,177.00f32,-151.00f32,189.00f32,-125.00f32,193.00f32,-113.00f32,203.00f32,-71.00f32,209.00f32,-3.00f32,209.00f32,3.00f32,199.00f32,27.00f32,195.00f32,31.00f32,161.00f32,51.00f32,157.00f32,53.00f32,103.00f32,67.00f32,95.00f32,69.00f32,29.00f32,75.00f32,21.00f32,75.00f32,-45.00f32,71.00f32,-71.00f32,67.00f32,-109.00f32,57.00f32,-129.00f32,51.00f32,-165.00f32,29.00f32,-167.00f32,27.00f32,-179.00f32,-1.00f32,-193.00f32,-41.00f32,-201.00f32,-65.00f32,-203.00f32,-83.00f32],
&[-171.00f32,-83.00f32,-169.00f32,-93.00f32,-165.00f32,-105.00f32,-159.00f32,-117.00f32,-155.00f32,-123.00f32,-143.00f32,-137.00f32,-131.00f32,-149.00f32,-127.00f32,-151.00f32,-69.00f32,-177.00f32,-63.00f32,-179.00f32,-39.00f32,-185.00f32,-17.00f32,-187.00f32,13.00f32,-187.00f32,37.00f32,-185.00f32,55.00f32,-181.00f32,67.00f32,-177.00f32,115.00f32,-157.00f32,119.00f32,-155.00f32,149.00f32,-133.00f32,155.00f32,-125.00f32,171.00f32,-85.00f32,185.00f32,-1.00f32,185.00f32,3.00f32,175.00f32,25.00f32,173.00f32,27.00f32,141.00f32,45.00f32,137.00f32,47.00f32,85.00f32,61.00f32,31.00f32,65.00f32,11.00f32,65.00f32,-49.00f32,61.00f32,-91.00f32,51.00f32,-99.00f32,49.00f32,-103.00f32,47.00f32,-137.00f32,29.00f32,-139.00f32,27.00f32,-151.00f32,7.00f32,-171.00f32,-71.00f32]
];
const TOP: [f32;15]=[-187.00f32,-187.00f32,-185.00f32,-189.00f32,-167.00f32,-183.00f32,-165.00f32,-147.00f32,-153.00f32,-169.00f32,-125.00f32,-175.00f32,-193.00f32,-207.00f32,-187.00f32];

// Adjacent dense hull samples share a small bounding rectangle. These bounds
// reject only blocks in which the historical strict pp < r² test cannot
// succeed. They are NOT an approximation of the contour or the root position.
const BLOCK_POINTS:usize=16;
#[derive(Clone,Copy)]
struct PointBlock{x0:f64,x1:f64,y0:f64,y1:f64,min_q2:f64}
impl PointBlock{
 fn new(points:&[(f32,f32)])->Option<Self>{
  let mut q=Self{x0:f64::INFINITY,x1:f64::NEG_INFINITY,y0:f64::INFINITY,y1:f64::NEG_INFINITY,min_q2:f64::INFINITY};
  for &(x,y) in points{
   let(x,y)=(f64::from(x),f64::from(y));
   if !x.is_finite()||!y.is_finite(){return None;}
   q.x0=q.x0.min(x);q.x1=q.x1.max(x);q.y0=q.y0.min(y);q.y1=q.y1.max(y);
   q.min_q2=q.min_q2.min(x*x+y*y);
  }
  (!points.is_empty()).then_some(q)
 }
 #[inline]
 fn rejects(self,ux:f64,uy:f64,r2:f64)->bool{
  let(x0,x1)=if ux<0.{(self.x1,self.x0)}else{(self.x0,self.x1)};
  let(y0,y1)=if uy<0.{(self.y1,self.y0)}else{(self.y0,self.y1)};
  // Multiplication/addition in the SAME order as the original point test.
  // For finite values IEEE round-to-nearest operations are monotone, thus
  // b0 <= ux*qx + uy*qy <= b1; squaring at the farther endpoint bounds b².
  // min_q2 is the minimum *actually evaluated* rounded qx²+qy². Monotone
  // subtraction gives min_q2-max_b² <= each original rounded pp, including
  // values exactly at r². No unit-vector assumption, epsilon, FMA or reordering.
  let b0=ux*x0+uy*y0;let b1=ux*x1+uy*y1;
  let max_b2=(b0*b0).max(b1*b1);
  b0.is_finite()&&b1.is_finite()&&max_b2.is_finite()&&self.min_q2-max_b2>=r2
 }
}
#[cfg(test)]
fn point_blocks<const N:usize>(edge:&[(f32,f32)])->Vec<Option<PointBlock>>{
 edge.chunks(N).map(PointBlock::new).collect()
}
#[derive(Default)] pub(super) struct Envelope { coat: Option<u8>, scale: f64, edge: Vec<(f32,f32)>, top: f32, footprint: Option<Footprint>, blocks: Vec<Option<PointBlock>> }
impl Envelope {
 pub(super) fn update(&mut self,coat:u8,scale:f64){
  if self.coat==Some(coat)&&(self.scale-scale).abs()<=1e-9{return}
  self.coat=Some(coat);self.scale=scale;self.edge.clear();self.footprint=None;self.blocks.clear();
  let Some(points)=HULLS.get(coat as usize) else{return};
  self.top=((TOP[coat as usize]-4.0) as f64*scale)as f32;
  let count=points.len()/2;
  for i in 0..count {let j=(i+1)%count;let (x0,y0)=(points[2*i],points[2*i+1]);let(dx,dy)=(points[2*j]-x0,points[2*j+1]-y0);let len=dx.hypot(dy)as f64;let steps=(len.ceil()as i32).max(1);for k in 0..steps{let t=k as f32/steps as f32;let(px,py)=(x0+dx*t,y0+dy*t);let r=px.hypot(py)as f64;let grow=if r>1e-3{((r+4.)/r)as f32}else{1.};let q=(px*grow*scale as f32,py*grow*scale as f32);self.edge.push(q);if let Some(f)=&mut self.footprint{f.include(q.0,q.1);}else{self.footprint=Some(Footprint::from_point(q.0,q.1));}}}
  self.blocks.extend(self.edge.chunks(BLOCK_POINTS).map(PointBlock::new));
 }
 pub(super) fn place(&self,p:(f64,f64),a:(f64,f64),radius:f64,min_top:f64)->Option<(f64,f64)>{
  self.place_with_blocks::<BLOCK_POINTS>(p,a,radius,min_top,&self.blocks)
 }
 fn place_with_blocks<const N:usize>(&self,p:(f64,f64),a:(f64,f64),radius:f64,min_top:f64,blocks:&[Option<PointBlock>])->Option<(f64,f64)>{
  if self.edge.is_empty(){return None}
  let(px,py)=p;let(mut x,mut y)=a;let(dx,dy)=(x-px,y-py);let len=dx.hypot(dy);let(ux,uy)=if len>1e-6{(dx/len, dy/len)}else{(0.,1.)};let mut lam=len;let r2=radius*radius;
  let finite=ux.is_finite()&&uy.is_finite()&&r2.is_finite();
  // Walk original sample order, even in retained blocks. All invalid or
  // missing bounds use the old scalar path. The original top scan is unchanged.
  for (i,points) in self.edge.chunks(N).enumerate(){
   if finite&&blocks.get(i).and_then(|q|*q).is_some_and(|q|q.rejects(ux,uy,r2)){continue;}
   for &(qx,qy) in points {let(qx,qy)=(qx as f64,qy as f64);let b=ux*qx+uy*qy;let pp=qx*qx+qy*qy-b*b;if pp<r2{lam=lam.max(-b+(r2-pp).sqrt());}}
  }
  x=px+ux*lam;y=py+uy*lam;
  if y+(self.top as f64)<min_top{y=min_top-self.top as f64;let sy=y-py;let side=if x-px>=0.{1.}else{-1.};let mut need=(x-px).abs();for &(qx,qy) in &self.edge {let qx=qx as f64;let yy=sy+qy as f64;let rem=r2-yy*yy;if rem>0.{let r=rem.sqrt();need=need.max(if side>0.{-qx+r}else{qx+r});}}x=px+side*need;}
  Some((x,y))
 }
 #[cfg(test)]
 fn place_legacy(&self,p:(f64,f64),a:(f64,f64),radius:f64,min_top:f64)->Option<(f64,f64)>{
  if self.edge.is_empty(){return None}
  let(px,py)=p;let(mut x,mut y)=a;let(dx,dy)=(x-px,y-py);let len=dx.hypot(dy);let(ux,uy)=if len>1e-6{(dx/len, dy/len)}else{(0.,1.)};let mut lam=len;let r2=radius*radius;
  for &(qx,qy) in &self.edge {let(qx,qy)=(qx as f64,qy as f64);let b=ux*qx+uy*qy;let pp=qx*qx+qy*qy-b*b;if pp<r2{lam=lam.max(-b+(r2-pp).sqrt());}}
  x=px+ux*lam;y=py+uy*lam;
  if y+(self.top as f64)<min_top{y=min_top-self.top as f64;let sy=y-py;let side=if x-px>=0.{1.}else{-1.};let mut need=(x-px).abs();for &(qx,qy) in &self.edge {let qx=qx as f64;let yy=sy+qy as f64;let rem=r2-yy*yy;if rem>0.{let r=rem.sqrt();need=need.max(if side>0.{-qx+r}else{qx+r});}}x=px+side*need;}
  Some((x,y))
 }
 pub(super) fn place_bounded(&self,p:(f64,f64),a:(f64,f64),radius:f64,min_top:f64,screen:Screen,prior:Option<(i8,i8)>)->Option<Placement>{
  let legacy=self.place(p,a,radius,min_top)?;
  Some(resolve_bounded(&self.edge,self.footprint?,f64::from(self.top),p,legacy,radius,min_top,screen,prior))
 }
}

#[cfg(test)]
mod bounded_entry_tests{
 use super::*;
 fn sc(left:i32,top:i32,dpi:f64)->Screen{Screen{key:1,left,top,right:left+1920,bottom:top+1080,dpi}}
 fn bits(p:(f64,f64))->(u64,u64){(p.0.to_bits(),p.1.to_bits())}
 fn real_target(p:(f64,f64),screen:Screen,s:f64,angle:f64)->(f64,f64){
  ((p.0-36.*s*angle.sin()).clamp(f64::from(screen.left)+32.*s,f64::from(screen.right)-32.*s),
   (p.1-36.*s*0.42*angle.cos()).clamp(f64::from(screen.top)+80.*s,f64::from(screen.bottom)-12.*s))
 }
 fn check(e:&Envelope,p:(f64,f64),q:Placement,screen:Screen,radius:f64,top:f64){
  assert!(q.fully_visible,"no feasible full-footprint candidate at {p:?}: {q:?}");
  let a=(q.anchor.0.round(),q.anchor.1.round());let f=e.footprint.unwrap();
  assert!(a.0+f.left>=f64::from(screen.left)&&a.0+f.right<=f64::from(screen.right),"horizontal clipping {p:?} {q:?} {f:?}");
  assert!(a.1+f.top>=f64::from(screen.top)&&a.1+f.bottom<=f64::from(screen.bottom),"vertical clipping {p:?} {q:?} {f:?}");
  assert!(a.1+f64::from(e.top)>=top,"top fence {p:?} {q:?}");
  // Original placement is exact in the interior: it computes the clearance
  // before native rounding; its historical <= sqrt(0.5²+0.5²) tolerance is
  // preserved. New fallback positions themselves are integer and guarded.
  let min=e.edge.iter().map(|&(x,y)|(a.0+f64::from(x)-p.0).hypot(a.1+f64::from(y)-p.1)).fold(f64::INFINITY,f64::min);
  assert!(min>=radius-0.707107-1e-8,"cursor clearance {min} at {p:?} {q:?}");
 }
 #[test]
 fn bounded_real_right_edge_counterexample(){
  let screen=sc(0,0,1.);let mut e=Envelope::default();e.update(0,0.39);let p=(1885.,300.);
  let a=real_target(p,screen,0.78,-std::f64::consts::FRAC_PI_4);
  let old=e.place_legacy(p,a,12.5,44.).unwrap();assert_eq!(bits(old),bits(e.place(p,a,12.5,44.).unwrap()));
  assert!(old.0>1920.,"original bug reproduction changed: {old:?}");
  let q=e.place_bounded(p,a,12.5,44.,screen,None).unwrap();
  check(&e,p,q,screen,12.5,44.);
  println!("real black hull counterexample: historical anchor {old:?}; bounded anchor {:?}, full footprint true",q.anchor);
 }
 #[test]
 fn bounded_real_interior_exact_all_coats_sizes_dpis(){
  let mut e=Envelope::default();let mut n=0;
  for coat in 0..15u8{for size in [55u16,78,116]{for dpi in [1.,1.25,1.5,1.75,2.]{
   let screen=Screen{key:1,left:-1920,top:-1080,right:3840,bottom:2160,dpi};
   let s=dpi*f64::from(size)/100.;let p=(950.,590.);e.update(coat,s/2.);
   for k in 0..8{let a=real_target(p,screen,s,f64::from(k)*std::f64::consts::FRAC_PI_4);
    let r=12.*dpi+0.5;let top=f64::from(screen.top)+44.*dpi;let old=e.place_legacy(p,a,r,top).unwrap();assert_eq!(bits(old),bits(e.place(p,a,r,top).unwrap()));
    let q=e.place_bounded(p,a,r,top,screen,Some((-1,1))).unwrap();
    assert_eq!(bits(q.anchor),bits(old),"ordinary anchor changed coat {coat} size {size} dpi {dpi} angle {k}");
    check(&e,p,q,screen,r,top);n+=1;
   }
  }}}
  assert_eq!(n,1800);
  println!("bounded interior {n} bitwise exact historical anchors");
 }
 #[test]
 fn bounded_real_edge_negative_monitor_all_coats_sizes_dpis(){
  let mut e=Envelope::default();let mut n=0;
  for coat in 0..15u8{for size in [55u16,78,116]{for dpi in [1.,1.25,1.5,1.75,2.]{
   let screen=sc(-1920,-1080,dpi);let s=dpi*f64::from(size)/100.;e.update(coat,s/2.);
   let l=f64::from(screen.left);let r=f64::from(screen.right);let t=f64::from(screen.top);let b=f64::from(screen.bottom);
   let pset=[(l+1.,t+1.),(r-2.,t+1.),(l+1.,b-2.),(r-2.,b-2.),(l+20.,t+540.),(r-20.,t+540.),(l+960.,t+20.),(l+960.,b-20.)];
   for p in pset{for k in 0..8{
    let a=real_target(p,screen,s,f64::from(k)*std::f64::consts::FRAC_PI_4);
    let radius=12.*dpi+0.5;let top=t+44.*dpi;
    let old=e.place_legacy(p,a,radius,top).unwrap();assert_eq!(bits(old),bits(e.place(p,a,radius,top).unwrap()));
    let original=resolve_bounded(&e.edge,e.footprint.unwrap(),f64::from(e.top),p,old,radius,top,screen,None);
    let q=e.place_bounded(p,a,radius,top,screen,None).unwrap();assert_eq!(bits(q.anchor),bits(original.anchor));assert_eq!((q.side,q.fully_visible),(original.side,original.fully_visible));
    check(&e,p,q,screen,radius,top);
    let original2=resolve_bounded(&e.edge,e.footprint.unwrap(),f64::from(e.top),p,old,radius,top,screen,Some(original.side));
    let q2=e.place_bounded(p,a,radius,top,screen,Some(q.side)).unwrap();assert_eq!(bits(q2.anchor),bits(original2.anchor));assert_eq!((q2.side,q2.fully_visible),(original2.side,original2.fully_visible));
    check(&e,p,q2,screen,radius,top);n+=1;
   }}
  }}}
  assert_eq!(n,14400);
  println!("bounded edge {n} real hull scenarios with two passes (including negative-origin display)");
 }
}

#[cfg(test)]
mod bounded_block_perf_tests{
 use super::*;
 use std::{hint::black_box,time::Instant};
 type Point=(f64,f64);
 type Query=(Point,Point,f64,f64);
 fn same(a:Option<Point>,b:Option<Point>,context:impl std::fmt::Debug){
  match(a,b){
   (None,None)=>{},
   (Some(a),Some(b))=>{
    // NaN payloads are not promised by Rust across optimizer/codegen choices.
    // Non-NaN values, including signed zero and infinities, must be bit-exact.
    for (v,w) in [(a.0,b.0),(a.1,b.1)]{
     assert!((v.is_nan()&&w.is_nan())||v.to_bits()==w.to_bits(),"first divergence {context:?}: {a:?} != {b:?}, {:#018x} != {:#018x}",v.to_bits(),w.to_bits());
    }
   },_=>panic!("first divergence {context:?}: {a:?} != {b:?}")
  }
 }
 fn all(e:&Envelope,b32:&[Option<PointBlock>],q:Query,context:impl std::fmt::Debug+Copy){
  let(p,a,r,top)=q;let old=e.place_legacy(p,a,r,top);
  same(old,e.place(p,a,r,top),(context,16));same(old,e.place_with_blocks::<32>(p,a,r,top,b32),(context,32));
 }
 fn query(size:u16,dpi:f64,i:usize)->Query{
  let angle=std::f64::consts::TAU*i as f64/64.;
  let s=f64::from(size)*dpi/100.;
  // Most samples are ordinary interior following; every eighth tests actual
  // top-fence adjustment. Perturb the root's lag without changing the old math.
  let p=if i%8==0{(970.,44.*dpi-1.)}else{(970.,590.)};
  let d=(36.+((i%5) as f64)*12.)*s;
  let a=(p.0-d*angle.sin(),p.1-d*0.42*angle.cos());
  (p,a,12.*dpi+0.5,44.*dpi)
 }
 #[test]
 fn bounded_block_oracle_all_coats_sizes_dpi_directions(){
  let mut n=0;let mut e=Envelope::default();
  for coat in 0..15u8{for size in [55,78,116]{for dpi in [1.,1.25,1.5,1.75,2.]{
   e.update(coat,f64::from(size)*dpi/200.);
   let b32=point_blocks::<32>(&e.edge);
   for i in 0..64{
    let q=query(size,dpi,i);
    all(&e,&b32,q,(coat,size,dpi,i,"normal"));
    all(&e,&b32,(q.0,q.0,q.2,q.3),(coat,size,dpi,i,"zero root displacement"));
    all(&e,&b32,(q.0,q.1,f64::from_bits(1),q.3),(coat,size,dpi,i,"subnormal radius"));
    n+=3;
   }
  }}}
  assert_eq!(n,43_200);println!("block oracle: {n} exact queries each for both block sizes (15 coats x 3 sizes x 5 DPI x 64 directions x 3 variants)");
 }
 #[test]
 fn bounded_block_float_boundary_and_impossible_fit(){
  let mut n=0;let mut e=Envelope::default();
  // Include exactly r² (strict inequality), both adjacent representable
  // radii, sign-zero direction/product, tiny radii, NaN/Inf and finite extremes.
  let mut pts=vec![(0.0f32,12.5f32);16];
  pts.extend([(0.,-12.5);16]);pts.extend([(-0.,-0.);16]);
  pts.extend([(f32::MAX,-f32::MAX);16]);pts.extend([(f32::INFINITY,0.);16]);pts.extend([(f32::NAN,1.);16]);
  e.edge=pts;e.top=-12.5;e.footprint=Some(Footprint::from_frame(-16,-16,32,32).unwrap());e.blocks=point_blocks::<BLOCK_POINTS>(&e.edge);
  let b32=point_blocks::<32>(&e.edge);
  let r=12.5f64;
  for radius in [0.,-0.,f64::from_bits(1),r,f64::from_bits(r.to_bits()-1),f64::from_bits(r.to_bits()+1),-r,f64::MAX,f64::INFINITY,f64::NAN]{
   for p in [(0.,0.),(-0.,0.),(1e300,-1e300),(f64::NAN,0.),(f64::INFINITY,0.)]{
    for a in [(0.,0.),(1.,0.),(-1.,0.),(0.,1.),(0.,-1.),(1e-6,0.),(-1e-6,0.),(1e-300,0.),(f64::MAX,-f64::MAX),(f64::NAN,-0.),(f64::NEG_INFINITY,0.)]{
     for top in [-1e6,44.,f64::NEG_INFINITY,f64::INFINITY,f64::NAN]{
      all(&e,&b32,(p,a,radius,top),(p,a,radius,top));n+=1;
     }
    }
   }
  }
  // Genuine finite block that is precisely on the strict reject boundary.
  let mut only=Envelope::default();only.edge=vec![(0.,12.5);16];only.blocks=point_blocks::<BLOCK_POINTS>(&only.edge);
  let b32=point_blocks::<32>(&only.edge);
  for radius in [f64::from_bits(r.to_bits()-1),r,f64::from_bits(r.to_bits()+1)]{
   assert_eq!(only.blocks[0].unwrap().rejects(1.,0.,radius*radius),radius<=r);
   all(&only,&b32,((0.,0.),(2.,0.),radius,-1e6),("strict radius",radius));n+=1;
  }
  e=Envelope::default();e.update(0,0.39);
  let sc=Screen{key:1,left:-8,top:-8,right:8,bottom:8,dpi:1.};
  let p=(0.,0.);let a=(1.,-1.);let old=e.place_legacy(p,a,12.5,36.).unwrap();
  let expected=resolve_bounded(&e.edge,e.footprint.unwrap(),f64::from(e.top),p,old,12.5,36.,sc,Some((1,-1)));
  let found=e.place_bounded(p,a,12.5,36.,sc,Some((1,-1))).unwrap();
  assert!(!found.fully_visible);assert_eq!((found.fully_visible,found.side),(expected.fully_visible,expected.side));
  same(Some(expected.anchor),Some(found.anchor),"no-fit fallback");
  println!("block oracle: {n} deterministic floating edge / invalid input queries; no-fit fallback exact; NaN compared as NaN class (not payload), all finite values and infinities by bits");
 }
 struct Case{e:Envelope,b32:Vec<Option<PointBlock>>,q:Vec<Query>}
 #[inline(never)]
 fn timed(which:u8,cases:&[Case])->(f64,u64){
  let t=Instant::now();let mut digest=0u64;let mut n=0;
  for c in black_box(cases){
   for &q in &c.q{
    let(p,a,r,top)=black_box(q);
    let v=match which{0=>c.e.place_legacy(p,a,r,top),1=>c.e.place(p,a,r,top),_=>c.e.place_with_blocks::<32>(p,a,r,top,&c.b32)}.unwrap();
    let v=black_box(v);
    digest=digest.rotate_left(5)^v.0.to_bits();digest=digest.rotate_left(7)^v.1.to_bits();n+=1;
   }
  }
  (t.elapsed().as_secs_f64()*1e9/f64::from(n),black_box(digest))
 }
 #[test]
 fn bounded_block_microbenchmark(){
  let mut cases=Vec::new();let mut points=0usize;let mut c16=0usize;let mut c32=0usize;let(mut b16bytes,mut b32bytes)=(0usize,0usize);
  for coat in 0..15u8{for size in [55,78,116]{for dpi in [1.,1.25,1.5,1.75,2.]{
   let mut e=Envelope::default();e.update(coat,f64::from(size)*dpi/200.);
   let b32=point_blocks::<32>(&e.edge);let q=(0..64).map(|i|query(size,dpi,i)).collect::<Vec<_>>();
   points+=e.edge.len();c16+=e.blocks.len();c32+=b32.len();b16bytes+=e.blocks.capacity()*std::mem::size_of::<Option<PointBlock>>();b32bytes+=b32.capacity()*std::mem::size_of::<Option<PointBlock>>();
   if coat==0&&size==78&&dpi==1.{println!("black78 native block16 len {} cap {} bytes {}, block32 len {} cap {} bytes {}",e.blocks.len(),e.blocks.capacity(),e.blocks.capacity()*std::mem::size_of::<Option<PointBlock>>(),b32.len(),b32.capacity(),b32.capacity()*std::mem::size_of::<Option<PointBlock>>());}
   cases.push(Case{e,b32,q});
  }}}
  println!("microbenchmark fixture: {} hulls, 14400 queries, {} dense points, {} block16 and {} block32 records, requested-capacity bytes16={} bytes32={} (fixture total, not normal process use)",cases.len(),points,c16,c32,b16bytes,b32bytes);
  let expected=timed(0,&cases).1;
  for k in [1,2]{assert_eq!(timed(k,&cases).1,expected);}
  for k in [1,2]{
   let mut old=Vec::new();let mut new=Vec::new();
   for round in 0..4{
    let order=if round%2==0{[0,k,k,0]}else{[k,0,0,k]};
    let mut row=Vec::new();
    for which in order{
     let(ms,hash)=timed(which,&cases);assert_eq!(hash,expected);if which==0{old.push(ms)}else{new.push(ms)}
     row.push(format!("{which}:{ms:.2}"));
    }
    println!("placement_abba candidate={} round={} order/ns/query={} digest={expected:016x}",k,round,row.join(","));
   }
   old.sort_by(f64::total_cmp);new.sort_by(f64::total_cmp);
   let a=(old[3]+old[4])/2.;let b=(new[3]+new[4])/2.;
   println!("placement_abba_summary candidate={} old_median_ns={:.3} new_median_ns={:.3} reduction_pct={:.3} samples_old=8 samples_new=8",k,a,b,100.*(a-b)/a);
  }
 }
}
