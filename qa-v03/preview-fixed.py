import struct,zlib,base64,pathlib,sys
p=pathlib.Path(sys.argv[1]);W,H=620,450
im=bytearray(bytes([246,241,232])*W*H)
for c in range(12):
 b=(p/f'coat-{c}.rust.bgra').read_bytes()
 assert len(b)==600*600*4
 # Crop original alpha to bounds, no interpolation.
 pts=[i for i in range(600*600) if b[4*i+3]]
 x0=min(i%600 for i in pts);x1=max(i%600 for i in pts)
 y0=min(i//600 for i in pts);y1=max(i//600 for i in pts)
 ox=c%4*155+77+x0-300;oy=c//4*150+116+y0-300
 for y in range(y0,y1+1):
  for x in range(x0,x1+1):
   px,py=ox+x-x0,oy+y-y0
   if not (0<=px<W and 0<=py<H):continue
   bb,g,r,a=b[4*(y*600+x):4*(y*600+x)+4];i=3*(py*W+px)
   for k,v in enumerate((r,g,bb)):im[i+k]=min(255,v+(im[i+k]*(255-a)+127)//255)
def chunk(k,d):return struct.pack('>I',len(d))+k+d+struct.pack('>I',zlib.crc32(k+d)&0xffffffff)
raw=b''.join(b'\0'+im[y*W*3:(y+1)*W*3] for y in range(H))
png=b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',W,H,8,2,0,0,0))+chunk(b'IDAT',zlib.compress(raw,9))+chunk(b'IEND',b'')
enc=base64.b64encode(png).decode();print('FIXED_PREVIEW_BYTES '+str(len(png)))
for i in range(0,len(enc),3000): print('FIXED_PREVIEW_B64 '+enc[i:i+3000])
