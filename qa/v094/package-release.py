#!/usr/bin/env python3
"""Verify exact tested app and installer artifacts, then prepare public files."""
import pathlib as P, hashlib, json, zipfile, io, os, struct, re
sha=lambda b:hashlib.sha256(b).hexdigest()
ROOT=P.Path
SOURCE='29035a38b40c80079365504631257c638f52bea6'
X64_NATIVE=52938389762
ARM_NATIVE=52939636572
X64_SETUP=52939584079
ARM_SETUP=52939806499
TYPED_RUN=52938467754
out=ROOT('release-assets');out.mkdir()
report={'version':'0.9.4','source_commit':SOURCE,'release_commit':os.environ['GITHUB_SHA'],'native_runs':{'x64':X64_NATIVE,'arm64':ARM_NATIVE},'setup_runs':{'x64':X64_SETUP,'arm64':ARM_SETUP},'typed_run':TYPED_RUN,'architectures':{}}
def filesize(p):
 b=p.read_bytes();return {'name':p.name,'sha256':sha(b),'bytes':len(b)}
def get_log(z,suffix):
 names=[n for n in z.namelist() if n.endswith(suffix)]
 assert len(names)==1,names
 return z.read(names[0]).decode('utf-8-sig',errors='replace')
def pe(b,machine):
 assert len(b)>=64 and b[:2]==b'MZ'
 off=struct.unpack_from('<I',b,60)[0]
 assert 64<=off<=len(b)-26 and b[off:off+4]==bytes([80,69,0,0])
 assert struct.unpack_from('<H',b,off+4)[0]==machine and struct.unpack_from('<H',b,off+24)[0]==0x20b
 f=struct.unpack_from('<H',b,off+22)[0];assert f&2 and not f&0x2000
for arch,machine in [('x64',0x8664),('arm64',0xaa64)]:
 d=arch+'/'
 with zipfile.ZipFile(f'setup-bundle-{arch}.zip') as z:
  assert z.testzip() is None
  m=json.loads(z.read(d+'build-manifest.json'))
  b=json.loads(z.read(d+'setup-build-proof.json').decode('utf-8-sig'))
  ci=json.loads(z.read(d+'ci-provenance.json'))
  assert m['source_commit']==SOURCE and m['architecture']==arch and m['version']=='0.9.4' and m['hard_gate_ok'] and m['candidate_only'] and not m['published']
  assert ci['source_commit']==SOURCE and ci['native_run']==(X64_NATIVE if arch=='x64' else ARM_NATIVE)
  assert m['embedded_pack']['sha256']=='c8bf41104df309bdfb4b149171354d844dea98170bd482b33d5799cd1ffed51f' and m['embedded_pack']['gate_ok'] and m['embedded_pack']['exact_occurrences']==1
  exe=z.read(d+m['exe']['name']);oldzip=z.read(d+m['zip']['name']);license=z.read(d+m['third_party_licenses']['name'])
  assert len(exe)==m['exe']['bytes'] and sha(exe)==m['exe']['sha256'];pe(exe,machine)
  assert len(oldzip)==m['zip']['bytes'] and sha(oldzip)==m['zip']['sha256']
  assert len(license)==m['third_party_licenses']['bytes'] and sha(license)==m['third_party_licenses']['sha256']
  base=f'CatCursor-Rust-v0.9.4-Windows-{arch}';setup=z.read(d+base+'-Setup.exe')
  assert b['source_commit']==SOURCE and b['architecture']==arch and b['exe_sha256']==sha(exe) and b['third_party_sha256']==sha(license) and b['setup_sha256']==sha(setup) and b['setup_bytes']==len(setup)
  if arch=='arm64':assert z.read('x64/CatCursor-Rust-v0.9.4-Windows-x64-Setup.exe')==(out/'CatCursor-Rust-v0.9.4-Windows-x64-Setup.exe').read_bytes()
 with zipfile.ZipFile(f'setup-proof-{arch}.zip') as z:
  assert z.testzip() is None
  p=json.loads(z.read('setup-proof.json').decode('utf-8-sig'))
  assert p['source_commit']==SOURCE and p['architecture']==arch and p['version']=='0.9.4'
  assert p['setup_sha256']==sha(setup) and p['installed_sha256']==sha(exe) and p['third_party_sha256']==sha(license)
  assert all(p[k] is True for k in ('native_startup','prefs_cache_preserved','owned_startup_removed','foreign_startup_preserved','mutex_blocked','unmanaged_portable_rejected','english_install','chinese_install'))
  if arch=='arm64':assert p['wrong_arch_rejected'] is True
  else:
   with zipfile.ZipFile('wrong-arch-x64.zip') as wrong:
    q=json.loads(wrong.read('wrong-arch-proof.json').decode('utf-8-sig'))
   assert q['wrong_arch_rejected'] is True and q['native_os']=='x64' and q['exit_code']!=0
   p['wrong_arch_rejected_independent_job']=q
 with zipfile.ZipFile(f'native-{arch}.zip') as z:
  tests=get_log(z,'cargo-test.log')
  counts=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',tests)
  assert counts and max(int(i[0]) for i in counts)>=169
  assert 'test app::tray_shortcuts_and_native_menu_contract ... ok' in tests
  assert 'update_download::tests::separate_architecture_assets_fail_closed ... ok' in tests
  assert 'update_install::tests::installer_rejects_other_architecture ... ok' in tests
  live=get_log(z,'native-live.log')
  assert 'TITLE_ICON_NATIVE_PASS' in live and 'PASS native 15 coat live' in live
  if arch=='x64':
   assert get_log(z,'scroll.log').count('TITLE_ICON_DPI_PASS:')==24
   scroll=get_log(z,'scroll/summary.txt').strip()
   assert all(t in scroll for t in ('checkpoints=168','live_diff_cases=0','bad_click_cases=0'))
  else:
   with zipfile.ZipFile('arm-scroll.zip') as az:
    slog=get_log(az,'scroll.log')
   assert 'native QA crop occluded' in slog and 'windows.ui.core.corewindow' in slog
   scroll='NOT VERIFIED: Windows 11 ARM runner system CoreWindow occluded live desktop capture; native settings operation and window screenshots passed. Owner approved retaining ARM64 with this stated limit.'
   (out/'v094-arm64-scroll-environment.txt').write_text(scroll+'\n'+next(line for line in slog.splitlines() if 'native QA crop occluded' in line)+'\n')
 (out/(base+'.exe')).write_bytes(exe)
 (out/(base+'-Setup.exe')).write_bytes(setup)
 (out/f'THIRD-PARTY-LICENSES-{arch}.txt').write_bytes(license)
 with zipfile.ZipFile(io.BytesIO(oldzip)) as z:
  assert z.testzip() is None and len(z.namelist())==len(set(z.namelist()))
  assert set(z.namelist())=={'CatCursorRust.exe','THIRD-PARTY-LICENSES.txt','LICENSE','NOTICE.md','README.txt','SHA256.txt'}
  assert z.read('CatCursorRust.exe')==exe and z.read('THIRD-PARTY-LICENSES.txt')==license
  members={n:z.read(n) for n in z.namelist()}
 members['README.txt']=ROOT('docs/RELEASE-v0.9.4.md').read_bytes()
 with zipfile.ZipFile(out/(base+'.zip'),'w',zipfile.ZIP_DEFLATED,compresslevel=9) as z:
  for n,v in sorted(members.items()):
   i=zipfile.ZipInfo(n,(1980,1,1,0,0,0));i.compress_type=zipfile.ZIP_DEFLATED;i.external_attr=0o100644<<16
   z.writestr(i,v,compresslevel=9)
 with zipfile.ZipFile(out/(base+'.zip')) as z:
  assert z.testzip() is None and z.read('CatCursorRust.exe')==exe and z.read('THIRD-PARTY-LICENSES.txt')==license
 assert (out/(base+'.zip')).stat().st_size<=3800000
 report['architectures'][arch]={'pe_machine':m['pe_machine'],'exe':filesize(out/(base+'.exe')),'zip':filesize(out/(base+'.zip')),'tested_candidate_zip':m['zip'],'setup':filesize(out/(base+'-Setup.exe')),'license':filesize(out/f'THIRD-PARTY-LICENSES-{arch}.txt'),'native_tests_passed':max(int(i[0]) for i in counts),'live_scroll':scroll,'setup_test':p,'candidate_artifact':ci}
