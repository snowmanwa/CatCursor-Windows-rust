//! Disposable Windows CI only: exercise actual SettingsDialog and resource.
//! No production App, real cursor, startup registry, audio, or update network.
#![allow(dead_code,non_snake_case)]
#[cfg(windows)] #[path="../src/config.rs"] mod config;
#[cfg(windows)] #[path="../src/settings_ui.rs"] mod settings_ui;
#[cfg(not(windows))] fn main(){eprintln!("Windows dialog QA requires Windows");std::process::exit(2);}
#[cfg(windows)]mod win{
use crate::{config::{Settings,COAT_ZH,COAT_EN},settings_ui::{SettingsDialog,SettingAction,SETTINGS_MESSAGE}};
use std::{cell::RefCell,ffi::c_void,ptr::{null,null_mut}};
use windows::Win32::{Foundation::{HWND,HINSTANCE,WPARAM,LPARAM},UI::WindowsAndMessaging::MSG};
type H=*mut c_void;
#[repr(C)]struct WndClass{style:u32,proc:Option<unsafe extern "system" fn(H,u32,usize,isize)->isize>,cls_extra:i32,wnd_extra:i32,instance:H,icon:H,cursor:H,background:H,menu:*const u16,class:*const u16}
#[repr(C)]#[derive(Default)]struct Rect{l:i32,t:i32,r:i32,b:i32}
#[repr(C)]#[derive(Default)]struct Size{x:i32,y:i32}
#[link(name="kernel32")]extern "system"{fn GetModuleHandleW(name:*const u16)->H;}
#[link(name="user32")]extern "system"{
 fn RegisterClassW(c:*const WndClass)->u16;
 fn UnregisterClassW(c:*const u16,i:H)->i32;
 fn CreateWindowExW(ex:u32,c:*const u16,title:*const u16,style:u32,x:i32,y:i32,w:i32,h:i32,parent:H,menu:H,i:H,p:H)->H;
 fn DefWindowProcW(w:H,msg:u32,wp:usize,lp:isize)->isize;
 fn DestroyWindow(w:H)->i32;
 fn GetDlgItem(w:H,id:i32)->H;fn SendMessageW(w:H,msg:u32,wp:usize,lp:isize)->isize;
 fn GetWindowTextW(w:H,t:*mut u16,n:i32)->i32;fn GetClassNameW(w:H,t:*mut u16,n:i32)->i32;
 fn IsWindowEnabled(w:H)->i32;fn IsWindow(w:H)->i32;fn GetDpiForWindow(w:H)->u32;
 fn PeekMessageW(msg:*mut MSG,w:H,min:u32,max:u32,remove:u32)->i32;fn TranslateMessage(msg:*const MSG)->i32;fn DispatchMessageW(msg:*const MSG)->isize;
 fn GetClientRect(w:H,r:*mut Rect)->i32;fn GetDC(w:H)->H;fn ReleaseDC(w:H,dc:H)->i32;
}
#[link(name="gdi32")]extern "system"{fn SelectObject(dc:H,o:H)->H;fn GetTextExtentPoint32W(dc:H,s:*const u16,len:i32,size:*mut Size)->i32;}
thread_local!{static EVENTS:RefCell<Vec<(usize,isize)>>=RefCell::new(Vec::new());}
unsafe extern "system" fn wndproc(w:H,msg:u32,wp:usize,lp:isize)->isize{if msg==SETTINGS_MESSAGE{EVENTS.with(|e|e.borrow_mut().push((wp,lp)));return 0}DefWindowProcW(w,msg,wp,lp)}
fn wide(t:&str)->Vec<u16>{t.encode_utf16().chain(Some(0)).collect()}
struct Owner{h:HWND,inst:HINSTANCE,cls:Vec<u16>}
impl Owner{fn new()->Self{unsafe{let i=GetModuleHandleW(null());assert!(!i.is_null());let cls=wide("CatCursor.V04.UIQA.Owner");let wc=WndClass{style:0,proc:Some(wndproc),cls_extra:0,wnd_extra:0,instance:i,icon:null_mut(),cursor:null_mut(),background:null_mut(),menu:null(),class:cls.as_ptr()};assert_ne!(RegisterClassW(&wc),0);let w=CreateWindowExW(0x80,cls.as_ptr(),wide("Synthetic UI QA owner").as_ptr(),0x80000000,0,0,1,1,null_mut(),null_mut(),i,null_mut());assert!(!w.is_null());Self{h:HWND(w),inst:HINSTANCE(i),cls}}}}
impl Drop for Owner{fn drop(&mut self){unsafe{DestroyWindow(self.h.0);UnregisterClassW(self.cls.as_ptr(),self.inst.0);}}}
fn val(s:&Settings,k:&str)->String{s.serialize().lines().find_map(|x|x.split_once('=').filter(|(a,_)|*a==k).map(|(_,b)|b.to_owned())).unwrap_or_else(||panic!("serialized setting missing {k}"))}
fn pump(){unsafe{let mut m=MSG::default();for _ in 0..2048{if PeekMessageW(&mut m,null_mut(),0,0,1)==0{return}TranslateMessage(&m);DispatchMessageW(&m);}panic!("UI message drain runaway")}}
fn one()->SettingAction{pump();let mut got=EVENTS.with(|e|std::mem::take(&mut *e.borrow_mut()));assert_eq!(got.len(),1,"expected one actual settings message: {got:?}");let(w,l)=got.remove(0);SettingAction::decode(WPARAM(w),LPARAM(l)).expect("actual dialog event must decode")}
fn no_event(){pump();assert!(EVENTS.with(|e|e.borrow().is_empty()),"unexpected settings action on refresh")}
fn item(h:H,id:i32)->H{let c=unsafe{GetDlgItem(h,id)};assert!(!c.is_null(),"missing dialog control {id}");c}
fn text(h:H)->String{let mut p=[0u16;1024];let n=unsafe{GetWindowTextW(h,p.as_mut_ptr(),p.len()as i32)};String::from_utf16_lossy(&p[..n.max(0)as usize])}
fn class(h:H)->String{let mut p=[0u16;128];let n=unsafe{GetClassNameW(h,p.as_mut_ptr(),p.len()as i32)};String::from_utf16_lossy(&p[..n.max(0)as usize]).to_lowercase()}
fn msg(h:H,m:u32,w:usize,l:isize)->isize{unsafe{SendMessageW(h,m,w,l)}}
fn comb(h:H,id:i32)->Vec<String>{let c=item(h,id);let n=msg(c,0x146,0,0);assert!(n>=0);(0..n).map(|i|{let size=msg(c,0x149,i as usize,0);assert!(size>=0&&size<4096);let mut s=vec![0u16;size as usize+1];let got=msg(c,0x148,i as usize,s.as_mut_ptr()as isize);assert_eq!(got,size);String::from_utf16_lossy(&s[..size as usize])}).collect()}
fn choose(h:H,id:i32,index:usize)->SettingAction{let c=item(h,id);assert_eq!(msg(c,0x14e,index,0),index as isize);msg(h,0x111,id as usize|(1<<16),c as isize);one()}
fn click(h:H,id:i32,on:Option<bool>)->SettingAction{let c=item(h,id);assert_ne!(unsafe{IsWindowEnabled(c)},0,"disabled control {id}");if let Some(v)=on{msg(c,0xf1,v as usize,0);}msg(h,0x111,id as usize,c as isize);one()}
fn checked(h:H,id:i32)->bool{msg(item(h,id),0xf0,0,0)==1}
fn enabled(h:H,id:i32)->bool{unsafe{IsWindowEnabled(item(h,id))!=0}}
fn assert_measure(h:H,ids:&[i32]){for &id in ids{let c=item(h,id);let t=text(c);let mut rect=Rect::default();let mut size=Size::default();let hdc=unsafe{GetDC(c)};assert!(!hdc.is_null());unsafe{assert_ne!(GetClientRect(c,&mut rect),0);let font=SendMessageW(c,0x31,0,0)as H;let old=if font.is_null(){null_mut()}else{SelectObject(hdc,font)};let w:Vec<_>=t.encode_utf16().collect();assert_ne!(GetTextExtentPoint32W(hdc,w.as_ptr(),w.len()as i32,&mut size),0);if !old.is_null()&&old as isize!=-1{SelectObject(hdc,old);}ReleaseDC(c,hdc);}let slack=rect.r-rect.l-size.x;println!("UI text-measure id={id} text={t:?} width={} client={} rawSlack={slack}",size.x,rect.r-rect.l);assert!(slack>=-2,"text wider than native control id={id} {t}");}}
pub fn run(){
 let owner=Owner::new();let mut s=Settings::parse("black\n78\n1\nfps=60\nsounds=1\nopacity=100\npointer=1\nbaked=0\nupdates=1\nupdates_schema=1\nlanguage=zh-Hans\nrate=auto\nautoquiet=1\n");
 let mut d=SettingsDialog::open(owner.inst,owner.h,&s,false,false,"QA only").expect("actual dialog creation");let h=d.hwnd().0;assert!(!h.is_null()&&d.is_open());no_event();let title=text(h);assert!(title.contains("ChasePaw")&&!title.to_ascii_lowercase().contains("catcursor")&&!title.to_ascii_lowercase().contains("pawcursor"),"legacy visible title: {title:?}");println!("CHASEPAW_LEGACY_TITLE_ZH={title:?}");println!("resource300 HWND actual dpi={}",unsafe{GetDpiForWindow(h)});
 for id in 1001..=1022{let c=item(h,id);let cl=class(c);let expect=match id{1001|1002|1005|1013|1020=>"combobox",1003=>"msctls_trackbar32",1006|1007|1008|1009|1010|1011|1019|1022=>"button",_=>"static"};assert_eq!(cl,expect,"control class {id}")}
 for id in 1030..=1036{assert_eq!(class(item(h,id)),"button");}
 let a=choose(h,1001,12);assert!(a.apply(&mut s));assert_eq!(s.coat,12);d.refresh(&s,false,false,"");no_event();assert!(enabled(h,1030));assert!(!enabled(h,1031));assert!(checked(h,1031));
 let a=click(h,1030,Some(true));assert!(a.apply(&mut s));d.refresh(&s,false,false,"");no_event();assert!(enabled(h,1031));
 let a=click(h,1031,Some(false));assert!(a.apply(&mut s));assert!(!s.tight_sit);d.refresh(&s,false,false,"");no_event();
 let a=choose(h,1001,11);assert!(a.apply(&mut s));d.refresh(&s,false,false,"");no_event();assert!(!enabled(h,1030));assert!(!enabled(h,1031));assert!(s.tight_follow&&!s.tight_follow_enabled());
 s=Settings::default();d.refresh(&s,false,false,"");no_event();
 assert_eq!(comb(h,1001),COAT_ZH);assert_eq!(comb(h,1020),["自动高刷（推荐）","60 FPS（低占用）","30 FPS（极省电）"]);assert_eq!(text(item(h,1021)),"帧率上限");assert_eq!(text(item(h,1022)),"全屏/游戏自动静默");assert!(checked(h,1022)&&checked(h,1019));assert!(!enabled(h,1006));assert!(enabled(h,1019));assert_measure(h,&[1014,1015,1016,1017,1018,1021,1006,1007,1008,1009,1019,1022,1020]);
 for (idx,name) in [(2,"30"),(1,"60"),(0,"auto")]{let a=choose(h,1020,idx);assert!(a.apply(&mut s),"rate action did not update settings");assert_eq!(val(&s,"rate"),name);d.refresh(&s,false,false,"QA only");no_event();assert_eq!(msg(item(h,1020),0x147,0,0),idx as isize);}
 let a=click(h,1022,Some(false));assert!(a.apply(&mut s));assert_eq!(val(&s,"autoquiet"),"0");d.refresh(&s,false,false,"QA only");no_event();assert!(!checked(h,1022));let a=click(h,1022,Some(true));assert!(a.apply(&mut s));assert_eq!(val(&s,"autoquiet"),"1");
 let a=click(h,1019,Some(false));assert!(a.apply(&mut s));assert_eq!(val(&s,"updates"),"0");d.refresh(&s,false,false,"QA only");no_event();assert!(!checked(h,1019));
 let a=choose(h,1005,0);assert!(a.apply(&mut s));d.refresh(&s,false,false,"QA only");no_event();assert!(enabled(h,1006));let a=choose(h,1005,2);assert!(a.apply(&mut s));d.refresh(&s,false,false,"QA only");no_event();assert!(!enabled(h,1006));
 let bar=item(h,1003);msg(bar,0x405,1,55);msg(h,0x114,4,bar as isize);let a=one();assert!(a.apply(&mut s));assert_eq!(s.opacity,55);assert_eq!(text(item(h,1004)),"55%");
 let a=choose(h,1013,1);assert!(a.apply(&mut s));d.refresh(&s,false,false,"QA only");no_event();let title=text(h);assert!(title.contains("ChasePaw")&&title.contains("Settings")&&!title.to_ascii_lowercase().contains("catcursor")&&!title.to_ascii_lowercase().contains("pawcursor"),"legacy visible title: {title:?}");println!("CHASEPAW_LEGACY_TITLE_EN={title:?}");assert_eq!(comb(h,1001),COAT_EN);assert_eq!(comb(h,1020),["Auto High Refresh (Recommended)","60 FPS (Low CPU)","30 FPS (Battery Saver)"]);assert_eq!(text(item(h,1021)),"Frame rate");assert_eq!(text(item(h,1022)),"Auto-Quiet in Fullscreen/Games");assert_measure(h,&[1014,1015,1016,1017,1018,1021,1006,1007,1008,1009,1019,1022,1020]);
 let a=click(h,1010,None);assert_eq!(a,SettingAction::Pause);d.refresh(&s,true,false,"QA only");no_event();assert_eq!(text(item(h,1010)),"Resume");let a=click(h,1009,Some(true));assert_eq!(a,SettingAction::Startup(true),"only event, test never writes registry");
 let a=click(h,1011,None);assert!(matches!(a,SettingAction::Closed(w)if w==HWND(h)));assert!(!d.is_open());assert_eq!(unsafe{IsWindow(h)},0);drop(d);
 let mut d2=SettingsDialog::open(owner.inst,owner.h,&s,true,false,"Reopen QA").unwrap();assert!(d2.is_open());no_event();assert_eq!(text(item(d2.hwnd().0,1010)),"Resume");d2.close();let a=one();assert!(matches!(a,SettingAction::Closed(_)));
 println!("PASS actual modeless native dialog: 22 IDs/classes, 3 FPS choices both languages, autoquiet/update toggles, pointer-dependent shapes, slider, pause/resume, startup event only, close/reopen. No system cursor or registry/network changes.");
}
}
#[cfg(windows)]fn main(){win::run();}
