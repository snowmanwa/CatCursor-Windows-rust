//! Exact analytical Rust port of libook/CatCursor-Windows src/rig/new_cats.h
//! pinned at bd5ee05 (Git blob b32b8fd568327e25aff876c8a27d1fe239158c42).
//! Silver, Devon Rex and Longhair originate in ICLiuLi/CatCursor4Win (MIT).
//! Rasterized coat details are generated from the live skeleton and occlusion
//! fields on every draw, never sampled from stored animal frames.
#![allow(non_snake_case)]
use crate::{draw_sink::{DrawSink,GradStop},rig_engine::*,rig_draw::{makeSampler,Surfel}};
fn ncArgb(rgb:u32)->u32 { 0xff000000|(rgb&0xffffff) }
fn ncRgba(r:i32,g:i32,b:i32,a:f64)->u32 { DrawSink::rgba(r as f64,g as f64,b as f64,a) }
fn c01(x:f64)->f64 {clamp(x,0.,1.)}
fn ncProportions(p:&mut Pose,width:f64,length:f64,legHeight:f64,reach:f64,
                 headPitch:f64,stanceW:f64,legFL:f64,legFR:f64,legBL:f64,legBR:f64) {
 let original=*p;
 macro_rules! scale_joint { ($joint:expr)=>{{let j=&mut $joint;j.x*=width;j.z*=length;j.y+=legHeight*c01((j.y-9.)/20.);}}; }
 scale_joint!(p.pelvis);scale_joint!(p.chest);scale_joint!(p.head);
 let upright=c01((original.pelvis.y.min(original.chest.y)-18.)/9.);
 for (leg,dz) in [(&mut p.legFL,legFL),(&mut p.legFR,legFR),(&mut p.legBL,legBL),(&mut p.legBR,legBR)] {
  leg.x*=width;leg.y*=reach;leg.z*=length;leg.x*=1.+(stanceW-1.)*upright;leg.z+=dz*upright;
 }
 p.head.pitch+=headPitch;
}
#[derive(Clone,Copy)]
struct NCEarConfig {baseX:f64,tipX:f64,baseY:f64,height:f64,width:f64,roundness:f64,inner:f64,sweep:f64,cup:f64}
fn ncEars(C:&NCEarConfig,side:f64,pose:&Ear)->Vec<HookEar>{
 let count=17;
 let mut out=Vec::with_capacity(count);
 let spread=pose.splay;let pitch=pose.pitch;
 for i in 0..count {
  let u=i as f64/(count-1) as f64;
  let x=C.tipX+(C.baseX-C.tipX)*u-C.sweep*(PI*u).sin();
  let length=C.height*(1.-u);
  out.push(HookEar{
   x:side*(x+length*spread.sin()),
   y:C.baseY+length*spread.cos()*pitch.cos(),
   z:-2.+length*pitch.sin()+C.inner*(1.-u)+C.cup*(PI*u).sin(),
   hw:C.roundness+C.width*(PI*u*0.72).sin(),
   hh:1.5f64.max(C.height/15.)+u*0.4,
   th:1.4+u*3.6,a:pitch,b:side*spread
  });
 }
 out
}
fn ncShading(E:&RigEngine,g:&mut DrawSink,colors:&[(f64,u32)]){
 let sk=&E.sk;
 let upper=project(sk.spine+sk.back*21.);let lower=project(sk.spine+sk.back*(-20.));
 if (upper.x-lower.x).hypot(upper.y-lower.y)<1. {return;}
 let stops:Vec<GradStop>=colors.iter().map(|&(t,argb)|GradStop{t,argb}).collect();
 let a=g.st.alpha;g.st.alpha=1.;
 g.fillRectLinear(-260.,-260.,520.,520.,upper.x,upper.y,lower.x,lower.y,&stops);
 g.st.alpha=a;
}
fn ncCheekLight(E:&RigEngine,g:&mut DrawSink,color:u32,er:i32,eg:i32,eb:i32){
 let sk=&E.sk;let brow=project(sk.hp(0.,16.,9.));let cheek=project(sk.hp(0.,-10.,14.));
 let radius=7.0f64.max((cheek.x-brow.x).hypot(cheek.y-brow.y));
 let stops=[GradStop{t:0.,argb:color},GradStop{t:1.,argb:ncRgba(er,eg,eb,0.)}];
 let a=g.st.alpha;
 g.fillRectRadial(cheek.x-radius,cheek.y-radius,2.*radius,2.*radius,cheek.x,cheek.y,0.,radius,&stops);
 g.st.alpha=a;
}
fn ncShadeLegs(E:&RigEngine,g:&mut DrawSink,cr:u32,cg:u32,cb:u32,strength:f64) {
 let sk=&E.sk;let legs=[&sk.legFL,&sk.legFR,&sk.legBL,&sk.legBR];
 #[derive(Clone,Copy,Default)] struct Foot {mask:u32,hip:Proj,foot:Proj,toe:Proj,dx:f64,dy:f64,inv:f64,shadow:f64}
 let mut feet=[Foot::default();4];
 let (mut minX,mut maxX,mut minY,mut maxY)=(1e9f64,-1e9f64,1e9f64,-1e9f64);
 for i in 0..4 {
  let f=&mut feet[i];f.mask=1<<(i+1);
  f.hip=project(legs[i].hip);f.foot=project(legs[i].foot);f.toe=project(legs[i].toe);
  f.dx=f.foot.x-f.hip.x;f.dy=f.foot.y-f.hip.y;f.inv=1./1.0f64.max(f.dx*f.dx+f.dy*f.dy);
  minX=minX.min(f.hip.x).min(f.toe.x).min(f.foot.x);maxX=maxX.max(f.hip.x).max(f.toe.x).max(f.foot.x);
  minY=minY.min(f.hip.y).min(f.foot.y);maxY=maxY.max(f.hip.y).max(f.foot.y);
 }
 let x0=(minX-16.).floor() as i32;let y0=(minY-10.).floor() as i32;
 let w=(maxX+16.).ceil() as i32-x0;let h=(maxY+10.).ceil() as i32-y0;
 if w<=0||h<=0||w>1024||h>1024{return;}
 let nearFront=feet[0].foot.depth.max(feet[1].foot.depth);let nearBack=feet[2].foot.depth.max(feet[3].foot.depth);
 for f in &mut feet {let nearD=if f.mask<8{nearFront}else{nearBack};f.shadow=strength*ss(nearD-f.foot.depth,2.,14.);}
 let W=(2*w) as usize;let H=(2*h) as usize;let mut alpha=vec![0u8;W*H];
 let mut row_surfaces=Vec::with_capacity(E.Z);
 for row in 0..H {
  let py=y0 as f64+(row as f64+0.5)/2.;E.hq_leg_row(py,&mut row_surfaces);
  for col in 0..W {
  let px=x0 as f64+(col as f64+0.5)/2.;
  let depths=E.hq_leg_groups(px,&row_surfaces);
  let mut closest=depths[0];let mut behind=-1e9;let mut covering=None;
  for i in 0..4{let depth=depths[i+1];if depth>closest{behind=closest;closest=depth;covering=Some(i);}else if depth>behind{behind=depth;}}
  let Some(i)=covering else{continue;};let f=&feet[i];
  let along=((px-f.hip.x)*f.dx+(py-f.hip.y)*f.dy)*f.inv;
  let visibility=ss(closest-behind,0.,7.);let shadow=ss(along,0.08,0.85)*f.shadow*visibility;
  alpha[row*W+col]=(shadow*255.).round() as u8;
 }}
 let mut pixels=vec![0u32;W*H];
 for row in 1..H-1 {for col in 1..W-1{
  let i=row*W+col;let sum=alpha[i] as i32*4+alpha[i-1] as i32+alpha[i+1] as i32+alpha[i-W] as i32+alpha[i+W] as i32;
  let a=(sum as f64/8.).round() as u32;pixels[i]=(a<<24)|(cr<<16)|(cg<<8)|cb;
 }}
 g.drawImageRGBA(&pixels,W as i32,H as i32,x0 as f64,y0 as f64,w as f64,h as f64);
}
/// Original even-odd polygon test factored into reusable row intersections.
fn ncScanlineCrossings(poly:&[(f64,f64)],y:f64,intersections:&mut Vec<f64>){
 intersections.clear();
 let mut j=poly.len()-1;for i in 0..poly.len(){let (xi,yi)=poly[i];let (xj,yj)=poly[j];if (yi>y)!=(yj>y){intersections.push((xj-xi)*(y-yi)/(yj-yi)+xi);}j=i;}
}
fn ncInsideCrossings(x:f64,intersections:&[f64])->bool{
 let mut inside=false;for &hit in intersections{if x<hit{inside=!inside;}}inside
}
fn ncEarLining(E:&RigEngine,g:&mut DrawSink,pose:&Pose,geom:&NCEarConfig,c0:(u32,u32),c1:(u32,u32)){
 let sk=&E.sk;let localX=v3(1.,0.,0.);let localZ=v3(0.,0.,1.);
 for (side,part,pe,colors) in [(1.,7,&pose.earL,c0),(-1.,8,&pose.earR,c1)] {
  let pitch=pe.pitch;let frontNormal=rotAxis(localZ,localX,pitch);
  let nsum=sk.hy*frontNormal.y+sk.hz*frontNormal.z;
  let facing=project(nrm(nsum)).depth;if facing<=0.12{continue;}
  let profile=ncEars(geom,side,pe);
  let point=|fraction:f64,width:f64|->Proj {
   let idx=(fraction*(profile.len()-1) as f64).round() as usize;let e=profile[idx];
   let offset=rotAxis(v3(width*e.hw,0.,0.)+frontNormal*(e.th*0.66),localZ,e.b);
   project(sk.hp(e.x+offset.x,e.y+offset.y,e.z+offset.z))
  };
  let tip=point(0.17,0.);let bowl=point(0.68,0.);let left=point(0.50,-0.75);let right=point(0.50,0.75);
  let lowerLeft=point(0.68,-0.70);let lowerRight=point(0.68,0.70);
  let (mut minX,mut maxX,mut minY,mut maxY)=(1e9f64,-1e9f64,1e9f64,-1e9f64);
  for p in [tip,bowl,left,right,lowerLeft,lowerRight] {minX=minX.min(p.x);maxX=maxX.max(p.x);minY=minY.min(p.y);maxY=maxY.max(p.y);}
  let x0=minX.floor() as i32-1;let y0=minY.floor() as i32-1;
  let w=maxX.ceil() as i32+1-x0;let h=maxY.ceil() as i32+1-y0;
  if w<=0||h<=0||w>512||h>512{continue;}
  let flatten=|start:Proj,ctl:Proj,end:Proj,poly:&mut Vec<(f64,f64)>| {
    for k in 1..=16 {let t=k as f64/16.;let u=1.-t;let x=u*u*start.x+2.*u*t*ctl.x+t*t*end.x;let y=u*u*start.y+2.*u*t*ctl.y+t*t*end.y;poly.push((x,y));}
  };
  let mut poly=vec![(tip.x,tip.y)];
  flatten(tip,left,lowerLeft,&mut poly);flatten(lowerLeft,Proj{x:bowl.x,y:bowl.y+1.,depth:0.},lowerRight,&mut poly);flatten(lowerRight,right,tip,&mut poly);
  // Scanline intersections depend only on the subpixel y, not x. Use the
  // exact original half-open edge predicate/expression at each y. Reuse the
  // two row vectors; evaluate parity with the same strict x comparison.
  let mut crossings=[Vec::with_capacity(poly.len()),Vec::with_capacity(poly.len())];
  let gx=tip.x-bowl.x;let gy=tip.y-bowl.y;let gden=gx*gx+gy*gy;
  let W=(2*w) as usize;let H=(2*h) as usize;let opacity=ss(facing,0.12,0.58);
  let mut pixels=vec![0u32;W*H];
  for row in 0..H {
   for (sy,intersections) in crossings.iter_mut().enumerate(){
    let qy=y0 as f64+(row as f64+0.5+(sy as f64-0.5)*0.5)/2.;
    ncScanlineCrossings(&poly,qy,intersections);
   }
   for col in 0..W {
   let px=x0 as f64+(col as f64+0.5)/2.;let py=y0 as f64+(row as f64+0.5)/2.;
   let mut cov=0;
   for intersections in &crossings {for sx in 0..2{
    let qx=x0 as f64+(col as f64+0.5+(sx as f64-0.5)*0.5)/2.;
    if ncInsideCrossings(qx,intersections){cov+=1;}
   }}
   if cov==0{continue;}
   let t=if gden>1e-9{c01(((px-bowl.x)*gx+(py-bowl.y)*gy)/gden)}else{0.};
   let mixc=|shift:u32|{let ca=((colors.0>>shift)&255) as f64;let cb=((colors.1>>shift)&255) as f64;lerp(ca,cb,t).round() as u32};
   let (surface,occluder)=E.hq_split(px,py,part);let vis=opacity*ss(surface-occluder,0.,2.5);let a=cov as f64/4.*vis;
   if a<=0.{continue;}
   pixels[row*W+col]=(((c01(a)*255.).round() as u32)<<24)|(mixc(16)<<16)|(mixc(8)<<8)|mixc(0);
  }}
  g.drawImageRGBA(&pixels,W as i32,H as i32,x0 as f64,y0 as f64,w as f64,h as f64);
 }
}
fn ncForeheadPaint(E:&RigEngine,g:&mut DrawSink){
 let width=26;let height=18;
 struct Cell{pts:[Surfel;4],dark:bool}
 let coord=|x:f64,y:f64|(-2.7+x*5.4/width as f64,-0.38+y*1.91/height as f64);
 let mut cells=Vec::new();
 for row in 0..height{for col in 0..width{
  let(az,el)=coord(col as f64+0.5,row as f64+0.5);
  let irregular=0.06*(el*13.).sin()+0.04*(az*11.).cos();let sq=|v:f64|v*v;
  let darkEye=sq((az-0.61)/0.43)+sq((el-0.25)/0.48)<1.+irregular;
  let darkTemple=sq((az-1.02)/0.65)+sq((el-0.70)/0.68)<1.+irregular;
  let warmCrown=sq((az+0.70)/0.77)+sq((el-0.87)/0.62)<1.+irregular;
  let backCap=el>0.78+0.14*(az*2.).cos()&&az.abs()>1.39;
  let dark=darkEye||darkTemple;if !dark&&!warmCrown&&!backCap{continue;}
  let corners=[[0.,0.],[1.,0.],[1.,1.],[0.,1.]];
  let mut cell=Cell{pts:[Surfel::default();4],dark};let mut ok=true;
  for (k,corner) in corners.iter().enumerate(){
   let (a2,e2)=coord(col as f64+0.5+(corner[0]-0.5)*1.12,row as f64+0.5+(corner[1]-0.5)*1.12);
   let s=makeSampler(E,a2,e2,0.3).sample(0.,0.);if !s.ok{ok=false;break;}cell.pts[k]=s;
  }
  if ok{cells.push(cell);}
 }}
 for wantDark in [false,true]{
  let mut any=false;g.beginPath();
  for cell in &cells{if cell.dark!=wantDark{continue;}any=true;for(k,p) in cell.pts.iter().enumerate(){if k==0{g.moveTo(p.u,p.v);}else{g.lineTo(p.u,p.v);}}g.closePath();}
  if any{g.setFill(ncArgb(if wantDark{0x52454B}else{0xBA9578}));g.fill();}
 }
}
fn ncTailPaint(E:&RigEngine,g:&mut DrawSink){
 let sk=&E.sk;let N=(E.spec.tailN.round() as usize).clamp(1,12);
 let pts:Vec<(Proj,f64)>=(0..=N).map(|i|(project(sk.tail[i]),sk.tr(i as f64))).collect();
 let last=pts.len()-1;let (mut minX,mut minY,mut maxX,mut maxY)=(1e9f64,1e9f64,-1e9f64,-1e9f64);
 for (p,radius) in &pts {minX=minX.min(p.x-radius-1.);minY=minY.min(p.y-radius-1.);maxX=maxX.max(p.x+radius+1.);maxY=maxY.max(p.y+radius+1.);}
 let x0=minX.floor() as i32;let y0=minY.floor() as i32;let w=maxX.ceil() as i32-x0;let h=maxY.ceil() as i32-y0;
 if w<=0||h<=0||w>1024||h>1024{return;}
 // Segment direction and reciprocal squared length depend only on the
 // current skeleton. Precompute with the original f64 expression once.
 let segs:Vec<_>=pts.windows(2).map(|pair|{let(a,ar)=pair[0];let(b,br)=pair[1];let dx=b.x-a.x;let dy=b.y-a.y;let inv=1./0.001f64.max(dx*dx+dy*dy);(a,ar,b,br,dx,dy,inv)}).collect();
 let scale=2;let width=(w*scale) as usize;let height=(h*scale) as usize;let mut pixels=vec![0u32;width*height];
 for y in 0..height {for x in 0..width {
  let px=x0 as f64+(x as f64+0.5)/scale as f64;let py=y0 as f64+(y as f64+0.5)/scale as f64;
  let mut nearest=1e300;let mut distanceAlong=0.;let mut depth=-1e300;
  for (j,&(a,ar,b,br,dx,dy,inv)) in segs.iter().enumerate(){let ax=px-a.x;let ay=py-a.y;
   let t=c01((ax*dx+ay*dy)*inv);let d=(ax-t*dx)*(ax-t*dx)+(ay-t*dy)*(ay-t*dy);let radius=lerp(ar,br,t);
   if d>(radius+1.)*(radius+1.){continue;}let relative=d/(radius*radius);let surface=lerp(a.depth,b.depth,t)+(radius*radius-d).max(0.).sqrt();
   if relative+0.18<nearest||(relative<=nearest+0.18&&surface>depth){nearest=relative;distanceAlong=(j as f64+t)/last as f64;depth=surface;}
  }
  if depth< -1e200||E.hq(px,py,1<<5)>depth+1.25{continue;}
  let dark=(distanceAlong/0.93).min(1.).powf(1.65);
  let r=(192.*(1.-dark)).round() as u32;let gg=(195.*(1.-dark)).round() as u32;let bb=(198.*(1.-dark)).round() as u32;
  let aa=(255.*ss(distanceAlong,0.,0.20)).round() as u32;pixels[y*width+x]=(aa<<24)|(r<<16)|(gg<<8)|bb;
 }}
 g.drawImageRGBA(&pixels,width as i32,height as i32,x0 as f64,y0 as f64,w as f64,h as f64)
}
fn ncNoseFace(E:&RigEngine,g:&mut DrawSink){
 let nose=makeSampler(E,0.,-0.19,0.3);let coords=[[-2.6,0.6],[0.,1.1],[2.6,0.6],[0.,-1.9]];
 let mut pts=[Surfel::default();4];
 for i in 0..4{pts[i]=nose.sample(coords[i][0],coords[i][1]);if !pts[i].ok{return;}}
 if nose.sample(0.,0.).f<0.16{return;}
 g.setFill(ncArgb(E.spec.colors.nose));g.beginPath();for(i,p) in pts.iter().enumerate(){if i==0{g.moveTo(p.u,p.v);}else{g.lineTo(p.u,p.v);}}g.closePath();g.fill();
}
fn ncShortCurls(E:&RigEngine,g:&mut DrawSink){
 let sk=&E.sk;let axis=nrm(sk.chest-sk.pelvis);let up=sk.back;let across=nrm(cross(up,axis));
 g.setStroke(ncRgba(127,90,69,0.24));g.st.cap=1;g.st.lw=0.65;g.beginPath();
 for row in 0..3 {for col in 0..9 {
  let t=(col as f64+0.35+0.27*((row*5+col*3) as f64).sin())/9.;
  let center=qbez(sk.pelvis,sk.mid,sk.chest,t);let a=(row as f64-1.)*0.62+0.19*(col as f64*2.4+row as f64).sin();
  for side in [-1.,1.] {let normal=up*(0.84+a).cos();let n=normal+across*(side*(0.84+a).sin());let p=project(center+n*13.1);
   if E.hq(p.x,p.y,1)>p.depth+2.3{continue;}g.moveTo(p.x-1.4,p.y-0.65);g.quadraticCurveTo(p.x-0.65,p.y+2.5,p.x+1.4,p.y);
  }
 }}
 g.stroke();
}
fn ncShoulderPatch(E:&RigEngine,g:&mut DrawSink,side:f64,t:f64,color:u32,size:f64){
 let sk=&E.sk;let across=nrm(cross(sk.back,sk.chest-sk.pelvis));
 let center=qbez(sk.pelvis,sk.mid,sk.chest,t)+across*(side*8.);let p=project(center+sk.back*9.);
 if E.hq(p.x,p.y,0)>p.depth+10.{return;}
 g.setFill(ncArgb(color));g.beginPath();g.moveTo(p.x-size,p.y-size*0.12);
 g.bezierCurveTo(p.x-size*0.7,p.y-size,p.x+size*0.7,p.y-size*0.82,p.x+size,p.y);
 g.bezierCurveTo(p.x+size*0.8,p.y+size*0.72,p.x-size*0.66,p.y+size*0.82,p.x-size,p.y-size*0.12);g.fill();
}
const SILVER_EAR:NCEarConfig=NCEarConfig{baseX:17.,tipX:20.,baseY:12.,height:18.,width:7.6,roundness:2.2,inner:0.,sweep:0.,cup:0.};
const DEVON_EAR:NCEarConfig=NCEarConfig{baseX:17.4,tipX:29.,baseY:5.8,height:32.,width:10.4,roundness:1.25,inner:2.5,sweep:1.9,cup:2.4};
const LONGHAIR_EAR:NCEarConfig=NCEarConfig{baseX:17.,tipX:19.5,baseY:12.,height:20.,width:7.9,roundness:2.,inner:0.,sweep:0.,cup:0.};
pub struct SilverHooks;pub static SILVER:SilverHooks=SilverHooks;
impl AnimalHooks for SilverHooks{
 fn family(&self)->&'static str{"silver"}fn supports(&self)->u32{HK_FACE|HK_EARS|HK_PAINT|HK_POSE|HK_TAIL_PAINT}
 fn pose(&self,p:&mut Pose,_:&AnimalSpec){ncProportions(p,1.12,1.03,0.3,0.86,0.025,0.86,0.,1.6,-1.,1.5);p.eyes.open*=0.81;}
 fn ears(&self,side:i32,pe:&Ear,_:bool,_:&AnimalSpec)->Option<Vec<HookEar>>{Some(ncEars(&SILVER_EAR,side as f64,pe))}
 fn paint(&self,E:&mut RigEngine,g:&mut DrawSink,pose:&Pose,_:bool)->bool{silver_paint(E,g,pose,true,true)}
 fn tailPaint(&self,E:&mut RigEngine,g:&mut DrawSink,_:&Pose){ncTailPaint(E,g)}
 fn face(&self,E:&mut RigEngine,g:&mut DrawSink,_:&Pose,_:f64,_:bool)->bool{ncNoseFace(E,g);true}
}
pub struct DevonHooks;pub static DEVON:DevonHooks=DevonHooks;
impl AnimalHooks for DevonHooks{
 fn family(&self)->&'static str{"devon"}fn supports(&self)->u32{HK_FACE|HK_EARS|HK_PAINT|HK_POSE|HK_TAIL_SHAPE}
 fn pose(&self,p:&mut Pose,_:&AnimalSpec){
  let original=*p;ncProportions(p,0.93,1.12,8.2,1.2,0.,0.97,0.,1.6,-1.4,0.8);
  let sm1=|t:f64|{let t=c01(t);t*t*(3.-2.*t)};
  let relaxed=sm1((original.pelvis.y.min(original.chest.y)-19.)/6.)*sm1((original.tail.lift-0.29)/0.37);
  p.tail.lift*=1.-relaxed;p.tail.curlUp*=1.-relaxed;p.tail.side*=1.-0.55*relaxed;p.tail.curlSide*=1.-0.65*relaxed;p.devonTailRelaxed=relaxed;
  p.earL.splay+=0.045;p.earR.splay-=0.055;p.earR.pitch+=0.045;
 }
 fn tailShape(&self,sk:&mut Skeleton,p:&Pose,_:&AnimalSpec)->bool{
  let relaxed=p.devonTailRelaxed;if relaxed<=0.{return true;}
  let last=(sk.tailN.round() as usize).clamp(1,12);
  let root=sk.tail[0];let tip=sk.tail[last];let mut dx=tip.x-root.x;let mut dz=tip.z-root.z;let length=dx.hypot(dz);
  if length<1.{return true;}dx/=length;dz/=length;
  for i in 1..=last{
   let t=i as f64/last as f64;let arc=4.*t*(1.-t);
   let x=root.x+dx*t*62.-dz*5.*arc;let z=root.z+dz*t*62.+dx*5.*arc;
   let y=if i==last{root.y}else{(p.root.y+sk.tr(i as f64)).max(root.y-15.*arc)};
   sk.tail[i].x+=(x-sk.tail[i].x)*relaxed;sk.tail[i].z+=(z-sk.tail[i].z)*relaxed;sk.tail[i].y+=(y-sk.tail[i].y)*relaxed;
  }true
 }
 fn ears(&self,side:i32,pe:&Ear,_:bool,_:&AnimalSpec)->Option<Vec<HookEar>>{Some(ncEars(&DEVON_EAR,side as f64,pe))}
 fn paint(&self,E:&mut RigEngine,g:&mut DrawSink,pose:&Pose,_:bool)->bool{devon_paint(E,g,pose,true,true)}
 fn face(&self,E:&mut RigEngine,g:&mut DrawSink,_:&Pose,_:f64,_:bool)->bool{ncNoseFace(E,g);true}
}
pub struct LonghairHooks;pub static LONGHAIR:LonghairHooks=LonghairHooks;
fn longhair_radius(u:f64)->f64{6.7+3.5*(PI*u).sin()-1.8*u}
impl AnimalHooks for LonghairHooks{
 fn family(&self)->&'static str{"longhair"}fn supports(&self)->u32{HK_FACE|HK_EARS|HK_PAINT|HK_POSE|HK_LUMPS|HK_TAIL_RADIUS}
 fn pose(&self,p:&mut Pose,_:&AnimalSpec){ncProportions(p,1.10,1.02,-4.5,0.75,0.032,0.86,0.,1.6,-1.2,1.4);}
 fn ears(&self,side:i32,pe:&Ear,_:bool,_:&AnimalSpec)->Option<Vec<HookEar>>{Some(ncEars(&LONGHAIR_EAR,side as f64,pe))}
 fn tailRadius(&self)->Option<fn(f64)->f64>{Some(longhair_radius)}
 fn lumps(&self,sk:&Skeleton,_:&Pose,_:&AnimalSpec)->Option<Vec<Vec<HookLump>>>{
  let direction=nrm(sk.chest-sk.pelvis);let across=nrm(cross(sk.back,direction));let neck=mix3(sk.chest,sk.neck,0.26);
  let mut tufts=Vec::new();let mut flank=Vec::new();
  for side in [-1.,1.] {for i in 0..4 {
   let mut p=neck+across*(side*(15.5+i as f64*0.83))+sk.back*(4.-i as f64*3.6);p=p+direction*(4.-i as f64*3.5);
   tufts.push(HookLump{px:p.x,py:p.y,pz:p.z,r:8.1-i as f64*0.71,free:false});
  }}
  for side in [-1.,1.] {for i in 0..4{
   let t=0.08+i as f64*0.19;let center=qbez(sk.pelvis,sk.mid,sk.chest,t)+across*(side*(13.6+(i%2) as f64*1.5));let p=center+sk.back*(-7.-(i%2) as f64*1.8);
   flank.push(HookLump{px:p.x,py:p.y,pz:p.z,r:7.6-i as f64*0.5,free:false});
  }}Some(vec![tufts,flank])
 }
 fn paint(&self,E:&mut RigEngine,g:&mut DrawSink,pose:&Pose,_:bool)->bool{longhair_paint(E,g,pose,true,true)}
 fn face(&self,E:&mut RigEngine,g:&mut DrawSink,_:&Pose,_:f64,_:bool)->bool{ncNoseFace(E,g);true}
}

