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
// Independent regression harness: actual native client/window pixels BEFORE any
// forced repaint, then two full-repaint live snapshots at the identical state.
// PrintWindow reconstruction is not the correctness oracle.
#[repr(C)]#[derive(Clone,Copy,Default,Debug,PartialEq,Eq)]struct Pt{x:i32,y:i32}
#[repr(C)]#[derive(Default)]struct MonInfo{size:u32,monitor:Rect,work:Rect,flags:u32}
#[repr(C)]#[derive(Default)]struct SI{size:u32,mask:u32,min:i32,max:i32,page:u32,pos:i32,track:i32}
#[link(name="user32")]extern "system"{
 fn ClientToScreen(w:H,p:*mut Pt)->i32;
 fn ScreenToClient(w:H,p:*mut Pt)->i32;
 fn ChildWindowFromPointEx(w:H,p:Pt,flags:u32)->H;
 fn WindowFromPoint(p:Pt)->H;
 fn GetAncestor(w:H,flags:u32)->H;
 fn IsWindowVisible(w:H)->i32;
 fn GetScrollInfo(w:H,bar:i32,info:*mut SI)->i32;
 fn SetWindowPos(w:H,after:H,x:i32,y:i32,cx:i32,cy:i32,flags:u32)->i32;
 fn MonitorFromWindow(w:H,flags:u32)->H;
 fn GetMonitorInfoW(m:H,info:*mut MonInfo)->i32;
 fn ShowWindow(w:H,cmd:i32)->i32;
 fn InvalidateRect(w:H,r:*const Rect,erase:i32)->i32;
}
#[link(name="gdi32")]extern "system"{fn BitBlt(dc:H,x:i32,y:i32,w:i32,h:i32,src:H,sx:i32,sy:i32,rop:u32)->i32;}
fn settle(){pump();unsafe{GdiFlush();DwmFlush();}std::thread::sleep(std::time::Duration::from_millis(20));pump();unsafe{GdiFlush();}}
fn full_redraw(h:H){unsafe{
 // RDW_INVALIDATE|RDW_ERASE|RDW_ALLCHILDREN|RDW_UPDATENOW|RDW_FRAME
 assert_ne!(RedrawWindow(h,null(),null_mut(),0x1|0x4|0x80|0x100|0x400),0);
 }settle();}
