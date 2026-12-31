#!/usr/bin/env python3
"""Independent native 540-sample render regression against released v0.9.1 exact ledger."""
import argparse,csv,hashlib,io,json,pathlib,re,sys
p=argparse.ArgumentParser();p.add_argument('--baseline',type=pathlib.Path,required=True);p.add_argument('--candidate',type=pathlib.Path,required=True);p.add_argument('--out',type=pathlib.Path,required=True);a=p.parse_args()
want='fe02b5c379290029dcf1520257d67080a374eabb31a9a648b37e16bd8bade857'
raw=a.baseline.read_bytes()
assert hashlib.sha256(raw).hexdigest()==want,'published baseline ledger hash mismatch'
with io.StringIO(raw.decode('utf-8-sig'),newline='') as f: old=list(csv.DictReader(f))
new=json.loads(a.candidate.read_text(encoding='utf-8-sig'))
assert len(old)==len(new['rows'])==new['samples']==540
assert len({r['id'] for r in new['rows']})==540 and len({r['id'] for r in old})==540
assert new['sessions']==180 and new['newPackLoads']==0 and not new['packLoadedAfter']
keys=('coat','kind','direction','frame','id','apiScale')
rows=[]
for b,n in zip(old,new['rows'],strict=True):
 expected={k: b[k] for k in keys};row={**expected}
 ok=b['ok']=='True' and all(str(n[k])==b[k] for k in keys)
 for f in ('commandsSha256','cropSha256'):
  assert re.fullmatch('[0-9a-f]{64}',b['v091_'+f])
  v=n[f]
  ok=ok and isinstance(v,str) and bool(re.fullmatch('[0-9a-f]{64}',v)) and b['v091_'+f]==v
  row['v091_'+f]=b['v091_'+f];row['v092_'+f]=v
 row['v091_cropXYWH']=json.loads(b['v091_cropXYWH']);row['v092_cropXYWH']=n['cropXYWH']
 row['ok']=bool(ok and row['v091_cropXYWH']==row['v092_cropXYWH']);rows.append(row)
a.out.mkdir(parents=True,exist_ok=True);table=a.out/'same-pack-transitions540-v092.csv'
with table.open('w',encoding='utf-8',newline='') as f:
 w=csv.DictWriter(f,fieldnames=list(rows[0]));w.writeheader();w.writerows(rows)
result={'baseline_released_ledger_sha256':want,'samples':540,'exact':sum(r['ok'] for r in rows),
        'native_crop_and_commands':True,'candidate_sessions':new['sessions'],'candidate_pack_reloads':new['newPackLoads'],
        'comparison_table_sha256':hashlib.sha256(table.read_bytes()).hexdigest(),
        'first_failures':[r for r in rows if not r['ok']][:20],'physical_win11_tested':False}
result['ok']=result['exact']==540
(a.out/'transition-summary.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result,indent=2));sys.exit(0 if result['ok'] else 1)