assert report['architectures']['x64']['setup_test']['wrong_arch_rejected_independent_job']['setup_sha256']==report['architectures']['arm64']['setup']['sha256']
with zipfile.ZipFile('typed-report.zip') as z:
 assert z.testzip() is None
 s=json.loads(z.read('typed540-summary.json'));t=z.read('typed540-comparison.csv')
 assert s['samples']==540 and s['raw_cross_arch_exact']==275 and s['typed_d2d_cross_arch_exact']==540 and s['native_crop_cross_arch_exact']==540 and s['arm64_raw_repeat_exact']==540 and s['ok'] and not s['first_typed_or_crop_or_repeat_failures']
 assert sha(t)==s['comparison_csv_sha256']=='9f5967a467d8081ac650c8b33b1cd6b9e1cc4556e1e73b6b604498fd8f18e5ab'
 (out/'v094-arm64-cross-arch-typed540.csv').write_bytes(t)
 (out/'v094-arm64-cross-arch-summary.json').write_text(json.dumps(s,indent=2)+'\n')
 report['cross_arch_render']=s
 report['cross_arch_render']['source_commit']='bf930c679035c6aed41a383fd59af7a663b89328'
 report['cross_arch_render']['diagnostic_commit']='50a9af759b719d281be7fdcb04d77305fe11c665'
with zipfile.ZipFile('x64-render.zip') as z:
 assert z.testzip() is None
 s=json.loads(z.read('transition-summary.json'));t=z.read('same-pack-transitions540-v092.csv')
 assert s['samples']==s['exact']==540 and s['ok'] and sha(t)==s['comparison_table_sha256']
 (out/'v094-x64-exact-transitions540.csv').write_bytes(t.replace(b'v092_',b'v094_'))
 report['x64_strict']=s
report['physical_windows_tested']=False
report['public_future_arm64_self_update_tested']=False
(out/'build-manifest.json').write_text(json.dumps(report,indent=2)+'\n')
files=sorted(out.iterdir())
(out/'SHA256SUMS.txt').write_text(''.join(f'{sha(f.read_bytes())}  {f.name}\n' for f in files))
print((out/'SHA256SUMS.txt').read_text())
print(json.dumps(report,indent=2))