fn scroll_info(panel:H)->SI{let mut s=SI{size:std::mem::size_of::<SI>()as u32,mask:0x17,..Default::default()};assert_ne!(unsafe{GetScrollInfo(panel,1,&mut s)},0);assert!(s.page>0);assert!(s.pos>=s.min&&s.pos<=s.max-(s.page as i32-1).max(0));s}
fn scroll_max(s:&SI)->i32{(s.max-(s.page as i32-1).max(0)).max(s.min)}
fn screen_rect(w:H)->Rect{let mut r=Rect::default();assert_ne!(unsafe{GetWindowRect(w,&mut r)},0);r}
fn client_screen(w:H)->Rect{let mut r=Rect::default();assert_ne!(unsafe{GetClientRect(w,&mut r)},0);let mut a=Pt{x:r.l,y:r.t};let mut b=Pt{x:r.r,y:r.b};unsafe{assert_ne!(ClientToScreen(w,&mut a),0);assert_ne!(ClientToScreen(w,&mut b),0);}Rect{l:a.x,t:a.y,r:b.x,b:b.y}}
fn clip(a:&Rect,b:&Rect)->Option<Rect>{let r=Rect{l:a.l.max(b.l),t:a.t.max(b.t),r:a.r.min(b.r),b:a.b.min(b.b)};(r.r>r.l&&r.b>r.t).then_some(r)}
fn centre(r:&Rect)->Pt{Pt{x:r.l+(r.r-r.l)/2,y:r.t+(r.b-r.t)/2}}
fn control_ids()->Vec<i32>{let mut r=Vec::new();for(base,n)in[(CARD_FIRST,12),(POINTER_FIRST,3),(SIZE_FIRST,3),(RATE_FIRST,3)]{for i in 0..n{r.push(base+i);}}r.extend([OPACITY_ID,SHAPES_ID,SOUNDS_ID,BAKED_ID,QUIET_ID,STARTUP_ID,UPDATES_ID]);r}
fn inspect_children(d:&SettingsWindow,panel:H,out:&mut std::fs::File,case:&str,phase:&str)->(usize,usize){
 let pr=client_screen(panel);let mut visible=0;let mut bad=0;let ids=control_ids();
 for id in ids{let h=ctrl(d,id);assert_eq!(unsafe{GetParent(h)},panel);let r=screen_rect(h);
  let v=clip(&r,&pr);let enabled=unsafe{IsWindowEnabled(h)}!=0;let shown=unsafe{IsWindowVisible(h)}!=0;
  let(hit,vw,vh)=if let Some(q)=v{let w=q.r-q.l;let hh=q.b-q.t;let mut p=centre(&q);assert_ne!(unsafe{ScreenToClient(panel,&mut p)},0);let found=unsafe{ChildWindowFromPointEx(panel,p,0x1|0x2|0x4)};if shown&&w>=4&&hh>=4{visible+=1;if enabled&&found!=h{bad+=1;}}(found==h,w,hh)}else{(false,0,0)};
  // Clipped child geometry is recorded, not called visible just because WS_VISIBLE is set.
  writeln!(out,"{case},{phase},{id},{},{},{},{},{vw},{vh},{enabled},{shown},{hit}",r.l-pr.l,r.t-pr.t,r.r-pr.l,r.b-pr.t).unwrap();
 }
 (visible,bad)
}
struct Snap{w:i32,h:i32,pixels:Vec<u8>,colors:usize}
fn capture_client(window:H,root:H)->Snap{unsafe{
 assert_ne!(IsWindowVisible(window),0,"window is not visible");
 let sr=client_screen(window);
 // Exact own-client crop of the composited desktop, not a reconstructed paint.
 // This harness is for disposable CI desktops only; prove sampled crop belongs
 // to our synthetic topmost root across the entire visible area before BitBlt.
 for y in (sr.t..sr.b).step_by(32).chain(std::iter::once(sr.b-1)){
  for x in (sr.l..sr.r).step_by(32).chain(std::iter::once(sr.r-1)){
   let hit=WindowFromPoint(Pt{x,y});
   assert!(!hit.is_null()&&GetAncestor(hit,2)==root,"native QA own-client crop occluded/desktop unavailable");
  }
 }
 let p=centre(&sr);assert_eq!(GetAncestor(WindowFromPoint(p),2),root);
 let mut r=Rect::default();assert_ne!(GetClientRect(window,&mut r),0);let w=r.r-r.l;let h=r.b-r.t;assert!((70..=4096).contains(&w)&&(60..=4096).contains(&h));
 let src=GetDC(null_mut());assert!(!src.is_null());let dc=CreateCompatibleDC(src);assert!(!dc.is_null());
 let bi=BitmapInfo{header:BitmapHeader{size:40,w,h:-h,planes:1,bpp:32,compression:0,image_size:0,xppm:0,yppm:0,used:0,important:0},color:0};let mut bits:H=null_mut();
 let bm=CreateDIBSection(dc,&bi,0,&mut bits,null_mut(),0);assert!(!bm.is_null()&&!bits.is_null());let old=SelectObject(dc,bm);assert!(!old.is_null()&&old as isize!=-1);
 let ok=BitBlt(dc,0,0,w,h,src,sr.l,sr.t,0x40cc0020);GdiFlush();
 let mut p=std::slice::from_raw_parts(bits.cast::<u8>(),(w*h*4)as usize).to_vec();
 SelectObject(dc,old);DeleteObject(bm);DeleteDC(dc);ReleaseDC(null_mut(),src);assert_ne!(ok,0,"native client BitBlt failed");
 let mut colors=std::collections::HashSet::new();for c in p.chunks_exact_mut(4){colors.insert((c[0],c[1],c[2]));c[3]=0;}
 assert!(colors.len()>20,"native live client capture is blank/invalid: {} colors",colors.len());Snap{w,h,pixels:p,colors:colors.len()}
}}
fn write_bmp(s:&Snap,path:&str){let(w,h)=(s.w,s.h);let stride=(w*3+3)&!3;let img_len=stride*h;let mut f=std::fs::File::create(path).unwrap();f.write_all(b"BM").unwrap();for n in [(54+img_len)as u32,0,54,40,w as u32,h as u32]{f.write_all(&n.to_le_bytes()).unwrap();}f.write_all(&1u16.to_le_bytes()).unwrap();f.write_all(&24u16.to_le_bytes()).unwrap();for n in [0u32,img_len as u32,0,0,0,0]{f.write_all(&n.to_le_bytes()).unwrap();}let mut row=vec![0u8;stride as usize];for y in(0..h).rev(){for x in 0..w{let i=((y*w+x)*4)as usize;let j=(x*3)as usize;row[j..j+3].copy_from_slice(&s.pixels[i..i+3]);}f.write_all(&row).unwrap();}}
fn diff(a:&Snap,b:&Snap)->(usize,u8){assert_eq!((a.w,a.h),(b.w,b.h));let mut count=0;let mut max=0;for(x,y)in a.pixels.chunks_exact(4).zip(b.pixels.chunks_exact(4)){let d=x[0].abs_diff(y[0]).max(x[1].abs_diff(y[1])).max(x[2].abs_diff(y[2]));if d>0{count+=1;max=max.max(d);}}(count,max)}

