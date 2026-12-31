#!/usr/bin/env python3
"""Validate diagnostic traces. Wall spans overlap; never report them as CPU."""
import argparse,json,re
from pathlib import Path
p=argparse.ArgumentParser();p.add_argument('--root',type=Path,required=True);a=p.parse_args();root=a.root
def load(p):return json.loads(p.read_text(encoding='utf-8-sig'))
def need(b,m):
 if not b:raise RuntimeError(m)
def parse(p):
 vals={};special={}
 for line in p.read_text(encoding='utf-8-sig').splitlines():
  if line.startswith('probe '):
   v=line.split()
   need(v[1] not in special and v[1] not in vals,f'duplicate probe metric: {p} {v[1]}')
   if len(v)==3: special[v[1]]=int(v[2]) if v[2].isdigit() else v[2]
   elif len(v)==5: vals[v[1]]={'calls':int(v[2]),'wall_ns':int(v[3]),'units':int(v[4])}
   else:raise RuntimeError(f'malformed probe line: {p} {line}')
 need(isinstance(special.get('thread_cpu_100ns'),int) and isinstance(special.get('thread_cycles'),int),f'Missing native thread CPU/cycle measurements: {p}')
 return {'source':str(p.relative_to(root)),'thread_cpu_s':special['thread_cpu_100ns']/1e7,'thread_cycles':special['thread_cycles'],'pack_loads_since_begin':special.get('pack_loads_after_2s'),'metrics':vals}
def metric(d,key,field):return d['metrics'].get(key,{}).get(field,0)
report={'schema':'ccr-native-segments-v1','diagnostic_only':True,'notes':'Instrumented source-copy binaries; spans are inclusive wall elapsed and overlap/nested, worker sum exceeds elapsed. Thread CPU/cycles only measured at boundaries. Not a release CPU gate.'}
for phase in ('active60','idle','baked-warm'):
 d=root/phase/phase;s=load(d/'summary.json');v=parse(d/'benchmark.txt')
 need(metric(v,'cache.frame','calls')>0 and metric(v,'motion.tick.inclusive','calls')>0,f'{phase}: no real measured work')
 need(s['metadata']['actual_baked_state']==(2 if phase=='baked-warm' else 0),f'{phase}: bake state mismatch')
 if phase=='baked-warm':need(load(root/phase/'benchmark-warm-prepare/warm-cache-unchanged.json')['unchanged'] is True,'warm cache changed')
 v['process_cpu_one_core_pct']=s['cpu_one_core_pct'];v['sampled_wall_s']=s['sampled_wall_seconds'];v['pack_state']=s['metadata']['actual_baked_state'];v['private_mib']=s['private_mib']['time_weighted_mean'];report[phase]=v
coldroot=root/'normal-cold';d=coldroot/'baked-ready-normal';s=load(coldroot/'normal-cold/summary.json');pack=load(d/'baked-pack.json');expected=pack['count']
need(expected==5520 and s['metadata']['pack_sha256']==pack['sha256'],'actual longhair 5520 pack missing')
profs=sorted(d.glob('cold-profile-*.txt'));coordinator=[];workers=[];generation=None
for p in profs:
 line=p.read_text(encoding='utf-8-sig').splitlines()[0];h=line.split()
 need(len(h)==6 and h[0]=='cold_profile' and int(h[3])==14 and float(h[4])==float(pack['scale']) and int(h[5])==expected,f'wrong profile identity {line}')
 if generation is None:generation=h[2]
 need(generation==h[2],'mixed coordinator generations')
 v=parse(p);v['kind']=h[1]
 if h[1]=='coordinator':coordinator.append(v)
 elif re.fullmatch(r'catcursor-bake-worker-\d+',h[1]):workers.append(v)
 else:raise RuntimeError(f'unknown thread {h[1]}')
need(len(coordinator)==1 and 1<=len(workers)<=6 and len({x['kind'] for x in workers})==len(workers),'missing/duplicate coordinator/worker')
totals={}
for w in workers:
 for k,v in w['metrics'].items():
  a=totals.setdefault(k,dict(calls=0,wall_ns=0,units=0))
  for key in a:a[key]+=v[key]
for key in ('cold.frames','cold.render.inclusive','cold.png_encode','cold.append.inclusive','cold.write','cold.ordered_wait'):
 need(totals.get(key,{}).get('calls')==expected,f'cold stage {key} count != actual pack records')
need(totals['cold.frames']['units']==expected,'cold frames count mismatch')
header=24 if load(coldroot/'machine.json')['cache_revision']=='frame-cache-v8' else 88
need(totals['cold.png_bytes']['units']+expected*24+header==pack['bytes'],'encoded bytes/frame records differ from committed cache bytes')
need(totals['d2d.render']['calls']>=expected and totals['rig.command.inclusive']['calls']==totals['d2d.render']['calls'],'raster actual work count mismatch')
report['normal-cold']={'actual_pack':pack,'process_cold_wall_s':s['metadata']['cold_wall_seconds'],'process_cpu_one_core_pct':s['cpu_one_core_pct'],'worker_count':len(workers),'worker_thread_cpu_s':sum(x['thread_cpu_s'] for x in workers),'worker_cycles':sum(x['thread_cycles'] for x in workers),'worker_metric_totals':totals,'coordinator':coordinator[0],'workers':workers}
(root/'profile-report.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf-8')
print(json.dumps({'diagnostic_only':True,'cold_wall_s':s['metadata']['cold_wall_seconds'],'cold_worker_count':len(workers),'cold_worker_cpu_s':report['normal-cold']['worker_thread_cpu_s'],'cold_worker_totals':totals,'coordinator':coordinator[0],'active_thread_cpu_s':report['active60']['thread_cpu_s'],'warm_thread_cpu_s':report['baked-warm']['thread_cpu_s']},indent=2))
