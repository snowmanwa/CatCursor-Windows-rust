//! QA-only standalone MSVC probe. Never shipped, never run on a user's desktop.
//! Uses original product format/art modules, documented Win32 APIs, and a
//! disposable hosted runner. Explicit frame index validates native animation
//! retention, not physical desktop timer cadence.
#[path="../../src/cursor_theme_art.rs"]mod cursor_theme_art;
#[path="../../src/cursor_theme_format.rs"]mod cursor_theme_format;
use std::{ffi::c_void,fs,io::Write,mem::{size_of,zeroed},os::windows::ffi::OsStrExt,path::{Path,PathBuf},ptr::null_mut,sync::atomic::{AtomicU64,Ordering},time::{SystemTime,UNIX_EPOCH}};
use cursor_theme_format::{encode_cur,encode_ani,validate_cur,validate_ani,is_animated,ANIMATION_FRAMES,DEFAULT_JIF_RATE};
type H=*mut c_void;
const IMAGE_CURSOR:u32=2;
const LR_LOADFROMFILE:u32=0x10;
const DI_NORMAL:u32=3;
const SPI_SETCURSORS:u32=0x57;
#[repr(C)]struct IconInfo{f_icon:i32,x:u32,y:u32,mask:H,color:H}
#[repr(C)]struct Bitmap{kind:i32,width:i32,height:i32,width_bytes:i32,planes:u16,bits_pixel:u16,bits:H}
#[repr(C)]struct BitmapInfoHeader{size:u32,width:i32,height:i32,planes:u16,bit_count:u16,compression:u32,size_image:u32,xppm:i32,yppm:i32,used:u32,important:u32}
#[repr(C)]struct BitmapInfo{header:BitmapInfoHeader,colors:[u8;4]}
#[link(name="user32")]extern "system"{
 fn LoadImageW(instance:H,name:*const u16,typ:u32,cx:i32,cy:i32,flags:u32)->H;
 fn LoadCursorFromFileW(name:*const u16)->H;
 fn LoadCursorW(instance:H,name:*const u16)->H;
 fn DestroyCursor(h:H)->i32;
 fn CopyIcon(h:H)->H;
 fn CopyImage(h:H,typ:u32,x:i32,y:i32,flags:u32)->H;
 fn DrawIconEx(dc:H,x:i32,y:i32,icon:H,cx:i32,cy:i32,step:u32,brush:H,flags:u32)->i32;
 fn GetIconInfo(icon:H,info:*mut IconInfo)->i32;
 fn SetSystemCursor(h:H,id:u32)->i32;
 fn SystemParametersInfoW(action:u32,param:u32,data:H,ini:u32)->i32;
 fn GetSystemMetrics(index:i32)->i32;
}
#[link(name="gdi32")]extern "system"{
 fn CreateCompatibleDC(dc:H)->H;
 fn CreateDIBSection(dc:H,info:*const BitmapInfo,usage:u32,bits:*mut H,section:H,offset:u32)->H;
 fn SelectObject(dc:H,obj:H)->H;
 fn DeleteObject(obj:H)->i32;
 fn DeleteDC(dc:H)->i32;
 fn GetObjectW(h:H,bytes:i32,dst:H)->i32;
 fn GdiFlush()->i32;
}
#[link(name="kernel32")]extern "system"{fn GetLastError()->u32;fn SetLastError(e:u32);}
fn last()->u32{unsafe{GetLastError()}}
fn fail(label:&str)->String{format!("{label}: Win32 error {}",last())}
fn wide(p:&Path)->Vec<u16>{p.as_os_str().encode_wide().chain(Some(0)).collect()}
fn fnv(bytes:&[u8])->u64{bytes.iter().fold(0xcbf29ce484222325u64,|h,&x|(h^u64::from(x)).wrapping_mul(0x100000001b3))}
fn io(e:std::io::Error)->String{e.to_string()}
struct Owned(H);
impl Owned{
 fn new(h:H,label:&str)->Result<Self,String>{if h.is_null(){Err(fail(label))}else{Ok(Self(h))}}
 fn take(mut self)->H{let h=self.0;self.0=null_mut();h}
}
impl Drop for Owned{fn drop(&mut self){if !self.0.is_null(){unsafe{DestroyCursor(self.0)};}}}
struct InfoBits{info:IconInfo}
impl Drop for InfoBits{fn drop(&mut self){for h in [self.info.mask,self.info.color]{if !h.is_null(){unsafe{DeleteObject(h)};}}}}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]struct Dimensions{width:i32,height:i32,x:u32,y:u32}
fn dimensions(h:H)->Result<Dimensions,String>{
 let mut info:IconInfo=unsafe{zeroed()};
 if unsafe{GetIconInfo(h,&mut info)}==0{return Err(fail("GetIconInfo"))}
 let guard=InfoBits{info};
 if guard.info.f_icon!=0{return Err("native cursor was interpreted as icon".into())}
 let color=!guard.info.color.is_null();
 let handle=if color{guard.info.color}else{guard.info.mask};
 let mut bm:Bitmap=unsafe{zeroed()};
 if handle.is_null()||unsafe{GetObjectW(handle,size_of::<Bitmap>()as i32,(&mut bm as *mut Bitmap).cast())}!=size_of::<Bitmap>()as i32{return Err(fail("GetObjectW"))}
 Ok(Dimensions{width:bm.width,height:bm.height.abs()/if color{1}else{2},x:guard.info.x,y:guard.info.y})
}
struct Dib{dc:H,bitmap:H,old:H,bits:H}
impl Dib{
 fn make(n:i32)->Result<Self,String>{
  let dc=unsafe{CreateCompatibleDC(null_mut())};if dc.is_null(){return Err(fail("CreateCompatibleDC"))}
  let mut d=Self{dc,bitmap:null_mut(),old:null_mut(),bits:null_mut()};
  let info=BitmapInfo{header:BitmapInfoHeader{size:40,width:n,height:-n,planes:1,bit_count:32,compression:0,size_image:0,xppm:0,yppm:0,used:0,important:0},colors:[0;4]};
  d.bitmap=unsafe{CreateDIBSection(dc,&info,0,&mut d.bits,null_mut(),0)};
  if d.bitmap.is_null()||d.bits.is_null(){return Err(fail("CreateDIBSection"))}
  let prior=unsafe{SelectObject(dc,d.bitmap)};
  if prior.is_null()||prior as isize==-1{return Err(fail("SelectObject"))}
  d.old=prior;
  Ok(d)
 }
}
impl Drop for Dib{fn drop(&mut self){unsafe{if !self.old.is_null(){SelectObject(self.dc,self.old);}if !self.bitmap.is_null(){DeleteObject(self.bitmap);}if !self.dc.is_null(){DeleteDC(self.dc);}}}}
fn frame(h:H,n:i32,step:usize,white:bool)->Result<Vec<u8>,String>{
 let d=Dib::make(n)?;
 let len=n as usize*n as usize*4;
 unsafe{std::ptr::write_bytes(d.bits.cast::<u8>(),if white{255}else{0},len)};
 if unsafe{DrawIconEx(d.dc,0,0,h,n,n,step as u32,null_mut(),DI_NORMAL)}==0{return Err(fail("DrawIconEx"))}
 if unsafe{GdiFlush()}==0{return Err(fail("GdiFlush"))}
 Ok(unsafe{std::slice::from_raw_parts(d.bits.cast::<u8>(),len)}.to_vec())
}
fn rgb(v:&[u8])->Vec<u8>{v.chunks_exact(4).flat_map(|q|[q[0],q[1],q[2]]).collect()}
fn frames(h:H,n:i32,count:usize)->Result<Vec<Vec<u8>>,String>{(0..count).map(|i|frame(h,n,i,false).map(|p|rgb(&p))).collect()}
fn distinct(f:&[Vec<u8>])->usize{
 let mut d=Vec::<&Vec<u8>>::new();for x in f{if !d.contains(&x){d.push(x)}}d.len()
}
fn compare_pixels(p:&[u32],bytes:&[u8],white:bool)->(usize,u8){
 let mut wrong=0;let mut max=0;
 for (v,q) in p.iter().zip(bytes.chunks_exact(4)){
  let raw=v.to_le_bytes();let bg=if white{255-raw[3]}else{0};
  for c in 0..3{let want=raw[c].saturating_add(bg);let diff=want.abs_diff(q[c]);max=max.max(diff);if diff>1{wrong+=1;}}
 }
 (wrong,max)
}
static SEQ:AtomicU64=AtomicU64::new(0);
struct TempDir(PathBuf);
impl TempDir{
 fn new()->Result<Self,String>{
  let runner=std::env::var_os("RUNNER_TEMP").ok_or("RUNNER_TEMP unavailable")?;
  let t=SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos();
  let p=PathBuf::from(runner).join(format!("chasepaw-v12-cursor-{}-{t}",std::process::id()));fs::create_dir(&p).map_err(io)?;Ok(Self(p))
 }
 fn empty(&self)->Result<bool,String>{Ok(fs::read_dir(&self.0).map_err(io)?.next().is_none())}
}
impl Drop for TempDir{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
struct TempFile{p:PathBuf,removed:bool}
impl TempFile{
 fn new(dir:&TempDir,ext:&str,data:&[u8])->Result<Self,String>{
  let p=dir.0.join(format!("cursor-{}.{}",SEQ.fetch_add(1,Ordering::Relaxed),ext));
  let mut me=Self{p,removed:false};
  let mut f=fs::OpenOptions::new().write(true).create_new(true).open(&me.p).map_err(io)?;
  f.write_all(data).map_err(io)?;drop(f);
  // The path is unique, never overwritten or reverse-read from user input.
  Ok(me)
 }
 fn remove(&mut self)->Result<(),String>{
  if !self.removed{fs::remove_file(&self.p).map_err(io)?;self.removed=true;}Ok(())
 }
}
impl Drop for TempFile{fn drop(&mut self){let _=self.remove();}}
fn owned_load(dir:&TempDir,ext:&str,data:&[u8],n:i32)->Result<Owned,String>{
 let mut t=TempFile::new(dir,ext,data)?;
 let h=Owned::new(unsafe{LoadImageW(null_mut(),wide(&t.p).as_ptr(),IMAGE_CURSOR,n,n,LR_LOADFROMFILE)},"LoadImageW owned cursor")?;
 t.remove()?; // Test lifetime independent of the deleted file.
 Ok(h)
}
fn shared_file_load(dir:&TempDir,ext:&str,data:&[u8],n:i32,count:usize)->Result<(),String>{
 let mut t=TempFile::new(dir,ext,data)?;
 let h=unsafe{LoadCursorFromFileW(wide(&t.p).as_ptr())};
 if h.is_null(){return Err(fail("LoadCursorFromFileW shared"))}
 // Shared handles are not destroyed, copied into SetSystemCursor, or
 // assumed owned. The process exit/OS maintains their lifetime.
 let erased=t.remove().is_ok();
 let f=frames(h,n,count)?;
 println!("shared LoadCursorFromFileW ext={ext} deleted={erased} native_frames={} hashes={:?}",distinct(&f),f.iter().map(|v|format!("{:016x}",fnv(v))).collect::<Vec<_>>());
 if !erased{return Err("shared file deletion failed".into())}
 if count>1&&distinct(&f)!=count{return Err("shared ANI did not retain eight frames".into())}
 Ok(())
}
fn role_id(role:usize)->u32{[32512,32649,32514,32650,32648,32515,32513,32651,32631,32516,32645,32644,32642,32643,32646,32671,32672][role]}
fn documented(role:usize)->bool{!matches!(role,7|8|15|16)}
fn system_cursor(id:u32)->Option<H>{let h=unsafe{LoadCursorW(null_mut(),id as usize as *const u16)};(!h.is_null()).then_some(h)}
struct Restore{armed:bool}
impl Restore{
 fn new()->Self{Self{armed:true}}
 fn restore(&mut self)->Result<(),String>{
  if self.armed{
   if unsafe{SystemParametersInfoW(SPI_SETCURSORS,0,null_mut(),0)}==0{return Err(fail("SPI_SETCURSORS"))}
   self.armed=false;
  }
  Ok(())
 }
}
impl Drop for Restore{fn drop(&mut self){if self.armed{unsafe{SystemParametersInfoW(SPI_SETCURSORS,0,null_mut(),0)};}}}
fn install_owned(h:Owned,id:u32)->Result<(bool,u32,bool),String>{
 let raw=h.take();
 unsafe{SetLastError(0);}
 if unsafe{SetSystemCursor(raw,id)}!=0{return Ok((true,0,false))}
 let error=last();
 // SetSystemCursor is documented to consume a successfully transferred
 // cursor. A failed transfer is probed without double-destroying an
 // invalid handle. This is isolated runner-only ownership evidence.
 let remains=dimensions(raw).is_ok();
 if remains&&unsafe{DestroyCursor(raw)}==0{return Err(fail("destroy unconsumed failed cursor"))}
 Ok((false,error,remains))
}
fn test_copy(h:H,n:i32,src:&[Vec<u8>]){
 let icon=unsafe{CopyIcon(h)};
 if icon.is_null(){println!("CopyIcon ANI result=NULL error={}",last());}
 else if icon==h{println!("CopyIcon ANI unexpectedly returned input; not destroying borrowed alias");}
 else{let copy=Owned(icon);match frames(copy.0,n,src.len()){Ok(f)=>println!("CopyIcon ANI distinct={} equal={}",distinct(&f),f.as_slice()==src),Err(e)=>println!("CopyIcon ANI frames error {e}")};}
 let image=unsafe{CopyImage(h,IMAGE_CURSOR,0,0,0)};
 if image.is_null(){println!("CopyImage ANI result=NULL error={}",last());}
 else if image==h{println!("CopyImage ANI alias (not independently owned)");}
 else{let copy=Owned(image);match frames(copy.0,n,src.len()){Ok(f)=>println!("CopyImage ANI distinct={} equal={}",distinct(&f),f.as_slice()==src),Err(e)=>println!("CopyImage ANI frames error {e}")};}
}
fn write(path:PathBuf,bytes:&[u8])->Result<(),String>{fs::write(path,bytes).map_err(io)}
fn run()->Result<(),String>{
 if std::env::var("GITHUB_ACTIONS").ok().as_deref()!=Some("true"){return Err("system cursor probe is restricted to a disposable GitHub Actions runner".into())}
 let root=PathBuf::from(std::env::args_os().nth(1).ok_or("proof output path required")?);
 fs::create_dir_all(&root).map_err(io)?;
 let temp=TempDir::new()?;
 let sys=unsafe{GetSystemMetrics(13)};let sy=unsafe{GetSystemMetrics(14)};
 println!("native system cursor metrics {sys}x{sy}; role map 17, animation measured by DrawIconEx explicit step not physical video");
 if sys!=sy||!(16..=256).contains(&sys){return Err("unexpected hosted cursor metrics".into())}
 let mut sizes=vec![16,24,32,48,64,96,128];if !sizes.contains(&sys){sizes.push(sys);sizes.sort_unstable();}
 let mut table=String::from("kind,role,size,frame,hotspot_x,hotspot_y,native_width,native_height,black_rgb_fnv,black_rgb_max_error,white_rgb_max_error,channels_diff_gt1\n");
 let mut cur_count=0usize;let mut ani_count=0usize;let mut ani_load_failures=Vec::<String>::new();
 // First validate and load every exact size; do not mutate global roles yet.
 for role in 0..17 {
  let cur=encode_cur(role,&sizes)?;validate_cur(&cur)?;
  write(root.join(format!("role{role:02}.cur")),&cur)?;
  for &n in &sizes{
   let h=owned_load(&temp,"cur",&cur,n)?;
   let info=dimensions(h.0)?;let(x,y)=cursor_theme_art::hotspot(role,n);
   if info!= (Dimensions{width:n,height:n,x,y}){return Err(format!("CUR dimensions/hotspot role{role} size{n}: {info:?}, expected {x},{y}"))}
   let mut p=vec![0u32;n as usize*n as usize];cursor_theme_art::rasterize(role,n,0,&mut p)?;
   let black=frame(h.0,n,0,false)?;let white=frame(h.0,n,0,true)?;
   let(a,ma)=compare_pixels(&p,&black,false);let(b,mb)=compare_pixels(&p,&white,true);
   table+=&format!("cur,{role},{n},0,{x},{y},{},{},{:016x},{ma},{mb},{}\n",info.width,info.height,fnv(&rgb(&black)),a+b);
   write(root.join(format!("cur-r{role:02}-s{n}-black.bgra")),&black)?;
   write(root.join(format!("cur-r{role:02}-s{n}-white.bgra")),&white)?;
   if a+b!=0{return Err(format!("CUR native straight/premul alpha mismatch role{role} size{n}: {a}+{b} channels max {ma}/{mb}"))}
   cur_count+=1;
  }
  if role==0{shared_file_load(&temp,"cur",&cur,sys,1)?;}
  if is_animated(role){
   let ani=encode_ani(role,&sizes,DEFAULT_JIF_RATE)?;validate_ani(&ani)?;
   write(root.join(format!("role{role:02}.ani")),&ani)?;
   if let Err(e)=shared_file_load(&temp,"ani",&ani,sys,ANIMATION_FRAMES){println!("shared ANI unavailable: role={role} {e}");ani_load_failures.push(format!("shared role={role} {e}"));}
   for &n in &sizes{
    let verified=(||->Result<(),String>{
     let h=owned_load(&temp,"ani",&ani,n)?;
     let info=dimensions(h.0)?;let(x,y)=cursor_theme_art::hotspot(role,n);
     if info!=(Dimensions{width:n,height:n,x,y}){return Err(format!("ANI dimensions/hotspot role{role} size{n}: {info:?}, expected {x},{y}"))}
     let mut rendered=Vec::new();let mut p=vec![0u32;n as usize*n as usize];
     for i in 0..ANIMATION_FRAMES{
      cursor_theme_art::rasterize(role,n,i,&mut p)?;
      let black=frame(h.0,n,i,false)?;let white=frame(h.0,n,i,true)?;
      let(a,ma)=compare_pixels(&p,&black,false);let(b,mb)=compare_pixels(&p,&white,true);
      let rgba=rgb(&black);
      table+=&format!("ani,{role},{n},{i},{x},{y},{},{},{:016x},{ma},{mb},{}\n",info.width,info.height,fnv(&rgba),a+b);
      write(root.join(format!("ani-r{role:02}-s{n}-f{i}-black.bgra")),&black)?;
      write(root.join(format!("ani-r{role:02}-s{n}-f{i}-white.bgra")),&white)?;
      if a+b!=0{return Err(format!("ANI frame mismatch role{role} size{n} step{i}: {a}+{b} channels max {ma}/{mb}"))}
      rendered.push(rgba);
     }
     if distinct(&rendered)!=ANIMATION_FRAMES{return Err(format!("native ANI not distinct role{role} size{n}"))}
     if n==sys{test_copy(h.0,n,&rendered);}
     ani_count+=ANIMATION_FRAMES;Ok(())
    })();
    if let Err(e)=verified{println!("native ANI unsupported at role={role} size={n}: {e}");ani_load_failures.push(format!("role={role} size={n} {e}"));}
   }
  }
 }
 write(root.join("native-frames.csv"),table.as_bytes())?;
 println!("owned cursor LoadImageW exact requested sizes/hotspots/native composite passed: {cur_count} CUR images, {ani_count} ANI frames. All temporary load inputs immediately removed.");
 if !temp.empty()?{return Err("temporary files remain before installation".into())}
 // Only after successful file and native-render verification, exercise the
 // documented SetSystemCursor ownership transfer in this disposable host.
 let baseline=(0..17).map(|r|system_cursor(role_id(r)).and_then(|h|frame(h,sys,0,false).ok().map(|p|rgb(&p)))).collect::<Vec<_>>();
 let mut guard=Restore::new();
 let mut results=String::from("role,id,documented,input,installed,win32_error,failed_handle_still_live,native_distinct_frames,exact_pixels_and_hotspot,static_fallback\n");
 let mut installed_ani=0usize;let mut static_roles=0usize;let mut unsupported=Vec::new();
 for role in 0..17{
  let id=role_id(role);let animated=is_animated(role);
  let data=if animated{encode_ani(role,&sizes,DEFAULT_JIF_RATE)?}else{encode_cur(role,&sizes)?};
  let ext=if animated{"ani"}else{"cur"};
  let count=if animated{ANIMATION_FRAMES}else{1};
  let attempt=(||->Result<(bool,u32,bool,usize,bool),String>{
   let h=owned_load(&temp,ext,&data,sys)?;
   let expected=frames(h.0,sys,count)?;
   let d=dimensions(h.0)?;
   let(x,y)=cursor_theme_art::hotspot(role,sys);
   if d!=(Dimensions{width:sys,height:sys,x,y})||distinct(&expected)!=count{
    return Err("requested native size/hotspot/step count unavailable".into())
   }
   // Compare expected pixels against the original rendered artwork before
   // handing ownership to the operating system (not just post/pre equality).
   let mut p=vec![0u32;(sys*sys)as usize];
   for (i,drawn) in expected.iter().enumerate(){
    cursor_theme_art::rasterize(role,sys,i,&mut p)?;
    let black=frame(h.0,sys,i,false)?;
    if compare_pixels(&p,&black,false).0!=0||&rgb(&black)!=drawn{return Err("original artwork mismatch".into())}
   }
   let(ok,error,remains)=install_owned(h,id)?;
   let got=if ok{system_cursor(id).and_then(|h|dimensions(h).ok().zip(frames(h,sys,count).ok()))}else{None};
   let distinct_count=got.as_ref().map_or(0,|(_,f)|distinct(f));
   let exact=got.as_ref().is_some_and(|(actual,f)|*actual==d&&f==&expected);
   Ok((ok,error,remains,distinct_count,exact))
  })();
  let(ok,error,remains,distinct_count,exact)=match attempt{
   Ok(v)=>v,
   Err(e)=>{println!("native install input rejected role={role} {e}");(false,0,false,0,false)}
  };
  let mut fallback=false;
  if !exact&&animated{
   // Verify the explicit fallback instead of assuming a flattened cursor is
   // an animation. It uses frame zero with the same hotspot.
   let data=encode_cur(role,&sizes)?;
   let h=owned_load(&temp,"cur",&data,sys)?;
   let d=dimensions(h.0)?;let expected=frames(h.0,sys,1)?;
   let (ok,e,live)=install_owned(h,id)?;
   fallback=ok&&system_cursor(id).and_then(|h|dimensions(h).ok().zip(frames(h,sys,1).ok())).is_some_and(|(actual,f)|actual==d&&f==expected);
   println!("role={role} ANI fallback CUR install={ok} error={e} failed_handle_live={live} exact={fallback}");
  }
  if animated&&exact&&distinct_count==ANIMATION_FRAMES{installed_ani+=1}
  if (!animated&&exact)||fallback{static_roles+=1}
  if !exact&&!fallback{unsupported.push(role);}
  results+=&format!("{role},{id},{},{ext},{ok},{error},{remains},{distinct_count},{exact},{fallback}\n",documented(role));
  println!("SetSystemCursor role={role} id={id} doc={} ext={ext} ok={ok} err={error} failed_handle_live={remains} native_frames={distinct_count} exact={exact} fallback={fallback}",documented(role));
 }
 // Exercise a real mid-transaction failure with a known invalid role, only
 // after valid mutations. Always restore the scheme before interpreting it.
 let plain=encode_cur(0,&sizes)?;
 let bad=owned_load(&temp,"cur",&plain,sys)?;
 let (bad_ok,bad_err,bad_live)=install_owned(bad,u32::MAX)?;
 println!("intentional invalid ID install ok={bad_ok} error={bad_err} failed_handle_live={bad_live}");
 guard.restore()?;
 if bad_ok{return Err("invalid ID unexpectedly accepted".into())}
 let mut restored=0;let mut changed=Vec::new();
 for role in 0..17{
  let after=system_cursor(role_id(role)).and_then(|h|frame(h,sys,0,false).ok().map(|p|rgb(&p)));
  if after==baseline[role]{restored+=1}else{changed.push(role);}
 }
 write(root.join("system-roles.csv"),results.as_bytes())?;
 let summary=format!("native_cur_images={cur_count}\nnative_ani_frames={ani_count}\nani_load_failures={ani_load_failures:?}\ninstalled_animated_roles={installed_ani}\ninstalled_static_or_fallback_roles={static_roles}\nunsupported_roles={unsupported:?}\nrestored_roles={restored}/17\nchanged_after_restore={changed:?}\ninvalid_set_error={bad_err}\ninvalid_set_owned_handle_still_live={bad_live}\ntemp_empty={}\nphysical_timer_cadence_tested=false\n",temp.empty()?);
 write(root.join("summary.txt"),summary.as_bytes())?;
 println!("{summary}");
 if !temp.empty()?{return Err("temporary cursor files remain".into())}
 if !changed.is_empty(){return Err(format!("original system cursor restore mismatch {changed:?}"))}
 Ok(())
}

fn read_le(data:&[u8],at:usize)->Option<u32>{let a=data.get(at..at.checked_add(4)?)?;Some(u32::from_le_bytes([a[0],a[1],a[2],a[3]]))}
fn summarize_system_ani(data:&[u8])->String{
 if data.get(0..4)!=Some(b"RIFF")||data.get(8..12)!=Some(b"ACON"){return "not a RIFF ACON".into()}
 let mut at=12usize;let mut tags=Vec::new();let mut hdr=Vec::new();let mut first_icon=String::new();
 while at+8<=data.len(){
  let Some(len)=read_le(data,at+4).map(|x|x as usize)else{break};let Some(end)=(at+8).checked_add(len)else{break};
  let Some(body)=data.get(at+8..end)else{break};
  let tag=&data[at..at+4];tags.push(format!("{}:{len}",String::from_utf8_lossy(tag)));
  if tag==b"anih"{hdr=(0..(body.len()/4).min(9)).filter_map(|i|read_le(body,i*4)).collect::<Vec<_>>();}
  if tag==b"LIST"&&body.get(0..4)==Some(b"fram")&&body.get(4..8)==Some(b"icon"){
   if let Some(cur)=body.get(12..){if cur.len()>=22{
    let count=u16::from_le_bytes([cur[4],cur[5]]);
    let off=read_le(cur,18).unwrap_or(0) as usize;
    let dib=(0..7).filter_map(|i|read_le(cur,off+i*4)).collect::<Vec<_>>();
    first_icon=format!("type={} images={} first={}x{} image_off={off} dib_words={dib:?}",u16::from_le_bytes([cur[2],cur[3]]),count,cur[6],cur[7]);
   }}
  }
  at=end+(len&1);
 }
 format!("len={} tags={tags:?} header={hdr:?} first_icon={first_icon}",data.len())
}
fn chunk(out:&mut Vec<u8>,tag:&[u8;4],body:&[u8]){
 out.extend_from_slice(tag);out.extend_from_slice(&(body.len()as u32).to_le_bytes());out.extend_from_slice(body);if body.len()&1!=0{out.push(0);}
}
fn variant(original:&[u8],rate:bool,seq:bool)->Vec<u8>{
 // Input is the strictly validated canonical production ACON. Insert
 // only documented optional chunks, no malformed input reaches Win32.
 validate_ani(original).unwrap();
 let mut out=b"RIFF\0\0\0\0ACON".to_vec();
 let mut hdr=original[20..56].to_vec();
 if seq{hdr[32..36].copy_from_slice(&3u32.to_le_bytes());}
 chunk(&mut out,b"anih",&hdr);
 if rate{let mut body=Vec::new();for _ in 0..ANIMATION_FRAMES{body.extend_from_slice(&DEFAULT_JIF_RATE.to_le_bytes());}chunk(&mut out,b"rate",&body);}
 if seq{let mut body=Vec::new();for i in 0..ANIMATION_FRAMES{body.extend_from_slice(&(i as u32).to_le_bytes());}chunk(&mut out,b"seq ",&body);}
 out.extend_from_slice(&original[56..]);
 let len=(out.len()-8)as u32;out[4..8].copy_from_slice(&len.to_le_bytes());out
}
fn load_existing_owned(p:&Path,n:i32,flag:u32)->Result<Owned,String>{
 unsafe{SetLastError(0);}
 Owned::new(unsafe{LoadImageW(null_mut(),wide(p).as_ptr(),IMAGE_CURSOR,n,n,LR_LOADFROMFILE|flag)},"LoadImageW")
}
fn native_animation_on_path(p:&Path,n:i32,flags:u32,role:Option<usize>,expected_n:i32)->Result<(usize,bool),String>{
 let h=load_existing_owned(p,n,flags)?;
 let d=dimensions(h.0)?;
 let actual_n=d.width;
 if actual_n<=0||actual_n>256||actual_n!=d.height{return Err(format!("native dimensions {d:?}"))}
 let count=ANIMATION_FRAMES;
 let rendered=frames(h.0,actual_n,count)?;
 let uniq=distinct(&rendered);
 let mut exact=false;
 if let Some(role)=role{
  let(x,y)=cursor_theme_art::hotspot(role,expected_n);
  exact=d==(Dimensions{width:expected_n,height:expected_n,x,y});
  if exact{
   let mut p=vec![0u32;(actual_n*actual_n)as usize];
   for i in 0..count{
    cursor_theme_art::rasterize(role,actual_n,i,&mut p)?;
    let native=frame(h.0,actual_n,i,false)?;
    exact&=compare_pixels(&p,&native,false).0==0;
   }
  }
 }
 println!("  LoadImageW flags={flags:#x} request={n} native={d:?} distinct={uniq} original_exact={exact}");
 Ok((uniq,exact))
}
fn diagnose()->Result<(),String>{
 if std::env::var("GITHUB_ACTIONS").ok().as_deref()!=Some("true"){return Err("hosted Windows runner required".into())}
 let root=PathBuf::from(std::env::args_os().nth(2).ok_or("proof path required")?);
 fs::create_dir_all(&root).map_err(io)?;let temp=TempDir::new()?;
 let sys=unsafe{GetSystemMetrics(13)};
 let mut report=String::new();
 // Positive controls: inspect system-provided ANI metadata and native
 // handles; do not export or incorporate the OS's own assets.
 let cur_dir=PathBuf::from(std::env::var_os("WINDIR").ok_or("WINDIR missing")?).join("Cursors");
 let mut control_paths=fs::read_dir(cur_dir).map_err(io)?.filter_map(Result::ok).map(|x|x.path()).filter(|p|p.extension().is_some_and(|e|e.eq_ignore_ascii_case("ani"))).collect::<Vec<_>>();
 control_paths.sort();
 let mut positive=0;
 for p in control_paths.iter().take(8){
  let name=p.file_name().unwrap_or_default().to_string_lossy();
  let data=fs::read(p).map_err(io)?;let meta=summarize_system_ani(&data);
  println!("system ANI {name} {meta}");report+=&format!("system control {name} {meta}\n");
  let shared=unsafe{LoadCursorFromFileW(wide(p).as_ptr())};
  println!("system control shared success={}",!shared.is_null());
  let v=native_animation_on_path(p,sys,0,None,sys);
  if matches!(v,Ok((n,_)) if n>1){positive+=1;}
  println!("system control owned {v:?}");report+=&format!("control owned {v:?}\n");
 }
 println!("system positive control animated native handle {positive}/{}",control_paths.len().min(8));
 report+=&format!("positive_controls={positive}\n");
 let mut best=None::<(Vec<i32>,bool,bool)>;
 let size_sets:Vec<Vec<i32>>=vec![vec![sys],vec![16],vec![32,48],vec![32,48,64,96],vec![16,24,32,48,64,96,128]];
 for sizes in &size_sets{
  let expected_size=if sizes.contains(&sys){sys}else{sizes[0]};
  let base=encode_ani(2,sizes,DEFAULT_JIF_RATE)?;
  for (rate,seq) in [(false,false),(true,false),(true,true),(false,true)]{
   let data=variant(&base,rate,seq);
   let mut t=TempFile::new(&temp,"ani",&data)?;
   let label=format!("sizes={sizes:?} rate={rate} seq={seq} len={}",data.len());
   println!("generated {label} {}",summarize_system_ani(&data));
   let shared=unsafe{LoadCursorFromFileW(wide(&t.p).as_ptr())};
   let mut result=Vec::new();
   for (n,flags) in [(expected_size,0),(0,0),(0,0x40)]{
    let v=native_animation_on_path(&t.p,n,flags,Some(2),expected_size);
    if let Ok((8,true))=v{if n==expected_size&&flags==0&&sizes.contains(&sys){
     let wins=best.as_ref().is_none_or(|(old,_,_)|sizes.len()>old.len());
     if wins{best=Some((sizes.clone(),rate,seq));}
    }}
    result.push(format!("request={n}/flags={flags:#x}:{v:?}"));
   }
   println!("generated {label} shared_ok={} {result:?}",!shared.is_null());
   report+=&format!("{label} shared_ok={} {result:?}\n",!shared.is_null());
   t.remove()?;
  }
 }
 if let Some((sizes,rate,seq))=best{
  report+=&format!("best sizes={sizes:?} rate={rate} seq={seq}\n");
  let baseline=[2usize,3].map(|r|system_cursor(role_id(r)).and_then(|h|frame(h,sys,0,false).ok().map(|p|rgb(&p))));
  let mut guard=Restore::new();
  let mut both=true;
  for role in [2,3]{
   let data=variant(&encode_ani(role,&sizes,DEFAULT_JIF_RATE)?,rate,seq);
   let h=owned_load(&temp,"ani",&data,sys)?;
   let d=dimensions(h.0)?;let original=frames(h.0,sys,ANIMATION_FRAMES)?;
   let mut artwork=vec![0u32;(sys*sys)as usize];let mut painted_ok=true;
   for i in 0..ANIMATION_FRAMES{cursor_theme_art::rasterize(role,sys,i,&mut artwork)?;
     painted_ok&=compare_pixels(&artwork,&frame(h.0,sys,i,false)?,false).0==0;
   }
   test_copy(h.0,sys,&original);
   let(ok,err,live)=install_owned(h,role_id(role))?;
   let post=if ok{system_cursor(role_id(role)).and_then(|h|dimensions(h).ok().zip(frames(h,sys,ANIMATION_FRAMES).ok()))}else{None};
   let exact=painted_ok&&distinct(&original)==ANIMATION_FRAMES&&post.as_ref().is_some_and(|(p,f)|*p==d&&f==&original);
   println!("diagnostic installed role={role} ok={ok} error={err} failure_live={live} exact_animation={exact}");
   report+=&format!("installed role={role} ok={ok} error={err} failure_live={live} exact_animation={exact}\n");
   both&=exact;
   write(root.join(format!("variant-role{role}.ani")),&data)?;
  }
  guard.restore()?;
  let post=[2usize,3].map(|r|system_cursor(role_id(r)).and_then(|h|frame(h,sys,0,false).ok().map(|p|rgb(&p))));
  if post!=baseline{return Err("failed to restore original animated-system slots".into())}
  report+=&format!("both_original_native_animations_installed={both}\nrestored_ani_slots=true\n");
 }else{report+="No generated valid variant passed native original size and eight-frame loading; static fallback required.\n";}
 report+=&format!("temp_empty={}\nphysical_timer_cadence_tested=false\n",temp.empty()?);
 println!("{report}");
 write(root.join("ani-diagnosis.txt"),report.as_bytes())?;
 if !temp.empty()?{return Err("temporary files remain".into())}
 Ok(())
}
fn main(){let diagnosis=std::env::args().nth(1).as_deref()==Some("--diagnose");let r=if diagnosis{diagnose()}else{run()};if let Err(e)=r{eprintln!("cursor native proof failed: {e}");std::process::exit(1);}}
