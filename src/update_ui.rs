//! User-initiated update UI and background work. The window and download
//! threads are short-lived, do not own an App pointer and never install by
//! themselves. The UI thread saves settings before authorizing the helper.
use crate::{update_download::{self, Asset}, update_install::Stage, updates::{self, Release}};
use std::{cell::Cell,sync::{Arc,Mutex,atomic::{AtomicBool,AtomicU64,Ordering}},thread};
use windows::{core::{HRESULT,PCWSTR},Win32::{Foundation::{HWND,WPARAM,LPARAM},UI::{Controls::{TaskDialogIndirect,TASKDIALOGCONFIG,TASKDIALOG_BUTTON,TASKDIALOG_NOTIFICATIONS,TDF_ALLOW_DIALOG_CANCELLATION,TDF_CALLBACK_TIMER,TDF_SHOW_PROGRESS_BAR,TDN_TIMER,TDN_CREATED,TDN_BUTTON_CLICKED,TDM_SET_PROGRESS_BAR_POS,TDM_CLICK_BUTTON},WindowsAndMessaging::SendMessageW}}};

const DOWNLOAD:i32=1001;
const LATER:i32=1002;
const BROWSER:i32=1003;
fn tr<'a>(english:bool, en:&'a str,zh:&'a str)->&'a str{if english{en}else{zh}}
fn wide(s:&str)->Vec<u16>{s.encode_utf16().filter(|v|*v!=0).chain(Some(0)).collect()}
#[derive(Default)]
struct Progress {done:AtomicU64,total:AtomicU64,finished:AtomicBool}
struct DialogContext<'a> {
    cancel:&'a AtomicBool,
    progress:Option<&'a Progress>,
    closing:Cell<bool>,
}
unsafe extern "system" fn dialog_callback(hwnd:HWND,msg:TASKDIALOG_NOTIFICATIONS,w:WPARAM,_:LPARAM,data:isize)->HRESULT{
    // The pointer is borrowed from the synchronous TaskDialogIndirect call on
    // this thread and never escapes it. No allocations or panics here.
    if data==0 {return HRESULT(0)}
    let context=&*(data as *const DialogContext<'_>);
    if msg==TDN_TIMER || msg==TDN_CREATED {
        if let Some(p)=context.progress{
            let done=p.done.load(Ordering::Relaxed);
            let total=p.total.load(Ordering::Relaxed);
            let percent=if total==0{0}else{done.saturating_mul(100).checked_div(total).unwrap_or(0).min(100)};
            let _=SendMessageW(hwnd,TDM_SET_PROGRESS_BAR_POS.0 as u32,WPARAM(percent as usize),LPARAM(0));
        }
        if context.cancel.load(Ordering::Acquire)||context.progress.is_some_and(|p|p.finished.load(Ordering::Acquire)){
            if !context.closing.replace(true){
                let _=SendMessageW(hwnd,TDM_CLICK_BUTTON.0 as u32,WPARAM(LATER as usize),LPARAM(0));
            }
        }
    }
    if msg==TDN_BUTTON_CLICKED&&context.progress.is_some()&&!context.closing.get(){
        // Any explicit click or Escape during download cancels, even if EOF
        // and a user cancellation happened at nearly the same instant.
        let _=w;context.cancel.store(true,Ordering::Release);
    }
    HRESULT(0)
}
fn dialog(heading:&str,content:&str,choices:&[(i32,&str)],context:&DialogContext<'_>)->Option<i32>{
    if context.cancel.load(Ordering::Acquire){return Some(LATER);}
    let title=wide("ChasePaw");
    let heading=wide(heading);let content=wide(content);
    let labels:Vec<Vec<u16>>=choices.iter().map(|(_,s)|wide(s)).collect();
    let buttons:Vec<_>=choices.iter().zip(&labels).map(|((id,_),label)|TASKDIALOG_BUTTON{nButtonID:*id,pszButtonText:PCWSTR(label.as_ptr())}).collect();
    let mut flags=TDF_ALLOW_DIALOG_CANCELLATION|TDF_CALLBACK_TIMER;
    if context.progress.is_some(){flags|=TDF_SHOW_PROGRESS_BAR;}
    let cfg=TASKDIALOGCONFIG{cbSize:std::mem::size_of::<TASKDIALOGCONFIG>() as u32,
        dwFlags:flags, pszWindowTitle:PCWSTR(title.as_ptr()),pszMainInstruction:PCWSTR(heading.as_ptr()),
        pszContent:PCWSTR(content.as_ptr()),cButtons:buttons.len() as u32,pButtons:buttons.as_ptr(),
        nDefaultButton:LATER,pfCallback:Some(dialog_callback),lpCallbackData:context as *const _ as isize,cxWidth:330,
        ..Default::default()};
    let mut selected=0;
    unsafe{TaskDialogIndirect(&cfg,Some(&mut selected),None,None)}.ok()?;
    Some(selected)
}
fn browser(english:bool,release:&Release,cancel:&AtomicBool){
    // A cached notification's name can become stale after a repository
    // rename or reuse. Re-resolve the same selected stable tag + pinned
    // numerical CDN identity at the user's click. Never dispatch a stale URL,
    // arbitrary Location, or a URL from metadata/notes.
    let fresh=updates::fetch_latest_now(&||!cancel.load(Ordering::Acquire));
    let Some(fresh)=fresh.filter(|r|r.tag()==release.tag())else{
        message(english,tr(english,"The official release page could not be verified or the selected version changed. Please check for updates again.","无法确认官方发布页，或所选版本已变化。请重新检查更新。"),cancel);return
    };
    if cancel.load(Ordering::Acquire){return}
    let url=fresh.url();
    if updates::release_from_redirect(302,&url).as_ref()!=Some(&fresh){return;}
    let url=wide(&url);let op=wide("open");
    unsafe{crate::host::ShellExecuteW(std::ptr::null_mut(),op.as_ptr(),url.as_ptr(),std::ptr::null(),std::ptr::null(),1);}
}

fn message(english:bool,text:&str,cancel:&AtomicBool){if !cancel.load(Ordering::Acquire){
    let c=DialogContext{cancel,progress:None,closing:Cell::new(false)};
    let _=dialog(tr(english,"Update status","更新状态"),text,&[(LATER,tr(english,"Close","关闭"))],&c);
}}
fn failure(english:bool,release:&Release,text:&str,cancel:&AtomicBool){
    if cancel.load(Ordering::Acquire){return;}
    let text=format!("{}\n\n{}",tr(english,"The update was not installed. Your existing program is unchanged. You can download manually from the official release page.","更新没有安装，现有程序不受影响。可前往官方发布页手动下载。"),text);
    let ctx=DialogContext{cancel,progress:None,closing:Cell::new(false)};
    let choice=dialog(tr(english,"Could not prepare the update","无法准备更新"),&text,&[(BROWSER,tr(english,"Open release page","打开发布页")),(LATER,tr(english,"Close","关闭"))],&ctx);
    if !cancel.load(Ordering::Acquire){
        let open=choice==Some(BROWSER)||choice.is_none()&&unsafe{crate::host::MessageBoxW(std::ptr::null_mut(),wide(&format!("{}\n\n{}",text,tr(english,"Open the official release page?","是否打开官方下载页？"))).as_ptr(),wide("ChasePaw").as_ptr(),0x04|0x40|0x100)==6};
        if open{browser(english,release,cancel);}
    }
}
fn format_notes(notes:&str)->String{
    // Plain display only: strip NUL/control/bidi control, cap length; never
    // run markup, follow links or treat release notes as commands.
    let clean=notes.chars().filter(|c|(!c.is_control()||*c=='\n')&&!matches!(*c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')).take(900).collect::<String>();
    clean
}
pub struct Prepared {pub stage:Stage,pub asset:Asset}
fn download(english:bool,release:&Release,asset:Asset,cancel:Arc<AtomicBool>)->Option<Prepared>{
    let stage=match Stage::new(){Ok(s)=>s,Err(e)=>{failure(english,release,&e,&cancel);return None}};
    let progress=Arc::new(Progress::default());progress.total.store(asset.size,Ordering::Relaxed);
    let p=progress.clone();let c=cancel.clone();let a=asset.clone();
    let handle=match thread::Builder::new().name("catcursor-download".into()).spawn(move||{
        let r=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||update_download::download_to(&a,stage.candidate(),&||!c.load(Ordering::Acquire),&|n,total|{p.done.store(n,Ordering::Relaxed);p.total.store(total,Ordering::Relaxed);}))).unwrap_or_else(|_|Err("download worker stopped".into()));
        p.finished.store(true,Ordering::Release);
        r.map(|()|stage)
    }){Ok(h)=>h,Err(e)=>{failure(english,release,&e.to_string(),&cancel);return None}};
    let ctx=DialogContext{cancel:&cancel,progress:Some(&progress),closing:Cell::new(false)};
    let content=format!("{} {} · {:.2} MiB\n{}",tr(english,"Version","版本"),asset.tag,asset.size as f64/1048576.,tr(english,"Verifying the official file before restart. You can cancel until installation starts.","下载并校验官方文件，安装开始前可取消。"));
    let selected=dialog(tr(english,"Downloading update…","正在下载更新…"),&content,&[(LATER,tr(english,"Cancel download","取消下载"))],&ctx);
    if selected.is_none(){cancel.store(true,Ordering::Release);}
    // This is the dedicated UI worker, not the app UI thread. A cancelled
    // bounded HTTP call can finish unwinding here without blocking the pet.
    let result=handle.join().unwrap_or_else(|_|Err("download worker stopped".into()));
    if cancel.load(Ordering::Acquire){return None;}
    match result{Ok(stage)=>Some(Prepared{stage,asset}),Err(e)=>{failure(english,release,&e,&cancel);None}}
}
fn workflow(english:bool,_cached_release:Option<Release>,manual:bool,cancel:Arc<AtomicBool>)->Option<Prepared>{
    // Existing due-date and notification cache stay compatible (tag-only).
    // The user-facing update path must resolve the canonical name and pinned
    // identity anew. Never open a cached slug, particularly after migration.
    let release=match updates::fetch_latest_now(&||!cancel.load(Ordering::Acquire)){
        Some(r)=>r,None=>{if manual{message(english,tr(english,"Could not check for updates. Please retry later.","暂时无法检查更新，请稍后重试。"),&cancel);}return None}
    };
    if cancel.load(Ordering::Acquire){return None;}
    if !updates::is_newer(updates::INSTALLED_VERSION,release.tag()){
        if manual{message(english,tr(english,"You are using the latest version.","当前已是最新版本。"),&cancel);}return None
    }
    let asset=match update_download::fetch_asset(release.tag(),&||!cancel.load(Ordering::Acquire)){Ok(a)=>a,Err(e)=>{failure(english,&release,&e,&cancel);return None}};
    let body=format!("{} {}\n{} {}\n{} {:.2} MiB\n\n{}\n\n{}",
        tr(english,"Installed:","当前版本："),updates::INSTALLED_VERSION,tr(english,"Available:","最新版本："),asset.tag,
        tr(english,"Download:","下载大小："),asset.size as f64/1048576.,format_notes(&asset.notes),
        tr(english,"Download, verify and automatically restart. No settings or caches will be removed.","下载校验后自动更新并重启，保留设置和缓存。"));
    let context=DialogContext{cancel:&cancel,progress:None,closing:Cell::new(false)};
    let choice=dialog(tr(english,"ChasePaw update available","检测到新版本"),&body,&[
        (DOWNLOAD,tr(english,"Download and update","下载并更新")),
        (BROWSER,tr(english,"Open release page","打开发布页")),
        (LATER,tr(english,"Remind me later","稍后提醒"))],&context);
    if cancel.load(Ordering::Acquire){return None;}
    match choice{Some(DOWNLOAD)=>download(english,&release,asset,cancel),Some(BROWSER)=>{browser(english,&release,&cancel);None},None=>{failure(english,&release,tr(english,"Native update dialog is unavailable.","系统更新窗口不可用。"),&cancel);None},_=>None}
}
struct Shared{closed:bool,busy:bool,ready:Option<Prepared>,cancel:Arc<AtomicBool>,manual:bool}
impl Shared{
    fn may_publish(&self)->bool{!self.closed&&!self.cancel.load(Ordering::Acquire)}
    fn cancel_automatic(&mut self){if !self.manual{self.cancel.store(true,Ordering::Release);self.ready.take();}}
}
/// App owns this controller. Threads do not borrow its fields or an HWND;
/// posting occurs under the same lock used to invalidate the owner.
pub struct Controller{shared:Option<Arc<Mutex<Shared>>>}
impl Controller{
    pub fn new()->Self{Self{shared:None}}
    pub fn busy(&self)->bool{self.shared.as_ref().is_some_and(|s|{let s=s.lock().unwrap_or_else(|e|e.into_inner());s.busy||s.ready.is_some()})}
    pub fn start(&mut self,owner:usize,english:bool,release:Option<Release>,manual:bool){
        if self.busy(){return;}
        if let Some(s)=self.shared.as_ref(){let mut s=s.lock().unwrap_or_else(|e|e.into_inner());s.closed=true;s.cancel.store(true,Ordering::Release);}
        let cancel=Arc::new(AtomicBool::new(false));
        let shared=Arc::new(Mutex::new(Shared{closed:false,busy:true,ready:None,cancel:cancel.clone(),manual}));let worker=shared.clone();
        let spawned=thread::Builder::new().name("catcursor-update-ui".into()).spawn(move||{
            let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||workflow(english,release,manual,cancel))).unwrap_or(None);
            let mut s=worker.lock().unwrap_or_else(|e|e.into_inner());s.busy=false;
            if s.may_publish(){s.ready=result;if owner!=0{unsafe{crate::host::PostMessageW(owner as crate::host::H,crate::pump::MSG_UPDATE,0,0);}}}
        });
        if spawned.is_ok(){self.shared=Some(shared)}
    }
    pub fn cancel_auto(&mut self){
        if let Some(s)=self.shared.as_ref(){let mut s=s.lock().unwrap_or_else(|e|e.into_inner());s.cancel_automatic();}
    }
    pub fn take_ready(&mut self)->Option<Prepared>{let r=self.shared.as_ref()?.lock().unwrap_or_else(|e|e.into_inner()).ready.take();r}
}
impl Drop for Controller{fn drop(&mut self){if let Some(s)=self.shared.take(){let mut s=s.lock().unwrap_or_else(|e|e.into_inner());s.closed=true;s.cancel.store(true,Ordering::Release);s.ready.take();}}}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn plain_notes_drop_control_and_bidi(){assert_eq!(format_notes("hello\0\u{202e}world\nnext"),"helloworld\nnext");assert_eq!(format_notes(&"文".repeat(1000)).chars().count(),900);}
    #[test]fn controller_idle_without_worker_or_allocation(){let mut c=Controller::new();assert!(!c.busy());assert!(c.take_ready().is_none());c.cancel_auto();}
    #[test]fn disable_rejects_stale_automatic_completion_but_not_explicit_manual(){
        for manual in [false,true]{
            let mut s=Shared{closed:false,busy:true,ready:None,cancel:Arc::new(AtomicBool::new(false)),manual};
            assert!(s.may_publish());s.cancel_automatic();assert_eq!(s.may_publish(),manual);
            s.closed=true;assert!(!s.may_publish());
        }
    }
    fn click_own_dialog(id:i32,cancel:Arc<AtomicBool>)->thread::JoinHandle<bool>{
        thread::spawn(move||{
            use windows::Win32::UI::WindowsAndMessaging::{FindWindowW,GetWindowThreadProcessId};
            let class=wide("#32770");let title=wide("ChasePaw");
            let start=std::time::Instant::now();
            while start.elapsed()<std::time::Duration::from_secs(8){
                if let Ok(hwnd)=unsafe{FindWindowW(PCWSTR(class.as_ptr()),PCWSTR(title.as_ptr()))}{
                    let mut pid=0;unsafe{GetWindowThreadProcessId(hwnd,Some(&mut pid))};
                    if pid==std::process::id(){
                        let _=unsafe{crate::host::PostMessageW(hwnd.0,TDM_CLICK_BUTTON.0 as u32,id as usize,0)};
                        return true;
                    }
                }
                thread::sleep(std::time::Duration::from_millis(20));
            }
            cancel.store(true,Ordering::Release);false
        })
    }
    #[test]fn native_update_dialog_download_and_later_buttons(){
        for id in [DOWNLOAD,LATER]{
            let cancel=Arc::new(AtomicBool::new(false));let click=click_own_dialog(id,cancel.clone());
            let c=DialogContext{cancel:&cancel,progress:None,closing:Cell::new(false)};
            let chosen=dialog("Native QA: update available","This is a local dialog fixture. No download or install.",&[(DOWNLOAD,"Download and update"),(LATER,"Later")],&c);
            assert!(click.join().unwrap(),"native update window unavailable");assert_eq!(chosen,Some(id));assert!(!cancel.load(Ordering::Acquire));
        }
        println!("NATIVE_UPDATE_UI choices=download,later actual_taskdialog=true network=false");
    }
    #[test]fn native_progress_cancel_and_completion(){
        let cancel=Arc::new(AtomicBool::new(false));let progress=Progress::default();
        progress.total.store(100,Ordering::Relaxed);progress.done.store(50,Ordering::Relaxed);
        let click=click_own_dialog(LATER,cancel.clone());
        let c=DialogContext{cancel:&cancel,progress:Some(&progress),closing:Cell::new(false)};
        assert_eq!(dialog("Native QA: downloading","Local progress fixture",&[(LATER,"Cancel")],&c),Some(LATER));
        assert!(click.join().unwrap());assert!(cancel.load(Ordering::Acquire));
        let cancel=AtomicBool::new(false);let p=Progress::default();p.total.store(100,Ordering::Relaxed);p.done.store(100,Ordering::Relaxed);p.finished.store(true,Ordering::Release);
        let c=DialogContext{cancel:&cancel,progress:Some(&p),closing:Cell::new(false)};
        assert_eq!(dialog("Native QA: completed","Local verified completion fixture",&[(LATER,"Cancel")],&c),Some(LATER));
        assert!(!cancel.load(Ordering::Acquire));println!("NATIVE_UPDATE_UI progress_cancel_completion=true actual_taskdialog=true network=false");
    }
}
