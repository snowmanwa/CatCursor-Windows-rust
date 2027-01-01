//! Opt-in local cursor/drag context. Nothing here reads text, clipboard data,
//! key state, accessibility trees, images of windows, data objects, or records
//! a user's activity. There are no hooks, pointer writes, or new timers.
//!
//! Design reference: Nemo-TuTu/CatCursor-Native v1.1.8 (MIT), especially
//! cursor_shape.h and main.cpp's cursor/IME/drag probes. This intentionally
//! uses a stricter shape fit than the reference and never treats the ordinary
//! system precision cross as a spreadsheet cursor. Same-shape app cursors
//! cannot be distinguished semantically; ambiguous thin crosses are rejected.
use crate::text_fade::CursorTextRole;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum CursorRole {
    #[default]
    Unavailable,
    Other,
    Text,
    Spreadsheet,
    Resize,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum DragContext {
    #[default]
    Ball,
    TextSelection,
    FileDrag,
    Resize,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ContextOptions {
    pub advanced_text: bool,
    pub contextual_drag: bool,
    pub theme_active: bool,
    // Physical DPI integer, not cursor bitmap size. Reset cache on crossing.
    pub dpi: u32,
}
impl ContextOptions {
    fn enabled(self) -> bool { self.advanced_text || self.contextual_drag }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ScreenRect { pub left:i32,pub top:i32,pub right:i32,pub bottom:i32 }
impl ScreenRect {
    fn size(self) -> (i64,i64) {
        (i64::from(self.right)-i64::from(self.left), i64::from(self.bottom)-i64::from(self.top))
    }
    fn valid(self) -> bool { let (w,h)=self.size();w>0&&h>0 }
    fn overlaps(self, b:Self, padding:i32) -> bool {
        if !self.valid() || !b.valid() { return false; }
        let p=i64::from(padding);
        i64::from(self.left)-p<i64::from(b.right)&&i64::from(self.right)+p>i64::from(b.left)&&
        i64::from(self.top)-p<i64::from(b.bottom)&&i64::from(self.bottom)+p>i64::from(b.top)
    }
    fn near_point(self,p:(i32,i32),radius:i32)->bool{
        let one=Self{left:p.0,top:p.1,right:p.0.saturating_add(1),bottom:p.1.saturating_add(1)};
        self.overlaps(one,radius)
    }
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub(crate) struct ContextObservation {
    pub cursor: CursorRole,
    pub drag: DragContext,
    pub ime_overlap: bool,
}
impl ContextObservation {
    pub fn text_role(self)->CursorTextRole {
        if self.ime_overlap { return CursorTextRole::CandidateOverlap; }
        match self.cursor {
            CursorRole::Text|CursorRole::Spreadsheet => CursorTextRole::Text,
            CursorRole::Unavailable => CursorTextRole::Unavailable,
            _ => CursorTextRole::Other,
        }
    }
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
struct DragEvidence { shell_image:bool, ole_capture:bool, move_size:bool }

trait Probe {
    fn current_cursor(&mut self)->Option<usize>;
    fn known_role(&mut self, handle:usize)->Option<CursorRole>;
    fn inspect_shape(&mut self, handle:usize)->CursorRole;
    fn file_area(&mut self, p:(i32,i32))->bool;
    fn drag_evidence(&mut self,p:(i32,i32),file_origin:bool)->DragEvidence;
    fn ime_candidate(&mut self, pet:ScreenRect,padding:i32)->Option<ScreenRect>;
}
const CURSOR_GAP:f64=1.0/16.0;
const CURSOR_TTL:f64=0.5;
const DRAG_GAP:f64=1.0/8.0;
const IME_GAP:f64=0.25;

#[derive(Clone,Copy,Debug)]
struct RoleCache { handle:usize,role:CursorRole,expires:f64 }
#[derive(Debug,Default)]
pub(crate) struct ContextTracker {
    options:Option<ContextOptions>,
    last_t:Option<f64>,
    next_cursor:f64,
    next_drag:f64,
    next_ime:f64,
    cursor:CursorRole,
    cache:Option<RoleCache>,
    ime:Option<ScreenRect>,
    press:bool,
    file_origin:bool,
    drag:DragContext,
}
impl ContextTracker {
    pub fn reset(&mut self){ *self=Self::default(); }
    pub fn finish(&mut self) {
        self.press=false; self.file_origin=false; self.drag=DragContext::Ball; self.next_drag=0.;
    }
    pub fn drag_context(&self)->DragContext { self.drag }
    #[cfg(test)]
    pub(crate) fn confirm_drag_for_test(&mut self,kind:DragContext){assert!(self.press);self.drag=kind;}
    fn configure(&mut self,t:f64,options:ContextOptions)->bool {
        if !t.is_finite()||t<0.||!options.enabled() { self.reset();return false; }
        if self.options!=Some(options)||self.last_t.is_some_and(|last|t<last) {
            self.reset();self.options=Some(options);
        }
        self.last_t=Some(t);true
    }
    fn probe_cursor<P:Probe>(&mut self,t:f64,force:bool,p:&mut P){
        if !force&&t<self.next_cursor { return; }
        self.next_cursor=t+CURSOR_GAP;
        let Some(handle)=p.current_cursor().filter(|h|*h!=0) else {
            self.cursor=CursorRole::Unavailable; self.cache=None;return;
        };
        if let Some(c)=self.cache.filter(|c|c.handle==handle&&t<c.expires){
            self.cursor=c.role;return;
        }
        // All known system cursor roles are checked *before* inspecting a
        // custom shape. Handles are never retained across a DPI/theme change,
        // changed cursor handle, hidden cursor, or 500ms expiry.
        let role=p.known_role(handle).unwrap_or_else(||p.inspect_shape(handle));
        self.cache=Some(RoleCache{handle,role,expires:t+CURSOR_TTL});
        self.cursor=role;
    }
    fn begin_with<P:Probe>(&mut self,t:f64,p:(i32,i32),options:ContextOptions,probe:&mut P){
        if !self.configure(t,options)||!options.contextual_drag||self.press { return; }
        self.press=true;self.probe_cursor(t,true,probe);
        self.drag=match self.cursor {
            CursorRole::Text|CursorRole::Spreadsheet=>DragContext::TextSelection,
            CursorRole::Resize=>DragContext::Resize,
            _=>DragContext::Ball,
        };
        // A file list origin alone proves nothing: blank-area marquee
        // selection is still a normal ball drag. Confirm shell/OLE evidence
        // only during the current held press.
        self.file_origin=self.drag==DragContext::Ball&&probe.file_area(p);
        self.next_drag=t;
    }
    fn poll_with<P:Probe>(&mut self,t:f64,p:(i32,i32),held:bool,options:ContextOptions,
        pet:Option<ScreenRect>,probe:&mut P)->ContextObservation {
        if !self.configure(t,options){return ContextObservation::default();}
        if !held||!options.contextual_drag { self.finish(); }
        // No reconstructed press if an Up/Down event was lost or this option
        // was toggled mid-press: the next real primary Down starts fresh.
        if options.advanced_text || (held&&self.press&&self.drag==DragContext::Ball){
            self.probe_cursor(t,false,probe);
        } else if !options.advanced_text {self.cursor=CursorRole::Unavailable;self.cache=None;}
        if held&&self.press&&self.drag==DragContext::Ball&&t>=self.next_drag {
            self.next_drag=t+DRAG_GAP;
            let d=probe.drag_evidence(p,self.file_origin);
            // Foreground modal movement is independent of a file list or
            // custom shape. Actual border-resize role was checked at Down.
            if d.move_size {self.drag=DragContext::Resize;}
            else if self.file_origin&&(d.shell_image||d.ole_capture) {self.drag=DragContext::FileDrag;}
        }
        let mut ime_overlap=false;
        if options.advanced_text {
            if let Some(pet)=pet.filter(|x|x.valid()){
                if t>=self.next_ime { self.next_ime=t+IME_GAP;self.ime=probe.ime_candidate(pet,ime_pad(options.dpi)); }
                ime_overlap=self.ime.is_some_and(|r|r.overlaps(pet,ime_pad(options.dpi)));
            } else { self.ime=None;self.next_ime=0.; }
        } else {self.ime=None;self.next_ime=0.;}
        ContextObservation{cursor:self.cursor,drag:self.drag,ime_overlap}
    }
    #[cfg(windows)]
    pub fn begin(&mut self,t:f64,p:(i32,i32),options:ContextOptions){
        self.begin_with(t,p,options,&mut win::NativeProbe)
    }
    #[cfg(windows)]
    pub fn poll(&mut self,t:f64,p:(i32,i32),held:bool,options:ContextOptions,pet:Option<ScreenRect>)->ContextObservation{
        self.poll_with(t,p,held,options,pet,&mut win::NativeProbe)
    }
}
fn ime_pad(dpi:u32)->i32 { ((8*u64::from(dpi.clamp(48,768))+48)/96) as i32 }

// Only the visible cursor's owned GetIconInfo bitmaps enter this classifier.
// The shape fit is scale invariant, conceptually a neutral centered vertical
// caret or the union of two THICK orthogonal bars. Unknown/lumpy/arrowed
// shapes fail closed. Pixel-identical custom tools remain indistinguishable.
fn classify_shape(pixels:&[u32],w:usize,h:usize,hot:(u32,u32))->CursorRole{
    if !(8..=128).contains(&w)||!(8..=128).contains(&h)||pixels.len()!=w*h||
        hot.0 as usize>=w||hot.1 as usize>=h {return CursorRole::Other;}
    let opaque=|x:usize,y:usize|pixels[y*w+x]>>24>=128;
    let (mut x0,mut y0,mut x1,mut y1,mut count,mut colorful)=(w,h,0,0,0usize,0usize);
    for y in 0..h {for x in 0..w {
        if !opaque(x,y){continue;}
        count+=1;x0=x0.min(x);x1=x1.max(x);y0=y0.min(y);y1=y1.max(y);
        let q=pixels[y*w+x];let (r,g,b)=((q>>16)&255,(q>>8)&255,q&255);
        if r.max(g).max(b)-r.min(g).min(b)>48 {colorful+=1;}
    }}
    if count<10||colorful*20>count {return CursorRole::Other;}
    let (bw,bh)=(x1-x0+1,y1-y0+1);
    let dx=(2*i64::from(hot.0)-x0 as i64-x1 as i64).abs() as usize;
    let dy=(2*i64::from(hot.1)-y0 as i64-y1 as i64).abs() as usize;
    // Tight centered hotspot, measured in the actual bitmap, not assumed
    // nominal DPI. A typical arrow/hotspot-at-tip fails immediately.
    if dx>4.max(bw*3/10)||dy>4.max(bh*3/10){return CursorRole::Other;}
    let row_count=|y:usize|(x0..=x1).filter(|&x|opaque(x,y)).count();
    let col_count=|x:usize|(y0..=y1).filter(|&y|opaque(x,y)).count();
    // Every arm is separately constrained. A single center union estimate
    // cannot classify cross-shaped resize/move arrows with flared ends.
    if bw>=11&&bh>=11&&bw.max(bh)*4<=bw.min(bh)*5 {
        let oy=(bh/5).max(2);let ox=(bw/5).max(2);
        let (mut vmin,mut vmax,mut hmin,mut hmax)=(bw,0,bh,0);
        for y in (y0..y0+oy).chain(y1+1-oy..=y1){let n=row_count(y);vmin=vmin.min(n);vmax=vmax.max(n);}
        for x in (x0..x0+ox).chain(x1+1-ox..=x1){let n=col_count(x);hmin=hmin.min(n);hmax=hmax.max(n);}
        let vw=(vmin+vmax+1)/2;let hh=(hmin+hmax+1)/2;
        // Deliberate precision-cursor rejection. A 1–2px or thin normalized
        // line cross is never a spreadsheet classification.
        if vmin>=3.max((bw*18+99)/100)&&hmin>=3.max((bh*18+99)/100)
            &&vmax*100<=bw*57&&hmax*100<=bh*57
            &&vmax-vmin<=1.max(bw/12)&&hmax-hmin<=1.max(bh/12)
        {
            let vl=x0+(bw-vw)/2;let ht=y0+(bh-hh)/2;
            let(mut intersection,mut union)=(0usize,0usize);
            for y in y0..=y1 {for x in x0..=x1{
                let fit=(vl..vl+vw).contains(&x)||(ht..ht+hh).contains(&y);
                let real=opaque(x,y); intersection+=usize::from(fit&&real); union+=usize::from(fit||real);
            }}
            if union>0&&intersection*100>=union*88{return CursorRole::Spreadsheet;}
        }
    }
    if bh>=12&&bh*5>=bw*8 {
        let top=(bh/5).max(2);
        let start=y0+top;
        let end=y1+1-top;
        if start>=end {return CursorRole::Other;}
        let mut span_min=bw;let mut span_max=0;let mut middle_hits=0;
        for y in start..end {
            let n=row_count(y);span_min=span_min.min(n);span_max=span_max.max(n);middle_hits+=n;
            let mut l=x1;let mut r=x0;for x in x0..=x1 {if opaque(x,y){l=l.min(x);r=r.max(x);}}
            if n==0||r-l+1!=n||((l+r) as i64-(x0+x1) as i64).abs()>2.max((bw/5)as i64){
                return CursorRole::Other;
            }
        }
        if span_min==0||span_max-span_min>1.max(bw/12){return CursorRole::Other;}
        // A narrow solid caret has no serifs. It must be almost a rectangle
        // with an interior hotspot. This intentionally rejects pointed ends.
        if bw<=5.max(bh/7)&&bh>=bw*3&&count*100>=bw*bh*92 {
            return CursorRole::Text;
        }
        // A serif I-beam has flat moderate end caps on BOTH ends, each
        // visibly wider than its narrow uniform central stem.
        let cap_t=row_count(y0).max(row_count(y0+1));
        let cap_b=row_count(y1).max(row_count(y1-1));
        let top_max=(y0..start).map(row_count).max().unwrap_or(0);
        let bot_max=(end..=y1).map(row_count).max().unwrap_or(0);
        if span_max*100<=bw*58&&top_max>=span_max+2&&bot_max>=span_max+2&&
            cap_t*100>=top_max*80&&cap_b*100>=bot_max*80&&
            top_max.min(bot_max)*100>=top_max.max(bot_max)*75&&
            middle_hits>=span_min*(end-start)&&cap_t*100>=bw*72&&cap_b*100>=bw*72
        {return CursorRole::Text;}
    }
    CursorRole::Other
}

// Conservative classes from the reference's IME families, deliberately
// avoiding a wildcard "Candidate" or every "IME" window. No window title,
// edit controls or accessibility data are accessed.
// Rime WeaselPanel class is verified in rime/weasel WeaselUI/WeaselPanel.cpp
// (2fa60f0); other explicit names are conservative compatibility hints.
fn ime_class(c:&str)->bool{
    matches!(c,"Microsoft.IME.CandidateWindow"|"IME_CandidateWindow"|"MSCTFIME CandidateWindow"
        |"MSCTFIME UI"|"SoPY_Comp"|"SoPY_Cand"|"WeaselPanel"|"WeaselUI"|"WeTypeCandidateWindow"
        |"iFlyIME_CandidateWindow"|"QQPinyin_Candidate"|"BaiduIME_CandidateWindow")
}
fn candidate_geometry(r:ScreenRect)->bool{
    let(w,h)=r.size();
    (28..=2048).contains(&w)&&(16..=768).contains(&h)
}
fn file_origin_class(root:&str,hit:&str,p:(i32,i32),root_rect:Option<ScreenRect>)->bool{
    if matches!(root,"Progman"|"WorkerW"){return matches!(hit,"SysListView32"|"SHELLDLL_DefView");}
    if matches!(root,"CabinetWClass"|"ExploreWClass"|"#32770"){
        if matches!(hit,"DirectUIHWND"|"SysListView32"|"SysTreeView32"|"UIItemsView"){return true;}
        if matches!(hit,"Microsoft.UI.Content.DesktopChildSiteBridge"|"Windows.UI.Input.InputSite.WindowClass"){
            return root_rect.is_some_and(|r|i64::from(p.1)>=i64::from(r.top)+60);
        }
    }
    matches!(root,"TTOTAL_CMD"|"dopus.lister"|"EVERYTHING")&&
        matches!(hit,"SysListView32"|"SysTreeView32"|"TMyListBox"|"DOpusLister")
}

#[cfg(windows)]
mod win {
    use super::*;
    use std::{ffi::c_void,mem::{size_of,zeroed},ptr::{null,null_mut}};
    type H=*mut c_void;
    #[repr(C)] #[derive(Clone,Copy,Default)] struct Point{x:i32,y:i32}
    #[repr(C)] struct CursorInfo{size:u32,flags:u32,h:H,pos:Point}
    #[repr(C)] struct IconInfo{icon:i32,x:u32,y:u32,mask:H,color:H}
    #[repr(C)] struct Bitmap{kind:i32,width:i32,height:i32,row_bytes:i32,planes:u16,bpp:u16,bits:H}
    #[repr(C)] struct BitmapInfoHeader{size:u32,w:i32,h:i32,planes:u16,bpp:u16,compression:u32,image_size:u32,xppm:i32,yppm:i32,used:u32,important:u32}
    #[repr(C)] struct BitmapInfo{header:BitmapInfoHeader,color:u32}
    #[repr(C)] #[derive(Clone,Copy,Default)] struct Rect{left:i32,top:i32,right:i32,bottom:i32}
    #[repr(C)] struct GuiInfo{size:u32,flags:u32,active:H,focus:H,capture:H,menu_owner:H,move_size:H,caret:H,caret_rect:Rect}
    #[link(name="user32")]extern "system"{
        fn GetCursorInfo(info:*mut CursorInfo)->i32;
        fn LoadCursorW(instance:H,name:*const u16)->H;
        fn GetIconInfo(cursor:H,info:*mut IconInfo)->i32;
        fn GetDC(window:H)->H;
        fn ReleaseDC(window:H,dc:H)->i32;
        fn GetGUIThreadInfo(tid:u32,info:*mut GuiInfo)->i32;
        fn GetClassNameW(window:H,buf:*mut u16,max:i32)->i32;
        fn GetWindowRect(window:H,rect:*mut Rect)->i32;
        fn IsWindowVisible(window:H)->i32;
        fn IsIconic(window:H)->i32;
        fn WindowFromPoint(point:Point)->H;
        fn GetAncestor(window:H,flags:u32)->H;
        fn FindWindowW(class:*const u16,title:*const u16)->H;
        fn EnumWindows(callback:unsafe extern "system" fn(H,isize)->i32,data:isize)->i32;
        #[cfg(test)]fn CreateCursor(instance:H,x:i32,y:i32,w:i32,h:i32,and_bits:*const u8,xor_bits:*const u8)->H;
        #[cfg(test)]fn DestroyCursor(h:H)->i32;
        #[cfg(test)]fn CreateIconIndirect(info:*const IconInfo)->H;
        #[cfg(test)]fn RegisterClassW(class:*const TestWndClass)->u16;
        #[cfg(test)]fn UnregisterClassW(name:*const u16,instance:H)->i32;
        #[cfg(test)]fn DefWindowProcW(window:H,msg:u32,wparam:usize,lparam:isize)->isize;
        #[cfg(test)]fn CreateWindowExW(exstyle:u32,class:*const u16,name:*const u16,style:u32,x:i32,y:i32,w:i32,h:i32,parent:H,menu:H,instance:H,params:H)->H;
        #[cfg(test)]fn ShowWindow(window:H,cmd:i32)->i32;
        #[cfg(test)]fn DestroyWindow(window:H)->i32;
        #[cfg(test)]fn GetGuiResources(process:H,flags:u32)->u32;
    }
    #[link(name="gdi32")]extern "system"{
        fn GetObjectW(object:H,size:i32,out:H)->i32;
        fn DeleteObject(object:H)->i32;
        fn GetDIBits(dc:H,bitmap:H,first:u32,lines:u32,pixels:H,info:*mut BitmapInfo,usage:u32)->i32;
        #[cfg(test)]fn CreateDIBSection(dc:H,info:*const BitmapInfo,usage:u32,bits:*mut H,section:H,offset:u32)->H;
        #[cfg(test)]fn CreateBitmap(w:i32,h:i32,planes:u32,bpp:u32,bits:*const u8)->H;
    }
    #[cfg(test)]#[repr(C)]struct TestWndClass{style:u32,proc:unsafe extern "system" fn(H,u32,usize,isize)->isize,extra:i32,win_extra:i32,instance:H,icon:H,cursor:H,brush:H,menu:*const u16,class:*const u16}
    #[cfg(test)]#[link(name="kernel32")]extern "system"{fn GetCurrentProcess()->H;fn GetModuleHandleW(name:*const u16)->H;}
    pub(super) struct NativeProbe;
    struct IconOwned(IconInfo);
    impl Drop for IconOwned{fn drop(&mut self){unsafe{
        if !self.0.color.is_null(){DeleteObject(self.0.color);}
        if !self.0.mask.is_null(){DeleteObject(self.0.mask);}
    }}}
    struct Dc(H);
    impl Drop for Dc{fn drop(&mut self){unsafe{ReleaseDC(null_mut(),self.0);}}}
    fn dimensions(h:H)->Option<(usize,usize)>{
        if h.is_null(){return None;}
        let mut bm:Bitmap=unsafe{zeroed()};
        if unsafe{GetObjectW(h,size_of::<Bitmap>()as i32,(&mut bm as *mut Bitmap).cast())}!=size_of::<Bitmap>()as i32{return None;}
        let(w,h)=(usize::try_from(bm.width).ok()?,usize::try_from(bm.height).ok()?);
        ((8..=128).contains(&w)&&(8..=256).contains(&h)).then_some((w,h))
    }
    fn bits(dc:H,bmp:H,w:usize,h:usize)->Option<Vec<u32>>{
        if dimensions(bmp)!=Some((w,h)){return None;}
        let mut p=vec![0u32;w.checked_mul(h)?];
        let mut bi=BitmapInfo{header:BitmapInfoHeader{size:size_of::<BitmapInfoHeader>()as u32,
            w:w as i32,h:-(h as i32),planes:1,bpp:32,compression:0,image_size:0,xppm:0,yppm:0,used:0,important:0},color:0};
        (unsafe{GetDIBits(dc,bmp,0,h as u32,p.as_mut_ptr().cast(),&mut bi,0)}==h as i32).then_some(p)
    }
    fn inspect(h:H)->CursorRole{
        fn extract(h:H)->Option<CursorRole>{
            let mut ii:IconInfo=unsafe{zeroed()};
            if h.is_null()||unsafe{GetIconInfo(h,&mut ii)}==0{return None;}
            let ii=IconOwned(ii);
            if ii.0.icon!=0{return None;}
            let dc=Dc(unsafe{GetDC(null_mut())});
            if dc.0.is_null(){return None;}
            let(hotx,hoty)=(ii.0.x,ii.0.y);
            let (w,h,pixels)=if ii.0.color.is_null(){
                let(w,full)=dimensions(ii.0.mask)?;
                if full%2!=0||full<16{return None;}
                let h=full/2;
                let raw=bits(dc.0,ii.0.mask,w,full)?;
                let n=w*h;let mut p=vec![0u32;n];
                for i in 0..n{
                    let and=raw[i]&0xffffff!=0;let xor=raw[n+i]&0xffffff!=0;
                    p[i]=match(and,xor){(true,false)=>0,(true,true)=>0xff808080,(false,false)=>0xff000000,(false,true)=>0xffffffff};
                }(w,h,p)
            }else{
                let(w,h)=dimensions(ii.0.color)?;if h>128{return None;}
                let mut p=bits(dc.0,ii.0.color,w,h)?;
                let(min,max)=p.iter().fold((255u32,0u32),|(l,r),v|(l.min(v>>24),r.max(v>>24)));
                // Legacy color DDBs have no meaningful alpha. Their AND
                // bitmap is mandatory. A failed/mismatched mask rejects,
                // instead of guessing an entire opaque sprite.
                if max==0||min==255{
                    let mask=bits(dc.0,ii.0.mask,w,h)?;
                    for(i,v)in p.iter_mut().enumerate(){
                        let rgb=*v&0xffffff;let and=mask[i]&0xffffff!=0;
                        *v=match(and,rgb){(true,0)=>0,(true,_)=>0xff808080,(false,_)=>0xff000000|rgb};
                    }
                }(w,h,p)
            };
            Some(classify_shape(&pixels,w,h,(hotx,hoty)))
        }
        extract(h).unwrap_or(CursorRole::Other)
    }
    fn class(h:H)->Option<String>{
        if h.is_null(){return None;}
        let mut b=[0u16;128];
        let n=unsafe{GetClassNameW(h,b.as_mut_ptr(),b.len()as i32)};
        if n<=0||n as usize>=b.len()-1{return None;}
        String::from_utf16(&b[..n as usize]).ok()
    }
    fn rect(h:H)->Option<ScreenRect>{
        let mut r=Rect::default();
        if h.is_null()||unsafe{GetWindowRect(h,&mut r)}==0{return None;}
        let r=ScreenRect{left:r.left,top:r.top,right:r.right,bottom:r.bottom};
        r.valid().then_some(r)
    }
    struct ImeProbe{pet:ScreenRect,padding:i32,found:Option<ScreenRect>,visits:u16}
    unsafe extern "system" fn enum_ime(h:H,data:isize)->i32{
        let state=&mut *(data as *mut ImeProbe);
        state.visits+=1;if state.visits>512{return 0;}
        if IsWindowVisible(h)==0||IsIconic(h)!=0{return 1;}
        let Some(r)=rect(h) else{return 1};
        // Geometry first: at most nearby visible candidate windows need a
        // class query. All unrelated windows are discarded without names.
        if !candidate_geometry(r)||!r.overlaps(state.pet,state.padding){return 1;}
        if class(h).is_some_and(|c|ime_class(&c)){state.found=Some(r);return 0;}
        1
    }
    impl Probe for NativeProbe{
        fn current_cursor(&mut self)->Option<usize>{
            let mut c:CursorInfo=unsafe{zeroed()};c.size=size_of::<CursorInfo>()as u32;
            (unsafe{GetCursorInfo(&mut c)}!=0&&c.flags&1!=0&&c.flags&2==0&&!c.h.is_null()).then_some(c.h as usize)
        }
        fn known_role(&mut self,handle:usize)->Option<CursorRole>{
            // Query public roles afresh only on cache miss. In particular
            // IDC_CROSS and themed custom cross slots are NON-text, never
            // passed into the shape heuristic. No ownership of these shared
            // handles. New system slot IDs are included.
            const ROLES:[(usize,CursorRole);17]=[
                (32513,CursorRole::Text),
                (32642,CursorRole::Resize),(32643,CursorRole::Resize),
                (32644,CursorRole::Resize),(32645,CursorRole::Resize),
                (32646,CursorRole::Resize),
                (32512,CursorRole::Other),(32649,CursorRole::Other),(32514,CursorRole::Other),
                (32650,CursorRole::Other),(32648,CursorRole::Other),(32515,CursorRole::Other),
                (32651,CursorRole::Other),(32631,CursorRole::Other),(32516,CursorRole::Other),
                (32671,CursorRole::Other),(32672,CursorRole::Other),
            ];
            for(id,role)in ROLES{let h=unsafe{LoadCursorW(null_mut(),id as *const u16)};if !h.is_null()&&h as usize==handle{return Some(role);}}
            None
        }
        fn inspect_shape(&mut self,handle:usize)->CursorRole{inspect(handle as H)}
        fn file_area(&mut self,p:(i32,i32))->bool{
            let h=unsafe{WindowFromPoint(Point{x:p.0,y:p.1})};
            if h.is_null(){return false;}
            let root=unsafe{GetAncestor(h,2)};
            let Some(r)=class(root)else{return false;};let Some(c)=class(h)else{return false;};
            file_origin_class(&r,&c,p,rect(root))
        }
        fn drag_evidence(&mut self,p:(i32,i32),file_origin:bool)->DragEvidence{
            let mut gui:GuiInfo=unsafe{zeroed()};gui.size=size_of::<GuiInfo>()as u32;
            let valid=unsafe{GetGUIThreadInfo(0,&mut gui)}!=0;
            let move_size=valid&&gui.flags&2!=0;
            if !file_origin||move_size{return DragEvidence{move_size,..DragEvidence::default()};}
            const SHELL_IMAGE:[u16;13]=[83,121,115,68,114,97,103,73,109,97,103,101,0];
            let image=unsafe{FindWindowW(SHELL_IMAGE.as_ptr(),null())};
            // Require an actual visible drag-image window near the current
            // pointer, not simply any shell window or file list.
            let shell_image=!image.is_null()&&unsafe{IsWindowVisible(image)}!=0&&rect(image).is_some_and(|r|r.near_point(p,192));
            let ole_capture=valid&&class(gui.capture).is_some_and(|c|matches!(c.as_str(),"CLIPBRDWNDCLASS"|"OleMainThreadWndClass"));
            DragEvidence{shell_image,ole_capture,move_size}
        }
        fn ime_candidate(&mut self,pet:ScreenRect,padding:i32)->Option<ScreenRect>{
            let mut probe=ImeProbe{pet,padding,found:None,visits:0};
            unsafe{EnumWindows(enum_ime,(&mut probe as *mut ImeProbe)as isize);}
            probe.found
        }
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        struct Cursor(H);
        impl Drop for Cursor{fn drop(&mut self){unsafe{DestroyCursor(self.0);}}}
        // Native cursor fixture with real Win32 AND/XOR planes, not a
        // fabricated GetIconInfo call. We never set the system/current cursor.
        fn mono(w:usize,h:usize,shape:impl Fn(usize,usize)->bool)->Cursor{
            let stride=((w+15)/16)*2;let mut a=vec![255u8;stride*h];let mut x=vec![0u8;stride*h];
            for y in 0..h{for col in 0..w{if shape(col,y){let off=y*stride+col/8;let bit=1u8<<(7-col%8);a[off]&=!bit;x[off]|=bit;}}}
            let c=unsafe{CreateCursor(null_mut(),(w/2)as i32,(h/2)as i32,w as i32,h as i32,a.as_ptr(),x.as_ptr())};
            assert!(!c.is_null());Cursor(c)
        }
        /// Real alpha color HCURSOR via CreateIconIndirect. The source DIB
        /// and mask are destroyed immediately after Win32 copies them.
        fn color(w:usize,h:usize,shape:impl Fn(usize,usize)->bool,ink:u32)->Cursor{
            let bi=BitmapInfo{header:BitmapInfoHeader{size:size_of::<BitmapInfoHeader>()as u32,
                w:w as i32,h:-(h as i32),planes:1,bpp:32,compression:0,image_size:0,xppm:0,yppm:0,used:0,important:0},color:0};
            let mut dst:H=null_mut();
            let bmp=unsafe{CreateDIBSection(null_mut(),&bi,0,&mut dst,null_mut(),0)};
            assert!(!bmp.is_null()&&!dst.is_null());
            let stride=((w+15)/16)*2;let mut mask=vec![255u8;stride*h];
            let p=unsafe{std::slice::from_raw_parts_mut(dst.cast::<u32>(),w*h)};
            for y in 0..h{for x in 0..w{p[y*w+x]=if shape(x,y){mask[y*stride+x/8]&=!(1u8<<(7-x%8));ink}else{0};}}
            let m=unsafe{CreateBitmap(w as i32,h as i32,1,1,mask.as_ptr())};assert!(!m.is_null());
            let icon=IconOwned(IconInfo{icon:0,x:(w/2)as u32,y:(h/2)as u32,mask:m,color:bmp});
            let h=unsafe{CreateIconIndirect(&icon.0)};assert!(!h.is_null());Cursor(h)
        }
        #[test]
        fn native_real_cursor_bitmaps_roles_and_repeated_release(){
            let mut p=NativeProbe;
            for(id,role)in[(32513,CursorRole::Text),(32515,CursorRole::Other),(32512,CursorRole::Other),(32644,CursorRole::Resize)]{
                let h=unsafe{LoadCursorW(null_mut(),id as *const u16)};
                assert!(!h.is_null());assert_eq!(p.known_role(h as usize),Some(role));
            }
            // GetIconInfo must return real mask/color surfaces from Win32.
            let beam=mono(32,32,|x,y| (6..26).contains(&y)&&((15..17).contains(&x)||((y<9||y>=23)&&(11..21).contains(&x))));
            let thick=mono(32,32,|x,y| (4..28).contains(&x)&&(4..28).contains(&y)&&((13..19).contains(&x)||(13..19).contains(&y)));
            let thin=mono(32,32,|x,y| (4..28).contains(&x)&&(4..28).contains(&y)&&(x==15||y==15));
            assert_eq!(inspect(beam.0),CursorRole::Text);
            assert_eq!(inspect(thick.0),CursorRole::Spreadsheet);
            assert_eq!(inspect(thin.0),CursorRole::Other);
            let cb=color(40,40,|x,y|(6..34).contains(&y)&&((19..21).contains(&x)||((y<10||y>=30)&&(13..27).contains(&x))),0xff000000);
            let cc=color(48,48,|x,y|(5..43).contains(&x)&&(5..43).contains(&y)&&((19..29).contains(&x)||(19..29).contains(&y)),0xffffffff);
            let colored=color(48,48,|x,y|(5..43).contains(&x)&&(5..43).contains(&y)&&((19..29).contains(&x)||(19..29).contains(&y)),0xffff4000);
            assert_eq!(inspect(cb.0),CursorRole::Text);
            assert_eq!(inspect(cc.0),CursorRole::Spreadsheet);
            assert_eq!(inspect(colored.0),CursorRole::Other);
            let process=unsafe{GetCurrentProcess()};
            let before=unsafe{GetGuiResources(process,0)};let started=std::time::Instant::now();
            for _ in 0..64{assert_eq!(inspect(beam.0),CursorRole::Text);assert_eq!(inspect(thick.0),CursorRole::Spreadsheet);assert_eq!(inspect(thin.0),CursorRole::Other);assert_eq!(inspect(cb.0),CursorRole::Text);assert_eq!(inspect(cc.0),CursorRole::Spreadsheet);assert_eq!(inspect(colored.0),CursorRole::Other);}
            let inspection_us=started.elapsed().as_secs_f64()*1e6/384.;
            let after=unsafe{GetGuiResources(process,0)};
            assert_eq!(before,after,"cursor bitmap/DC objects must be released");
            // Actual read-only adapters; a hosted runner may have no usable
            // current pointer/foreground candidate. Do not fabricate a hit.
            let current=p.current_cursor().and_then(|h|p.known_role(h));
            let d=p.drag_evidence((0,0),true);
            let ime=p.ime_candidate(ScreenRect{left:0,top:0,right:100,bottom:100},8);
            println!("NATIVE_CONTEXT actual monochrome/alpha GetIconInfo + 384 inspections; GDI {} -> {}; mean_inspection_us {:.3}; live role {:?}, modal {:?}, IME geometry present {}",before,after,inspection_us,current,d,ime.is_some());
        }

        struct TestWindow{h:H,instance:H,class:Vec<u16>}
        impl Drop for TestWindow{fn drop(&mut self){unsafe{DestroyWindow(self.h);UnregisterClassW(self.class.as_ptr(),self.instance);}}}
        fn candidate_fixture(name:&str)->TestWindow{
            let class=name.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
            let instance=unsafe{GetModuleHandleW(null())};assert!(!instance.is_null());
            let wc=TestWndClass{style:0,proc:DefWindowProcW,extra:0,win_extra:0,instance,
                icon:null_mut(),cursor:null_mut(),brush:null_mut(),menu:null(),class:class.as_ptr()};
            assert_ne!(unsafe{RegisterClassW(&wc)},0);
            // Own test window, no activation or injected keyboard/mouse.
            let h=unsafe{CreateWindowExW(0x08000008,class.as_ptr(),null(),0x90000000,12,18,160,80,
                null_mut(),null_mut(),instance,null_mut())};
            assert!(!h.is_null());unsafe{ShowWindow(h,4);}
            TestWindow{h,instance,class}
        }
        #[test]
        fn native_candidate_probe_uses_real_visible_window_class_and_geometry(){
            // A locally owned class fixture, NOT a real IME application.
            let w=candidate_fixture("WeaselPanel");
            let actual=rect(w.h).unwrap();
            assert_eq!(class(w.h).as_deref(),Some("WeaselPanel"));
            assert_ne!(unsafe{IsWindowVisible(w.h)},0);
            let mut p=NativeProbe;
            assert_eq!(p.ime_candidate(actual,0),Some(actual));
            unsafe{ShowWindow(w.h,0);}
            assert_ne!(p.ime_candidate(actual,0),Some(actual));
            let other=candidate_fixture("GenericCandidateNotAnIme");
            let r=rect(other.h).unwrap();
            assert_ne!(p.ime_candidate(r,0),Some(r));
            println!("NATIVE_IME_FIXTURE real EnumWindows/GetClassName/GetWindowRect/IsWindowVisible: known visible class accepted, hidden and generic class rejected; no real IME installed/claimed");
        }
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[derive(Default)]
    struct Fake{reads:u32,known:u32,shape:u32,file:u32,drag:u32,ime:u32,handle:Option<usize>,
        role:Option<CursorRole>,shape_result:CursorRole,file_source:bool,evidence:DragEvidence,rect:Option<ScreenRect>}
    impl Probe for Fake{
        fn current_cursor(&mut self)->Option<usize>{self.reads+=1;self.handle}
        fn known_role(&mut self,_:usize)->Option<CursorRole>{self.known+=1;self.role}
        fn inspect_shape(&mut self,_:usize)->CursorRole{self.shape+=1;self.shape_result}
        fn file_area(&mut self,_:(i32,i32))->bool{self.file+=1;self.file_source}
        fn drag_evidence(&mut self,_:(i32,i32),_:bool)->DragEvidence{self.drag+=1;self.evidence}
        fn ime_candidate(&mut self,_:ScreenRect,_:i32)->Option<ScreenRect>{self.ime+=1;self.rect}
    }
    fn opts()->ContextOptions{ContextOptions{advanced_text:true,contextual_drag:true,theme_active:false,dpi:96}}
    fn r(x:i32,y:i32,w:i32,h:i32)->ScreenRect{ScreenRect{left:x,top:y,right:x+w,bottom:y+h}}
    #[test]fn disabled_and_idle_drag_only_do_not_probe(){
        let mut c=ContextTracker::default();let mut p=Fake::default();
        for i in 0..1000{
            c.poll_with(i as f64/240.,(0,0),false,ContextOptions::default(),Some(r(0,0,100,100)),&mut p);
        }
        let d=ContextOptions{contextual_drag:true,..ContextOptions::default()};
        c.poll_with(6.,(0,0),false,d,Some(r(0,0,100,100)),&mut p);
        assert_eq!(p.reads+p.known+p.shape+p.file+p.drag+p.ime,0);
    }
    #[test]fn one_cache_rate_expiry_handle_theme_and_dpi(){
        let mut c=ContextTracker::default();let mut p=Fake{handle:Some(9),shape_result:CursorRole::Text,..Fake::default()};
        let o=opts();
        for i in 0..240 {
            c.poll_with(i as f64/240.,(0,0),false,o,Some(r(0,0,100,100)),&mut p);
        }
        assert!(p.reads<=17);assert_eq!(p.shape,2);assert!(p.ime<=4);assert_eq!(p.known,2);
        p.shape_result=CursorRole::Other;p.handle=Some(10);
        assert_eq!(c.poll_with(1.1,(0,0),false,o,None,&mut p).cursor,CursorRole::Other);
        let themed=ContextOptions{theme_active:true,..o};
        p.role=Some(CursorRole::Other);
        assert_eq!(c.poll_with(1.11,(0,0),false,themed,None,&mut p).cursor,CursorRole::Other);
        assert_eq!(p.shape,3); // known theme/system slots never inspect
        let high=ContextOptions{dpi:192,..themed};p.role=Some(CursorRole::Text);
        assert_eq!(c.poll_with(1.12,(0,0),false,high,None,&mut p).cursor,CursorRole::Text);
        p.handle=None;
        assert_eq!(c.poll_with(1.25,(0,0),false,high,None,&mut p).cursor,CursorRole::Unavailable);
        p.handle=Some(10);p.role=Some(CursorRole::Other);
        assert_eq!(c.poll_with(1.4,(0,0),false,high,None,&mut p).cursor,CursorRole::Other);
    }
    #[test]fn file_area_without_actual_drag_is_ball_and_upgrade_only_once(){
        let mut c=ContextTracker::default();let mut p=Fake{handle:Some(1),role:Some(CursorRole::Other),file_source:true,..Fake::default()};
        let o=opts();c.begin_with(1.,(30,30),o,&mut p);
        assert_eq!(c.poll_with(1.,(40,40),true,o,None,&mut p).drag,DragContext::Ball);
        p.evidence.shell_image=true;
        assert_eq!(c.poll_with(1.03,(50,60),true,o,None,&mut p).drag,DragContext::Ball);
        assert_eq!(c.poll_with(1.13,(50,60),true,o,None,&mut p).drag,DragContext::FileDrag);
        p.evidence=DragEvidence::default();
        assert_eq!(c.poll_with(1.8,(80,90),true,o,None,&mut p).drag,DragContext::FileDrag);
        assert_eq!(c.poll_with(1.9,(80,90),false,o,None,&mut p).drag,DragContext::Ball);
        p.file_source=false;p.evidence.ole_capture=true;
        c.begin_with(2.,(0,0),o,&mut p);
        assert_eq!(c.poll_with(2.2,(10,10),true,o,None,&mut p).drag,DragContext::Ball);
        p.evidence.move_size=true;
        assert_eq!(c.poll_with(2.4,(10,10),true,o,None,&mut p).drag,DragContext::Resize);
        c.reset();
        assert_eq!(c.poll_with(3.,(10,10),true,o,None,&mut p).drag,DragContext::Ball);
    }
    #[test]fn text_resize_origin_and_no_mid_press_reinterpretation(){
        let mut c=ContextTracker::default();let mut p=Fake{handle:Some(1),role:Some(CursorRole::Text),..Fake::default()};
        let o=opts();c.begin_with(1.,(0,0),o,&mut p);assert_eq!(c.drag_context(),DragContext::TextSelection);
        p.evidence.shell_image=true;p.role=Some(CursorRole::Resize);p.handle=Some(2);
        c.begin_with(1.1,(0,0),o,&mut p);
        assert_eq!(c.poll_with(1.2,(0,0),true,o,None,&mut p).drag,DragContext::TextSelection);
        c.finish();c.begin_with(2.,(0,0),o,&mut p);assert_eq!(c.drag_context(),DragContext::Resize);
        assert_eq!(c.poll_with(2.1,(0,0),true,ContextOptions{dpi:192,..o},None,&mut p).drag,DragContext::Ball);
    }
    #[test]fn ime_geometry_limited_and_candidates_not_generic(){
        assert!(ime_class("WeaselPanel")&&ime_class("WeaselUI")&&ime_class("Microsoft.IME.CandidateWindow"));
        assert!(!ime_class("Candidate")&&!ime_class("MyCandidateApp")&&!ime_class("NotWeaselUI"));
        assert!(!candidate_geometry(r(0,0,6000,1000)));
        let mut c=ContextTracker::default();let mut p=Fake{handle:Some(1),role:Some(CursorRole::Text),rect:Some(r(80,80,100,40)),..Fake::default()};
        let o=opts();
        assert_eq!(c.poll_with(1.,(0,0),false,o,Some(r(0,0,100,100)),&mut p).text_role(),CursorTextRole::CandidateOverlap);
        assert_eq!(c.poll_with(1.1,(0,0),false,o,Some(r(300,300,30,30)),&mut p).text_role(),CursorTextRole::Text);
        p.rect=None;
        assert!(!c.poll_with(1.3,(0,0),false,o,Some(r(0,0,100,100)),&mut p).ime_overlap);
        assert!(file_origin_class("CabinetWClass","SysListView32",(0,0),None));
        assert!(!file_origin_class("CabinetWClass","Edit",(0,0),None));
        assert!(!file_origin_class("WorkerW","Button",(0,0),None));
        assert!(!file_origin_class("CabinetWClass","Windows.UI.Input.InputSite.WindowClass",(10,20),Some(r(0,0,500,500))));
    }
    fn raster(n:usize,shape:impl Fn(f64,f64)->bool,col:u32)->Vec<u32>{
        (0..n*n).map(|i|{
            let(x,y)=((i%n)as f64+0.5,(i/n)as f64+0.5);
            if shape(x/n as f64,y/n as f64){col}else{0}
        }).collect()
    }
    #[test]fn shape_fixture_positive_negative_at_five_scales(){
        for n in [24usize,32,40,48,64]{
            let center=(n as u32/2,n as u32/2);
            let thick=raster(n,|x,y|(0.12..0.88).contains(&x)&&(0.12..0.88).contains(&y)&&
                ((0.40..0.60).contains(&x)||(0.40..0.60).contains(&y)),0xffffffff);
            let thin=raster(n,|x,y|(0.12..0.88).contains(&x)&&(0.12..0.88).contains(&y)&&
                ((0.47..0.53).contains(&x)||(0.47..0.53).contains(&y)),0xff000000);
            let beam=raster(n,|x,y|(0.1..0.9).contains(&y)&&((0.46..0.54).contains(&x)||
                ((y<0.22||y>=0.78)&&(0.33..0.67).contains(&x))),0xff000000);
            assert_eq!(classify_shape(&thick,n,n,center),CursorRole::Spreadsheet,"thick {n}");
            assert_eq!(classify_shape(&beam,n,n,center),CursorRole::Text,"beam {n}");
            assert_eq!(classify_shape(&thin,n,n,center),CursorRole::Other,"precision {n}");
            let color=thick.iter().map(|v|if *v!=0{0xffff4000}else{0}).collect::<Vec<_>>();
            assert_eq!(classify_shape(&color,n,n,center),CursorRole::Other);
            assert_eq!(classify_shape(&beam,n,n,(0,0)),CursorRole::Other);
            let circle=raster(n,|x,y|(x-0.5).powi(2)+(y-0.5).powi(2)<0.35f64.powi(2),0xffffffff);
            assert_eq!(classify_shape(&circle,n,n,center),CursorRole::Other);
            let resize=raster(n,|x,y|{let dy=(y-0.5).abs();let dx=(x-0.5).abs();
                (dy<0.29&&dx<0.04)||(dy>=0.25&&dy<0.40&&dx<(0.40-dy)*0.9)},0xffffffff);
            assert_eq!(classify_shape(&resize,n,n,center),CursorRole::Other,"resize {n}");
        }
    }
}
