#![allow(dead_code,non_snake_case)]
//! v1.8.2 order-invariance proof. This does not use cached/precomputed frames:
//! each sample originates from a real LiveRig or native Direct2D RenderSession.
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
#[path="../src/m2/mod.rs"] mod m2;
#[path="../src/yarn_draw.rs"]mod yarn_draw;
#[path="../src/rig_render.rs"]mod rig_render;
#[cfg(windows)] #[path="../src/render.rs"]mod render;
#[cfg(windows)] #[path="../src/d2d.rs"]mod d2d;
use std::{sync::atomic::{AtomicUsize,Ordering},thread,time::Instant};
const K:[u32;64]=[
 0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,
 0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,
 0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,
 0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,
 0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,
 0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,
 0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,
 0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2];
struct Sha{h:[u32;8],block:[u8;64],used:usize,bytes:u64}
impl Sha{
 fn new()->Self{Self{h:[0x6a09e667,0xbb67ae85,0x3c6ef372,0xa54ff53a,0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19],block:[0;64],used:0,bytes:0}}
 fn compress(&mut self){
  let mut w=[0u32;64];for(i,c)in self.block.chunks_exact(4).enumerate(){w[i]=u32::from_be_bytes(c.try_into().unwrap());}
  for i in 16..64{let a=w[i-15];let b=w[i-2];let s0=a.rotate_right(7)^a.rotate_right(18)^(a>>3);let s1=b.rotate_right(17)^b.rotate_right(19)^(b>>10);w[i]=w[i-16].wrapping_add(s0).wrapping_add(w[i-7]).wrapping_add(s1);}
  let[mut a,mut b,mut c,mut d,mut e,mut f,mut g,mut h]=self.h;
  for i in 0..64{let s1=e.rotate_right(6)^e.rotate_right(11)^e.rotate_right(25);let ch=(e&f)^(!e&g);let t1=h.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);let s0=a.rotate_right(2)^a.rotate_right(13)^a.rotate_right(22);let maj=(a&b)^(a&c)^(b&c);let t2=s0.wrapping_add(maj);h=g;g=f;f=e;e=d.wrapping_add(t1);d=c;c=b;b=a;a=t1.wrapping_add(t2);}
  for(i,x)in[a,b,c,d,e,f,g,h].into_iter().enumerate(){self.h[i]=self.h[i].wrapping_add(x);}
 }
 fn update(&mut self,mut x:&[u8]){self.bytes+=x.len()as u64;while !x.is_empty(){let n=(64-self.used).min(x.len());self.block[self.used..self.used+n].copy_from_slice(&x[..n]);self.used+=n;x=&x[n..];if self.used==64{self.compress();self.used=0;}}}
 fn finish(mut self)->String{let bits=self.bytes*8;self.update(&[0x80]);while self.used!=56{self.update(&[0]);}self.update(&bits.to_be_bytes());let mut s=String::new();for h in self.h{use std::fmt::Write;write!(s,"{h:08x}").unwrap();}s}
}
fn sha(x:&[u8])->String{let mut s=Sha::new();s.update(x);s.finish()}

