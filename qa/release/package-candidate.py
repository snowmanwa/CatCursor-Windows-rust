#!/usr/bin/env python3
"""Package the actual tested desktop EXE as a local CI artifact, never publish."""
import argparse, hashlib, json, pathlib, subprocess, sys, zipfile, zlib, tomllib, re
p=argparse.ArgumentParser(description=__doc__);p.add_argument('--exe',type=pathlib.Path,required=True);p.add_argument('--root',type=pathlib.Path,required=True);p.add_argument('--out',type=pathlib.Path,required=True);p.add_argument('--arch',choices=['x64','arm64'],default='x64');p.add_argument('--previous-tag',default=None,help='previous published numeric stable tag (new releases)')
a=p.parse_args();root=a.root.resolve();a.out.mkdir(parents=True,exist_ok=True);raw=a.exe.read_bytes();assert raw[:2]==b'MZ','not PE';off=int.from_bytes(raw[60:64],'little');assert 64<=off<=len(raw)-26 and raw[off:off+4]==b'PE\0\0';machine=int.from_bytes(raw[off+4:off+6],'little');assert machine=={'x64':0x8664,'arm64':0xaa64}[a.arch] and int.from_bytes(raw[off+24:off+26],'little')==0x20b,'incorrect executable architecture';assert (root/'NOTICE.md').is_file(),'required NOTICE missing'
version=tomllib.loads((root/'Cargo.toml').read_text(encoding='utf-8'))['package']['version']
def stable_version(value):
 assert re.fullmatch(r'(?:0|[1-9][0-9]{0,4})(?:\.(?:0|[1-9][0-9]{0,4})){2}',value),'expected numeric stable version'
 return tuple(map(int,value.split('.')))
v=stable_version(version)
assert version in ('0.9.0','0.9.1','0.9.2','0.9.3','0.9.4','0.9.5') or v>=(1,0,0),'unexpected candidate version'
brand='ChasePaw' if v>=(1,0,0) else 'CatCursor-Rust'
if a.previous_tag is not None:
 assert a.previous_tag.startswith('v') and stable_version(a.previous_tag[1:])<v,'previous tag must be an older stable release'
sha=lambda b:hashlib.sha256(b).hexdigest();exe_hash=sha(raw);stem=f'{brand}-v{version}-candidate-Windows-{a.arch}';exe_path=a.out/(stem+'.exe');exe_path.write_bytes(raw)
head=subprocess.check_output(['git','-C',str(root),'rev-parse','HEAD'],text=True).strip()
rollback_version='0.9.5' if version=='1.0.0' else '0.9.4' if version=='0.9.5' else ('0.9.3' if version=='0.9.4' else ('0.9.2' if version=='0.9.3' else ('0.9.1' if version=='0.9.2' else '0.9.0')))
rollback_link='0.9.5' if version=='1.0.0' else '0.9.4' if version=='0.9.5' else ('0.9.3' if version=='0.9.4' else ('0.9.2' if version=='0.9.3' else ('0.9.1' if version=='0.9.2' else '0.8.1')))
notes=(f'{brand.replace(chr(45),chr(32))} v{version} CI candidate - NOT RELEASED\r\n'
       'Exit previous instance before trying. Physical Windows 11/DPI acceptance is separate.\r\n'
       +('First native ARM64 release; no prior native ARM64 binary. x64 emulated version can be obtained manually if needed; ARM64 cache is separate.\r\n' if a.arch=='arm64' and version=='0.9.4' else f'If needed, exit and roll back to matching architecture v{rollback_version} (same asset pack); retain preferences and cache files.\r\n')
       +f'Rollback: https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v{rollback_link}\r\n'
       f'Source commit: {head}\r\nPinned CatPack v1.0/1.9 upstream: 1fa709d38b43c91bc812a41a4413201d40fef061.\r\n')
# The candidate artifact may later be promoted byte-for-byte. Its user-facing
# README must be accurate both before and after publication; candidate state
# belongs exclusively in the outer build manifest. Keep historical output stable.
if v>=(1,0,1):
 previous=f'https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/{a.previous_tag}' if a.previous_tag else 'https://github.com/snowmanwa/CatCursor-Windows-rust/releases'
 notes=(f'ChasePaw v{version} - native Windows {a.arch} portable package\r\n'
        'Formerly CatCursor Rust. Exit your current instance before starting CatCursorRust.exe.\r\n'
        'The embedded EXE is identical to the standalone application for this architecture.\r\n'
        'Check SHA256.txt and the official release SHA256SUMS.txt. Unsigned executable.\r\n'
        'Your preferences and cache remain in the existing per-user application data directory.\r\n'
        'If you need to roll back, exit the program and use the matching older architecture.\r\n'
        'For an installed copy, disable startup and uninstall the newer Setup before rolling back (user data is preserved).\r\n'
        f'Previous release: {previous}\r\n'
        f'Source commit: {head}\r\n'
        'Pinned CatPack v1.0/1.9 upstream: 1fa709d38b43c91bc812a41a4413201d40fef061.\r\n')
# Include exact third-party license bodies, deduplicated by content hash.
# cargo metadata is target-filtered; no executables or runtime dependencies are added.
platform={'x64':'x86_64-pc-windows-msvc','arm64':'aarch64-pc-windows-msvc'}[a.arch]
meta=json.loads(subprocess.check_output(['cargo','metadata','--locked','--format-version','1','--filter-platform',platform],cwd=root,text=True))
license_sources=[]
for f in sorted((root/'licenses').rglob('*')):
 if f.is_file():license_sources.append((f.relative_to(root).as_posix(),f.read_bytes()))
