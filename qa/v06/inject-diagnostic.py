# QA-only: replace candidate UI source in disposable runner; never in production build.
from pathlib import Path
p=Path("src/modern_settings.rs")
s=p.read_text(encoding="utf-8")
def one(a,b):
    global s
    if s.count(a)!=1: raise RuntimeError("anchor mismatch "+a[:60])
    s=s.replace(a,b)
one("unsafe fn paint_proc(w:H,main:bool)", """static QA_SKIPPED_PAINT:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
static QA_SKIPPED_DRAW:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
#[doc(hidden)]pub fn qa_take_skipped_paints()->(usize,usize){
 use std::sync::atomic::Ordering::Relaxed;
 (QA_SKIPPED_PAINT.swap(0,Relaxed),QA_SKIPPED_DRAW.swap(0,Relaxed))
}
unsafe fn paint_proc(w:H,main:bool)""")
one("else{retry=true;}}EndPaint","else{QA_SKIPPED_PAINT.fetch_add(1,std::sync::atomic::Ordering::Relaxed);retry=true;}}EndPaint")
one("else if !d.hwnd.is_null()&&IsChild(w,d.hwnd)!=0{InvalidateRect(d.hwnd,null(),0);}","else if !d.hwnd.is_null()&&IsChild(w,d.hwnd)!=0{QA_SKIPPED_DRAW.fetch_add(1,std::sync::atomic::Ordering::Relaxed);InvalidateRect(d.hwnd,null(),0);}")
one("fn InvalidateRect(w:H,r:*const Rect,erase:i32)->i32;","fn InvalidateRect(w:H,r:*const Rect,erase:i32)->i32;fn UpdateWindow(w:H)->i32;")
one("SetWindowPos(h,null_mut(),q.l,q.t,q.w(),q.h(),LAYOUT_MOVE_FLAGS);","SetWindowPos(h,null_mut(),q.l,q.t,q.w(),q.h(),LAYOUT_MOVE_FLAGS);if panel&&std::env::var_os(\"CATCURSOR_QA_FORCE_REENTRY\").is_some(){InvalidateRect(h,null(),0);UpdateWindow(h);}")
p.write_text(s,encoding="utf-8")
