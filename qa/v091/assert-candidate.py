#!/usr/bin/env python3
"""Fail-closed release candidate provenance and immutable asset/contract checks."""
import argparse, hashlib, json, pathlib, subprocess, tomllib
p=argparse.ArgumentParser();p.add_argument('--root',type=pathlib.Path,default=pathlib.Path('.'));p.add_argument('--out',type=pathlib.Path,required=True);a=p.parse_args();root=a.root.resolve()
base='21596b688526fa5cb95a9b0b906b26541e96ead2'
def git(*args):return subprocess.check_output(['git','-C',str(root),*args])
head=git('rev-parse','HEAD').decode().strip()
assert subprocess.call(['git','-C',str(root),'merge-base','--is-ancestor',base,head])==0,'baseline not ancestor'
asset='assets/animal-pack/animals.ccpack.deflate';wrapper=(root/asset).read_bytes()
digest=hashlib.sha256(wrapper).hexdigest();assert digest=='c8bf41104df309bdfb4b149171354d844dea98170bd482b33d5799cd1ffed51f'
# No changes to any original binary pack, sound, preview or contract fixture.
preserved=['assets','src/rest_data','qa/v16/golden108.csv','qa/m2/run-official.py','qa/m2/check_protocol.py','qa/m2/pack_probe.py','qa/m2/bench_same_machine.cjs','qa/v182/generate-manifest.py']
assert git('diff','--name-only',base,head,'--',*preserved)==b'','immutable source inputs differ'
version=tomllib.loads((root/'Cargo.toml').read_text())['package']['version'];assert version=='0.9.1'
files=git('diff','--name-only',base,head).decode().splitlines()
prod=[f for f in files if f.startswith(('src/','assets/','resources/')) or f in ('Cargo.toml','Cargo.lock','build.rs')]
report={'baseline_commit':base,'source_commit':head,'version':version,'pack_wrapper_sha256':digest,'pack_wrapper_bytes':len(wrapper),'pack_raw_sha256':'ee308dd4f1e6eba407d1772a8059b5c6f21d306ec557a9655b1f90bc3854894f','production_changed':prod,'all_changed':files,'strict_native_required':bool(prod),'no_asset_or_official_runner_change':True,'physical_win11_tested':False}
a.out.parent.mkdir(parents=True,exist_ok=True);a.out.write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report,indent=2))
