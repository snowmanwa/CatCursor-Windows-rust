import pathlib, hashlib, csv, json, sys
root=pathlib.Path(sys.argv[1])
def sha(path):
 h=hashlib.sha256()
 with path.open("rb") as f:
  for b in iter(lambda:f.read(1048576),b""): h.update(b)
 return h.hexdigest()
data=[]
for canvas in (192,600):
 names=[root/f"{mode}-{canvas}.bgra" for mode in ("default","software")]
 manifests=[[r for r in csv.DictReader(open(str(p)+".frames.csv",newline="",encoding="utf-8"))] for p in names]
 size=canvas*canvas*4; rows=[]
 with names[0].open("rb") as a,names[1].open("rb") as b:
  for idx in range(96):
   x,y=a.read(size),b.read(size)
   if len(x)!=size or len(y)!=size: raise SystemExit("incomplete raw BGRA")
   d=sum(1 for k in range(0,size,4) if x[k:k+4]!=y[k:k+4]) if x!=y else 0
   rows.append({"frame":idx,"id":manifests[0][idx]["sprite_id"],"default_sha256":hashlib.sha256(x).hexdigest(),"software_sha256":hashlib.sha256(y).hexdigest(),"different_pixels":d,"border":manifests[0][idx]["touches_border"]=="true" or manifests[1][idx]["touches_border"]=="true"})
 with (root/f"compare-{canvas}.csv").open("w",newline="",encoding="utf-8") as f:
  wr=csv.DictWriter(f,fieldnames=list(rows[0]));wr.writeheader();wr.writerows(rows)
 data.append({"canvas":canvas,"frames":len(rows),"pixel_equal":sum(r["different_pixels"]==0 for r in rows),"border_count":sum(r["border"] for r in rows),"default_sha256":sha(names[0]),"software_sha256":sha(names[1])})
print(json.dumps(data,indent=2));(root/"phase-comparison.json").write_text(json.dumps(data,indent=2),encoding="utf-8")
# Diagnostic only: difference is an evidence result, not a successful parity claim.
