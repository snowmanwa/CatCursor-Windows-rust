#!/usr/bin/env python3
"""Exact v1.1.0 versus current 17-role candidate; hosted evidence only."""
import argparse,csv,json,pathlib as P,statistics as S,re
a=argparse.ArgumentParser();a.add_argument('--root',type=P.Path,required=True);root=a.parse_args().root
def load(p):return json.loads(p.read_text(encoding='utf-8-sig'))
def rows(p):
    with p.open(encoding='utf-8-sig',newline='') as f:return list(csv.DictReader(f))
def weighted(xs,key):
    t=[float(x['elapsed_s']) for x in xs];v=[float(x[key]) for x in xs]
    assert all(b>a for a,b in zip(t,t[1:]))
    return sum((t[i]-t[i-1])*(v[i]+v[i-1])/2 for i in range(1,len(t)))/(t[-1]-t[0])
plan=load(root/'plan.json');assert plan['normal_orders']==[['old','off','theme'],['theme','off','old']]
seed=load(root/'one-seed.json');assert seed['coat']=='black' and seed['size']==78 and seed['one_cold_seed'] and len(seed['files'])==2
for who in ('old','candidate'):
    p=load(root/f'warm-ready-{who}/ready-proof.json');assert p['state']==2 and p['cache_exact_unchanged']
    assert [(x['relative'],x['sha256'],x['bytes']) for x in p['profile_cache']]==[(x['relative'],x['sha256'],x['bytes']) for x in seed['files']]
    assert p['binary_sha']==(plan['old_sha'] if who=='old' else plan['candidate_sha'])
evidence=[]
for scope,orders in [('normal',plan['normal_orders']),('baked',[['old','off','theme']])]:
    for pair,order in enumerate(orders,1):
        for who in order:
            d=root/f'{scope}/pair-{pair}/{who}';r=load(d/'result.json');m=r['motion'];rr=rows(d/'samples.csv');ii=rows(d/'idle.csv')
            assert r['scope']==scope and r['pair']==pair and r['variant']==who and r['order']==order
            assert r['binary_sha']==(plan['old_sha'] if who=='old' else plan['candidate_sha'])
            on=who=='theme';assert r['requested_mode']==1 and r['theme_enabled']==on and r['actual_17_active']==on
            assert bool(m['GuardPid'])==on and m['MaxChildCount']==int(on)
            assert m['WarmSeconds']==12 and m['ExpectedMotionTicks']==720 and 12<=m['EffectiveSeconds']<14 and m['ActualMotionTicks']>=684 and m['MatchedCursorTicks']>=.99*m['ActualMotionTicks'] and m['VisibleLayerTicks']>=.95*m['ActualMotionTicks'] and m['ControlTimeouts']==0
            assert m['Samples']==len(rr)>=11 and float(rr[-1]['elapsed_s'])-float(rr[0]['elapsed_s'])>=10
            assert m['CursorRestored'] and m['OwnedProcessClosed'] and r['scheme_restored']
            assert all(int(x['children'])==int(on) for x in rr)
            if scope=='baked':assert r['cache_exact_same'] and load(d/'cache.json')['no_cold_rebake']
            dt=m['EffectiveSeconds'];main=m['CpuSeconds'];guard=(m['GuardKernelEnd']-m['GuardKernelStart']+m['GuardUserEnd']-m['GuardUserStart'])/1e7
            assert guard>=0 and (on or guard==0)
            mem=weighted(rr,'private_bytes')/1048576;gmem=weighted(rr,'guard_private_bytes')/1048576
            assert (gmem>0)==on
            active=dict(seconds=dt,main_cpu_pct_one_core=100*main/dt,guard_cpu_pct_one_core=100*guard/dt,total_cpu_pct_one_core=100*(main+guard)/dt,main_private_mib=mem,guard_private_mib=gmem,total_private_mib=mem+gmem,
                        peak_total_private_mib=max(int(x['private_bytes'])+int(x['guard_private_bytes']) for x in rr)/1048576,
                        owned_pet_position_proxy_hz=m['MotionPresentationUpdatesPerSecond'],
                        gdi_min=min(int(x['gdi']) for x in rr),gdi_max=max(int(x['gdi']) for x in rr),
                        user_min=min(int(x['user_handles']) for x in rr),user_max=max(int(x['user_handles']) for x in rr),
                        control_ping_max_ms=m['ControlPingMaxMs'],verified_cursor_ticks=m['MatchedCursorTicks'])
            assert len(ii)==13
            duration=float(ii[-1]['elapsed_s'])-float(ii[0]['elapsed_s']);assert 11.5<=duration<14
            main_idle=float(ii[-1]['main_cpu_s'])-float(ii[0]['main_cpu_s']);guard_idle=float(ii[-1]['guard_cpu_s'])-float(ii[0]['guard_cpu_s'])
            assert main_idle>=0 and guard_idle>=0 and (on or guard_idle==0)
            mem_i=weighted(ii,'main_private_bytes')/1048576;gmem_i=weighted(ii,'guard_private_bytes')/1048576
            assert (gmem_i>0)==on
            idle=dict(seconds=duration,main_cpu_pct_one_core=100*main_idle/duration,guard_cpu_pct_one_core=100*guard_idle/duration,total_cpu_pct_one_core=100*(main_idle+guard_idle)/duration,
                      main_private_mib=mem_i,guard_private_mib=gmem_i,total_private_mib=mem_i+gmem_i,
                      peak_total_private_mib=max(int(x['main_private_bytes'])+int(x['guard_private_bytes']) for x in ii)/1048576,
                      main_gdi_min=min(int(x['main_gdi']) for x in ii),main_gdi_max=max(int(x['main_gdi']) for x in ii),
                      guard_gdi_min=min(int(x['guard_gdi']) for x in ii),guard_gdi_max=max(int(x['guard_gdi']) for x in ii))
            evidence.append(dict(scope=scope,pair=pair,variant=who,actual_comparison_baked=scope=='baked',active=active,idle=idle))
