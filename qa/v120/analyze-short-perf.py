#!/usr/bin/env python3
"""Short same-host real-app comparison. No physical screen FPS claim."""
import argparse,csv,json,pathlib as P,statistics as S,re
a=argparse.ArgumentParser();a.add_argument('--root',type=P.Path,required=True);args=a.parse_args();root=args.root
def load(p):return json.loads(p.read_text(encoding='utf-8-sig'))
def csvread(p):
    with p.open(encoding='utf-8-sig',newline='') as f:return list(csv.DictReader(f))
def weighted(rows,key):
    x=[float(r['elapsed_s']) for r in rows];y=[float(r[key]) for r in rows]
    return sum((x[i]-x[i-1])*(y[i]+y[i-1])/2 for i in range(1,len(x)))/(x[-1]-x[0])
p=load(root/'plan.json');assert p['normal_groups']==2 and p['warm_seconds']==12 and p['measured_seconds']==12
normal=[];bench=[]
for pair,order in enumerate((('old','off','theme'),('theme','off','old')),1):
    for who in order:
        d=root/f'normal/pair-{pair}/{who}';r=load(d/'result.json');m=r['motion'];rows=csvread(d/'samples.csv')
        assert r['pair']==pair and r['variant']==who and r['order']==list(order)
        assert r['binary_sha']==(p['old_sha'] if who=='old' else p['candidate_sha'])
        want=who=='theme'
        assert r['requested_mode']==(3 if want else 1)
        assert bool(m['GuardPid'])==want and m['MaxChildCount']==int(want)
        assert m['WarmSeconds']==12 and m['ExpectedMotionTicks']==720 and 12<=m['EffectiveSeconds']<14 and m['ActualMotionTicks']>=684 and m['MatchedCursorTicks']>=.99*m['ActualMotionTicks'] and m['VisibleLayerTicks']>=.95*m['ActualMotionTicks'] and m['ControlTimeouts']==0
        assert m['Samples']==len(rows)>=11 and float(rows[-1]['elapsed_s'])-float(rows[0]['elapsed_s'])>=10
        assert m['CursorRestored'] and m['OwnedProcessClosed'] and r['scheme_restored']
        assert all(int(x['children'])==int(want) for x in rows)
        dt=m['EffectiveSeconds'];main=m['CpuSeconds'];guard=(m['GuardKernelEnd']-m['GuardKernelStart']+m['GuardUserEnd']-m['GuardUserStart'])/1e7
        assert guard>=0 and (want or guard==0)
        mem=weighted(rows,'private_bytes')/1048576;gmem=weighted(rows,'guard_private_bytes')/1048576
        assert (gmem>0)==want
        cycles=m['EndCycleCount']-m['StartCycleCount'];gcycles=m['GuardCyclesEnd']-m['GuardCyclesStart']
        report=dict(pair=pair,variant=who,seconds=dt,
            app_cpu_single_core_pct=100*main/dt,guard_cpu_single_core_pct=100*guard/dt,total_cpu_single_core_pct=100*(main+guard)/dt,
            app_private_mib=mem,guard_private_mib=gmem,total_private_mib=mem+gmem,
            peak_app_mib=max(int(x['private_bytes']) for x in rows)/1048576,
            peak_guard_mib=max(int(x['guard_private_bytes']) for x in rows)/1048576,
            app_cycles_per_s=cycles/dt,guard_cycles_per_s=gcycles/dt,
            layer_bounds_proxy_hz=m['MotionPresentationUpdatesPerSecond'],
            verified_cursor_ticks=m['MatchedCursorTicks'],
            gdi_min=min(int(x['gdi']) for x in rows),gdi_max=max(int(x['gdi']) for x in rows),
            user_min=min(int(x['user_handles']) for x in rows),user_max=max(int(x['user_handles']) for x in rows),
            control_ping_max_ms=m['ControlPingMaxMs'])
        if all(k in m for k in ('SystemIdleStart','SystemKernelStart','SystemUserStart')):
            k=m['SystemKernelEnd']-m['SystemKernelStart'];u=m['SystemUserEnd']-m['SystemUserStart'];idle=m['SystemIdleEnd']-m['SystemIdleStart']
            report['host_busy_cpu_pct']=100*(k+u-idle)/(k+u)
        normal.append(report)
for pair,order in enumerate((('old','off'),('off','old')),1):
    for who in order:
        d=root/f'benchmark/pair-{pair}/{who}';r=load(d/'result.json');tx=(d/'benchmark.txt').read_text(encoding='utf-8-sig')
        assert r['variant']==who and r['pair']==pair and r['order']==list(order) and r['binary_sha']==(p['old_sha'] if who=='old' else p['candidate_sha'])
        def num(k):return float(re.search(r'(?:^|\s)'+k+r'\s+([0-9.]+)\b',tx)[1])
        n=dict(pair=pair,variant=who,frames=num('frames'),seconds=num('seconds'),fps=num('fps'),p95_ms=num('p95_ms'),p99_ms=num('p99_ms'))
        assert n['frames']>0 and n['seconds']>=9.9
        bench.append(n)
aggregate={}
for who in ('old','off','theme'):
    rows=[r for r in normal if r['variant']==who]
    agg={k:sum(r[k]*r['seconds'] for r in rows)/sum(r['seconds'] for r in rows) for k in ('app_cpu_single_core_pct','guard_cpu_single_core_pct','total_cpu_single_core_pct','app_private_mib','guard_private_mib','total_private_mib','app_cycles_per_s','guard_cycles_per_s')}
    agg['layer_bounds_proxy_hz_median']=S.median(r['layer_bounds_proxy_hz'] for r in rows)
    if who!='theme':agg['internal_default_system_fps_median']=S.median(r['fps'] for r in bench if r['variant']==who)
    aggregate[who]=agg
report={'source':p['source'],'baseline_sha':p['old_sha'],'candidate_sha':p['candidate_sha'],'normal_raw':normal,'internal_default_system_benchmark_raw':bench,'aggregate':aggregate,'physical_win11_tested':False,
 'scope':'same hosted x64 machine, normal realtime (baked disabled), actual guard CPU and private memory added; normal layer bounds proxy is not FPS, internal default System benchmark only (Theme not activated in internal benchmark); supplemental cycles not replacement for CPU; sample differences not generalized hardware performance'}
(root/'short-performance-summary.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf8');print(json.dumps(report,indent=2))
