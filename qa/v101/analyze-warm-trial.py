#!/usr/bin/env python3
"""Strict warm-only independent supplement; original failed gate is not erased.
Normal-mode actual cursor workload and short synthetic benchmark are separate."""
import argparse,csv,json,math,pathlib as P,re,statistics as S,sys
p=argparse.ArgumentParser();p.add_argument('--root',type=P.Path,required=True);a=p.parse_args()
def load(p):return json.loads(p.read_text(encoding='utf-8-sig'))
plan=load(a.root/'plan.json')
assert plan['normal_groups']==4 and plan['normal_measured_seconds_each']==96
seeds=load(a.root/'seeds.json');assert seeds['baseline']['pack_sha']==seeds['candidate']['pack_sha']==seeds['trial']['pack_sha']
def weighted(rows,key):
    total=0;span=float(rows[-1]['elapsed_s'])-float(rows[0]['elapsed_s'])
    assert span>=94
    for l,r in zip(rows,rows[1:]):
        dt=float(r['elapsed_s'])-float(l['elapsed_s']);assert dt>0
        total+=dt*(float(l[key])+float(r[key]))/2
    return total/span
def p95(xs):
    xs=sorted(xs);return xs[max(0,math.ceil(len(xs)*.95)-1)]
normal=[]
for i in range(1,5):
    order={1:['baseline','candidate','trial'],2:['trial','candidate','baseline'],3:['candidate','trial','baseline'],4:['baseline','trial','candidate']}[i]
    for who in order:
        folder=a.root/f'normal/pair-{i}/{who}'
        report=load(folder/'result.json');m=report['motion']
        assert report['binary_sha']==plan[who+'_sha'] and report['pack_sha']==seeds[who]['pack_sha']
        assert report['which']==who if 'which' in report else report['version']==who
        assert report['order']==order and report['pair']==i
        assert report['side_sha']==seeds[who]['side_sha']
        assert 96<=m['EffectiveSeconds']<98 and m['WarmSeconds']==12 and m['ExpectedMotionTicks']==5760
        assert m['ActualMotionTicks']>=5472 and m['MatchedCursorTicks']>=.99*m['ActualMotionTicks']
        assert m['VisibleLayerTicks']>=.95*m['ActualMotionTicks'] and m['LayerBoundsChanges']>=480
        assert m['CursorRestored'] and m['OwnedProcessClosed'] and m['ControlTimeouts']==0 and m['MaxChildCount']==0
        with (folder/'samples.csv').open(encoding='utf-8-sig',newline='') as f:rows=list(csv.DictReader(f))
        assert len(rows)==m['Samples']>=95
        assert all(int(r['pid'])==m['Pid'] and int(r['children'])==0 and float(r['control_ping_ms'])>=0 for r in rows)
        k=m['EndKernel100ns']-m['StartKernel100ns'];u=m['EndUser100ns']-m['StartUser100ns']
        cpu=(k+u)/1e7;assert abs(cpu-m['CpuSeconds'])<1e-9
        normal.append(dict(pair=i,order=order,version=who,pid=m['Pid'],effective_s=m['EffectiveSeconds'],cpu_s=cpu,
            kernel_s=k/1e7,user_s=u/1e7,cpu_one_core_pct=100*cpu/m['EffectiveSeconds'],
            private_mib=weighted(rows,'private_bytes')/1048576,peak_private_mib=max(int(r['private_bytes']) for r in rows)/1048576,
            working_mib=weighted(rows,'working_bytes')/1048576,handle_peak=max(int(r['handle_count']) for r in rows),
            threads_peak=max(int(r['thread_count']) for r in rows),read_ops=m['EndReadOperations']-m['StartReadOperations'],
            read_bytes=m['EndReadBytes']-m['StartReadBytes'],control_ping_p95_ms=p95([float(r['control_ping_ms']) for r in rows]),
            control_ping_max_ms=max(float(r['control_ping_ms']) for r in rows),pose_motion_proxy_hz=m['MotionPresentationUpdatesPerSecond'],
            verified_cursor_ticks=m['MatchedCursorTicks'],issued_cursor_ticks=m['ActualMotionTicks'],missed_motion_ticks=m['MissedMotionTicks'],
            sampled_related_child_count=0,scope='96s actual cursor trajectory; visible position changes are lower-bound presentation proxy, not internal FPS'))