/// Shared native paint implementation, with per-effect selection for the v1
/// optional-capability registry. Normal gameplay enables both effects.
pub(crate) fn ccpack_paint(family:&str,E:&mut RigEngine,g:&mut DrawSink,pose:&Pose,leg:bool,ear:bool)->Option<bool>{
 match family{
  "silver"=>Some(silver_paint(E,g,pose,leg,ear)),
  "devon"=>Some(devon_paint(E,g,pose,leg,ear)),
  "longhair"=>Some(longhair_paint(E,g,pose,leg,ear)),
  _=>None,
 }
}
fn silver_paint(E:&mut RigEngine,g:&mut DrawSink,pose:&Pose,leg:bool,ear:bool)->bool{
  ncShading(E,g,&[(0.,0xFF8C9198),(0.46,0xFFC1C4C7),(0.82,0xFFE6E5E0),(1.,0xFFF1EFE9)]);
  ncCheekLight(E,g,ncRgba(248,245,233,0.88),225,225,221);
  if leg {ncShadeLegs(E,g,125,128,137,0.31); }if ear {ncEarLining(E,g,pose,&SILVER_EAR,(0xFFA49494,0xFFC6B1AD),(0xFFA49494,0xFFC6B1AD)); }true
 }
fn devon_paint(E:&mut RigEngine,g:&mut DrawSink,pose:&Pose,leg:bool,ear:bool)->bool{
  ncShading(E,g,&[(0.,0xFFE1D5C1),(0.56,0xFFF2E9D7),(1.,0xFFFAF1E1)]);
  ncShoulderPatch(E,g,1.,0.26,0x46404A,12.);ncShoulderPatch(E,g,-1.,0.60,0xC28860,9.);
  ncForeheadPaint(E,g);if leg {ncShadeLegs(E,g,175,151,132,0.20); }ncShortCurls(E,g);
  if ear {ncEarLining(E,g,pose,&DEVON_EAR,(0xFFAA7776,0xFFDBADA9),(0xFFB8897C,0xFFE3B7A6)); }true
 }
