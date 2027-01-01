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
#[path="../src/cache.rs"] mod cache;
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
#[repr(C)]
#[derive(Default)]
struct Memory {
 cb:u32,faults:u32,peak_ws:usize,ws:usize,peak_pp:usize,pp:usize,
 peak_np:usize,np:usize,pagefile:usize,peak_pagefile:usize,private:usize,
}
#[cfg(windows)]
#[link(name="kernel32")]
extern "system" {
 fn GetCurrentProcess()->*mut core::ffi::c_void;
 fn K32GetProcessMemoryInfo(p:*mut core::ffi::c_void,mem:*mut Memory,size:u32)->i32;
}
#[cfg(windows)]
fn memory()->Value{
 let mut mem=Memory{cb:std::mem::size_of::<Memory>() as u32,..Memory::default()};
 let size=mem.cb;assert_ne!(unsafe{K32GetProcessMemoryInfo(GetCurrentProcess(),&mut mem,size)},0);
 json!({"private":mem.private,"peak_commit":mem.peak_pagefile,"ws":mem.ws,"peak_ws":mem.peak_ws})
}
#[cfg(windows)]
fn memory_probe(path:&str){
 let before=memory();
 let start=std::time::Instant::now();
 let pack=m2::embedded::embedded_pack().unwrap();
 let parse_ms=start.elapsed().as_secs_f64()*1000.;
 let loaded=memory();
 let start_index=std::time::Instant::now();
 clip_index::initialize_runtime(&pack).unwrap();
 let index_ms=start_index.elapsed().as_secs_f64()*1000.;
 let indexed=memory();
 assert_eq!((pack.frames.len(),pack.tails.len(),pack.skins.len()),(18258,1685,15));
 drop(pack);assert!(!m2::embedded::embedded_pack_is_loaded());
 let dropped=memory();
 std::thread::sleep(std::time::Duration::from_millis(1000));
 let after=memory();
 let result=json!({"before":before,"loaded":loaded,"indexed":indexed,"dropped":dropped,"after_1s":after,
     "parse_ms":parse_ms,"index_ms":index_ms,"pack_loaded_after_drop":m2::embedded::embedded_pack_is_loaded(),
     "pack_sha":m2::embedded::EMBEDDED_PACK_SHA256,"cache_namespace":cache::cache_namespace()});
 std::fs::write(path,serde_json::to_vec(&result).unwrap()).unwrap();
}
#[cfg(windows)]
fn sound_probe(path:&str){
 use std::io::{Read,Write};
 let mut rows=Vec::new();
 let dir=std::path::Path::new("assets/Sounds");
 let mut paths=std::fs::read_dir(dir).unwrap().map(|e|e.unwrap().path()).collect::<Vec<_>>();
 paths.sort();
 for p in paths {
  if p.extension().and_then(|x|x.to_str())!=Some("wav"){continue;}
  let data=std::fs::read(&p).unwrap();
  assert_eq!(&data[..4],b"RIFF");assert_eq!(&data[8..12],b"WAVE");
  let mut enc=flate2::write::DeflateEncoder::new(Vec::new(),flate2::Compression::best());
  enc.write_all(&data).unwrap();let comp=enc.finish().unwrap();
  let mut samples=Vec::new();
  for _ in 0..9 {
    let start=std::time::Instant::now();let mut decoded=Vec::with_capacity(data.len());
    flate2::read::DeflateDecoder::new(&comp[..]).read_to_end(&mut decoded).unwrap();
    let ms=start.elapsed().as_secs_f64()*1000.;
    assert_eq!(decoded,data);samples.push(ms);
  }
  samples.sort_by(f64::total_cmp);
  let mut outer=flate2::write::DeflateEncoder::new(Vec::new(),flate2::Compression::best());
  outer.write_all(&comp).unwrap();let twice=outer.finish().unwrap();
  rows.push(json!({"file":p.file_name().unwrap().to_string_lossy(),"bytes":data.len(),"deflate9":comp.len(),
   "double_deflate9":twice.len(),"decode_median_ms":samples[samples.len()/2],"decode_max_ms":samples[samples.len()-1],"wav_sha256":hash(&data)}));
 }
 assert_eq!(rows.len(),36);
 std::fs::write(path,serde_json::to_vec(&rows).unwrap()).unwrap();
}
#[cfg(windows)]
fn render_probe(path:&str){
 use clip_index::Clip;
 #[link(name="ole32")]extern "system"{fn CoInitializeEx(p:*mut core::ffi::c_void,d:u32)->i32;fn CoUninitialize();}
 struct Com(bool);impl Drop for Com{fn drop(&mut self){if self.0{unsafe{CoUninitialize();}}}}
 let hr=unsafe{CoInitializeEx(core::ptr::null_mut(),2)};assert!(hr>=0||hr as u32==0x80010106);
 let _com=Com(hr>=0);
 let pack=m2::embedded::embedded_pack().unwrap();clip_index::initialize_runtime(&pack).unwrap();
 let mut out=BufWriter::new(std::fs::File::create(path).unwrap());
 let mut n=0;let mut mix=0;let mut per=[0usize;15];
 // Every available appearance/clip gets one actual native render at its
 // middle frame and directional sample, with representative additional
 // placement scales and smoothed stable gait cases. All pool bits are
 // independently compared by the focused unit test, not re-baked here.
 for coat in 0..15u32{
    let keys=clip_index::frame_ids(coat as u8);
    assert!(!keys.is_empty());
    let mut h=Sha256::new();for &id in &keys{h.update(id.to_le_bytes());}
    serde_json::to_writer(&mut out,&json!({"cache_namespace":cache::cache_namespace(),"coat":coat,"frame_count":keys.len(),"frame_ids_sha256":format!("{:x}",h.finalize()),"pack_sha":&pack.sha256})).unwrap();writeln!(out).unwrap();
    for kind in clip_index::ALL_CLIPS {
      let Some(m)=kind.meta_for(coat as u8) else {continue};
      if coat!=0&&matches!(kind,Clip::Ball|Clip::BallFlip){continue;}
      let target=id(coat,kind as u32,m.dirs/2,m.count/2);
      let scale=[0.275,0.39,0.58][(coat as usize+kind as usize)%3];
      let mut row=capture(target,scale,None,None);
      row["coat"]=json!(coat);row["kind"]=json!(kind as u32);row["scale"]=json!(scale);row["case"]=json!("ordinary");
      serde_json::to_writer(&mut out,&row).unwrap();writeln!(out).unwrap();
      n+=1;per[coat as usize]+=1;
      if clip_index::is_stable_gait(kind as u32) {
        let mut pose=rig_render::LiveRig::gait_pose(target).unwrap();
        pose[1]+=1.25;pose[3]+=0.137;pose[49]*=0.71;
        let mut row=capture(target,0.39,Some(&pose),None);
        row["coat"]=json!(coat);row["kind"]=json!(kind as u32);row["scale"]=json!(0.39);row["case"]=json!("smoothed");
        serde_json::to_writer(&mut out,&row).unwrap();writeln!(out).unwrap();mix+=1;
      }
    }
 }
 assert!(per.iter().all(|&n|n>12));assert!(mix>0);
 serde_json::to_writer(&mut out,&json!({"ordinary":n,"smoothed":mix,"coat_counts":per})).unwrap();writeln!(out).unwrap();
 out.flush().unwrap();
 println!("STREAM_RENDER_PROOF ordinary={} smoothed={} coats={:?}",n,mix,per);
}
#[cfg(windows)]
fn main(){
 let a=std::env::args().collect::<Vec<_>>();assert_eq!(a.len(),3);
 match a[1].as_str(){
 "--packmem"=>memory_probe(&a[2]),
 "--sound"=>sound_probe(&a[2]),
 "--render"=>render_probe(&a[2]),
 _=>panic!("unknown probe"),
 }
}
#[cfg(not(windows))]
fn main(){panic!("Windows native proof only")}