#[repr(C)]struct Paint{dc:H,erase:i32,rect:Rect,restore:i32,inc_update:i32,reserved:[u8;32]}
#[link(name="gdi32")]extern "system"{fn CreateSolidBrush(color:u32)->H;}
#[link(name="user32")]extern "system"{fn BeginPaint(w:H,p:*mut Paint)->H;fn EndPaint(w:H,p:*const Paint)->i32;fn FillRect(dc:H,r:*const Rect,b:H)->i32;}
static FLIP:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
unsafe extern "system" fn fixture(w:H,msg:u32,wp:usize,lp:isize)->isize{if msg==15{
 let mut p:Paint=std::mem::zeroed();let dc=BeginPaint(w,&mut p);let mut r=Rect::default();GetClientRect(w,&mut r);
 let colors=if FLIP.load(std::sync::atomic::Ordering::Relaxed){[0x00e8ac88u32,0x00b9d1ff]}else{[0x00a1b0fcu32,0x00f0b878]};
 let mid=(r.r-r.l)/2;for (i,col) in colors.into_iter().enumerate(){let a=Rect{l:if i==0{r.l}else{mid},t:r.t,r:if i==0{mid}else{r.r},b:r.b};let b=CreateSolidBrush(col);FillRect(dc,&a,b);DeleteObject(b);}
 EndPaint(w,&p);return 0
 }DefWindowProcW(w,msg,wp,lp)}