fn longhair_paint(E:&mut RigEngine,g:&mut DrawSink,pose:&Pose,leg:bool,ear:bool)->bool{
  ncShading(E,g,&[(0.,0xFF535963),(0.5,0xFF69717A),(1.,0xFF838A93)]);
  let sk=&E.sk;let chest=project(sk.chest);let neck=project(sk.neck);
  let stops=[GradStop{t:0.,argb:ncArgb(0x989DA5)},GradStop{t:0.54,argb:ncRgba(139,145,155,0.72)},GradStop{t:1.,argb:ncRgba(139,145,155,0.)}];
  g.fillRectRadialFocal(chest.x-36.,chest.y-36.,72.,72.,chest.x,chest.y-3.,neck.x,neck.y+5.,1.,24.,&stops);
  ncCheekLight(E,g,ncRgba(155,161,169,0.60),225,225,221);if leg {ncShadeLegs(E,g,38,43,52,0.34); }
  if ear {ncEarLining(E,g,pose,&LONGHAIR_EAR,(0xFF706673,0xFF97838B),(0xFF706673,0xFF97838B)); }
  let neckLine=project(mix3(sk.chest,sk.neck,0.4));let nearSide=project(sk.chest+sk.back*(-6.));
  for i in 0..4{let x=neckLine.x+(i as f64-1.5)*5.2;let y=neckLine.y+8.+i as f64*1.2;
   g.st.cap=1;g.setStroke(if i%2!=0{ncRgba(51,56,65,0.27)}else{ncRgba(192,198,204,0.31)});g.st.lw=1.1;g.beginPath();g.moveTo(x-3.,y-4.);
   g.quadraticCurveTo(x,y+2.,nearSide.x+(i as f64-1.5)*5.2,y+7.+(i as f64).sin()*2.);g.stroke();
  }
  g.setStroke(ncRgba(168,175,184,0.27));g.st.lw=1.05;let N=(sk.tailN.round() as usize).clamp(1,12);
  for i in (3..N).step_by(2){let a=project(sk.tail[i-1]);let b=project(sk.tail[i+1]);let center=project(sk.tail[i]);if E.hq(center.x,center.y,1<<5)>center.depth+5.{continue;}
   let dx=b.x-a.x;let dy=b.y-a.y;let length=dx.hypot(dy);if length<3.{continue;}let x=dx/length;let y=dy/length;
   for side in [-1.,1.]{g.beginPath();g.moveTo(center.x-y*side*3.,center.y+x*side*3.);
    g.quadraticCurveTo(center.x+x*2.-y*side*5.,center.y+y*2.+x*side*5.,center.x+x*5.-y*side*5.8,center.y+y*5.+x*side*5.8);g.stroke();}
  }true
 }
