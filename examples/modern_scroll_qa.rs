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
fn control_ids()->Vec<i32>{let mut r=Vec::new();for(base,n)in[(CARD_FIRST,15),(POINTER_FIRST,3),(SIZE_FIRST,3),(RATE_FIRST,3)]{for i in 0..n{r.push(base+i);}}r.extend([OPACITY_ID,SHAPES_ID,SOUNDS_ID,BAKED_ID,QUIET_ID,STARTUP_ID,UPDATES_ID]);r.extend(TIGHT_FIRST..=TIGHT_LAST);r}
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
 let ok=BitBlt(dc,0,0,w,h,src,sr.l,sr.t,0x00cc0020);GdiFlush();
 let mut p=std::slice::from_raw_parts(bits.cast::<u8>(),(w*h*4)as usize).to_vec();
 SelectObject(dc,old);DeleteObject(bm);DeleteDC(dc);ReleaseDC(null_mut(),src);assert_ne!(ok,0,"native client BitBlt failed");
 let mut colors=std::collections::HashSet::new();for c in p.chunks_exact_mut(4){colors.insert((c[0],c[1],c[2]));c[3]=0;}
 assert!(colors.len()>20,"native live client capture is blank/invalid: {} colors",colors.len());Snap{w,h,pixels:p,colors:colors.len()}
}}
fn write_bmp(s:&Snap,path:&str){let(w,h)=(s.w,s.h);let stride=(w*3+3)&!3;let img_len=stride*h;let mut f=std::fs::File::create(path).unwrap();f.write_all(b"BM").unwrap();for n in [(54+img_len)as u32,0,54,40,w as u32,h as u32]{f.write_all(&n.to_le_bytes()).unwrap();}f.write_all(&1u16.to_le_bytes()).unwrap();f.write_all(&24u16.to_le_bytes()).unwrap();for n in [0u32,img_len as u32,0,0,0,0]{f.write_all(&n.to_le_bytes()).unwrap();}let mut row=vec![0u8;stride as usize];for y in(0..h).rev(){for x in 0..w{let i=((y*w+x)*4)as usize;let j=(x*3)as usize;row[j..j+3].copy_from_slice(&s.pixels[i..i+3]);}f.write_all(&row).unwrap();}}
fn diff(a:&Snap,b:&Snap)->(usize,u8){assert_eq!((a.w,a.h),(b.w,b.h));let mut count=0;let mut max=0;for(x,y)in a.pixels.chunks_exact(4).zip(b.pixels.chunks_exact(4)){let d=x[0].abs_diff(y[0]).max(x[1].abs_diff(y[1])).max(x[2].abs_diff(y[2]));if d>0{count+=1;max=max.max(d);}}(count,max)}
fn lparam(p:Pt)->isize{(((p.y as u16 as u32)<<16)|(p.x as u16 as u32))as isize}
fn wheel(panel:H,delta:i16){let p=centre(&client_screen(panel));msg(panel,0x20a,(delta as u16 as usize)<<16,lparam(p));}
fn click_native(d:&SettingsWindow,id:i32,viewport:H)->bool{
 let h=ctrl(d,id);if unsafe{IsWindowEnabled(h)}==0{return false}
 let r=screen_rect(h);let view=client_screen(viewport);let Some(q)=clip(&r,&view)else{return false};if q.r-q.l<8||q.b-q.t<8{return false}
 let screen=centre(&q);let mut pos=screen;assert_ne!(unsafe{ScreenToClient(viewport,&mut pos)},0);
 if unsafe{ChildWindowFromPointEx(viewport,pos,0x1|0x2|0x4)}!=h{return false}
 let mut local=screen;assert_ne!(unsafe{ScreenToClient(h,&mut local)},0);
 // Real native button press/release. Never send synthetic WM_COMMAND to parent.
 msg(h,0x201,1,lparam(local));msg(h,0x202,0,lparam(local));settle();true
}
// Reveal each native control via its actual scrollbar line messages; a
// newly appended last section no longer puts the old preference rows at SB_BOTTOM.
fn reveal(d:&SettingsWindow,panel:H,id:i32)->bool{
 for _ in 0..160{let r=screen_rect(ctrl(d,id));let view=client_screen(panel);
  if clip(&r,&view).is_some_and(|q|q.r-q.l>=8&&q.b-q.t>=8){return true}
  let before=scroll_info(panel).pos;msg(panel,0x115,if r.t<view.t{0}else{1},0);
  if scroll_info(panel).pos==before{return false}
 }
 false
}
fn commit(d:&mut SettingsWindow,s:&mut Settings)->bool{
 if !raw().is_empty()||!click_native(d,APPLY_ID,d.hwnd().0){return false}
 let a=raw();if a.len()!=1||a[0].0!=APPLY_MODERN{return false}
 let Some(next)=decode_apply(a[0].1)else{return false};*s=next;d.refresh(s,false,false,"");no_event();true
}
fn check_clicks(d:&mut SettingsWindow,panel:H,s:&mut Settings)->bool{
 // Every new card is actually reached/clicked and committed (one is already
 // selected at the beginning of some scenarios, so cycle all three).
 for coat in [12,13,14]{let id=CARD_FIRST+coat as i32;
  if !reveal(d,panel,id)||!click_native(d,id,panel){return false}
  if s.coat as usize!=coat&&(!commit(d,s)||s.coat as usize!=coat){return false}
 }
 if !reveal(d,panel,BAKED_ID)||!click_native(d,BAKED_ID,panel){return false}
 let prev=s.baked;if !commit(d,s)||s.baked==prev{return false}
 if !reveal(d,panel,TIGHT_FIRST)||!click_native(d,TIGHT_FIRST,panel){return false}
 let prev=s.tight_follow;if !commit(d,s)||s.tight_follow==prev{return false}
 if s.tight_follow{
  let prev=s.tight_sit;
  if !reveal(d,panel,TIGHT_FIRST+1)||!click_native(d,TIGHT_FIRST+1,panel)||!commit(d,s)||s.tight_sit==prev{return false}
 }
 true
}

