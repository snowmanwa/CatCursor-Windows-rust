#!/usr/bin/env python3
"""v1.1 exact-EXE independent predeclared same-machine comparisons."""
import argparse,csv,json,pathlib as P,re,statistics as S,sys
p=argparse.ArgumentParser();p.add_argument('--root',type=P.Path,required=True);a=p.parse_args()
def load(p):return json.loads(p.read_text(encoding='utf-8-sig'))
plan=load(a.root/'plan.json');seed=load(a.root/'seed.json');assert plan['normal_groups']==4 and plan['normal_measure_seconds']==48
def weighted(rows,key):
    span=float(rows[-1]['elapsed_s'])-float(rows[0]['elapsed_s']);assert span>=46
    return sum((float(r['elapsed_s'])-float(l['elapsed_s']))*(float(l[key])+float(r[key]))/2 for l,r in zip(rows,rows[1:]))/span
def pin(who):return plan['baseline_sha'] if who=='baseline' else plan['candidate_sha']
normal=[]
for i,order in enumerate((('baseline','classic','enhanced'),('enhanced','classic','baseline'),('classic','baseline','enhanced'),('enhanced','baseline','classic')),1):
  for who in order:
    folder=a.root/f'normal/pair-{i}/{who}';r=load(folder/'result.json');m=r['motion']
    assert r['binary_sha']==pin(who) and r['pack_sha']==seed['pack_sha'] and r['side_sha']==seed['side_sha']
    assert r['version']==who and r['order']==list(order) and r['pair']==i and r['profile_interaction']==(who=='enhanced')
    assert 48<=m['EffectiveSeconds']<50 and m['WarmSeconds']==12 and m['ExpectedMotionTicks']==2880
    assert m['ActualMotionTicks']>=2736 and m['MatchedCursorTicks']>=.99*m['ActualMotionTicks']
    assert m['VisibleLayerTicks']>=.95*m['ActualMotionTicks'] and m['LayerBoundsChanges']>=240
    assert m['CursorRestored'] and m['OwnedProcessClosed'] and m['ControlTimeouts']==0 and m['MaxChildCount']==0
    with (folder/'samples.csv').open(encoding='utf-8-sig',newline='') as f: rows=list(csv.DictReader(f))
    assert len(rows)==m['Samples']>=47 and all(int(r['children'])==0 and float(r['control_ping_ms'])>=0 for r in rows)
    cpu=((m['EndKernel100ns']-m['StartKernel100ns'])+(m['EndUser100ns']-m['StartUser100ns']))/1e7
    assert abs(cpu-m['CpuSeconds'])<1e-9
    normal.append(dict(pair=i,version=who,effective_s=m['EffectiveSeconds'],cpu_s=cpu,cpu_one_core_pct=100*cpu/m['EffectiveSeconds'],
      private_mib=weighted(rows,'private_bytes')/1048576,peak_private_mib=max(int(r['private_bytes']) for r in rows)/1048576,
      working_mib=weighted(rows,'working_bytes')/1048576,read_ops=m['EndReadOperations']-m['StartReadOperations'],
      pose_motion_proxy_hz=m['MotionPresentationUpdatesPerSecond'],verified_ticks=m['MatchedCursorTicks'],missed_ticks=m['MissedMotionTicks']))
