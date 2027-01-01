//! Native opt-in Windows integrations only. No hooks, text/keyboard reading,
//! simulated clicks, cursor replacement, or capture promises outside WDA.
use crate::{config::Settings,host::{self,H}};
use std::ptr::null_mut;
pub const PAUSE_HOTKEY_ID:usize=0x4350;
const MODS:u32=0x4000|0x0001|0x0002;const VK_P:u32=0x50;
const WDA_NONE:u32=0;const WDA_EXCLUDEFROMCAPTURE:u32=0x11;
#[repr(C)]struct OsVersion{size:u32,major:u32,minor:u32,build:u32,platform:u32,csd:[u16;128]}
#[link(name="ntdll")]extern "system"{fn RtlGetVersion(v:*mut OsVersion)->i32;}
#[link(name="user32")]extern "system"{
 fn RegisterHotKey(w:H,id:i32,mods:u32,key:u32)->i32;
 fn UnregisterHotKey(w:H,id:i32)->i32;
 fn SetWindowDisplayAffinity(w:H,affinity:u32)->i32;
 fn GetWindowDisplayAffinity(w:H,affinity:*mut u32)->i32;
 fn GetWindowThreadProcessId(w:H,pid:*mut u32)->u32;
 fn GetAncestor(w:H,flags:u32)->H;
}
#[link(name="kernel32")]extern "system"{fn GetCurrentProcessId()->u32;}
fn supports_exclusion()->bool{unsafe{let mut v=OsVersion{size:std::mem::size_of::<OsVersion>()as u32,major:0,minor:0,build:0,platform:0,csd:[0;128]};RtlGetVersion(&mut v)>=0&&(v.major>10||(v.major==10&&v.build>=19041))}}
pub fn is_pause_hotkey(wp:usize,lp:isize)->bool{wp==PAUSE_HOTKEY_ID&&((lp as u32)>>16)==VK_P&&(lp as u32&0x3fff)==(MODS&0x3fff)}
#[derive(Default)]pub struct NativeExtras{window:H,hotkey:bool,capture:bool,capture_unknown:bool,wand:crate::fun_features::Wand,prints:crate::fun_features::Footprints,wand_layer:Option<DecorLayer>,print_layer:Option<DecorLayer>,next_decor:f64}
impl NativeExtras{
 pub fn new(window:H)->Self{let mut out=Self::default();out.window=window;out}
 pub fn pause_hotkey_registered(&self)->bool{self.hotkey}
 fn set_hotkey(&mut self,want:bool)->Result<(),String>{if self.hotkey==want{return Ok(())}
  if self.window.is_null(){return Err("Missing hotkey host window".into())}
  let ok=unsafe{if want{RegisterHotKey(self.window,PAUSE_HOTKEY_ID as i32,MODS,VK_P)}else{UnregisterHotKey(self.window,PAUSE_HOTKEY_ID as i32)}};
  if ok==0{return Err(host::err(if want{"Ctrl+Alt+P registration (possibly occupied)"}else{"Unregister Ctrl+Alt+P"}))}
  self.hotkey=want;Ok(())
 }
 fn affinity(w:H)->Result<u32,String>{unsafe{
  let mut pid=0;let mut v=0;
  if w.is_null()||GetWindowThreadProcessId(w,&mut pid)==0||pid!=GetCurrentProcessId()||GetAncestor(w,2)!=w{return Err("Capture exclusion target must be our own top-level overlay".into())}
  if GetWindowDisplayAffinity(w,&mut v)==0{return Err(host::err("GetWindowDisplayAffinity"))}Ok(v)
 }}
 fn set_affinity(w:H,value:u32)->Result<(),String>{if Self::affinity(w)?==value{return Ok(())}
  if unsafe{SetWindowDisplayAffinity(w,value)}==0{return Err(host::err("SetWindowDisplayAffinity"))}
  if Self::affinity(w)?!=value{return Err("Capture affinity readback differs".into())}Ok(())
 }
 /// Apply only the application's designated pet/prop/decoration windows.
 /// Preflight readbacks precede mutation; rollback every attempted window on
 /// failure, verify restoration, and report instead of pretending protection.
 fn set_capture(&mut self,want:bool,windows:&[H])->Result<(),String>{
  if self.capture==want&&!self.capture_unknown{return Ok(())}
  if want&&!supports_exclusion(){return Err("Capture exclusion needs Windows 10 2004 or newer".into())}
  let values=windows.iter().map(|w|Self::affinity(*w)).collect::<Result<Vec<_>,_>>()?;
  let target=if want{WDA_EXCLUDEFROMCAPTURE}else{WDA_NONE};
  for(i,w)in windows.iter().enumerate(){if let Err(e)=Self::set_affinity(*w,target){
    let mut failed=false;for j in 0..=i{failed|=Self::set_affinity(windows[j],values[j]).is_err();}
    if failed{self.capture=false;self.capture_unknown=true;return Err(format!("{e}; capture exclusion rollback could not be verified"))}
    return Err(e)
  }}
  self.capture=want;self.capture_unknown=false;Ok(())
 }
 /// A newly created optional decoration is excluded before it becomes visible.
 pub fn prepare_decoration(&self,w:H)->Result<(),String>{
  if self.capture{Self::set_affinity(w,WDA_EXCLUDEFROMCAPTURE)}else{Ok(())}
 }
 /// Actual success or the still-effective previous value is reflected in the
 /// Settings ACK, never an optimistic checkbox. Other options are untouched.
 pub fn reconcile(&mut self,s:&mut Settings,windows:&[H])->Vec<String>{
  let mut errors=vec![];
  if let Err(e)=self.set_hotkey(s.pause_hotkey){s.pause_hotkey=self.hotkey;errors.push(e);}
  let mut targets=windows.to_vec();if let Some(v)=&self.wand_layer{targets.push(v.hwnd);}if let Some(v)=&self.print_layer{targets.push(v.hwnd);}
  if let Err(e)=self.set_capture(s.hide_capture,&targets){s.hide_capture=self.capture;errors.push(e);}
  errors
 }
 pub fn clear_decorations(&mut self){self.wand.reset();self.prints.reset();self.wand_layer=None;self.print_layer=None;self.next_decor=0.;}
 pub fn lure_target(&self,p:(i32,i32),dpi:f64)->Option<(f64,f64)>{let tip=self.wand.tip()?;if dpi.is_finite()&&dpi>0.&&(tip.0-f64::from(p.0)).hypot(tip.1-f64::from(p.1))<=64.*dpi{Some(tip)}else{None}}
 pub fn decorations_active(&self)->bool{self.wand_layer.is_some()||self.print_layer.is_some()}
 /// A separate small transparent click-through window, only while enabled.
 /// Returns the specific option/error; callers clear that setting and ACK.
 pub fn tick_decorations(&mut self,h:&host::Host,s:&Settings,p:(i32,i32),t:f64,dt:f64,dpi:f64,blocked:bool,frame:Option<crate::fun_features::FunFrame>)->Vec<(usize,String)>{
  let mut errors=vec![];
  if blocked{self.clear_decorations();return errors}
  let wand=s.cat_wand&&s.pointer==crate::config::PointerMode::System&&!s.cursor_theme;
  if !wand{self.wand.reset();self.wand_layer=None;}
  if !s.pawprints{self.prints.reset();self.print_layer=None;}
  if !wand&&!s.pawprints{return errors}
  if s.pawprints{self.prints.sample(frame,t);}
  let tip=if wand{Some(self.wand.tick(p,dt,dpi))}else{None};
  if t<self.next_decor{return errors}self.next_decor=t+1./30.;
  let scale=dpi.clamp(0.75,4.) as f32;
  if let Some(tip)=tip{
   let result=(||{
    if self.wand_layer.is_none(){let layer=DecorLayer::new(h,256)?;self.prepare_decoration(layer.hwnd)?;self.wand_layer=Some(layer);}
    let layer=self.wand_layer.as_mut().unwrap();
    let ox=(f64::from(p.0)*0.5+tip.0*0.5).round()as i32-128;
    let oy=(f64::from(p.1)*0.5+tip.1*0.5).round()as i32-128;
    layer.clear();draw_wand(&mut layer.pixmap,((p.0-ox)as f32,(p.1-oy)as f32),((tip.0-f64::from(ox))as f32,(tip.1-f64::from(oy))as f32),scale);
    layer.present(ox,oy)
   })();
   if let Err(e)=result{self.wand_layer=None;errors.push((2,e));}
  }
  if s.pawprints{
   let marks=self.prints.active().collect::<Vec<_>>();
   if marks.is_empty(){if let Some(layer)=self.print_layer.as_mut(){layer.hide();}}
   else {
    let result=(||{
      if self.print_layer.is_none(){let layer=DecorLayer::new(h,256)?;self.prepare_decoration(layer.hwnd)?;self.print_layer=Some(layer);}
      let layer=self.print_layer.as_mut().unwrap();let newest=marks.iter().max_by(|a,b|a.born.total_cmp(&b.born)).unwrap();
      let ox=newest.x.round()as i32-128;let oy=newest.y.round()as i32-128;
      layer.clear();for mark in &marks{let x=(mark.x-f64::from(ox))as f32;let y=(mark.y-f64::from(oy))as f32;
       if !(12.0..=244.0).contains(&x)||!(12.0..=244.0).contains(&y){continue}
       let opacity=(1.-(t-mark.born)/crate::fun_features::PRINT_LIFE).clamp(0.,1.);
       draw_print(&mut layer.pixmap,x,y,scale,(128.*opacity)as u8);
      }
      layer.present(ox,oy)
    })();
    if let Err(e)=result{self.print_layer=None;errors.push((3,e));}
   }
  }errors
 }
 pub fn shutdown(&mut self){self.clear_decorations();let _=self.set_hotkey(false);}
}
impl Drop for NativeExtras{fn drop(&mut self){self.shutdown();}}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn exact_hotkey_contract(){assert!(is_pause_hotkey(PAUSE_HOTKEY_ID,((VK_P<<16)|3)as isize));assert!(!is_pause_hotkey(0,((VK_P<<16)|3)as isize));assert!(!is_pause_hotkey(PAUSE_HOTKEY_ID,((VK_P<<16)|2)as isize));}
 #[test]fn actual_registration_failure_does_not_claim_enabled(){
  // A hidden/null HWND cannot establish a product host registration.
  let mut s=Settings::default();s.pause_hotkey=true;s.hide_capture=true;let mut w=NativeExtras::new(null_mut());
  let errors=w.reconcile(&mut s,&[null_mut()]);assert_eq!(errors.len(),2);assert!(!s.pause_hotkey&&!s.hide_capture);assert!(!w.pause_hotkey_registered());
 }
}

