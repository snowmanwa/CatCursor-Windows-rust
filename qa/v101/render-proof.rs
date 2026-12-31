#![allow(dead_code,non_snake_case)]
#[path="../src/draw_sink.rs"]mod draw_sink;
#[path="../src/pose.rs"]mod pose;
#[path="../src/rig_engine.rs"]mod rig_engine;
#[path="../src/rig_draw.rs"]mod rig_draw;
#[path="../src/standard_paint.rs"]mod standard_paint;
#[path="../src/animals_gen.rs"]mod animals_gen;
#[path="../src/animal_hooks.rs"]mod animal_hooks;
#[path="../src/species_hooks.rs"]mod species_hooks;
#[path="../src/panda_hooks.rs"]mod panda_hooks;
#[path="../src/dog_exact.rs"]mod dog_exact;
#[path="../src/retriever_exact.rs"]mod retriever_exact;
#[path="../src/small_exact.rs"]mod small_exact;
#[path="../src/clip_index.rs"]mod clip_index;
#[path="../src/yarn_draw.rs"]mod yarn_draw;
#[path="../src/m2/mod.rs"]mod m2;
#[path="../src/rig_render.rs"]mod rig_render;
#[cfg(windows)] #[path="../src/render.rs"] mod render;
#[cfg(windows)] #[path="../src/d2d.rs"] mod d2d;
use sha2::{Sha256,Digest};
use serde_json::{Value,json};
use std::io::{BufReader,BufWriter,BufRead,Write};
use std::path::Path;
fn typed_decoder_digest(id:u32,draw:&draw_sink::DrawSink)->String{
 fn uint(x:f64)->u32{assert!(x.is_finite()&&x>=0.&&x<=u32::MAX as f64&&x.fract()==0.,"invalid exact u32 operand");x as u32}
 fn take(v:&[f64],p:&mut usize)->f64{let x=v[*p];*p+=1;x}
 fn arg(h:&mut Sha256,v:&[f64],p:&mut usize,t:u8)->u32{let x=take(v,p);if t==b'u'{let n=uint(x);h.update(n.to_le_bytes());n}else{assert!(t==b'f'&&x.is_finite());let f=x as f32;assert!(f.is_finite());h.update(f.to_bits().to_le_bytes());0}}
 let mut h=Sha256::new();h.update(b"CC-D2D-TYPED-01");h.update(id.to_le_bytes());h.update((draw.buf.len()as u32).to_le_bytes());
 let mut p=0usize;let v=&draw.buf;
 while p<v.len(){
  let op=arg(&mut h,v,&mut p,b'u');let fmt:&[u8]=match op{1|2|7|12=>b"",3|5|8|9=>b"ff",4=>b"f",6|11|13=>b"ffffff",10=>b"ffff",14=>b"ufu",15=>b"uffuu",16=>b"uffff",17=>b"u",18=>b"ufffff",19=>b"ufffffffffu",20=>b"ufffffffffffu",_=>panic!("unknown opcode {op}")};
  let mut last=0;for &t in fmt{last=arg(&mut h,v,&mut p,t);}
  if op==19||op==20{assert!((1..=4096).contains(&last));for _ in 0..last{arg(&mut h,v,&mut p,b'f');arg(&mut h,v,&mut p,b'u');}}
 }
 assert_eq!(p,v.len());
 h.update((draw.images.len()as u32).to_le_bytes());
 for im in &draw.images{assert!(im.w>0&&im.h>0&&im.pixels.len()==im.w as usize*im.h as usize);for n in [im.w as u32,im.h as u32,im.pixels.len()as u32]{h.update(n.to_le_bytes());}for px in &im.pixels{h.update(px.to_le_bytes());}}
 format!("{:x}",h.finalize())
}

