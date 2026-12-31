#!/usr/bin/env python3
"""Independent PawCursor v1.0.0 native ARM64 exact regression against immutable v0.9.4 evidence."""
import csv, hashlib, json, pathlib as P, re, sys
baseline=P.Path('evidence/v094-arm64-cross-arch-typed540.csv').read_bytes()
assert hashlib.sha256(baseline).hexdigest()=='9f5967a467d8081ac650c8b33b1cd6b9e1cc4556e1e73b6b604498fd8f18e5ab','baseline SHA mismatch'
with P.Path('evidence/v094-arm64-cross-arch-typed540.csv').open(encoding='utf-8-sig',newline='') as f: old=list(csv.DictReader(f))
def read(p):
    d=json.loads(P.Path(p).read_text(encoding='utf-8-sig'))
    assert d['samples']==len(d['rows'])==540 and d['sessions']==180
    assert d['newPackLoads']==0 and not d['packLoadedAfter']
    assert len({r['id'] for r in d['rows']})==540
    for r in d['rows']:
        for k in ('commandsSha256','typedD2dSha256','cropSha256'): assert re.fullmatch('[0-9a-f]{64}',r[k]),k
        assert isinstance(r['cropXYWH'],list) and len(r['cropXYWH'])==4
    return d
a,b=map(read,('evidence/first.json','evidence/repeat.json'))
assert len(old)==540 and len({r['id'] for r in old})==540
cols=('coat','kind','direction','frame','id','apiScale')
rows=[]
for prior,x,y in zip(old,a['rows'],b['rows'],strict=True):
    assert all(str(x[k])==prior[k] and x[k]==y[k] for k in cols),'row identity mismatch'
    r={k:x[k] for k in cols}
    for f in ('commandsSha256','typedD2dSha256','cropSha256','cropXYWH'):
        for label,source in (('v094_arm64',prior),('v100_arm64_first',x),('v100_arm64_repeat',y)):
            k=('arm64_'+f) if label=='v094_arm64' else f
            v=source[k];r[label+'_'+f]=json.loads(v) if f=='cropXYWH' and isinstance(v,str) else v
    r['same_arch_raw']=r['v094_arm64_commandsSha256']==x['commandsSha256']==y['commandsSha256']
    r['same_arch_typed']=r['v094_arm64_typedD2dSha256']==x['typedD2dSha256']==y['typedD2dSha256']
    r['same_arch_crop']=r['v094_arm64_cropSha256']==x['cropSha256']==y['cropSha256'] and r['v094_arm64_cropXYWH']==x['cropXYWH']==y['cropXYWH']
    r['arm_repeat_raw']=x['commandsSha256']==y['commandsSha256']
    r['v094_x64_typed']=prior['x64_typedD2dSha256']==x['typedD2dSha256']==y['typedD2dSha256']
    r['v094_x64_crop']=prior['x64_cropSha256']==x['cropSha256']==y['cropSha256'] and json.loads(prior['x64_cropXYWH'])==x['cropXYWH']==y['cropXYWH']
    r['v094_x64_raw']=prior['x64_commandsSha256']==x['commandsSha256']
    rows.append(r)
with P.Path('evidence/strict-comparison.csv').open('w',encoding='utf-8',newline='') as f:
    w=csv.DictWriter(f,fieldnames=list(rows[0]));w.writeheader();w.writerows(rows)
metrics=('same_arch_raw','same_arch_typed','same_arch_crop','arm_repeat_raw','v094_x64_typed','v094_x64_crop')
result={'samples':540,**{k:sum(r[k] for r in rows) for k in (*metrics,'v094_x64_raw')},
        'first_failures':[r for r in rows if not all(r[k] for k in metrics)][:20],
        'baseline_sha256':hashlib.sha256(baseline).hexdigest(),
        'comparison_csv_sha256':hashlib.sha256(P.Path('evidence/strict-comparison.csv').read_bytes()).hexdigest()}
result['ok']=all(result[k]==540 for k in metrics)
P.Path('evidence/strict-summary.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps(result,indent=2));sys.exit(0 if result['ok'] else 1)
