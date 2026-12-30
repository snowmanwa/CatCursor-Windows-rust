#!/usr/bin/env python3
"""Expanded sample definitions: original v1.6 case INPUTS only, not its results."""
import argparse,csv,collections,itertools,math,pathlib
p=argparse.ArgumentParser()
p.add_argument("--legacy",required=True,type=pathlib.Path)
p.add_argument("--metadata",required=True,type=pathlib.Path)
p.add_argument("--out",required=True,type=pathlib.Path)
a=p.parse_args()
def read(p):
 with p.open(newline="",encoding="utf-8-sig") as f:return list(csv.DictReader(f))
legacy=read(a.legacy);meta={(int(r["coat_index"]),int(r["clip_kind"])):r for r in read(a.metadata)}
assert len(legacy)==1516
assert collections.Counter(r["group"] for r in legacy)=={"golden108":1296,"loading-extension":216,"high-meow":1,"stretch-special":1,"yarn-special":1,"yarnflip-special":1}
assert set(int(r["coat_index"]) for r in meta.values())==set(range(15))
cols=["sample_id","group","coat_index","skin","clip_kind","action","direction_index","direction_count","frame_index","frame_count","normalized_time","time_seconds","yaw_radians","yaw_degrees","api_scale","effective_draw_scale","global_opacity","source_kind","source_direction","source_frame","blend_alpha"]
rows=[]
def row(group,c,k,d,f,s,source=None,sample_id=None):
 m=meta[c,k];dirs,count=int(m["direction_count"]),int(m["frame_count"]);assert 0<=d<dirs and 0<=f<count,(c,k,d,f,m)
 t=f/(count if int(m["loop"]) else max(1,count-1));yaw=0.0 if k in (16,17) else -math.pi/4 if dirs==1 else math.tau*d/dirs
 scale=float(s)
 ident=sample_id or f"{group}:{c:02}:{k:02}:{d:02}:{f:02}:s{s}"
 # scale multiplication order matches native production expression
 if source:
  sk,sd,sf,alpha=source;sm=meta[c,sk];assert sd<int(sm["direction_count"]) and sf<int(sm["frame_count"])
  ident+=f":from{sk:02}:{sd:02}:{sf:02}:a{alpha}"
 rows.append(dict(zip(cols,[ident,group,c,"shared-yarn" if k in (16,17) else m["skin"],k,m["action"],d,dirs,f,count,t,t*float(m["duration"]),yaw,yaw*180/math.pi,s,2*float(m["skin_scale"])*scale,1.0,*source] if source else [ident,group,c,"shared-yarn" if k in (16,17) else m["skin"],k,m["action"],d,dirs,f,count,t,t*float(m["duration"]),yaw,yaw*180/math.pi,s,2*float(m["skin_scale"])*scale,1.0,"","","",""])))
# Preserve every historical sample tuple and sample ID, not old hashes/flags.
for r in legacy:
 c,k,d,f=map(lambda name:int(r[name]),["coat_index","clip_kind","direction_index","frame_index"])
 m=meta[c,k];assert int(r["direction_count"])==int(m["direction_count"]) and int(r["frame_count"])==int(m["frame_count"])
 row(r["group"],c,k,d,f,r["api_scale"],sample_id=r["sample_id"])
# Each new skin gets identical golden108/loading and two pet-specific specials.
# Yarn is shared artwork; historical yarn + yarnflip samples already cover it.
for c in (12,13,14):
 for r in legacy:
  if int(r["coat_index"])==0 and r["group"] in ("golden108","loading-extension","high-meow","stretch-special"):
   row(r["group"],c,int(r["clip_kind"]),int(r["direction_index"]),int(r["frame_index"]),r["api_scale"])
# Rest-cycle clips only where upstream actually declares capability and clip.
# Cover every clip at 0 / quarter / midpoint / last frame, each cardinal
# yaw and a non-cardinal yaw for directional animations; include all four
# push gait phases/laststep with extra intermediate/endpoint samples.
for c in (0,1,12,13,14):
 available=sorted(k for cc,k in meta if cc==c and k>=18)
 assert {18,19,20,21,22,23,24,25}.issubset(set(available))
 for k in available:
  m=meta[c,k];dcount,n=int(m["direction_count"]),int(m["frame_count"])
  dirs=sorted({0,dcount//4,dcount//2,dcount*3//4, min(1,dcount-1)})
  frames=sorted({0,n//4,n//2,max(0,n-1)})
  if k in (18,22,23,24,25):
   frames=sorted(set(frames+ [min(1,n-1),max(0,n-2),n*3//4]))
  group="push-gait" if k in (18,22,23,24,25) else "rest-cycle"
  for d,f in itertools.product(dirs,frames):row(group,c,k,d,f,"1.0")
 # Pose-level smoothing: raw actual upstream gaitPose, exact advanceGaitPose,
 # fresh real vector render (no cached/per-pixel blend). Six transitions across
 # both legacy and new stable follow family, with a nonzero shortest-yaw wrap.
 for k0,k1 in ((0,1),(1,2),(2,21),(21,19),(19,20),(20,1)):
  sm,tm=meta[c,k0],meta[c,k1]
  d0=int(sm["direction_count"])-1;d1=1;f0=int(sm["frame_count"])//3;f1=int(tm["frame_count"])//2
  for alpha in (0.25,0.5,0.75):
   row("gait-blend",c,k1,d1,f1,"1.0",(k0,d0,f0,alpha))
# Explicit original-size preview cases. Separate evidence, no composition.
for c in range(15):row("preview",c,3,0,9,"1.0")
assert len({r["sample_id"] for r in rows})==len(rows)
groups=collections.Counter(r["group"] for r in rows)
assert groups["golden108"]==15*108 and groups["loading-extension"]==15*18 and groups["preview"]==15
with a.out.open("w",encoding="utf-8",newline="") as f:
 w=csv.DictWriter(f,cols);w.writeheader();w.writerows(rows)
print(f"manifest={a.out.name}, rows={len(rows)}, groups={dict(groups)}")
