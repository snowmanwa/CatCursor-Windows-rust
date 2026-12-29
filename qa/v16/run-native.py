#!/usr/bin/env python3
"""Compare fresh MSVC upstream rig and actual Rust runtime, never replay Linux fixtures.
One report row for every manifest case, with strict command/image/crop/raw SHA-256 and exact first difference.
Python standard-library only. No external network or desktop input.
"""
import argparse, collections, concurrent.futures, csv, hashlib, json, math, pathlib, re, struct, subprocess, tempfile, time, shutil, sys
PIN='7b6ddb85e858127a4d8c4ff6a757fbfb3f559a1d'
OPS={1:('save',[]),2:('restore',[]),3:('translate',['x','y']),4:('rotate',['radians']),5:('scale',['x','y']),6:('transform',['a','b','c','d','e','f']),7:('beginPath',[]),8:('moveTo',['x','y']),9:('lineTo',['x','y']),10:('quadraticCurveTo',['cx','cy','x','y']),11:('bezierCurveTo',['c1x','c1y','c2x','c2y','x','y']),12:('closePath',[]),13:('arc',['x','y','r','a0','a1','ccw']),14:('fill',['argb','alpha','rule']),15:('stroke',['argb','alpha','lineWidth','cap','join']),16:('image',['index','x','y','w','h']),17:('clip',['evenodd']),18:('fillRect',['argb','alpha','x','y','w','h']),19:('fillRectLinear',['argb','alpha','x','y','w','h','x0','y0','x1','y1','stops']),20:('fillRectRadial',['argb','alpha','x','y','w','h','cx','cy','r0','r1','stops'])}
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
   if i+10>=len(v):raise ValueError('truncated gradient')
   z=v[i+10]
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
 if p.suffix.lower()=='.csv':
  with p.open(encoding='utf-8-sig',newline='') as f:rows=list(csv.DictReader(f))
 else:
  v=json.loads(p.read_text(encoding='utf-8-sig'));rows=v if isinstance(v,list) else v.get('rows',v.get('cases',v.get('samples')))
 if not isinstance(rows,list) or not rows:raise ValueError('empty case manifest')
 result=[]
 for i,r in enumerate(rows):
  def key(*ks):return next(r[k] for k in ks if k in r)
  case=dict(sample_id=str(r.get('sample_id',r.get('name',f'case{i:04}'))),group=str(r.get('group','case')),coat_index=int(key('coat_index','coat')),clip_kind=int(key('clip_kind','kind')),direction_index=int(key('direction_index','dir')),frame_index=int(key('frame_index','frame')),api_scale=float(key('api_scale','scale')))
  for k in ['skin','action','direction_count','frame_count','normalized_time','time_seconds','yaw_radians','yaw_degrees','effective_draw_scale','global_opacity']:
   if k in r:case[k]=r[k]
  for k in ['cpp_command_sha256','rust_command_sha256']:
   if k in r:case['prior_linux_'+k]=r[k]
  result.append(case)
 if len({r['sample_id'] for r in result})!=len(result):raise ValueError('duplicate sample_id')
 return result

def run_native(exe,mode,args,p,timeout):
 z=subprocess.run([exe,mode,*args,str(p)],capture_output=True,timeout=timeout)
 if z.returncode:raise RuntimeError(f'MSVC {mode} exit={z.returncode}: {z.stderr.decode(errors="replace")[-1500:]}')
 return p.read_bytes()

def run_rs_command(exe,args,timeout):
 z=subprocess.run([exe,*args],capture_output=True,timeout=timeout)
 if z.returncode:raise RuntimeError(f'Rust command exit={z.returncode}: {z.stderr.decode(errors="replace")[-1500:]}')
 return z.stdout

def run_rs_raster(exe,args,p,timeout):
 z=subprocess.run([exe,*args,str(p)],capture_output=True,timeout=timeout)
 if z.returncode:raise RuntimeError(f'Rust raster exit={z.returncode}: {z.stderr.decode(errors="replace")[-1500:]}')
 return p.read_bytes()

