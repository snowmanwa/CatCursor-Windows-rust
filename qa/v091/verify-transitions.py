#!/usr/bin/env python3
import argparse, csv, hashlib, json, pathlib, re, sys
p=argparse.ArgumentParser();p.add_argument('--baseline',type=pathlib.Path,required=True);p.add_argument('--candidate',type=pathlib.Path,required=True);p.add_argument('--out',type=pathlib.Path,required=True);a=p.parse_args()
read=lambda path:json.loads(path.read_text(encoding='utf-8-sig'))
old,new=read(a.baseline),read(a.candidate)
assert old['sessions']==new['sessions']==180 and old['samples']==new['samples']==540
assert old['newPackLoads']==new['newPackLoads']==0 and not old['packLoadedAfter'] and not new['packLoadedAfter']
assert len(old['rows'])==len(new['rows'])==540
rows=[]
keys=('coat','kind','direction','frame','id','apiScale')
for before,after in zip(old['rows'],new['rows']):
 assert all(before[k]==after[k] for k in keys)
 row={k:before[k] for k in keys};good=True
 for k in ('commandsSha256','cropSha256'):
  for val in (before[k],after[k]):assert isinstance(val,str) and re.fullmatch('[a-f0-9]{64}',val),'must be native Windows crop evidence'
  row['v090_'+k]=before[k];row['v091_'+k]=after[k];good=good and before[k]==after[k]
 row['v090_cropXYWH']=before['cropXYWH'];row['v091_cropXYWH']=after['cropXYWH'];row['ok']=good and before['cropXYWH']==after['cropXYWH'];rows.append(row)
assert len({r['id'] for r in rows})==540
a.out.mkdir(parents=True,exist_ok=True)
csvpath=a.out/'same-pack-transitions540.csv'
with csvpath.open('w',encoding='utf-8',newline='') as f:
 w=csv.DictWriter(f,fieldnames=list(rows[0]));w.writeheader();w.writerows(rows)
proof={'samples':540,'exact':sum(r['ok'] for r in rows),'native_crop_and_full_commands':True,'sha256_ledger':hashlib.sha256(csvpath.read_bytes()).hexdigest(),'same_combined':old['sha256']==new['sha256'] and old['cropSha256']==new['cropSha256'],'first_failures':[r for r in rows if not r['ok']][:20],'physical_win11_tested':False}
proof['ok']=proof['exact']==540 and proof['same_combined'];(a.out/'transition-summary.json').write_text(json.dumps(proof,indent=2)+'\n');print(json.dumps(proof,indent=2));sys.exit(0 if proof['ok'] else 1)
