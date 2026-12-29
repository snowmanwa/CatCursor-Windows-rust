//! Opaque C++ animation engine. All calls remain on the Windows UI thread.
use std::{ffi::c_void, marker::PhantomData, ptr::{self,NonNull}, rc::Rc};
#[repr(C)] #[derive(Default,Clone,Copy)] pub struct BakeStatus {pub state:i32,pub total:i32,pub done:i32,pub coat:i32,pub scale:f64}
#[repr(C)] #[derive(Default,Clone,Copy)] pub struct PetState {pub x:i32,pub y:i32,pub drag:i32,pub dpi:f64}
extern "C" {
 fn cc_pet_new(out:*mut *mut c_void)->i32;
 fn cc_pet_free(p:*mut c_void);
 fn cc_pet_init(p:*mut c_void,cat:*mut c_void,yarn:*mut c_void)->i32;
 fn cc_pet_config(p:*mut c_void,coat:i32,size:i32,opacity:i32,shapes:i32,sounds:i32,baked:i32)->i32;
 fn cc_pet_render(p:*mut c_void,x:i32,y:i32,t:f64,dt:f64,period:*mut f64)->i32;
 fn cc_pet_play(p:*mut c_void,action:i32,t:f64)->i32;
 fn cc_pet_drag(p:*mut c_void,held:i32,t:f64)->i32;
 fn cc_pet_reset(p:*mut c_void)->i32;
 fn cc_pet_clear(p:*mut c_void)->i32;
 fn cc_pet_hide(p:*mut c_void)->i32;
 fn cc_pet_stop_sounds(p:*mut c_void)->i32;
 fn cc_pet_volume(p:*mut c_void,up:i32,audible:i32,t:f64)->i32;
 fn cc_pet_bake_poll(p:*mut c_void,status:*mut BakeStatus)->i32;
 fn cc_pet_cancel_bake(p:*mut c_void)->i32;
 fn cc_pet_get_state(p:*mut c_void,state:*mut PetState)->i32;
 pub fn cc_cursor_create(shape:i32,n:i32,out:*mut *mut c_void)->i32;
 pub fn cc_cursor_rasterize(shape:i32,n:i32,pixels:*mut u32,capacity_pixels:u32)->i32;
 fn cc_last_error(p:*mut c_void,dst:*mut u8,cap:u32)->u32;
 fn cc_volume_new(hwnd:*mut c_void,out:*mut *mut c_void)->i32;
 fn cc_volume_free(p:*mut c_void);
 fn cc_volume_reattach(p:*mut c_void)->i32;
 fn cc_volume_audible(p:*mut c_void)->i32;
}
fn err(p:*mut c_void,code:i32)->String {let mut b=[0u8;512];unsafe{cc_last_error(p,b.as_mut_ptr(),b.len() as u32);};let n=b.iter().position(|x|*x==0).unwrap_or(b.len());format!("native engine {code}: {}",String::from_utf8_lossy(&b[..n]))}
fn check(p:*mut c_void,code:i32)->Result<(),String>{if code==0{Ok(())}else{Err(err(p,code))}}
// !Send and !Sync: Direct2D/WIC/GDI handles and C++ COM resources stay thread-confined.
pub struct Pet {p:NonNull<c_void>,_thread:PhantomData<Rc<()>>}
impl Pet{
 fn p(&self)->*mut c_void{self.p.as_ptr()}
 pub fn new(cat:*mut c_void,yarn:*mut c_void)->Result<Self,String>{unsafe{let mut p=ptr::null_mut();check(p,cc_pet_new(&mut p))?;let s=Self{p:NonNull::new(p).ok_or("null pet handle")?,_thread:PhantomData};check(s.p(),cc_pet_init(s.p(),cat,yarn))?;Ok(s)}}
 pub fn config(&mut self,s:&crate::config::Settings)->Result<(),String>{unsafe{check(self.p(),cc_pet_config(self.p(),i32::from(s.coat),i32::from(s.size),i32::from(s.opacity),s.shapes as i32,s.sounds as i32,s.baked as i32))}}
 pub fn render(&mut self,p:(i32,i32),t:f64,dt:f64)->Result<f64,String>{unsafe{let mut period=0.;check(self.p(),cc_pet_render(self.p(),p.0,p.1,t,dt,&mut period))?;if !period.is_finite()||period<0.{return Err("invalid renderer period".into())}Ok(period)}}
 pub fn play(&mut self,action:i32,t:f64){unsafe{let _=cc_pet_play(self.p(),action,t);}}
 pub fn drag(&mut self,d:bool,t:f64){unsafe{let _=cc_pet_drag(self.p(),d as i32,t);}}
 pub fn reset(&mut self){unsafe{let _=cc_pet_reset(self.p());}}
 pub fn clear(&mut self){unsafe{let _=cc_pet_clear(self.p());}}
 pub fn hide(&mut self){unsafe{let _=cc_pet_hide(self.p());}}
 pub fn stop(&mut self){unsafe{let _=cc_pet_stop_sounds(self.p());}}
 pub fn cancel_bake(&mut self){unsafe{let _=cc_pet_cancel_bake(self.p());}}
 pub fn poll_bake(&mut self)->BakeStatus{unsafe{let mut s=BakeStatus::default();let _=cc_pet_bake_poll(self.p(),&mut s);s}}
 pub fn state(&self)->PetState{unsafe{let mut s=PetState::default();let _=cc_pet_get_state(self.p(),&mut s);s}}
 pub fn volume(&mut self,up:bool,audible:bool,t:f64){unsafe{let _=cc_pet_volume(self.p(),up as i32,audible as i32,t);}}
}
impl Drop for Pet{fn drop(&mut self){unsafe{cc_pet_free(self.p());}}}
pub struct Volume{p:NonNull<c_void>,_thread:PhantomData<Rc<()>>}
impl Volume{pub fn new(hwnd:*mut c_void)->Option<Self>{unsafe{let mut p=ptr::null_mut();if cc_volume_new(hwnd,&mut p)!=0{return None}Some(Self{p:NonNull::new(p)?,_thread:PhantomData})}}pub fn reattach(&mut self){unsafe{let _=cc_volume_reattach(self.p.as_ptr());}}pub fn audible(&self)->bool{unsafe{cc_volume_audible(self.p.as_ptr())!=0}}}
impl Drop for Volume{fn drop(&mut self){unsafe{cc_volume_free(self.p.as_ptr());}}}
