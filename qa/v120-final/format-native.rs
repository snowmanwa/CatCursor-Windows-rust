//! ChasePaw final17 cursor format and native resource audit, no global changes.
//! Run on Windows with: rustc --edition=2021 -O qa/v120-final/format-native.rs -o format-native.exe
//! The same source compiles against the exact production cursor_theme_art/format modules.
//! Native test: isolated LoadImageW handles, no SetSystemCursor, no registry edits.
#![allow(dead_code)]
#[path="../../src/cursor_theme_art.rs"] mod cursor_theme_art;
#[path="../../src/cursor_theme_format.rs"] mod cursor_theme_format;
use std::{ffi::c_void,fs,io::{Write,BufWriter},mem::{size_of,zeroed},path::{Path,PathBuf},ptr::null_mut};
type H=*mut c_void;
const SIZES:[i32;7]=[16,24,32,48,64,96,128];
const DPIS:[u32;4]=[96,120,144,192];
const ROLES:[usize;17]=[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16];
const BG:[u32;2]=[0xfff5f6f8,0xff1c1f26];
const FRAME_COUNT:usize=8;
fn name(r:usize)->&'static str {["normal","link","busy","background","unavailable","precision","text","help","handwriting","alternate","vertical","horizontal","nwse","nesw","move","pin","person"][r]}
fn win_id(r:usize)->u32{[32512,32649,32514,32650,32648,32515,32513,32651,32631,32516,32645,32644,32642,32643,32646,32671,32672][r]}
#[repr(C)] struct IconInfo {is_icon:i32,x:u32,y:u32,mask:H,color:H}
#[repr(C)] struct Bitmap {ty:i32,w:i32,h:i32,pitch:i32,planes:u16,bpp:u16,pixels:H}
#[repr(C)] struct Info {size:u32,w:i32,h:i32,planes:u16,bpp:u16,compression:u32,img:u32,xppm:i32,yppm:i32,used:u32,important:u32,color:u32}
#[link(name="user32")] extern "system"{
 fn LoadImageW(instance:H,name:*const u16,kind:u32,w:i32,h:i32,flags:u32)->H;
 fn DestroyCursor(h:H)->i32; fn GetIconInfo(h:H,i:*mut IconInfo)->i32;
 fn DrawIconEx(dc:H,x:i32,y:i32,h:H,w:i32,hh:i32,step:u32,brush:H,flags:u32)->i32;
 fn GetGuiResources(p:H,kind:u32)->u32; fn GetSystemMetricsForDpi(index:i32,dpi:u32)->i32;
}
#[link(name="kernel32")] extern "system"{
 fn GetCurrentProcess()->H;fn GetLastError()->u32;fn SetLastError(value:u32);
}
#[link(name="gdi32")] extern "system"{
 fn GetObjectW(h:H,n:i32,b:*mut Bitmap)->i32;
 fn DeleteObject(h:H)->i32;fn CreateCompatibleDC(dc:H)->H;fn DeleteDC(dc:H)->i32;
 fn CreateDIBSection(dc:H,info:*const Info,usage:u32,bits:*mut H,section:H,offset:u32)->H;
 fn SelectObject(dc:H,b:H)->H;fn GdiFlush()->i32;
}
fn wide(p:&Path)->Vec<u16>{use std::os::windows::ffi::OsStrExt;p.as_os_str().encode_wide().chain(Some(0)).collect()}
unsafe fn count(k:u32)->u32{SetLastError(0);let v=GetGuiResources(GetCurrentProcess(),k);let e=GetLastError();assert!(v!=0||e==0,"GetGuiResources({k}) returned 0/Win32 {e}");v}
fn counts()->(u32,u32){unsafe{(count(0),count(1))}}
fn good(v:i32,label:&str){assert_ne!(v,0,"{label} failed Win32 {}",unsafe{GetLastError()});}
fn handle(h:H,label:&str){assert!(!h.is_null()&&h as isize!=-1,"{label} failed Win32 {}",unsafe{GetLastError()});}
#[derive(Default,Debug)]struct Ledger{cursor:i32,bitmap:i32,dc:i32}
impl Ledger{fn empty(&self)->bool{self.cursor==0&&self.bitmap==0&&self.dc==0}}
struct Audit{trace:BufWriter<fs::File>,ledger:Ledger,scope:String,detail:bool,steps:u64}
impl Audit{
 fn new(out:&Path)->Self{
  let mut trace=BufWriter::new(fs::File::create(out.join("resource-stages.csv")).unwrap());
  writeln!(trace,"scope,stage,GDI,USER,owned_cursor,owned_bitmap,owned_dc").unwrap();
  Self{trace,ledger:Ledger::default(),scope:"cold".into(),detail:true,steps:0}
 }
 fn log(&mut self,label:&str)->(u32,u32){
  let q=counts();
  writeln!(self.trace,"{},{},{},{},{},{},{}",self.scope,label,q.0,q.1,self.ledger.cursor,self.ledger.bitmap,self.ledger.dc).unwrap();
  q
 }
 fn step(&mut self,label:&str){self.steps+=1;if self.detail{self.log(label);}}
 fn clean(&mut self){assert!(self.ledger.empty(),"owned handles remain at {}: {:?}",self.scope,self.ledger);}
 fn delete_bitmap(&mut self,h:H,label:&str){unsafe{SetLastError(0);good(DeleteObject(h),label)};self.ledger.bitmap-=1;self.step(label);}
}
struct Owned(H);
impl Owned{
 fn load(path:&Path,n:i32,a:&mut Audit)->Self{let path=wide(path);let h=unsafe{SetLastError(0);LoadImageW(null_mut(),path.as_ptr(),2,n,n,16)};handle(h,"LoadImageW");a.ledger.cursor+=1;a.step("LoadImageW");Self(h)}
 fn close(mut self,a:&mut Audit){let h=self.0;self.0=null_mut();unsafe{SetLastError(0);good(DestroyCursor(h),"DestroyCursor")};a.ledger.cursor-=1;a.step("DestroyCursor");}
}
impl Drop for Owned{fn drop(&mut self){if !self.0.is_null(){unsafe{DestroyCursor(self.0);}}}}
fn inspect(h:&Owned,n:i32,expected:(u32,u32),a:&mut Audit)->(u32,u32,i32,i32){
 unsafe{
  let mut i:IconInfo=zeroed();SetLastError(0);good(GetIconInfo(h.0,&mut i),"GetIconInfo");
  if !i.color.is_null(){a.ledger.bitmap+=1;}if !i.mask.is_null(){a.ledger.bitmap+=1;}a.step("GetIconInfo");
  let mut b:Bitmap=zeroed();let rc=if i.color.is_null(){0}else{SetLastError(0);GetObjectW(i.color,size_of::<Bitmap>()as i32,&mut b)};a.step("GetObjectW");
  if !i.color.is_null(){a.delete_bitmap(i.color,"DeleteObject_GetIconInfo_color");}
  if !i.mask.is_null(){a.delete_bitmap(i.mask,"DeleteObject_GetIconInfo_mask");}
  good(rc,"GetObjectW");assert_eq!(i.is_icon,0);assert_eq!((b.w,b.h.abs()),(n,n),"native dimensions");assert_eq!((i.x,i.y),expected,"native hotspot must be exact");
  (i.x,i.y,b.w,b.h.abs())
 }
}
fn draw(h:&Owned,n:i32,step:usize,bg:u32,a:&mut Audit)->Vec<u32>{
 unsafe{
  SetLastError(0);let dc=CreateCompatibleDC(null_mut());handle(dc,"CreateCompatibleDC");a.ledger.dc+=1;a.step("CreateCompatibleDC");
  let info=Info{size:40,w:n,h:-n,planes:1,bpp:32,compression:0,img:0,xppm:0,yppm:0,used:0,important:0,color:0};
  let mut bits:H=null_mut();SetLastError(0);let bm=CreateDIBSection(null_mut(),&info,0,&mut bits,null_mut(),0);handle(bm,"CreateDIBSection");assert!(!bits.is_null());a.ledger.bitmap+=1;a.step("CreateDIBSection");
  SetLastError(0);let old=SelectObject(dc,bm);handle(old,"SelectObject");a.step("SelectObject");
  let p=std::slice::from_raw_parts_mut(bits.cast::<u32>(),(n*n)as usize);p.fill(bg);
  SetLastError(0);good(DrawIconEx(dc,0,0,h.0,n,n,step as u32,null_mut(),3),"DrawIconEx");a.step("DrawIconEx");
  SetLastError(0);good(GdiFlush(),"GdiFlush_draw");a.step("GdiFlush_draw");
  let out=p.to_vec();
  SetLastError(0);let removed=SelectObject(dc,old);assert_eq!(removed,bm,"SelectObject restore");a.step("SelectObject_restore");
  a.delete_bitmap(bm,"DeleteObject_DIB");
  SetLastError(0);good(DeleteDC(dc),"DeleteDC");a.ledger.dc-=1;a.step("DeleteDC");
  SetLastError(0);good(GdiFlush(),"GdiFlush_cleanup");a.step("GdiFlush_cleanup");
  out
 }
}
fn raw(p:&Path,x:&[u32]){let mut f=BufWriter::new(fs::File::create(p).unwrap());for q in x{f.write_all(&q.to_le_bytes()).unwrap();}f.flush().unwrap();}
fn bmp(p:&Path,n:i32,x:&[u32]){
 // 24bpp bottom-up RGB, only for preview. Raw source/native BGRA also exported.
 let n=n as usize;let stride=(n*3+3)&!3;let mut data=vec![0u8;54+stride*n];data[0..2].copy_from_slice(b"BM");
 let len=data.len()as u32;data[2..6].copy_from_slice(&len.to_le_bytes());data[10..14].copy_from_slice(&54u32.to_le_bytes());data[14..18].copy_from_slice(&40u32.to_le_bytes());
 data[18..22].copy_from_slice(&(n as i32).to_le_bytes());data[22..26].copy_from_slice(&(n as i32).to_le_bytes());data[26..28].copy_from_slice(&1u16.to_le_bytes());data[28..30].copy_from_slice(&24u16.to_le_bytes());
 for y in 0..n{for xx in 0..n{let off=54+(n-1-y)*stride+xx*3;data[off..off+3].copy_from_slice(&x[y*n+xx].to_le_bytes()[..3]);}}
 fs::write(p,data).unwrap();
}
fn flattened(q:u32,bg:u32)->u32{let a=q>>24;let mut p=0xff000000;for s in [0,8,16]{p|=(((q>>s)&255)+(((bg>>s)&255)*(255-a)+127)/255).min(255)<<s;}p}
fn compare(src:&[u32],native:&[u32],bg:u32)->(u8,u64){let mut max=0u8;let mut diff=0u64;for(&s,&p)in src.iter().zip(native){let q=flattened(s,bg);let e=[0,8,16].iter().map(|n|((q>>n)as u8).abs_diff((p>>n)as u8)).max().unwrap();max=max.max(e);diff+=u64::from(e!=0);}
 assert!(max<=3,"native alpha composite error exceeds documented/tested integer bound: {max}");(max,diff)}