#[cfg(test)] mod tests{
 use super::*;use crate::animals_gen::skin_at;
 #[test]fn tail_profiles_and_species_hooks(){let s=skin_at(14).unwrap();let mut p=crate::pose::idleBasePose();LONGHAIR.pose(&mut p,&s.spec);let sk=solveSkeleton(&p,&s.spec,Some(&LONGHAIR));assert_eq!(sk.tr(0.),longhair_radius(0.));assert_eq!(sk.tr(6.),longhair_radius(0.5));assert_eq!(sk.tr(12.),longhair_radius(1.));assert_eq!(LONGHAIR.ears(1,&p.earL,false,&s.spec).unwrap().len(),17);}
}

#[cfg(test)]
mod scanline_tests{
 use super::*;
 #[test]
 fn crossing_cache_matches_original_even_odd_predicate(){
  let polys=[
   vec![(0.,0.),(3.,0.),(3.,2.),(0.,2.),(0.,0.)],
   vec![(0.,0.),(3.,3.),(0.,3.),(3.,0.),(0.,0.)],
   vec![(-0.125,-1.25),(4.875,1.375),(1.125,1.375),(1.125,3.5),(-0.125,-1.25)],
  ];
  for poly in polys{let mut crossings=Vec::new();for row in -32..64{
   let y=row as f64*0.125;ncScanlineCrossings(&poly,y,&mut crossings);
   for col in -32..64{let x=col as f64*0.125;let mut expected=false;let mut j=poly.len()-1;
    for i in 0..poly.len(){let(xi,yi)=poly[i];let(xj,yj)=poly[j];let hit=((yi>y)!=(yj>y))&&(x<(xj-xi)*(y-yi)/(yj-yi)+xi);if hit{expected=!expected;}j=i;}
    assert_eq!(ncInsideCrossings(x,&crossings),expected,"x={x} y={y}");
   }
  }}
 }
}