#[repr(C)]struct BitmapHeader{size:u32,w:i32,h:i32,planes:u16,bpp:u16,compression:u32,image_size:u32,xppm:i32,yppm:i32,used:u32,important:u32}
#[repr(C)]struct BitmapInfo{header:BitmapHeader,color:u32}
#[repr(C)]struct Size{w:i32,h:i32}
#[repr(C)]struct Blend{op:u8,flags:u8,alpha:u8,format:u8}
#[link(name="gdi32")]extern "system"{
 fn CreateCompatibleDC(dc:H)->H;fn DeleteDC(dc:H)->i32;fn CreateDIBSection(dc:H,info:*const BitmapInfo,mode:u32,bits:*mut H,section:H,offset:u32)->H;
 fn SelectObject(dc:H,item:H)->H;fn DeleteObject(item:H)->i32;
}
#[link(name="user32")]extern "system"{
 fn UpdateLayeredWindow(w:H,dst:H,pos:*const host::Point,size:*const Size,src:H,point:*const host::Point,key:u32,blend:*const Blend,flags:u32)->i32;
}
struct DecorLayer{hwnd:H,dc:H,bitmap:H,old:H,bits:H,pixmap:tiny_skia::Pixmap,shown:bool,n:u32}
impl DecorLayer{
 fn new(h:&host::Host,n:u32)->Result<Self,String>{
  let pixmap=tiny_skia::Pixmap::new(n,n).ok_or("Decoration raster allocation failed")?;
  let hwnd=h.create_decoration()?;
  let mut layer=Self{hwnd,dc:null_mut(),bitmap:null_mut(),old:null_mut(),bits:null_mut(),pixmap,shown:false,n};
  unsafe{
   layer.dc=CreateCompatibleDC(null_mut());if layer.dc.is_null(){return Err(host::err("Decoration DC"))}
   let info=BitmapInfo{header:BitmapHeader{size:std::mem::size_of::<BitmapHeader>()as u32,w:n as i32,h:-(n as i32),planes:1,bpp:32,compression:0,image_size:0,xppm:0,yppm:0,used:0,important:0},color:0};
   layer.bitmap=CreateDIBSection(null_mut(),&info,0,&mut layer.bits,null_mut(),0);if layer.bitmap.is_null()||layer.bits.is_null(){return Err(host::err("Decoration bitmap"))}
   let old=SelectObject(layer.dc,layer.bitmap);if old.is_null()||old as isize==-1{return Err(host::err("Decoration SelectObject"))}layer.old=old;
  }Ok(layer)
 }
 fn clear(&mut self){self.pixmap.fill(tiny_skia::Color::TRANSPARENT);}
 fn present(&mut self,x:i32,y:i32)->Result<(),String>{unsafe{
  let dst=std::slice::from_raw_parts_mut(self.bits.cast::<u8>(),self.n as usize*self.n as usize*4);
  // tiny-skia produces premultiplied RGBA; Windows ULW takes premultiplied BGRA.
  for(a,b)in dst.chunks_exact_mut(4).zip(self.pixmap.data().chunks_exact(4)){a.copy_from_slice(&[b[2],b[1],b[0],b[3]]);}
  let pos=host::Point{x,y};let size=Size{w:self.n as i32,h:self.n as i32};let zero=host::Point::default();
  if UpdateLayeredWindow(self.hwnd,null_mut(),&pos,&size,self.dc,&zero,0,&Blend{op:0,flags:0,alpha:255,format:1},2)==0{return Err(host::err("Decoration layered update"))}
  if !self.shown{host::ShowWindow(self.hwnd,4);self.shown=true;}Ok(())
 }}
 fn hide(&mut self){if self.shown{unsafe{host::ShowWindow(self.hwnd,0);}self.shown=false;}}
}
impl Drop for DecorLayer{fn drop(&mut self){self.hide();unsafe{if !self.old.is_null(){SelectObject(self.dc,self.old);}if !self.bitmap.is_null(){DeleteObject(self.bitmap);}if !self.dc.is_null(){DeleteDC(self.dc);}}host::destroy_decoration(self.hwnd);}}
fn disk(p:&mut tiny_skia::Pixmap,x:f32,y:f32,r:f32,rgba:[u8;4]){use tiny_skia::*;let Some(path)=PathBuilder::from_circle(x,y,r)else{return};let mut paint=Paint::default();paint.set_color_rgba8(rgba[0],rgba[1],rgba[2],rgba[3]);paint.anti_alias=true;p.fill_path(&path,&paint,FillRule::Winding,Transform::identity(),None);}
fn draw_wand(p:&mut tiny_skia::Pixmap,origin:(f32,f32),tip:(f32,f32),scale:f32){
 use tiny_skia::*;
 let dx=tip.0-origin.0;let dy=tip.1-origin.1;let r=dx.hypot(dy).max(1.);
 let start=(origin.0+dx/r*13.*scale,origin.1+dy/r*13.*scale);
 let ctrl=((start.0+tip.0)*0.5-4.*scale,(start.1+tip.1)*0.5+7.*scale);
 let mut b=PathBuilder::new();b.move_to(start.0,start.1);b.quad_to(ctrl.0,ctrl.1,tip.0,tip.1);
 if let Some(path)=b.finish(){let mut paint=Paint::default();paint.anti_alias=true;paint.set_color_rgba8(255,246,230,220);
  p.stroke_path(&path,&paint,&Stroke{width:3.8*scale,line_cap:LineCap::Round,..Stroke::default()},Transform::identity(),None);
  paint.set_color_rgba8(176,97,75,255);p.stroke_path(&path,&paint,&Stroke{width:1.7*scale,line_cap:LineCap::Round,..Stroke::default()},Transform::identity(),None);}
 let colors=[[255,150,117,255],[255,218,142,255],[205,150,228,255]];
 for (i,c) in colors.into_iter().enumerate(){let side=i as f32-1.;let mut b=PathBuilder::new();b.move_to(tip.0,tip.1);
  let x=tip.0+side*7.*scale+6.*scale;let y=tip.1+14.*scale;
  b.quad_to(x-3.*scale,y-2.*scale,x,y);b.quad_to(x+6.*scale,y-6.*scale,tip.0,tip.1);b.close();
  if let Some(path)=b.finish(){let mut paint=Paint::default();paint.anti_alias=true;paint.set_color_rgba8(c[0],c[1],c[2],c[3]);p.fill_path(&path,&paint,FillRule::Winding,Transform::identity(),None);}
 }
 disk(p,tip.0,tip.1,2.4*scale,[232,169,87,255]);
}
fn draw_print(p:&mut tiny_skia::Pixmap,x:f32,y:f32,scale:f32,a:u8){
 let s=scale.min(2.0);let rgba=[116,91,77,a];disk(p,x,y+1.2*s,3.6*s,rgba);
 for (dx,dy) in [(-4.,-3.),(-1.5,-5.),(1.5,-5.),(4.,-3.)]{disk(p,x+dx*s,y+dy*s,1.8*s,rgba);}
}

