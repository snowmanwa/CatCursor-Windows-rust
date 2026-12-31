#!/usr/bin/env python3
"""Verify all observed native cache ledgers. ARM64 representative scope only."""
import argparse,csv,hashlib,json,pathlib as P,re,sys
p=argparse.ArgumentParser();p.add_argument('--folder',type=P.Path,required=True);a=p.parse_args()
def read(p):return json.loads(p.read_text(encoding='utf-8-sig'))
COUNT={c:5192 if c in (0,1) else {12:5554,13:5531,14:5520}.get(c,1698) for c in range(15)}
def load(d):
    s=read(d/'summary.json')
    with (d/'frames.csv').open(encoding='utf-8-sig',newline='') as f:r=list(csv.DictReader(f))
    n=COUNT[s['coat']]
    assert n==s['frames']==s['exact']==len(r)==len({x['id'] for x in r})
    assert all(re.fullmatch('[a-f0-9]{64}',x['baked_bgra_sha256']) and x['baked_bgra_sha256']==x['live_bgra_sha256'] for x in r)
    return s,r
obs={'x64':{},'arm64':{}}
for arch,tgt in (('x64','x86_64'),('arm64','aarch64')):
    for d in a.folder.glob('bake-'+arch+'-*/coat-*'):
        s,r=load(d);c=s['coat'];assert s['architecture']==tgt and s['mode']=='cold'
        assert c not in obs[arch] and s['sidecar'] and s['pool_live_at_ready']==0
        obs[arch][c]=(s,r)
assert set(obs['x64'])==set(range(15)) and set(obs['arm64'])=={11,12}
lifecycle={}
for arch in obs:
    base=a.folder/('lifecycle-'+arch)
    old,_=load(base/'old')
    first,_=load(base/'migrate')
    hot,_=load(base/'warm')
    fixed,_=load(base/'repair')
    repeat,_=load(base/'warm-repeat')
    assert first['pool_chosen']==0 and first['pool_live_at_ready']==0
    assert hot['first_state']==repeat['first_state']==2 and hot['pool_chosen']==repeat['pool_chosen']==0
    assert len({s['pack_sha256'] for s in (old,first,hot,fixed,repeat)})==1
    assert len({s['frames_bgra_crop_sha256'] for s in (old,first,hot,fixed,repeat)})==1
    cancel=read(base/'cancel'/'summary.json')
    assert cancel['worker_observed'] and cancel['cancelled_without_publication']
    lifecycle[arch]={'original':old,'migration':first,'hot':hot,'repair':fixed,'hot_after_repair':repeat,'cancel':cancel}
cross={}
for c in (11,12):
    x=obs['x64'][c][1];y=obs['arm64'][c][1];assert len(x)==len(y)==COUNT[c]
    same=lambda a,b:all(a[k]==b[k] for k in ('id','width','height','x','y','baked_bgra_sha256'))
    mismatch=[{'x64':a,'arm64':b} for a,b in zip(x,y,strict=True) if not same(a,b)]
    cross[c]={'samples':len(x),'exact':len(x)-len(mismatch),'first_differences':mismatch[:6]}
n_x=sum(COUNT.values());n_arm=COUNT[11]+COUNT[12]
summary={'x64_all15_frames':n_x,'arm64_representative_frames':n_arm,'arm64_uncovered_coats':sorted(set(range(15))-{11,12}),
 'x64':{str(c):s for c,(s,_) in obs['x64'].items()},'arm64':{str(c):s for c,(s,_) in obs['arm64'].items()},
 'lifecycle':lifecycle,'cross_arch_representative':cross,'physical_win11_tested':False,
 'ok':all(r['exact']==r['samples'] for r in cross.values())}
(a.folder/'bake-summary.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps(summary,indent=2))
sys.exit(0 if summary['ok'] else 1)
