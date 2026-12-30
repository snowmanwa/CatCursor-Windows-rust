#!/usr/bin/env python3
"""Compare fresh MSVC upstream rig and actual Rust runtime, never replay Linux fixtures.
One report row for every manifest case, with strict command/image/crop/raw SHA-256 and exact first difference.
Python standard-library only. No external network or desktop input.
"""
import argparse, collections, concurrent.futures, csv, hashlib, json, math, pathlib, re, struct, subprocess, tempfile, time, shutil, sys
PIN='bd5ee05331306d9ee756cff795179d7a9453f1e2'
OPS={1:('save',[]),2:('restore',[]),3:('translate',['x','y']),4:('rotate',['radians']),5:('scale',['x','y']),6:('transform',['a','b','c','d','e','f']),7:('beginPath',[]),8:('moveTo',['x','y']),9:('lineTo',['x','y']),10:('quadraticCurveTo',['cx','cy','x','y']),11:('bezierCurveTo',['c1x','c1y','c2x','c2y','x','y']),12:('closePath',[]),13:('arc',['x','y','r','a0','a1','ccw']),14:('fill',['argb','alpha','rule']),15:('stroke',['argb','alpha','lineWidth','cap','join']),16:('image',['index','x','y','w','h']),17:('clip',['evenodd']),18:('fillRect',['argb','alpha','x','y','w','h']),19:('fillRectLinear',['argb','alpha','x','y','w','h','x0','y0','x1','y1','stops']),20:('fillRectRadial',['argb','alpha','x','y','w','h','ox','oy','ix','iy','r0','r1','stops'])}
def sha(b):return hashlib.sha256(b).hexdigest()
def file_sha(p):return sha(pathlib.Path(p).read_bytes())
def u32(b,p):return struct.unpack_from('<I',b,p)[0]
def read_command(b):
 if b[:8]!=b'CCCMD001' or len(b)<16:raise ValueError('invalid CCCMD001')
 n=u32(b,8);j=12+n*8
 if n>10_000_000 or j+4>len(b):raise ValueError('bad scalar count')
 raw=b[12:j];v=struct.unpack(f'<{n}d',raw);imgcount=u32(b,j);j+=4;imgs=[]
 if imgcount>2048:raise ValueError('bad image count')
 for _ in range(imgcount):
  w,h,n=struct.unpack_from('<III',b,j);j+=12
  if w<1 or h<1 or w>2048 or h>2048 or n!=w*h or j+n*4>len(b):raise ValueError('bad embedded image dimensions')
  imgs.append((w,h,b[j:j+n*4]));j+=n*4
 if j!=len(b):raise ValueError('command trailing bytes')
 cmds=[];i=0
 while i<len(v):
  start=i;op=v[i];i+=1
  if not math.isfinite(op) or op!=int(op) or int(op) not in OPS:raise ValueError(f'noncanonical opcode {op} at {start}')
  op=int(op);name,fields=OPS[op];fields=list(fields)
  if op in (19,20):
   stop_idx=len(fields)-1
   if i+stop_idx>=len(v):raise ValueError('truncated gradient')
   z=v[i+stop_idx]
   if not math.isfinite(z) or z!=int(z) or z<0 or z>65536:raise ValueError('bad stop count')
   for s in range(int(z)):fields.extend([f'stop[{s}].t',f'stop[{s}].argb'])
  end=i+len(fields)
  if end>len(v) or any(not math.isfinite(x) for x in v[i:end]):raise ValueError(f'bad arguments for {name}')
  cmds.append((op,start,end,fields));i=end
 return dict(raw=raw,v=v,commands=cmds,images=imgs)
def first_command_diff(a,b):
 for j,(c,r) in enumerate(zip(a['commands'],b['commands'])):
  co,cs,ce,cf=c;ro,rs,re,rf=r
  if co!=ro:return dict(type='opcode',command_index=j,native_opcode=OPS[co][0],rust_opcode=OPS[ro][0],native_scalar=cs,rust_scalar=rs)
  common=min(len(cf),len(rf))
  for f in range(common):
   x=cs+1+f;y=rs+1+f;nb=a['raw'][x*8:x*8+8];rb=b['raw'][y*8:y*8+8]
   if nb!=rb:
    nv,rv=a['v'][x],b['v'][y]
    return dict(type='field',command_index=j,opcode=OPS[co][0],field=cf[f],native_scalar=x,rust_scalar=y,native=nv,rust=rv,native_bits=nb.hex(),rust_bits=rb.hex(),absolute_difference=abs(nv-rv))
  if len(cf)!=len(rf):return dict(type='argument_count',command_index=j,opcode=OPS[co][0],native=len(cf),rust=len(rf))
 if len(a['commands'])!=len(b['commands']):return dict(type='command_count',first_unpaired=min(len(a['commands']),len(b['commands'])),native=len(a['commands']),rust=len(b['commands']))
 for i,(x,y) in enumerate(zip(a['images'],b['images'])):
  if x[:2]!=y[:2]:return dict(type='image_dimensions',image=i,native=x[:2],rust=y[:2])
  if x[2]!=y[2]:return dict(type='image_pixel',image=i,**pixel_diff(x[2],y[2],x[0]))
 if len(a['images'])!=len(b['images']):return dict(type='image_count',native=len(a['images']),rust=len(b['images']))
 return None

