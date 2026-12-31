#!/usr/bin/env python3
"""Assemble v0.9.5 from verified standalone binaries and native installer proofs."""
import hashlib,io,json,os,pathlib as P,struct,zipfile
sha=lambda b:hashlib.sha256(b).hexdigest()
SOURCE='aae45d1154ea324f9d89910f8c88baf9c7a4ffcc'
RELEASE=os.environ['GITHUB_SHA'];RUN=int(os.environ['GITHUB_RUN_ID'])
assert len(RELEASE)==40
out=P.Path('release-assets');out.mkdir()
report={'version':'0.9.5','source_commit':SOURCE,'release_commit':RELEASE,'native_runs':{'x64':52942662655,'arm64':52942662655},'setup_runs':{'x64':RUN,'arm64':RUN},'updater_qa_run':52942163464,'historical_v094_render_runs':{'x64':52938389762,'typed_cross_arch':52938467754},'render_and_ui_source_unchanged_from_v094':True,'physical_windows_tested':False,'user_specific_network_reproduced':False,'architectures':{}}
def read(p):return json.loads(p.read_text(encoding='utf-8-sig'))
def file(p):
 b=p.read_bytes();return {'name':p.name,'sha256':sha(b),'bytes':len(b)}
def verify_pe(b,machine):
 assert b[:2]==b'MZ' and len(b)>=64
 p=struct.unpack_from('<I',b,60)[0]
 assert 64<=p<=len(b)-26 and b[p:p+4]==b'PE\0\0' and struct.unpack_from('<H',b,p+4)[0]==machine and struct.unpack_from('<H',b,p+24)[0]==0x20b
 c=struct.unpack_from('<H',b,p+22)[0];assert c&2 and not c&0x2000
for arch,exe_hash,size,machine in [
 ('x64','05f8044412c0c5f30f2b1420d14a878b8836ea82e00542fdfdfce54585236b6b',5318144,0x8664),
 ('arm64','c1c264a71da910dc0616509b49d09defce841c49e640079f6647a29d3bc9a499',4921856,0xaa64)
]:
 d=P.Path('setup-bundle')/arch;m=read(d/'build-manifest.json');proof=read(d/'build-proof.json');ci=read(d/'ci-provenance.json')
 assert m['source_commit']==RELEASE and m['version']=='0.9.5' and m['architecture']==arch and m['hard_gate_ok'] and m['embedded_pack']['gate_ok'] and m['candidate_only'] and not m['published']
 assert m['embedded_pack']['sha256']=='c8bf41104df309bdfb4b149171354d844dea98170bd482b33d5799cd1ffed51f' and m['embedded_pack']['exact_occurrences']==1
 assert proof['source_commit']==ci['source_commit']==SOURCE and proof['architecture']==arch and proof['native_unit_tests']=='passed' and proof['dynamic_msvc_runtime'] is False and proof['startup_bench']=='passed'
 assert proof['exe']['sha256']==m['exe']['sha256']==exe_hash and proof['exe']['bytes']==m['exe']['bytes']==size
 exe=(d/m['exe']['name']).read_bytes();assert sha(exe)==exe_hash and len(exe)==size;verify_pe(exe,machine)
 license=(d/m['third_party_licenses']['name']).read_bytes();assert sha(license)==m['third_party_licenses']['sha256'] and len(license)==m['third_party_licenses']['bytes']
 official94=read(P.Path('setup-bundle')/'v094-build-manifest.json')
 assert official94['architectures'][arch]['license']['sha256']==sha(license) and official94['architectures'][arch]['license']['bytes']==len(license)
 base=f'CatCursor-Rust-v0.9.5-Windows-{arch}';setup=(d/(base+'-Setup.exe')).read_bytes()
 p=read(P.Path('proof-'+arch)/'setup-proof.json')
 assert p['source_commit']==SOURCE and p['architecture']==arch and p['version']=='0.9.5'
 assert p['setup_sha256']==sha(setup) and p['installed_sha256']==exe_hash and p['third_party_sha256']==sha(license)
 assert all(p[k] is True for k in ('native_startup','prefs_cache_preserved','owned_startup_removed','foreign_startup_preserved','mutex_blocked','wrong_arch_rejected','unmanaged_portable_rejected','english_install','chinese_install'))
 oldzip=(d/m['zip']['name']).read_bytes();assert sha(oldzip)==m['zip']['sha256'] and len(oldzip)==m['zip']['bytes']
 with zipfile.ZipFile(io.BytesIO(oldzip)) as z:
  assert z.testzip() is None and len(z.namelist())==len(set(z.namelist()))
  assert set(z.namelist())=={'CatCursorRust.exe','THIRD-PARTY-LICENSES.txt','LICENSE','NOTICE.md','README.txt','SHA256.txt'}
  assert z.read('CatCursorRust.exe')==exe and z.read('THIRD-PARTY-LICENSES.txt')==license
  members={n:z.read(n) for n in z.namelist()}
 members['README.txt']=P.Path('docs/RELEASE-v0.9.5.md').read_bytes()
 (out/(base+'.exe')).write_bytes(exe);(out/(base+'-Setup.exe')).write_bytes(setup);(out/f'THIRD-PARTY-LICENSES-{arch}.txt').write_bytes(license)
 with zipfile.ZipFile(out/(base+'.zip'),'w',zipfile.ZIP_DEFLATED,compresslevel=9) as z:
  for n,v in sorted(members.items()):
   i=zipfile.ZipInfo(n,(1980,1,1,0,0,0));i.compress_type=zipfile.ZIP_DEFLATED;i.external_attr=0o100644<<16
   z.writestr(i,v,compresslevel=9)
 with zipfile.ZipFile(out/(base+'.zip')) as z:
  assert z.testzip() is None and z.read('CatCursorRust.exe')==exe and z.read('THIRD-PARTY-LICENSES.txt')==license
 assert (out/(base+'.zip')).stat().st_size<=3800000
 report['architectures'][arch]={'pe_machine':f'0x{machine:04x}','exe':file(out/(base+'.exe')),'zip':file(out/(base+'.zip')),'setup':file(out/(base+'-Setup.exe')),'license':file(out/f'THIRD-PARTY-LICENSES-{arch}.txt'),'native_tests_passed':175,'setup_test':p,'candidate_artifact':ci}
(out/'build-manifest.json').write_text(json.dumps(report,indent=2)+'\n')
files=sorted(out.iterdir());assert len(files)==9
(out/'SHA256SUMS.txt').write_text(''.join(f'{sha(f.read_bytes())}  {f.name}\n' for f in files))
print((out/'SHA256SUMS.txt').read_text());print(json.dumps(report,indent=2))
