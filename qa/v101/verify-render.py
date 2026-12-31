#!/usr/bin/env python3
"""Read-only release oracle; independent native v1.0.1 outputs, never replay.
Run on actual Windows binaries. The pinned public historical data is consumed
only by the verifier, not the production engine or the Rust probe."""
import argparse, collections, csv, gzip, hashlib, io, json, pathlib as P, re, sys
from urllib.request import urlopen
SHA=lambda b:hashlib.sha256(b).hexdigest()
BASE='https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/'
ORACLE={
 'strict':('v0.9.0/v09-exact-3630.csv.gz','2ed831917d117398de73b5fab0903283a9789450542250d1bcc792f655531a61'),
 'transition':('v0.9.4/v094-arm64-cross-arch-typed540.csv','9f5967a467d8081ac650c8b33b1cd6b9e1cc4556e1e73b6b604498fd8f18e5ab'),
}
KEYS=('coat','kind','direction','frame','id','apiScale')
MODES=('commands_sha256','raw600_sha256','crop_sha256')
FIELDS=('sample_id','group','coat_index','skin','clip_kind','action','direction_index','direction_count','frame_index','frame_count','normalized_time','time_seconds','yaw_radians','yaw_degrees','api_scale','effective_draw_scale','global_opacity','source_kind','source_direction','source_frame','blend_alpha')
def oracle(kind,folder):
    part,want=ORACLE[kind];f=folder/part.split('/')[-1]
    if not f.exists():
        with urlopen(BASE+part,timeout=90) as r:raw=r.read(25_000_001)
        assert len(raw)<=25_000_000,'oversized oracle'
        assert SHA(raw)==want,'public oracle compressed/raw SHA mismatch'
        f.write_bytes(raw)
    raw=f.read_bytes();assert SHA(raw)==want,'immutable oracle SHA mismatch'
    if kind=='strict':
        raw=gzip.decompress(raw)
        assert SHA(raw)=='9aa340b062d994e48b90d7357b02fd834da7c85054c24adb64876682b1ecbd0f'
    return list(csv.DictReader(io.StringIO(raw.decode('utf-8-sig'),newline='')))
def strict_rows(folder):
    rows=oracle('strict',folder)
    assert len(rows)==len({r['sample_id'] for r in rows})==3630
    groups=collections.Counter(r['group'] for r in rows)
    assert groups['golden108']==1620 and groups['loading-extension']==270 and groups['preview']==15
    for r in rows:
        for field in FIELDS: assert field in r,field
        for m in MODES:
            assert re.fullmatch('[a-f0-9]{64}',r['rust_'+m]),(r['sample_id'],m)
            # The archived C++ is the new pack v1.9 reference. Old v1.8.2
            # differences are intentionally not a regression criterion.
            assert r['rust_'+m]==r['new_'+m],(r['sample_id'],m,'published C++ != published Rust')
    return rows
def read_jsonl(p):
    return [json.loads(x) for x in P.Path(p).read_text(encoding='utf-8-sig').splitlines() if x.strip()]
def write_jsonl(p,rows):
    p.write_text(''.join(json.dumps(r,ensure_ascii=True,allow_nan=False)+'\n' for r in rows),encoding='utf-8')
def strict_input(row,index):
    x={'sample_id':row['sample_id'],'index':index,'coat':int(row['coat_index']),
       'kind':int(row['clip_kind']),'direction':int(row['direction_index']),
       'frame':int(row['frame_index']),'scale':float(row['api_scale'])}
    if row['source_kind']!='':
        x['source']=[int(row[k]) for k in ('source_kind','source_direction','source_frame')]+[float(row['blend_alpha'])]
    return x
def shard_indices(i,n):
    assert n in range(1,17) and 0<=i<n
    return list(range(i,3630,n))
def write_report(folder,rows,summary):
    assert rows
    path=folder/'comparison.csv';fields=list(dict.fromkeys(k for r in rows for k in r))
    with path.open('w',encoding='utf-8',newline='') as f:
        w=csv.DictWriter(f,fieldnames=fields);w.writeheader()
        for r in rows:w.writerow({k:json.dumps(v,separators=(',',':')) if isinstance(v,(list,dict)) else v for k,v in r.items()})
    summary.update(comparison_sha256=SHA(path.read_bytes()),physical_win11_tested=False)
    (folder/'summary.json').write_text(json.dumps(summary,indent=2)+'\n',encoding='utf-8')
    print(json.dumps(summary,indent=2))
def strict_compare(folder,shard,count):
    rows=strict_rows(folder);indices=shard_indices(shard,count)
    actual=read_jsonl(folder/'actual.jsonl');assert len(actual)==len(indices)
    out=[];fail=[]
    for idx,a in zip(indices,actual,strict=True):
        b=rows[idx];assert a['index']==idx and a['sample_id']==b['sample_id'] and a['scale']==float(b['api_scale'])
        o={'index':idx,**{k:b[k] for k in FIELDS}}
        good=True
        for m in MODES:
            prior=b['rust_'+m];now=a.get(m)
            o['upstream_cpp_'+m]=b['new_'+m];o['released_rust_'+m]=prior;o['candidate_'+m]=now
            if now!=prior:good=False
        o['candidate_crop_xywh']=a['cropXYWH'];o['ok']=good
        if not good:fail.append(strict_input(b,idx))
        out.append(o)
    write_jsonl(folder/'failed-inputs.jsonl',fail)
    write_report(folder,out,{'scope':'candidate fresh x64 vs pinned historical C++/Rust exact oracle','shard':shard,'shards':count,'expected_samples':len(indices),'exact':len(indices)-len(fail),'ok':not fail,'first_failures':[o for o in out if not o['ok']][:6]})
    return 0 if not fail else 1
