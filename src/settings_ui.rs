use crate::{config::{Settings,PointerMode,RateMode,COAT_ZH,COAT_EN,COAT_COUNT},modern_settings::{self,ThemeOp,ThemeOutcome,ThemeStatus}};
use std::{ffi::c_void,io,ptr};
use windows::Win32::{Foundation::{HINSTANCE,HWND,WPARAM,LPARAM},UI::WindowsAndMessaging::MSG};
pub const SETTINGS_MESSAGE:u32=0x8008;
const DIALOG:usize=300;
const COAT:i32=1001;const SIZE:i32=1002;const OPACITY:i32=1003;const OPACITY_TEXT:i32=1004;
const POINTER:i32=1005;const SHAPES:i32=1006;const SOUNDS:i32=1007;const BAKED:i32=1008;
const STARTUP:i32=1009;const PAUSE:i32=1010;const CLOSE:i32=1011;const HINT:i32=1012;
const LANGUAGE:i32=1013;const L_LANGUAGE:i32=1014;const L_COAT:i32=1015;const L_SIZE:i32=1016;const L_OPACITY:i32=1017;const L_POINTER:i32=1018;const UPDATES:i32=1019;const RATE:i32=1020;const L_RATE:i32=1021;const AUTO_QUIET:i32=1022;
const ENHANCED:i32=1023;const CURSOR_THEME:i32=1024;const RESTORE_CURSOR:i32=1025;const CURSOR_THEME_STATUS:i32=1026;const DISABLE_EXTRAS:i32=1027;const THEME_PENDING:&str="ChasePaw.CursorThemePending";const TIGHT_FIRST:i32=1030;const TIGHT_LAST:i32=1036;
const GWLP_USERDATA:i32=-21;const DWLP_USER:i32=(2*std::mem::size_of::<isize>()) as i32;
const WM_INITDIALOG:u32=0x0110;const WM_COMMAND:u32=0x0111;const WM_HSCROLL:u32=0x0114;const WM_CLOSE:u32=0x0010;const WM_DESTROY:u32=0x0002;const WM_NCDESTROY:u32=0x0082;
const CB_ADDSTRING:u32=0x0143;const CB_GETCURSEL:u32=0x0147;const CB_RESETCONTENT:u32=0x014b;const CB_SETCURSEL:u32=0x014e;
const TBM_GETPOS:u32=0x0400;const TBM_SETPOS:u32=0x0405;const TBM_SETRANGE:u32=0x0406;
type Raw=*mut c_void;
#[repr(C)] struct Icc {size:u32,classes:u32}
#[link(name="comctl32")] extern "system" { fn InitCommonControlsEx(p:*const Icc)->i32; }
#[link(name="user32")] extern "system" {
 fn CreateDialogParamW(instance:Raw,template:*const u16,owner:Raw,proc:Option<unsafe extern "system" fn(Raw,u32,usize,isize)->isize>,param:isize)->Raw;
 fn GetWindowLongPtrW(hwnd:Raw,index:i32)->isize;
 fn SetWindowLongPtrW(hwnd:Raw,index:i32,value:isize)->isize;
 fn SetWindowTextW(hwnd:Raw,text:*const u16)->i32;
 fn SetDlgItemTextW(hwnd:Raw,id:i32,text:*const u16)->i32;
 fn SendDlgItemMessageW(hwnd:Raw,id:i32,msg:u32,w:usize,l:isize)->isize;
 fn GetDlgItem(hwnd:Raw,id:i32)->Raw;
 fn CheckDlgButton(hwnd:Raw,id:i32,state:u32)->i32;
 fn IsDlgButtonChecked(hwnd:Raw,id:i32)->u32;
 fn EnableWindow(hwnd:Raw,enabled:i32)->i32;
 fn PostMessageW(hwnd:Raw,msg:u32,w:usize,l:isize)->i32;
 fn GetPropW(hwnd:Raw,name:*const u16)->Raw;
 fn SetPropW(hwnd:Raw,name:*const u16,data:Raw)->i32;
 fn RemovePropW(hwnd:Raw,name:*const u16)->Raw;
 fn DestroyWindow(hwnd:Raw)->i32;
 fn IsWindow(hwnd:Raw)->i32;
 fn ShowWindow(hwnd:Raw,command:i32)->i32;
 fn SetForegroundWindow(hwnd:Raw)->i32;
 fn IsDialogMessageW(hwnd:Raw,msg:*mut MSG)->i32;
}
fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain(std::iter::once(0)).collect()}
fn tr<'a>(en:bool,zh:&'a str,eng:&'a str)->&'a str {if en{eng}else{zh}}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum SettingAction {Coat(u8),Size(u16),Opacity(u8),Pointer(PointerMode),Shapes(bool),Sounds(bool),Baked(bool),Startup(bool),Updates(bool),English(bool),Pause,Closed(HWND),Rate(RateMode),AutoQuiet(bool),Tight(usize,bool),Enhanced(bool),DisableExtras}
impl SettingAction {
 pub fn decode(w:WPARAM,l:LPARAM)->Option<Self>{let n=l.0;let b=n!=0;match w.0{1 if (0..COAT_COUNT as isize).contains(&n)=>Some(Self::Coat(n as u8)),2 if matches!(n,55|78|116)=>Some(Self::Size(n as u16)),3 if (10..=100).contains(&n)=>Some(Self::Opacity(n as u8)),4 if (0..=2).contains(&n)=>Some(Self::Pointer(PointerMode::from_index(n as i32))),5=>Some(Self::Shapes(b)),6=>Some(Self::Sounds(b)),7=>Some(Self::Baked(b)),8=>Some(Self::Startup(b)),9=>Some(Self::Updates(b)),10=>Some(Self::English(b)),11=>Some(Self::Pause),12=>Some(Self::Closed(HWND(n as Raw))),13 if (0..=2).contains(&n)=>Some(Self::Rate(RateMode::from_index(n as i32))),14=>Some(Self::AutoQuiet(b)),17..=23=>Some(Self::Tight(w.0-17,b)),26 if matches!(n,0|1)=>Some(Self::Enhanced(b)),28 if n==0=>Some(Self::DisableExtras),_=>None}}
 pub fn apply(&self,s:&mut Settings)->bool{let before=*s;match *self{Self::Coat(v) if usize::from(v)<COAT_COUNT=>s.coat=v,Self::Size(v) if matches!(v,55|78|116)=>s.size=v,Self::Opacity(v)=>s.opacity=v.clamp(10,100),Self::Pointer(v)=>s.pointer=v,Self::Shapes(v)=>s.shapes=v,Self::Sounds(v)=>s.sounds=v,Self::Baked(v)=>s.set_cache_mode(if v{1}else{0}),Self::Updates(v)=>s.updates=v,Self::English(v)=>s.english=v,Self::Rate(v)=>s.rate=v,Self::AutoQuiet(v)=>s.auto_quiet=v,Self::Enhanced(v)=>s.enhanced_interaction=v,Self::DisableExtras=>s.disable_extras(),Self::Tight(i,v) if s.tight_available()&&(i==0||s.tight_follow)=>s.set_tight_option(i,v),_=>{}}before!=*s}
}
unsafe fn set_text(h:Raw,id:i32,s:&str){let a=wide(s);SetDlgItemTextW(h,id,a.as_ptr());}
unsafe fn combo(h:Raw,id:i32,items:&[&str]){SendDlgItemMessageW(h,id,CB_RESETCONTENT,0,0);for s in items{let a=wide(s);SendDlgItemMessageW(h,id,CB_ADDSTRING,0,a.as_ptr() as isize);}}
unsafe fn selection(h:Raw,id:i32,selection:usize){SendDlgItemMessageW(h,id,CB_SETCURSEL,selection,0);}
unsafe fn check(h:Raw,id:i32,on:bool){CheckDlgButton(h,id,u32::from(on));}
unsafe fn post(h:Raw,action:usize,value:isize){let owner=GetWindowLongPtrW(h,GWLP_USERDATA) as Raw;if !owner.is_null(){PostMessageW(owner,SETTINGS_MESSAGE,action,value);}}
unsafe fn theme_pending(h:Raw)->Option<(ThemeOp,u32)>{modern_settings::decode_theme_request(GetPropW(h,wide(THEME_PENDING).as_ptr())as isize)}
unsafe fn theme_controls_enabled(h:Raw,on:bool){for id in [CURSOR_THEME,RESTORE_CURSOR,POINTER]{EnableWindow(GetDlgItem(h,id),on as i32);}}
unsafe fn post_cursor_theme(h:Raw,op:ThemeOp){
 if theme_pending(h).is_some(){return}
 let owner=GetWindowLongPtrW(h,GWLP_USERDATA)as Raw;
 if !owner.is_null(){if let Some(serial)=modern_settings::next_theme_serial(){if let Some(raw)=modern_settings::encode_theme_request(op,serial){if SetPropW(h,wide(THEME_PENDING).as_ptr(),raw as Raw)!=0{
   if PostMessageW(owner,SETTINGS_MESSAGE,modern_settings::THEME_REQUEST,raw)!=0{theme_controls_enabled(h,false);let en=SendDlgItemMessageW(h,LANGUAGE,CB_GETCURSEL,0,0)==1;set_text(h,CURSOR_THEME_STATUS,tr(en,"等待确认或恢复完成…","Waiting for confirmation or recovery…"));return}
   RemovePropW(h,wide(THEME_PENDING).as_ptr());
 }}}}
 // No optimistic native checkmark; blocked posts leave the committed value intact.
 let en=SendDlgItemMessageW(h,LANGUAGE,CB_GETCURSEL,0,0)==1;
 set_text(h,CURSOR_THEME_STATUS,tr(en,"发送请求失败，请重试。","Could not send theme request. Retry."));
}
unsafe extern "system" fn dialog_proc(h:Raw,msg:u32,wp:usize,lp:isize)->isize{
 if msg==WM_INITDIALOG{SetWindowLongPtrW(h,GWLP_USERDATA,lp);SetWindowLongPtrW(h,DWLP_USER,0);SendDlgItemMessageW(h,OPACITY,TBM_SETRANGE,1,(100<<16)|10);return 1;}
 if msg==WM_CLOSE{DestroyWindow(h);return 1;}
 if msg==WM_DESTROY{post(h,12,h as isize);return 1;}
 if msg==WM_NCDESTROY{RemovePropW(h,wide(THEME_PENDING).as_ptr());SetWindowLongPtrW(h,GWLP_USERDATA,0);return 0;}
 if GetWindowLongPtrW(h,DWLP_USER)!=0{return 0;}
 if msg==WM_HSCROLL&&lp as Raw==GetDlgItem(h,OPACITY){let v=SendDlgItemMessageW(h,OPACITY,TBM_GETPOS,0,0).clamp(10,100);set_text(h,OPACITY_TEXT,&format!("{}%",v));post(h,3,v);return 1;}
 if msg!=WM_COMMAND{return 0;}
 let id=(wp&0xffff) as i32;let code=((wp>>16)&0xffff) as u16;
 if code==1{let v=SendDlgItemMessageW(h,id,CB_GETCURSEL,0,0);if v<0{return 0;}match id{COAT if v<COAT_COUNT as isize=>post(h,1,v),SIZE if v<3=>post(h,2,[55isize,78,116][v as usize]),POINTER if v<3&&theme_pending(h).is_none()=>post(h,4,v),LANGUAGE if v<2=>post(h,10,v),RATE if v<3=>post(h,13,v),_=>return 0}return 1;}
 if code==0{let v=if IsDlgButtonChecked(h,id)==1{1}else{0};match id{CURSOR_THEME=>{post_cursor_theme(h,if v==1{ThemeOp::Disable}else{ThemeOp::Enable});},RESTORE_CURSOR=>{post_cursor_theme(h,ThemeOp::Recover);},SHAPES=>post(h,5,v),SOUNDS=>post(h,6,v),BAKED=>post(h,7,v),STARTUP=>post(h,8,v),UPDATES=>post(h,9,v),AUTO_QUIET=>post(h,14,v),ENHANCED=>post(h,26,v),DISABLE_EXTRAS=>post(h,28,0),TIGHT_FIRST..=TIGHT_LAST=>post(h,17+(id-TIGHT_FIRST)as usize,v),PAUSE=>post(h,11,0),CLOSE|2=>{DestroyWindow(h);},_=>return 0}return 1;}
 0
}
pub struct SettingsDialog {hwnd:HWND,owner:HWND,populated:bool,english:bool,theme_enabled:bool,cursor_theme_status:ThemeStatus,theme_failed:bool}
impl SettingsDialog {
 pub fn open(instance:HINSTANCE,owner:HWND,s:&Settings,paused:bool,startup:bool,hint:&str)->io::Result<Self>{unsafe{
  let icc=Icc{size:std::mem::size_of::<Icc>() as u32,classes:0x4004};if InitCommonControlsEx(&icc)==0{return Err(io::Error::last_os_error());}
  let h=CreateDialogParamW(instance.0,DIALOG as *const u16,owner.0,Some(dialog_proc),owner.0 as isize);
  if h.is_null(){return Err(io::Error::last_os_error());}
  let mut d=Self{hwnd:HWND(h),owner,populated:false,english:s.english,theme_enabled:s.cursor_theme,cursor_theme_status:ThemeStatus::initial(s),theme_failed:false};
  if [COAT,SIZE,OPACITY,POINTER,SHAPES,SOUNDS,BAKED,STARTUP,PAUSE,CLOSE,HINT,LANGUAGE,UPDATES,RATE,L_RATE,AUTO_QUIET,ENHANCED,CURSOR_THEME,RESTORE_CURSOR,CURSOR_THEME_STATUS,DISABLE_EXTRAS].into_iter().chain(TIGHT_FIRST..=TIGHT_LAST).any(|id|GetDlgItem(h,id).is_null()) {d.close();return Err(io::Error::new(io::ErrorKind::InvalidData,"settings dialog resource is incomplete"));}
  d.refresh(s,paused,startup,hint);d.focus();Ok(d)
 }}
 pub fn hwnd(&self)->HWND{self.hwnd}
 pub fn is_open(&self)->bool{let h=self.hwnd.0;unsafe{!h.is_null()&&IsWindow(h)!=0&&GetWindowLongPtrW(h,GWLP_USERDATA)==self.owner.0 as isize}}
 pub fn focus(&self){if self.is_open(){unsafe{ShowWindow(self.hwnd.0,1);SetForegroundWindow(self.hwnd.0);}}}
 pub fn preprocess(&self,msg:&mut MSG)->bool{self.is_open()&&unsafe{IsDialogMessageW(self.hwnd.0,msg as *mut MSG)!=0}}
 pub fn close(&mut self){if self.is_open(){unsafe{DestroyWindow(self.hwnd.0);}}self.hwnd=HWND(ptr::null_mut());}
 pub fn accepts_cursor_theme_request(&self,serial:u32,op:ThemeOp)->bool{self.is_open()&&unsafe{theme_pending(self.hwnd.0)==Some((op,serial))}}
 pub fn ack_cursor_theme(&mut self,serial:u32,s:&Settings,outcome:ThemeOutcome,status:ThemeStatus){if !self.is_open(){return}unsafe{let h=self.hwnd.0;if !theme_pending(h).is_some_and(|(_,n)|n==serial){return}RemovePropW(h,wide(THEME_PENDING).as_ptr());self.theme_enabled=s.cursor_theme;self.cursor_theme_status=status;match outcome{ThemeOutcome::Failed=>self.theme_failed=true,ThemeOutcome::Succeeded=>self.theme_failed=false,ThemeOutcome::Cancelled=>{}}selection(h,POINTER,s.pointer as usize);self.sync_cursor_theme();}}
 pub fn set_cursor_theme_status(&mut self,status:ThemeStatus){if self.is_open()&&self.cursor_theme_status!=status{self.cursor_theme_status=status;unsafe{self.sync_cursor_theme();}}}
 unsafe fn sync_cursor_theme(&self){let h=self.hwnd.0;let pending=theme_pending(h).is_some();check(h,CURSOR_THEME,self.theme_enabled);theme_controls_enabled(h,!pending);
  let text=if pending{tr(self.english,"等待确认或恢复完成…","Waiting for confirmation or recovery…")}else if self.theme_failed&&!self.cursor_theme_status.warning(){tr(self.english,"指针主题操作未完成，请重试。","Pointer theme change failed. Retry.")}else{self.cursor_theme_status.label(self.english)};
  set_text(h,CURSOR_THEME_STATUS,text);
 }
 pub fn refresh(&mut self,s:&Settings,paused:bool,startup:bool,hint:&str){if !self.is_open(){return;}let h=self.hwnd.0;let en=s.english;unsafe{
  SetWindowLongPtrW(h,DWLP_USER,1);
  if !self.populated||self.english!=en{
   let title=wide(tr(en,"ChasePaw · 设置","ChasePaw · Settings"));SetWindowTextW(h,title.as_ptr());
   for(id,zh,eng)in[(L_LANGUAGE,"语言","Language"),(L_COAT,"动物","Animal"),(L_SIZE,"大小","Size"),(L_OPACITY,"动物和毛线球不透明度","Pet and Yarn Opacity"),(L_POINTER,"指针模式","Pointer Mode"),(L_RATE,"帧率上限","Frame rate"),(AUTO_QUIET,"全屏/游戏自动静默","Auto-Quiet in Fullscreen/Games"),(SHAPES,"指针形状随场景变化","Adaptive Pointer Shapes"),(SOUNDS,"动物音效","Animal Sounds"),(BAKED,"使用本地烘焙数据（低 CPU）","Use Local Baked Frames (Low CPU)"),(STARTUP,"开机静默自启","Launch Silently at Login"),(UPDATES,"更新提醒","Update Notifications"),(ENHANCED,"互动增强（实验）","Enhanced Interactions (Experimental)"),(CURSOR_THEME,"使用 ChasePaw 指针主题","Use ChasePaw pointer theme"),(RESTORE_CURSOR,"恢复系统指针（关闭主题）","Restore system pointer"),(DISABLE_EXTRAS,"关闭新增功能","Disable extras"),(CLOSE,"关闭","Close")]{set_text(h,id,tr(en,zh,eng));}
   let labels=[tr(en,"紧密跟随","Tight Follow"),tr(en,"坐姿后直接跟随","Follow Directly After Sitting"),tr(en,"趴姿后直接跟随","Follow Directly After Lying"),tr(en,"睡醒后跳过伸展和慢追","Skip Stretch and Slow Follow on Wake"),tr(en,"停步后就近休息","Rest Nearby After Stopping"),tr(en,"眩晕转圈时继续跟随","Keep Following While Dizzy"),tr(en,"三花德文加快下板","Devon Leaves the Board Faster")];
   for(i,t)in labels.iter().enumerate(){set_text(h,TIGHT_FIRST+i as i32,t);}
   combo(h,LANGUAGE,&["简体中文","English"]);combo(h,COAT,if en{&COAT_EN}else{&COAT_ZH});combo(h,SIZE,&[tr(en,"小","Small"),tr(en,"中","Medium"),tr(en,"大","Large")]);combo(h,POINTER,&[tr(en,"激光光标","Laser Cursor"),tr(en,"系统指针","System Pointer"),tr(en,"系统指针和红点","System Pointer and Laser Dot")]);combo(h,RATE,&[tr(en,"自动高刷（推荐）","Auto High Refresh (Recommended)"),tr(en,"60 FPS（低占用）","60 FPS (Low CPU)"),tr(en,"30 FPS（极省电）","30 FPS (Battery Saver)")]);self.populated=true;self.english=en;
  }
  selection(h,LANGUAGE,usize::from(en));selection(h,COAT,usize::from(s.coat.min((COAT_COUNT-1) as u8)));selection(h,SIZE,match s.size{55=>0,116=>2,_=>1});selection(h,POINTER,s.pointer as usize);selection(h,RATE,s.rate as usize);check(h,AUTO_QUIET,s.auto_quiet);
  for(id,on)in (TIGHT_FIRST..=TIGHT_LAST).zip(s.tight_options()){check(h,id,on);EnableWindow(GetDlgItem(h,id),(s.tight_available()&&(id==TIGHT_FIRST||s.tight_follow)) as i32);}
  SendDlgItemMessageW(h,OPACITY,TBM_SETPOS,1,isize::from(s.opacity.clamp(10,100)));set_text(h,OPACITY_TEXT,&format!("{}%",s.opacity.clamp(10,100)));
  check(h,SHAPES,s.shapes);EnableWindow(GetDlgItem(h,SHAPES),if s.pointer==PointerMode::Laser{1}else{0});check(h,SOUNDS,s.sounds);check(h,BAKED,s.baked);check(h,STARTUP,startup);
  check(h,UPDATES,s.updates);check(h,ENHANCED,s.enhanced_interaction);EnableWindow(GetDlgItem(h,UPDATES),1);
  if theme_pending(h).is_none(){self.theme_enabled=s.cursor_theme;}self.sync_cursor_theme();
  set_text(h,PAUSE,if paused{tr(en,"恢复","Resume")}else{tr(en,"暂停","Pause")});let desc=if hint.is_empty(){tr(en,"更改即时生效；独立版配置与旧版分离。","Changes apply instantly; Rust settings are separate.")}else{hint};set_text(h,HINT,desc);
  SetWindowLongPtrW(h,DWLP_USER,0);
 }}
}
impl Drop for SettingsDialog{fn drop(&mut self){self.close();}}
#[cfg(test)] mod tests {use super::*;
#[test] fn action_safe(){let mut s=Settings::default();assert!(SettingAction::decode(WPARAM(1),LPARAM(11)).unwrap().apply(&mut s));assert_eq!(s.coat,11);assert!(SettingAction::decode(WPARAM(1),LPARAM(15)).is_none());assert!(!SettingAction::Pause.apply(&mut s));assert!(!SettingAction::Startup(true).apply(&mut s));assert_eq!(SettingAction::decode(WPARAM(4),LPARAM(2)),Some(SettingAction::Pointer(PointerMode::SystemDot)));}
}
