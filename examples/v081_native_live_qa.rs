//! v0.8.1 Windows native settings + isolated production cache QA (not the full App).
//! No actual system cursor change, registry, audio, input injection, update network, or user data.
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
#[cfg(windows)] #[path="../src/cache.rs"] mod cache;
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
impl Owner{fn new()->Self{unsafe{let i=GetModuleHandleW(null());assert!(!i.is_null());let cls=wide("CatCursor.V081.LiveQA.Owner");let wc=WndClass{style:0,proc:Some(wndproc),cls_extra:0,wnd_extra:0,instance:i,icon:null_mut(),cursor:null_mut(),background:null_mut(),menu:null(),class:cls.as_ptr()};assert_ne!(RegisterClassW(&wc),0);let w=CreateWindowExW(0x80,cls.as_ptr(),wide("Synthetic UI QA owner").as_ptr(),0x80000000,0,0,1,1,null_mut(),null_mut(),i,null_mut());assert!(!w.is_null());Self{h:HWND(w),inst:HINSTANCE(i),cls}}}}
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
fn is_enabled(d:&SettingsWindow,id:i32)->bool{unsafe{IsWindowEnabled(ctrl(d,id))!=0}}
fn expect_live(expected:usize,value:isize)->(usize,isize,u32){
 let a=raw();assert_eq!(a.len(),1,"expected one live appearance event, got {a:?}");assert_eq!(a[0].0,LIVE_MODERN);
 let (w,l,serial)=decode_live(a[0].1).expect("bounded live event must decode");
 assert_eq!((w,l),(expected,value));assert_ne!(serial,0);println!("live event field={w} value={l} serial={serial}");(w,l,serial)
}
fn ack(d:&mut SettingsWindow,s:&mut Settings,e:(usize,isize,u32),startup:bool,success:bool){
 let (w,l,serial)=e;
 if success{let a=SettingAction::decode(WPARAM(w),LPARAM(l)).unwrap();a.apply(s);}
 d.ack_live(serial,w,s,success);
 d.refresh(s,false,startup,"");no_event();
}
fn live(d:&mut SettingsWindow,s:&mut Settings,id:i32,w:usize,l:isize,startup:bool){
 tap(d,id);let e=expect_live(w,l);ack(d,s,e,startup,true);
}
fn opacity_scroll(d:&SettingsWindow,value:usize,notification:usize){
 let bar=ctrl(d,OPACITY_ID);
 msg(bar,0x405,1,value as isize); // TBM_SETPOS
 msg(unsafe{GetParent(bar)},0x114,notification|(value<<16),bar as isize); // actual native WM_HSCROLL
}
fn apply_preferences(d:&mut SettingsWindow,s:&mut Settings,startup:&mut bool,expected_startup:Option<bool>){
 assert!(is_enabled(d,APPLY_ID),"staged preference must enable Apply");tap(d,APPLY_ID);let a=raw();
 assert_eq!(a.len(),1+usize::from(expected_startup.is_some()));assert_eq!(a[0].0,APPLY_MODERN);
 let p=decode_apply(a[0].1).expect("valid packed preferences");
 // Use the production preference merge used by App; live fields must survive
 // even if an Apply payload contains a stale appearance snapshot.
 let appearance=(s.coat,s.size,s.opacity,s.pointer);
 let mut stale=p;stale.coat=(s.coat+1)%15;stale.size=55;stale.opacity=10;stale.pointer=PointerMode::SystemDot;
 *s=s.with_preferences_from(stale);
 assert_eq!((s.coat,s.size,s.opacity,s.pointer),appearance);
 if let Some(on)=expected_startup{assert_eq!(a[1],(8,on as isize));*startup=on;}
 d.ack_preferences(s);if let Some(on)=expected_startup{d.ack_startup(on);}
 d.refresh(s,false,*startup,"");no_event();assert!(!is_enabled(d,APPLY_ID),"Apply still enabled after acknowledgement");
}
fn wait_ready(c:&mut crate::cache::FrameCache,coat:u8,scale:f64)->crate::cache::BakeStatus{
 let t=std::time::Instant::now();loop{let s=c.poll();assert_eq!((s.coat,s.scale.to_bits()),(coat as i32,scale.to_bits()),"stale target {s:?}");assert!(s.done>=0&&s.done<=s.total,"invalid progress {s:?}");
 if s.state==2{assert_eq!(s.done,s.total);assert!(!c.diagnostic_resources().0,"native session survived exact cache readiness");assert_eq!(c.diagnostic_bake_pool().1,0,"worker survived ready");assert!(!crate::m2::embedded::embedded_pack_is_loaded(),"decoded pack retained in ready cache");println!("cache ready coat={coat} scale={scale} seconds={:.3} count={} pool={:?}",t.elapsed().as_secs_f64(),s.total,c.diagnostic_bake_pool());return s}
 assert_eq!(s.state,1,"failed bake: {s:?}");assert!(t.elapsed()<std::time::Duration::from_secs(240),"bake timeout");pump();std::thread::sleep(std::time::Duration::from_millis(20));}
}
fn frame_same(a:&crate::render::Frame,b:&crate::render::Frame){assert_eq!((a.width,a.height,a.x,a.y),(b.width,b.height,b.x,b.y));assert!(a.pixels==b.pixels,"BGRA differs between actual warm cache and realtime");}
fn cache_case(){
 use crate::{cache::FrameCache,clip_index::{sprite_id,Clip}};
 use std::{fs,path::Path,time::{Duration,Instant,SystemTime,UNIX_EPOCH}};
 let stamp=SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
 let home=std::env::temp_dir().join(format!("catcursor-v081-native-{}-{stamp}",std::process::id()));
 fs::create_dir(&home).unwrap();
 std::env::set_var("LOCALAPPDATA",&home);
 let dir=home.join("CatCursorPure").join(crate::cache::cache_namespace());
 let key=|coat:u8,scale:f64|dir.join(format!("cat-{coat}-{:016x}.ccrp",scale.to_bits()));
 let fingerprint=|p:&Path|{let m=fs::metadata(p).unwrap();(m.modified().unwrap(),m.len())};
 let coat=6u8;let a=0.275f64;let b=0.39f64;
 let id=sprite_id(coat,Clip::Idle,0.0,0.0);
 // Start in realtime. No disk pack, no bake coordinator; verify actual Direct2D output.
 let mut c=FrameCache::new();c.set_qa_worker_count(2).unwrap();c.set_target(coat,a);
 let reference=c.frame(id,a).unwrap();
 assert_eq!(c.poll().state,0);assert!(!c.diagnostic_resources().1);assert!(!dir.exists());
 c.set_baked(true);
 // Enabling cache cannot immediately launch a stale target before real monitor scale is supplied.
 assert_eq!(c.poll().state,0);assert_eq!(c.diagnostic_bake_pool(),(0,0,0));
 c.set_target(coat,a);wait_ready(&mut c,coat,a);
 let pa=key(coat,a);assert!(pa.is_file());let fa=fingerprint(&pa);
 c.clear();frame_same(&reference,&c.frame(id,a).unwrap());assert!(!c.diagnostic_resources().0);
 c.set_target(coat,b);wait_ready(&mut c,coat,b);let pb=key(coat,b);let fb=fingerprint(&pb);
 let begin=Instant::now();c.set_target(coat,a);
 assert_eq!(c.poll().state,2,"warm exact key must be synchronous with no old work");assert_eq!(c.diagnostic_bake_pool().0,0);
 println!("warm size return {:.3}ms",begin.elapsed().as_secs_f64()*1000.);
 // Pointer/opacity affect screen presentation, not the target key. Multiple unchanged exact key requests must not restart.
 for _ in 0..20{c.set_target(coat,a);assert_eq!(c.poll().state,2);assert_eq!(c.diagnostic_bake_pool(),(0,0,0));}
 assert_eq!(fingerprint(&pa),fa);assert_eq!(fingerprint(&pb),fb);
 // Rapid changes during actual cold job: latest completed warm key must win and old staging must disappear.
 let cold=0.58;
 // Trailing 200 ms debounce: send three size targets for one coat. The display
 // can render a genuine current target frame while no background pool is active.
 // Test actual elapsed time instead of assuming sleep duration equals wall time.
 let mut last=Instant::now();
 for scale in [0.275f64,0.39,cold]{
  let begin=Instant::now();c.defer_cold_bake();c.set_target(0,scale);last=begin;
  let st=c.poll();assert_eq!((st.state,st.coat,st.scale.to_bits(),st.done),(1,0,scale.to_bits(),0));
  assert_eq!(c.diagnostic_bake_pool(),(0,0,0),"cold job launched before delay");
  let current_id=sprite_id(0,Clip::Idle,0.0,0.0);
  let frame=c.frame(current_id,scale).unwrap();assert!(!frame.pixels.is_empty(),"no immediate realtime preview frame");
  assert_eq!(c.diagnostic_bake_pool(),(0,0,0),"display frame triggered premature background bake");
  std::thread::sleep(Duration::from_millis(60));
  assert!(begin.elapsed()<Duration::from_millis(190),"runner excessively delayed debounce observation");
  let st=c.poll();assert_eq!((st.state,st.done),(1,0));assert_eq!(c.diagnostic_bake_pool(),(0,0,0));
  println!("debounce current_scale={} elapsed={}ms",scale,begin.elapsed().as_millis());
 }
 assert!(!key(0,0.275).exists()&&!key(0,0.39).exists()&&!key(0,cold).exists(),"deferred size published");
 assert!(last.elapsed()<Duration::from_millis(190),"runner excessively delayed final debounce observation");
 let t=Instant::now();loop{
  let st=c.poll();assert_eq!(st.state,1);
  if last.elapsed()<Duration::from_millis(200){assert_eq!(c.diagnostic_bake_pool(),(0,0,0),"worker before trailing deadline");}
  if c.diagnostic_bake_pool().1>0&&st.done>0{assert!(st.done<st.total);assert!(last.elapsed()>=Duration::from_millis(200));println!("latest cold started after {}ms",last.elapsed().as_millis());break}
  assert!(t.elapsed()<Duration::from_secs(30),"no active cold bake");std::thread::sleep(Duration::from_millis(5));
 }
 let abandoned=[(1u8,0.58),(12,0.58),(14,0.58),(11,0.58),(3,0.58),(5,0.58),(6,0.58),(7,0.58)];
 for &(k,z) in &abandoned{c.set_target(k,z);let st=c.poll();assert_eq!((st.coat,st.scale.to_bits()),(k as i32,z.to_bits()));}
 let hot_start=Instant::now();c.defer_cold_bake();c.set_target(coat,a);
 assert!(c.diagnostic_resources().2,"completed warm pack not immediately installed while canceled worker drains");
 let st=c.poll();println!("hot handoff immediate state={} done={}/{} pool={:?} elapsed_ms={:.3}",st.state,st.done,st.total,c.diagnostic_bake_pool(),hot_start.elapsed().as_secs_f64()*1000.);
 assert_eq!((st.coat,st.scale.to_bits()),(coat as i32,a.to_bits()));
 assert_eq!(st.done,st.total,"warm pack not available during drain");assert!(matches!(st.state,1|2));
 c.clear();frame_same(&reference,&c.frame(id,a).unwrap());assert!(!c.diagnostic_resources().0,"hot handoff fell back to live renderer");
 wait_ready(&mut c,coat,a);assert_eq!(c.diagnostic_bake_pool().1,0);assert_eq!(c.diagnostic_bake_pool().0,0,"hot key unexpectedly spawned new cold job");
 assert!(!key(0,cold).exists(),"abandoned cold job published");
 for &(k,z) in &abandoned{assert!(!key(k,z).exists(),"superseded target published");}
 assert_eq!(fingerprint(&pa),fa);assert_eq!(fingerprint(&pb),fb);
 assert!(fs::read_dir(&dir).unwrap().all(|e|!e.unwrap().file_name().to_string_lossy().starts_with("staging-")),"orphan staging");
 c.clear();frame_same(&reference,&c.frame(id,a).unwrap());assert!(!c.diagnostic_resources().0);
 c.set_baked(false);c.set_target(coat,b);assert_eq!(c.poll().state,0);c.clear();let rt=c.frame(id,b).unwrap();assert!(!rt.pixels.is_empty());assert!(c.diagnostic_resources().0);assert_eq!(c.poll().state,0);
 c.set_baked(true);assert_eq!(c.poll().state,0,"enable should defer old target");c.set_target(coat,b);wait_ready(&mut c,coat,b);
 assert_eq!(fingerprint(&pa),fa);assert_eq!(fingerprint(&pb),fb);
 drop(c);fs::remove_dir_all(&home).unwrap();
 println!("PASS native FrameCache warm/cold/200ms trailing/rapid supersession, unchanged exact key no restart, disable realtime, deferred enable, BGRA/crop equality, no partial packs. Fixture does not run full App/Pet.");
}
pub fn run(){
 let owner=Owner::new();let mut s=Settings::default();let mut startup=false;
 let mut d=SettingsWindow::open(owner.inst,owner.h,&s,false,startup,"").unwrap();assert!(d.is_modern());assert!(d.is_open());assert!(d.title_icon_contract_for_test(),"native title bar icon must use the loaded application icon");println!("TITLE_ICON_NATIVE_PASS: small and large resource handles bound to actual HWND");no_event();
 println!("native settings DPI={}",unsafe{GetDpiForWindow(d.hwnd().0)});
 for base in [CARD_FIRST,POINTER_FIRST,SIZE_FIRST,RATE_FIRST]{let n=if base==CARD_FIRST{15}else{3};for i in 0..n{let c=ctrl(&d,base+i);assert_eq!(class(c),"button");assert_ne!(unsafe{GetWindowLongPtrW(c,-16)}&0x10000,0);}}
 assert_eq!(class(ctrl(&d,OPACITY_ID)),"msctls_trackbar32");
 assert_eq!(class(ctrl(&d,LANGUAGE_ID)),"combobox");
 for i in (1..15).chain(std::iter::once(0)){live(&mut d,&mut s,CARD_FIRST+i,1,i as isize,startup);assert_eq!(s.coat,i as u8);assert!(!is_enabled(&d,APPLY_ID));assert_eq!(is_enabled(&d,TIGHT_FIRST),s.tight_available());}
 // Production dialog save failure is independent of the effective setting ACK:
  // no stale preference draft or duplicate retry, and a successful retry clears it.
  d.set_save_failed(true);assert!(is_enabled(&d,APPLY_ID));
  tap(&d,APPLY_ID);assert_eq!(raw(),vec![(RETRY_SAVE,0)]);assert!(!is_enabled(&d,APPLY_ID));
  d.ack_save(true);assert!(is_enabled(&d,APPLY_ID));
  tap(&d,APPLY_ID);assert_eq!(raw(),vec![(RETRY_SAVE,0)]);
  d.ack_save(false);assert!(!is_enabled(&d,APPLY_ID));
  println!("PASS save-failure pending status and explicit same-value retry (owner ACK fixture)");
  // Repeated selected card must not emit another live event or dirty preferences.
 tap(&d,CARD_FIRST);assert!(raw().is_empty());assert!(!is_enabled(&d,APPLY_ID));
 // Stage multiple prefs first. Native owner must not receive any Apply before user clicks.
 tap(&d,RATE_FIRST+2);tap(&d,SOUNDS_ID);tap(&d,BAKED_ID);tap(&d,QUIET_ID);tap(&d,UPDATES_ID);tap(&d,STARTUP_ID);set_language(&d,1);
 assert!(raw().is_empty());assert!(is_enabled(&d,APPLY_ID));assert_eq!(s,Settings::default());
 live(&mut d,&mut s,CARD_FIRST+12,1,12,startup);
 live(&mut d,&mut s,SIZE_FIRST+2,2,116,startup);
 live(&mut d,&mut s,POINTER_FIRST,4,0,startup);assert!(is_enabled(&d,SHAPES_ID));
 tap(&d,SHAPES_ID);assert!(raw().is_empty());
 tap(&d,TIGHT_FIRST);tap(&d,TIGHT_FIRST+1);assert!(raw().is_empty());
 // Exercise native TB_THUMBTRACK notifications and delayed ack overlap.
 opacity_scroll(&d,22,5);let e1=expect_live(3,22);
 opacity_scroll(&d,53,5);let e2=expect_live(3,53);
 assert!(e2.2!=e1.2);ack(&mut d,&mut s,e1,startup,true);
 assert_eq!(msg(ctrl(&d,OPACITY_ID),0x400,0,0),53,"old acknowledgement overwrote newest slider position");
 ack(&mut d,&mut s,e2,startup,true);
 opacity_scroll(&d,99,5);let e=expect_live(3,99);ack(&mut d,&mut s,e,startup,true);
 opacity_scroll(&d,99,8);assert!(raw().is_empty(),"TB_ENDTRACK duplicated unchanged value");
 assert_eq!(s.opacity,99);assert_eq!(msg(ctrl(&d,OPACITY_ID),0x400,0,0),99);
 // Fail an owner update: latest optimistic preview must roll back to applied state.
 opacity_scroll(&d,11,5);let e=expect_live(3,11);ack(&mut d,&mut s,e,startup,false);
 assert_eq!(s.opacity,99);assert_eq!(msg(ctrl(&d,OPACITY_ID),0x400,0,0),99);
 // Stage remains dirty across live ACK and scroll. Capture actual rendered light/dark window.
 assert!(is_enabled(&d,APPLY_ID));
 let panel=unsafe{GetParent(ctrl(&d,OPACITY_ID))};
 d.set_theme_for_test(false);assert!(d.title_icon_contract_for_test());let light=actual_screenshot(&d,"v081-live-light.bmp");msg(panel,0x115,7,0);let _=actual_screenshot(&d,"v081-live-light-bottom.bmp");msg(panel,0x115,6,0);
 d.set_theme_for_test(true);assert!(d.title_icon_contract_for_test());let dark=actual_screenshot(&d,"v081-live-dark.bmp");assert!(light-dark>45.);msg(panel,0x115,7,0);let _=actual_screenshot(&d,"v081-live-dark-bottom.bmp");msg(panel,0x115,6,0);
 no_event();assert!(is_enabled(&d,APPLY_ID));apply_preferences(&mut d,&mut s,&mut startup,Some(true));
 assert_eq!((s.coat,s.size,s.pointer,s.opacity),(12,116,PointerMode::Laser,99));
 assert_eq!((s.rate,s.shapes,s.sounds,s.baked,s.auto_quiet,s.updates,s.english),(RateMode::Fps30,false,false,true,false,false,true));
 assert_eq!(s.tight_options(),[true,false,true,true,false,false,false]);
 // Reset should immediately request changed appearance, but stage all other defaults.
 tap(&d,RESET_ID);let a=raw();assert_eq!(a.len(),4);
 let mut fields=std::collections::BTreeSet::new();
 for (w,l) in a{assert_eq!(w,LIVE_MODERN);let e=decode_live(l).unwrap();assert!(fields.insert(e.0));ack(&mut d,&mut s,e,startup,true);}
 assert_eq!(fields,std::collections::BTreeSet::from([1,2,3,4]));
 assert_eq!((s.coat,s.size,s.opacity,s.pointer),(0,78,100,PointerMode::System));
 assert!(s.baked&&s.english);assert!(is_enabled(&d,APPLY_ID));
 apply_preferences(&mut d,&mut s,&mut startup,Some(false));assert_eq!(s,Settings::default());
 tap(&d,PREVIEW_ID);assert_eq!(raw(),vec![(PREVIEW_SOUND,0)]);
 tap(&d,PAUSE_ID);assert_eq!(raw(),vec![(11,0)]);
 d.close();let a=raw();assert_eq!(a.len(),1);assert_eq!(a[0].0,12);assert!(!d.is_open());
 println!("PASS native 15 coat live, size/pointer/drag opacity, stale and failed ACK, staged preferences & startup, scroll/screenshots, reset and close");
 drop(d);drop(owner);
 cache_case();
}
}
#[cfg(windows)]fn main(){{let asset=m2::embedded::embedded_pack().expect("embedded CatPack");clip_index::initialize_runtime(&asset).expect("pack runtime index");}win::run();}
