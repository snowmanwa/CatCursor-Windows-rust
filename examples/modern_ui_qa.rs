//! Disposable Windows CI only: exercise actual SettingsDialog and resource.
//! No production App, real cursor, startup registry, audio, or update network.
#![allow(dead_code,non_snake_case)]
#[cfg(windows)] #[path="../src/config.rs"] mod config;
#[cfg(windows)] #[path="../src/settings_ui.rs"] mod settings_ui;
#[cfg(windows)] #[path="../src/modern_settings.rs"] mod modern_settings;
#[cfg(windows)] #[path="../src/draw_sink.rs"] mod draw_sink;
#[cfg(windows)] #[path="../src/pose.rs"] mod pose;
#[cfg(windows)] #[path="../src/rig_engine.rs"] mod rig_engine;
#[cfg(windows)] #[path="../src/rig_draw.rs"] mod rig_draw;
#[cfg(windows)] #[path="../src/standard_paint.rs"] mod standard_paint;
#[cfg(windows)] #[path="../src/animals_gen.rs"] mod animals_gen;
#[cfg(windows)] #[path="../src/animal_hooks.rs"] mod animal_hooks;
#[cfg(windows)] #[path="../src/species_hooks.rs"] mod species_hooks;
#[cfg(windows)] #[path="../src/panda_hooks.rs"] mod panda_hooks;
#[cfg(windows)] #[path="../src/dog_exact.rs"] mod dog_exact;
#[cfg(windows)] #[path="../src/retriever_exact.rs"] mod retriever_exact;
#[cfg(windows)] #[path="../src/small_exact.rs"] mod small_exact;
#[cfg(windows)] #[path="../src/clip_index.rs"] mod clip_index;
#[cfg(windows)] #[path="../src/m2/mod.rs"] mod m2;
#[cfg(windows)] #[path="../src/yarn_draw.rs"] mod yarn_draw;
#[cfg(windows)] #[path="../src/rig_render.rs"] mod rig_render;
#[cfg(windows)] #[path="../src/render.rs"] mod render;
#[cfg(windows)] #[path="../src/d2d.rs"] mod d2d;
#[cfg(windows)] #[path="../src/settings_preview.rs"] mod settings_preview;
#[cfg(not(windows))] fn main(){eprintln!("Windows dialog QA requires Windows");std::process::exit(2);}
#[cfg(windows)]mod win{
use crate::{config::{Settings,PointerMode,RateMode},settings_ui::{SettingAction,SETTINGS_MESSAGE},modern_settings::*};
use std::{cell::RefCell,ffi::c_void,ptr::{null,null_mut},io::Write};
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
#[link(name="user32")]extern "system"{
 fn GetParent(w:H)->H;fn GetWindowLongPtrW(w:H,index:i32)->isize;fn GetWindowRect(w:H,r:*mut Rect)->i32;fn PrintWindow(w:H,dc:H,flags:u32)->i32;fn RedrawWindow(w:H,r:*const Rect,region:H,flags:u32)->i32;
}
#[repr(C)]struct BitmapHeader{size:u32,w:i32,h:i32,planes:u16,bpp:u16,compression:u32,image_size:u32,xppm:i32,yppm:i32,used:u32,important:u32}
#[repr(C)]struct BitmapInfo{header:BitmapHeader,color:u32}
#[link(name="gdi32")]extern "system"{
 fn CreateCompatibleDC(dc:H)->H;fn DeleteDC(dc:H)->i32;fn CreateDIBSection(dc:H,bi:*const BitmapInfo,usage:u32,bits:*mut H,sect:H,off:u32)->H;fn DeleteObject(h:H)->i32;fn GdiFlush()->i32;
}
#[link(name="dwmapi")]extern "system"{fn DwmFlush()->i32;}
fn raw()->Vec<(usize,isize)>{pump();EVENTS.with(|e|std::mem::take(&mut *e.borrow_mut()))}
fn ctrl(d:&SettingsWindow,id:i32)->H{let h=d.control_for_test(id).0;assert!(!h.is_null(),"missing real modern control id={id}");h}
fn tap(d:&SettingsWindow,id:i32){let c=ctrl(d,id);let parent=unsafe{GetParent(c)};assert!(!parent.is_null());msg(parent,0x111,id as usize,c as isize);}
fn set_language(d:&SettingsWindow,i:usize){let c=ctrl(d,LANGUAGE_ID);assert_eq!(msg(c,0x14e,i,0),i as isize);msg(unsafe{GetParent(c)},0x111,LANGUAGE_ID as usize|(1<<16),c as isize);}
fn set_opacity(d:&SettingsWindow,n:usize){let c=ctrl(d,OPACITY_ID);msg(c,0x405,1,n as isize);msg(unsafe{GetParent(c)},0x114,4,c as isize);}
fn actual_screenshot(d:&SettingsWindow,path:&str)->f64{unsafe{
 let hwnd=d.hwnd().0;RedrawWindow(hwnd,null(),null_mut(),0x1|0x80|0x100);pump();DwmFlush();
 let mut rect=Rect::default();assert_ne!(GetWindowRect(hwnd,&mut rect),0);let w=rect.r-rect.l;let h=rect.b-rect.t;assert!((200..=4096).contains(&w)&&(200..=4096).contains(&h));
 let dc=CreateCompatibleDC(null_mut());assert!(!dc.is_null());let bi=BitmapInfo{header:BitmapHeader{size:40,w,h:-h,planes:1,bpp:32,compression:0,image_size:0,xppm:0,yppm:0,used:0,important:0},color:0};let mut bits:H=null_mut();let bm=CreateDIBSection(null_mut(),&bi,0,&mut bits,null_mut(),0);assert!(!bm.is_null()&&!bits.is_null());let old=SelectObject(dc,bm);assert!(!old.is_null()&&old as isize!=-1);
 // Invoke actual window-only PrintWindow; never screen BitBlt or desktop capture.
 let ok=PrintWindow(hwnd,dc,2);if ok==0{assert_ne!(PrintWindow(hwnd,dc,0),0,"actual window PrintWindow unsupported");}GdiFlush();
 let b=std::slice::from_raw_parts(bits.cast::<u8>(),(w*h*4)as usize);let mut colors=std::collections::HashSet::new();let mut total=0u64;let mut accent=0;for p in b.chunks_exact(4){colors.insert((p[0],p[1],p[2]));total+=u64::from(p[0])+u64::from(p[1])+u64::from(p[2]);if p[2]>180&&p[1]>70&&p[1].saturating_add(35)<p[2]&&p[0].saturating_add(60)<p[2]{accent+=1;}}
 assert!(colors.len()>100&&accent>20,"PrintWindow returned blank/non-meaningful content colors={} accent={accent}",colors.len());let brightness=total as f64/(w*h*3)as f64;
 let stride=(w*3+3)&!3;let img_len=stride*h;let mut f=std::fs::File::create(path).unwrap();f.write_all(b"BM").unwrap();for n in [(54+img_len)as u32,0,54,40,w as u32,h as u32]{f.write_all(&n.to_le_bytes()).unwrap();}f.write_all(&1u16.to_le_bytes()).unwrap();f.write_all(&24u16.to_le_bytes()).unwrap();for n in [0u32,img_len as u32,0,0,0,0]{f.write_all(&n.to_le_bytes()).unwrap();}
 let mut row=vec![0u8;stride as usize];for y in (0..h).rev(){for x in 0..w{let i=((y*w+x)*4)as usize;let j=(x*3)as usize;row[j..j+3].copy_from_slice(&b[i..i+3]);}f.write_all(&row).unwrap();}
 SelectObject(dc,old);DeleteObject(bm);DeleteDC(dc);println!("native window PrintWindow {w}x{h}, {} unique RGB colors, {accent} accent pixels; mean={brightness:.2}; {path}",colors.len());brightness
}}
pub fn run(){
 let owner=Owner::new();let mut s=Settings::default();let mut startup=false;let mut d=SettingsWindow::open(owner.inst,owner.h,&s,false,startup,"").unwrap();assert!(d.is_modern(),"modern UI initialization failed; fallback alone does not meet new UI gate");assert!(d.is_open());if std::env::var_os("CATCURSOR_QA_FORCE_GLASS").is_some(){d.set_glass_for_test(Some(true));println!("QA forced native backdrop configured={}",d.backdrop_active_for_test());}no_event();
 println!("modern screenshot actual DPI={}",unsafe{GetDpiForWindow(d.hwnd().0)});
 let ranges=[(CARD_FIRST,15),(POINTER_FIRST,3),(SIZE_FIRST,3),(RATE_FIRST,3)];for (base,n) in ranges{for i in 0..n{let c=ctrl(&d,base+i);assert_eq!(class(c),"button");assert_ne!(unsafe{GetWindowLongPtrW(c,-16)}&0x10000,0,"missing TabStop");}}
 for id in [SHAPES_ID,SOUNDS_ID,BAKED_ID,QUIET_ID,STARTUP_ID,UPDATES_ID,PREVIEW_ID,PAUSE_ID,RESET_ID,APPLY_ID].into_iter().chain(TIGHT_FIRST..=TIGHT_LAST){let c=ctrl(&d,id);assert_eq!(class(c),"button");assert_ne!(unsafe{GetWindowLongPtrW(c,-16)}&0x10000,0);}
 assert_eq!(class(ctrl(&d,LANGUAGE_ID)),"combobox");assert_eq!(class(ctrl(&d,OPACITY_ID)),"msctls_trackbar32");
 // Capture true live native settings window, with no fabricated FPS/status.
 d.set_theme_for_test(false);let light=actual_screenshot(&d,"modern-light-top.bmp");let panel=unsafe{GetParent(ctrl(&d,QUIET_ID))};msg(panel,0x115,7,0);let _=actual_screenshot(&d,"modern-light-bottom.bmp");msg(panel,0x115,6,0);
 d.set_theme_for_test(true);let dark=actual_screenshot(&d,"modern-dark-top.bmp");assert!(light-dark>45.,"themes must produce distinct actual client brightness");msg(panel,0x115,7,0);let _=actual_screenshot(&d,"modern-dark-bottom.bmp");msg(panel,0x115,6,0);
 // Native click messages stage changes, and exactly one packed atomic Apply event commits each coat.
 for i in (1..15).chain(std::iter::once(0)){tap(&d,CARD_FIRST+i);assert!(raw().is_empty(),"draft changes must not affect running App yet");tap(&d,APPLY_ID);let a=raw();assert_eq!(a.len(),1);assert_eq!(a[0].0,APPLY_MODERN);s=decode_apply(a[0].1).expect("valid packed preferences");assert_eq!(s.coat,i as u8);d.refresh(&s,false,startup,"");no_event();}
 assert!(unsafe{IsWindowEnabled(ctrl(&d,TIGHT_FIRST))}!=0);assert_eq!(unsafe{IsWindowEnabled(ctrl(&d,TIGHT_FIRST+1))},0);
 tap(&d,TIGHT_FIRST);for j in 1..7{assert_ne!(unsafe{IsWindowEnabled(ctrl(&d,TIGHT_FIRST+j))},0);tap(&d,TIGHT_FIRST+j);}
 assert!(raw().is_empty());tap(&d,APPLY_ID);let a=raw();assert_eq!(a.len(),1);s=decode_apply(a[0].1).unwrap();assert_eq!(s.tight_options(),[true,false,false,false,true,true,true]);d.refresh(&s,false,startup,"");no_event();
 tap(&d,CARD_FIRST+11);assert_eq!(unsafe{IsWindowEnabled(ctrl(&d,TIGHT_FIRST))},0);tap(&d,TIGHT_FIRST+1);assert!(raw().is_empty());tap(&d,APPLY_ID);let a=raw();assert_eq!(a.len(),1);s=decode_apply(a[0].1).unwrap();assert_eq!(s.coat,11);assert!(s.tight_follow&&!s.tight_follow_enabled());d.refresh(&s,false,startup,"");
 tap(&d,RESET_ID);tap(&d,APPLY_ID);let a=raw();assert_eq!(a.len(),1);s=decode_apply(a[0].1).unwrap();assert_eq!(s,Settings::default());d.refresh(&s,false,startup,"");no_event();
 tap(&d,POINTER_FIRST);tap(&d,SIZE_FIRST+2);tap(&d,RATE_FIRST+2);tap(&d,QUIET_ID);tap(&d,UPDATES_ID);tap(&d,BAKED_ID);tap(&d,STARTUP_ID);set_language(&d,1);set_opacity(&d,55);assert!(raw().is_empty());tap(&d,APPLY_ID);let a=raw();assert_eq!(a.len(),2);assert_eq!(a[0].0,APPLY_MODERN);assert_eq!(a[1],(8,1));s=decode_apply(a[0].1).unwrap();assert_eq!((s.pointer,s.size,s.rate,s.auto_quiet,s.updates,s.baked,s.english,s.opacity),(PointerMode::Laser,116,RateMode::Fps30,false,false,true,true,55));startup=true;d.refresh(&s,false,startup,"");no_event();
 // Restore/defaults is staged and then committed, and startup only emits an explicit owner message.
 tap(&d,RESET_ID);assert!(raw().is_empty());tap(&d,APPLY_ID);let a=raw();assert_eq!(a.len(),2);assert_eq!(a[0].0,APPLY_MODERN);assert_eq!(a[1],(8,0));s=decode_apply(a[0].1).unwrap();assert_eq!(s,Settings::default());startup=false;d.refresh(&s,false,startup,"");no_event();
 tap(&d,CARD_FIRST+3);assert!(raw().is_empty());tap(&d,PREVIEW_ID);assert_eq!(raw(),vec![(PREVIEW_SOUND,3)]);d.set_status(None,0.,true);assert_eq!(unsafe{IsWindowEnabled(ctrl(&d,PREVIEW_ID))},0);tap(&d,PREVIEW_ID);assert!(raw().is_empty());d.set_status(None,0.,false);d.refresh(&s,true,startup,"");assert_eq!(unsafe{IsWindowEnabled(ctrl(&d,PREVIEW_ID))},0);tap(&d,PREVIEW_ID);assert!(raw().is_empty());d.refresh(&s,false,startup,"");tap(&d,SOUNDS_ID);assert_eq!(unsafe{IsWindowEnabled(ctrl(&d,PREVIEW_ID))},0);tap(&d,PREVIEW_ID);assert!(raw().is_empty());
 // Draft sound-on cannot override an applied sound-off until the user commits.
 tap(&d,APPLY_ID);let a=raw();assert_eq!(a.len(),1);assert_eq!(a[0].0,APPLY_MODERN);s=decode_apply(a[0].1).unwrap();assert!(!s.sounds);d.refresh(&s,false,startup,"");no_event();tap(&d,SOUNDS_ID);assert!(raw().is_empty());assert_eq!(unsafe{IsWindowEnabled(ctrl(&d,PREVIEW_ID))},0);tap(&d,PREVIEW_ID);assert!(raw().is_empty());tap(&d,APPLY_ID);let a=raw();assert_eq!(a.len(),1);assert_eq!(a[0].0,APPLY_MODERN);s=decode_apply(a[0].1).unwrap();assert!(s.sounds);d.refresh(&s,false,startup,"");no_event();assert_ne!(unsafe{IsWindowEnabled(ctrl(&d,PREVIEW_ID))},0);tap(&d,PREVIEW_ID);assert_eq!(raw(),vec![(PREVIEW_SOUND,3)]);
 tap(&d,PAUSE_ID);assert_eq!(raw(),vec![(11,0)]);
 // No production App actions or actual sounds/registry changes occur in this harness.
 d.close();let a=raw();assert_eq!(a.len(),1);assert_eq!(a[0].0,12);assert!(!d.is_open());
 println!("PASS modern actual native owner-draw UI, 15 animal cards, packed atomic apply/reset, pointer/rate/size/opacity/toggles/language, startup event only, preview/paused/quiet/draft-sound guards, both theme screenshots and scroll.");
}
}
#[cfg(windows)]fn main(){{let asset=m2::embedded::embedded_pack().expect("embedded CatPack");clip_index::initialize_runtime(&asset).expect("pack runtime index");}win::run();}
