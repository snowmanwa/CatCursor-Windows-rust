//! Direct2D 1.0 DC renderer, matching upstream rig_renderer.h and SpriteSupply cropping.
use crate::{draw_sink::DrawSink,render::Frame};
use std::{collections::HashMap,ffi::c_void,mem::{size_of,ManuallyDrop},ptr::null_mut,rc::Rc};
use windows::{core::Interface,Foundation::Numerics::Matrix3x2,Win32::{Foundation::{HANDLE,RECT},Graphics::{Direct2D::{*,Common::*},Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM,Gdi::*}}};
const PI:f64=std::f64::consts::PI;const TAU:f64=std::f64::consts::TAU;
fn e(x:windows::core::Error)->String{x.to_string()}
fn pt(x:f32,y:f32)->D2D_POINT_2F{D2D_POINT_2F{x,y}}
fn rect(x:f32,y:f32,w:f32,h:f32)->D2D_RECT_F{D2D_RECT_F{left:x,top:y,right:x+w,bottom:y+h}}
fn col(argb:u32,a:f32)->D2D1_COLOR_F{D2D1_COLOR_F{r:((argb>>16)&255)as f32/255.,g:((argb>>8)&255)as f32/255.,b:(argb&255)as f32/255.,a}}
fn pixel_format()->D2D1_PIXEL_FORMAT{D2D1_PIXEL_FORMAT{format:DXGI_FORMAT_B8G8R8A8_UNORM,alphaMode:D2D1_ALPHA_MODE_PREMULTIPLIED}}
#[derive(Clone,Copy,Debug)]struct Mat{a:f32,b:f32,c:f32,d:f32,e:f32,f:f32}
impl Default for Mat{fn default()->Self{Self{a:1.,b:0.,c:0.,d:1.,e:0.,f:0.}}}
impl Mat{fn mul(self,n:Self)->Self{let m=self;Self{a:m.a*n.a+m.c*n.b,b:m.b*n.a+m.d*n.b,c:m.a*n.c+m.c*n.d,d:m.b*n.c+m.d*n.d,e:m.a*n.e+m.c*n.f+m.e,f:m.b*n.e+m.d*n.f+m.f}}fn native(self)->Matrix3x2{Matrix3x2{M11:self.a,M12:self.b,M21:self.c,M22:self.d,M31:self.e,M32:self.f}}}
#[derive(Clone,Copy)]struct Seg{kind:u32,v:[f32;6]}
struct GdiSurface{dc:HDC,dib:HBITMAP,old:HGDIOBJ,bits:*mut c_void,w:i32,h:i32}
impl GdiSurface{
 fn new(w:i32,h:i32)->Result<Self,String>{if !(1..=2048).contains(&w)||!(1..=2048).contains(&h){return Err("invalid D2D surface size".into())}unsafe{
  let dc=CreateCompatibleDC(HDC(null_mut()));if dc.0.is_null(){return Err("CreateCompatibleDC failed".into())}
  let mut s=Self{dc,dib:HBITMAP(null_mut()),old:HGDIOBJ(null_mut()),bits:null_mut(),w,h};let mut bi=BITMAPINFO::default();bi.bmiHeader=BITMAPINFOHEADER{biSize:size_of::<BITMAPINFOHEADER>()as u32,biWidth:w,biHeight:-h,biPlanes:1,biBitCount:32,biCompression:BI_RGB.0,..Default::default()};
  s.dib=CreateDIBSection(dc,&bi,DIB_RGB_COLORS,&mut s.bits,HANDLE(null_mut()),0).map_err(e)?;
  if s.bits.is_null(){return Err("null DIB bits".into())}s.old=SelectObject(dc,HGDIOBJ(s.dib.0));if s.old.0.is_null()||s.old.0 as isize==-1{s.old=HGDIOBJ(null_mut());return Err("SelectObject DIB failed".into())}Ok(s)
 }}
 fn pixels(&self)->&[u8]{unsafe{std::slice::from_raw_parts(self.bits.cast(),self.w as usize*self.h as usize*4)}}
}
impl Drop for GdiSurface{fn drop(&mut self){unsafe{if !self.old.0.is_null(){let _=SelectObject(self.dc,self.old);}if !self.dib.0.is_null(){let _=DeleteObject(HGDIOBJ(self.dib.0));}if !self.dc.0.is_null(){let _=DeleteDC(self.dc);}}}}
#[derive(Default,Clone,Copy,Debug)]pub struct DrawMetrics{pub segments:usize,pub ops:usize,pub clips:usize,pub geometry_builds:usize,pub geometry_reuses:usize}
pub struct D2dRenderer{brushes:HashMap<u32,ID2D1SolidColorBrush>,styles:HashMap<(i32,i32),ID2D1StrokeStyle>,layers:Vec<ID2D1Layer>,rt:ID2D1DCRenderTarget,factory:ID2D1Factory,surface:GdiSurface,metrics:DrawMetrics,_thread:std::marker::PhantomData<Rc<()>>}
impl D2dRenderer{
 pub fn new(w:i32,h:i32)->Result<Self,String>{unsafe{let factory:ID2D1Factory=D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED,None).map_err(e)?;let surface=GdiSurface::new(w,h)?;let props=D2D1_RENDER_TARGET_PROPERTIES{pixelFormat:pixel_format(),dpiX:96.,dpiY:96.,..Default::default()};let rt=factory.CreateDCRenderTarget(&props).map_err(e)?;rt.BindDC(surface.dc,&RECT{left:0,top:0,right:w,bottom:h}).map_err(e)?;rt.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);Ok(Self{brushes:HashMap::new(),styles:HashMap::new(),layers:Vec::new(),rt,factory,surface,metrics:DrawMetrics::default(),_thread:std::marker::PhantomData})}}
 pub fn width(&self)->i32{self.surface.w}pub fn height(&self)->i32{self.surface.h}pub fn pixels(&self)->&[u8]{self.surface.pixels()}pub fn metrics(&self)->DrawMetrics{self.metrics}
 fn brush(&mut self,argb:u32,mul:f32)->Result<ID2D1SolidColorBrush,String>{let a=(((argb>>24)&255)as f32/255.*mul*255.).round().clamp(0.,255.)as u32;let key=(a<<24)|(argb&0xffffff);if let Some(v)=self.brushes.get(&key){return Ok(v.clone())}let v=unsafe{self.rt.CreateSolidColorBrush(&col(argb,a as f32/255.),None).map_err(e)?};if self.brushes.len()>=16384{self.brushes.clear()}self.brushes.insert(key,v.clone());Ok(v)}
 fn style(&mut self,cap:i32,join:i32)->Result<ID2D1StrokeStyle,String>{let cap=cap.clamp(0,2);let join=join.clamp(0,2);if let Some(v)=self.styles.get(&(cap,join)){return Ok(v.clone())}let c=match cap{1=>D2D1_CAP_STYLE_ROUND,2=>D2D1_CAP_STYLE_SQUARE,_=>D2D1_CAP_STYLE_FLAT};let j=match join{1=>D2D1_LINE_JOIN_ROUND,2=>D2D1_LINE_JOIN_BEVEL,_=>D2D1_LINE_JOIN_MITER};let p=D2D1_STROKE_STYLE_PROPERTIES{startCap:c,endCap:c,dashCap:c,lineJoin:j,miterLimit:10.,dashStyle:D2D1_DASH_STYLE_SOLID,dashOffset:0.};let v=unsafe{self.factory.CreateStrokeStyle(&p,None).map_err(e)?};self.styles.insert((cap,join),v.clone());Ok(v)}
 fn geometry(&self,path:&[Seg],winding:bool)->Result<ID2D1PathGeometry,String>{unsafe{
  let g=self.factory.CreatePathGeometry().map_err(e)?;let s=g.Open().map_err(e)?;s.SetFillMode(if winding{D2D1_FILL_MODE_WINDING}else{D2D1_FILL_MODE_ALTERNATE});
  let mut state=Figure::default();
  for seg in path{let v=seg.v;match seg.kind{
   8=>state.start(&s,v[0],v[1]),
   9=>{if !state.has{state.start(&s,v[0],v[1]);continue}state.ensure(&s);if state.x!=v[0]||state.y!=v[1]{s.AddLine(pt(v[0],v[1]));state.x=v[0];state.y=v[1]}},
   10=>{if !state.has{state.start(&s,0.,0.)}state.ensure(&s);s.AddQuadraticBezier(&D2D1_QUADRATIC_BEZIER_SEGMENT{point1:pt(v[0],v[1]),point2:pt(v[2],v[3])});state.x=v[2];state.y=v[3]},
   11=>{if !state.has{state.start(&s,0.,0.)}state.ensure(&s);s.AddBezier(&D2D1_BEZIER_SEGMENT{point1:pt(v[0],v[1]),point2:pt(v[2],v[3]),point3:pt(v[4],v[5])});state.x=v[4];state.y=v[5]},
   12=>{if state.open{s.EndFigure(D2D1_FIGURE_END_CLOSED);state.open=false;state.x=state.fx;state.y=state.fy}},
   13=>{let(cx,cy,r)=(v[0],v[1],v[2]);if r<=0.{continue}let(a0,a1)=(v[3]as f64,v[4]as f64);let ccw=v[5]!=0.;let mut delta=a1-a0;if !ccw{if delta>=TAU{delta=TAU}else{delta%=TAU;if delta<0.{delta+=TAU}}}else if delta<=-TAU{delta=-TAU}else{delta%=TAU;if delta>0.{delta-=TAU}}if delta.abs()<1e-9{continue}
    let sx=cx as f64+r as f64*a0.cos();let sy=cy as f64+r as f64*a0.sin();if !state.has{state.start(&s,sx as f32,sy as f32)}else{state.ensure(&s);if (state.x as f64-sx).abs()>1e-3||(state.y as f64-sy).abs()>1e-3{s.AddLine(pt(sx as f32,sy as f32));state.x=sx as f32;state.y=sy as f32}}
    let n=(delta.abs()/(PI/2.)).ceil().max(1.)as u32;let dir=if delta>0.{D2D1_SWEEP_DIRECTION_CLOCKWISE}else{D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE};for k in 1..=n{let a=a0+delta*k as f64/n as f64;let p=pt((cx as f64+r as f64*a.cos())as f32,(cy as f64+r as f64*a.sin())as f32);s.AddArc(&D2D1_ARC_SEGMENT{point:p,size:D2D_SIZE_F{width:r,height:r},rotationAngle:0.,sweepDirection:dir,arcSize:D2D1_ARC_SIZE_SMALL});state.x=p.x;state.y=p.y}
   },_=>return Err("unknown path segment".into())}}
  if state.open{s.EndFigure(D2D1_FIGURE_END_OPEN)}s.Close().map_err(e)?;Ok(g)
 }}
 // Closed path geometries are immutable. One local cached geometry may be
 // reused for the current unchanged path and exact same fill mode only.
 fn geometry_for(&self,path:&[Seg],winding:bool,cached:&mut Option<(bool,ID2D1PathGeometry)>,metrics:&mut DrawMetrics)->Result<ID2D1PathGeometry,String>{
  if let Some((mode,g))=cached.as_ref(){if *mode==winding{metrics.geometry_reuses+=1;return Ok(g.clone())}}
  let g=self.geometry(path,winding)?;*cached=Some((winding,g.clone()));metrics.geometry_builds+=1;Ok(g)
 }
 pub fn render(&mut self,sink:&DrawSink)->Result<(),String>{unsafe{self.rt.BeginDraw();self.rt.SetTransform(&Mat::default().native());self.rt.Clear(Some(&col(0,0.)));let mut active=0usize;let result=self.commands(sink,&mut active);while active>0{self.rt.PopLayer();active-=1}let end=self.rt.EndDraw(None,None).map_err(e);result.and(end)}}
 fn commands(&mut self,sink:&DrawSink,active:&mut usize)->Result<(),String>{unsafe{
  let mut m=Mat::default();let mut stack=Vec::<(Mat,usize)>::new();let mut path=Vec::<Seg>::new();let mut cached_geometry:Option<(bool,ID2D1PathGeometry)>=None;let mut d=Decoder{data:&sink.buf,index:0};let mut metrics=DrawMetrics::default();
  while d.index<d.data.len(){let op=d.u32()?;match op{
   1=>stack.push((m,*active)),2=>{if let Some((p,mark))=stack.pop(){m=p;while *active>mark{self.rt.PopLayer();*active-=1}}},
   3=>{let(x,y)=(d.f32()?,d.f32()?);m=m.mul(Mat{e:x,f:y,..Mat::default()})},4=>{let a=d.f32()?;let co=a.cos();let si=a.sin();m=m.mul(Mat{a:co,b:si,c:-si,d:co,e:0.,f:0.})},5=>{let(x,y)=(d.f32()?,d.f32()?);m=m.mul(Mat{a:x,d:y,..Mat::default()})},6=>{let v=d.values(6)?;m=m.mul(Mat{a:v[0],b:v[1],c:v[2],d:v[3],e:v[4],f:v[5]})},
   7=>{path.clear();cached_geometry=None},8|9|10|11|12|13=>{cached_geometry=None;let n=match op{8|9=>2,10=>4,11|13=>6,_=>0};path.push(Seg{kind:op,v:d.values(n)?})},
   14=>{let(argb,alpha,even)=(d.u32()?,d.f32()?,d.u32()?);if path.is_empty()||((argb>>24)&255)==0||alpha<=0.{continue}let g=self.geometry_for(&path,even==0,&mut cached_geometry,&mut metrics)?;let b=self.brush(argb,alpha)?;self.rt.SetTransform(&m.native());self.rt.FillGeometry(&g,&b,None::<&ID2D1Brush>);metrics.segments+=path.len();metrics.ops+=1},
   15=>{let(argb,alpha,w,cap,join)=(d.u32()?,d.f32()?,d.f32()?,d.u32()?as i32,d.u32()?as i32);if path.is_empty()||w<=0.||((argb>>24)&255)==0||alpha<=0.{continue}let g=self.geometry_for(&path,true,&mut cached_geometry,&mut metrics)?;let b=self.brush(argb,alpha)?;let st=self.style(cap,join)?;self.rt.SetTransform(&m.native());self.rt.DrawGeometry(&g,&b,w,&st);metrics.segments+=path.len();metrics.ops+=1},
   16=>{let idx=d.u32()?as usize;let v=d.values(4)?;let Some(img)=sink.images.get(idx)else{continue};if img.w<=0||img.h<=0||img.pixels.len()!=img.w as usize*img.h as usize{return Err("invalid image command".into())}let bp=D2D1_BITMAP_PROPERTIES{pixelFormat:pixel_format(),..Default::default()};let bmp=self.rt.CreateBitmap(D2D_SIZE_U{width:img.w as u32,height:img.h as u32},Some(img.pixels.as_ptr().cast()),img.w as u32*4,&bp).map_err(e)?;self.rt.SetTransform(&m.native());self.rt.DrawBitmap(&bmp,Some(&rect(v[0],v[1],v[2],v[3])),1.,D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,None);metrics.ops+=1},
   17=>{let even=d.u32()?;if path.is_empty(){continue}let g=self.geometry_for(&path,even==0,&mut cached_geometry,&mut metrics)?;if *active>=self.layers.len(){self.layers.push(self.rt.CreateLayer(None).map_err(e)?)}let mask:ID2D1Geometry=g.cast().map_err(e)?;let mut lp=D2D1_LAYER_PARAMETERS{contentBounds:rect(0.,0.,self.surface.w as f32,self.surface.h as f32),geometricMask:ManuallyDrop::new(Some(mask)),maskAntialiasMode:D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,maskTransform:m.native(),opacity:1.,opacityBrush:ManuallyDrop::new(None),layerOptions:D2D1_LAYER_OPTIONS_NONE};self.rt.SetTransform(&Mat::default().native());self.rt.PushLayer(&lp,&self.layers[*active]);ManuallyDrop::drop(&mut lp.geometricMask);*active+=1;metrics.clips+=1},
   18=>{let(argb,alpha)=(d.u32()?,d.f32()?);let v=d.values(4)?;if ((argb>>24)&255)==0||alpha<=0.{continue}let b=self.brush(argb,alpha)?;self.rt.SetTransform(&m.native());self.rt.FillRectangle(&rect(v[0],v[1],v[2],v[3]),&b);metrics.ops+=1},
   19|20=>{let _argb=d.u32()?;let alpha=d.f32()?;let v=d.values(4)?;let p=d.values(4)?;let n=d.u32()?as usize;if n==0||n>4096{return Err("invalid gradient stops".into())}let mut stops=Vec::with_capacity(n);for _ in 0..n{let mut pos=d.f32()?;let c=d.u32()?;if op==20&&p[3]>0.0001&&p[2]>0.{let off=(p[2]/p[3]).min(0.99);pos=pos*(1.-off)+off}stops.push(D2D1_GRADIENT_STOP{position:pos,color:col(c,((c>>24)&255)as f32/255.*alpha)})}let collection=self.rt.CreateGradientStopCollection(&stops,D2D1_GAMMA_2_2,D2D1_EXTEND_MODE_CLAMP).map_err(e)?;self.rt.SetTransform(&m.native());let r=rect(v[0],v[1],v[2],v[3]);if op==19{let b=self.rt.CreateLinearGradientBrush(&D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES{startPoint:pt(p[0],p[1]),endPoint:pt(p[2],p[3])},None,&collection).map_err(e)?;self.rt.FillRectangle(&r,&b)}else{let b=self.rt.CreateRadialGradientBrush(&D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES{center:pt(p[0],p[1]),gradientOriginOffset:pt(0.,0.),radiusX:p[3],radiusY:p[3]},None,&collection).map_err(e)?;self.rt.FillRectangle(&r,&b)}metrics.ops+=1},
   _=>return Err(format!("unknown DrawSink opcode {op} at {}",d.index-1))
  }}self.metrics=metrics;Ok(())
 }}
}
#[derive(Default)]struct Figure{open:bool,has:bool,x:f32,y:f32,fx:f32,fy:f32}
impl Figure{unsafe fn start(&mut self,s:&ID2D1GeometrySink,x:f32,y:f32){if self.open{s.EndFigure(D2D1_FIGURE_END_OPEN)}s.BeginFigure(pt(x,y),D2D1_FIGURE_BEGIN_FILLED);self.open=true;self.has=true;self.x=x;self.y=y;self.fx=x;self.fy=y;}unsafe fn ensure(&mut self,s:&ID2D1GeometrySink){if !self.open{self.start(s,self.x,self.y)}}}
struct Decoder<'a>{data:&'a[f64],index:usize}
impl Decoder<'_>{fn next(&mut self)->Result<f64,String>{let v=*self.data.get(self.index).ok_or("truncated DrawSink")?;self.index+=1;if !v.is_finite(){return Err("non-finite DrawSink number".into())}Ok(v)}fn f32(&mut self)->Result<f32,String>{let v=self.next()?as f32;if !v.is_finite(){return Err("DrawSink f32 overflow".into())}Ok(v)}fn u32(&mut self)->Result<u32,String>{let v=self.next()?;if v<0.||v>u32::MAX as f64||v.fract()!=0.{return Err("invalid DrawSink integer".into())}Ok(v as u32)}fn values(&mut self,n:usize)->Result<[f32;6],String>{let mut v=[0.;6];for x in v.iter_mut().take(n){*x=self.f32()?}Ok(v)}}
#[derive(Default)]pub struct Rasterizer{renderer:Option<D2dRenderer>,scale:f64,size:i32,sink:DrawSink}
impl Rasterizer{
 pub(crate) fn with_canvas_history(history:(f64,i32))->Self{Self{scale:history.0,size:history.1,..Self::default()}}
 pub(crate) fn canvas_history(&self)->(f64,i32){(self.scale,self.size)}
 /// Release only device resources; retain logical scale/size to preserve render history.
 pub fn release_surface(&mut self){self.renderer=None;self.sink=DrawSink::new();}
 pub fn rasterize<F:FnMut(&mut DrawSink)>(&mut self,scale:f64,k:f64,mut draw:F)->Result<Frame,String>{if !scale.is_finite()||scale<=0.||scale>20.||!k.is_finite()||k<=0.||k>100.{return Err("invalid rig scale".into())}if(self.scale-scale).abs()>1e-9||self.size<=0{self.scale=scale;let need=(220.*2.*1.05*scale).ceil()as i32;self.size=(((need+63)/64)*64).clamp(192,1024)}loop{if self.renderer.as_ref().map(|r|r.width())!=Some(self.size){self.renderer=Some(D2dRenderer::new(self.size,self.size)?)}let r=self.renderer.as_mut().unwrap();let origin=self.size/2;let sink=&mut self.sink;sink.reset(origin as f64,origin as f64,k);draw(sink);r.render(sink)?;sink.images.clear();let w=self.size;let h=w;let p=r.pixels();let(mut x0,mut y0,mut x1,mut y1)=(w,h,-1,-1);for y in 0..h{for x in 0..w{if p[((y*w+x)*4+3)as usize]!=0{x0=x0.min(x);x1=x1.max(x);y0=y0.min(y);y1=y1.max(y)}}}if x1<x0{return Frame::from_pixels(1,1,0,0,vec![0;4])}if(x0==0||y0==0||x1==w-1||y1==h-1)&&self.size<1280{self.size+=64;continue}let cw=x1-x0+1;let ch=y1-y0+1;let mut crop=Vec::with_capacity((cw*ch*4)as usize);for y in y0..=y1{let i=((y*w+x0)*4)as usize;crop.extend_from_slice(&p[i..i+(cw*4)as usize])}return Frame::from_pixels(cw as u32,ch as u32,x0-origin,y0-origin,crop)}}}