fn try_point(d:&SettingsWindow,panel:H,path:&str,phase:&str,case:&str,table:&mut std::fs::File,bounds:&mut std::fs::File,actual_dpi:u32,sim_dpi:u32)->(usize,usize,usize){
 let root=d.hwnd().0;settle();let p=scroll_info(panel);let(vis,bad)=inspect_children(d,panel,bounds,case,phase);
 let live=capture_client(panel,root);write_bmp(&live,&format!("{path}/{phase}-live.bmp"));
 full_redraw(root);let clean=capture_client(panel,root);write_bmp(&clean,&format!("{path}/{phase}-clean.bmp"));
 full_redraw(root);let confirm=capture_client(panel,root);let(unstable,_)=diff(&clean,&confirm);if unstable>0{write_bmp(&confirm,&format!("{path}/{phase}-unstable.bmp"));}
 let(n,max)=diff(&live,&clean);writeln!(table,"{case},{phase},{actual_dpi},{sim_dpi},{},{},{},{},{},{},{},{},{},{},{}",live.w,live.h,p.pos,scroll_max(&p),vis,bad,live.colors,clean.colors,n,max,unstable).unwrap();
 println!("{case}/{phase}: scroll {}/{}; {} visible; actual live vs clean {n} pixels max {max}; clean repeat {unstable}; child hits {bad}",p.pos,scroll_max(&p),vis);
 (n,unstable,bad)
}
pub fn scroll_regression(){
 let args:Vec<_>=std::env::args().collect();assert_eq!(args.len(),3,"modern_scroll_qa baseline|fixed output-dir");let fixed=match args[1].as_str(){"baseline"=>false,"fixed"=>true,_=>panic!("baseline|fixed")};let out=&args[2];std::fs::create_dir(out).expect("exclusive output directory");
 let owner=Owner::new();let mut s=Settings::default();let mut d=SettingsWindow::open(owner.inst,owner.h,&s,false,false,"").unwrap();assert!(d.is_modern());if std::env::var_os("CATCURSOR_QA_FORCE_GLASS").is_some(){d.set_glass_for_test(Some(true));println!("QA forced native backdrop configured={}",d.backdrop_active_for_test());}no_event();
 let root=d.hwnd().0;let panel=unsafe{GetParent(ctrl(&d,QUIET_ID))};assert!(!panel.is_null());
 let actual=unsafe{GetDpiForWindow(root)};assert!(actual>0);let mut mon=MonInfo{size:std::mem::size_of::<MonInfo>()as u32,..Default::default()};assert_ne!(unsafe{GetMonitorInfoW(MonitorFromWindow(root,2),&mut mon)},0);
 let mut table=std::fs::File::create(format!("{out}/scroll-results.csv")).unwrap();writeln!(table,"case,phase,actual_window_dpi,simulated_dpi,panel_w,panel_h,scroll_pos,scroll_max,visible_children,bad_hits,live_colors,clean_colors,different_pixels,max_channel_difference,repeat_clean_diff").unwrap();
 let mut bounds=std::fs::File::create(format!("{out}/child-bounds.csv")).unwrap();writeln!(bounds,"case,phase,id,left,top,right,bottom,visible_w,visible_h,enabled,shown,centre_hit").unwrap();
 let mut clicklog=std::fs::File::create(format!("{out}/click-results.csv")).unwrap();writeln!(clicklog,"case,native_clicks_ok").unwrap();
 let mut cases=0;let mut points=0;let mut visually_bad=0;let mut unstable=0;let mut hit_bad=0;let mut click_bad=0;let mut return_bad=0;
 let dims=screen_rect(root);let avail_w=(mon.work.r-mon.work.l-12).max(400);let avail_h=(mon.work.b-mon.work.t-12).max(350);
 unsafe{ShowWindow(root,5);assert_ne!(SetWindowPos(root,(-1isize) as H,dims.l,dims.t,dims.r-dims.l,dims.b-dims.t,0x10),0);}
 // Actual monitor DPI is a separate scenario. Synthetic DPI sends WM_DPICHANGED
 // to the production handler; never changes Windows monitor configuration.
 for(sim,simulated)in [(actual,false),(96,true),(120,true),(144,true),(168,true),(192,true)]{
  for dark in [false,true]{for narrow in [false,true]{
   let desired_w=if narrow{760}else{990};let desired_h=if narrow{530}else{740};
   let scale=sim as f64/96.;let w=((desired_w as f64*scale).round()as i32).min(avail_w);let h=((desired_h as f64*scale).round()as i32).min(avail_h);
   let x=mon.work.l+(mon.work.r-mon.work.l-w)/2;let y=mon.work.t+(mon.work.b-mon.work.t-h)/2;
   let proposed=Rect{l:x,t:y,r:x+w,b:y+h};
   if simulated{msg(root,0x02e0,(sim as usize)|((sim as usize)<<16),(&proposed as *const Rect)as isize);}else{assert_ne!(unsafe{SetWindowPos(root,null_mut(),x,y,w,h,0x4|0x10)},0);}
   d.set_theme_for_test(dark);
   let case=format!("{}-dpi{sim}-{}-{}{}",
    if simulated{"sim"}else{"actual"},if dark{"dark"}else{"light"},if narrow{"narrow"}else{"wide"},if w<((desired_w as f64*scale).round()as i32)||h<((desired_h as f64*scale).round()as i32){"-constrained"}else{""});
   let path=format!("{out}/{case}");std::fs::create_dir(&path).unwrap();cases+=1;
   // Important: resize/DPI/theme happens at the previous scroll state, no
   // pre-emptive RedrawWindow. Capture that native result before reset to top.
   let(a,b,c)=try_point(&d,panel,&path,"resize-theme",&case,&mut table,&mut bounds,actual,sim);points+=1;visually_bad+=(a>0)as usize;unstable+=(b>0)as usize;hit_bad+=c;
   msg(panel,0x115,6,0);full_redraw(root);
   let initial=scroll_info(panel);assert_eq!(initial.pos,initial.min);
   let top=capture_client(panel,root);write_bmp(&top,&format!("{path}/top.bmp"));let whole=capture_client(root,root);write_bmp(&whole,&format!("{path}/window-top.bmp"));
   // Burst in same message loop: reentrant native WM_PAINT must still render.
   for _ in 0..5{wheel(panel,-120);}
   for _ in 0..3{wheel(panel,120);}
   let(a,b,c)=try_point(&d,panel,&path,"wheel-burst",&case,&mut table,&mut bounds,actual,sim);points+=1;visually_bad+=(a>0)as usize;unstable+=(b>0)as usize;hit_bad+=c;
   msg(panel,0x115,3,0);
   let(a,b,c)=try_point(&d,panel,&path,"page-down",&case,&mut table,&mut bounds,actual,sim);points+=1;visually_bad+=(a>0)as usize;unstable+=(b>0)as usize;hit_bad+=c;
   // Deliberately pending native dirty regions BEFORE immediate scroll:
   // no intermediate pump or redraw. This is the reentrant-paint reproducer.
   unsafe{assert_ne!(InvalidateRect(panel,null(),0),0);for id in control_ids(){let c=ctrl(&d,id);InvalidateRect(c,null(),0);}}
   for _ in 0..4{wheel(panel,-120);wheel(panel,120);}
   wheel(panel,-120);
   let(a,b,c)=try_point(&d,panel,&path,"pending-dirty-scroll",&case,&mut table,&mut bounds,actual,sim);points+=1;visually_bad+=(a>0)as usize;unstable+=(b>0)as usize;hit_bad+=c;
   // Resize narrower and immediately restore while scrolled, without a pump.
   unsafe{assert_ne!(InvalidateRect(panel,null(),0),0);assert_ne!(SetWindowPos(root,null_mut(),x,y,(w-72).max(350),(h-48).max(300),0x4|0x10),0);assert_ne!(SetWindowPos(root,null_mut(),x,y,w,h,0x4|0x10),0);}
   let(a,b,c)=try_point(&d,panel,&path,"resize-reverse",&case,&mut table,&mut bounds,actual,sim);points+=1;visually_bad+=(a>0)as usize;unstable+=(b>0)as usize;hit_bad+=c;

   msg(panel,0x115,7,0);assert_eq!(scroll_info(panel).pos,scroll_max(&scroll_info(panel)));
   let(a,b,c)=try_point(&d,panel,&path,"bottom",&case,&mut table,&mut bounds,actual,sim);points+=1;visually_bad+=(a>0)as usize;unstable+=(b>0)as usize;hit_bad+=c;let whole=capture_client(root,root);write_bmp(&whole,&format!("{path}/window-bottom.bmp"));
   for _ in 0..4{wheel(panel,120);wheel(panel,-120);}
   msg(panel,0x115,6,0);
   let(a,b,c)=try_point(&d,panel,&path,"return-top",&case,&mut table,&mut bounds,actual,sim);points+=1;visually_bad+=(a>0)as usize;unstable+=(b>0)as usize;hit_bad+=c;
   let returned=capture_client(panel,root);let(n,_)=diff(&top,&returned);return_bad+=(n>0)as usize;
   let clickok=check_clicks(&mut d,panel,&mut s);click_bad+=(!clickok)as usize;writeln!(clicklog,"{case},{clickok}").unwrap();
   println!("{case}: top round-trip {n}px; real clicks={clickok}");
  }}
 }
 d.close();let _=raw();
 let summary=format!("mode={},cases={cases},checkpoints={points},live_diff_cases={visually_bad},unstable_clean_cases={unstable},bad_child_hits={hit_bad},bad_click_cases={click_bad},top_roundtrip_diff_cases={return_bad}",args[1]);println!("{summary}");std::fs::write(format!("{out}/summary.txt"),summary).unwrap();
 assert_eq!(cases,24);assert_eq!(points,168);
 if fixed{assert_eq!((visually_bad,unstable,hit_bad,click_bad,return_bad),(0,0,0,0,0),"native scroll regression gate");}
}

pub fn run(){
 let owner=Owner::new();let mut s=Settings::default();let mut startup=false;let mut d=SettingsWindow::open(owner.inst,owner.h,&s,false,startup,"").unwrap();assert!(d.is_modern(),"modern UI initialization failed; fallback alone does not meet new UI gate");assert!(d.is_open());no_event();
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
#[cfg(windows)]fn main(){{let asset=m2::embedded::embedded_pack().expect("embedded CatPack");clip_index::initialize_runtime(&asset).expect("pack runtime index");}win::scroll_regression();}
