#!/usr/bin/env python3
"""Strict warm-only independent supplement; original failed gate is not erased.
Normal-mode actual cursor workload and short synthetic benchmark are separate."""
import argparse,csv,json,math,pathlib as P,re,statistics as S,sys
p=argparse.ArgumentParser();p.add_argument('--root',type=P.Path,required=True);a=p.parse_args()
def load(p):return json.loads(p.read_text(encoding='utf-8-sig'))
plan=load(a.root/'plan.json')
assert plan['normal_pairs']==4 and plan['normal_measured_seconds_each']==96
seeds=load(a.root/'seeds.json');assert seeds['baseline']['pack_sha']==seeds['candidate']['pack_sha']
def weighted(rows,key):
    total=0;span=float(rows[-1]['elapsed_s'])-float(rows[0]['elapsed_s'])
    assert span>=94
    for l,r in zip(rows,rows[1:]):
        dt=float(r['elapsed_s'])-float(l['elapsed_s']);assert dt>0
        total+=dt*(float(l[key])+float(r[key]))/2
    return total/span
def p95(xs):
    xs=sorted(xs);return xs[max(0,math.ceil(len(xs)*.95)-1)]
def cycle_delta(first,last):
    first,last=int(first),int(last)
    return last-first if first>0 and last>=first else None
normal=[]
for i in range(1,5):
    order=['baseline','candidate'] if i%2 else ['candidate','baseline']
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
        cycles=cycle_delta(m['StartCycleCount'],m['EndCycleCount'])
        if cycles is not None:
            assert all(m['StartCycleCount']<=int(r['process_cycle_count'])<=m['EndCycleCount'] for r in rows if int(r['process_cycle_count'])>0)
        normal.append(dict(pair=i,order=order,version=who,pid=m['Pid'],effective_s=m['EffectiveSeconds'],cpu_s=cpu,
            kernel_s=k/1e7,user_s=u/1e7,cpu_one_core_pct=100*cpu/m['EffectiveSeconds'],
            process_cycle_delta=cycles,process_cycles_per_second=cycles/m['EffectiveSeconds'] if cycles is not None else None,
            private_mib=weighted(rows,'private_bytes')/1048576,peak_private_mib=max(int(r['private_bytes']) for r in rows)/1048576,
            working_mib=weighted(rows,'working_bytes')/1048576,handle_peak=max(int(r['handle_count']) for r in rows),
            threads_peak=max(int(r['thread_count']) for r in rows),read_ops=m['EndReadOperations']-m['StartReadOperations'],
            read_bytes=m['EndReadBytes']-m['StartReadBytes'],control_ping_p95_ms=p95([float(r['control_ping_ms']) for r in rows]),
            control_ping_max_ms=max(float(r['control_ping_ms']) for r in rows),pose_motion_proxy_hz=m['MotionPresentationUpdatesPerSecond'],
            verified_cursor_ticks=m['MatchedCursorTicks'],issued_cursor_ticks=m['ActualMotionTicks'],missed_motion_ticks=m['MissedMotionTicks'],
            sampled_related_child_count=0,scope='96s actual cursor trajectory; visible position changes are lower-bound presentation proxy, not internal FPS'))
assert len(normal)==8 and len({(r['pair'],r['version']) for r in normal})==8
short=[]
for section in ('before','after'):
    for i in (1,2):
        order=['baseline','candidate'] if i%2 else ['candidate','baseline']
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
            with (root/'baked-warm'/'samples.csv').open(encoding='utf-8-sig',newline='') as f: short_samples=list(csv.DictReader(f))
            assert len(short_samples)==s['samples']
            cycle_seq=[int(r['process_cycle_count']) for r in short_samples]
            cycles=cycle_delta(cycle_seq[0],cycle_seq[-1]) if all(c>0 for c in cycle_seq) and all(x<=y for x,y in zip(cycle_seq,cycle_seq[1:])) else None
            short.append(dict(section=section,pair=i,version=who,order=order,effective_s=s['sampled_wall_seconds'],
              cpu_s=s['cpu_one_core_pct']*s['sampled_wall_seconds']/100,cpu_one_core_pct=s['cpu_one_core_pct'],
              process_cycle_delta=cycles,process_cycles_per_second=cycles/s['sampled_wall_seconds'] if cycles is not None else None,
              private_mib=s['private_mib']['time_weighted_mean'],fps=val('fps'),p95_frame_ms=val('p95_ms')))
