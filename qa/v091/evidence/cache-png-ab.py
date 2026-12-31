from pathlib import Path
import subprocess
p=Path("src/cache.rs")
s=p.read_text()
assert subprocess.check_output(["git","hash-object",str(p)],text=True).strip()=="c838e49d04f61602da643b818ea4422cdee17a95"
line=next(l for l in s.splitlines() if l.startswith("fn decode(data:&[u8],r:Record)"))
old=line.replace("fn decode(", "fn decode_tiny_skia(",1)
new=r'''// Only the canonical 8-bit RGBA encoding made by encode() uses this
// fast path. The exact prior decoder remains the fallback, including errors.
fn decode_rgba8_fast(data:&[u8],r:Record)->Option<Vec<u8>>{
 if data.get(24)!=Some(&8)||data.get(25)!=Some(&6){return None}
 let mut decoder=png::Decoder::new(data);
 decoder.set_transformations(png::Transformations::normalize_to_color8());
 let mut reader=decoder.read_info().ok()?;
 let expected=r.w as usize*r.h as usize*4;
 if reader.output_buffer_size()!=expected{return None}
 let mut bytes=vec![0u8;expected];
 let info=reader.next_frame(&mut bytes).ok()?;
 if info.width!=r.w||info.height!=r.h||info.bit_depth!=png::BitDepth::Eight||info.color_type!=png::ColorType::Rgba||info.buffer_size()!=expected{return None}
 // Exactly tiny-skia 0.11.4 color.rs::premultiply_u8, but combine swap
 // and premultiply in one pass; transparent and opaque shortcuts are exact.
 #[inline]fn premul(c:u8,a:u8)->u8{let v=u32::from(c)*u32::from(a)+128;((v+(v>>8))>>8)as u8}
 for p in bytes.chunks_exact_mut(4){let a=p[3];if a==255{p.swap(0,2)}else if a==0{p[0]=0;p[1]=0;p[2]=0}else{let b=premul(p[2],a);let g=premul(p[1],a);let r=premul(p[0],a);p.copy_from_slice(&[b,g,r,a]);}}
 Some(bytes)
}
fn decode(data:&[u8],r:Record)->Result<Frame,String>{
 if !valid_dims(r.w,r.h)||!png_size(data,r.w,r.h){return Err("invalid cached PNG".into())}
 if let Some(bgra)=decode_rgba8_fast(data,r){return Frame::from_pixels(r.w,r.h,r.x,r.y,bgra)}
 decode_tiny_skia(data,r)
}'''
assert s.count(line)==1
p.write_text(s.replace(line,old+"\n"+new))
c=Path("Cargo.toml")
s=c.read_text()
assert subprocess.check_output(["git","hash-object",str(c)],text=True).strip()=="2750cee4d295262c7e6a5b36767e88776e36e547"
c.write_text(s.replace('tiny-skia = "=0.11.4"','tiny-skia = "=0.11.4"\npng = "=0.17.16"',1))
with p.open("a") as f: f.write(r'''
#[cfg(test)] mod fast_png_cache_qa{
 use super::*;use std::{hint::black_box,time::Instant};
 fn fixture(w:u32,h:u32,pixels:&[u8],color:png::ColorType)->Vec<u8>{
  let mut bytes=Vec::new();{let mut e=png::Encoder::new(&mut bytes,w,h);e.set_color(color);e.set_depth(png::BitDepth::Eight);e.write_header().unwrap().write_image_data(pixels).unwrap();}bytes
 }
 fn record(w:u32,h:u32)->Record{Record{x:-22,y:-33,w,h,off:0,len:0}}
 fn eq(data:&[u8],r:Record){match(decode_tiny_skia(data,r),decode(data,r)){
  (Ok(a),Ok(b))=>{assert_eq!((a.width,a.height,a.x,a.y),(b.width,b.height,b.x,b.y));assert_eq!(a.pixels,b.pixels);}
  (Err(a),Err(b))=>assert_eq!(a,b),_=>panic!("decode acceptance mismatch"),}}
 #[test] fn fast_png_all_alphas_and_negative_cases(){
  let mut rgba=Vec::new();for a in 0u8..=255{for c in 0u8..=255{rgba.extend_from_slice(&[c,255-c,c.wrapping_add(37),a]);}}
  let p=fixture(256,256,&rgba,png::ColorType::Rgba);assert!(decode_rgba8_fast(&p,record(256,256)).is_some());eq(&p,record(256,256));
  for color in [png::ColorType::Grayscale,png::ColorType::GrayscaleAlpha,png::ColorType::Rgb]{let channels=match color{png::ColorType::Grayscale=>1,png::ColorType::GrayscaleAlpha=>2,_=>3};let raw=(0..32*19*channels).map(|i|i as u8).collect::<Vec<_>>();let q=fixture(32,19,&raw,color);assert!(decode_rgba8_fast(&q,record(32,19)).is_none());eq(&q,record(32,19));}
  eq(&p[..23],record(256,256));eq(&p[..p.len()/2],record(256,256));eq(&p,record(257,256));
  let mut broken=p.clone();let mid=broken.len()/2;broken[mid]^=128;eq(&broken,record(256,256));
 }
 #[test] fn fast_png_fixture_bench(){
   let Some(root)=std::env::var_os("CC_CACHE_AB_FIXTURES")else{eprintln!("SKIP fixture performance");return};
   let mut files=std::fs::read_dir(root).unwrap().map(|e|e.unwrap().path()).filter(|p|p.extension().and_then(|e|e.to_str())==Some("bgra")).collect::<Vec<_>>();files.sort();assert_eq!(files.len(),15);
   let mut cases=Vec::new();for f in files{let d=std::fs::read(&f).unwrap();assert_eq!(d.len(),600*600*4);let(mut x0,mut y0,mut x1,mut y1)=(600,600,0,0);for y in 0..600{for x in 0..600{if d[(y*600+x)*4+3]!=0{x0=x0.min(x);x1=x1.max(x+1);y0=y0.min(y);y1=y1.max(y+1);}}}assert!(x0<x1&&y0<y1);
    for step in [2,3,4]{let(w,h)=((x1-x0+step-1)/step,(y1-y0+step-1)/step);let mut p=Vec::with_capacity(w*h*4);for y in(y0..y1).step_by(step){for x in(x0..x1).step_by(step){p.extend_from_slice(&d[(y*600+x)*4..(y*600+x)*4+4]);}}let r=record(w as u32,h as u32);let frame=Frame::from_pixels(r.w,r.h,r.x,r.y,p).unwrap();let png=encode(&frame).unwrap();eq(&png,r);assert_eq!(decode(&png,r).unwrap().pixels,frame.pixels);cases.push((r,png));}
   }
   let run=|candidate:bool|{let t=Instant::now();let mut sum=0usize;for rep in 0..16{for i in 0..328{let(r,p)=&cases[(i*17+rep*7)%cases.len()];let f=if candidate{decode(p,*r)}else{decode_tiny_skia(p,*r)}.unwrap();sum+=black_box(f.pixels.len());black_box(f);}}(t.elapsed().as_secs_f64()*1000.0,sum)};
   let mut a=Vec::new();let mut b=Vec::new();let _=run(false);let _=run(true);for pair in 0..7{let(x,y)=if pair%2==0{(run(false),run(true))}else{let y=run(true);(run(false),y)};assert_eq!(x.1,y.1);println!("pair={} order={} tiny_skia_ms={:.6} direct_ms={:.6} checksum={}",pair+1,if pair%2==0{"AB"}else{"BA"},x.0,y.0,x.1);a.push(x.0);b.push(y.0);}
   a.sort_by(f64::total_cmp);b.sort_by(f64::total_cmp);println!("PNG decode + Frame build only; 45 representative fixtures, median ref_ms={:.6} cand_ms={:.6} normalized_wall_saved_ms_per_tick={:.9}",a[3],b[3],(a[3]-b[3])/(16.0*480.0));
 }
}
''')
