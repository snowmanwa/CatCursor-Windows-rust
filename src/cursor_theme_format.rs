//! Strict CUR and RIFF ACON encoding for the original cursor artwork.
//!
//! Source raster is top-down premultiplied 0xAARRGGBB; file XOR DIB is
//! bottom-up straight BGRA. The 1bpp AND plane remains valid for older
//! consumers: transparent pixels are set, every other bit and padding clear.
//! These validators only accept our bounded canonical subset; they do not
//! attempt to import third-party CUR/ANI files.
//!
//! References: Microsoft's 1994 Multimedia Data Standards Update, ACON
//! (RIFFNEW.pdf pp.9-10); Win32 About Cursors, Resource File Formats and
//! Creating an Alpha Blended Cursor. No platform handles or filesystem I/O
//! here. A consumer may load an owned handle with LoadImageW + LR_LOADFROMFILE.

use crate::cursor_theme_art::{hotspot,rasterize};
// The art module owns the sparse legacy ordinal allowlist. An unsupported
// role is never generated as a theme cursor, even if its ordinal is small.
pub use crate::cursor_theme_art::{ROLE_COUNT,SUPPORTED_ROLES,is_supported_role,is_animated,ANIMATION_FRAMES};
pub const DEFAULT_JIF_RATE:u32=8;
const MAX_IMAGES:usize=8;
const MIN_SIZE:i32=16;
const MAX_SIZE:i32=256;
const MAX_JIF:u32=60;
const DIB_HEADER:usize=40;
const ENTRY_BYTES:usize=16;
const DIR_HEADER:usize=6;
// A maximum of 8 256px-or-smaller images and 8 frame chunks. The
// caps are deliberately independent of attacker-controlled lengths.
const MAX_CUR:usize=MAX_IMAGES*(DIB_HEADER+256*256*4+32*256+ENTRY_BYTES)+DIR_HEADER;
const MAX_ANI:usize=ANIMATION_FRAMES*(MAX_CUR+9)+128;
const ANI_HEADER:usize=36;

fn err(s:&str)->String{s.to_owned()}
fn checked_sizes(sizes:&[i32])->Result<Vec<i32>,String>{
    if sizes.is_empty()||sizes.len()>MAX_IMAGES{return Err(err("cursor image count out of range"))}
    let mut v=sizes.to_vec();
    if v.iter().any(|&n|!(MIN_SIZE..=MAX_SIZE).contains(&n)){return Err(err("cursor size out of range"))}
    v.sort_unstable();
    if v.windows(2).any(|w|w[0]==w[1]){return Err(err("duplicate cursor size"))}
    Ok(v)
}
fn layout(n:usize)->Result<(usize,usize,usize),String>{
    if !(MIN_SIZE as usize..=MAX_SIZE as usize).contains(&n){return Err(err("cursor size out of range"))}
    let xor=n.checked_mul(n).and_then(|v|v.checked_mul(4)).ok_or_else(||err("cursor XOR overflow"))?;
    let stride=((n+31)/32)*4;
    let mask=stride.checked_mul(n).ok_or_else(||err("cursor mask overflow"))?;
    let total=DIB_HEADER.checked_add(xor).and_then(|v|v.checked_add(mask)).ok_or_else(||err("cursor image overflow"))?;
    Ok((xor,stride,total))
}
fn put16(out:&mut[u8],at:usize,v:u16){out[at..at+2].copy_from_slice(&v.to_le_bytes());}
fn put32(out:&mut[u8],at:usize,v:u32){out[at..at+4].copy_from_slice(&v.to_le_bytes());}
fn read16(b:&[u8],at:usize)->Result<u16,String>{
    let r=b.get(at..at.checked_add(2).ok_or_else(||err("cursor offset overflow"))?).ok_or_else(||err("truncated cursor word"))?;
    Ok(u16::from_le_bytes([r[0],r[1]]))
}
fn read32(b:&[u8],at:usize)->Result<u32,String>{
    let r=b.get(at..at.checked_add(4).ok_or_else(||err("cursor offset overflow"))?).ok_or_else(||err("truncated cursor dword"))?;
    Ok(u32::from_le_bytes([r[0],r[1],r[2],r[3]]))
}
fn as_u32(n:usize)->Result<u32,String>{u32::try_from(n).map_err(|_|err("cursor value exceeds u32"))}
fn as_usize(n:u32)->Result<usize,String>{usize::try_from(n).map_err(|_|err("cursor value exceeds usize"))}
fn dim_byte(n:usize)->u8{if n==256{0}else{n as u8}}
fn read_dim(n:u8)->usize{if n==0{256}else{usize::from(n)}}
fn straight_channel(v:u8,a:u8)->u8{
    if a==0{0}else{((u32::from(v)*255+u32::from(a)/2)/u32::from(a)) as u8}
}
fn straight_pixel(p:u32)->Result<[u8;4],String>{
    let [b,g,r,a]=p.to_le_bytes();
    if b>a||g>a||r>a{return Err(err("non-premultiplied raster channel"))}
    Ok([straight_channel(b,a),straight_channel(g,a),straight_channel(r,a),a])
}

