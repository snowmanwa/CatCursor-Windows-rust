"""Patch the exact native modern settings module (no system theme alteration)."""
from pathlib import Path
import sys, hashlib
p=Path(sys.argv[1])
s=p.read_text(encoding="utf-8")
def replace(old,new):
 global s
 assert s.count(old)==1,old
 s=s.replace(old,new)
replace('struct DrawItem{ctl_type:u32,id:u32,item_id:u32,action:u32,state:u32,hwnd:H,dc:H,rect:Rect,data:usize}', '''struct DrawItem{ctl_type:u32,id:u32,item_id:u32,action:u32,state:u32,hwnd:H,dc:H,rect:Rect,data:usize}
#[repr(C)]struct NmHeader{from:H,id:usize,code:u32}
#[repr(C)]struct NmCustomDraw{header:NmHeader,stage:u32,dc:H,rect:Rect,item:usize,state:u32,param:isize}
#[repr(C)]struct ComboInfo{size:u32,item_rect:Rect,button_rect:Rect,button_state:u32,combo:H,item:H,list:H}''')
replace('fn GetClientRect(w:H,r:*mut Rect)->i32;fn GetDpiForWindow', 'fn GetFocus()->H;fn GetComboBoxInfo(w:H,info:*mut ComboInfo)->i32;fn GetClientRect(w:H,r:*mut Rect)->i32;fn GetDpiForWindow')
replace('fn SetBkMode(dc:H,m:i32)->i32;fn SetTextColor', 'fn SetBkMode(dc:H,m:i32)->i32;fn SetBkColor(dc:H,color:u32)->u32;fn SetTextColor')
replace('#[link(name="dwmapi")]extern "system"{fn DwmSetWindowAttribute', '''// Public UxTheme API, with normal OS theme fallback if a dark class is unavailable.
#[link(name="uxtheme")]extern "system"{fn SetWindowTheme(w:H,subapp:*const u16,subids:*const u16)->i32;}
#[link(name="dwmapi")]extern "system"{fn DwmSetWindowAttribute''')
replace('fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain(Some(0)).collect()}','''fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain(Some(0)).collect()}
unsafe fn control_theme(w:H,dark:bool,class:&str){
 if w.is_null(){return}if dark{if SetWindowTheme(w,wide(class).as_ptr(),null())<0{let _=SetWindowTheme(w,null(),null());}}else{let _=SetWindowTheme(w,null(),null());}
}''')
replace('self.make(self.main,LANGUAGE_ID,"COMBOBOX","",WS_TABSTOP|3|WS_VSCROLL)?;', '''// Keep the actual native combo and string list; own only its item paint,
  // so dark text/selection remains readable even when UxTheme lacks dark combo chrome.
  self.make(self.main,LANGUAGE_ID,"COMBOBOX","",WS_TABSTOP|3|0x10|0x200|WS_VSCROLL)?;''')
replace('for (_,h)in &self.controls{SendMessageW(*h,0x30,self.font as usize,1);}for f in old', '''for (_,h)in &self.controls{SendMessageW(*h,0x30,self.font as usize,1);}
  let lang=self.child(LANGUAGE_ID);if !lang.is_null(){SendMessageW(lang,0x153,0,self.px(23)as isize);SendMessageW(lang,0x153,usize::MAX,self.px(23)as isize);}
  for f in old''')
replace('let backdrop=2i32;let _=DwmSetWindowAttribute(self.main,38,(&backdrop as *const i32).cast(),4);self.repaint();', '''let backdrop=2i32;let _=DwmSetWindowAttribute(self.main,38,(&backdrop as *const i32).cast(),4);
  control_theme(self.panel,dark,"DarkMode_Explorer");
  control_theme(self.child(OPACITY_ID),dark,"DarkMode_Explorer");
  let lang=self.child(LANGUAGE_ID);control_theme(lang,dark,"DarkMode_CFD");
  let mut ci:ComboInfo=std::mem::zeroed();ci.size=std::mem::size_of::<ComboInfo>()as u32;
  if !lang.is_null()&&GetComboBoxInfo(lang,&mut ci)!=0{control_theme(ci.item,dark,"DarkMode_CFD");control_theme(ci.list,dark,"DarkMode_Explorer");}
  self.repaint();''')
