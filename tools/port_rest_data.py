#!/usr/bin/env python3
"""Translate the exact upstream v1.8 C++ exporter output to binary rig channels.

Upstream libook/CatCursor-Windows, MIT, pin:
bd5ee05331306d9ee756cff795179d7a9453f1e2
Original source: tools/rig/export_rest_clips.cjs (requires pinned tools npm lock).
This tool consumes its committed rest_clips_gen.h output; no raster files,
captured sprites, or image approximations are used.
"""
from pathlib import Path
import argparse
import hashlib
import math
import re
import struct

FRAME_COUNT = 6787
TAIL_COUNT = 3051
CHUNK_ROWS = 512

def section(header, name):
    return re.search(r"\b" + re.escape(name) + r"\[\]\s*=\s*\{(.*?)\n\};", header, flags=re.S).group(1)

def flt(s):
    s=s.strip()
    assert s.endswith("f"), s
    v=float(s[:-1])
    assert math.isfinite(v), s
    return v

def parse(header):
    # Match the emitter's exact numeric frame layout, preserving float "-0".
    tails=[flt(v) for v in section(header,"kRestTails").split(",") if v.strip()]
    assert len(tails)==TAIL_COUNT*39
    # Tail IDs upstream are int fields; several source literals are fractional
    # because of the original exporter. As in MSVC conversion, truncate toward
    # zero; do not round, interpolate, or recompute the tail.
    frames=[]
    fractional_tails=0
    frames_src=section(header,"kRestFrames")
    for m in re.finditer(r"\{\s*\{([^}]+)\}\s*,\s*([^,]+),\s*([^,]+),\s*([^,]+),\s*([^}]+)\}",frames_src):
        vals=[flt(v) for v in m[1].split(",")]+[flt(m[i]) for i in (2,3,4)]
        assert len(vals)==73
        tail_val=float(m[5].strip())
        tail=int(tail_val)
        fractional_tails+=int(tail_val!=tail)
        assert -1<=tail<TAIL_COUNT
        frames.append(struct.pack("<73fi",*vals,tail))
    assert len(frames)==FRAME_COUNT, len(frames)
    assert fractional_tails==2972,fractional_tails
    tables=[]
    offset=0
    for name in ("shared","black","orange","silver","devon","longhair"):
        rows=[]
        for r in re.finditer(r"\{\s*([^}]+)\}",section(header,"kRestClips_"+name)):
            kind,dirs,count,dur,loop,first=[v.strip() for v in r[1].split(",")]
            k,d,n,l,f=map(int,(kind,dirs,count,loop,first))
            assert f==offset
            offset+=d*n
            assert l in [0,1]
            rows.append(f"    RestClip {{ kind: {k}, dirs: {d}, count: {n}, duration: {flt(dur)}_f32 as f64, looping: {str(bool(l)).lower()}, first: {f} }},")
        tables.append(f"pub const {name.upper()}: [RestClip; {len(rows)}] = [\n"+"\n".join(rows)+"\n];")
    assert offset==FRAME_COUNT
    metadata="\n".join(tables)
    outputs={}
    for i in range(0,len(frames),CHUNK_ROWS):
        outputs[f"frames_{i//CHUNK_ROWS:02}.bin"]=b"".join(frames[i:i+CHUNK_ROWS])
    for i in range(0,len(tails),CHUNK_ROWS*39):
        values=tails[i:i+CHUNK_ROWS*39]
        outputs[f"tails_{i//(CHUNK_ROWS*39):02}.bin"]=struct.pack("<"+"f"*len(values),*values)
    return outputs, metadata, fractional_tails

def main():
    ap=argparse.ArgumentParser()
    ap.add_argument("header",type=Path)
    ap.add_argument("--check",action="store_true")
    args=ap.parse_args()
    root=Path(__file__).resolve().parents[1]
    raw=args.header.read_bytes()
    header=raw.decode("utf-8")
    outputs, meta, fractional=parse(header)
    print("Upstream source SHA256",hashlib.sha256(raw).hexdigest())
    dst=root/"src/rest_data"
    dst.mkdir(parents=True,exist_ok=True)
    for name,b in outputs.items():
        file=dst/name
        if args.check:
            assert file.read_bytes()==b, f"mismatch {name}"
        else:
            file.write_bytes(b)
        print(name,len(b),hashlib.sha256(b).hexdigest())
    assert {p.name for p in dst.glob("*.bin")}==set(outputs)
    src=root/"src/rest_clips.rs"
    text=src.read_text(encoding="utf-8")
    start="// BEGIN GENERATED CLIP TABLES\n"
    end="// END GENERATED CLIP TABLES"
    generated=start+meta+"\n\n"+end
    previous=text.split(start)[1].split(end)[0]
    if args.check:
        assert previous==meta+"\n\n","Rust clip metadata differs from pinned source"
    else:
        text=re.sub(re.escape(start)+r".*?"+re.escape(end),lambda _:generated,text,flags=re.S)
        src.write_text(text,encoding="utf-8")
    print(f"{FRAME_COUNT} poses, {TAIL_COUNT} tail arrays, {fractional} source tail-int truncations; all source fields verified.")
if __name__=="__main__":
    main()