pub fn rasterize<F:FnMut(&mut DrawSink)>(scale:f64,k:f64,draw:F)->Result<Frame,String>{Rasterizer::default().rasterize(scale,k,draw)}
#[cfg(test)]mod tests{use super::*;#[test]fn matrix_matches_upstream(){let m=Mat{e:10.,f:20.,..Mat::default()}.mul(Mat{a:2.,d:3.,..Mat::default()});assert_eq!((m.a,m.d,m.e,m.f),(2.,3.,10.,20.));}#[test]fn rejects_bad_stream(){let mut d=Decoder{data:&[1.5,f64::NAN],index:0};assert!(d.u32().is_err());assert!(d.f32().is_err());assert!(d.next().is_err());}#[test]fn offscreen_rgba(){let f=rasterize(0.39,1.,|s|{s.setFill(0xff123456);s.fillRect(-3.,-2.,6.,4.);}).unwrap();assert_eq!((f.x,f.y,f.width,f.height),(-3,-2,6,4));assert!(f.pixels.chunks_exact(4).all(|p|p==[0x56,0x34,0x12,0xff]));}}

#[cfg(test)]mod path_reuse_tests {
 use super::*;
 fn shape(s:&mut DrawSink){s.beginPath();s.moveTo(-12.,-10.);s.lineTo(10.,-10.);s.quadraticCurveTo(14.,0.,10.,10.);s.lineTo(-12.,10.);s.closePath();}
 fn commands(rebuild:bool)->DrawSink{
  let mut s=DrawSink::new();s.reset(32.,32.,1.);
  shape(&mut s);s.setFill(0xb0336699);s.fill();
  if rebuild{shape(&mut s);}s.setStroke(0xffd9a447);s.st.lw=1.75;s.stroke();
  s.save();if rebuild{shape(&mut s);}s.clip(false);s.setFill(0xa0409955);s.fillRect(-8.,-8.,16.,16.);s.restore();
  // Appending any segment after fill/stroke must invalidate the cached path.
  s.moveTo(-6.,-6.);s.lineTo(6.,6.);s.stroke();
  // Same path, opposite fill mode must rebuild. A switch back must rebuild too.
  s.save();s.clip(true);s.fillRect(-3.,-3.,6.,6.);s.restore();
  s.save();s.clip(false);s.fillRect(-2.,-2.,4.,4.);s.restore();
  // A fresh begin, even with identical coordinates, cannot reuse the previous path.
  shape(&mut s);s.setFill(0x60775522);s.fill();
  s
 }
 #[test]fn same_path_generation_and_winding_only(){
  let mut r=D2dRenderer::new(64,64).unwrap();
  r.render(&commands(false)).unwrap();let image=r.pixels().to_vec();let m=r.metrics();
  assert_eq!((m.geometry_builds,m.geometry_reuses),(5,2));
  // Identical actual draw/clip operations but explicitly rebuild shape before
  // stroke and first mask to disable these two otherwise-redundant cache hits.
  r.render(&commands(true)).unwrap();let fresh=r.metrics();
  assert_eq!((fresh.geometry_builds,fresh.geometry_reuses),(7,0));
  assert_eq!(r.pixels(),image.as_slice(),"cached path changed BGRA");
  assert_eq!((m.ops,m.clips,m.segments),(fresh.ops,fresh.clips,fresh.segments));
  // A later frame starts with no cached COM geometry from the previous frame.
  r.render(&commands(false)).unwrap();let repeated=r.metrics();
  assert_eq!((repeated.geometry_builds,repeated.geometry_reuses),(5,2));
  assert_eq!(r.pixels(),image.as_slice());
 }
}
