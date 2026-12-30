#!/usr/bin/env python3
"""Independent actual production native/Rust crop equality, full ordered frame sets."""
import argparse,csv,hashlib,json,pathlib,struct,subprocess,sys,tempfile
import runpy
helpers=runpy.run_path(str(pathlib.Path(__file__).with_name("run-native.py")))
read_crop,pixel_diff=helpers["read_crop"],helpers["pixel_diff"]

p=argparse.ArgumentParser();p.add_argument("--native",required=True,type=pathlib.Path);p.add_argument("--rust",required=True,type=pathlib.Path);p.add_argument("--out",required=True,type=pathlib.Path);p.add_argument("--scale",required=True);p.add_argument("--coat",default="11");p.add_argument("--metadata",required=True,type=pathlib.Path)
a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
if sys.platform!="win32":raise RuntimeError("Native Windows only")
def read_exact(f,n):
 b=f.read(n)
 if len(b)!=n:raise ValueError("truncated batch")
 return b
def parse_batch(path):
 rows={}
 with path.open("rb") as f:
  if read_exact(f,8)!=b"CCBAT001":raise ValueError("wrong BATCH magic")
  n,=struct.unpack("<I",read_exact(f,4))
  if n!=1698:raise ValueError(f"expected 1698 rabbit IDs, found {n}")
  order=[]
  for _ in range(n):
   idx,size=struct.unpack("<II",read_exact(f,8))
   if idx in rows or size<28 or size>24+1280*1280*4:raise ValueError("invalid batch record")
   off=f.tell();raw=read_exact(f,size);xywh,pixels=read_crop(raw)
   rows[idx]={"xywh":xywh,"crop_sha256":hashlib.sha256(raw).hexdigest(),"pixels_sha256":hashlib.sha256(pixels).hexdigest(),"offset":off,"size":size};order.append(idx)
  if f.read(1):raise ValueError("unexpected trailing data")
 return rows,order
def all_expected():
 with a.metadata.open(newline="",encoding="utf-8-sig") as f:
  rows=list(csv.DictReader(f))
 ids=[]
 for k in range(16):
  r=next(x for x in rows if int(x["coat_index"])==int(a.coat) and int(x["clip_kind"])==k)
  ids.extend((k<<16)|(int(a.coat)<<12)|i for i in range(int(r["direction_count"])*int(r["frame_count"])))
 for f in range(32):ids.extend([(16<<16)|f,(17<<16)|f])
 assert len(ids)==1698 and len(set(ids))==1698
 return ids
# Each of the four paths traverses one independently constructed production
# session; no per-frame process resets, preview/cached-image replay, or tolerance.
records={};orders={};paths={}
for who,exe in [("cpp",a.native),("rust",a.rust)]:
 for order in ["forward","reverse"]:
  name=f"{who}_{order}";path=a.out/(name+".bin")
  subprocess.run([str(exe.resolve()),"batch-crop",a.coat,a.scale,order,str(path.resolve())],check=True,timeout=480)
  records[name],orders[name]=parse_batch(path);paths[name]=path
expected=all_expected()
assert all(orders[who+"_"+order]==(expected if order=="forward" else list(reversed(expected))) for who in ("cpp","rust") for order in ("forward","reverse")), "ID coverage/order mismatch"
keys=list(records);report=[];failures=[]
def getraw(k,r):
 with paths[k].open("rb") as f:
  f.seek(r["offset"]);return read_exact(f,r["size"])
for i in expected:
 r={"id":i,"coat":int(a.coat),"scale":float(a.scale)}
 ref=records["cpp_forward"][i]
 for k in keys:
  v=records[k][i];r[k+"_crop_sha256"]=v["crop_sha256"];r[k+"_pixels_sha256"]=v["pixels_sha256"];r[k+"_xywh"]=",".join(map(str,v["xywh"]))
 r["match"]=len({r[k+"_crop_sha256"] for k in keys})==1
 if not r["match"]:
  diff={"id":i}
  for k in keys[1:]:
   v=records[k][i]
   if v["crop_sha256"]!=ref["crop_sha256"]:
    q,pix=read_crop(getraw(k,v));b,orig=read_crop(getraw("cpp_forward",ref))
    diff[k]={"cpp_xywh":b,"other_xywh":q,**(pixel_diff(orig,pix,b[2]) if q==b else {})}
  failures.append(diff)
 report.append(r)
with (a.out/"full-rabbit-order.csv").open("w",newline="",encoding="utf-8") as f:
 w=csv.DictWriter(f,list(report[0]));w.writeheader();w.writerows(report)
def stream_sha(path):
 h=hashlib.sha256()
 with path.open("rb") as f:
  for b in iter(lambda:f.read(1<<20),b""):h.update(b)
 return h.hexdigest()
summary={"scope":"actual independent C++ and Rust full canonical per-ID production crop, both traversal orders","coat":int(a.coat),"scale":float(a.scale),"cases":len(expected),"exact":sum(r["match"] for r in report),"failures":failures,"per_order":[{"name":k,"file_sha256":stream_sha(paths[k])} for k in keys]}
(a.out/"full-rabbit-order.json").write_text(json.dumps(summary,indent=2),encoding="utf-8")
print(json.dumps({**summary,"failures":failures[:4]},indent=2))
# Preserve all diagnostic hashes and failures, not large batch payloads.
for path in paths.values():path.unlink()
if failures:sys.exit(1)