fn encode_cur_with<F,H>(sizes:&[i32],mut draw:F,mut spot:H)->Result<Vec<u8>,String>
where F:FnMut(i32,&mut[u32])->Result<(),String>, H:FnMut(i32)->(u32,u32) {
    let sizes=checked_sizes(sizes)?;
    let header=DIR_HEADER+ENTRY_BYTES*sizes.len();
    let mut total=header;
    for &n in &sizes{
        total=total.checked_add(layout(n as usize)?.2).ok_or_else(||err("cursor file overflow"))?;
    }
    if total>MAX_CUR{return Err(err("cursor file too large"))}
    let mut out=vec![0u8;total];
    put16(&mut out,2,2);put16(&mut out,4,sizes.len() as u16);
    let mut pixels=Vec::<u32>::new();
    let mut at=header;
    for (index,&size) in sizes.iter().enumerate(){
        let n=size as usize;
        let (xor,stride,image_size)=layout(n)?;
        let (hx,hy)=spot(size);
        if hx>=n as u32||hy>=n as u32{return Err(err("cursor hotspot out of bounds"))}
        pixels.resize(n*n,0);pixels.fill(0);
        draw(size,&mut pixels)?;
        let e=DIR_HEADER+index*ENTRY_BYTES;
        out[e]=dim_byte(n);out[e+1]=dim_byte(n);
        put16(&mut out,e+4,hx as u16);put16(&mut out,e+6,hy as u16);
        put32(&mut out,e+8,as_u32(image_size)?);put32(&mut out,e+12,as_u32(at)?);

        put32(&mut out,at,40);put32(&mut out,at+4,n as u32);
        // The DIB's signed positive height counts both XOR and AND planes.
        put32(&mut out,at+8,(2*n) as u32);put16(&mut out,at+12,1);put16(&mut out,at+14,32);
        // BI_RGB image size and other optional metadata remain zero.
        let xor_start=at+DIB_HEADER;
        let mask_start=xor_start+xor;
        let mut visible=false;
        for row in 0..n {
            let file_y=n-1-row;
            for x in 0..n{
                let bgra=straight_pixel(pixels[row*n+x])?;
                let dst=xor_start+(file_y*n+x)*4;
                out[dst..dst+4].copy_from_slice(&bgra);
                if bgra[3]==0{out[mask_start+file_y*stride+x/8]|=0x80>>(x%8);}else{visible=true;}
            }
        }
        if !visible{return Err(err("empty cursor raster"))}
        at+=image_size;
    }
    debug_assert_eq!(at,out.len());
    Ok(out)
}
fn encode_cur_frame(role:usize,sizes:&[i32],frame:usize)->Result<Vec<u8>,String>{
    if !is_supported_role(role){return Err(err("unsupported cursor theme role"))}
    if sizes.len()!=1{return Err(err("theme cursor requires one effective native size"))}
    if frame>=ANIMATION_FRAMES{return Err(err("invalid cursor frame"))}
    encode_cur_with(sizes,|n,p|rasterize(role,n,frame,p),|n|hotspot(role,n))
}
/// Canonical frame zero CUR. For an unavailable animation this is the explicit
/// static fallback, without changing the role's artwork or hotspot.
pub fn encode_cur(role:usize,sizes:&[i32])->Result<Vec<u8>,String>{
    let data=encode_cur_frame(role,sizes,0)?;
    validate_cur(&data)?;
    Ok(data)
}

