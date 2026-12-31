#!/usr/bin/env python3
"""Read native probe ledgers; exact D2D typed operands, native pixels, and ARM replay."""
import csv,json,pathlib as P,re,hashlib,sys
def read(p):
    d=json.loads(P.Path(p).read_text(encoding='utf-8-sig'))
    assert d['samples']==len(d['rows'])==540 and d['sessions']==180
    assert d['newPackLoads']==0 and not d['packLoadedAfter']
    assert len({r['id'] for r in d['rows']})==540
    for r in d['rows']:
        for k in ('commandsSha256','typedD2dSha256','cropSha256'):
            assert re.fullmatch('[0-9a-f]{64}',r[k]),k
        assert isinstance(r['cropXYWH'],list) and len(r['cropXYWH'])==4
    return d
a,b,c=map(read,('x64/first.json','arm64/first.json','arm64/repeat.json'))
cols=('coat','kind','direction','frame','id','apiScale')
rows=[]
for x,y,z in zip(a['rows'],b['rows'],c['rows'],strict=True):
    assert all(x[k]==y[k]==z[k] for k in cols),'row identity mismatch'
    row={k:x[k] for k in cols}
    for label,r in (('x64',x),('arm64',y),('arm64_repeat',z)):
        for f in ('commandsSha256','typedD2dSha256','cropSha256','cropXYWH'):row[label+'_'+f]=r[f]
    row.update(raw_equal=x['commandsSha256']==y['commandsSha256'],typed_equal=x['typedD2dSha256']==y['typedD2dSha256']==z['typedD2dSha256'],crop_equal=(x['cropSha256']==y['cropSha256']==z['cropSha256'] and x['cropXYWH']==y['cropXYWH']==z['cropXYWH']),arm_repeat_raw=y['commandsSha256']==z['commandsSha256'])
    rows.append(row)
with open('typed540-comparison.csv','w',encoding='utf-8',newline='') as f:
    w=csv.DictWriter(f,fieldnames=list(rows[0]));w.writeheader();w.writerows(rows)
result={'samples':540,'raw_cross_arch_exact':sum(r['raw_equal'] for r in rows),'typed_d2d_cross_arch_exact':sum(r['typed_equal'] for r in rows),'native_crop_cross_arch_exact':sum(r['crop_equal'] for r in rows),'arm64_raw_repeat_exact':sum(r['arm_repeat_raw'] for r in rows),'first_typed_or_crop_or_repeat_failures':[r for r in rows if not(r['typed_equal'] and r['crop_equal'] and r['arm_repeat_raw'])][:20],'comparison_csv_sha256':hashlib.sha256(P.Path('typed540-comparison.csv').read_bytes()).hexdigest()}
result['ok']=all(result[k]==540 for k in ('typed_d2d_cross_arch_exact','native_crop_cross_arch_exact','arm64_raw_repeat_exact'))
P.Path('typed540-summary.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps(result,indent=2));sys.exit(0 if result['ok'] else 1)