def main():
 ap=argparse.ArgumentParser(description=__doc__)
 ap.add_argument('--manifest',required=True,type=pathlib.Path);ap.add_argument('--native',required=True,type=pathlib.Path);ap.add_argument('--rust-command',required=True,type=pathlib.Path);ap.add_argument('--rust-crop',required=True,type=pathlib.Path);ap.add_argument('--rust-raw600',required=True,type=pathlib.Path);ap.add_argument('--out',required=True,type=pathlib.Path);ap.add_argument('--build-info',type=pathlib.Path,required=True);ap.add_argument('--jobs',type=int,default=2);ap.add_argument('--timeout',type=float,default=60);ap.add_argument('--start',type=int,default=0);ap.add_argument('--count',type=int,default=0);ap.add_argument('--expected-golden',type=int,default=1296);ap.add_argument('--keep-failures',type=int,default=12);ap.add_argument('--report-only',action='store_true',help='CI can upload report even when parity fails; report still explicitly marks failure')
 opt=ap.parse_args();rows=read_manifest(opt.manifest);n=collections.Counter(r['group'] for r in rows)
 if opt.expected_golden and n['golden108']!=opt.expected_golden:raise ValueError(f'fixed golden case count mismatch: {n["golden108"]}')
 if not(0<=opt.start<len(rows)) or opt.count<0 or not(1<=opt.jobs<=16) or not(1<=opt.timeout<=900) or opt.keep_failures<0:raise ValueError('bad shard or execution options')
 selected=rows[opt.start:opt.start+opt.count] if opt.count else rows[opt.start:];out=opt.out.resolve();out.mkdir(parents=True,exist_ok=True)
 paths={k:getattr(opt,k).resolve() for k in ['native','rust_command','rust_crop','rust_raw600']};build=json.loads(opt.build_info.read_text(encoding='utf-8-sig'))
 if build.get('upstream_commit')!=PIN or build.get('toolchain_arch')!='x64' or build.get('binary_sha256')!=file_sha(paths['native']):raise ValueError('original MSVC build provenance/hash invalid')
 flags=build.get('flags',[])
 if not all(f in flags for f in ['/O2','/std:c++17','/utf-8','/MT','/fp:precise']):raise ValueError('MSVC optimizer/compiler options missing')
 if sys.platform!='win32':raise RuntimeError('This comparison MUST execute native Windows/MSVC, not Linux or Wine fixture replay')
 failure_paths=[];start=time.monotonic()
 def one(job):
  idx,r=job;result=dict(r);cmd=[str(r[k]) for k in ['coat_index','clip_kind','direction_index','frame_index','api_scale']]
  with tempfile.TemporaryDirectory(prefix='catcursor-native-qa-') as work:
   w=pathlib.Path(work);native=str(paths['native'])
   try:
    a=run_native(native,'commands',cmd,w/'native.cccmd',opt.timeout);b=run_rs_command(str(paths['rust_command']),cmd,opt.timeout);(w/'rust.cccmd').write_bytes(b)
    ca,cb=read_command(a),read_command(b);result.update(native_command_sha256=sha(a),rust_command_sha256=sha(b),native_command_scalars=len(ca['v']),rust_command_scalars=len(cb['v']),native_command_count=len(ca['commands']),rust_command_count=len(cb['commands']),native_image_count=len(ca['images']),rust_image_count=len(cb['images']),command_match=a==b,first_command_difference=None if a==b else first_command_diff(ca,cb))
    if not result['command_match']:
     result.update(match=False,pixel_status='SKIPPED: command mismatch')
     return result
    a=run_native(native,'crop',cmd,w/'native.crop',opt.timeout);b=run_rs_raster(str(paths['rust_crop']),cmd,w/'rust.crop',opt.timeout);ac,apix=read_crop(a);bc,bpix=read_crop(b);result.update(native_crop_sha256=sha(a),rust_crop_sha256=sha(b),native_crop_pixels_sha256=sha(apix),rust_crop_pixels_sha256=sha(bpix),native_crop_xywh=ac,rust_crop_xywh=bc,crop_match=a==b,first_crop_difference=None if a==b else (dict(type='crop_geometry',native=ac,rust=bc) if ac!=bc else dict(type='crop_pixel',**pixel_diff(apix,bpix,ac[2]))))
    a=run_native(native,'raw600',cmd,w/'native.raw600',opt.timeout);b=run_rs_raster(str(paths['rust_raw600']),cmd,w/'rust.raw600',opt.timeout)
    if len(a)!=600*600*4 or len(b)!=600*600*4:raise ValueError('raw600 raster length invalid')
    result.update(native_raw600_pixel_sha256=sha(a),rust_raw600_pixel_sha256=sha(b),raw600_match=a==b,first_raw600_difference=None if a==b else pixel_diff(a,b,600))
    result['match']=all(result[k] for k in ['command_match','crop_match','raw600_match'])
    raw=out/'raw';raw.mkdir(exist_ok=True)
    base=f'{idx:04d}'
    (raw/(base+'.cpp.bgra')).write_bytes(a);(raw/(base+'.rust.bgra')).write_bytes(b)
   except Exception as e:result.update(match=False,error=f'{type(e).__name__}: {e}')
   return result
 # Only the first failed artifact cases are rerun separately after all rows are computed. This avoids
 # races/huge CI artifacts while retaining exact first-divergence hashes and coordinates for EVERY case.
 jobs=enumerate(selected,opt.start);results=[]
 with concurrent.futures.ThreadPoolExecutor(max_workers=opt.jobs) as pool:
  for r in pool.map(one,jobs):
   results.append(r)
   print('SAMPLE '+json.dumps(r,ensure_ascii=False,allow_nan=False),flush=True)
   if len(results)%25==0 or len(results)==len(selected):print(f'{len(results)}/{len(selected)} | command {sum(x.get("command_match",False) for x in results)} | crop {sum(x.get("crop_match",False) for x in results)} | raw600 {sum(x.get("raw600_match",False) for x in results)}',flush=True)
 failures=[r for r in results if not r['match']]
 for i,r in enumerate(failures[:opt.keep_failures]):
  p=out/'first-failures'/f'{i:03}_{re.sub(r"[^A-Za-z0-9_.-]","_",r["sample_id"])}';p.mkdir(parents=True,exist_ok=True);cmd=[str(r[k]) for k in ['coat_index','clip_kind','direction_index','frame_index','api_scale']]
  (p/'difference.json').write_text(json.dumps(r,ensure_ascii=False,indent=2),encoding='utf-8')
  try:
   for mode,ext in [('commands','cccmd'),('deep','ccg')]+([('crop','crop'),('raw600','raw600')] if r.get('command_match') else []):run_native(str(paths['native']),mode,cmd,p/f'native.{ext}',opt.timeout)
   (p/'rust.cccmd').write_bytes(run_rs_command(str(paths['rust_command']),cmd,opt.timeout))
   if r.get('command_match'):run_rs_raster(str(paths['rust_crop']),cmd,p/'rust.crop',opt.timeout);run_rs_raster(str(paths['rust_raw600']),cmd,p/'rust.raw600',opt.timeout)
  except Exception as e:(p/'artifact-error.txt').write_text(str(e),encoding='utf-8')
 report=dict(reference='Fresh original upstream x64 MSVC native command generation + independent upstream Direct2D raw600 and adaptive raster, versus actual fresh Rust runtime; strict equality, no replay',upstream_commit=PIN,manifest_sha256=file_sha(opt.manifest),manifest_total=len(rows),manifest_group_counts=dict(n),start=opt.start,selected=len(selected),total=len(results),matches=sum(x['match'] for x in results),command_matches=sum(x.get('command_match',False) for x in results),crop_matches=sum(x.get('crop_match',False) for x in results),raw600_matches=sum(x.get('raw600_match',False) for x in results),seconds=time.monotonic()-start,build=build,binaries={k:file_sha(p) for k,p in paths.items()},failures=len(failures),rows=results)
 (out/'report.json').write_text(json.dumps(report,ensure_ascii=False,indent=2,allow_nan=False),encoding='utf-8')
 fields=list(dict.fromkeys(k for r in results for k in r));with_csv=out/'report.csv'
 with with_csv.open('w',newline='',encoding='utf-8-sig') as f:
  w=csv.DictWriter(f,fieldnames=fields);w.writeheader();w.writerows({k:json.dumps(v,ensure_ascii=False) if isinstance(v,(tuple,list,dict)) else v for k,v in r.items()} for r in results)
 print(json.dumps({k:report[k] for k in ['total','matches','command_matches','crop_matches','raw600_matches','failures','seconds']},indent=2));print(f'report sha256 {file_sha(out/"report.json")}')
 return 0 if not failures or opt.report_only else 1
if __name__=='__main__':sys.exit(main())
