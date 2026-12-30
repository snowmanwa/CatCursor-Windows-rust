#!/usr/bin/env python3
"""Port appended generated coat data from the verified upstream header.
Usage: convert_coats.py <pinned animals_gen.h> <v0.6 animals_gen.rs> <output>
Upstream: tools/rig/export_animals.cjs at bd5ee05331306d9ee756cff795179d7a9453f1e2
"""
import argparse, hashlib, pathlib, re
p=argparse.ArgumentParser()
p.add_argument("upstream_header",type=pathlib.Path)
p.add_argument("baseline_rust",type=pathlib.Path)
p.add_argument("output",type=pathlib.Path)
args=p.parse_args()
header=args.upstream_header.read_bytes()
blob=hashlib.sha1(f"blob {len(header)}\0".encode()+header).hexdigest()
assert blob=="326cb7b94f73c968dfe08442693039ce4ef44de8",f"unexpected upstream blob {blob}"
cpp=header.decode()
rust=args.baseline_rust.read_text(encoding="utf-8")
assert "SKIN_COUNT:usize=12" in rust
rust=re.sub(r"//! animals_gen.h sha256 .*\n","//! Upstream animals_gen.h Git blob "+blob+" (bd5ee05).\n",rust)
rust=re.sub(r"//! rig_engine.h sha256 .*\n","//! Upstream rig_engine.h Git blob c6ef84e7c2422e0cea6afa35a66057d40744bd31 (bd5ee05).\n",rust)
rust=rust.replace("SKIN_COUNT:usize=12","SKIN_COUNT:usize=15")
generated=""
rows=[]
for idx in range(12,15):
    body=re.search(rf"inline cc::AnimalSpec makeSpec_{idx}\(\) \{{\n(.*?)\n\}}",cpp,re.S).group(1)
    body=body.replace("    cc::AnimalSpec s;","let mut s=exact_defaults();").replace("    return s;","s")
    body=re.sub(r"s.skull = \{([^}]+)\};",r"s.skull=v3(\1);",body)
    body=re.sub(r"0x([\dA-F]+)u",r"0x\1",body)
    body=re.sub(r"^\s*(s\..+=.*;)\s*$",r" \1",body,flags=re.M)
    body=re.sub(r"\s+=\s+","=",body).replace("; s.",";\n s.")
    generated+=f"fn make_spec_{idx}()->AnimalSpec{{"+body+"\n}\n"
    row=re.search(rf'^\s*\{{ (".+?"), (".+?"), (".+?"), (".+?"), (".+?"), (".+?"), (".+?"), ([\d.]+), (\d+)u, makeSpec_{idx}\(\) \}},$',cpp,re.M).groups()
    fields=", ".join(f"{name}:{value}" for name,value in zip(("key","title","rig","animal","coat","owner","family","animalScale","jsHooks"),row)).replace(", ",",")
    rows.append(" SkinDef{"+fields+f",spec:make_spec_{idx}()}}," )
rust=rust.replace("pub fn all_skins()",generated+"pub fn all_skins()")
rust=rust.replace("])}","\n"+"\n".join(rows)+"\n])}",1).replace("assert_eq!(s.len(),12)","assert_eq!(s.len(),15)").replace("vec![0,0,16,16,29,21,60,60,60,124,61,125]","vec![0,0,16,16,29,21,60,60,60,124,61,125,181,309,629]")
with args.output.open("w",encoding="utf-8",newline="\n") as f:f.write(rust)