fn hash(bytes:&[u8])->String {format!("{:x}",Sha256::digest(bytes))}
fn as_u(v:&Value,key:&str)->u32 {u32::try_from(v[key].as_u64().expect(key)).unwrap()}
fn id(coat:u32,kind:u32,dir:u32,frame:u32)->u32{
 assert!(coat<15);let clip=clip_index::Clip::from_kind(kind).unwrap();
 let m=clip.meta_for(coat as u8).unwrap();assert!(dir<m.dirs&&frame<m.count);
 (kind<<16)|(coat<<12)|(dir*m.count+frame)
}
fn command_bytes(s:&draw_sink::DrawSink)->Vec<u8>{
 let mut out=b"CCCMD001".to_vec();
 out.extend_from_slice(&(s.buf.len() as u32).to_le_bytes());
 for v in &s.buf {out.extend_from_slice(&v.to_le_bytes());}
 out.extend_from_slice(&(s.images.len() as u32).to_le_bytes());
 for i in &s.images{
   out.extend_from_slice(&(i.w as u32).to_le_bytes());out.extend_from_slice(&(i.h as u32).to_le_bytes());
   out.extend_from_slice(&(i.pixels.len() as u32).to_le_bytes());
   for p in &i.pixels{out.extend_from_slice(&p.to_le_bytes());}
 }
 out
}
#[cfg(windows)]
fn capture(target:u32,scale:f64,smooth:Option<&[f64;70]>,path:Option<&Path>)->Value{
 let mut rig=rig_render::LiveRig::new();
 let make=|rig:&mut rig_render::LiveRig| match smooth{
  Some(p)=>rig.smoothed_command_buffer(target,p,scale),
  None=>rig.command_buffer(target,scale)
 };
 let draw=make(&mut rig).unwrap();
 let typed=typed_decoder_digest(target,&draw);
 let cb=command_bytes(&draw);
 let mut trans=Sha256::new();trans.update(target.to_le_bytes());trans.update(&cb[8..]);
 // Independent command generation for the fixed canvas, then an independent
 // production render with its real placement/crop and software Direct2D.
 let mut second=rig_render::LiveRig::new();let draw2=make(&mut second).unwrap();
 assert_eq!(cb,command_bytes(&draw2),"fresh commands diverged");
 let mut rr=d2d::D2dRenderer::new(600,600).unwrap();
 rr.render(&draw2).unwrap();let bgra=rr.pixels();assert_eq!(bgra.len(),1_440_000);
 let mut session=render::RenderSession::new().unwrap();
 let f=match smooth{Some(p)=>session.render_smoothed_gait(target,p,scale),None=>session.render(target,scale)}.unwrap();
 assert_eq!(f.pixels.len(),f.width as usize*f.height as usize*4);
 let mut raw_crop=b"CCROP001".to_vec();
 for v in [f.x as u32,f.y as u32,f.width,f.height]{raw_crop.extend_from_slice(&v.to_le_bytes());}
 raw_crop.extend_from_slice(&f.pixels);
 let mut tc=Sha256::new();tc.update(target.to_le_bytes());tc.update(f.x.to_le_bytes());
 tc.update(f.y.to_le_bytes());tc.update(f.width.to_le_bytes());tc.update(f.height.to_le_bytes());
 tc.update((f.pixels.len() as u64).to_le_bytes());tc.update(&f.pixels);
 if let Some(path)=path{
  std::fs::create_dir_all(path).unwrap();
  std::fs::write(path.join("commands.bin"),&cb).unwrap();
  std::fs::write(path.join("raw600.bgra"),bgra).unwrap();
  std::fs::write(path.join("crop.bin"),&raw_crop).unwrap();
 }
 json!({"id":target,"commands_sha256":hash(&cb),"raw600_sha256":hash(bgra),
     "crop_sha256":hash(&raw_crop),"typedD2dSha256":typed,
     "commandsSha256":format!("{:x}",trans.finalize()),"cropSha256":format!("{:x}",tc.finalize()),
     "cropXYWH":[f.x,f.y,f.width as i32,f.height as i32]})
}
#[cfg(windows)]
fn main(){
 #[link(name="ole32")]extern "system"{fn CoInitializeEx(p:*mut core::ffi::c_void,d:u32)->i32;fn CoUninitialize();}
 struct Com(bool);impl Drop for Com{fn drop(&mut self){if self.0{unsafe{CoUninitialize();}}}}
 let h=unsafe{CoInitializeEx(core::ptr::null_mut(),2)};assert!(h>=0||h as u32==0x80010106);
 let _com=Com(h>=0);
 let a:Vec<String>=std::env::args().collect();
 assert!((a.len()==3||a.len()==4) && a[1]!="");
 let pack=m2::embedded::embedded_pack().unwrap();clip_index::initialize_runtime(&pack).unwrap();
 let output=std::fs::File::create(&a[2]).unwrap();let mut out=BufWriter::new(output);
 if a[1]=="--transitions"{
  drop(pack);assert!(!m2::embedded::embedded_pack_is_loaded());
  let count=m2::embedded::embedded_pack_load_count();let mut n=0;
  use clip_index::Clip;
  for coat in 0..15u32{for k in [Clip::Idle,Clip::Walk,Clip::Run,Clip::NkIdle,Clip::NkSlowWalk,Clip::NkLastStep]{
   let Some(m)=k.meta_for(coat as u8)else{continue};
   for dir in [0,m.dirs/3,m.dirs-1]{for frame in [0,m.count/2,m.count-1]{
    let target=id(coat,k as u32,dir,frame);let mut p=rig_render::LiveRig::gait_pose(target).unwrap();
    p[1]+=1.25;p[3]+=0.137;p[49]*=0.71;
    let mut row=capture(target,0.275,Some(&p),None);
    row["coat"]=json!(coat);row["kind"]=json!(k as u32);row["direction"]=json!(dir);row["frame"]=json!(frame);row["apiScale"]=json!(0.275);
    serde_json::to_writer(&mut out,&row).unwrap();writeln!(out).unwrap();n+=1;
    assert!(!m2::embedded::embedded_pack_is_loaded());
   }}
  }}assert_eq!(n,540);assert_eq!(m2::embedded::embedded_pack_load_count(),count);
 }else{
  // Retaining only the verified asset Arc for this independent test avoids
  // thousands of redundant decompressions, not any draw/pose/pixel replay.
  let rows=BufReader::new(std::fs::File::open(&a[1]).unwrap());
  for line in rows.lines(){
   let r:Value=serde_json::from_str(&line.unwrap()).unwrap();
   let c=as_u(&r,"coat");let t=id(c,as_u(&r,"kind"),as_u(&r,"direction"),as_u(&r,"frame"));
   let scale=r["scale"].as_f64().unwrap();
   let smooth=if let Some(s)=r["source"].as_array(){
    assert_eq!(s.len(),4);let i=|k:usize|u32::try_from(s[k].as_u64().unwrap()).unwrap();
    let from=id(c,i(0),i(1),i(2));let mut p=rig_render::LiveRig::gait_pose(from).unwrap();
    let goal=rig_render::LiveRig::gait_pose(t).unwrap();
    clip_index::advance_gait_pose(&mut p,&goal,s[3].as_f64().unwrap());Some(p)
   }else{None};
   let folder=a.get(3).map(|p|Path::new(p).join(format!("{:04}",r["index"].as_u64().unwrap())));
   let mut result=capture(t,scale,smooth.as_ref(),folder.as_deref());
   result["sample_id"]=r["sample_id"].clone();result["index"]=r["index"].clone();result["scale"]=r["scale"].clone();
   serde_json::to_writer(&mut out,&result).unwrap();writeln!(out).unwrap();out.flush().unwrap();
  }
  // pack's lifetime intentionally covers every row.
  drop(pack);
 }
 out.flush().unwrap();
}
#[cfg(not(windows))]fn main(){panic!("Native Windows Direct2D required; no substitute")}