def transitions(folder,arch):
    old=oracle('transition',folder);actual=read_jsonl(folder/'first.jsonl')
    assert len(old)==len(actual)==540 and len({r['id'] for r in actual})==540
    repeat=read_jsonl(folder/'repeat.jsonl') if arch=='arm64' else None
    if repeat:assert len(repeat)==540
    out=[]
    for i,(b,a) in enumerate(zip(old,actual,strict=True)):
        o={k:a[k] for k in KEYS}
        assert all(str(a[k])==b[k] for k in KEYS),('transition sample drift',i,a,b)
        for key in ('commandsSha256','typedD2dSha256','cropSha256'):
            want=b[arch+'_'+key];assert re.fullmatch('[a-f0-9]{64}',want)
            o['released_'+key]=want;o['candidate_'+key]=a[key]
        o['released_cropXYWH']=json.loads(b[arch+'_cropXYWH']);o['candidate_cropXYWH']=a['cropXYWH']
        o['same_arch_raw']=o['released_commandsSha256']==o['candidate_commandsSha256']
        o['typed_equal']=o['released_typedD2dSha256']==o['candidate_typedD2dSha256']
        o['crop_equal']=o['released_cropSha256']==o['candidate_cropSha256'] and o['released_cropXYWH']==o['candidate_cropXYWH']
        o['candidate_raw600_sha256']=a['raw600_sha256']
        if repeat:
            r=repeat[i];assert all(r[k]==a[k] for k in KEYS)
            o['raw_repeat']=all(a[k]==r[k] for k in ('commandsSha256','typedD2dSha256','cropSha256','cropXYWH','raw600_sha256'))
        else:o['raw_repeat']=None
        o['ok']=all(o[k] for k in ('same_arch_raw','typed_equal','crop_equal')) and o['raw_repeat'] is not False
        out.append(o)
    failed=[r for r in out if not r['ok']]
    write_report(folder,out,{'scope':'540 same-architecture exact historical transitions; new raw600 plus ARM repeat','architecture':arch,'samples':540,'exact':540-len(failed),'ok':not failed,'first_failures':failed[:6]})
    return 0 if not failed else 1
def aggregate(folder):
    reports=list(folder.glob('strict-*/summary.json'))
    if not reports:raise ValueError('No strict reports')
    parsed=[json.loads(p.read_text()) for p in reports]
    expected=parsed[0]['shards']
    assert len(parsed)==expected and {r['shard'] for r in parsed}==set(range(expected))
    rows=[]
    for p in reports:
        r=json.loads(p.read_text());f=p.parent/'comparison.csv'
        assert SHA(f.read_bytes())==r['comparison_sha256']
        with f.open(encoding='utf-8',newline='') as z:rows.extend(csv.DictReader(z))
    assert len(rows)==3630 and {int(x['index']) for x in rows}==set(range(3630))
    rows.sort(key=lambda r:int(r['index']))
    x=read_jsonl(folder/'transition-x64'/'first.jsonl');a=read_jsonl(folder/'transition-arm64'/'first.jsonl')
    assert len(x)==len(a)==540
    cross=[]
    for l,r in zip(x,a,strict=True):
        assert all(l[k]==r[k] for k in KEYS)
        row={k:l[k] for k in KEYS}
        row.update(raw_cross=l['commandsSha256']==r['commandsSha256'],typed_equal=l['typedD2dSha256']==r['typedD2dSha256'],
                   crop_equal=l['cropSha256']==r['cropSha256'] and l['cropXYWH']==r['cropXYWH'],
                   raw600_equal=l['raw600_sha256']==r['raw600_sha256'])
        cross.append(row)
    with (folder/'cross-arch.csv').open('w',encoding='utf-8',newline='') as f:
        w=csv.DictWriter(f,fieldnames=list(cross[0]));w.writeheader();w.writerows(cross)
    exact=sum(r['ok']=='True' for r in rows)
    cross_counts={k:sum(r[k] for r in cross) for k in ('raw_cross','typed_equal','crop_equal','raw600_equal')}
    local=[json.loads((folder/('transition-'+arch)/'summary.json').read_text()) for arch in ('x64','arm64')]
    ok=exact==3630 and all(r['ok'] for r in local) and all(cross_counts[k]==540 for k in ('typed_equal','crop_equal','raw600_equal'))
    write_report(folder,rows,{'scope':'fresh native strict regression combined; raw cross-ISA low-bit differences explicitly reported','samples':len(rows),'strict_exact':exact,'cross_arch':cross_counts,'transition_same_arch':local,'ok':ok})
    return 0 if ok else 1
def main():
    p=argparse.ArgumentParser();p.add_argument('mode',choices=['prepare','strict','transitions','aggregate'])
    p.add_argument('--folder',type=P.Path,required=True);p.add_argument('--shard',type=int,default=0);p.add_argument('--shards',type=int,default=1)
    p.add_argument('--arch',choices=['x64','arm64'],default='x64');a=p.parse_args()
    a.folder.mkdir(parents=True,exist_ok=True)
    if a.mode=='prepare':
        rows=strict_rows(a.folder)
        write_jsonl(a.folder/'inputs.jsonl',[strict_input(rows[i],i) for i in shard_indices(a.shard,a.shards)])
        return 0
    if a.mode=='strict':return strict_compare(a.folder,a.shard,a.shards)
    if a.mode=='transitions':return transitions(a.folder,a.arch)
    return aggregate(a.folder)
if __name__=='__main__':sys.exit(main())
