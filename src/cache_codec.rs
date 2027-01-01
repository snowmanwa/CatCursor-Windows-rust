//! Windows Compression API buffer-mode XPRESS Huffman over exact premultiplied BGRA.
//! Handles are owned by one cache worker. Never trust decompressor-reported sizes.
const MAX_RAW:usize=1024*1024; // demand-mode record limit; larger live frames remain realtime
const MAX_ENCODED:usize=MAX_RAW+64*1024;
#[cfg(windows)]
mod native{
 use super::{MAX_RAW,MAX_ENCODED};
 use std::{ffi::c_void,ptr::{null,null_mut}};
 type Handle=*mut c_void;
 const ALGORITHM:u32=4; // COMPRESS_ALGORITHM_XPRESS_HUFF, buffer mode
 #[link(name="cabinet")]
 extern "system"{
  fn CreateCompressor(algorithm:u32,alloc:*const c_void,handle:*mut Handle)->i32;
  fn CreateDecompressor(algorithm:u32,alloc:*const c_void,handle:*mut Handle)->i32;
  fn Compress(handle:Handle,input:*const c_void,input_size:usize,output:*mut c_void,output_size:usize,actual:*mut usize)->i32;
  fn Decompress(handle:Handle,input:*const c_void,input_size:usize,output:*mut c_void,output_size:usize,actual:*mut usize)->i32;
  fn CloseCompressor(handle:Handle)->i32;
  fn CloseDecompressor(handle:Handle)->i32;
 }
 pub(crate) struct Xpress{compressor:Handle,decompressor:Handle}
 impl Xpress{
  pub(crate) fn new()->Result<Self,String>{
   let mut c=null_mut();let mut d=null_mut();
   if unsafe{CreateCompressor(ALGORITHM,null(),&mut c)}==0||c.is_null(){return Err("XPRESS Huffman compressor unavailable".into())}
   if unsafe{CreateDecompressor(ALGORITHM,null(),&mut d)}==0||d.is_null(){unsafe{CloseCompressor(c);};return Err("XPRESS Huffman decompressor unavailable".into())}
   Ok(Self{compressor:c,decompressor:d})
  }
  pub(crate) fn encode(&mut self,raw:&[u8])->Result<Vec<u8>,String>{
   if raw.is_empty()||raw.len()>MAX_RAW{return Err("XPRESS raw size bound".into())}
   // First attempt with bounded ample output (buffer-mode may grow on noise).
   // No allocation uses a size reported by an untrusted compressed stream.
   let cap=raw.len().checked_add(64*1024).ok_or("XPRESS output bound")?.min(MAX_ENCODED);
   let mut out=Vec::<u8>::with_capacity(cap);let mut actual=0usize;
   let ok=unsafe{Compress(self.compressor,raw.as_ptr().cast(),raw.len(),out.as_mut_ptr().cast(),cap,&mut actual)};
   if ok==0||actual==0||actual>cap{return Err("XPRESS compress failed or exceeded bound".into())}
   unsafe{out.set_len(actual)};Ok(out)
  }
  pub(crate) fn decode(&mut self,encoded:&[u8],raw_size:usize)->Result<Vec<u8>,String>{
   if raw_size==0||raw_size>MAX_RAW||encoded.is_empty()||encoded.len()>MAX_ENCODED{return Err("XPRESS size bound".into())}
   let mut out=Vec::<u8>::with_capacity(raw_size);let mut actual=0usize;
   let ok=unsafe{Decompress(self.decompressor,encoded.as_ptr().cast(),encoded.len(),out.as_mut_ptr().cast(),raw_size,&mut actual)};
   if ok==0||actual!=raw_size{return Err("XPRESS decompression failed or wrong raw length".into())}
   unsafe{out.set_len(actual)};Ok(out)
  }
 }
 impl Drop for Xpress{fn drop(&mut self){unsafe{CloseDecompressor(self.decompressor);CloseCompressor(self.compressor);}}}
}
#[cfg(windows)] pub(super) use native::Xpress;
#[cfg(not(windows))]
pub(crate) struct Xpress;
#[cfg(not(windows))]impl Xpress{
 pub(crate) fn new()->Result<Self,String>{Err("XPRESS unavailable outside Windows".into())}
 pub(crate) fn encode(&mut self,_:&[u8])->Result<Vec<u8>,String>{Err("XPRESS unavailable".into())}
 pub(crate) fn decode(&mut self,_:&[u8],_:usize)->Result<Vec<u8>,String>{Err("XPRESS unavailable".into())}
}
pub(super) const DEMAND_RAW_MAX:usize=MAX_RAW;
pub(super) const DEMAND_ENCODED_MAX:usize=MAX_ENCODED;
