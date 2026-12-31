from pathlib import Path
import subprocess
p=Path('src/render.rs')
s=p.read_text()
assert subprocess.check_output(['git','hash-object',str(p)],text=True).strip()=='af31616d2d0f5e96ed1883d0e9299a61f0446078'
a=s.index(' pub fn from_pixels(')
b=s.index('\n}\npub fn place',a)
old=s[a:b]
ref=' #[cfg(test)]\n'+old.replace('pub fn from_pixels(', 'fn from_pixels_reference(',1)
new=r''' pub fn from_pixels(width:u32,height:u32,x:i32,y:i32,pixels:Vec<u8>)->Result<Self,String>{
  if width==0||height==0||width>2048||height>2048||pixels.len()!=width as usize*height as usize*4{return Err("invalid frame dimensions".into())}
  let mut edge=Vec::new();let mut top=f32::INFINITY;
  let(w,h)=(width as usize,height as usize);let stride=w*4;
  // Each row lives within the validated dimensions. Validate colors while
  // walking the edge in original row-major order, preserving the first top.
  for (j,row) in pixels.chunks_exact(stride).enumerate(){
   let above=if j>0{&pixels[(j-1)*stride..j*stride]}else{&[]};
   let below=if j+1<h{&pixels[(j+1)*stride..(j+2)*stride]}else{&[]};
   for(i,p)in row.chunks_exact(4).enumerate(){
    let a=p[3];if (p[0]>a)|(p[1]>a)|(p[2]>a){return Err("non-premultiplied BGRA frame".into())}
    if a<16{continue}
    if top==f32::INFINITY{top=y as f32+j as f32;}
    let k=i*4+3;
    if i==0||j==0||i+1==w||j+1==h||row[k-4]<16||row[k+4]<16||above[k]<16||below[k]<16{
     edge.push((x as f32+i as f32+0.5,y as f32+j as f32+0.5));
    }
   }
  }
  Ok(Self{width,height,x,y,pixels,edge,top})
 }
'''
qa=r'''
#[cfg(test)] mod frame_cache_ab {
 use super::*;
 use std::{hint::black_box,time::Instant};
 fn eq(a:Result<Frame,String>,b:Result<Frame,String>){match(a,b){
   (Ok(a),Ok(b))=>{assert_eq!((a.width,a.height,a.x,a.y),(b.width,b.height,b.x,b.y));assert_eq!(a.pixels,b.pixels);assert_eq!(a.top.to_bits(),b.top.to_bits());assert_eq!(a.edge.len(),b.edge.len());for(a,b)in a.edge.iter().zip(&b.edge){assert_eq!((a.0.to_bits(),a.1.to_bits()),(b.0.to_bits(),b.1.to_bits()));}}
   (Err(a),Err(b))=>assert_eq!(a,b),_=>panic!("acceptance mismatch")}}
 #[test] fn frame_ab_exact_boundaries(){
   let mut seed=0x12345678u32;
   for(w,h)in[(0,0),(1,1),(1,99),(99,1),(2,2),(7,5),(65,63),(78,100),(2048,1),(2049,1)]{for mode in 0..6{
     let mut p=vec![0u8;w as usize*h as usize*4];for q in p.chunks_exact_mut(4){seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);let a=match mode{0=>0,1=>255,2=>15,3=>16,_=>(seed>>24)as u8};q.copy_from_slice(&[a/2,a/3,a,a]);}if mode==5&&!p.is_empty(){let n=p.len();p[n-4]=255;p[n-1]=0;}
     for (x,y) in [(-123,19),(0,0),(i32::MAX,i32::MIN)]{eq(Frame::from_pixels_reference(w,h,x,y,p.clone()),Frame::from_pixels(w,h,x,y,p.clone()));}
   }}
   eq(Frame::from_pixels_reference(1,1,0,0,vec![0;3]),Frame::from_pixels(1,1,0,0,vec![0;3]));
 }
 #[test] fn frame_ab_fixture_bench(){
   let Some(root)=std::env::var_os("CC_CACHE_AB_FIXTURES")else{eprintln!("SKIP fixture performance: set CC_CACHE_AB_FIXTURES");return};
   let mut files=std::fs::read_dir(root).unwrap().map(|e|e.unwrap().path()).filter(|p|p.extension().and_then(|e|e.to_str())==Some("bgra")).collect::<Vec<_>>();files.sort();assert_eq!(files.len(),15);
   let mut cases=Vec::new();for f in files{let d=std::fs::read(&f).unwrap();assert_eq!(d.len(),600*600*4);let(mut x0,mut y0,mut x1,mut y1)=(600,600,0,0);for y in 0..600{for x in 0..600{if d[(y*600+x)*4+3]!=0{x0=x0.min(x);x1=x1.max(x+1);y0=y0.min(y);y1=y1.max(y+1);}}}assert!(x0<x1&&y0<y1);
    for step in [2,3,4]{let(w,h)=((x1-x0+step-1)/step,(y1-y0+step-1)/step);let mut p=Vec::with_capacity(w*h*4);for y in(y0..y1).step_by(step){for x in(x0..x1).step_by(step){p.extend_from_slice(&d[(y*600+x)*4..(y*600+x)*4+4]);}}eq(Frame::from_pixels_reference(w as u32,h as u32,-22,-33,p.clone()),Frame::from_pixels(w as u32,h as u32,-22,-33,p.clone()));cases.push((w as u32,h as u32,p));}
   }
   // Exactly 328 constructors per simulated 480 ticks, repeated 32 times per round.
   // All output allocation/cloning included, no actual PNG/IO/desktop timing claim.
   let run=|candidate:bool|{let t=Instant::now();let mut sum=0usize;for rep in 0..32{for i in 0..328{let(w,h,p)=&cases[(i*17+rep*7)%cases.len()];let f=if candidate{Frame::from_pixels(*w,*h,-22,-33,p.clone())}else{Frame::from_pixels_reference(*w,*h,-22,-33,p.clone())}.unwrap();sum+=black_box(f.edge.len());black_box(f);}}(t.elapsed().as_secs_f64()*1000.0,sum)};
   let mut a=Vec::new();let mut b=Vec::new();let _=run(false);let _=run(true);for pair in 0..7{let(x,y)=if pair%2==0{(run(false),run(true))}else{let y=run(true);(run(false),y)};assert_eq!(x.1,y.1);println!("pair={} order={} reference_ms={:.6} candidate_ms={:.6} checksum={}",pair+1,if pair%2==0{"AB"}else{"BA"},x.0,y.0,x.1);a.push(x.0);b.push(y.0);}
   a.sort_by(f64::total_cmp);b.sort_by(f64::total_cmp);println!("frame-constructor only, 45 representative BGRA fixtures; median ref_ms={:.6} cand_ms={:.6} normalized_wall_saved_ms_per_tick={:.9}",a[3],b[3],(a[3]-b[3])/(32.0*480.0));
 }
}
'''
p.write_text(s[:a]+new+ref+s[b:]+qa)
