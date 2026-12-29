import argparse,collections,concurrent.futures,csv,hashlib,json,math,pathlib,struct,subprocess,time
P=argparse.ArgumentParser();P.add_argument('cpp');P.add_argument('rust');P.add_argument('out');a=P.parse_args()
CPP=str(pathlib.Path(a.cpp).resolve());RUST=str(pathlib.Path(a.rust).resolve());OUT=pathlib.Path(a.out);OUT.mkdir(parents=True,exist_ok=True)
SKINS=['black','orange','calico','golden','panda','maodie','dog','pug','dachshund','retriever','hamster','rabbit']
META=[('idle',16,6,4,True),('walk',16,24,.72,True),('run',16,20,.44,True),('sit',1,18,4,True),('loading',1,18,3.2,True),('lieDown',1,40,2.1,False),('sleep',1,36,3.6,True),('wake',1,26,2.8,False),('pawLeft',8,15,.42,False),('pawRight',8,15,.42,False),('pawBoth',8,18,.52,False),('spinFall',1,74,3.6,False),('purr360',1,56,2.6,False),('stretch',16,8,2.8,True),('meow',1,28,1.1,False),('roll',1,26,.64,True),('ball',1,32,0,True),('ballFlip',1,32,0,True)]
ORDER=[1,2,0,13,8,9,10,3,5,6,7,15,11,12,14]
J=[]
for c in range(12):
 for k in ORDER:
  _,dirs,n,*_=META[k]; ds=[0] if dirs==1 else [0,dirs//4,dirs//2,dirs-1]
  for d in dict.fromkeys(ds):
   for f in dict.fromkeys([math.floor(n*.13),math.floor(n*.53),n-1]):J.append(('golden108',c,k,d,f,1.0))
assert len(J)==1296
for c in range(12):
 for f in range(18):J.append(('loading-extension',c,4,0,f,1.0))
J.extend([('high-meow',0,14,0,16,1.8),('stretch-special',0,13,3,3,.58),('yarn-special',0,16,0,15,.39),('yarnflip-special',0,17,0,15,.39)])
assert len(J)==1516
sha=lambda b:hashlib.sha256(b).hexdigest()
def normalize(b,job):
 assert b[:8]==b'CCGOLD01' and struct.unpack_from('<IIIId',b,8)==job
 i=32;tags={}
 while True:
  n,=struct.unpack_from('<I',b,i);i+=4
  if not n:break
  tag=b[i:i+n].decode('ascii');i+=n;t,num=struct.unpack_from('<II',b,i);i+=8;size={1:8,2:4,3:4}[t]*num
  assert tag not in tags and i+size<=len(b);tags[tag]=(t,num,b[i:i+size]);i+=size
 assert i==len(b)
 t,n,cmd=tags['commands']; assert t==1
 t,m,img=tags['images'];assert t==1 and m==1;nim=int(struct.unpack('<d',img)[0]);parts=[b'CCCMD001',struct.pack('<I',n),cmd,struct.pack('<I',nim)]
 for q in range(nim):
  t,l,dim=tags[f'image.{q}.dimensions'];assert (t,l)==(1,2);w,h=map(int,struct.unpack('<dd',dim));t,z,pix=tags[f'image.{q}.pixels'];assert t==3 and w*h==z;parts.extend([struct.pack('<III',w,h,z),pix])
 effective=struct.unpack_from('<d',tags['grid'][2],48)[0] if 'grid' in tags else 2*job[4]
 return b''.join(parts),n,nim,effective
def first_diff(c,r):
 n,m=struct.unpack_from('<I',c,8)[0],struct.unpack_from('<I',r,8)[0]
 if n!=m:return f'command scalar count {n}/{m}'
 for i in range(n):
  o=12+i*8
  if c[o:o+8]!=r[o:o+8]:
   cv=struct.unpack_from("<d",c,o)[0];rv=struct.unpack_from("<d",r,o)[0]
   return f'command scalar[{i}] cpp={cv:.17g} rust={rv:.17g} delta={cv-rv:.17g}'
 off=next((i for i,(x,y) in enumerate(zip(c,r)) if x!=y),min(len(c),len(r)))
 return f'image/frame payload byte[{off}], lengths {len(c)}/{len(r)}'
def one(j):
 group,c,k,d,f,s=j;job=(c,k,d,f,s); args=list(map(str,job));n,h,img,effective=normalize(subprocess.check_output([CPP,*args]),job);r=subprocess.check_output([RUST,*args]);assert r[:8]==b'CCCMD001';name,dirs,count,secs,loop=META[k];t=f/(count if loop else count-1);yaw=0.0 if k>=16 else(-math.pi/4 if dirs==1 else math.tau*d/dirs);ok=n==r
 return dict(sample_id=f'{group}:{c:02}:{k:02}:{d:02}:{f:02}:s{s}',group=group,coat_index=c,skin=SKINS[c] if k<16 else 'shared-yarn',clip_kind=k,action=name,direction_index=d,direction_count=dirs,frame_index=f,frame_count=count,normalized_time=t,time_seconds=t*secs if secs else None,yaw_radians=yaw,yaw_degrees=math.degrees(yaw),api_scale=s,effective_draw_scale=effective,global_opacity=1.0,command_scalars=h,image_count=img,cpp_command_sha256=sha(n),rust_command_sha256=sha(r),match=ok,first_difference='' if ok else first_diff(n,r))
start=time.monotonic()
with concurrent.futures.ThreadPoolExecutor(max_workers=6) as pool:rows=list(pool.map(one,J))
assert len(rows)==len(J) and len({r['sample_id'] for r in rows})==len(rows)
with (OUT/'golden108.csv').open('w',newline='',encoding='utf-8') as f:w=csv.DictWriter(f,fieldnames=list(rows[0]));w.writeheader();w.writerows(rows)
summary=dict(reference='Upstream golden_regress.cjs 108 samples per skin; runtime C++/Rust both freshly generated CCCMD001',cpp_binary_sha256=sha(pathlib.Path(CPP).read_bytes()),rust_binary_sha256=sha(pathlib.Path(RUST).read_bytes()),counts=dict(collections.Counter(r['group'] for r in rows)),total=len(rows),matched=sum(r['match'] for r in rows),failures=[r for r in rows if not r['match']],seconds=time.monotonic()-start,rows=rows)
(OUT/'golden108.json').write_text(json.dumps(summary,ensure_ascii=False,indent=2),encoding='utf-8')
for p in [OUT/'golden108.csv',OUT/'golden108.json']:print(p,len(p.read_bytes()),sha(p.read_bytes()))
print('summary',summary['counts'],summary['matched'],summary['total'],'failures',len(summary['failures']));print('first failure',summary['failures'][:1]);assert not summary['failures']
