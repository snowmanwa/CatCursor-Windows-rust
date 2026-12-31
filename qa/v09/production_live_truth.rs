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
use std::io::{Write,BufWriter};
fn id(c:u32,k:u32,d:u32,f:u32)->u32{assert!(c<15);let clip=clip_index::Clip::from_kind(k).expect("invalid clip");let m=clip.meta_for(c as u8).expect("clip unavailable");assert!(d<m.dirs&&f<m.count);(k<<16)|(c<<12)|(d*m.count+f)}
fn save_commands(o:&mut impl Write,s:draw_sink::DrawSink){o.write_all(b"CCCMD001").unwrap();o.write_all(&(s.buf.len() as u32).to_le_bytes()).unwrap();for f in s.buf{o.write_all(&f.to_le_bytes()).unwrap()}o.write_all(&(s.images.len()as u32).to_le_bytes()).unwrap();for i in s.images{for n in [i.w as u32,i.h as u32,i.pixels.len()as u32]{o.write_all(&n.to_le_bytes()).unwrap()}for p in i.pixels{o.write_all(&p.to_le_bytes()).unwrap()}}}
#[cfg(not(windows))]fn main(){panic!("Windows/MSVC native backend required")}
#[cfg(windows)]fn main(){
 {let p=m2::embedded::embedded_pack().expect("embedded CatPack");clip_index::initialize_runtime(&p).expect("pack runtime index");}
 let a:Vec<String>=std::env::args().collect();
 if a.len()==6 && a[1]=="batch-crop"{
   let coat=a[2].parse::<u8>().unwrap();let scale=a[3].parse::<f64>().unwrap();assert!(coat<15 && scale>0. && scale<=4.64);
   let mut ids=clip_index::frame_ids(coat);match a[4].as_str(){"forward"=>{},"reverse"=>ids.reverse(),_=>panic!("bad batch order")}
   let mut session=render::RenderSession::new().unwrap();let mut out=BufWriter::new(std::fs::File::create(&a[5]).unwrap());
   out.write_all(b"CCBAT001").unwrap();out.write_all(&(ids.len() as u32).to_le_bytes()).unwrap();
   for id in ids {
      let frame=session.render(id,scale).expect("production native batch crop");
      let bytes=24+frame.pixels.len();assert!(frame.width>0 && frame.height>0 && frame.width<=1280 && frame.height<=1280);
      out.write_all(&id.to_le_bytes()).unwrap();out.write_all(&(bytes as u32).to_le_bytes()).unwrap();
      out.write_all(b"CCROP001").unwrap();for v in [frame.x as u32,frame.y as u32,frame.width,frame.height]{out.write_all(&v.to_le_bytes()).unwrap()}
      out.write_all(&frame.pixels).unwrap();
   }
   out.flush().unwrap();return
 }
 assert!(a.len()==8||a.len()==12);
 let mode=&a[1];let i=|n:usize|a[n].parse::<u32>().unwrap();let c=i(2);let id_target=id(c,i(3),i(4),i(5));let scale=a[6].parse::<f64>().unwrap();
 let mut o=BufWriter::new(std::fs::File::create(&a[7]).unwrap());let mut rig=rig_render::LiveRig::new();
 let smooth=if a.len()==12{
    let from=id(c,i(8),i(9),i(10));let alpha=a[11].parse::<f64>().unwrap();assert!((0. ..=1.).contains(&alpha));
    let mut prev=rig_render::LiveRig::gait_pose(from).expect("gaitPose source refused");
    let target=rig_render::LiveRig::gait_pose(id_target).expect("gaitPose target refused");
    clip_index::advance_gait_pose(&mut prev,&target,alpha);Some(prev)
 }else{None};
 if mode=="crop"{
   let mut session=render::RenderSession::new().unwrap();
   let frame=match smooth{Some(ref p)=>session.render_smoothed_gait(id_target,p,scale),None=>session.render(id_target,scale)}.expect("production native crop");
   o.write_all(b"CCROP001").unwrap();for v in [frame.x as u32,frame.y as u32,frame.width,frame.height]{o.write_all(&v.to_le_bytes()).unwrap()}o.write_all(&frame.pixels).unwrap();
 }else{
   let sink=match smooth{Some(ref p)=>rig.smoothed_command_buffer(id_target,p,scale),None=>rig.command_buffer(id_target,scale)}.expect("fresh command buffer");
   if mode=="commands"{save_commands(&mut o,sink)}else{
    assert_eq!(mode,"raw600");
    #[link(name="ole32")]extern "system"{fn CoInitializeEx(p:*mut core::ffi::c_void,d:u32)->i32;fn CoUninitialize();}
    struct Com;impl Drop for Com{fn drop(&mut self){unsafe{CoUninitialize();}}}let hr=unsafe{CoInitializeEx(core::ptr::null_mut(),2)};assert!(hr>=0,"COM init failed: {hr:x}");let _com=Com;
    let mut rr=d2d::D2dRenderer::new(600,600).unwrap();rr.render(&sink).unwrap();let pixels=rr.pixels();assert_eq!(pixels.len(),600*600*4);o.write_all(pixels).unwrap();
   }
 }
 o.flush().unwrap();
}