assert len(normal)==12
controlled=[]
for phase in ('active60','baked-warm','idle','sleep-wake'):
  for i in range(1, (2 if phase in ('idle','sleep-wake') else 4)+1):
    for who in ('baseline','classic'):
      folder=a.root/f'controlled/{phase}/pair-{i}/{who}'
      machine=load(folder/'machine.json');assert machine['exe_sha256']==pin(who)
      rows=load(folder/'summary.json');rows=[rows] if isinstance(rows,dict) else rows
      [s]=[r for r in rows if r['phase']==phase]
      assert s['exe_sha256']==pin(who) and s['samples']>=2 and s['sampled_wall_seconds']>0 and s['control_ping']['timeouts']==0
      if phase=='baked-warm':
        pack=load(folder/'benchmark-warm-prepare/baked-pack.json');assert pack['sha256']==seed['pack_sha'] and s['metadata']['actual_baked_state']==2
        assert load(folder/'benchmark-warm-prepare/warm-cache-unchanged.json')['unchanged']
      tx=s['metadata']['benchmark_text']
      def val(k):
        m=re.search(r'(?:^|\s)'+k+r'\s+([0-9.]+)\b',tx)
        return float(m.group(1)) if m else None
      if phase=='sleep-wake':
        assert val('deep_cache_max_bytes')<=8*1024*1024 and val('deep_cache_max_entries')<=128
      controlled.append(dict(phase=phase,pair=i,version=who,effective_s=s['sampled_wall_seconds'],
        cpu_s=s['cpu_one_core_pct']*s['sampled_wall_seconds']/100,cpu_one_core_pct=s['cpu_one_core_pct'],
        private_mib=s['private_mib']['time_weighted_mean'],fps=val('fps'),p95_ms=val('p95_ms'),
        wake_ms=val('wake_first_ms'),deep_samples=val('deep_samples'),deep_cache_bytes=val('deep_cache_max_bytes')))
def totals(rows):
    w=sum(r['effective_s']for r in rows);c=sum(r['cpu_s']for r in rows)
    out={'seconds':w,'cpu_seconds':c,'cpu_one_core_pct':100*c/w,'private_mib':sum(r['private_mib']*r['effective_s']for r in rows)/w,'runs':len(rows)}
    for key in ('pose_motion_proxy_hz','fps','p95_ms','wake_ms','deep_samples','deep_cache_bytes'):
        values=[r[key]for r in rows if r.get(key)is not None]
        if values:out[key+'_median']=S.median(values)
    return out
report={'plan':plan,'normal_rows':normal,'controlled_rows':controlled,'normal':{},'controlled':{},'failures':[],
    'physical_windows_tested':False,'scope':'Actual normal desktop motion in disposable native Windows x64; control-window positional proxy is not FPS. Internal FPS from separate production self-benchmark. No physical input or monitor-scan claims.'}
for who in ('baseline','classic','enhanced'):report['normal'][who]=totals([r for r in normal if r['version']==who])
b=report['normal']['baseline']
for who in ('classic','enhanced'):
    c=report['normal'][who]
    if c['cpu_one_core_pct']>b['cpu_one_core_pct']:report['failures'].append(f'normal {who}: one-core CPU mean increased')
    if c['private_mib']>25 or c['private_mib']>b['private_mib']+1:report['failures'].append(f'normal {who}: private mean >25MiB or prior +1MiB')
    if c['pose_motion_proxy_hz_median']<b['pose_motion_proxy_hz_median']*.95:report['failures'].append(f'normal {who}: position presentation proxy >5% slower')
for phase in ('active60','baked-warm','idle','sleep-wake'):
    b,c=(totals([r for r in controlled if r['phase']==phase and r['version']==who])for who in ('baseline','classic'))
    report['controlled'][phase]={'baseline':b,'classic':c}
    if phase in ('active60','baked-warm','idle') and c['cpu_one_core_pct']>b['cpu_one_core_pct']:report['failures'].append(f'{phase}: CPU mean increased')
    if phase in ('active60','baked-warm'):
        if c['fps_median']<59 or c['fps_median']+.25<b['fps_median']:report['failures'].append(f'{phase}: FPS regression')
        if c['p95_ms_median']>b['p95_ms_median']+.25:report['failures'].append(f'{phase}: p95 regression')
    if phase=='baked-warm' and (c['private_mib']>25 or c['private_mib']>b['private_mib']+1):report['failures'].append('baked-warm memory regression')
    if phase=='sleep-wake':
        if c['wake_ms_median']>b['wake_ms_median']+5:report['failures'].append('sleep wake latency >baseline+5ms')
        # Keep every observed count; only a meaningful extra wake/render rate
        # is a regression, not timer alignment noise of one sample.
        if c['deep_samples_median']>b['deep_samples_median']+1:report['failures'].append('extra deep-sleep render samples')
report['ok']=not report['failures']
(a.root/'performance-summary.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf-8')
print(json.dumps({k:report[k]for k in ('normal','controlled','failures','ok','physical_windows_tested')},indent=2))
sys.exit(not report['ok'])
