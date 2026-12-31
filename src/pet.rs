//! Pure Rust pet assembly: procedural frames, native GDI DIB presentation, motion and audio.
//! No C++ handle, C ABI renderer, prebuilt sprite binary, or embedded JavaScript.
use crate::{audio_native::AudioPlayer,cache::FrameCache,config::Settings,host::{self,H,Point},motion::{Motion,Screen,Draw,SoundCue,TightFollow,MotionFrames,SettledFrame,ReuseSettled},render::Frame};
pub use crate::cache::BakeStatus;
use std::{mem::size_of,ptr::{null_mut,copy_nonoverlapping},rc::Rc};
#[derive(Default,Clone,Copy)] pub struct PetState{pub x:i32,pub y:i32,pub drag:i32,pub dpi:f64}
#[repr(C)] #[derive(Default)] struct Rect{left:i32,top:i32,right:i32,bottom:i32}
#[repr(C)] struct MonitorInfo{size:u32,monitor:Rect,work:Rect,flags:u32}
#[repr(C)] struct BitmapHeader{size:u32,w:i32,h:i32,planes:u16,bpp:u16,compression:u32,image_size:u32,xppm:i32,yppm:i32,used:u32,important:u32}
#[repr(C)] struct BitmapInfo{header:BitmapHeader,color:u32}
#[repr(C)] struct Size{w:i32,h:i32}
#[repr(C)] struct Blend{op:u8,flags:u8,alpha:u8,format:u8}
#[link(name="user32")] extern "system"{
 fn MonitorFromPoint(p:Point,flags:u32)->H;
 fn GetMonitorInfoW(m:H,info:*mut MonitorInfo)->i32;
 fn GetSystemMetrics(i:i32)->i32;
 fn UpdateLayeredWindow(w:H,dc:H,p:*const Point,size:*const Size,src_dc:H,src:*const Point,key:u32,blend:*const Blend,flags:u32)->i32;
 fn SetWindowPos(w:H,after:H,x:i32,y:i32,width:i32,height:i32,flags:u32)->i32;
}
#[link(name="shcore")] extern "system"{fn GetDpiForMonitor(m:H,kind:i32,x:*mut u32,y:*mut u32)->i32;}
#[link(name="gdi32")] extern "system"{
 fn CreateCompatibleDC(dc:H)->H;fn DeleteDC(dc:H)->i32;fn SelectObject(dc:H,o:H)->H;fn DeleteObject(o:H)->i32;
 fn CreateDIBSection(dc:H,info:*const BitmapInfo,usage:u32,bits:*mut H,section:H,offset:u32)->H;
}
struct Layer{hwnd:H,dc:H,bitmap:H,old:H,bits:H,width:u32,height:u32,frame:Option<(u32,u64)>,shown:bool,last:Option<(i32,i32,u8)>}
impl Layer{
 fn new(hwnd:H)->Result<Self,String>{let dc=unsafe{CreateCompatibleDC(null_mut())};if dc.is_null(){return Err(host::err("pet DC"))}Ok(Self{hwnd,dc,bitmap:null_mut(),old:null_mut(),bits:null_mut(),width:0,height:0,frame:None,shown:false,last:None})}
 fn clear_bitmap(&mut self){unsafe{if !self.old.is_null(){SelectObject(self.dc,self.old);}if !self.bitmap.is_null(){DeleteObject(self.bitmap);}}self.old=null_mut();self.bitmap=null_mut();self.bits=null_mut();self.width=0;self.height=0;self.frame=None;self.last=None;}
 fn bitmap(&mut self,width:u32,height:u32)->Result<(),String>{if width==self.width&&height==self.height&&!self.bits.is_null(){return Ok(())}if width==0||height==0||width>4096||height>4096{return Err("invalid pet frame dimensions".into())}self.clear_bitmap();let info=BitmapInfo{header:BitmapHeader{size:size_of::<BitmapHeader>() as u32,w:width as i32,h:-(height as i32),planes:1,bpp:32,compression:0,image_size:0,xppm:0,yppm:0,used:0,important:0},color:0};unsafe{self.bitmap=CreateDIBSection(null_mut(),&info,0,&mut self.bits,null_mut(),0);if self.bitmap.is_null()||self.bits.is_null(){self.clear_bitmap();return Err(host::err("pet DIB"))}let old=SelectObject(self.dc,self.bitmap);if old.is_null()||old as isize==-1{self.clear_bitmap();return Err(host::err("pet SelectObject"))}self.old=old;}self.width=width;self.height=height;Ok(())}
 fn show(&mut self,d:&Draw)->Result<(),String>{let f=&d.frame;let needed=(f.width as usize).checked_mul(f.height as usize).and_then(|v|v.checked_mul(4)).ok_or("pet frame overflow")?;if f.pixels.len()!=needed||!d.x.is_finite()||!d.y.is_finite(){return Err("bad pet frame".into())}
  self.bitmap(f.width,f.height)?;let key=(d.id,d.scale.to_bits());let changed=d.transient||self.frame!=Some(key);
  if changed{unsafe{copy_nonoverlapping(f.pixels.as_ptr(),self.bits.cast::<u8>(),needed);}self.frame=if d.transient{None}else{Some(key)};}
  let dst=((d.x.round() as i32).saturating_add(f.x),(d.y.round() as i32).saturating_add(f.y),d.alpha);if !changed&&self.last==Some(dst)&&self.shown&&host::is_visible(self.hwnd){return Ok(())}
  let pos=Point{x:dst.0,y:dst.1};let size=Size{w:f.width as i32,h:f.height as i32};let src=Point::default();let blend=Blend{op:0,flags:0,alpha:d.alpha,format:1};
  if unsafe{UpdateLayeredWindow(self.hwnd,null_mut(),&pos,&size,self.dc,&src,0,&blend,2)}==0{return Err(host::err("pet layered update"))}if !self.shown||!host::is_visible(self.hwnd){unsafe{host::ShowWindow(self.hwnd,4);}}self.shown=true;self.last=Some(dst);Ok(())
 }
 fn hide(&mut self){if self.shown{unsafe{host::ShowWindow(self.hwnd,0);}}self.shown=false;self.last=None;}
 fn reset(&mut self){self.frame=None;self.last=None;}
}
impl Drop for Layer{fn drop(&mut self){self.hide();self.clear_bitmap();unsafe{DeleteDC(self.dc);}}}
fn screen(p:(i32,i32))->Screen{unsafe{let monitor=MonitorFromPoint(Point{x:p.0,y:p.1},2);let mut info=MonitorInfo{size:size_of::<MonitorInfo>() as u32,monitor:Rect::default(),work:Rect::default(),flags:0};let (left,top,right,bottom)=if !monitor.is_null()&&GetMonitorInfoW(monitor,&mut info)!=0{(info.monitor.left,info.monitor.top,info.monitor.right,info.monitor.bottom)}else{(0,0,GetSystemMetrics(0).max(1),GetSystemMetrics(1).max(1))};let(mut x,mut y)=(96u32,96u32);let dpi=if !monitor.is_null()&&GetDpiForMonitor(monitor,0,&mut x,&mut y)>=0{f64::from(x)/96.}else{1.};Screen{key:monitor as usize,left,top,right,bottom,dpi}}}
impl MotionFrames for FrameCache{
 fn frame(&mut self,id:u32,scale:f64)->Result<Rc<Frame>,String>{FrameCache::frame(self,id,scale)}
 fn gait_pose(&mut self,id:u32,scale:f64)->Result<[f64;70],String>{FrameCache::gait_pose(self,id,scale)}
 fn smoothed_frame(&mut self,id:u32,pose:&[f64;70],scale:f64)->Result<Rc<Frame>,String>{FrameCache::smoothed_frame(self,id,pose,scale)}
 fn end_transition(&mut self){self.end_gait_transition();}
}
pub struct Pet{motion:Motion,cache:FrameCache,audio:AudioPlayer,cat:Layer,yarn:Layer,settings:Settings,audible:bool,settled:Option<SettledFrame>,settled_reused:bool}
impl Pet{
 pub fn new(cat:H,yarn:H)->Result<Self,String>{Ok(Self{motion:Motion::default(),cache:FrameCache::new(),audio:AudioPlayer::new(),cat:Layer::new(cat)?,yarn:Layer::new(yarn)?,settings:Settings::default(),audible:false,settled:None,settled_reused:false})}
 /// Pure presentation change. Next scheduled render applies the new alpha;
 /// neither the active animation nor exact frame/bake identities depend on it.
 pub fn set_opacity_live(&mut self,opacity:u8)->Result<(),String>{
  if !(10..=100).contains(&opacity){return Err("invalid pet opacity".into())}
  self.settings.opacity=opacity;Ok(())
 }
 pub fn config(&mut self,s:&Settings)->Result<(),String>{
  if s.coat>=15||!matches!(s.size,55|78|116)||!(10..=100).contains(&s.opacity){return Err("invalid pet settings".into())}
  let old=self.settings;if old==*s{return Ok(())}
  let target_changed=old.coat!=s.coat||old.size!=s.size;
  let motion_changed=old.coat!=s.coat||old.tight_options()!=s.tight_options();
  // Cancel stale work immediately, including settings edits while paused.
  // The next active render requests the real exact DPI/size target. Inactive
  // edits do not create a stale worker for the previous display or animal.
  if target_changed{
   self.settled=None;self.cache.cancel();self.cache.set_sleep_cache(false);
   if !s.baked{self.cache.clear();}
   self.cat.reset();self.yarn.reset();
  }
  if motion_changed{self.motion.configure(s.coat,TightFollow{enabled:s.tight_follow_enabled(),sit:s.tight_sit,prone:s.tight_prone,wake:s.tight_wake,rest:s.tight_rest,dizzy:s.tight_dizzy,board:s.tight_board});}
  self.cache.set_baked(s.baked);
  if old.size!=s.size&&s.baked{self.cache.defer_cold_bake();}
  self.settings=*s;
  if old.sounds&&!s.sounds{self.stop()}
  Ok(())
 }
 fn cue(&mut self,s:SoundCue){if s.stop_happy{self.audio.stop_happy();}if s.start_happy&&self.settings.sounds&&self.audible{self.audio.turn(self.settings.coat,2.6);}}
 pub fn render(&mut self,p:(i32,i32),t:f64,dt:f64)->Result<f64,String>{let sc=screen(self.motion.placement_screen_point(p,t,self.settings.size));if self.settings.baked{self.cache.set_target(self.settings.coat,sc.scale(self.settings.size));}let settings=self.settings;let cache=&mut self.cache;let step=self.motion.tick_with_frames(p,t,dt,sc,settings.coat,settings.size,settings.opacity,settings.sounds&&self.audible,&mut ReuseSettled{supply:&mut *cache,settled:self.settled.as_ref()})?;self.settled_reused=self.settled.as_ref().is_some_and(|s|s.same_draw(&step.cat));self.settled=if step.period==0.&&step.yarn.is_none(){SettledFrame::from_draw(&step.cat)}else{None};cache.set_sleep_cache(self.motion.deep_sleep());self.cue(step.cues);self.cat.show(&step.cat)?;if let Some(yarn)=step.yarn{let was_hidden=!self.yarn.shown;self.yarn.show(&yarn)?;if was_hidden{unsafe{SetWindowPos(self.cat.hwnd,-1isize as H,0,0,0,0,0x1|0x2|0x10|0x200);}}}else{self.yarn.hide();}Ok(step.period)}
 pub fn set_cap_hz(&mut self,hz:u32){self.motion.set_cap_hz(hz);}
 pub fn screen_key(&self)->Option<usize>{self.motion.screen_key()}
 pub fn play(&mut self,action:i32,t:f64){if let Some(cue)=self.motion.trigger(action,t){self.cue(cue);}}
 pub fn drag(&mut self,d:bool,t:f64){self.motion.set_drag(d,t);}
 pub fn reset(&mut self){self.settled=None;self.cache.set_sleep_cache(false);self.cache.end_gait_transition();self.motion.reset_screen();self.cat.reset();self.yarn.hide();self.yarn.reset();}
 // Retain exactly the displayed immutable legacy sleep frame and its DIB
 // within a 1 MiB combined cap; discard the rest of the realtime LRU.
 pub fn settle_static_sleep(&mut self)->bool{self.cache.end_gait_transition();self.cache.clear();if self.settled.is_none(){self.cat.clear_bitmap();}self.yarn.clear_bitmap();!self.settled_reused}
 pub fn clear(&mut self){self.settled=None;self.cache.end_gait_transition();self.cache.clear();self.cat.clear_bitmap();self.yarn.clear_bitmap();}
 pub fn release_render_resources(&mut self){self.cache.end_gait_transition();self.cache.release_native();}
 pub fn hide(&mut self){self.cat.hide();self.yarn.hide();}
 pub fn stop(&mut self){self.audio.reset_device();self.motion.stop_happy();}
 pub fn cancel_bake(&mut self){self.cache.cancel();}
 pub fn poll_bake(&mut self)->BakeStatus{self.cache.poll()}
 pub fn bake_delay_remaining(&self)->Option<std::time::Duration>{self.cache.bake_delay_remaining()}
 pub fn rest_observed(&self)->bool{self.motion.rest_observed()}
 pub fn deep_sleep(&self)->bool{self.motion.deep_sleep()}
 pub fn diagnostic_cache(&self)->(usize,usize){self.cache.diagnostic_cache()}
 pub fn state(&self)->PetState{PetState{x:self.motion.last.0,y:self.motion.last.1,drag:self.motion.drag as i32,dpi:self.motion.dpi}}
 pub fn set_audible(&mut self,value:bool){if self.audible&&!value{self.stop();}self.audible=value;}
 pub fn preview_sound(&mut self,coat:u8,t:f64){if coat<15&&self.settings.sounds&&self.audible{self.audio.call(coat,true,t,true);}}
 pub fn trim_audio(&mut self){self.audio.trim_idle();}
 pub fn reset_audio_device(&mut self){self.audio.reset_device();self.motion.stop_happy();}
 pub fn volume(&mut self,up:bool,audible:bool,t:f64){self.set_audible(audible);if self.motion.drag{return}self.play(14,t);if self.settings.sounds&&self.audible{self.audio.call(self.settings.coat,up,t,audible);}}
}
impl Drop for Pet{fn drop(&mut self){self.cache.cancel();self.stop();self.hide();}}
