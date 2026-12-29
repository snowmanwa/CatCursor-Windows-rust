#!/usr/bin/env python3
"""Compare fresh native_truth deep and live_deep CCGOLD01 payloads field-by-field."""
import argparse,hashlib,json,math,pathlib,struct,sys

def load(p):
 b=p.read_bytes();assert b[:8]==b'CCGOLD01';ident=struct.unpack_from('<IIIId',b,8);i=32;fields={}
 while True:
  n=struct.unpack_from('<I',b,i)[0];i+=4
  if n==0:break
  assert 0<n<=128
  tag=b[i:i+n].decode();i+=n;t,z=struct.unpack_from('<II',b,i);i+=8;size={1:8,2:4,3:4}[t];assert tag not in fields and i+size*z<=len(b)
  fields[tag]=(t,z,b[i:i+size*z]);i+=size*z
 assert i==len(b);return ident,fields

def label(tag,index,fields):
 if tag=='grid':return ['surface_count','grid_width','grid_height','grid_step','grid_x','grid_y','effective_scale'][index]
 if tag=='skeleton':
  n=['root','pelvis','spine','chest','neck','mid','neckCtl','back','head','hx','hy','hz'];labels=[f'{a}.{q}' for a in n for q in 'xyz']+['up','sl','chestAt','tailR0','tailR1','tailN']
  d=fields[tag][2];tail_n=int(struct.unpack_from('<d',d,41*8)[0]);labels += [f'tail[{j}].{q}' for j in range(tail_n+1) for q in 'xyz'];labels += [f'{a}.{b}.{q}' for a in ['earL','earR'] for b in ['base','tip'] for q in 'xyz']
  for n in ['legFL','legFR','legBL','legBR']:labels += [f'{n}.{b}.{q}' for b in ['hip','knee','paw','foot','toe','dir','floor'] for q in 'xyz']+[f'{n}.side',f'{n}.front']
  labels += ['F.'+n for n in ['lift','kx','sq','cy','sy','cp','sp','cr','sr','px','py','pz','pivotY']];return labels[index] if index<len(labels) else f'skeleton[{index}]'
 if tag=='surface.segs':return f'seg[{index//4}].'+['part','a','b','rim'][index%4]
 if tag.startswith('sdf.') and 'grid' in fields:
  width=int(struct.unpack_from('<d',fields['grid'][2],8)[0]);return f'{tag}[row={index//width},col={index%width}]' if width else f'{tag}[{index}]'
 if tag=='surface.projected':
  scale=struct.unpack_from('<d',fields['grid'][2],48)[0];n=48 if scale>3 else 24;g=index//3;return f'surface[{g//n}].projection[{(g%n)*(1 if scale>3 else 2)}].' + 'xyz'[index%3]
 if tag=='pose.raw':return f'original pose channel[{index}]'
 return f'{tag}[{index}]'

def compare(p,q):
 ia,a=load(p);ib,b=load(q);assert ia==ib,'sample IDs or scale differ';result=dict(case=ia,native_sha256=hashlib.sha256(p.read_bytes()).hexdigest(),rust_sha256=hashlib.sha256(q.read_bytes()).hexdigest(),fields=[])
 for tag in list(a)+[k for k in b if k not in a]:
  if tag=='pose.hooked' and tag not in b:continue # only legacy diagnostic fixture has an extra synthetic evaluation, never compare it
  x=a.get(tag);y=b.get(tag)
  if x is None or y is None:r=dict(field=tag,match=False,reason='missing',native=x is not None,rust=y is not None)
  elif x[:2]!=y[:2]:r=dict(field=tag,match=False,reason='shape',native=x[:2],rust=y[:2])
  else:
   t,n,nb=x;rb=y[2];r=dict(field=tag,match=nb==rb,values=n,native_sha256=hashlib.sha256(nb).hexdigest(),rust_sha256=hashlib.sha256(rb).hexdigest())
   if nb!=rb:
    fmt={1:'d',2:'f',3:'I'}[t];stride={1:8,2:4,3:4}[t];i=next(i for i in range(n) if nb[i*stride:(i+1)*stride]!=rb[i*stride:(i+1)*stride]);nv=struct.unpack_from('<'+fmt,nb,i*stride)[0];rv=struct.unpack_from('<'+fmt,rb,i*stride)[0];r.update(index=i,label=label(tag,i,a),native=nv if math.isfinite(nv) else repr(nv),rust=rv if math.isfinite(rv) else repr(rv),native_bits=nb[i*stride:(i+1)*stride].hex(),rust_bits=rb[i*stride:(i+1)*stride].hex(),absolute_difference=abs(nv-rv) if math.isfinite(nv) and math.isfinite(rv) else None)
  result['fields'].append(r)
 result['match']=all(r['match'] for r in result['fields']);result['first_difference']=next((r for r in result['fields'] if not r['match']),None);result['first_geometry_difference']=next((r for r in result['fields'] if not r['match'] and r['field'] not in ['commands','images'] and not r['field'].startswith('image.')),None);result['sdf_all_match']=all(r['match'] for r in result['fields'] if r['field'].startswith('sdf.'));return result
if __name__=='__main__':
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('native',type=pathlib.Path);p.add_argument('rust',type=pathlib.Path);p.add_argument('--out',type=pathlib.Path);o=p.parse_args();r=compare(o.native,o.rust);s=json.dumps(r,indent=2,ensure_ascii=False,allow_nan=False);print(s);o.out and o.out.write_text(s,encoding='utf-8');sys.exit(0 if r['match'] else 1)
