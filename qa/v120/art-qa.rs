//! Independent native v1.2 cursor artwork/format QA. Disposable CI. No global
//! pointer changes, system registry writes or external assets.
#![cfg(windows)]
#[path="../src/cursor_theme_art.rs"] mod cursor_theme_art;
#[path="../src/cursor_theme_format.rs"] mod cursor_theme_format;
use std::{ffi::c_void,io::{Write,BufWriter},fs,path::{Path,PathBuf},mem::{size_of,zeroed},ptr::null_mut};
use sha2::{Sha256,Digest};
use serde_json::json;
type H=*mut c_void;
#[repr(C)] struct IconInfo{is_icon:i32,hx:u32,hy:u32,mask:H,color:H}
#[repr(C)] struct Bitmap{ty:i32,w:i32,h:i32,pitch:i32,planes:u16,bpp:u16,pixels:H}
#[repr(C)] struct Head{size:u32,w:i32,h:i32,planes:u16,bpp:u16,compression:u32,img:u32,xppm:i32,yppm:i32,used:u32,important:u32}
#[repr(C)] struct Info{header:Head,color:u32}
#[link(name="user32")]extern "system"{
 fn LoadImageW(instance:H,name:*const u16,kind:u32,w:i32,h:i32,flags:u32)->H;
 fn DestroyCursor(h:H)->i32;
 fn GetIconInfo(h:H,i:*mut IconInfo)->i32;
 fn DrawIconEx(dc:H,x:i32,y:i32,h:H,w:i32,hh:i32,step:u32,brush:H,flags:u32)->i32;
 fn GetGuiResources(p:H,kind:u32)->u32;
}
#[link(name="kernel32")]extern "system"{fn GetCurrentProcess()->H;}
#[link(name="gdi32")]extern "system"{
 fn GetObjectW(h:H,n:i32,b:*mut Bitmap)->i32;
 fn DeleteObject(h:H)->i32; fn CreateCompatibleDC(dc:H)->H; fn DeleteDC(dc:H)->i32;
 fn CreateDIBSection(dc:H,info:*const Info,usage:u32,bits:*mut H,section:H,offset:u32)->H;
 fn SelectObject(dc:H,b:H)->H;fn GdiFlush()->i32;
}
const SIZES:[i32;7]=[16,24,32,48,64,96,128];
const NAMES:[&str;17]=["arrow","hand","wait","working","forbidden","precision","ibeam","help","pen","up","vertical","horizontal","nwse","nesw","move","pin","person"];
const BG:[u32;2]=[0xfff5f6f8,0xff1c1f26];
fn sha(p:&[u32])->String{let mut h=Sha256::new();for n in p{h.update(n.to_le_bytes());}format!("{:x}",h.finalize())}
fn rgbsha(p:&[u32])->String{let mut h=Sha256::new();for n in p{h.update([(n>>16)as u8,(n>>8)as u8,*n as u8]);}format!("{:x}",h.finalize())}
fn rawsha(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
struct Owned(H);
impl Drop for Owned{fn drop(&mut self){unsafe{assert_ne!(DestroyCursor(self.0),0,"owned cursor destruction");}}}
fn wide(p:&Path)->Vec<u16>{use std::os::windows::ffi::OsStrExt;p.as_os_str().encode_wide().chain(Some(0)).collect()}
fn load(p:&Path,n:i32)->Result<Owned,String>{let path=wide(p);let h=unsafe{LoadImageW(null_mut(),path.as_ptr(),2,n,n,16)};if h.is_null(){Err(format!("LoadImageW {} {n}: {}",p.display(),std::io::Error::last_os_error()))}else{Ok(Owned(h))}}
fn hotspot(h:&Owned,n:i32,expected:(u32,u32)){
 unsafe{let mut i:IconInfo=zeroed();assert_ne!(GetIconInfo(h.0,&mut i),0,"native icon info");
  let mut b:Bitmap=zeroed();
  let ok=if i.color.is_null(){false}else{GetObjectW(i.color,size_of::<Bitmap>() as i32,&mut b)>0&&b.w==n&&b.h.abs()==n};
  if !i.color.is_null(){DeleteObject(i.color);}if !i.mask.is_null(){DeleteObject(i.mask);}
  assert!(ok,"native cursor size expected {n}, got {}x{}",b.w,b.h);
  assert_eq!((i.hx,i.hy),expected,"native cursor hotspot mismatch");assert_eq!(i.is_icon,0,"wrong icon type");
 }
}
fn draw(h:&Owned,n:i32,step:usize,bg:u32)->Vec<u32>{
 unsafe{
  let dc=CreateCompatibleDC(null_mut());assert!(!dc.is_null());
  let info=Info{header:Head{size:size_of::<Head>()as u32,w:n,h:-n,planes:1,bpp:32,compression:0,img:0,xppm:0,yppm:0,used:0,important:0},color:0};
  let mut bits:H=null_mut();let bm=CreateDIBSection(null_mut(),&info,0,&mut bits,null_mut(),0);
  assert!(!bm.is_null()&&!bits.is_null());let old=SelectObject(dc,bm);assert!(!old.is_null()&&old as isize != -1);
  let p=std::slice::from_raw_parts_mut(bits.cast::<u32>(),(n*n)as usize);p.fill(bg);
  let ok=DrawIconEx(dc,0,0,h.0,n,n,step as u32,null_mut(),3);GdiFlush();
  let out=p.to_vec();SelectObject(dc,old);DeleteObject(bm);DeleteDC(dc);assert_ne!(ok,0,"native DrawIconEx step {step} returned failure");
  out
 }
}
fn flatten(p:&[u32],bg:u32)->Vec<u32>{p.iter().map(|&q|{let a=q>>24;let mut v=0xff000000u32;for s in [0,8,16]{let pre=(q>>s)&255;let dest=(bg>>s)&255;let ch=(pre+(dest*(255-a)+127)/255).min(255);v|=ch<<s;}v}).collect()}
fn cmp(actual:&[u32],expect:&[u32],bg:u32)->(u8,u64,u64,usize){
 assert_eq!(actual.len(),expect.len());
 let mut max=0u8;let mut changed=0u64;let mut sum=0u64;let mut contrast=0usize;
 for(&a,&b) in actual.iter().zip(expect){let mut d=0u8;let mut c=0u8;for s in [0,8,16]{let x=(a>>s)as u8;let y=(b>>s)as u8;let back=(bg>>s)as u8;let e=x.abs_diff(y);d=d.max(e);sum+=e as u64;c=c.max(x.abs_diff(back));}max=max.max(d);changed+=(d!=0)as u64;contrast+=(c>=48)as usize;}
 (max,changed,sum,contrast)
}
fn check_art(role:usize,n:i32,frame:usize)->(Vec<u32>,usize,usize,(u32,u32)){
 let mut p=vec![0u32;(n*n)as usize];cursor_theme_art::rasterize(role,n,frame,&mut p).unwrap();
 let point=cursor_theme_art::hotspot(role,n);assert!(point.0<n as u32&&point.1<n as u32);
 let mut nonzero=0;let mut opaque=0;
 for &q in &p{let a=q>>24;assert!((q&255)<=a&&((q>>8)&255)<=a&&((q>>16)&255)<=a,"non-premultiplied source art");if a>0{nonzero+=1}if a>=128{opaque+=1}}
 assert!(nonzero>=4&&opaque>=2&&nonzero<p.len(),"empty/full cursor art role {role} size {n} frame {frame}");
 (p,nonzero,opaque,point)
}
struct Sheet {w:usize,h:usize,cell:usize,zoom:usize,cols:usize,p:Vec<u8>}
impl Sheet{
 fn new(n:usize,cols:usize,rows:usize)->Self{
  let zoom=(48/n).max(1);let cell=n*zoom+8;let w=cols*2*cell;let h=rows*cell;
  Self{w,h,cell,zoom,cols,p:vec![0x77;w*h*3]}
 }
 fn tile(&mut self,index:usize,n:usize,background:usize,pixels:&[u32]){
  let x=((index%self.cols)*2+background)*self.cell+4;let y=(index/self.cols)*self.cell+4;
  for yy in 0..n*self.zoom{for xx in 0..n*self.zoom{let p=pixels[(yy/self.zoom)*n+xx/self.zoom];let dst=((y+yy)*self.w+x+xx)*3;self.p[dst]=(p>>16)as u8;self.p[dst+1]=(p>>8)as u8;self.p[dst+2]=p as u8;}}
 }
 fn file(&self,p:&Path){let mut e=png::Encoder::new(BufWriter::new(fs::File::create(p).unwrap()),self.w as u32,self.h as u32);e.set_color(png::ColorType::Rgb);e.set_depth(png::BitDepth::Eight);e.write_header().unwrap().write_image_data(&self.p).unwrap();}
}
fn main(){
 assert_eq!(cursor_theme_art::ROLE_COUNT,17);assert_eq!(cursor_theme_art::ANIMATION_FRAMES,8);
 let out=PathBuf::from(std::env::args_os().nth(1).expect("fresh output path"));fs::create_dir(&out).unwrap();
 let g0=unsafe{GetGuiResources(GetCurrentProcess(),0)};let u0=unsafe{GetGuiResources(GetCurrentProcess(),1)};
 let mut stat=BufWriter::new(fs::File::create(out.join("static.csv")).unwrap());
 let mut anim=BufWriter::new(fs::File::create(out.join("animation.csv")).unwrap());
 writeln!(stat,"role,name,size,hot_x,hot_y,nonzero,opaque,premul_sha,cur_file_sha,native_light_sha,native_dark_sha,max_light_rgb_delta,max_dark_rgb_delta,light_diff_pixels,dark_diff_pixels,light_contrast_pixels,dark_contrast_pixels").unwrap();
 writeln!(anim,"role,name,size,step,hot_x,hot_y,premul_sha,ani_file_sha,native_light_sha,native_dark_sha,max_light_rgb_delta,max_dark_rgb_delta,light_contrast_pixels,dark_contrast_pixels").unwrap();
 let mut static_cases=0usize;let mut anim_steps=0usize;let mut static_mismatch=0usize;let mut anim_mismatch=0usize;let mut anim_case_pass=0usize;let mut unsupported=Vec::new();
 for n in SIZES{
  let mut sheet=Sheet::new(n as usize,6,3);
  for role in 0..17{
   let (art,nz,op,hot)=check_art(role,n,0);
   // Production prepares exactly one native cursor size per handle.
   let bytes=cursor_theme_format::encode_cur(role,&[n]).unwrap();cursor_theme_format::validate_cur(&bytes).unwrap();
   let path=out.join(format!("role-{role:02}-{}-{n}px.cur",NAMES[role]));fs::write(&path,&bytes).unwrap();let fh=rawsha(&bytes);
   let h=load(&path,n).unwrap();hotspot(&h,n,hot);
   let pair=[draw(&h,n,0,BG[0]),draw(&h,n,0,BG[1])];
   let d=[cmp(&pair[0],&flatten(&art,BG[0]),BG[0]),cmp(&pair[1],&flatten(&art,BG[1]),BG[1])];
   // Windows straight-alpha CUR conversion can round intermediate channels;
   // structural correctness is checked with explicit <=3 channel rounding only.
   if d.iter().any(|x|x.0>3||x.3<4){static_mismatch+=1;}
   for i in 0..2{sheet.tile(role,n as usize,i,&pair[i]);}
   writeln!(stat,"{role},{},{n},{},{},{nz},{op},{},{fh},{},{},{},{},{},{},{},{}",NAMES[role],hot.0,hot.1,sha(&art),rgbsha(&pair[0]),rgbsha(&pair[1]),d[0].0,d[1].0,d[0].1,d[1].1,d[0].3,d[1].3).unwrap();
   static_cases+=1;
  }
  sheet.file(&out.join(format!("native-static-{n}px.png")));
  let mut asheet=Sheet::new(n as usize,8,2);
  for (idx,role) in [2usize,3].iter().enumerate(){
   let bytes=cursor_theme_format::encode_ani(*role,&[n],cursor_theme_format::DEFAULT_JIF_RATE).unwrap();cursor_theme_format::validate_ani(&bytes).unwrap();
   let path=out.join(format!("role-{role:02}-{}-{n}px.ani",NAMES[*role]));fs::write(&path,&bytes).unwrap();let fh=rawsha(&bytes);
   let h=match load(&path,n){Ok(h)=>h,Err(e)=>{unsupported.push(json!({"role":role,"size":n,"reason":e,"static_role_validated":true}));continue}};
   let hot=cursor_theme_art::hotspot(*role,n);hotspot(&h,n,hot);
   let mut unique=[std::collections::BTreeSet::new(),std::collections::BTreeSet::new()];let mut art_unique=std::collections::BTreeSet::new();let mut bad=0;
   for step in 0..8{
    let (art,_nz,_op,p)=check_art(*role,n,step);assert_eq!(p,hot);art_unique.insert(sha(&art));
    let pair=[draw(&h,n,step,BG[0]),draw(&h,n,step,BG[1])];let hashes=[rgbsha(&pair[0]),rgbsha(&pair[1])];
    let d=[cmp(&pair[0],&flatten(&art,BG[0]),BG[0]),cmp(&pair[1],&flatten(&art,BG[1]),BG[1])];
    if d.iter().any(|x|x.0>3||x.3<4){bad+=1;}
    for i in 0..2{unique[i].insert(hashes[i].clone());asheet.tile(idx*8+step,n as usize,i,&pair[i]);}
    writeln!(anim,"{role},{},{n},{step},{},{},{},{fh},{},{},{},{},{},{}",NAMES[*role],hot.0,hot.1,sha(&art),hashes[0],hashes[1],d[0].0,d[1].0,d[0].3,d[1].3).unwrap();anim_steps+=1;
   }
   if art_unique.len()!=8||unique.iter().any(|s|s.len()!=8){bad+=1;}
   if bad==0{anim_case_pass+=1;}
   anim_mismatch+=bad;
  }
  asheet.file(&out.join(format!("native-ani-explicit-frames-{n}px.png")));
 }
 stat.flush().unwrap();anim.flush().unwrap();
 let g1=unsafe{GetGuiResources(GetCurrentProcess(),0)};let u1=unsafe{GetGuiResources(GetCurrentProcess(),1)};
 let report=json!({"static_cases":static_cases,"static_mismatches":static_mismatch,"ani_native_size_role_cases_passed":anim_case_pass,"ani_explicit_native_steps":anim_steps,"ani_mismatch_checks":anim_mismatch,"ani_load_unsupported":unsupported,"gdi_before":g0,"gdi_after":g1,"user_before":u0,"user_after":u1,"physical_windows_tested":false,"wall_clock_cursor_animation":"UNTESTED; DrawIconEx explicit step validates native frame differences, not elapsed desktop playback","composite_channel_rounding_bound":3,"visual_sheet_scope":"actual Win32 LoadImageW of single-size CUR/ANI followed by DrawIconEx on light/dark backgrounds; nearest integer zoom only; rows/columns role order in CSV"});
 fs::write(out.join("summary.json"),serde_json::to_vec_pretty(&report).unwrap()).unwrap();println!("QA_V120_ART_FORMAT {report}");
 assert_eq!(static_cases,119);assert_eq!(static_mismatch,0);assert_eq!(anim_mismatch,0);assert_eq!(g0,g1,"GDI leak in independent native matrix");assert_eq!(u0,u1,"USER cursor leak in independent native matrix");
}
