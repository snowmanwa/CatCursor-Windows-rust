import pathlib as P,struct,json,math
def trace(p):
 b=p.read_bytes();assert b[:8]==b'CCDIAG01';pos=8
 def read(fmt):
  nonlocal pos
  val=struct.unpack_from('<'+fmt,b,pos);pos+=struct.calcsize('<'+fmt);return val
 ident,=read('I');scale,=read('d')
 n,=read('I');channels=read(str(n)+'Q')
 n,=read('I');commands=read(str(n)+'Q')
 return ident,scale,channels,commands,b[pos:]
def val(x):return struct.unpack('<d',struct.pack('<Q',x))[0]
args={1:0,2:0,3:2,4:1,5:2,6:6,7:0,8:2,9:2,10:4,11:6,12:0,13:6,14:3,15:5,16:5,17:1,18:6}
def op_at(row,i):
 pos=0;opnum=0
 while pos<len(row):
  op=int(val(row[pos]));size=args.get(op)
  if op==19:size=11+2*int(val(row[pos+11]))
  if op==20:size=13+2*int(val(row[pos+13]))
  if size is None:return {'unknown_op':op,'offset':pos}
  if pos<=i<=pos+size:return {'command_index':opnum,'opcode':op,'operand_index':i-pos-1,'command_offset':pos}
  pos+=size+1;opnum+=1
 return None
report=[]
for p in sorted(P.Path('x64').glob('trace-*.bin')):
 a=trace(p);b=trace(P.Path('arm64')/p.name);assert a[:2]==b[:2]
 def diffs(a,b):
  ret=[(j,x,y) for j,(x,y) in enumerate(zip(a,b)) if x!=y]
  result={'len_x64':len(a),'len_arm64':len(b),'different_count':len(ret)}
  if ret:
   j,x,y=ret[0];result.update({'first_offset':j,'x64':val(x),'arm64':val(y),'delta':val(y)-val(x),'x64_bits':f'{x:016x}','arm64_bits':f'{y:016x}','ulp':abs(x-y),'max_abs_delta':max(abs(val(x)-val(y)) for _,x,y in ret if math.isfinite(val(x)) and math.isfinite(val(y)))})
  return result
 c=diffs(a[2],b[2]);d=diffs(a[3],b[3]);d['first_command']=op_at(a[3],d['first_offset']) if 'first_offset' in d else None
 report.append({'id':a[0],'channels':c,'commands':d,'images_equal':a[4]==b[4]})
print(json.dumps(report,indent=2));P.Path('arm-float-diagnostic.json').write_text(json.dumps(report,indent=2))
