#!/usr/bin/env python3
"""Verify actual staged ChasePaw bytes and emit an API-shaped *fixture*, not a live API response."""
import argparse, hashlib, json, pathlib, re
p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--stage',required=True,type=pathlib.Path)
p.add_argument('--source',required=True)
p.add_argument('--fixture-out',required=True,type=pathlib.Path)
a=p.parse_args()
def check(ok,why):
    if not ok: raise ValueError(why)
def sha(data): return hashlib.sha256(data).hexdigest()
check(bool(re.fullmatch('[0-9a-f]{40}',a.source)),'invalid source SHA')
stage=a.stage.resolve()
m=json.loads((stage/'build-manifest.json').read_text(encoding='utf-8-sig'))
check(m['version']=='1.0.0' and m['source_commit']==a.source,'wrong actual manifest source/version')
check(bool(re.fullmatch('[0-9a-f]{40}',m['release_commit'])),'missing release commit')
sums=(stage/'SHA256SUMS.txt').read_text(encoding='utf-8')
names={}
for line in sums.splitlines():
    match=re.fullmatch(r'([0-9a-f]{64})  ([a-zA-Z0-9._-]{1,200})',line)
    check(match is not None,'noncanonical checksum line')
    digest,name=match.groups()
    check(name not in ('.','..') and name.lower() not in names,'duplicate/unsafe checksum name')
    path=stage/name
    check(path.is_file() and not path.is_symlink(),'checksum file absent or symlink')
    check(sha(path.read_bytes())==digest,f'actual checksum mismatch {name}')
    names[name.lower()]=(name,digest)
assets=[]
for arch,machine in [('x64','0x8664'),('arm64','0xaa64')]:
    old=f'CatCursor-Rust-v1.0.0-Windows-{arch}.exe'
    new=f'ChasePaw-v1.0.0-Windows-{arch}.exe'
    x,y=(stage/old).read_bytes(),(stage/new).read_bytes()
    check(x==y,f'old/new alias differ {arch}')
    ar=m['architectures'][arch];ex=ar['exe']
    check(ar['pe_machine']==machine and ex['name']==old and ex['bytes']==len(x) and ex['sha256']==sha(x),'old canonical manifest record mismatch')
    for n in (old,new):
        check(names.get(n.lower())==(n,sha(x)),'alias checksum missing')
        assets.append(dict(name=n,size=len(x),digest='sha256:'+sha(x),state='uploaded',browser_download_url=f'https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.0.0/{n}'))
a.fixture_out.mkdir(parents=True,exist_ok=False)
for n in ('build-manifest.json','SHA256SUMS.txt',*(x['name'] for x in assets)):
    (a.fixture_out/n).write_bytes((stage/n).read_bytes())
(a.fixture_out/'api.json').write_text(json.dumps(dict(tag_name='v1.0.0',draft=False,prerelease=False,body='PREPUBLICATION API-SHAPED FIXTURE, NOT LIVE RELEASE',assets=assets),indent=2)+'\n',encoding='utf-8')
print(json.dumps(dict(source_commit=a.source,manifest_sha256=sha((stage/'build-manifest.json').read_bytes()),checksums_sha256=sha((stage/'SHA256SUMS.txt').read_bytes()),asset_fixture=assets,live_release=False),indent=2))
