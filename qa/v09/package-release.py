#!/usr/bin/env python3
"""Publish only the byte-identical native CI executable; rebuild wrapper documentation only."""
import csv,gzip,hashlib,io,json,os,pathlib,zipfile
P=pathlib.Path
SOURCE='a10341b26ecb7ed0cf2c7d4b24a341e53d29470d'
EXE='583fcce6b989572e03d1e06f0de8b5dd80acd4396f616d3f0fdd27aac72295ca'
CAND_ZIP='c95e8b68ff55f8e8f7ab34768abbf9e6137a2ea951a20d32ad737ef695a1584b'
N='CatCursor-Rust-v0.9.0-Windows-x64'
sha=lambda b:hashlib.sha256(b).hexdigest()
out=P('release-assets')
out.mkdir(exist_ok=True)
with zipfile.ZipFile('verified/v09-desktop-app.zip') as a:
    assert a.testzip() is None
    manifest=json.loads(a.read('candidate/build-manifest.json').decode('utf-8-sig'))
    exe=a.read('candidate/CatCursor-Rust-v0.9.0-candidate-Windows-x64.exe')
    prior_zip=a.read('candidate/CatCursor-Rust-v0.9.0-candidate-Windows-x64.zip')
assert manifest['source_commit']==SOURCE and manifest['version']=='0.9.0'
assert manifest['exe']['sha256']==sha(exe)==EXE and manifest['exe']['bytes']==len(exe)==5020160 and exe[:2]==b'MZ'
assert manifest['zip']['sha256']==sha(prior_zip)==CAND_ZIP
(out/(N+'.exe')).write_bytes(exe)
with zipfile.ZipFile(io.BytesIO(prior_zip)) as z:
    assert z.testzip() is None and z.read('CatCursorRust.exe')==exe
    members={f:z.read(f) for f in z.namelist()}
members['README.txt']=P('docs/RELEASE-v0.9.0.md').read_bytes()
with zipfile.ZipFile(out/(N+'.zip'),'w',zipfile.ZIP_DEFLATED,compresslevel=9) as z:
    for f,b in members.items():
        info=zipfile.ZipInfo(f,(2026,12,31,0,0,0))
        info.compress_type=zipfile.ZIP_DEFLATED
        info.external_attr=0o100644<<16
        z.writestr(info,b,compress_type=zipfile.ZIP_DEFLATED,compresslevel=9)
with zipfile.ZipFile(out/(N+'.zip')) as z:
    assert z.testzip() is None and z.read('CatCursorRust.exe')==exe
assert (out/(N+'.zip')).stat().st_size<=3800000
# Collect every actual strict row. Old-vs-new columns are historical, not the acceptance criterion.
rows=[]
for i in range(8):
    with zipfile.ZipFile(f'verified/v09-strict-shard-{i}.zip') as z:
        assert z.testzip() is None
        rows.extend(csv.DictReader(io.StringIO(z.read('comparison/report.csv').decode('utf-8-sig'))))
assert len(rows)==3630 and len({r['sample_id'] for r in rows})==3630
assert sorted(int(r['manifest_index']) for r in rows)==list(range(3630))
for r in rows:
    assert all(r[k]=='True' for k in ('new_to_rust_commands_match','new_to_rust_raw600_match','new_to_rust_crop_match','new_to_rust_match')),r['sample_id']
    assert r.get('errors') in ('[]',''),r['sample_id']
rows.sort(key=lambda r:int(r['manifest_index']))
s=io.StringIO(newline='')
w=csv.DictWriter(s,list(rows[0]));w.writeheader();w.writerows(rows)
(out/'v09-exact-3630.csv.gz').write_bytes(gzip.compress(s.getvalue().encode('utf-8'),mtime=0))
with zipfile.ZipFile('verified/v09-strict-shard-7.zip') as source,zipfile.ZipFile(out/'v09-native-pets.zip','w',zipfile.ZIP_DEFLATED,compresslevel=9) as z:
    pngs=sorted(f for f in source.namelist() if f.startswith('comparison/previews/') and f.endswith('.rust.png'))
    assert len(pngs)==15
    lines=[]
    for f in pngs:
        name=P(f).name
        b=source.read(f)
        assert b[:8]==b'\x89PNG\r\n\x1a\n' and int.from_bytes(b[16:20],'big')==int.from_bytes(b[20:24],'big')==600
        raw=source.read(f.replace('.png','.bgra'))
        assert len(raw)==600*600*4
        assert raw==source.read(f.replace('.rust.png','.new.bgra'))
        z.writestr(name,b);lines.append(sha(b)+'  '+name)
        # Preserve original raw exact pixels too.
        z.writestr(name.replace('.png','.bgra'),raw);lines.append(sha(raw)+'  '+name.replace('.png','.bgra'))
    z.writestr('SHA256SUMS.txt','\n'.join(lines)+'\n')
info={'version':'0.9.0','source_commit':SOURCE,'release_commit':os.environ['GITHUB_SHA'],'upstream_commit':'1fa709d38b43c91bc812a41a4413201d40fef061','spec_commit':'583fa37d7279e24d60183fed1085a0430729fefe','native_ci_run':52889737026,'sustained_test_run':52892551069,'native_artifact_id':18299208046,'native_artifact_sha256':sha(P('verified/v09-desktop-app.zip').read_bytes()),'strict_samples':3630,'strict_matches':3630,'transition_exact_samples':540,'physical_win11_tested':False,'automatic_update_notification':False,'prerelease':False,'verified_build':manifest}
info['exe']={'name':N+'.exe','sha256':sha(exe),'bytes':len(exe)}
info['zip']={'name':N+'.zip','sha256':sha((out/(N+'.zip')).read_bytes()),'bytes':(out/(N+'.zip')).stat().st_size,'same_exact_executable':True}
(out/'build-manifest.json').write_text(json.dumps(info,indent=2)+'\n')
files=sorted(f for f in out.iterdir() if f.is_file())
(out/'SHA256SUMS.txt').write_text(''.join(f'{sha(f.read_bytes())}  {f.name}\n' for f in files),encoding='ascii')
print((out/'SHA256SUMS.txt').read_text())
