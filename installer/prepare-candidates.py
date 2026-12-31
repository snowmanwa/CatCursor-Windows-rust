#!/usr/bin/env python3
"""Download and check the exact dual-native CI payloads; no publish rights."""
import pathlib as P, hashlib, json, subprocess, sys, zipfile
run=int(sys.argv[1]);source=sys.argv[2];out=P.Path(sys.argv[3]);out.mkdir(exist_ok=True)
repo='snowmanwa/CatCursor-Windows-rust'
sha=lambda x:hashlib.sha256(x).hexdigest()
def api(path):return json.loads(subprocess.check_output(['gh','api',path]))
j=api(f'repos/{repo}/actions/runs/{run}')
assert j['head_sha']==source and j['status']=='completed' and j['conclusion']=='success'
jobs=api(f'repos/{repo}/actions/runs/{run}/jobs?per_page=100')['jobs']
assert len(jobs)==4 and all(j['conclusion']=='success' for j in jobs)
artifacts=api(f'repos/{repo}/actions/runs/{run}/artifacts?per_page=100')['artifacts']
for arch in ['x64','arm64']:
 a=[v for v in artifacts if v['name']==f'v094-candidate-{arch}' and not v['expired']]
 assert len(a)==1; a=a[0]
 zfile=out/f'{arch}-candidate.zip'
 with zfile.open('wb') as f:subprocess.run(['gh','api',f'repos/{repo}/actions/artifacts/{a["id"]}/zip'],stdout=f,check=True)
 assert sha(zfile.read_bytes())==a['digest'].removeprefix('sha256:')
 root=out/arch;root.mkdir()
 with zipfile.ZipFile(zfile) as z:
  assert z.testzip() is None
  m=json.loads(z.read('build-manifest.json'))
  assert m['version']=='0.9.4' and m['source_commit']==source and m['architecture']==arch and m['hard_gate_ok'] and m['candidate_only'] and m['embedded_pack']['gate_ok']
  for kind in ['exe','zip','third_party_licenses']:
   f=m[kind];n=f['name'];assert n==P.Path(n).name
   raw=z.read(n);assert len(raw)==f['bytes'] and sha(raw)==f['sha256']
   (root/n).write_bytes(raw)
  (root/'build-manifest.json').write_text(json.dumps(m,indent=2))
  (root/'ci-provenance.json').write_text(json.dumps({'native_run':run,'source_commit':source,'artifact_id':a['id'],'artifact_digest':a['digest']},indent=2))
 zfile.unlink()
 print(arch,m['exe'],m['zip'])
