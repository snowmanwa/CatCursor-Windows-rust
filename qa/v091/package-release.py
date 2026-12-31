#!/usr/bin/env python3
"""Publish the exact native long-test executable; package public evidence without a rebuild."""
import csv,gzip,hashlib,io,json,os,pathlib,zipfile
P=pathlib.Path
SOURCE='0a5dd7812338c5eef736ac0130c4144288c88b01'
EXE='a5dca79cd850b55c89fd7ba395c99c2ae52d91cebf5b15331f757de572ec5719'
CAND_ZIP='64aad048f34485cd51fccd49d9a43b7dfc773369ec5c82544328994657021d9b'
N='CatCursor-Rust-v0.9.1-Windows-x64'
sha=lambda b:hashlib.sha256(b).hexdigest()
pins={'desktop.zip':'1a970300aad86f935093bab146762d288032ed5c924dd99beffd8a38f7b06b6b','fixed-ledger.zip':'ab76d3c142c51ea8eb0da87bf3de51fbbf1e29981a4ca36ee6a1604e6b95fe95','strict-shard-7.zip':'97f47ccf2c80511394bd53a0c1691b781d13e15dab30241f81e57a2d4f166c32','transient.zip':'15e05d3022a8ea8df91942c7f3032e21b4b4da3ea6b9d5d4210417203711c662','perf.zip':'047b22f7b48013f4248d0aa0e3ca98fb31e6ab7240733f2f54020ea26d4c8581'}
for name,want in pins.items(): assert sha(P('verified',name).read_bytes())==want,name
out=P('release-assets');out.mkdir(exist_ok=True)
with zipfile.ZipFile('verified/desktop.zip') as a:
 assert a.testzip() is None
 manifest=json.loads(a.read('candidate/build-manifest.json'))
 exe=a.read('candidate/CatCursor-Rust-v0.9.1-candidate-Windows-x64.exe')
 prior_zip=a.read('candidate/CatCursor-Rust-v0.9.1-candidate-Windows-x64.zip')
assert manifest['source_commit']==SOURCE and manifest['version']=='0.9.1'
assert manifest['exe']['sha256']==sha(exe)==EXE and manifest['exe']['bytes']==len(exe)==5056000 and exe[:2]==b'MZ'
assert manifest['zip']['sha256']==sha(prior_zip)==CAND_ZIP and len(prior_zip)==3462651
assert manifest['embedded_pack']['sha256']=='c8bf41104df309bdfb4b149171354d844dea98170bd482b33d5799cd1ffed51f'
(out/(N+'.exe')).write_bytes(exe)
with zipfile.ZipFile(io.BytesIO(prior_zip)) as z:
 assert z.testzip() is None and z.read('CatCursorRust.exe')==exe
 members={f:z.read(f) for f in z.namelist()}
members['README.txt']=P('docs/RELEASE-v0.9.1.md').read_bytes()
with zipfile.ZipFile(out/(N+'.zip'),'w',zipfile.ZIP_DEFLATED,compresslevel=9) as z:
 for f,b in members.items():
  info=zipfile.ZipInfo(f,(2026,12,31,0,0,0));info.compress_type=zipfile.ZIP_DEFLATED;info.external_attr=0o100644<<16
  z.writestr(info,b,compress_type=zipfile.ZIP_DEFLATED,compresslevel=9)
with zipfile.ZipFile(out/(N+'.zip')) as z: assert z.testzip() is None and z.read('CatCursorRust.exe')==exe
assert (out/(N+'.zip')).stat().st_size<=3800000
with zipfile.ZipFile('verified/fixed-ledger.zip') as z:
 s=json.loads(z.read('strict-aggregate/strict-summary.json'));raw=z.read('strict-aggregate/same-pack-strict3630.csv');recon=json.loads(z.read('reconstructed/reconstruction-summary.json'))
 assert s['strict_ok'] and s['samples']==s['exact_all_three']==3630 and not s['first_failures']
 assert sha(raw)==s['full_csv_sha256']=='b062cbd939d263c0ae3389aa0af0a568b9a2c0ecc6bd0c353242f01579afccf3'
 assert recon['both_full_csv_byte_identical']
 assert z.read('reconstructed/new-reconstructed.csv')==z.read('reconstructed/old-reconstructed.csv')
rows=list(csv.DictReader(io.StringIO(raw.decode('utf-8-sig'))))
assert len(rows)==3630 and len({r['sample_id'] for r in rows})==3630 and sorted(map(lambda r:int(r['manifest_index']),rows))==list(range(3630))
for r in rows:
 assert r['ok']=='True' and r['same_inputs']=='True' and r['errors']=='[]'
 for m in ('commands','raw600','crop'):assert r[f'v090_{m}_sha256']==r[f'fresh_cpp_{m}_sha256']==r[f'v091_{m}_sha256']
