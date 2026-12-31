#!/usr/bin/env python3
"""Access-only production SpriteSupply observation at pinned v1.9.0.
The same four old-oracle observation transformations are used. The original C++
engine and embedded CatPack resource are not changed; only the isolated QA copy.
"""
import argparse, hashlib, json, pathlib, shutil, struct, zlib

p=argparse.ArgumentParser();p.add_argument('upstream',type=pathlib.Path);p.add_argument('out',type=pathlib.Path)
a=p.parse_args();source=a.upstream/'src';out=a.out
if out.exists():raise SystemExit('refuse existing QA include directory')
shutil.copytree(source,out)
sha=lambda b:hashlib.sha256(b).hexdigest()
g=out/'graphics.h';s=g.read_text(encoding='utf-8')
replacements=[
 ('class SpriteSupply {','class SpriteSupply {\npublic:\n    bool qaFixedCanvas=false; // QA-only observation mode\n    int qaObservedCanvas=0; // actual most recent native target width\n    const void* qaCropBits=nullptr; // pointer into the actual returned DIB lifetime'),
 ('int canvasSize=initialCanvas(scale);','int canvasSize=qaFixedCanvas?600:initialCanvas(scale);'),
 ('check(renderer.init(canvasSize,canvasSize));','check(renderer.init(canvasSize,canvasSize)); qaObservedCanvas=canvasSize;'),
 ('if(clipped && canvasSize<1280)','if(!qaFixedCanvas && clipped && canvasSize<1280)'),
]
for old,new in replacements:
 if s.count(old)!=1:raise ValueError(f'pinned graphics.h observation anchor changed: {old}')
 s=s.replace(old,new)
needle='check(s->image!=nullptr&&bits!=nullptr);'
if s.count(needle)!=2:raise ValueError('pinned production DIB creation anchors changed')
s=s.replace(needle,needle+' qaCropBits=bits;')
target=out/'graphics_qa.h';target.write_text(s,encoding='utf-8')
# Exact production wrapper from the source app.rc, not a reconstructed or golden asset.
pack=(a.upstream/'spec/generated/animals.ccpack').read_bytes()
wrapped=(a.upstream/'spec/generated/embedded/animals.ccpack.deflate').read_bytes()
assert sha(pack)=='ee308dd4f1e6eba407d1772a8059b5c6f21d306ec557a9655b1f90bc3854894f'
assert sha(wrapped)=='c8bf41104df309bdfb4b149171354d844dea98170bd482b33d5799cd1ffed51f'
assert struct.unpack_from('<I',wrapped)[0]==len(pack) and zlib.decompress(wrapped[4:],-15)==pack
(out/'animals.ccpack.deflate').write_bytes(wrapped)
(out/'qa_pack.rc').write_text('900 RCDATA "animals.ccpack.deflate"\n',encoding='ascii')
journal={'graphics_sha256':sha((source/'graphics.h').read_bytes()),'qa_graphics_sha256':sha(target.read_bytes()),
         'adapter_replacements':replacements,'crop_bits_observation':'pointer at actual two CreateDIBSection anchors',
         'production_pack_sha256':sha(pack),'embedded_resource_sha256':sha(wrapped),'embedded_resource_bytes':len(wrapped),'rcdata_id':900,
         'renderer_algorithm_changed':False,'source_original_unchanged':True}
(out.parent/'reference-adapter-v19.json').write_text(json.dumps(journal,indent=2)+'\n',encoding='utf-8')
print(json.dumps(journal))