for crate in meta['packages']:
 if crate.get('source') is None:continue
 path=pathlib.Path(crate['manifest_path']).parent
 files=sorted(f for f in path.iterdir() if f.is_file() and (f.name.lower().startswith(('license','licence','copying','notice','copyright')) or f.name.lower()=='unlicense'))
 if crate.get('license_file'):
  file=path/crate['license_file']
  if file.is_file() and file not in files:files.append(file)
 assert files, f"No license text for {crate['name']} {crate['version']}"
 for file in files:license_sources.append((f"{crate['name']}-{crate['version']}/{file.name}",file.read_bytes()))
unique={}
for name,text in license_sources:
 h=sha(text)
 if h not in unique:unique[h]=[[],text]
 if name not in unique[h][0]:unique[h][0].append(name)
third_party=b"CatCursor Rust - bundled third-party license texts (exact original file bytes, duplicate bodies grouped)\r\n"+b''.join(b"\r\n===============================\r\n"+("\r\n".join(sorted(names))+"\r\nSHA-256: "+h+"\r\n\r\n").encode()+body+b"\r\n" for h,(names,body) in sorted(unique.items()))
(a.out/'THIRD-PARTY-LICENSES.txt').write_bytes(third_party)
members={'THIRD-PARTY-LICENSES.txt':third_party,'CatCursorRust.exe':raw,'LICENSE':(root/'LICENSE').read_bytes(),'NOTICE.md':(root/'NOTICE.md').read_bytes(),'README.txt':notes.encode(),'SHA256.txt':(exe_hash+'  CatCursorRust.exe\r\n').encode()}
zip_path=a.out/(stem+'.zip')
with zipfile.ZipFile(zip_path,'w',compression=zipfile.ZIP_DEFLATED,compresslevel=9) as z:
 for name,data in sorted(members.items()):
  info=zipfile.ZipInfo(name,(1980,1,1,0,0,0));info.compress_type=zipfile.ZIP_DEFLATED;info.external_attr=0o100644<<16;z.writestr(info,data,compresslevel=9)
with zipfile.ZipFile(zip_path) as z:
 assert z.testzip() is None and z.read('CatCursorRust.exe')==raw and set(z.namelist())==set(members)
zip_data=zip_path.read_bytes();zip_hash=sha(zip_data)
co=zlib.compressobj(9,zlib.DEFLATED,-15);exe_deflate=len(co.compress(raw)+co.flush())
wrapper=(root/'assets/animal-pack/animals.ccpack.deflate').read_bytes()
assert sha(wrapper)=='c8bf41104df309bdfb4b149171354d844dea98170bd482b33d5799cd1ffed51f','wrong pinned compressed pack'
count=raw.count(wrapper)
# Compare the actual old blobs to new production PE, not merely source presence.
retired=[]
legacy='f277698dc63fbe0fdcb17a89e93aacb1cb5d4aa3'
paths=subprocess.check_output(['git','-C',str(root),'ls-tree','-r','--name-only',legacy,'src/rest_data','assets/ui-pets'],text=True).splitlines()
for path in paths:
 old=subprocess.check_output(['git','-C',str(root),'show',legacy+':'+path])
 if len(old)<1024: continue
 # Probe eight nonuniform consecutive 1KiB sections plus the exact whole blob.
 sections=[old[(len(old)-1024)*i//7:(len(old)-1024)*i//7+1024] for i in range(8)]
 informative=[x for x in sections if len(set(x))>=8]
 retired.append({'path':path,'bytes':len(old),'sha256':sha(old),'whole_occurrences':raw.count(old),'high_entropy_1k_markers':len(informative),'marker_occurrences':sum(raw.count(x) for x in informative)})
pack_gate=count==1 and bool(retired) and all(x['whole_occurrences']==0 and x['marker_occurrences']==0 for x in retired)
# v1.4's four native procedural actions increase the ZIP budget to 4.5 MB; the aspirational target stays unchanged.
report={'embedded_pack':{'sha256':sha(wrapper),'bytes':len(wrapper),'exact_occurrences':count,'retired_blob_checks':retired,'gate_ok':pack_gate},'version':version,'architecture':a.arch,'pe_machine':f'0x{machine:04x}','candidate_only':True,'published':False,'source_commit':head,'exe':{'name':exe_path.name,'sha256':exe_hash,'bytes':len(raw),'deflate9_bytes':exe_deflate},'zip':{'name':zip_path.name,'sha256':zip_hash,'bytes':len(zip_data),'members':sorted(members)},'zip_contains_same_exact_exe':True,'third_party_licenses':{'name':'THIRD-PARTY-LICENSES.txt','sha256':sha(third_party),'bytes':len(third_party),'unique_bodies':len(unique)},
 'zip_hard_limit_bytes':4500000,'target_bytes':3500000,'hard_gate_ok':len(zip_data)<=4500000 and pack_gate,'target_ok':len(zip_data)<=3500000,'delta_vs_v081_exe':len(raw)-7922688,'delta_vs_v081_zip':len(zip_data)-3644874}
(a.out/'build-manifest.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf-8');(a.out/'SHA256SUMS.txt').write_text(exe_hash+'  '+exe_path.name+'\n'+zip_hash+'  '+zip_path.name+'\n',encoding='ascii');print(json.dumps(report,indent=2));sys.exit(0 if report['hard_gate_ok'] else 1)
