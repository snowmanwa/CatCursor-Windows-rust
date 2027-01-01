#!/usr/bin/env python3
"""A/A + A/B/B-enhanced short same-host diagnosis. NOT final acceptance."""
import argparse,csv,json,pathlib as P,statistics as S,re
p=argparse.ArgumentParser();p.add_argument('--root',type=P.Path,required=True);a=p.parse_args()
def load(f):return json.loads(f.read_text(encoding='utf-8-sig'))
def rows(f):
    with f.open(encoding='utf-8-sig',newline='') as fh:return list(csv.DictReader(fh))
plan=load(a.root/'plan.json');seed=load(a.root/'seed.json')
assert plan['source']=='11056dbcf44afa170282252aeef05b3f3ab19111'
assert plan['normal_measure_seconds']==12 and plan['normal_groups']==2 and plan['cpu_metric_unchanged']
assert seed['pack_sha']=='833a27e6be5e7fa0a3264a90d0f23c7e907a9cddc7d9e7b6480e0458aa95c810'
def pin(who):return plan['baseline_sha'] if who in ('baseline','baseline-repeat') else plan['candidate_sha']
def delta(r,key):return float(r[-1][key])-float(r[0][key])
def idelta(r,key):return int(r[-1][key])-int(r[0][key])
def cpu_sys(k,u,idle):
    assert k>=idle and k+u>0
    return 100*(k+u-idle)/(k+u)
def zero_intervals(r,k,u):
    return sum(int(x[k])+int(x[u])==int(y[k])+int(y[u]) and int(y.get('process_cycle_count',y.get('process_cycles',0)))>int(x.get('process_cycle_count',x.get('process_cycles',0))) for x,y in zip(r,r[1:]))
normal=[]
for i,order in enumerate((('baseline','baseline-repeat','classic','enhanced'),('enhanced','classic','baseline-repeat','baseline')),1):
 for who in order:
    folder=a.root/f'normal/pair-{i}/{who}';s=load(folder/'result.json');m=s['motion'];r=rows(folder/'samples.csv')
    assert s['binary_sha']==pin(who) and s['pack_sha']==seed['pack_sha'] and s['side_sha']==seed['side_sha'] and s['order']==list(order)
    assert s['pair']==i and s['profile_interaction']==(who=='enhanced') and len(r)==m['Samples']>=11 and m['ExpectedMotionTicks']==720
    assert 12<=m['EffectiveSeconds']<14 and m['VisibleLayerTicks']>=.95*m['ActualMotionTicks'] and m['ActualMotionTicks']>=684 and m['MatchedCursorTicks']>=.99*m['ActualMotionTicks']
    assert m['OwnedProcessClosed'] and m['CursorRestored'] and m['ControlTimeouts']==0 and m['MaxChildCount']==0
    dt=m['EffectiveSeconds'];k=m['EndKernel100ns']-m['StartKernel100ns'];u=m['EndUser100ns']-m['StartUser100ns'];cyc=m['EndCycleCount']-m['StartCycleCount']
    assert cyc>0 and abs((k+u)/1e7-m['CpuSeconds'])<1e-9
    host=cpu_sys(m['SystemKernelEnd']-m['SystemKernelStart'],m['SystemUserEnd']-m['SystemUserStart'],m['SystemIdleEnd']-m['SystemIdleStart'])
    driver=(m['DriverKernelEnd']-m['DriverKernelStart']+m['DriverUserEnd']-m['DriverUserStart'])/1e7/dt*100
    normal.append(dict(pair=i,variant=who,seconds=dt,cpu_s=m['CpuSeconds'],cpu_one_core_pct=100*m['CpuSeconds']/dt,kernel_one_core_pct=k/1e5/dt,user_one_core_pct=u/1e5/dt,cycles_per_second=cyc/dt,host_cpu_busy_pct=host,driver_cpu_one_core_pct=driver,layer_motion_proxy_hz=m['MotionPresentationUpdatesPerSecond'],cycles_per_layer_update=cyc/max(1,m['LayerBoundsChanges']),read_bytes_per_second=(m['EndReadBytes']-m['StartReadBytes'])/dt,read_ops_per_second=(m['EndReadOperations']-m['StartReadOperations'])/dt,missed_ticks=m['MissedMotionTicks'],zero_cpu_nonzero_cycle_intervals=zero_intervals(r,'kernel_100ns','user_100ns'),control_ping_max_ms=m['ControlPingMaxMs']))
controlled=[]
for phase in ('active60','idle'):
 for i in (1,2):
  for who in ('baseline','baseline-repeat','classic'):
    folder=a.root/f'controlled/{phase}/pair-{i}/{who}';s=load(folder/phase/'summary.json');r=rows(folder/phase/'samples.csv')
    assert s['exe_sha256']==pin(who) and s['samples']==len(r)>=2 and s['control_ping']['timeouts']==0
    dt=s['sampled_wall_seconds'];assert dt>0
    k=idelta(r,'kernel_100ns');u=idelta(r,'user_100ns');cyc=idelta(r,'process_cycles');assert cyc>0
    tx=s['metadata']['benchmark_text']
    def val(key):
      m=re.search(r'(?:^|\s)'+key+r'\s+([0-9.]+)\b',tx);assert m is not None;return float(m[1])
    controlled.append(dict(phase=phase,pair=i,variant=who,seconds=dt,cpu_one_core_pct=s['cpu_one_core_pct'],kernel_one_core_pct=k/1e5/dt,user_one_core_pct=u/1e5/dt,cycles_per_second=cyc/dt,host_cpu_busy_pct=cpu_sys(idelta(r,'sys_kernel_100ns'),idelta(r,'sys_user_100ns'),idelta(r,'sys_idle_100ns')),read_bytes_per_second=idelta(r,'read_bytes')/dt,read_ops_per_second=idelta(r,'read_ops')/dt,frames=val('frames'),fps=val('fps'),p95_ms=val('p95_ms'),p99_ms=val('p99_ms'),max_interval_ms=val('max_interval_ms'),zero_cpu_nonzero_cycle_intervals=zero_intervals(r,'kernel_100ns','user_100ns'),control_ping_p95_ms=s['control_ping']['p95_ms'],control_ping_max_ms=s['control_ping']['max_ms']))
report={'purpose':'diagnostic only; original failed acceptance retained', 'normal':normal,'controlled':controlled,'pair_differences':[]}
for label,rr in [('normal',normal),('active60',[x for x in controlled if x['phase']=='active60']),('idle',[x for x in controlled if x['phase']=='idle'])]:
 for pair in (1,2):
    m={x['variant']:x for x in rr if x['pair']==pair}
    a0=m['baseline']
    for other in ('baseline-repeat','classic','enhanced'):
      if other not in m:continue
      v=m[other];cl=100*(v['cycles_per_second']/a0['cycles_per_second']-1)
      report['pair_differences'].append(dict(phase=label,pair=pair,comparison=f'{other}-baseline',cpu_percentage_points=v['cpu_one_core_pct']-a0['cpu_one_core_pct'],cycles_relative_percent=cl,host_cpu_busy_percent_points=v['host_cpu_busy_pct']-a0['host_cpu_busy_pct'],motion_proxy_or_fps_delta=v.get('fps',v.get('layer_motion_proxy_hz'))-a0.get('fps',a0.get('layer_motion_proxy_hz'))))
(a.root/'diagnostic-summary.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf8')
print(json.dumps(report,indent=2))