agg={};targets=[]
for scope in ('normal','baked'):
    agg[scope]={}
    for kind in ('active','idle'):
        agg[scope][kind]={}
        for who in ('old','off','theme'):
            ee=[x[kind] for x in evidence if x['scope']==scope and x['variant']==who];w=sum(x['seconds'] for x in ee)
            measure={key:sum(x[key]*x['seconds'] for x in ee)/w for key in ('main_cpu_pct_one_core','guard_cpu_pct_one_core','total_cpu_pct_one_core','main_private_mib','guard_private_mib','total_private_mib')}
            measure['peak_total_private_mib']=max(x['peak_total_private_mib'] for x in ee)
            if kind=='active':measure['position_proxy_hz_median']=S.median(x['owned_pet_position_proxy_hz'] for x in ee)
            agg[scope][kind][who]=measure
        b=agg[scope][kind]['off'];t=agg[scope][kind]['theme'];o=agg[scope][kind]['old']
        dm=t['total_private_mib']-b['total_private_mib'];dc=t['total_cpu_pct_one_core']-b['total_cpu_pct_one_core']
        targets.append({'scope':scope,'scene':kind,'ON_minus_OFF_private_MiB':dm,'ON_minus_OFF_CPU_single_core_pp':dc,'ON_private_increment_target_le_2MiB':dm<=2,'ON_cpu_increment_target_le_0_5pp':dc<=.5,'OFF_minus_v110_CPU_pp':b['total_cpu_pct_one_core']-o['total_cpu_pct_one_core'],'baked_private_le_25MiB_target':None if scope!='baked' else t['total_private_mib']<=25,'position_proxy_delta_hz':None if kind!='active' else t['position_proxy_hz_median']-b['position_proxy_hz_median']})
bench={}
for who in ('old','off'):
    tx=(root/f'benchmark/{who}/benchmark.txt').read_text(encoding='utf-8-sig')
    def f(k):return float(re.search(r'(?:^|\s)'+k+r'\s+([0-9.]+)\b',tx)[1])
    bench[who]={k:f(k) for k in ('seconds','frames','fps','p95_ms','p99_ms')}
    assert bench[who]['seconds']>=9.9 and bench[who]['frames']>0
report={'source':plan['source'],'baseline_sha256':plan['old_sha'],'candidate_sha256':plan['candidate_sha'],'raw_trials':evidence,'aggregates':agg,'engineering_targets':targets,'same_host_default_System_internal_benchmark':bench,'cache_seed_proof':'one actual official v1.1.0 black/78 cache; exact ccrp+ccri bytes transplanted; both executables independently state=2 with no rewrite; all warm normal runs verified unchanged hashes/timestamps','physical_Busy_background_animation_time_FPS_CPU':'UNTESTED here; needs real Windows display capture','physical_win11_tested':False,'scope':'actual native x64 hosted Windows same-machine A/B/C. CPU sums app+guard normalized per single core, total private memory sums both processes. Normal position presentation proxy is not physical FPS. Cloud target miss is reported, not reclassified as pass.'}
(root/'summary.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf-8');print(json.dumps(report,indent=2))
