#!/usr/bin/env python3
"""Compare real v1.0.0 published app and current compiler-produced native app.
No subtest is dropped after observing results. CPU = process CPU seconds /
wall seconds, with one logical core as 100%; also report all-core CPU."""
import argparse,json,re,statistics as S,pathlib as P,sys
p=argparse.ArgumentParser();p.add_argument('--root',type=P.Path,required=True);a=p.parse_args()
def read(p): return json.loads(p.read_text(encoding='utf-8-sig'))
plan=read(a.root/'plan.json')
rows=[];by={}
for e in plan['plan']:
    phase=e['phase'];pair=e['pair']
    for who in e['order']:
        root=a.root/e['folder']/who
        machines=read(root/'machine.json');assert machines['exe_sha256']==plan[who+'_sha']
        clean=read(root/'cleanup.json');assert isinstance(clean,list) or isinstance(clean,dict)
        summaries=read(root/'summary.json')
        if isinstance(summaries,dict):summaries=[summaries]
        [s]=[s for s in summaries if s['phase']==phase]
        cpu=s['cpu_one_core_pct'];wall=s['sampled_wall_seconds']
        assert isinstance(cpu,(int,float)) and cpu>=0 and wall>0 and s['samples']>=2
        assert s['exe_sha256']==plan[who+'_sha']
        text=s['metadata'].get('benchmark_text','')
        def num(key):
            m=re.search(r'(?:^|\s)'+key+r'\s+([0-9.]+)\b',text)
            return float(m.group(1)) if m else None
        row=dict(phase=phase,pair=pair,which=who,order=e['order'],exe_sha=s['exe_sha256'],
                 cpu_pct_one_core=cpu,cpu_pct_all_cores=cpu/machines['logical_processors'],
                 sampled_wall_s=wall,private_mib=s['private_mib']['time_weighted_mean'],
                 private_peak_mib=s['private_mib']['max'],working_mib=s['working_mib']['time_weighted_mean'],
                 fps=num('fps'),p95_frame_ms=num('p95_ms'),wake_first_ms=num('wake_first_ms'),
                 control_ping_p95_ms=s['control_ping']['p95_ms'],control_timeouts=s['control_ping']['timeouts'],
                 bake_seconds=s['metadata'].get('cold_wall_seconds'),pack_sha256=s['metadata'].get('pack_sha256'),
                 logical_cores=machines['logical_processors'],os=machines['os'],build=machines['build'],cpu_name=machines['cpu'])
        if phase=='baked-warm':
            pack=read(root/'benchmark-warm-prepare'/'baked-pack.json')
            row['pack_sha256']=pack['sha256']
            assert read(root/'benchmark-warm-prepare'/'warm-cache-unchanged.json')['unchanged']
        rows.append(row);by.setdefault((phase,who),[]).append(row)
def weighted(rows,key):
    return sum(r[key]*r['sampled_wall_s'] for r in rows)/sum(r['sampled_wall_s'] for r in rows)
def summarize(rows):
    result={k:weighted(rows,k) for k in ('cpu_pct_one_core','cpu_pct_all_cores','private_mib','working_mib')}
    for k in ('fps','p95_frame_ms','wake_first_ms','control_ping_p95_ms','bake_seconds'):
        n=[r[k] for r in rows if r[k] is not None];result[k]=S.median(n) if n else None
    result['sampled_wall_s']=sum(r['sampled_wall_s'] for r in rows)
    result['peak_private_mib']=max(r['private_peak_mib'] for r in rows)
    result['control_timeouts']=sum(r['control_timeouts'] for r in rows)
    result['pack_sha256s']=sorted({r['pack_sha256'] for r in rows if r['pack_sha256']})
    result['pairs']=len(rows)
    return result
report={'plan':plan,'raw_runs':rows,'phases':{},'failures':[],'physical_win11_tested':False}
for phase in sorted({r['phase'] for r in rows}):
    b=summarize(by[phase,'baseline']);c=summarize(by[phase,'candidate'])
    expected=2 if phase=='sleep-wake' else 4
    assert b['pairs']==c['pairs']==expected
    report['phases'][phase]={'baseline':b,'candidate':c,'cpu_absolute_pp':c['cpu_pct_one_core']-b['cpu_pct_one_core'],'private_delta_mib':c['private_mib']-b['private_mib']}
    if c['control_timeouts']:report['failures'].append(f'{phase}: candidate control window timeout')
    if phase in ('active60','idle','baked-warm') and c['cpu_pct_one_core']>b['cpu_pct_one_core']:
        report['failures'].append(f'{phase}: CPU one-core average increased ({b["cpu_pct_one_core"]:.3f} -> {c["cpu_pct_one_core"]:.3f})')
    if phase in ('active60','baked-warm'):
        if c['fps'] is None or c['fps']<59.0 or c['fps']+0.25<b['fps']:report['failures'].append(f'{phase}: FPS gate')
        if c['p95_frame_ms'] is None or c['p95_frame_ms']>b['p95_frame_ms']+0.25:report['failures'].append(f'{phase}: p95 frame gate')
    if phase=='baked-warm' and (c['private_mib']>25 or c['private_mib']>b['private_mib']+1):
        report['failures'].append('baked-warm: private mean exceeds 25 MiB or baseline + 1 MiB')
    if phase in ('baked-warm','normal-cold') and not (len(b['pack_sha256s'])==len(c['pack_sha256s'])==1 and b['pack_sha256s']==c['pack_sha256s']):
        report['failures'].append(f'{phase}: cache bytes differ')
    if phase=='sleep-wake' and (c['wake_first_ms'] is None or c['wake_first_ms']>b['wake_first_ms']+3.0 or c['wake_first_ms']>16.67):
        report['failures'].append('sleep-wake: first rendered wake frame exceeds 16.67 ms or baseline + 3 ms')
    if phase=='normal-cold' and c['bake_seconds']>b['bake_seconds']*1.10+0.25:
        report['failures'].append('normal-cold: median bake slowed by more than 10% + 250 ms')
report['ok']=not report['failures']
(a.root/'paired-performance.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf-8')
print(json.dumps({k:report[k] for k in ('phases','failures','ok','physical_win11_tested')},indent=2))
sys.exit(0 if report['ok'] else 1)