fn capture_pair(d:&mut SettingsWindow,fixture_window:H,theme:bool,out:&str,mode:&str){d.set_theme_for_test(theme);full_redraw(d.hwnd().0);std::thread::sleep(std::time::Duration::from_millis(600));settle();let a=capture_client(d.hwnd().0,d.hwnd().0);write_bmp(&a,&format!("{out}/{mode}-{}-a.bmp",if theme{"dark"}else{"light"}));
 FLIP.fetch_xor(true,std::sync::atomic::Ordering::Relaxed);full_redraw(fixture_window);std::thread::sleep(std::time::Duration::from_millis(700));full_redraw(d.hwnd().0);std::thread::sleep(std::time::Duration::from_millis(500));settle();let b=capture_client(d.hwnd().0,d.hwnd().0);write_bmp(&b,&format!("{out}/{mode}-{}-b.bmp",if theme{"dark"}else{"light"}));let(n,delta)=diff(&a,&b);
 println!("mode={} native_backdrop_configured={} theme={} own_client_diff_pixels={} max_channel_delta={} genuine_fixture_response={}",mode,d.backdrop_active_for_test(),if theme{"dark"}else{"light"},n,delta,n>0&&delta>0);
 // Verify actual card foreground, not just full-window color count. The old
 // extended frame erased this light label and its orange selection accent.
 let r=screen_rect(ctrl(d,CARD_FIRST));let c=client_screen(d.hwnd().0);let rr=Rect{l:(r.l-c.l).max(0),t:(r.t-c.t).max(0),r:(r.r-c.l).min(b.w),b:(r.b-c.t).min(b.h)};
 let mut text=0;let mut accent=0;for y in rr.t..rr.b{for x in rr.l..rr.r{let i=((y*b.w+x)*4)as usize;let blue=b.pixels[i];let green=b.pixels[i+1];let red=b.pixels[i+2];if red>180&&red>green.saturating_add(25)&&red>blue.saturating_add(50){accent+=1;}if y>=rr.b-22&&y<rr.b-3&&x>=rr.l+5&&x<rr.r-5{if if theme{red>190&&green>190&&blue>190}else{red<135&&green<135&&blue<135}{text+=1;}}}}
 println!("mode={mode} theme={theme} selected_card_accent_pixels={accent} readable_label_pixels={text}");assert!(accent>15&&text>8,"real native selected card lost accent/label");
}
pub fn glass_probe(){let out="glass-results";std::fs::create_dir_all(out).unwrap();let owner=Owner::new();let mut d;unsafe{
 let c=wide("CatCursor.Glass.ProbeFixture");let wc=WndClass{style:0,proc:Some(fixture),cls_extra:0,wnd_extra:0,instance:owner.inst.0,icon:null_mut(),cursor:null_mut(),background:null_mut(),menu:null(),class:c.as_ptr()};assert_ne!(RegisterClassW(&wc),0);
 let mut mon=MonInfo{size:std::mem::size_of::<MonInfo>()as u32,..Default::default()};assert_ne!(GetMonitorInfoW(MonitorFromWindow(owner.h.0,2),&mut mon),0);
 let fx=CreateWindowExW(0x80,c.as_ptr(),wide("Test-owned backdrop fixture").as_ptr(),0x80000000,mon.work.l,mon.work.t,mon.work.r-mon.work.l,mon.work.b-mon.work.t,null_mut(),null_mut(),owner.inst.0,null_mut());assert!(!fx.is_null());ShowWindow(fx,5);full_redraw(fx);
 d=SettingsWindow::open(owner.inst,owner.h,&Settings::default(),false,false,"").unwrap();assert!(d.is_modern());for i in 0..15{assert!(!ctrl(&d,CARD_FIRST+i).is_null(),"missing native card {i}");}
 let root=d.hwnd().0;let w=(mon.work.r-mon.work.l-12).min(990).max(400);let h=(mon.work.b-mon.work.t-12).min(740).max(350);assert_ne!(SetWindowPos(root,(-1isize)as H,mon.work.l+(mon.work.r-mon.work.l-w)/2,mon.work.t+(mon.work.b-mon.work.t-h)/2,w,h,0x10),0);
 capture_pair(&mut d,fx,false,out,"system");capture_pair(&mut d,fx,true,out,"system");
 d.set_glass_for_test(Some(false));capture_pair(&mut d,fx,false,out,"opaque");capture_pair(&mut d,fx,true,out,"opaque");
 d.set_glass_for_test(Some(true));capture_pair(&mut d,fx,false,out,"qa-forced");capture_pair(&mut d,fx,true,out,"qa-forced");
 // Audit actual native DIBs in both themes, including a cream/white avatar.
 // The screen fixture only proves real Acrylic when composition responds.
 for dark in [false,true]{
  d.set_theme_for_test(dark);tap(&d,CARD_FIRST+3);settle();full_redraw(d.hwnd().0);
  let rows=d.glass_alpha_probe_for_test();assert_eq!(rows.len(),14,"all semantic regions returned");
  for (name,zero,partial,opaque,bad,white) in rows{
   println!("alpha-audit theme={} region={} zero={} partial={} opaque={} invalid_premul={} opaque_white={}",dark,name,zero,partial,opaque,bad,white);
   assert_eq!(bad,0,"invalid premult in {name}");
   assert!(partial>30,"opaque or empty semantic surface {name}");
   if name=="preview"{assert!(opaque>100&&white>20,"white avatar must retain opaque highlights");}
   if ["selected-card","ordinary-card","pointer","toggle","trackbar","language","reset","apply"].contains(&name.as_str()){assert!(opaque>5,"foreground lost in {name}");}
  }
  tap(&d,CARD_FIRST);settle();
 }
 d.set_glass_for_test(None);
 d.close();DestroyWindow(fx);UnregisterClassW(c.as_ptr(),owner.inst.0);
 }}
}
#[cfg(windows)]fn main(){{let asset=m2::embedded::embedded_pack().expect("embedded CatPack");clip_index::initialize_runtime(&asset).expect("pack runtime index");}win::glass_probe();}
