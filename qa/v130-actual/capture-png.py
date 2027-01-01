#!/usr/bin/env python3
"""Lossless conversion of actual captured BGRA BMP to PNG; no drawing/mocking."""
import hashlib,json,pathlib as p,struct,sys,zlib
out=p.Path(sys.argv[1]);screens=out/'screens'
if not screens.is_dir(): raise SystemExit('No actual screenshot directory')
summary=json.loads((out/'summary.json').read_text(encoding='utf-8-sig'))
rows={p.Path(x['capture']['Path']).name:x['capture'] for x in summary['records'] if x.get('stage')=='native-capture' and x['capture']['Captured']}
def sha(b):return hashlib.sha256(b).hexdigest()
def png_chunk(tag,b):
 return struct.pack('>I',len(b))+tag+b+struct.pack('>I',zlib.crc32(tag+b)&0xffffffff)
index={}
for f in sorted(screens.glob('*.bmp')):
 b=f.read_bytes();assert b[:2]==b'BM'
 size,_,offset=struct.unpack_from('<III',b,2);hdr,w,neg_h,planes,bpp,compression=struct.unpack_from('<IiiHHI',b,14)
 assert size==len(b) and offset==54 and hdr==40 and w>0 and neg_h<0 and planes==1 and bpp==32 and compression==0
 h=-neg_h;raw=b[offset:];assert len(raw)==w*h*4 and all(raw[i]==255 for i in range(3,len(raw),4))
 r=rows.pop(f.name);assert (w,h)==(r['Width'],r['Height']) and sha(raw)==r['Sha256']
 scanlines=bytearray()
 for y in range(h):
  scanlines.append(0)
  row=raw[y*w*4:(y+1)*w*4]
  rgb=bytearray(w*3);rgb[0::3]=row[2::4];rgb[1::3]=row[1::4];rgb[2::3]=row[0::4];scanlines.extend(rgb)
 png=b'\x89PNG\r\n\x1a\n'+png_chunk(b'IHDR',struct.pack('>IIBBBBB',w,h,8,2,0,0,0))+png_chunk(b'IDAT',zlib.compress(scanlines,9))+png_chunk(b'IEND',b'')
 target=f.with_suffix('.png');target.write_bytes(png)
 index[target.name]={'capture_mode':r['Mode'],'width':w,'height':h,'window_dpi':r['Dpi'],'raw_bgra_sha256':sha(raw),'bmp_sha256':sha(b),'png_sha256':sha(png)}
assert not rows,rows
for label in ('0','1','2'):
 a,b=(screens/f'scroll-{label}-{kind}.bmp' for kind in ('live','clean'))
 if not a.exists() or not b.exists():continue
 x=a.read_bytes()[54:];y=b.read_bytes()[54:]
 diff=None
 if len(x)==len(y):diff=sum(x[i:i+4]!=y[i:i+4] for i in range(0,len(x),4))
 print(f'ACTUAL_APP_SCROLL_PIXEL_DIFFERENCES tab={label} different_pixels={diff} raw_foreground_only=true')
 index[f'scroll-{label}-comparison']={'different_pixels':diff,'raw_bytes_live':len(x),'raw_bytes_clean':len(y)}
(out/'screenshots-index.json').write_text(json.dumps(index,indent=2)+'\n',encoding='utf-8')
print(json.dumps(index,indent=2))