fn rgb_key(p:&[u32])->Vec<u32>{p.iter().map(|x|x&0xffffff).collect()}
fn u16at(b:&[u8],i:usize)->u16{u16::from_le_bytes(b[i..i+2].try_into().unwrap())}
fn u32at(b:&[u8],i:usize)->u32{u32::from_le_bytes(b[i..i+4].try_into().unwrap())}
fn cur_fields(b:&[u8],n:i32,expected:(u32,u32))->(u32,u32){
 assert_eq!(u16at(b,0),0);assert_eq!(u16at(b,2),2);assert_eq!(u16at(b,4),1);
 let dim=if n==256{0}else{n as u8};assert_eq!([b[6],b[7]],[dim,dim]);
 let xy=(u16at(b,10)as u32,u16at(b,12)as u32);assert_eq!(xy,expected,"CUR file hotspot");xy
}
fn chunk<'a>(b:&'a[u8],at:&mut usize,tag:&[u8;4])->&'a[u8]{assert_eq!(&b[*at..*at+4],tag);let len=u32at(b,*at+4)as usize;let p=*at+8;*at=p+len+(len&1);&b[p..p+len]}
fn ani_fields(b:&[u8],n:i32,expected:(u32,u32)){
 assert_eq!(&b[..4],b"RIFF");assert_eq!(u32at(b,4)as usize,b.len()-8);assert_eq!(&b[8..12],b"ACON");
 let mut at=12;let header=chunk(b,&mut at,b"anih");
 assert_eq!(u32at(header,0),36);assert_eq!(u32at(header,4),8);assert_eq!(u32at(header,8),8);
 assert_eq!(u32at(header,28),cursor_theme_format::DEFAULT_JIF_RATE);assert_eq!(u32at(header,32),1);
 let list=chunk(b,&mut at,b"LIST");assert_eq!(at,b.len());assert_eq!(&list[..4],b"fram");
 let mut k=4;for _ in 0..FRAME_COUNT{cur_fields(chunk(list,&mut k,b"icon"),n,expected);}assert_eq!(k,list.len());
}
fn check_role(out:&Path,r:usize,n:i32,animate:bool,record:bool,a:&mut Audit,table:&mut BufWriter<fs::File>){
 let hot=cursor_theme_art::hotspot(r,n);
 let ext=if animate{"ani"}else{"cur"};let base=format!("role-{r:02}-{}-{n}px",name(r));let path=out.join(format!("{base}.{ext}"));let frames=if animate{FRAME_COUNT}else{1};
 if record{
  let b=if animate{let b=cursor_theme_format::encode_ani(r,&[n],cursor_theme_format::DEFAULT_JIF_RATE).unwrap();cursor_theme_format::validate_ani(&b).unwrap();ani_fields(&b,n,hot);b}
  else{let b=cursor_theme_format::encode_cur(r,&[n]).unwrap();cursor_theme_format::validate_cur(&b).unwrap();cur_fields(&b,n,hot);b};fs::write(&path,b).unwrap();
 }
 let h=Owned::load(&path,n,a);let actual=inspect(&h,n,hot,a);
 let mut unique=[std::collections::BTreeSet::<Vec<u32>>::new(),std::collections::BTreeSet::<Vec<u32>>::new()];
 for frame in 0..frames{
  let mut src=vec![0u32;(n*n)as usize];cursor_theme_art::rasterize(r,n,frame,&mut src).unwrap();
  assert_eq!(hot,cursor_theme_art::hotspot(r,n));let b0=draw(&h,n,frame,BG[0],a);let b1=draw(&h,n,frame,BG[1],a);
  let d0=compare(&src,&b0,BG[0]);let d1=compare(&src,&b1,BG[1]);unique[0].insert(rgb_key(&b0));unique[1].insert(rgb_key(&b1));
  if record{
   let f=format!("{base}-{ext}-frame{frame:02}");raw(&out.join(format!("{f}-source.bgra")),&src);raw(&out.join(format!("{f}-light.bgra")),&b0);raw(&out.join(format!("{f}-dark.bgra")),&b1);
   bmp(&out.join(format!("{f}-light.bmp")),n,&b0);bmp(&out.join(format!("{f}-dark.bmp")),n,&b1);
   writeln!(table,"{},{},{},{n},{ext},{frame},{},{},{},{},{},{},{},{},{},{},{}",r,name(r),win_id(r),hot.0,hot.1,actual.0,actual.1,actual.2,actual.3,d0.0,d1.0,d0.1,d1.1,f).unwrap();
  }
 }
 if animate{assert_eq!(unique[0].len(),FRAME_COUNT,"native light animation steps not all distinct");assert_eq!(unique[1].len(),FRAME_COUNT,"native dark animation steps not all distinct");}
 h.close(a);a.clean();
}
fn main(){
 assert_eq!(cursor_theme_format::ROLE_COUNT,17);assert_eq!(cursor_theme_format::ANIMATION_FRAMES,FRAME_COUNT);assert_eq!(cursor_theme_format::DEFAULT_JIF_RATE,8);
 for r in [17,usize::MAX]{assert!(cursor_theme_format::encode_cur(r,&[32]).is_err());assert!(cursor_theme_format::encode_ani(r,&[32],8).is_err());}
 let out=PathBuf::from(std::env::args_os().nth(1).expect("fresh output directory"));fs::create_dir(&out).unwrap();
 let mut a=Audit::new(&out);let cold=a.log("before_first_graphics_call");
 let mut table=BufWriter::new(fs::File::create(out.join("hotspots.csv")).unwrap());writeln!(table,"role,name,system_id,requested_px,kind,frame,expected_hot_x,expected_hot_y,native_hot_x,native_hot_y,native_width,native_height,light_max_rgb_delta,dark_max_rgb_delta,light_diff_pixels,dark_diff_pixels,file_base").unwrap();
 let mut dpi_table=BufWriter::new(fs::File::create(out.join("dpi_mapping.csv")).unwrap());writeln!(dpi_table,"scale_percent,requested_dpi,native_metric_width,native_metric_height,physical_scale_tested").unwrap();
 // Cold audit before other GDI calls, one static and one animated example.
 a.scope="cold_static_32".into();a.log("role_before");check_role(&out,0,32,false,true,&mut a,&mut table);let post_static=a.log("role_after");
 a.scope="cold_ani_32".into();a.log("role_before");check_role(&out,2,32,true,true,&mut a,&mut table);let post_ani=a.log("role_after");
 a.detail=false;
 let mut sizes=std::collections::BTreeSet::from(SIZES);
 for dpi in DPIS{let(w,h)=unsafe{(GetSystemMetricsForDpi(13,dpi),GetSystemMetricsForDpi(14,dpi))};assert!(w==h&&(16..=256).contains(&w),"native cursor metrics outside supported square range: {dpi}: {w}x{h}");sizes.insert(w);writeln!(dpi_table,"{},{dpi},{w},{h},false",dpi*100/96).unwrap();println!("DPI {}%: requested dpi={dpi}, native metric {w}x{h} (query only, not physical monitor switch)",dpi*100/96);}
 // Every kind, role and measured n is exercised before choosing stable baseline.
 for &n in &sizes{for r in ROLES{for ani in [false,true]{if ani&&!cursor_theme_format::is_animated(r){continue;}
  if n==32&&((r==0&&!ani)||(r==2&&ani)){continue;} // already exported exactly once
  a.scope=format!("warmup_{r}_{n}_{}",if ani{"ani"}else{"cur"});a.log("role_before");
  check_role(&out,r,n,ani,true,&mut a,&mut table);a.log("role_after");
 }}}
 a.scope="post_complete_warmup".into();a.clean();let baseline=a.log("stable_baseline");let mut checks=0;
 for round in 1..=3{for &n in &sizes{for r in ROLES{for ani in [false,true]{if ani&&!cursor_theme_format::is_animated(r){continue;}
   a.scope=format!("round{round}_{r}_{n}_{}",if ani{"ani"}else{"cur"});
   let before=a.log("role_before");assert_eq!(before,baseline,"pre-role handle growth");
   check_role(&out,r,n,ani,false,&mut a,&mut table);
   let after=a.log("role_after");assert_eq!(after,baseline,"post-role handle growth, {} {:?}",a.scope,a.ledger);checks+=1;
 }}}}
 a.clean();a.scope="final".into();let end=a.log("after_all");assert_eq!(end,baseline);
 table.flush().unwrap();dpi_table.flush().unwrap();a.trace.flush().unwrap();
 let ns=sizes.len();let report=format!("{{\"approved_roles\":[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16],\"base_requested_sizes\":[16,24,32,48,64,96,128],\"tested_sizes\":{:?},\"static_cases\":{},\"animated_size_role_cases\":{},\"ani_explicit_steps\":{},\"hotspot_pixel_error\":0,\"cold_gdi_user\":{:?},\"first_static_gdi_user\":[{},{}],\"first_ani_gdi_user\":[{},{}],\"warm_baseline_gdi_user\":[{},{}],\"final_gdi_user\":[{},{}],\"stable_role_checks\":{checks},\"checked_native_stage_calls\":{},\"resource_ledger_empty\":true,\"physical_playback_tested\":false,\"physical_monitor_switch_tested\":false}}",
  sizes.iter().collect::<Vec<_>>(),ns*17,ns*2,ns*2*8,[cold.0,cold.1],post_static.0,post_static.1,post_ani.0,post_ani.1,baseline.0,baseline.1,end.0,end.1,a.steps);
 fs::write(out.join("summary.json"),&report).unwrap();println!("QA_FINAL17_FORMAT {report}");
}