#[derive(Clone,Copy,Debug,Eq,PartialEq)]
struct ImageMeta{size:u16,x:u16,y:u16}
fn cur_meta(data:&[u8])->Result<Vec<ImageMeta>,String>{
    if data.len()<DIR_HEADER||data.len()>MAX_CUR{return Err(err("invalid CUR length"))}
    if read16(data,0)?!=0||read16(data,2)?!=2{return Err(err("invalid CUR signature"))}
    let count=usize::from(read16(data,4)?);
    if count==0||count>MAX_IMAGES{return Err(err("invalid CUR image count"))}
    let mut at=DIR_HEADER+ENTRY_BYTES*count;
    if at>data.len(){return Err(err("truncated CUR directory"))}
    let mut result=Vec::<ImageMeta>::with_capacity(count);
    for i in 0..count{
        let e=DIR_HEADER+i*ENTRY_BYTES;
        let n=read_dim(data[e]);
        if read_dim(data[e+1])!=n||data[e+2]!=0||data[e+3]!=0{return Err(err("invalid CUR dimensions or reserved fields"))}
        if result.last().is_some_and(|m|usize::from(m.size)>=n){return Err(err("unsorted or duplicate CUR image"))}
        let (xor,stride,expected)=layout(n)?;
        let hx=read16(data,e+4)?;let hy=read16(data,e+6)?;
        if usize::from(hx)>=n||usize::from(hy)>=n{return Err(err("CUR hotspot outside image"))}
        let len=as_usize(read32(data,e+8)?)?;
        let offset=as_usize(read32(data,e+12)?)?;
        if offset!=at||len!=expected{return Err(err("CUR image offset or length mismatch"))}
        let end=at.checked_add(len).ok_or_else(||err("CUR image overflow"))?;
        let img=data.get(at..end).ok_or_else(||err("truncated CUR image"))?;
        if read32(img,0)?!=40||read32(img,4)?!=n as u32||read32(img,8)?!=(2*n) as u32||
            read16(img,12)?!=1||read16(img,14)?!=32||read32(img,16)?!=0||
            img[20..DIB_HEADER].iter().any(|&b|b!=0){return Err(err("invalid CUR DIB header"))}
        let mask=DIB_HEADER+xor;
        let mut visible=false;
        for y in 0..n{
            for x in 0..n{
                let j=DIB_HEADER+(y*n+x)*4;
                let a=img[j+3];
                let bit=(img[mask+y*stride+x/8]>>(7-x%8))&1;
                if (a==0)!=(bit==1){return Err(err("CUR AND mask disagrees with alpha"))}
                if a==0&&img[j..j+3].iter().any(|&b|b!=0){return Err(err("dirty transparent CUR pixel"))}
                visible|=a!=0;
            }
            for x in n..stride*8{
                if (img[mask+y*stride+x/8]>>(7-x%8))&1!=0{return Err(err("nonzero CUR mask padding"))}
            }
        }
        if !visible{return Err(err("empty CUR image"))}
        result.push(ImageMeta{size:n as u16,x:hx,y:hy});
        at=end;
    }
    if at!=data.len(){return Err(err("trailing CUR bytes"))}
    Ok(result)
}
pub fn validate_cur(data:&[u8])->Result<(),String>{cur_meta(data).map(|_|())}