fn command_hash(rig:&mut rig_render::LiveRig,id:u32,scale:f64)->Result<String,String>{
 let s=rig.command_buffer(id,scale)?;
 let mut h=Sha::new();
 h.update(&(s.buf.len() as u64).to_le_bytes());
 for x in s.buf{h.update(&x.to_bits().to_le_bytes())}
 h.update(&(s.images.len() as u64).to_le_bytes());
 for im in s.images{h.update(&im.w.to_le_bytes());h.update(&im.h.to_le_bytes());h.update(&(im.pixels.len() as u64).to_le_bytes());for x in im.pixels{h.update(&x.to_le_bytes())}}
 Ok(h.finish())
}
#[cfg(windows)]
fn frame_hash(frame:&render::Frame)->String{
 let mut h=Sha::new();h.update(&frame.width.to_le_bytes());h.update(&frame.height.to_le_bytes());h.update(&frame.x.to_le_bytes());h.update(&frame.y.to_le_bytes());h.update(&frame.pixels);h.finish()
}
struct Context{rig:rig_render::LiveRig,#[cfg(windows)] session:Option<render::RenderSession>}
impl Context{
 fn new()->Self{Self{rig:rig_render::LiveRig::new(),#[cfg(windows)] session:None}}
 fn measure(&mut self,mode:&str,id:u32,scale:f64)->Result<String,String>{
  match mode{
   "--commands"=>command_hash(&mut self.rig,id,scale),
   #[cfg(windows)] "--pixels"=>{
      if self.session.is_none(){self.session=Some(render::RenderSession::new()?)}
      Ok(frame_hash(&self.session.as_mut().unwrap().render(id,scale)?))
   },
   #[cfg(windows)] "--fresh-pixels"=>Ok(frame_hash(&render::render(id,scale)?)),
   _=>Err("invalid mode; native pixels require Windows".into())
  }
 }
}
fn samples(coat:u8,full:bool)->Vec<u32>{
 let all=clip_index::frame_ids(coat);
 if full{return all;}
 let mut ids=Vec::new();
 // Cover first/middle/last frame of every distinct clip, and yaw endpoints.
 let mut i=0;
 while i<all.len(){
  let kind=all[i]>>16;
  let mut end=i+1;
  while end<all.len()&&(all[end]>>16)==kind{end+=1;}
  let n=end-i;
  for offset in [0,n/5,n/2,(4*n)/5,n-1]{ids.push(all[i+offset]);}
  i=end;
 }
 ids.sort_unstable();ids.dedup();ids
}
fn run()->Result<(),String>{
 let a:Vec<String>=std::env::args().collect();
 if a.len()!=5{return Err("usage: --commands|--pixels|--fresh-pixels coat scale full|sample".into());}
 let mode=a[1].as_str();let coat=a[2].parse::<u8>().map_err(|e|e.to_string())?;
 let scale=a[3].parse::<f64>().map_err(|e|e.to_string())?;
 let full=match a[4].as_str(){"full"=>true,"sample"=>false,_=>return Err("invalid sample mode".into())};
 if coat>=15||!scale.is_finite()||scale<=0.{return Err("invalid inputs".into());}
 assert_eq!(sha(b"abc"),"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
 let ids=samples(coat,full);if ids.is_empty(){return Err("empty frame set".into())}
 let start=Instant::now();let mut first=Context::new();
 let baseline:Vec<_>=ids.iter().map(|&id|first.measure(mode,id,scale)).collect::<Result<_,_>>()?;
 drop(first);
 let mut reverse=Context::new();
 for i in (0..ids.len()).rev(){let got=reverse.measure(mode,ids[i],scale)?;if got!=baseline[i]{return Err(format!("reverse mismatch id={:08x} forward={} reverse={got}",ids[i],baseline[i]));}}
 drop(reverse);
 // Permutation interleaves ends of the sequence, with dynamic atomic scheduling
 // and six independent D2D/rig contexts (not one shared renderer).
 let perm:Vec<usize>=(0..ids.len()).map(|i|if i%2==0{i/2}else{ids.len()-1-i/2}).collect();
 let next=AtomicUsize::new(0);
 let checks:Result<usize,String>=thread::scope(|scope|{
  let mut handles=Vec::new();
  for _ in 0..6.min(ids.len()){
   let (ids,baseline,perm,next)=(&ids,&baseline,&perm,&next);
   handles.push(scope.spawn(move||->Result<usize,String>{
    let mut ctx=Context::new();let mut count=0;
    loop{let pos=next.fetch_add(1,Ordering::Relaxed);if pos>=perm.len(){break}
     let i=perm[pos];let got=ctx.measure(mode,ids[i],scale)?;
     if got!=baseline[i]{return Err(format!("parallel mismatch id={:08x} forward={} parallel={got}",ids[i],baseline[i]));}
     count+=1;
    }
    Ok(count)
   }));
  }
  let mut count=0;for h in handles{count+=h.join().map_err(|_|"worker panicked".to_string())??;}Ok(count)
 });
 let count=checks?;assert_eq!(count,ids.len());
 println!("id,sha256");
 for (id,hash) in ids.iter().zip(&baseline){println!("{id:08x},{hash}")}
 eprintln!("PASS mode={mode} coat={coat} scale={scale} unique_ids={} forward/reverse/parallel comparisons={} workers=6 elapsed={:.3}s",ids.len(),2*ids.len(),start.elapsed().as_secs_f64());
 Ok(())
}
fn main(){{let asset=m2::embedded::embedded_pack().expect("embedded CatPack");clip_index::initialize_runtime(&asset).expect("pack runtime index");}if let Err(e)=run(){eprintln!("{e}");std::process::exit(1)}}
