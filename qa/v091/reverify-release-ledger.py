#!/usr/bin/env python3
"""Reverify exact published ledger from immutable old/new Actions ZIP artifacts.
No rendering, recompression assumptions or acceptance threshold.
"""
import argparse,csv,gzip,hashlib,io,json,pathlib,zipfile
p=argparse.ArgumentParser();p.add_argument('--pins',type=pathlib.Path,required=True);p.add_argument('--archives',type=pathlib.Path,required=True);p.add_argument('--released',type=pathlib.Path,required=True);p.add_argument('--out',type=pathlib.Path,required=True)
a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True);sha=lambda b:hashlib.sha256(b).hexdigest()
pub=a.released.read_bytes();assert sha(pub)=='2ed831917d117398de73b5fab0903283a9789450542250d1bcc792f655531a61';raw=gzip.decompress(pub);assert sha(raw)=='9aa340b062d994e48b90d7357b02fd834da7c85054c24adb64876682b1ecbd0f'
assert pub[9]==255 and sha(pub[:9]+bytes([3])+pub[10:])=='aba09f28005f9ac78e37e7e16d073be29212f26d81f1734e77b79237a9b7b1f6'
pins=json.loads(a.pins.read_text());summary={'published_asset_id':975854735,'published_gzip_sha256':sha(pub),'published_raw_sha256':sha(raw),'published_raw_bytes':len(raw),'gzip_header_only_difference':{'byte_offset':9,'published_os':255,'staging_os':3},'prepublication_gzip_sha256':'aba09f28005f9ac78e37e7e16d073be29212f26d81f1734e77b79237a9b7b1f6','groups':{}}
for key in ('old','new'):
    entries=pins['groups'][key];assert len(entries)==8;rows=[];checks=[]
    for i,entry in enumerate(entries):
        z=a.archives/key/f'shard{i}.zip';data=z.read_bytes();assert len(data)==entry['bytes'] and sha(data)==entry['sha256'],z
        with zipfile.ZipFile(io.BytesIO(data)) as f:
            names=[n for n in f.namelist() if n.endswith('comparison/report.json')];assert len(names)==1
            report=f.read(names[0]);d=json.loads(report)
            assert d['new_strict_pass'] and d['sample_errors']==0 and d['manifest_total']==3630 and d['selected']==len(d['rows'])
            assert d['manifest_sha256']=='acff0ae563b52f3a77d3d60f065f313a16bf8e06af0e0afcf0f7598376ef9ddc'
            rows+=d['rows'];x=a.out/key/f'shard{i}'/'comparison';x.mkdir(parents=True,exist_ok=True);(x/'report.json').write_bytes(report)
        checks.append({**entry,'verified_zip_sha256':sha(data),'report_sha256':sha(report),'samples':d['selected']})
    rows.sort(key=lambda r:r['manifest_index']);assert len(rows)==3630 and [r['manifest_index'] for r in rows]==list(range(3630))
    fields=list(dict.fromkeys(k for r in rows for k in r))
    buff=io.StringIO(newline='');w=csv.DictWriter(buff,fieldnames=fields);w.writeheader();w.writerows({k:json.dumps(v,ensure_ascii=False) if isinstance(v,(dict,list,tuple)) else v for k,v in r.items()} for r in rows)
    data=buff.getvalue().encode('utf-8');same=data==raw
    summary['groups'][key]={'samples':len(rows),'columns':len(fields),'artifacts':checks,'canonical_csv_sha256':sha(data),'raw_csv_identical_to_published':same}
    (a.out/f'{key}-reconstructed.csv').write_bytes(data)
    if not same:
        x=next((i for i,(v,u) in enumerate(zip(data,raw)) if v!=u),min(len(data),len(raw)))
        summary['groups'][key]['first_raw_difference_offset']=x
        (a.out/'reconstruction-summary.json').write_text(json.dumps(summary,indent=2)+'\n')
        raise RuntimeError(f'{key} canonical CSV differs from release at byte {x}')
summary['both_full_csv_byte_identical']=True;summary['no_rerender']=True;summary['physical_win11_tested']=False
(a.out/'reconstruction-summary.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps({k:v for k,v in summary.items() if k!='groups'},indent=2));print('Historical and candidate canonical CSVs both exactly identical: 3630 rows x 62 columns')