fn append_chunk(out:&mut Vec<u8>,id:&[u8;4],payload:&[u8])->Result<(),String>{
    let added=8usize.checked_add(payload.len()).and_then(|n|n.checked_add(payload.len()&1)).ok_or_else(||err("RIFF chunk overflow"))?;
    if out.len().checked_add(added).is_none_or(|n|n>MAX_ANI){return Err(err("ANI too large"))}
    out.extend_from_slice(id);out.extend_from_slice(&as_u32(payload.len())?.to_le_bytes());
    out.extend_from_slice(payload);
    if payload.len()&1!=0{out.push(0);}
    Ok(())
}
/// ACON with exactly eight complete single-image CURs.
/// Windows native ANI loading rejected a valid combined seven-image variant
/// (~1.12 MB). Generate exactly one effective size per handle to avoid that
/// compatibility boundary. Static fallback uses the same size and hotspot.
/// The cFrames/cSteps
/// match; a common jiffy rate and natural order need neither rate nor seq.
pub fn encode_ani(role:usize,sizes:&[i32],jif_rate:u32)->Result<Vec<u8>,String>{
    if !is_supported_role(role)||!is_animated(role){return Err(err("role has no ANI artwork"))}
    if sizes.len()!=1{return Err(err("theme ANI requires one effective native size"))}
    if !(1..=MAX_JIF).contains(&jif_rate){return Err(err("ANI jiffy rate out of range"))}
    let sizes=checked_sizes(sizes)?;
    let mut size=DIR_HEADER+ENTRY_BYTES*sizes.len();
    for &n in &sizes{size=size.checked_add(layout(n as usize)?.2).ok_or_else(||err("ANI frame overflow"))?;}
    let total=12+8+ANI_HEADER+8+4+ANIMATION_FRAMES*(8+size+(size&1));
    if total>MAX_ANI{return Err(err("ANI too large"))}

    let mut out=Vec::with_capacity(total);
    out.extend_from_slice(b"RIFF");out.extend_from_slice(&[0;4]);out.extend_from_slice(b"ACON");
    let mut ani=[0u8;ANI_HEADER];
    put32(&mut ani,0,ANI_HEADER as u32);put32(&mut ani,4,ANIMATION_FRAMES as u32);
    put32(&mut ani,8,ANIMATION_FRAMES as u32);
    put32(&mut ani,28,jif_rate);put32(&mut ani,32,1); // AF_ICON
    append_chunk(&mut out,b"anih",&ani)?;
    // Reserve the LIST header and emit each frame directly into the final
    // buffer; no simultaneous second copy of the complete animation.
    let list=out.len();out.extend_from_slice(b"LIST\0\0\0\0fram");
    for frame in 0..ANIMATION_FRAMES {
        let cur=encode_cur_frame(role,&sizes,frame)?;
        append_chunk(&mut out,b"icon",&cur)?;
    }
    let list_len=out.len()-list-8;
    put32(&mut out,list+4,as_u32(list_len)?);
    if list_len&1!=0{out.push(0);}
    let riff_len=as_u32(out.len()-8)?;
    put32(&mut out,4,riff_len);
    if out.len()!=total{return Err(err("ANI size accounting mismatch"))}
    validate_ani(&out)?;
    Ok(out)
}
fn take_chunk<'a>(data:&'a[u8],at:&mut usize,tag:&[u8;4])->Result<&'a[u8],String>{
    let pos=*at;
    let start=pos.checked_add(8).ok_or_else(||err("RIFF offset overflow"))?;
    if start>data.len()||data.get(pos..pos+4)!=Some(tag.as_slice()){return Err(err("unexpected RIFF chunk"))}
    let n=as_usize(read32(data,pos+4)?)?;
    let end=start.checked_add(n).ok_or_else(||err("RIFF chunk length overflow"))?;
    let next=end.checked_add(n&1).ok_or_else(||err("RIFF pad overflow"))?;
    if next>data.len(){return Err(err("truncated RIFF chunk"))}
    if n&1!=0&&data[end]!=0{return Err(err("nonzero RIFF padding"))}
    *at=next;
    Ok(&data[start..end])
}
pub fn validate_ani(data:&[u8])->Result<(),String>{
    if data.len()<12||data.len()>MAX_ANI||data.get(0..4)!=Some(b"RIFF")||data.get(8..12)!=Some(b"ACON"){
        return Err(err("invalid ANI container"))
    }
    if as_usize(read32(data,4)?)?!=data.len()-8{return Err(err("ANI RIFF length mismatch"))}
    let mut at=12;
    let header=take_chunk(data,&mut at,b"anih")?;
    if header.len()!=ANI_HEADER||read32(header,0)?!=ANI_HEADER as u32||
        read32(header,4)?!=ANIMATION_FRAMES as u32||read32(header,8)?!=ANIMATION_FRAMES as u32||
        header[12..28].iter().any(|&v|v!=0)||read32(header,32)?!=1||
        !(1..=MAX_JIF).contains(&read32(header,28)?){return Err(err("invalid ANIHEADER"))}
    let list=take_chunk(data,&mut at,b"LIST")?;
    if at!=data.len()||list.get(0..4)!=Some(b"fram"){return Err(err("invalid ANI frame list"))}
    let mut offset=4;let mut first=None::<Vec<ImageMeta>>;let mut frame_zero=None::<&[u8]>;
    let mut changed=false;
    for _ in 0..ANIMATION_FRAMES{
        let cur=take_chunk(list,&mut offset,b"icon")?;
        let meta=cur_meta(cur)?;
        if meta.len()!=1{return Err(err("ANI frame requires one native image"))}
        if let Some(expected)=first.as_ref(){
            if &meta!=expected{return Err(err("ANI frame dimensions or hotspot changed"))}
        }else{first=Some(meta);}
        if let Some(zero)=frame_zero{changed|=cur!=zero;}else{frame_zero=Some(cur);}
    }
    if offset!=list.len(){return Err(err("extra ANI frame data"))}
    if !changed{return Err(err("ANI frames contain no animation"))}
    Ok(())
}