def pixel_diff(a,b,w):
 if len(a)!=len(b):return dict(native_bytes=len(a),rust_bytes=len(b))
 if a==b:return {}
 i=next(k for k in range(0,len(a),4) if a[k:k+4]!=b[k:k+4]);px=i//4
 return dict(first_x=px%w,first_y=px//w,native_bgra=list(a[i:i+4]),rust_bgra=list(b[i:i+4]),different_pixels=sum(a[k:k+4]!=b[k:k+4] for k in range(0,len(a),4)),max_channel_difference=max(abs(x-y) for x,y in zip(a,b)))

def read_crop(b):
 if len(b)<24 or b[:8]!=b'CCROP001':raise ValueError('invalid CCROP001')
 x,y,w,h=struct.unpack_from('<iiII',b,8)
 if not(1<=w<=1280 and 1<=h<=1280) or len(b)!=24+w*h*4:raise ValueError('bad crop dimensions')
 return (x,y,w,h),b[24:]


def read_manifest(p):
 with p.open(encoding='utf-8-sig',newline='') as f: rows=list(csv.DictReader(f))
 if not rows or len({r['sample_id'] for r in rows})!=len(rows):raise ValueError('bad manifest')
 for r in rows:
  for k in ['coat_index','clip_kind','direction_index','frame_index','direction_count','frame_count']:r[k]=int(r[k])
  if not(0<=r['coat_index']<15 and 0<=r['clip_kind']<68 and 0<=r['direction_index']<r['direction_count'] and 0<=r['frame_index']<r['frame_count']):raise ValueError(f'bad manifest row {r}')
 return rows

def run(exe,mode,r,p,timeout):
 args=[str(r[k]) for k in ['coat_index','clip_kind','direction_index','frame_index','api_scale']]
 if r['source_kind']!='':args+=['__SOURCE__',str(r['source_kind']),str(r['source_direction']),str(r['source_frame']),str(r['blend_alpha'])]
 if '__SOURCE__' in args:
  j=args.index('__SOURCE__');args=args[:j]+[str(p)]+args[j+1:]
 else:args.append(str(p))
 z=subprocess.run([str(exe),mode,*args],capture_output=True,timeout=timeout)
 if z.returncode:raise RuntimeError(f'{exe.name} {mode} exit={z.returncode}: {z.stderr.decode(errors="replace")[-2500:]}')
 return p.read_bytes()

def raw_scalar_difference(a,b):
 # Even old/malformed streams must yield a precise scalar offset, not a broad exception.
 try:
  n,m=u32(a,8),u32(b,8)
  for i in range(min(n,m)):
   x,y=a[12+i*8:20+i*8],b[12+i*8:20+i*8]
   if x!=y:
    xx,yy=struct.unpack('<d',x)[0],struct.unpack('<d',y)[0]
    return dict(native_scalar=i,rust_scalar=i,native=xx if math.isfinite(xx) else repr(xx),rust=yy if math.isfinite(yy) else repr(yy),native_bits=x.hex(),rust_bits=y.hex(),absolute_difference=abs(xx-yy) if math.isfinite(xx) and math.isfinite(yy) else None)
  return dict(native_scalars=n,rust_scalars=m,first_differing_byte=next((i for i,(x,y) in enumerate(zip(a,b)) if x!=y),min(len(a),len(b))))
 except (ValueError,struct.error):return dict(native_bytes=len(a),rust_bytes=len(b))

def png(path,b):
 # Display-only conversion for unassociated-alpha PNG. Keep .bgra raw byte-for-byte.
 import zlib,binascii
 if len(b)!=600*600*4:raise ValueError('bad preview raw bytes')
 def un(c,a):return min(255,(255*c+a//2)//a) if a else 0
 rgba=bytearray()
 for i in range(0,len(b),2400):
  rgba.append(0)
  for k in range(i,i+2400,4):
   blue,g,r,a=b[k:k+4];rgba.extend((un(r,a),un(g,a),un(blue,a),a))
 def chunk(ty,body):return struct.pack('>I',len(body))+ty+body+struct.pack('>I',binascii.crc32(ty+body)&0xffffffff)
 path.write_bytes(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',600,600,8,6,0,0,0))+chunk(b'IDAT',zlib.compress(rgba,9))+chunk(b'IEND',b''))

def main():
 ap=argparse.ArgumentParser(description=__doc__)
 ap.add_argument('--manifest',required=True,type=pathlib.Path);ap.add_argument('--native',required=True,type=pathlib.Path)
 ap.add_argument('--rust',type=pathlib.Path);ap.add_argument('--native-only',action='store_true');ap.add_argument('--out',required=True,type=pathlib.Path);ap.add_argument('--build-info',required=True,type=pathlib.Path)
 ap.add_argument('--start',type=int,default=0);ap.add_argument('--count',type=int,default=0);ap.add_argument('--jobs',type=int,default=2);ap.add_argument('--timeout',type=float,default=60)
 ap.add_argument('--smoke',action='store_true',help='reference bring-up: preview 15, early one of every group, rest and transitions per eligible coat (not full acceptance)')
 ap.add_argument('--keep-failures',type=int,default=12)
 opt=ap.parse_args()
 if opt.native_only==bool(opt.rust):raise ValueError('choose either native reference-only or actual Rust comparison')
 if sys.platform!='win32':raise RuntimeError('Native Windows/MSVC required; Linux fixture replay is forbidden')
 rows=read_manifest(opt.manifest);groups=collections.Counter(r['group'] for r in rows)
 if groups['golden108']!=15*108 or groups['loading-extension']!=15*18 or groups['preview']!=15:raise ValueError('required manifest groups incomplete')
 if not(0<=opt.start<len(rows)) or opt.count<0 or not(1<=opt.jobs<=16):raise ValueError('invalid shard')
 native=opt.native.resolve();rust=opt.rust.resolve() if opt.rust else None;out=opt.out.resolve();out.mkdir(parents=True,exist_ok=True)
 build=json.loads(opt.build_info.read_text(encoding='utf-8-sig'))
 if build.get('upstream_commit')!=PIN or build.get('toolchain_arch')!='x64' or build.get('binary_sha256')!=file_sha(native):raise ValueError('original MSVC provenance/hash invalid')
 if not all(f in build.get('flags',[]) for f in ['/O2','/std:c++17','/utf-8','/MT','/fp:precise']):raise ValueError('wrong native build flags')
 selected=list(enumerate(rows))[opt.start:opt.start+opt.count] if opt.count else list(enumerate(rows))[opt.start:]
 if opt.smoke:
  seen=set()
  chosen=[]
  for idx,r in selected:
   key=(r['coat_index'],r['group'])
   if r['group']=='preview' or key not in seen:
    chosen.append((idx,r));seen.add(key)
  selected=chosen
 if not selected:raise ValueError('empty shard')
 start=time.monotonic()
 def save_preview(r,who,b):
  d=out/'previews';d.mkdir(exist_ok=True)
  name=f"{r['coat_index']:02}-{r['skin']}.{who}"
  (d/(name+'.bgra')).write_bytes(b);png(d/(name+'.png'),b)
 def one(item):
  idx,row=item;result={**row,'manifest_index':idx}
  with tempfile.TemporaryDirectory(prefix='catcursor-v18-qa-') as work:
   w=pathlib.Path(work)
   try:
    a=run(native,'commands',row,w/'native.cccmd',opt.timeout)
    ca=read_command(a);result.update(native_command_sha256=sha(a),native_command_scalars=len(ca['v']),native_command_count=len(ca['commands']),native_image_count=len(ca['images']))
    if rust:
     b=run(rust,'commands',row,w/'rust.cccmd',opt.timeout)
     result.update(rust_command_sha256=sha(b),command_match=a==b)
     try:
      cb=read_command(b);result.update(rust_command_scalars=len(cb['v']),rust_command_count=len(cb['commands']),rust_image_count=len(cb['images']),first_command_difference=None if a==b else first_command_diff(ca,cb))
     except ValueError as e:result.update(command_match=False,first_command_difference=dict(type='malformed_new_opcode_format',error=str(e),**raw_scalar_difference(a,b)))
     if not result['command_match'] and row['group']!='preview':
      result.update(match=False,pixel_status='NOT RUN: command mismatch');return result
    # Native-only reference renders prove all original frames; comparisons
    # proceed to pixels only after equal commands, except explicit previews.
    # Preview captures are evidence, not a bypass of the command gate.
    a=run(native,'crop',row,w/'native.crop',opt.timeout);ac,apix=read_crop(a)
    result.update(native_crop_sha256=sha(a),native_crop_pixels_sha256=sha(apix),native_crop_xywh=ac)
    if rust:
     b=run(rust,'crop',row,w/'rust.crop',opt.timeout);bc,bpix=read_crop(b)
     result.update(rust_crop_sha256=sha(b),rust_crop_pixels_sha256=sha(bpix),rust_crop_xywh=bc,crop_match=a==b,first_crop_difference=None if a==b else (dict(type='crop_geometry',native=ac,rust=bc) if ac!=bc else dict(type='crop_pixel',**pixel_diff(apix,bpix,ac[2]))))
    a=run(native,'raw600',row,w/'native.raw600',opt.timeout)
    if len(a)!=600*600*4:raise ValueError('native raw600 length invalid')
    result.update(native_raw600_pixel_sha256=sha(a))
    if row['group']=='preview':save_preview(row,'cpp',a)
    if rust:
     b=run(rust,'raw600',row,w/'rust.raw600',opt.timeout)
     if len(b)!=600*600*4:raise ValueError('Rust raw600 length invalid')
     result.update(rust_raw600_pixel_sha256=sha(b),raw600_match=a==b,first_raw600_difference=None if a==b else pixel_diff(a,b,600))
     if row['group']=='preview':save_preview(row,'rust',b)
     result['match']=all(result.get(k,False) for k in ['command_match','crop_match','raw600_match'])
    else:result.update(match=None,pixel_status='Native reference only; no Rust comparison',reference_generated=True)
   except Exception as e:result.update(match=False,error=f'{type(e).__name__}: {e}')
   return result
 results=[]
 with concurrent.futures.ThreadPoolExecutor(max_workers=opt.jobs) as pool:
  for r in pool.map(one,selected):
   results.append(r);print('SAMPLE '+json.dumps(r,ensure_ascii=False,allow_nan=False),flush=True)
   if len(results)%25==0 or len(results)==len(selected):print(f"{len(results)}/{len(selected)} reference errors {sum('error' in r for r in results)} | strict matches {sum(r.get('match') is True for r in results)}",flush=True)
 failures=[r for r in results if r.get('match') is False]
 for i,r in enumerate(failures[:opt.keep_failures]):
  d=out/'first-failures'/f"{i:03}-{r['manifest_index']:04}";d.mkdir(parents=True,exist_ok=True)
  (d/'difference.json').write_text(json.dumps(r,indent=2,ensure_ascii=False),encoding='utf-8')
  try:
   for mode,ext in [('commands','cccmd')]+([('raw600','bgra'),('crop','crop')] if r.get('command_match') else []):
    run(native,mode,r,d/('native.'+ext),opt.timeout)
    if rust:run(rust,mode,r,d/('rust.'+ext),opt.timeout)
  except Exception as e:(d/'artifact-error.txt').write_text(str(e),encoding='utf-8')
 report=dict(reference='Original pinned production C++ SpriteSupply + Direct2D, MSVC x64; actual separate Rust renderer, no replay',upstream_commit=PIN,manifest_sha256=file_sha(opt.manifest),manifest_total=len(rows),manifest_group_counts=dict(groups),start=opt.start,selected=len(selected),smoke=opt.smoke,native_only=opt.native_only,total=len(results),matches=sum(r.get('match') is True for r in results),reference_generated=sum(r.get('reference_generated',False) for r in results),command_matches=sum(r.get('command_match',False) for r in results),crop_matches=sum(r.get('crop_match',False) for r in results),raw600_matches=sum(r.get('raw600_match',False) for r in results),failures=len(failures),seconds=time.monotonic()-start,build=build,binaries={'native':file_sha(native),**({'rust':file_sha(rust)} if rust else {})},rows=results)
 (out/'report.json').write_text(json.dumps(report,ensure_ascii=False,indent=2,allow_nan=False),encoding='utf-8')
 fields=list(dict.fromkeys(k for r in results for k in r))
 with (out/'report.csv').open('w',newline='',encoding='utf-8-sig') as f:
  w=csv.DictWriter(f,fieldnames=fields);w.writeheader();w.writerows({k:json.dumps(v,ensure_ascii=False) if isinstance(v,(tuple,list,dict)) else v for k,v in r.items()} for r in results)
 print(json.dumps({k:report[k] for k in ['manifest_total','manifest_group_counts','total','native_only','smoke','matches','reference_generated','command_matches','crop_matches','raw600_matches','failures','seconds']},indent=2));print(f'report sha256 {file_sha(out/"report.json")}')
 return 1 if failures else 0
if __name__=='__main__':sys.exit(main())
