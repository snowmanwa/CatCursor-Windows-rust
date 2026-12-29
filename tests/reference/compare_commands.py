"""Compare real Rust command stream against original full C++ CCGOLD01; no PNG shortcuts."""
import sys,struct,subprocess,numpy as np
from pathlib import Path
def cpp(b):
 assert b[:8]==b'CCGOLD01';i=32;r={};
 while True:
  n,=struct.unpack_from('<I',b,i);i+=4
  if n==0:break
  tag=b[i:i+n].decode();i+=n;t,n=struct.unpack_from('<II',b,i);i+=8
  dtype={1:'<f8',2:'<f4',3:'<u4'}[t];v=np.frombuffer(b,dtype=dtype,count=n,offset=i);i+=v.nbytes;r[tag]=v
 assert i==len(b)
 return r
def rust(b):
 assert b[:8]==b'CCCMD001';i=8;n,=struct.unpack_from('<I',b,i);i+=4
 cmd=np.frombuffer(b,dtype='<f8',count=n,offset=i);i+=cmd.nbytes
 n,=struct.unpack_from('<I',b,i);i+=4;imgs=[]
 for _ in range(n):
  w,h,z=struct.unpack_from('<III',b,i);i+=12
  a=np.frombuffer(b,dtype='<u4',count=z,offset=i);i+=a.nbytes;imgs.append((w,h,a))
 assert i==len(b);return cmd,imgs
def commands(v):
 i=0
 while i<len(v):
  op=int(v[i]);i+=1
  n={1:0,2:0,3:2,4:1,5:2,6:6,7:0,8:2,9:2,10:4,11:6,12:0,13:6,14:3,15:5,16:5,17:1,18:6,19:11,20:11}[op]
  if op in (19,20):n+=2*int(v[i+10])
  yield op,v[i:i+n]
  i+=n
 assert i==len(v)
def compare(a,b):
 aa=list(commands(a));bb=list(commands(b))
 if len(aa)!=len(bb):return False,'command count '+str((len(aa),len(bb)))
 diff=0.
 for j,((oa,x),(ob,y)) in enumerate(zip(aa,bb)):
  if oa!=ob or len(x)!=len(y):return False,f'command {j} opcode/length {oa}/{ob} {len(x)}/{len(y)}'
  exact=[]
  if oa==13:exact=[5]
  elif oa==14:exact=[0,2]
  elif oa==15:exact=[0,3,4]
  elif oa==16:exact=[0]
  elif oa==17:exact=[0]
  elif oa==18:exact=[0]
  elif oa in (19,20):exact=[0,10]+list(range(12,len(x),2))
  if exact and not np.array_equal(x[exact],y[exact]):return False,f'command {j} opcode {oa} discrete fields differ'
  if len(x):diff=max(diff,float(np.max(np.abs(x-y))))
  if not np.allclose(x,y,rtol=1e-11,atol=1e-8):return False,f'command {j} opcode {oa} max abs {float(np.max(np.abs(x-y)))}'
 return True,f'maxabs {diff:.12g}, commands {len(aa)}'
def main():
 native,live=map(str,sys.argv[1:3]);args=sys.argv[3:]
 c=cpp(subprocess.check_output([native,*args]));r,imgs=rust(subprocess.check_output([live,*args]));ok,detail=compare(c['commands'],r)
 if not ok: print('FAIL',args,detail);return 1
 if len(imgs)!=int(c['images'][0]):print('FAIL images count');return 1
 for i,(w,h,p) in enumerate(imgs):
  if (w,h)!=tuple(c[f'image.{i}.dimensions']) or not np.array_equal(p,c[f'image.{i}.pixels']):
   print('FAIL image',i);return 1
 print('PASS',args,detail,'images',len(imgs));return 0
if __name__=='__main__':sys.exit(main())
