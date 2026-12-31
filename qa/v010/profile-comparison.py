#!/usr/bin/env python3
"""Compare paired instrumentation without issuing a release/performance gate."""
import argparse,json
from pathlib import Path
p=argparse.ArgumentParser();p.add_argument('--baseline',type=Path,required=True);p.add_argument('--candidate',type=Path,required=True);p.add_argument('--out',type=Path,required=True);a=p.parse_args()
b=json.loads(a.baseline.read_text());c=json.loads(a.candidate.read_text())
if not b.get('diagnostic_only') or not c.get('diagnostic_only'):raise RuntimeError('instrumentation reports required')
def metric_rows(x,y):
 rows=[]
 for name in sorted(set(x)|set(y)):
  m=x.get(name);n=y.get(name)
  # Absent is unavailable/no execution, not an invented zero timing.
  rows.append(dict(stage=name,baseline=m,candidate=n,
   baseline_wall_us_per_call=(m['wall_ns']/m['calls']/1000 if m and m['calls'] else None),
   candidate_wall_us_per_call=(n['wall_ns']/n['calls']/1000 if n and n['calls'] else None)))
 return rows
coldb=b['normal-cold'];coldc=c['normal-cold'];pb=coldb['actual_pack'];pc=coldc['actual_pack']
if pb['count']!=pc['count'] or pb['count']!=5520 or pb['name']!=pc['name'] or pb['scale']!=pc['scale']:raise RuntimeError('cold work differs')
out={'diagnostic_only':True,'qualificationEligible':False,'order':'v0.9 source then optimized source, same runner','notes':'Instrumented measurements; inclusive overlapping wall spans and separate thread CPU/cycles. No release gate or claim.',
 'cold':{'count':pb['count'],'same_exact_committed_bytes':pb['sha256']==pc['sha256'],'baseline_pack_sha':pb['sha256'],'candidate_pack_sha':pc['sha256'],
 'baseline_process_wall_s':coldb['process_cold_wall_s'],'candidate_process_wall_s':coldc['process_cold_wall_s'],
 'baseline_worker_cpu_s':coldb['worker_thread_cpu_s'],'candidate_worker_cpu_s':coldc['worker_thread_cpu_s'],
 'baseline_worker_cpu_ms_per_frame':1000*coldb['worker_thread_cpu_s']/pb['count'],'candidate_worker_cpu_ms_per_frame':1000*coldc['worker_thread_cpu_s']/pc['count'],
 'workers_baseline':coldb['worker_count'],'workers_candidate':coldc['worker_count'],
 'worker_stages':metric_rows(coldb['worker_metric_totals'],coldc['worker_metric_totals']),
 'coordinator_stages':metric_rows(coldb['coordinator']['metrics'],coldc['coordinator']['metrics'])}}
for phase in ('active60','idle','baked-warm'):
 x=b[phase];y=c[phase];out[phase]={'baseline_thread_cpu_s':x['thread_cpu_s'],'candidate_thread_cpu_s':y['thread_cpu_s'],'baseline_cycles':x['thread_cycles'],'candidate_cycles':y['thread_cycles'],'stages':metric_rows(x['metrics'],y['metrics'])}
a.out.write_text(json.dumps(out,indent=2)+'\n',encoding='utf-8')
print('Diagnostic profile comparison written; not a production qualification.')
