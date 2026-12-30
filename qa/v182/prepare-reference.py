#!/usr/bin/env python3
"""Create a disposable QA include tree. Never edit the pinned original checkout."""
import argparse, hashlib, json, pathlib, re, shutil
p=argparse.ArgumentParser()
p.add_argument("upstream",type=pathlib.Path);p.add_argument("out",type=pathlib.Path);p.add_argument("--explicit-tail-casts",action="store_true")
a=p.parse_args();source=a.upstream/"src";out=a.out
if out.exists():raise SystemExit("refuse existing QA include directory")
shutil.copytree(source,out)
def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()
g=out/"graphics.h";s=g.read_text(encoding="utf-8")
replacements=[
 ("class SpriteSupply {","class SpriteSupply {\npublic:\n    bool qaFixedCanvas=false; // QA-only observation mode\n    int qaObservedCanvas=0; // actual most recent native target width\n    const void* qaCropBits=nullptr; // pointer into the actual returned DIB lifetime"),
 ("int canvasSize=initialCanvas(scale);","int canvasSize=qaFixedCanvas?600:initialCanvas(scale);"),
 ("check(renderer.init(canvasSize,canvasSize));","check(renderer.init(canvasSize,canvasSize)); qaObservedCanvas=canvasSize;"),
 ("if(clipped && canvasSize<1280)","if(!qaFixedCanvas && clipped && canvasSize<1280)"),
]
for old,new in replacements:
 if s.count(old)!=1:raise ValueError(f"pinned graphics.h adapter anchor appears {s.count(old)} times: {old}")
 s=s.replace(old,new)
needle="check(s->image!=nullptr&&bits!=nullptr);"
if s.count(needle)!=2:raise ValueError("pinned production DIB creation anchors changed")
s=s.replace(needle,needle+" qaCropBits=bits;")
target=out/"graphics_qa.h";target.write_text(s,encoding="utf-8")
journal={"graphics_sha256":sha(source/"graphics.h"),"qa_graphics_sha256":sha(target),"adapter_replacements":replacements,"crop_bits_observation":"pointer at actual CreateDIBSection, two anchors","explicit_tail_casts":0}
tail=out/"rig/rest_clips_gen.h"
journal["upstream_rest_clips_sha256"]=sha(source/"rig/rest_clips_gen.h")
if a.explicit_tail_casts:
 # MSVC's narrowing diagnostic, if any, can be worked around only by spelling
 # out the original RestFrame int conversion. No value clipping/rounding.
 # Match ONLY the last tail field of generated RestFrame records.
 s=tail.read_text(encoding="utf-8")
 before,tag,after=s.partition("inline constexpr int kRestFrameCount")
 if not tag:raise ValueError("pinned frame table boundary missing")
 # A RestFrame line begins with nested array braces. This does not match tail table/clip metadata.
 pattern=r"^(\s*\{\s*\{.*?\}\s*,\s*[\d.eE+-]+f,\s*[\d.eE+-]+f,\s*[\d.eE+-]+f,\s*)([-+]?(?:\d+\.\d+|\d+[eE][-+]?\d+)(?:[eE][-+]?\d+)?)(\s*\},\s*)$"
 before,count=re.subn(pattern,lambda m:m.group(1)+"static_cast<int>("+m.group(2)+")"+m.group(3),before,flags=re.MULTILINE)
 if count!=2972:raise ValueError(f"unexpected number of fractional tail literals {count}")
 tail.write_text(before+tag+after,encoding="utf-8");journal["explicit_tail_casts"]=count
journal["compiled_rest_clips_sha256"]=sha(tail)
(out.parent/"reference-adapter.json").write_text(json.dumps(journal,indent=2),encoding="utf-8")
print(json.dumps(journal))