replace('unsafe fn button_paint(&self,d:&DrawItem){let id=d.id as i32;let p=self.pal;let r=d.rect;','''// NM_CUSTOMDRAW only paints the native opacity trackbar. Drag, keyboard,
 // actual value and hit areas still belong entirely to the real Win32 control.
 unsafe fn dark_trackbar(&self,n:&NmCustomDraw)->bool{
  if !self.dark||n.header.from!=self.child(OPACITY_ID)||n.header.code!=(-12i32)as u32||n.stage!=1||n.dc.is_null(){return false}
  let mut r=Rect::default();let mut channel=Rect::default();let mut thumb=Rect::default();
  if GetClientRect(n.header.from,&mut r)==0{return false}
  SendMessageW(n.header.from,0x41a,0,(&mut channel as *mut Rect)as isize);
  SendMessageW(n.header.from,0x419,0,(&mut thumb as *mut Rect)as isize);
  if r.w()<=0||r.h()<=0||channel.w()<=0||thumb.w()<=0||thumb.h()<=0{return false}
  let p=self.pal;solid(n.dc,r,p.surface);
  let cy=(channel.t+channel.b)/2;let rail=Rect::new(channel.l,cy-self.px(2),channel.w(),self.px(4).max(3));rounded(n.dc,rail,p.border,p.border,self.px(4),1);
  let center=((thumb.l+thumb.r)/2).clamp(rail.l,rail.r);if center>rail.l{rounded(n.dc,Rect{r:center,..rail},p.accent,p.accent,self.px(4),1);}
  let knob=thumb.inset(self.px(1));rounded(n.dc,knob,p.accent,p.accent,self.px(7),1);
  if GetFocus()==n.header.from{rounded(n.dc,Rect::new(knob.l+1,knob.t+1,(knob.w()-2).max(0),(knob.h()-2).max(0)),p.accent,p.text,self.px(5),1);}
  true
 }
 unsafe fn button_paint(&self,d:&DrawItem){let id=d.id as i32;let p=self.pal;let r=d.rect;
  if id==LANGUAGE_ID{
   let selected=d.state&1!=0;let field=d.state&0x1000!=0;let bg=if selected&&!field{p.selected}else{p.surface};solid(d.dc,r,bg);
   let i=if d.item_id<2{d.item_id}else{self.draft.english as u32};
   write(d.dc,if i==1{"English"}else{"简体中文"},Rect::new(r.l+self.px(5),r.t,r.w()-self.px(10),r.h()),self.font,p.text,LEFT);return
  }''')
replace('if m==WM_DRAWITEM&&b!=0{if let Ok(st)=cell.try_borrow(){st.button_paint(&*(b as *const DrawItem));}return Some(1)}','''if m==WM_DRAWITEM&&b!=0{if let Ok(st)=cell.try_borrow(){st.button_paint(&*(b as *const DrawItem));}return Some(1)}
 if m==0x4e&&b!=0{let hdr=&*(b as *const NmHeader);if hdr.code==(-12i32)as u32{if let Ok(st)=cell.try_borrow(){if hdr.from==st.child(OPACITY_ID)&&st.dark_trackbar(&*(b as *const NmCustomDraw)){return Some(4)}}}}''')
replace('SetBkMode(a as H,1);SetTextColor(a as H,st.pal.text);if !st.panel_brush.is_null()', 'SetBkMode(a as H,1);SetTextColor(a as H,st.pal.text);SetBkColor(a as H,st.pal.surface);if !st.panel_brush.is_null()')
p.write_text(s,encoding="utf-8")
print(p,hashlib.sha256(p.read_bytes()).hexdigest())
