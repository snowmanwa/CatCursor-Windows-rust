#!/usr/bin/env python3
"""Compare every candidate native row to released v0.9 evidence and fresh C++.
Do not compare old C++ asset differences as a Rust regression.
"""
import argparse,csv,gzip,hashlib,io,json,pathlib,re,sys
p=argparse.ArgumentParser();p.add_argument('--root',type=pathlib.Path,required=True);p.add_argument('--released',type=pathlib.Path,required=True);p.add_argument('--out',type=pathlib.Path,required=True);a=p.parse_args()
# The local staging gzip and published gzip have identical decompressed CSV
# content but different envelope bytes. Preserve both hashes, require only
# the actual published immutable artifact AND its canonical raw CSV.
staging_gzip_sha='aba09f28005f9ac78e37e7e16d073be29212f26d81f1734e77b79237a9b7b1f6'
gold=a.released.read_bytes()
goldsha=hashlib.sha256(gold).hexdigest()
assert goldsha=='2ed831917d117398de73b5fab0903283a9789450542250d1bcc792f655531a61','public release gzip SHA mismatch'
# RFC1952 header byte 9 encodes OS only. Published gzip marks unknown
# (255); Python3.12 Unix staging marked 3. The original staging SHA can
# be recovered by precisely this single-byte header substitution.
assert gold[:3]==b'\x1f\x8b\x08' and gold[9]==255
staging_envelope=gold[:9]+bytes([3])+gold[10:]
assert hashlib.sha256(staging_envelope).hexdigest()==staging_gzip_sha,'historical staging envelope differs beyond OS byte'
raw=gzip.decompress(gold);rawsha=hashlib.sha256(raw).hexdigest()
assert rawsha=='9aa340b062d994e48b90d7357b02fd834da7c85054c24adb64876682b1ecbd0f','released canonical raw CSV SHA mismatch'
with io.StringIO(raw.decode('utf-8-sig'),newline='') as f: old=list(csv.DictReader(f))
assert len(old)==3630 and len(set(r['sample_id'] for r in old))==3630
old_by={r['sample_id']:r for r in old};shards=sorted(a.root.rglob('comparison/report.json'));assert len(shards)==8
a.out.mkdir(parents=True,exist_ok=True)
rows=[];seen=set();seenidx=set();manifest=set();errors=[]
fields=['group','coat_index','skin','clip_kind','action','direction_index','direction_count','frame_index','frame_count','normalized_time','time_seconds','yaw_radians','yaw_degrees','api_scale','effective_draw_scale','global_opacity','source_kind','source_direction','source_frame','blend_alpha']
for path in shards:
 report=json.loads(path.read_text(encoding='utf-8-sig'));manifest.add(report['manifest_sha256'])
 assert report['manifest_total']==3630 and report['selected']==len(report['rows'])
 for r in report['rows']:
  idx=r['manifest_index'];sid=r['sample_id'];assert idx not in seenidx and sid not in seen;seenidx.add(idx);seen.add(sid)
  b=old_by[sid];o={'manifest_index':idx,'sample_id':sid,**{k:r[k] for k in fields}}
  equality=all(str(r[k])==b[k] for k in fields)
  ok=equality and not r['errors']
  for m in ('commands','raw600','crop'):
   prior=b['rust_'+m+'_sha256'];up=r.get('new_'+m+'_sha256');now=r.get('rust_'+m+'_sha256')
   o.update({f'v090_{m}_sha256':prior,f'fresh_cpp_{m}_sha256':up,f'v091_{m}_sha256':now})
   good=prior==up==now and isinstance(now,str) and bool(re.fullmatch('[0-9a-f]{64}',now))
   ok=bool(ok and good)
   if not good:o[f'{m}_first_difference']=r.get(f'new_to_rust_{m}_first_difference') or 'prior-v0.9 evidence differs; inspect fresh row'
  o['same_inputs']=equality;o['errors']=r['errors'];o['ok']=bool(ok);rows.append(o)
  if not ok:errors.append(o)
assert seenidx==set(range(3630)) and seen==set(old_by) and len(manifest)==1
rows.sort(key=lambda r:r['manifest_index']);names=list(dict.fromkeys(k for r in rows for k in r))
with (a.out/'same-pack-strict3630.csv').open('w',encoding='utf-8',newline='') as f:
 w=csv.DictWriter(f,fieldnames=names);w.writeheader();w.writerows({k:json.dumps(v,ensure_ascii=True) if isinstance(v,(dict,list,tuple)) else v for k,v in r.items()} for r in rows)
result={'baseline_released_evidence_sha256':goldsha,'baseline_released_raw_csv_sha256':rawsha,'baseline_prepublication_gzip_sha256':staging_gzip_sha,'gzip_header_only_difference':{'byte_offset':9,'published_os':255,'staging_os':3},'baseline_release_asset_id':975854735,'manifest_sha256':next(iter(manifest)),'samples':len(rows),'exact_all_three':sum(r['ok'] for r in rows),'first_failures':errors[:20],'full_csv_sha256':hashlib.sha256((a.out/'same-pack-strict3630.csv').read_bytes()).hexdigest(),'strict_ok':not errors,'physical_win11_tested':False}
(a.out/'strict-summary.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result,indent=2));sys.exit(0 if result['strict_ok'] else 1)