assert len(normal)==12 and len({(r['pair'],r['version']) for r in normal})==12
short=[]
for section in ('before','after'):
    for i in (1,):
        order=['baseline','candidate','trial'] if section=='before' else ['trial','candidate','baseline']
        for who in order:
            root=a.root/f'short-{section}/pair-{i}/{who}'
            machine=load(root/'machine.json');assert machine['exe_sha256']==plan[who+'_sha']
            entries=load(root/'summary.json')
            if isinstance(entries,dict):entries=[entries]
            [s]=[r for r in entries if r['phase']=='baked-warm']
            assert s['exe_sha256']==plan[who+'_sha'] and s['samples']>=2 and s['sampled_wall_seconds']>0 and s['control_ping']['timeouts']==0
            pack=load(root/'benchmark-warm-prepare/baked-pack.json')
            assert pack['sha256']==seeds[who]['pack_sha']
            assert load(root/'benchmark-warm-prepare/warm-cache-unchanged.json')['unchanged']
            text=s['metadata']['benchmark_text']
            def val(k):
                m=re.search(r'(?:^|\s)'+k+r'\s+([0-9.]+)\b',text);assert m,k
                return float(m.group(1))
            assert s['metadata']['actual_baked_state']==2
            short.append(dict(section=section,pair=i,version=who,order=order,effective_s=s['sampled_wall_seconds'],
              cpu_s=s['cpu_one_core_pct']*s['sampled_wall_seconds']/100,cpu_one_core_pct=s['cpu_one_core_pct'],
              private_mib=s['private_mib']['time_weighted_mean'],fps=val('fps'),p95_frame_ms=val('p95_ms')))
assert len(short)==6
def totals(rows):
    w=sum(r['effective_s']for r in rows);c=sum(r['cpu_s']for r in rows)
    d={'effective_seconds':w,'cpu_seconds':c,'cpu_one_core_pct':100*c/w,'private_mib':sum(r['private_mib']*r['effective_s'] for r in rows)/w}
    for key in ('pose_motion_proxy_hz','control_ping_p95_ms','fps','p95_frame_ms','working_mib','read_bytes','read_ops','threads_peak'):
        if key in rows[0]:d[key+'_median']=S.median(r[key] for r in rows)
    return d
def pair_diff(rows,keys,base,test):
    diffs=[]
    for k in keys:
        [b]=[r for r in rows if r['pair']==k[-1] and r['version']==base and (len(k)==1 or r['section']==k[0])]
        [c]=[r for r in rows if r['pair']==k[-1] and r['version']==test and (len(k)==1 or r['section']==k[0])]
        diffs.append(c['cpu_one_core_pct']-b['cpu_one_core_pct'])
    return diffs
def stats(rows,keys,tcritical):
    t={who:totals([r for r in rows if r['version']==who]) for who in ('baseline','candidate','trial')}
    for base,test in [('baseline','candidate'),('baseline','trial'),('candidate','trial')]:
        dif=pair_diff(rows,keys,base,test);avg=S.mean(dif);std=S.stdev(dif);ci=tcritical*std/math.sqrt(len(dif))
        t[test+'_vs_'+base]={'pair_differences_pp':dif,'mean_pair_delta_pp':avg,'paired_95pct_t_interval_pp':[avg-ci,avg+ci],
            'pooled_delta_pp':t[test]['cpu_one_core_pct']-t[base]['cpu_one_core_pct'],
            'relative_cpu_pct':(t[test]['cpu_one_core_pct']/t[base]['cpu_one_core_pct']-1)*100 if t[base]['cpu_one_core_pct']>0 else None}
    return t
report={'plan':plan,'scope':'DIB trial independent three-version same-host experiment; not release or original failed-gate replacement',
        'normal':stats(normal,[(i,)for i in range(1,5)],3.18245),
        'short_same_benchmark_independent':stats(short,[(s,1)for s in ('before','after')],12.7062),
        'normal_rows':normal,'short_rows':short,'physical_win11_tested':False,'failures':[]}
n=report['normal'];s=report['short_same_benchmark_independent']
if n['trial_vs_candidate']['pooled_delta_pp']>=0:report['failures'].append('DIB trial did not reduce pooled normal-mode CPU vs frozen candidate')
if n['trial_vs_baseline']['pooled_delta_pp']>0:report['failures'].append('DIB trial normal-mode CPU above v1.0 baseline')
if n['trial']['private_mib']>25 or n['trial']['private_mib']>n['candidate']['private_mib']+1:report['failures'].append('DIB trial warm private mean exceeds 25 MiB or frozen candidate +1 MiB')
if n['trial']['pose_motion_proxy_hz_median']<n['candidate']['pose_motion_proxy_hz_median']*.95:report['failures'].append('DIB trial presentation-motion proxy decreased >5%')
if s['trial_vs_candidate']['pooled_delta_pp']>0 or s['trial_vs_baseline']['pooled_delta_pp']>0:report['failures'].append('DIB trial independent synthetic CPU exceeds comparator')
if s['trial']['fps_median']<59 or s['trial']['fps_median']+.25<s['candidate']['fps_median']:report['failures'].append('DIB trial exact app FPS regression')
if s['trial']['p95_frame_ms_median']>s['candidate']['p95_frame_ms_median']+.25:report['failures'].append('DIB trial exact app p95 frame interval regression')
report['ok']=not report['failures']
(a.root/'warm-trial-summary.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf-8')
for name,rows in [('normal-paired.csv',normal),('short-paired.csv',short)]:
    with (a.root/name).open('w',encoding='utf-8',newline='') as f:
        w=csv.DictWriter(f,fieldnames=list(rows[0]));w.writeheader();w.writerows(rows)
print(json.dumps({k:report[k] for k in ('normal','short_same_benchmark_independent','failures','ok','physical_win11_tested')},indent=2))
sys.exit(0 if report['ok'] else 1)