# Canonical gzip with an explicit neutral OS byte, independent of the Python platform.
b=gzip.compress(raw,mtime=0);b=b[:9]+bytes([255])+b[10:];assert gzip.decompress(b)==raw
(out/'v091-exact-3630.csv.gz').write_bytes(b)
with zipfile.ZipFile('verified/transient.zip') as z:
 tr=json.loads(z.read('transition-summary.json'));table=z.read('same-pack-transitions540.csv')
 assert tr['ok'] and tr['samples']==tr['exact']==540 and tr['native_crop_and_full_commands'] and not tr['first_failures']
 assert sha(table)==tr['sha256_ledger']=='fe02b5c379290029dcf1520257d67080a374eabb31a9a648b37e16bd8bade857'
 (out/'v091-exact-transitions540.csv').write_bytes(table)
with zipfile.ZipFile('verified/strict-shard-7.zip') as source,zipfile.ZipFile(out/'v091-native-pets.zip','w',zipfile.ZIP_DEFLATED,compresslevel=9) as z:
 pngs=sorted(f for f in source.namelist() if f.startswith('comparison/previews/') and f.endswith('.rust.png'));assert len(pngs)==15
 lines=[]
 for f in pngs:
  name=P(f).name;b=source.read(f)
  assert b[:8]==b'\x89PNG\r\n\x1a\n' and int.from_bytes(b[16:20],'big')==int.from_bytes(b[20:24],'big')==600
  raw_bgra=source.read(f.replace('.png','.bgra'));assert len(raw_bgra)==600*600*4 and raw_bgra==source.read(f.replace('.rust.png','.new.bgra'))
  z.writestr(name,b);lines.append(sha(b)+'  '+name)
  z.writestr(name.replace('.png','.bgra'),raw_bgra);lines.append(sha(raw_bgra)+'  '+name.replace('.png','.bgra'))
 z.writestr('SHA256SUMS.txt','\n'.join(lines)+'\n')
with zipfile.ZipFile('verified/perf.zip') as z:
 pm=json.loads(z.read('candidate-build.json'));p=json.loads(z.read('samepack/sustained.json'));plan=json.loads(z.read('samepack/plan.json'))
 assert pm==manifest and plan['candidateExeSha']==EXE and plan['pairsPerCpuMode']==18 and plan['coldPairs']==4 and not plan['shortOnly']
 a=p['results']['active60'];c=p['results']['normal-cold'];w=p['results']['baked-warm']
 assert p['noOutlierExclusion'] and all(p['results'][k]['all_fps_floor_ok'] and p['results'][k]['all_warm_memory_ok'] for k in ('active60','idle','baked-warm'))
 assert c['pairs']==4 and c['individual_passes']==4 and c['legacy_mean_s']==21.257302275 and c['candidate_mean_s']==9.784999375
 assert abs(a['legacy_cpu_one_core_pct']-12.650703422960241)<1e-9 and abs(a['candidate_cpu_one_core_pct']-12.154641440710273)<1e-9
 assert abs(w['candidate_private_weighted_mib']-14.586136972709248)<1e-9
info={'version':'0.9.1','source_commit':SOURCE,'release_commit':os.environ['GITHUB_SHA'],'upstream_commit':'1fa709d38b43c91bc812a41a4413201d40fef061','spec_commit':'583fa37d7279e24d60183fed1085a0430729fefe','native_ci_run':52903310095,'native_artifact_id':18303854110,'native_artifact_sha256':pins['desktop.zip'],'sustained_measurement_job':163785640916,'sustained_raw_artifact_id':18307508100,'sustained_raw_artifact_sha256':pins['perf.zip'],'strict_reverification_run':52905225032,'strict_samples':3630,'strict_matches':3630,'transition_exact_samples':540,'physical_win11_tested':False,'automatic_update_notification':False,'prerelease':False,'verified_build':manifest,'measured_optimizations':{'baseline':'v0.9.0 same official pack','runner':p['machine'],'cold_frames':5520,'cold_pairs':4,'cold_mean_seconds':[c['legacy_mean_s'],c['candidate_mean_s']],'active_cpu_pct_one_core':[a['legacy_cpu_one_core_pct'],a['candidate_cpu_one_core_pct']],'warm_private_mib':w['candidate_private_weighted_mib']}}
info['exe']={'name':N+'.exe','sha256':sha(exe),'bytes':len(exe)}
info['zip']={'name':N+'.zip','sha256':sha((out/(N+'.zip')).read_bytes()),'bytes':(out/(N+'.zip')).stat().st_size,'same_exact_executable':True}
(out/'build-manifest.json').write_text(json.dumps(info,indent=2)+'\n')
files=sorted(f for f in out.iterdir() if f.is_file() and f.name!='SHA256SUMS.txt')
(out/'SHA256SUMS.txt').write_text(''.join(f'{sha(f.read_bytes())}  {f.name}\n' for f in files),encoding='ascii')
print((out/'SHA256SUMS.txt').read_text())
