#!/usr/bin/env python3
"""Publish byte-identical native v0.9.3 candidate; verify CI provenance and evidence."""
import pathlib as pl, hashlib, json, zipfile, io, csv
P=pl.Path
sha=lambda x:hashlib.sha256(x).hexdigest()
SOURCE='a760ba426db214e48f1618744353388bebf8953a'
name='CatCursor-Rust-v0.9.3-Windows-x64'
candidate='CatCursor-Rust-v0.9.3-candidate-Windows-x64'
out=P('release-assets');out.mkdir()
with zipfile.ZipFile('candidate.zip') as z:
 assert z.testzip() is None
 m=json.loads(z.read('build-manifest.json'))
 exe=z.read(candidate+'.exe')
 oldzip=z.read(candidate+'.zip')
 assert m['source_commit']==SOURCE and m['version']=='0.9.3' and m['hard_gate_ok'] and m['candidate_only'] and not m['published']
 assert m['exe']['sha256']==sha(exe)=='a170cf73c79bcca16e46cc845268ddcefd561a1e38c54c1b909ec052d9124dba' and m['exe']['bytes']==len(exe)==5289984 and exe[:2]==b'MZ'
 assert m['zip']['sha256']==sha(oldzip) and m['zip']['bytes']==len(oldzip)
 assert m['embedded_pack']['sha256']=='c8bf41104df309bdfb4b149171354d844dea98170bd482b33d5799cd1ffed51f'
with zipfile.ZipFile('native.zip') as z:
 assert z.testzip() is None
 def read(suffix):
  names=[n for n in z.namelist() if n.endswith(suffix)]
  assert len(names)==1,names
  return z.read(names[0]).decode('utf-8-sig',errors='replace')
 log=read('cargo-test.log')
 assert 'test app::tray_shortcuts_and_native_menu_contract ... ok' in log
 import re
 counts=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',log)
 assert counts and max(int(x[0]) for x in counts)>=167,counts
 scroll=read('scroll/summary.txt')
 assert all(x in scroll for x in ('checkpoints=168','live_diff_cases=0','bad_click_cases=0')),scroll
with zipfile.ZipFile('render.zip') as z:
 assert z.testzip() is None
 summary=json.loads(z.read('transition-summary.json'))
 assert summary['samples']==summary['exact']==540 and summary['ok']
 table=z.read('same-pack-transitions540-v092.csv')
 assert sha(table)==summary['comparison_table_sha256']
 rows=list(csv.DictReader(io.StringIO(table.decode())))
 assert len(rows)==540 and all(r['ok']=='True' for r in rows)
 # The reused checker calls the candidate v092; label this release's actual candidate.
 table=table.replace(b'v092_',b'v093_')
(out/(name+'.exe')).write_bytes(exe)
with zipfile.ZipFile(io.BytesIO(oldzip)) as z:
 assert z.testzip() is None and z.read('CatCursorRust.exe')==exe
 members={n:z.read(n) for n in z.namelist()}
members['README.txt']=P('docs/RELEASE-v0.9.3.md').read_bytes()
with zipfile.ZipFile(out/(name+'.zip'),'w',zipfile.ZIP_DEFLATED,compresslevel=9) as z:
 for n,b in sorted(members.items()):
  i=zipfile.ZipInfo(n,(1980,1,1,0,0,0));i.compress_type=zipfile.ZIP_DEFLATED;i.external_attr=0o100644<<16
  z.writestr(i,b,compresslevel=9)
with zipfile.ZipFile(out/(name+'.zip')) as z:
 assert z.testzip() is None and z.read('CatCursorRust.exe')==exe
newzip=(out/(name+'.zip')).read_bytes();assert len(newzip)<=3800000
m['candidate_zip']=m['zip']
m['zip']={'name':name+'.zip','sha256':sha(newzip),'bytes':len(newzip),'members':sorted(members)}
m['exe']['name']=name+'.exe'
m['candidate_only']=False;m['published']=True
m['qa_run']=52932204376;m['release_commit']=__import__('os').environ['GITHUB_SHA']
(out/'build-manifest.json').write_text(json.dumps(m,indent=2)+'\n')
(out/'v093-exact-transitions540.csv').write_bytes(table)
(out/'v093-qa-summary.json').write_text(json.dumps({'run_id':52932204376,'source_commit':SOURCE,'native_windows_passed':max(int(x[0]) for x in counts),'native_tray_contract':True,'scroll':scroll.strip(),'render_exact':540,'hardware_win11_tested':False,'complete_public_upgrade_tested':False},indent=2)+'\n')
files=sorted(out.iterdir())
(out/'SHA256SUMS.txt').write_text(''.join(f'{sha(f.read_bytes())}  {f.name}\n' for f in files))
print((out/'SHA256SUMS.txt').read_text())
print('EXE',len(exe),'ZIP',len(newzip),'native windows tests',counts)
