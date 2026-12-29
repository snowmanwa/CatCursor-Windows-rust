//! Local, read-only mouse and precision-touchpad observation. No hooks or injection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputEvent { Move, LeftDown, LeftUp, RightDown, MiddleDown, Wheel { delta: i16, horizontal: bool }, TouchScroll }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputAction { PawLeft, PawRight, PawBoth, Roll, DragStart, Drop }
#[derive(Debug, Default, PartialEq, Eq)]
pub struct InputEffects { pub dirty: bool, pub actions: Vec<InputAction> }
impl InputEffects { fn action(&mut self,a:InputAction){self.dirty=true;self.actions.push(a);} }
#[derive(Debug, Default)]
pub struct InputState {pub held:bool,pub dragging:bool,pub paused:bool,down:Option<(i32,i32)>,last_cursor:Option<(i32,i32)>}
impl InputState {
    pub fn set_paused(&mut self,paused:bool){self.paused=paused;self.held=false;self.dragging=false;self.down=None;self.last_cursor=None;}
    pub fn reset(&mut self){self.set_paused(self.paused);}
    pub fn cursor_changed(&self,p:(i32,i32))->bool{self.last_cursor!=Some(p)}
    fn cursor(&mut self,p:(i32,i32),e:&mut InputEffects){if self.cursor_changed(p){self.last_cursor=Some(p);e.dirty=true;}}
    fn release(&mut self,e:&mut InputEffects){if self.held{e.dirty=true;}self.held=false;self.down=None;if self.dragging{self.dragging=false;e.action(InputAction::Drop);}}
    fn maybe_drag(&mut self,p:(i32,i32),e:&mut InputEffects){if !self.held||self.dragging{return;}if let Some(q)=self.down{let dx=f64::from(p.0)-f64::from(q.0);let dy=f64::from(p.1)-f64::from(q.1);if dx*dx+dy*dy>=9.0{self.dragging=true;e.action(InputAction::DragStart);}}}
    pub fn apply(&mut self,event:InputEvent,now:f64,cursor:(i32,i32))->InputEffects{
        let mut e=InputEffects::default();if self.paused{return e;}self.cursor(cursor,&mut e);
        match event{
            InputEvent::Move=>{}, // Original tests drag threshold at the next scheduled render, not every raw packet.
            InputEvent::LeftDown=>{self.held=true;self.down=Some(cursor);e.action(InputAction::PawLeft);},
            InputEvent::LeftUp=>self.release(&mut e),InputEvent::RightDown=>e.action(InputAction::PawRight),InputEvent::MiddleDown=>e.action(InputAction::PawBoth),InputEvent::Wheel{delta:0,..}=>{},
            InputEvent::Wheel{..}|InputEvent::TouchScroll=>{if now.is_finite(){e.action(InputAction::Roll);}} // Motion owns the active-roll gate, including interruptions.
        }e
    }
    pub fn sample(&mut self,cursor:(i32,i32),left_pressed:Option<bool>)->InputEffects{let mut e=InputEffects::default();if self.paused{return e;}self.cursor(cursor,&mut e);if left_pressed==Some(false){self.release(&mut e);}else{self.maybe_drag(cursor,&mut e);}e}
}
#[derive(Debug,Default)]
pub struct TwoFingerScroll{previous:Option<[(f64,f64);2]>,last:f64,start:f64,acc:(f64,f64)}
impl TwoFingerScroll{
    pub fn reset(&mut self){*self=Self::default();}
    pub fn feed(&mut self,contacts:&[(f64,f64)],t:f64)->bool{
        if contacts.len()!=2||!t.is_finite()||contacts.iter().any(|(x,y)|!x.is_finite()||!y.is_finite()){self.reset();return false;}
        let p=[contacts[0],contacts[1]];let Some(q)=self.previous else{self.previous=Some(p);self.last=t;self.start=t;return false;};let d=|a:(f64,f64),b:(f64,f64)|(a.0-b.0).hypot(a.1-b.1);
        if t<self.last||t-self.last>=0.12||t-self.start>0.5{self.previous=Some(p);self.last=t;self.start=t;self.acc=(0.,0.);return false;}
        self.previous=Some(p);self.last=t;let dx=(p[0].0+p[1].0-q[0].0-q[1].0)*0.5;let dy=(p[0].1+p[1].1-q[0].1-q[1].1)*0.5;
        if dx.abs()>=0.25||dy.abs()>=0.25||(d(p[0],p[1])-d(q[0],q[1])).abs()>1.5*dx.hypot(dy)+0.006{self.acc=(0.,0.);self.start=t;return false;}
        self.acc.0+=dx;self.acc.1+=dy;if self.acc.0.abs()>=0.04||self.acc.1.abs()>=0.04{self.acc=(0.,0.);self.start=t;true}else{false}
    }
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn clicks_drag_release_pause(){let mut s=InputState::default();assert_eq!(s.apply(InputEvent::LeftDown,0.,(10,10)).actions,vec![InputAction::PawLeft]);assert_eq!(s.apply(InputEvent::LeftDown,0.01,(10,10)).actions,vec![InputAction::PawLeft]);assert!(s.apply(InputEvent::Move,0.02,(14,10)).actions.is_empty());assert!(s.sample((12,10),Some(true)).actions.is_empty());assert_eq!(s.sample((13,10),Some(true)).actions,vec![InputAction::DragStart]);assert!(s.sample((13,10),None).actions.is_empty());assert!(s.dragging);assert_eq!(s.sample((13,10),Some(false)).actions,vec![InputAction::Drop]);s.set_paused(true);assert!(!s.apply(InputEvent::RightDown,1.,(0,0)).dirty);}
    #[test]fn scroll_intents_and_directions(){let mut s=InputState::default();assert_eq!(s.apply(InputEvent::Wheel{delta:-1,horizontal:true},1.,(0,0)).actions,vec![InputAction::Roll]);assert_eq!(s.apply(InputEvent::TouchScroll,1.1,(0,0)).actions,vec![InputAction::Roll]);assert_eq!(s.apply(InputEvent::TouchScroll,1.7,(0,0)).actions,vec![InputAction::Roll]);assert!(s.apply(InputEvent::Move,1.8,(0,0)).actions.is_empty());}
    #[test]fn ptp_real_motion_and_no_pinch(){let mut p=TwoFingerScroll::default();assert!(!p.feed(&[(0.2,0.3),(0.4,0.3)],1.));assert!(!p.feed(&[(0.2,0.32),(0.4,0.32)],1.02));assert!(p.feed(&[(0.2,0.35),(0.4,0.35)],1.04));p.reset();assert!(!p.feed(&[(0.2,0.3),(0.4,0.3)],2.));assert!(!p.feed(&[(0.1,0.3),(0.5,0.3)],2.02));assert!(!p.feed(&[(0.1,0.5),(0.5,0.5)],2.5));assert!(!p.feed(&[(0.1,0.5)],2.52));}
}
#[cfg(windows)]mod win{
use super::{InputEvent,TwoFingerScroll};use std::{collections::HashMap,mem::{size_of,offset_of},ptr,slice};
use windows::{core::Result,Win32::{Foundation::{HANDLE,HWND},Devices::HumanInterfaceDevice::*,UI::{Input::*,WindowsAndMessaging::*}}};
const MAX_INPUT:usize=1024*1024;const MAX_PREP:usize=64*1024;
fn words(n:usize)->usize{(n+size_of::<usize>()-1)/size_of::<usize>()}
fn register(hwnd:HWND,page:u16,usage:u16,on:bool)->Result<()>{let flags=if on{RAWINPUTDEVICE_FLAGS(RIDEV_INPUTSINK.0|RIDEV_DEVNOTIFY.0)}else{RIDEV_REMOVE};let d=RAWINPUTDEVICE{usUsagePage:page,usUsage:usage,dwFlags:flags,hwndTarget:if on{hwnd}else{HWND::default()}};unsafe{RegisterRawInputDevices(&[d],size_of::<RAWINPUTDEVICE>() as u32)}}
#[derive(Clone,Copy)]struct Axis{min:i32,max:i32,bits:u16}
impl Axis{fn normalize(self,v:u32)->Option<f64>{let value=if self.min<0&&(1..32).contains(&self.bits){let sh=32-self.bits;((v<<sh) as i32>>sh) as f64}else if self.min<0{f64::from(v as i32)}else{f64::from(v)};let n=(value-f64::from(self.min))/(f64::from(self.max)-f64::from(self.min));if(-0.01..=1.01).contains(&n){Some(n.clamp(0.,1.))}else{None}}}
struct PtpDevice{data:Vec<usize>,links:u16,report_len:usize,x:Axis,y:Axis,scroll:TwoFingerScroll}
impl PtpDevice{
fn new(h:HANDLE)->Option<Self>{if h.is_invalid(){return None;}let mut n=0u32;let r=unsafe{GetRawInputDeviceInfoW(h,RIDI_PREPARSEDDATA,None,&mut n)};if r==u32::MAX||n==0||(n as usize)>MAX_PREP{return None;}let mut data=vec![0usize;words(n as usize)];let got=unsafe{GetRawInputDeviceInfoW(h,RIDI_PREPARSEDDATA,Some(data.as_mut_ptr().cast()),&mut n)};if got==u32::MAX||got==0||(got as usize)>data.len()*size_of::<usize>(){return None;}
let pp=PHIDP_PREPARSED_DATA(data.as_ptr() as isize);let mut caps=HIDP_CAPS::default();if unsafe{HidP_GetCaps(pp,&mut caps)}!=HIDP_STATUS_SUCCESS||caps.UsagePage!=0x0d||caps.Usage!=0x05||caps.NumberLinkCollectionNodes>256||caps.InputReportByteLength==0{return None;}
let mut n=caps.NumberInputValueCaps;if n>2048{return None;}let mut vc=vec![HIDP_VALUE_CAPS::default();usize::from(n)];let mut x=None;let mut y=None;
if n>0&&unsafe{HidP_GetValueCaps(HidP_Input,vc.as_mut_ptr(),&mut n,pp)}==HIDP_STATUS_SUCCESS{for c in vc.iter().take(usize::from(n)){if c.UsagePage!=1||c.LogicalMax<=c.LogicalMin{continue;}let(lo,hi)=unsafe{if c.IsRange.0!=0{(c.Anonymous.Range.UsageMin,c.Anonymous.Range.UsageMax)}else{let u=c.Anonymous.NotRange.Usage;(u,u)}};let a=Axis{min:c.LogicalMin,max:c.LogicalMax,bits:c.BitSize};if lo<=0x30&&hi>=0x30&&x.is_none(){x=Some(a);}if lo<=0x31&&hi>=0x31&&y.is_none(){y=Some(a);}}}
let fallback=Axis{min:0,max:4096,bits:16};Some(Self{data,links:caps.NumberLinkCollectionNodes,report_len:usize::from(caps.InputReportByteLength),x:x.unwrap_or(fallback),y:y.unwrap_or(fallback),scroll:TwoFingerScroll::default()})}
fn report(&mut self,r:&mut[u8],now:f64)->bool{if r.len()!=self.report_len{self.scroll.reset();return false;}let pp=PHIDP_PREPARSED_DATA(self.data.as_ptr() as isize);let mut points=[(0.,0.);2];let mut count=0usize;
for link in 1..self.links{let mut usages=[0u16;16];let mut n=16u32;if unsafe{HidP_GetUsages(HidP_Input,0x0d,link,usages.as_mut_ptr(),&mut n,pp,r)}!=HIDP_STATUS_SUCCESS||!usages.iter().take(n as usize).any(|u|*u==0x42){continue;}let(mut x,mut y)=(0u32,0u32);if unsafe{HidP_GetUsageValue(HidP_Input,1,link,0x30,&mut x,pp,r)}!=HIDP_STATUS_SUCCESS||unsafe{HidP_GetUsageValue(HidP_Input,1,link,0x31,&mut y,pp,r)}!=HIDP_STATUS_SUCCESS{continue;}let(Some(x),Some(y))=(self.x.normalize(x),self.y.normalize(y))else{self.scroll.reset();return false;};if count==2{self.scroll.reset();return false;}points[count]=(x,y);count+=1;}
self.scroll.feed(&points[..count],now)}
}
pub struct RawInput{hwnd:HWND,enabled:bool,mouse_registered:bool,ptp_registered:bool,raw:Vec<usize>,devices:HashMap<usize,Option<PtpDevice>>}
impl RawInput{
pub fn new(hwnd:HWND)->Self{Self{hwnd,enabled:false,mouse_registered:false,ptp_registered:false,raw:Vec::new(),devices:HashMap::new()}}
pub fn touchpad_available(&self)->bool{self.ptp_registered&&self.enabled}
pub fn listen(&mut self,on:bool)->Result<()>{if on{if !self.mouse_registered{register(self.hwnd,1,2,true)?;self.mouse_registered=true;}self.enabled=true;if !self.ptp_registered{self.ptp_registered=register(self.hwnd,0x0d,0x05,true).is_ok();}}else{self.enabled=false;self.devices.clear();self.raw.clear();self.raw.shrink_to_fit();if self.ptp_registered&&register(self.hwnd,0x0d,0x05,false).is_ok(){self.ptp_registered=false;}if self.mouse_registered{register(self.hwnd,1,2,false)?;self.mouse_registered=false;}}Ok(())}
pub fn device_change(&mut self,h:HANDLE){self.devices.remove(&(h.0 as usize));}
pub fn dispatch(&mut self,h:HRAWINPUT,now:f64)->Vec<InputEvent>{let mut events=Vec::new();if !self.enabled{return events;}let hs=size_of::<RAWINPUTHEADER>();let off=offset_of!(RAWINPUT,data);let mut n=0u32;
if unsafe{GetRawInputData(h,RID_INPUT,None,&mut n,hs as u32)}!=0||(n as usize)<hs||(n as usize)>MAX_INPUT{return events;}
self.raw.resize(words(n as usize),0);let got=unsafe{GetRawInputData(h,RID_INPUT,Some(self.raw.as_mut_ptr().cast()),&mut n,hs as u32)};if got==u32::MAX||(got as usize)<hs||(got as usize)>self.raw.len()*size_of::<usize>(){return events;}
let header=unsafe{ptr::read_unaligned(self.raw.as_ptr().cast::<RAWINPUTHEADER>())};let len=header.dwSize as usize;if len<off||len>got as usize{return events;}
let bytes=unsafe{slice::from_raw_parts_mut(self.raw.as_mut_ptr().cast::<u8>(),len)};let payload=&mut bytes[off..];
if header.dwType==RIM_TYPEMOUSE.0{if payload.len()<size_of::<RAWMOUSE>(){return events;}let m=unsafe{ptr::read_unaligned(payload.as_ptr().cast::<RAWMOUSE>())};let b=unsafe{m.Anonymous.Anonymous};let f=u32::from(b.usButtonFlags);
if m.lLastX!=0||m.lLastY!=0||m.usFlags.0&MOUSE_MOVE_ABSOLUTE.0!=0{events.push(InputEvent::Move);}if f&RI_MOUSE_LEFT_BUTTON_DOWN!=0{events.push(InputEvent::LeftDown);}if f&RI_MOUSE_LEFT_BUTTON_UP!=0{events.push(InputEvent::LeftUp);}if f&RI_MOUSE_RIGHT_BUTTON_DOWN!=0{events.push(InputEvent::RightDown);}if f&RI_MOUSE_MIDDLE_BUTTON_DOWN!=0{events.push(InputEvent::MiddleDown);}if f&RI_MOUSE_WHEEL!=0{events.push(InputEvent::Wheel{delta:b.usButtonData as i16,horizontal:false});}if f&RI_MOUSE_HWHEEL!=0{events.push(InputEvent::Wheel{delta:b.usButtonData as i16,horizontal:true});}
}else if header.dwType==RIM_TYPEHID.0&&self.ptp_registered{let start=offset_of!(RAWHID,bRawData);if payload.len()<start{return events;}let size=u32::from_ne_bytes(payload[..4].try_into().unwrap()) as usize;let count=u32::from_ne_bytes(payload[4..8].try_into().unwrap()) as usize;if size==0||count==0||count>256{return events;}let Some(end)=size.checked_mul(count).and_then(|s|s.checked_add(start))else{return events;};if end>payload.len(){return events;}let key=header.hDevice.0 as usize;let dev=self.devices.entry(key).or_insert_with(||PtpDevice::new(header.hDevice));if let Some(dev)=dev{for report in payload[start..end].chunks_exact_mut(size){if dev.report(report,now){events.push(InputEvent::TouchScroll);}}}}
events}
}
impl Drop for RawInput{fn drop(&mut self){let _=self.listen(false);}}
}
#[cfg(windows)]pub use win::RawInput;