assert len(short)==8
def totals(rows):
    w=sum(r['effective_s']for r in rows);c=sum(r['cpu_s']for r in rows)
    d={'effective_seconds':w,'cpu_seconds':c,'cpu_one_core_pct':100*c/w,'private_mib':sum(r['private_mib']*r['effective_s'] for r in rows)/w}
    cycle_rows=[r for r in rows if r['process_cycle_delta'] is not None]
    d['cycle_available_rows']=len(cycle_rows)
    d['cycle_diagnostic_pooled_per_second']=sum(r['process_cycle_delta'] for r in cycle_rows)/sum(r['effective_s'] for r in cycle_rows) if cycle_rows else None
    if 'peak_private_mib' in rows[0]: d['peak_private_mib']=max(r['peak_private_mib'] for r in rows)
    for key in ('pose_motion_proxy_hz','control_ping_p95_ms','fps','p95_frame_ms','working_mib','read_bytes','read_ops','threads_peak'):
        if key in rows[0]:d[key+'_median']=S.median(r[key] for r in rows)
    return d
def pair_diff(rows,keys):
    diffs=[]
    for k in keys:
        [b]=[r for r in rows if r['pair']==k[-1] and r['version']=='baseline' and (len(k)==1 or r['section']==k[0])]
        [c]=[r for r in rows if r['pair']==k[-1] and r['version']=='candidate' and (len(k)==1 or r['section']==k[0])]
        diffs.append(c['cpu_one_core_pct']-b['cpu_one_core_pct'])
    return diffs
def stats(rows,keys,tcritical):
    t={who:totals([r for r in rows if r['version']==who]) for who in ('baseline','candidate')}
    dif=pair_diff(rows,keys);avg=S.mean(dif);std=S.stdev(dif);ci=tcritical*std/math.sqrt(len(dif))
    t.update(pair_differences_pp=dif,mean_pair_delta_pp=avg,paired_95pct_t_interval_pp=[avg-ci,avg+ci],
      pooled_delta_pp=t['candidate']['cpu_one_core_pct']-t['baseline']['cpu_one_core_pct'])
    cb=t['baseline']['cycle_diagnostic_pooled_per_second'];cc=t['candidate']['cycle_diagnostic_pooled_per_second']
    t['cycle_diagnostic_delta_per_second']=cc-cb if cb is not None and cc is not None else None
    return t
report={'plan':plan,'original_short_gate':'FAIL preserved: 1.401179→1.719283 single-core CPU%, 0.09375s delta',
        'prior_failed_runs':[52967086258,52968905692],'scope':'Final optimization trial only; prior failures retained; cycle counters diagnostic, not CPU time',
        'normal':stats(normal,[(i,)for i in range(1,5)],3.18245),
        'short_same_benchmark_independent':stats(short,[(s,i)for s in ('before','after')for i in (1,2)],3.18245),
        'normal_rows':normal,'short_rows':short,'physical_win11_tested':False,'failures':[]}
n=report['normal'];s=report['short_same_benchmark_independent']
# Strict CPU no-increase criterion is unchanged. New workload is not claimed
# to overturn the earlier failed short synthetic gate.
if n['pooled_delta_pp']>0:report['failures'].append('normal warm actual cursor CPU mean increased')
if n['candidate']['private_mib']>25 or n['candidate']['private_mib']>n['baseline']['private_mib']+1:report['failures'].append('normal warm private mean exceeds 25 MiB or prior +1 MiB')
if n['candidate']['pose_motion_proxy_hz_median']<n['baseline']['pose_motion_proxy_hz_median']*.95:report['failures'].append('normal presentation-motion proxy decreased >5%')
if s['pooled_delta_pp']>0:report['failures'].append('new independent short synthetic warm CPU mean increased')
if s['candidate']['fps_median']<59 or s['candidate']['fps_median']+.25<s['baseline']['fps_median']:report['failures'].append('short exact app FPS regression')
if s['candidate']['p95_frame_ms_median']>s['baseline']['p95_frame_ms_median']+.25:report['failures'].append('short exact app p95 frame interval regression')
report['ok']=not report['failures']
(a.root/'warm-final-summary.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf-8')
for name,rows in [('normal-paired.csv',normal),('short-paired.csv',short)]:
    with (a.root/name).open('w',encoding='utf-8',newline='') as f:
        w=csv.DictWriter(f,fieldnames=list(rows[0]));w.writeheader();w.writerows(rows)
print(json.dumps({k:report[k] for k in ('normal','short_same_benchmark_independent','failures','ok','physical_win11_tested')},indent=2))
sys.exit(0 if report['ok'] else 1)
