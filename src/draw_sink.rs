#![allow(non_snake_case)]
#[repr(u8)] #[derive(Clone,Copy,Debug,Eq,PartialEq)] pub enum DrawCommand{Save=1,Restore,Translate,Rotate,Scale,Transform,Begin,Move,Line,Quad,Bezier,Close,Arc,Fill,Stroke,Image,Clip,Rect,RectLinear,RectRadial}
#[derive(Clone,Copy,Debug)] pub struct GradStop{pub t:f64,pub argb:u32}
#[derive(Clone,Debug)] pub struct ImageBuf{pub w:i32,pub h:i32,pub pixels:Vec<u32>}
#[derive(Clone,Copy,Debug)] pub struct State{pub fill:u32,pub stroke:u32,pub alpha:f64,pub lw:f64,pub cap:i32,pub join:i32}
impl Default for State{fn default()->Self{Self{fill:0xff000000,stroke:0xff000000,alpha:1.,lw:1.,cap:0,join:0}}}
#[derive(Clone,Debug)] pub struct DrawSink{pub buf:Vec<f64>,pub images:Vec<ImageBuf>,pub st:State,pub M:[f64;6],stack:Vec<(State,[f64;6])>}
impl Default for DrawSink{fn default()->Self{Self{buf:Vec::new(),images:Vec::new(),st:State::default(),M:[1.,0.,0.,1.,0.,0.],stack:Vec::new()}}}
impl DrawSink{
 pub fn new()->Self{Self::default()}
 pub fn put(&mut self,v:f64){self.buf.push(v)}
 fn op(&mut self,op:DrawCommand,v:&[f64]){self.buf.push(op as u8 as f64);self.buf.extend_from_slice(v)}
 pub fn mulMat(m:&mut [f64;6],a:f64,b:f64,c:f64,d:f64,e:f64,f:f64){let p=*m;*m=[p[0]*a+p[2]*b,p[1]*a+p[3]*b,p[0]*c+p[2]*d,p[1]*c+p[3]*d,p[0]*e+p[2]*f+p[4],p[1]*e+p[3]*f+p[5]];}
 pub fn reset(&mut self,ox:f64,oy:f64,sc:f64){self.buf.clear();self.images.clear();self.stack.clear();self.st=State::default();self.M=[1.,0.,0.,1.,0.,0.];self.translate(ox,oy);self.scale(sc,sc)}
 pub fn save(&mut self){self.stack.push((self.st,self.M));self.op(DrawCommand::Save,&[])}
 pub fn restore(&mut self){if let Some((s,m))=self.stack.pop(){self.st=s;self.M=m}self.op(DrawCommand::Restore,&[])}
 pub fn translate(&mut self,x:f64,y:f64){self.op(DrawCommand::Translate,&[x,y]);Self::mulMat(&mut self.M,1.,0.,0.,1.,x,y)}
 pub fn scale(&mut self,x:f64,y:f64){self.op(DrawCommand::Scale,&[x,y]);Self::mulMat(&mut self.M,x,0.,0.,y,0.,0.)}
 pub fn rotate(&mut self,a:f64){self.op(DrawCommand::Rotate,&[a]);Self::mulMat(&mut self.M,a.cos(),a.sin(),-a.sin(),a.cos(),0.,0.)}
 pub fn transform(&mut self,a:f64,b:f64,c:f64,d:f64,e:f64,f:f64){self.op(DrawCommand::Transform,&[a,b,c,d,e,f]);Self::mulMat(&mut self.M,a,b,c,d,e,f)}
 pub fn beginPath(&mut self){self.op(DrawCommand::Begin,&[])}
 pub fn moveTo(&mut self,x:f64,y:f64){self.op(DrawCommand::Move,&[x,y])}
 pub fn lineTo(&mut self,x:f64,y:f64){self.op(DrawCommand::Line,&[x,y])}
 pub fn quadraticCurveTo(&mut self,cx:f64,cy:f64,x:f64,y:f64){self.op(DrawCommand::Quad,&[cx,cy,x,y])}
 pub fn bezierCurveTo(&mut self,c1x:f64,c1y:f64,c2x:f64,c2y:f64,x:f64,y:f64){self.op(DrawCommand::Bezier,&[c1x,c1y,c2x,c2y,x,y])}
 pub fn closePath(&mut self){self.op(DrawCommand::Close,&[])}
 pub fn arc(&mut self,x:f64,y:f64,r:f64,a0:f64,a1:f64,ccw:bool){self.op(DrawCommand::Arc,&[x,y,r,a0,a1,if ccw{1.}else{0.}])}
 pub fn fill(&mut self){self.op(DrawCommand::Fill,&[self.st.fill as f64,self.st.alpha.clamp(0.,1.),0.])}
 pub fn stroke(&mut self){self.op(DrawCommand::Stroke,&[self.st.stroke as f64,self.st.alpha.clamp(0.,1.),self.st.lw.max(0.),if self.st.cap==1{1.}else{0.},if self.st.join==1{1.}else{0.}])}
 pub fn drawImageRGBA(&mut self,argb:&[u32],w:i32,h:i32,dx:f64,dy:f64,dw:f64,dh:f64){if w<=0||h<=0{return}let Some(n)=(w as usize).checked_mul(h as usize)else{return};if n>argb.len()||n>2048*2048{return}let pixels=argb[..n].iter().map(|&c|{let a=c>>24;let r=(c>>16)&255;let g=(c>>8)&255;let b=c&255;(a<<24)|(((r*a+127)/255)<<16)|(((g*a+127)/255)<<8)|((b*a+127)/255)}).collect();let idx=self.images.len();self.images.push(ImageBuf{w,h,pixels});self.op(DrawCommand::Image,&[idx as f64,dx,dy,dw,dh]);}
 pub fn clip(&mut self,evenodd:bool){self.op(DrawCommand::Clip,&[if evenodd{1.}else{0.}])}
 pub fn fillRect(&mut self,x:f64,y:f64,w:f64,h:f64){self.op(DrawCommand::Rect,&[self.st.fill as f64,self.st.alpha.clamp(0.,1.),x,y,w,h])}
 pub fn fillRectLinear(&mut self,x:f64,y:f64,w:f64,h:f64,x0:f64,y0:f64,x1:f64,y1:f64,stops:&[GradStop]){self.op(DrawCommand::RectLinear,&[self.st.fill as f64,self.st.alpha.clamp(0.,1.),x,y,w,h,x0,y0,x1,y1,stops.len()as f64]);for s in stops{self.buf.extend_from_slice(&[s.t,s.argb as f64])}}
 pub fn fillRectRadial(&mut self,x:f64,y:f64,w:f64,h:f64,cx:f64,cy:f64,r0:f64,r1:f64,stops:&[GradStop]){self.fillRectRadialFocal(x,y,w,h,cx,cy,cx,cy,r0,r1,stops)}
 pub fn fillRectRadialFocal(&mut self,x:f64,y:f64,w:f64,h:f64,ox:f64,oy:f64,ix:f64,iy:f64,r0:f64,r1:f64,stops:&[GradStop]){self.op(DrawCommand::RectRadial,&[self.st.fill as f64,self.st.alpha.clamp(0.,1.),x,y,w,h,ox,oy,ix,iy,r0,r1,stops.len()as f64]);for s in stops{self.buf.extend_from_slice(&[s.t,s.argb as f64])}}
 pub fn scaleX(&self)->f64{self.M[0].hypot(self.M[1])}
 pub fn rgba(r:f64,g:f64,b:f64,a:f64)->u32{fn c(v:f64)->u32{(v+0.5).floor().clamp(0.,255.)as u32}(c(a.clamp(0.,1.)*255.)<<24)|(c(r)<<16)|(c(g)<<8)|c(b)}
 pub fn setFill(&mut self,argb:u32){self.st.fill=argb}
 pub fn setStroke(&mut self,argb:u32){self.st.stroke=argb}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn save_transform_and_styles(){let mut o=DrawSink::new();o.reset(10.,20.,2.);assert_eq!(o.M,[2.,0.,0.,2.,10.,20.]);o.save();o.translate(3.,4.);o.st.alpha=0.5;o.setFill(0xff112233);o.fillRect(0.,1.,2.,3.);o.restore();assert_eq!(o.M,[2.,0.,0.,2.,10.,20.]);assert_eq!(o.st.alpha,1.);assert_eq!(o.st.fill,0xff000000);assert_eq!(o.buf,[3.,10.,20.,5.,2.,2.,1.,3.,3.,4.,18.,0xff112233u32 as f64,0.5,0.,1.,2.,3.,2.]);}
 #[test]fn premul_image_exact(){let mut o=DrawSink::new();o.drawImageRGBA(&[0x80643219],1,1,0.,0.,1.,1.);assert_eq!(o.images[0].pixels,[0x8032190d]);assert_eq!(o.buf,[16.,0.,0.,0.,1.,1.]);}
 #[test]fn color_rounding(){assert_eq!(DrawSink::rgba(100.4,100.5,300.,0.5),0x806465ff);}
}
