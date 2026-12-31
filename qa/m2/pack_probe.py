"""Independent binary/pool oracle & semantic-negative proof for the Rust M2 reader.

Usage: python3 qa/m2/pack_probe.py --upstream /path/to/CatCursor-Windows
       --probe target/release/examples/m2_pack_probe [--out pack-proof.json]
The upstream checkout must be pinned to spec-v1.0 (583fa37). No fixture writes.
"""
import argparse
import hashlib
import json
import pathlib
import struct
import subprocess
import tempfile
import zlib

HEADER=struct.Struct("<8sHHIIIQ32s")
TOC=struct.Struct("<IHHIIIIII")
SHA=lambda b:hashlib.sha256(b).hexdigest()

def read_toc(b):
    h=HEADER.unpack_from(b)
    return h,{r[0]:(h[5]+32*i,r) for i in range(h[4]) for r in [TOC.unpack_from(b,h[5]+32*i)]}

def digest_header(b):
    b[32:64]=hashlib.sha256(b[:32]+b[64:]).digest()

def crc_section(b, kind):
    _,toc=read_toc(b)
    p,r=toc[kind]
    struct.pack_into("<I",b,p+24,zlib.crc32(b[r[3]:r[3]+r[4]]))

def mutate_pack(base, name):
    b=bytearray(base)
    h,t=read_toc(b)
    if name=="higher-minor":
        struct.pack_into("<H",b,10,7)
    elif name=="bad-header-flags":
        struct.pack_into("<I",b,12,1)
    elif name=="crc-not-sha":
        _,r=t[1]; b[r[3]+2]^=1
    elif name=="unknown-known-section-version":
        p,_=t[1]; struct.pack_into("<H",b,p+4,2)
    elif name=="invalid-pool-flags":
        p,_=t[0x10]; struct.pack_into("<H",b,p+6,3)
    elif name=="oversized-inflate":
        p,_=t[0x10]; struct.pack_into("<I",b,p+16,250000)
        # base is the compressed production pack
    elif name=="bad-skin-reserved":
        _,r=t[0x20]; struct.pack_into("<I",b,r[3]+60,1); crc_section(b,0x20)
    elif name=="bad-ccir-opcode":
        _,r=t[0x31]; struct.pack_into("<H",b,r[3]+8,0xffff); crc_section(b,0x31)
    elif name=="bad-ccir-instruction-flags":
        _,r=t[0x31]; struct.pack_into("<H",b,r[3]+10,1); crc_section(b,0x31)
    elif name=="bad-ccir-step-limit":
        _,r=t[0x30]; struct.pack_into("<I",b,r[3]+16,99999); crc_section(b,0x30)
    elif name=="duplicate-type":
        p,_=t[0x11]; struct.pack_into("<I",b,p,0x10)
    elif name=="section-overlap":
        p,r=t[0x11]; _,q=t[0x10]; struct.pack_into("<I",b,p+8,q[3])
        # re-hash the new overlapping bytes to isolate overlap vs CRC detection
        crc_section(b,0x11)
    else:
        raise AssertionError(name)
    digest_header(b)
    return b

def pool_oracle(b,kind):
    _,t=read_toc(b)
    _,r=t[kind]
    _,_,flags,offset,storedlen,count,stride,crc,_=r
    stored=b[offset:offset+storedlen]
    assert zlib.crc32(stored)==crc
    raw=zlib.decompress(stored,-15) if flags else stored
    assert len(raw)==count*stride
    if flags==15:
        dense=bytearray(len(raw))
        # Independently compute an entire field via zipped byte-plane streams.
        for col in range(stride//4):
            block=raw[col*count*4:(col+1)*count*4]
            planes=[block[i*count:(i+1)*count] for i in range(4)]
            previous=0
            for row,d in enumerate(zip(*planes)):
                previous=(previous+int.from_bytes(d,"little"))&0xffffffff
                struct.pack_into("<I",dense,row*stride+col*4,previous)
        raw=bytes(dense)
    return {"count":count,"sha256":SHA(raw)}

def main():
    a=argparse.ArgumentParser()
    a.add_argument("--upstream",type=pathlib.Path,required=True)
    a.add_argument("--probe",type=pathlib.Path,required=True)
    a.add_argument("--out",type=pathlib.Path)
    args=a.parse_args()
    root=args.upstream.resolve()
    spec=root/"spec"
    files=sorted(spec.rglob("*.ccpack"))
    expected={str(p):"invalid" not in p.relative_to(spec).parts for p in files}
    production=spec/"generated/animals.ccpack"
    base=production.read_bytes()
    assert SHA(base)=="ee308dd4f1e6eba407d1772a8059b5c6f21d306ec557a9655b1f90bc3854894f"
    mutants=["higher-minor","bad-header-flags","crc-not-sha","unknown-known-section-version",
             "invalid-pool-flags","oversized-inflate","bad-skin-reserved","bad-ccir-opcode",
             "bad-ccir-instruction-flags","bad-ccir-step-limit","duplicate-type","section-overlap"]
    with tempfile.TemporaryDirectory(prefix="ccpack-rust-test-") as tmp:
        for name in mutants:
            p=pathlib.Path(tmp)/f"{name}.ccpack"
            p.write_bytes(mutate_pack(base,name))
            files.append(p)
            expected[str(p)]=name=="higher-minor"
        raw=subprocess.check_output([str(args.probe.resolve()),*(str(p)for p in files)],text=True)
        rows=json.loads(raw)
        assert len(rows)==len(files)
        for r in rows:
            p=pathlib.Path(r["path"])
            matches=r["ok"]==expected[str(p)]
            if r["ok"]:
                b=p.read_bytes()
                f=pool_oracle(b,0x10)
                t=pool_oracle(b,0x11)
                matches &= (r["sha256"]==SHA(b) and r["frames"]==f["count"] and r["tails"]==t["count"] and r["frameSha256"]==f["sha256"] and r["tailSha256"]==t["sha256"])
                r["oracle"]={"frames":f,"tails":t}
            r["expectedOk"]=expected[str(p)]
            r["matched"]=bool(matches)
            r["path"]=str(p.relative_to(root)) if p.is_relative_to(root) else f"mutation/{p.name}"
        report={"specCommit":subprocess.check_output(["git","-C",str(root),"rev-parse","HEAD"],text=True).strip(),
                "all":len(rows),"matched":sum(r["matched"] for r in rows),"rows":rows}
        output=json.dumps(report,indent=2,ensure_ascii=False)+"\n"
        if args.out: args.out.write_text(output)
        print(f"Rust loader acceptance and original f32 pool byte hashes: {report['matched']}/{report['all']}")
        if report["matched"]!=report["all"]:
            print(output)
            raise SystemExit(1)

if __name__=="__main__":
    main()