#[cfg(test)]mod real_native_tests{
 use super::*;
 #[test]fn real_bounded_overlays_registration_and_capture_readback(){
  let h=host::Host::new(true).expect("native test host");let mut x=NativeExtras::new(h.control);let mut s=Settings::default();
  s.pause_hotkey=true;let errors=x.reconcile(&mut s,&[h.cat,h.yarn]);
  if s.pause_hotkey{assert!(errors.is_empty());assert!(x.pause_hotkey_registered());let mut second=NativeExtras::new(h.cat);let mut s2=Settings::default();s2.pause_hotkey=true;assert!(!second.reconcile(&mut s2,&[h.cat,h.yarn]).is_empty());assert!(!s2.pause_hotkey);println!("HOTKEY actual RegisterHotKey and conflict rejection PASS");}
  else{assert!(!errors.is_empty());println!("UNTESTED hotkey success (host already reserved): {errors:?}");}
  s.pause_hotkey=false;assert!(x.reconcile(&mut s,&[h.cat,h.yarn]).is_empty());assert!(!x.pause_hotkey_registered());
  s.hide_capture=true;let errors=x.reconcile(&mut s,&[h.cat,h.yarn]);
  if s.hide_capture{assert!(errors.is_empty());assert_eq!(NativeExtras::affinity(h.cat).unwrap(),WDA_EXCLUDEFROMCAPTURE);assert_eq!(NativeExtras::affinity(h.yarn).unwrap(),WDA_EXCLUDEFROMCAPTURE);println!("WDA actual own overlay readback PASS, recorder output not tested");}
  else{assert!(!errors.is_empty());println!("UNTESTED WDA successful exclusion: {errors:?}");}
  s.cat_wand=true;let result=x.tick_decorations(&h,&s,(500,500),1.,1./60.,1.,false,None);
  assert!(result.is_empty(),"{result:?}");
  let layer=x.wand_layer.as_ref().unwrap();assert_ne!(layer.hwnd as usize,0);
  #[link(name="user32")]extern "system"{fn GetWindowLongPtrW(w:H,i:i32)->isize;fn SendMessageW(w:H,m:u32,wp:usize,lp:isize)->isize;}
  let flags=unsafe{GetWindowLongPtrW(layer.hwnd,-20)}as u32;
  assert_eq!(flags&(0x08000000|0x20|0x80000),0x08000000|0x20|0x80000);
  assert_eq!(unsafe{SendMessageW(layer.hwnd,0x84,0,0)},-1);
  if s.hide_capture{assert_eq!(NativeExtras::affinity(layer.hwnd).unwrap(),WDA_EXCLUDEFROMCAPTURE);}
  s.hide_capture=false;assert!(x.reconcile(&mut s,&[h.cat,h.yarn]).is_empty());if supports_exclusion(){if let Ok(v)=NativeExtras::affinity(h.cat){assert_eq!(v,WDA_NONE)}}
  s.cat_wand=false;assert!(x.tick_decorations(&h,&s,(500,500),1.1,1./60.,1.,false,None).is_empty());assert!(!x.decorations_active());
  println!("Native layered decoration, no-activate, hit transparent and teardown PASS");
 }
}