#[cfg(test)]
mod tests{
    use super::*;
    fn synthetic(n:i32,p:&mut[u32])->Result<(),String>{
        let n=n as usize;
        p[0]=0xff_12_34_56;
        p[1]=0x80_80_00_00; // straight red=255, half alpha.
        p[n*(n-1)+(n-1)]=0xff_11_22_33;
        Ok(())
    }
    #[test]
    fn cur_real_bottom_up_alpha_mask_and_odd_stride(){
        let b=encode_cur_with(&[17],synthetic,|_|(2,7)).unwrap();
        validate_cur(&b).unwrap();
        let at=22;
        assert_eq!(read16(&b,2).unwrap(),2);assert_eq!(read16(&b,4).unwrap(),1);
        assert_eq!(read16(&b,10).unwrap(),2);assert_eq!(read16(&b,12).unwrap(),7);
        assert_eq!(read32(&b,at+8).unwrap(),34);
        let xor=at+40;let stride=4;let mask=xor+17*17*4;
        assert_eq!(&b[xor+16*4..xor+17*4],&[0x33,0x22,0x11,255]); // bottom right
        assert_eq!(&b[xor+16*17*4..xor+16*17*4+4],&[0x56,0x34,0x12,255]);
        assert_eq!(&b[xor+(16*17+1)*4..xor+(16*17+2)*4],&[0,0,255,128]);
        assert_eq!(&b[mask+16*stride..mask+17*stride],&[0x3f,0xff,0x80,0]);
        assert_eq!(&b[mask..mask+stride],&[0xff,0xff,0,0]);
    }
    #[test]
    fn all_legal_premultiplied_bytes_round_trip(){
        for a in 0u16..=255{
            for v in 0..=a{
                let q=straight_channel(v as u8,a as u8);
                // No color loss is introduced by converting integer-premul
                // input to straight alpha and compositing back with rounding.
                assert_eq!((u16::from(q)*a+127)/255,v);
            }
        }
    }
    #[test]
    fn canonical_multi_image_sizes_hotspots_and_256_sentinel(){
        let b=encode_cur_with(&[256,32,48,17],synthetic,|n|(n as u32-1,7)).unwrap();
        assert_eq!(cur_meta(&b).unwrap(),vec![
            ImageMeta{size:17,x:16,y:7},ImageMeta{size:32,x:31,y:7},
            ImageMeta{size:48,x:47,y:7},ImageMeta{size:256,x:255,y:7}]);
        assert_eq!(b[6+3*16],0);assert_eq!(b[7+3*16],0);
        for bad in [&[][..],&[15][..],&[257][..],&[32,32][..],&[16,17,18,19,20,21,22,23,24][..]]{
            assert!(encode_cur_with(bad,synthetic,|_|(1,1)).is_err());
        }
        assert!(encode_cur_with(&[32],synthetic,|_|(32,0)).is_err());
        assert!(encode_cur_with(&[32],|_,p|{p[0]=0x01_02_00_00;Ok(())},|_|(0,0)).is_err());
        assert!(encode_cur_with(&[32],|_,_|Ok(()),|_|(0,0)).is_err());
    }
    #[test]
    fn malformed_files_rejected_without_unbounded_reads(){
        let b=encode_cur_with(&[17,48],synthetic,|_|(1,1)).unwrap();
        for end in [0,4,6,21,b.len()-1]{assert!(validate_cur(&b[..end]).is_err())}
        for (at,v) in [(2,0),(4,0xff),(10,17),(14,0xff),(18,0),(38,0x7f)]{
            // Every targeted mutation changes count, type, hotspot, size,
            // offset or data fields in the canonical directory.
            let mut q=b.clone();q[at]=v;assert_ne!(q,b);assert!(validate_cur(&q).is_err(),"CUR mutation {at}");
        }
        let mut q=b.clone();q.push(0);assert!(validate_cur(&q).is_err());
        let mut q=b.clone();let at=read32(&b,18).unwrap()as usize+40+17*17*4;
        q[at]^=0x80;assert!(validate_cur(&q).is_err());
        let mut q=b.clone();q[at+3]|=1;assert!(validate_cur(&q).is_err());
        for bad_role in [5,7,8,9,10,11,12,13,14,15,16,17,usize::MAX]{assert!(encode_cur(bad_role,&[32]).is_err());}
        for bad_role in [0,1,4,5,6,7,8,9,10,11,12,13,14,15,16,17,usize::MAX]{assert!(encode_ani(bad_role,&[32],8).is_err());}
        for bad_jif in [0,61,u32::MAX]{assert!(encode_ani(2,&[32],bad_jif).is_err());}
    }
    #[test]
    fn actual_role_files_and_animation_validation(){
        assert_eq!(ROLE_COUNT,6);
        assert_eq!(SUPPORTED_ROLES,[0,1,2,3,4,6]);
        for role in SUPPORTED_ROLES{
            for n in [16,24,32,48,64,96,128,256]{
                let b=encode_cur(role,&[n]).unwrap();
                validate_cur(&b).unwrap();
                let meta=cur_meta(&b).unwrap();
                assert_eq!(meta.len(),1);
                let m=meta[0];let (x,y)=hotspot(role,n);assert_eq!((i32::from(m.size),u32::from(m.x),u32::from(m.y)),(n,x,y));
                if is_animated(role){validate_ani(&encode_ani(role,&[n],DEFAULT_JIF_RATE).unwrap()).unwrap();}
            }
            assert!(encode_cur(role,&[32,48]).is_err());
            let b=encode_cur(role,&[32]).unwrap();
            if is_animated(role){
                assert!(encode_ani(role,&[32,48],DEFAULT_JIF_RATE).is_err());
                let a=encode_ani(role,&[32],DEFAULT_JIF_RATE).unwrap();
                validate_ani(&a).unwrap();
                for n in [0,8,12,20,a.len()-1]{assert!(validate_ani(&a[..n]).is_err());}
                for (at,value) in [(4,0),(16,0xff),(20,0),(24,7),(28,7),(32,1),(48,0),(52,0),(56,0)]{
                    let mut q=a.clone();q[at]=value;
                    if q!=a{assert!(validate_ani(&q).is_err(),"ANI mutation {at}");}
                }
                let mut q=a.clone();q.extend_from_slice(b"junk");assert!(validate_ani(&q).is_err());
                let mut pos=12;let _=take_chunk(&a,&mut pos,b"anih").unwrap();
                let list_base=pos+8;
                let list=take_chunk(&a,&mut pos,b"LIST").unwrap();
                let mut k=4;
                let zero=take_chunk(list,&mut k,b"icon").unwrap();
                let mut same=a.clone();
                // Obtain frame payload offsets relative to the file without
                // unsafe pointers, then replace the other seven with frame zero.
                for _ in 1..ANIMATION_FRAMES{
                    let frame_start=k+8;let cur=take_chunk(list,&mut k,b"icon").unwrap();
                    assert_eq!(cur.len(),zero.len());
                    same[list_base+frame_start..list_base+frame_start+cur.len()].copy_from_slice(zero);
                }
                assert!(validate_ani(&same).is_err(),"identical ANI frames must not pass");
                println!("role={role} ANI bytes={} CUR bytes={}",a.len(),b.len());
            }else{println!("role={role} CUR bytes={}",b.len());}
        }
    }
}
