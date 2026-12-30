//! Disposable Windows CI only: exercise actual SettingsDialog and resource.
//! No production App, real cursor, startup registry, audio, or update network.
#![allow(dead_code,non_snake_case)]
#[cfg(windows)] #[path="../src/config.rs"] mod config;
#[cfg(windows)] #[path="../src/settings_ui.rs"] mod settings_ui;
#[cfg(windows)] #[path="../src/modern_settings.rs"] mod modern_settings;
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

#[link(name="user32")]extern "system"{
 fn ClientToScreen(w:H,p:*mut Size)->i32;fn SetWindowPos(w:H,after:H,x:i32,y:i32,cx:i32,cy:i32,flags:u32)->i32;
 fn WindowFromPoint(p:Size)->H;fn IsChild(parent:H,child:H)->i32;
}
#[link(name="gdi32")]extern "system"{fn BitBlt(dst:H,x:i32,y:i32,w:i32,h:i32,src:H,sx:i32,sy:i32,rop:u32)->i32;}
fn settle(){pump();unsafe{GdiFlush();DwmFlush();}std::thread::sleep(std::time::Duration::from_millis(40));pump();unsafe{GdiFlush();DwmFlush();}}
fn capture(panel:H,path:&str)->Option<(i32,i32,Vec<u8>)>{unsafe{
 let mut r=Rect::default();let mut p=Size::default();if GetClientRect(panel,&mut r)==0||ClientToScreen(panel,&mut p)==0{return None}
 let (w,h)=(r.r-r.l,r.b-r.t);if w<=0||h<=0||w>4096||h>4096{return None}
 let hit=WindowFromPoint(Size{x:p.x+w/2,y:p.y+h/2});
 if hit!=panel&&IsChild(panel,hit)==0{println!("screen capture unavailable: panel not visible/occluded");return None}
 let src=GetDC(null_mut());if src.is_null(){return None}
 let dc=CreateCompatibleDC(src);let bi=BitmapInfo{header:BitmapHeader{size:40,w,h:-h,planes:1,bpp:32,compression:0,image_size:0,xppm:0,yppm:0,used:0,important:0},color:0};let mut bits:H=null_mut();let bm=CreateDIBSection(dc,&bi,0,&mut bits,null_mut(),0);
 if dc.is_null()||bm.is_null()||bits.is_null(){if !bm.is_null(){DeleteObject(bm);}if !dc.is_null(){DeleteDC(dc);}ReleaseDC(null_mut(),src);return None}
 let keep=SelectObject(dc,bm);let ok=BitBlt(dc,0,0,w,h,src,p.x,p.y,0x00cc0020|0x40000000);GdiFlush();
 let b=std::slice::from_raw_parts(bits.cast::<u8>(),(w*h*4)as usize).to_vec();SelectObject(dc,keep);DeleteObject(bm);DeleteDC(dc);ReleaseDC(null_mut(),src);
 if ok==0||b.chunks_exact(4).map(|p|(p[0],p[1],p[2])).collect::<std::collections::HashSet<_>>().len()<100{println!("screen capture unavailable: failed/blank BitBlt");return None}
 let stride=(w*3+3)&!3;let len=stride*h;let mut f=std::fs::File::create(path).unwrap();f.write_all(b"BM").unwrap();for v in [(54+len)as u32,0,54,40,w as u32,h as u32]{f.write_all(&v.to_le_bytes()).unwrap();}f.write_all(&1u16.to_le_bytes()).unwrap();f.write_all(&24u16.to_le_bytes()).unwrap();for n in [0u32,len as u32,0,0,0,0]{f.write_all(&n.to_le_bytes()).unwrap();}
 let mut row=vec![0u8;stride as usize];for y in (0..h).rev(){for x in 0..w{let i=((y*w+x)*4)as usize;let j=(x*3)as usize;row[j..j+3].copy_from_slice(&b[i..i+3]);}f.write_all(&row).unwrap();}Some((w,h,b))
}}
pub fn run(){
 let owner=Owner::new();let settings=Settings::default();let mut d=SettingsWindow::open(owner.inst,owner.h,&settings,false,false,"").unwrap();assert!(d.is_modern());let panel=unsafe{GetParent(ctrl(&d,QUIET_ID))};
 unsafe{SetWindowPos(d.hwnd().0,null_mut(),32,32,900,650,0x4|0x10);}
 settle();println!("actual monitor DPI {}",unsafe{GetDpiForWindow(d.hwnd().0)});
 for dpi in [96u32,120,144,168,192]{let mut proposed=Rect::default();unsafe{GetWindowRect(d.hwnd().0,&mut proposed);};msg(d.hwnd().0,0x02e0,(dpi|(dpi<<16))as usize,(&proposed as *const Rect)as isize);settle();println!("SIMULATED WM_DPICHANGED dpi={dpi}, OS monitor still {}",unsafe{GetDpiForWindow(d.hwnd().0)});
 for dark in [false,true]{d.set_theme_for_test(dark);msg(panel,0x115,6,0);unsafe{RedrawWindow(panel,null(),null_mut(),0x185);}settle();let theme=if dark{format!("{dpi}-dark")}else{format!("{dpi}-light")};
 let _=capture(panel,&format!("{theme}-clean-top.bmp"));let _=qa_take_skipped_paints();
 for (n,seq) in [(0,vec![1usize]),(1,vec![1,1,1]),(2,vec![7,6,7,6,7]),(3,vec![0,0,1,0,1]),(4,vec![1,1,1]),(5,vec![7,6,7])]{
  // Queue invalidation (no UPDATENOW) to emulate pending re-paint when a user scrolls.
  if n>=4{unsafe{RedrawWindow(panel,null(),null_mut(),0x81);}}for v in seq{msg(panel,0x115,v,0);}settle();let skipped=qa_take_skipped_paints();
  let observed=capture(panel,&format!("{theme}-{n}-observed.bmp"));
  unsafe{RedrawWindow(panel,null(),null_mut(),0x185);}settle();let corrected=capture(panel,&format!("{theme}-{n}-forced.bmp"));
  let diff=match(observed,corrected){(Some((w,h,a)),Some((ww,hh,b)))if w==ww&&h==hh=>Some(a.chunks_exact(4).zip(b.chunks_exact(4)).filter(|(a,b)|a[..3]!=b[..3]).count()),_=>None};
  println!("BASELINE theme={theme} scenario={n} skipped_paint={} skipped_drawitem={} live_vs_forced_changed_pixels={diff:?}",skipped.0,skipped.1);
  println!("forced repaint skips {:?}",qa_take_skipped_paints());
 }
 }
 }
 d.close();pump();
}
}
#[cfg(windows)]fn main(){win::run();}
