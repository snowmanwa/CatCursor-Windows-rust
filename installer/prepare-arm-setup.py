#!/usr/bin/env python3
"""Wait for exact independently verified candidate and x64 setup, without assuming ARM scroll result."""
import pathlib as P,hashlib,json,subprocess,time,zipfile
repo='snowmanwa/CatCursor-Windows-rust'
source='29035a38b40c80079365504631257c638f52bea6'
sha=lambda b:hashlib.sha256(b).hexdigest()
api=lambda path:json.loads(subprocess.check_output(['gh','api',path]))
def fetch(run,job,head,name):
 end=time.monotonic()+1200
 while True:
  r=api(f'repos/{repo}/actions/runs/{run}')
  assert r['head_sha']==head
  j=api(f'repos/{repo}/actions/jobs/{job}')
  if j['status']=='completed':assert j['conclusion']=='success',j;break
  assert time.monotonic()<end,'native prerequisite timeout';time.sleep(15)
 a=[x for x in api(f'repos/{repo}/actions/runs/{run}/artifacts?per_page=100')['artifacts'] if x['name']==name and not x['expired']]
 assert len(a)==1,a;a=a[0]
 path=P.Path(name+'.zip')
 with path.open('wb') as f:subprocess.run(['gh','api',f'repos/{repo}/actions/artifacts/{a["id"]}/zip'],stdout=f,check=True)
 assert sha(path.read_bytes())==a['digest'].removeprefix('sha256:')
 return zipfile.ZipFile(path),a
out=P.Path('setup-dual');out.mkdir()
z,a=fetch(52939636572,163902321595,'a950a55f0e0a13f7772e06b26954b01566ee7ce5','arm64-frozen-native-candidate')
with z:
 assert z.testzip() is None
 # The frozen candidate artifact path is the package directory; adapt only
 # to one unambiguous enclosing directory if artifact common root differs.
 names=[n for n in z.namelist() if n.endswith('build-manifest.json')]
 assert len(names)==1
 prefix=names[0][:-len('build-manifest.json')]
 m=json.loads(z.read(names[0]));assert m['source_commit']==source and m['architecture']=='arm64' and m['version']=='0.9.4' and m['hard_gate_ok']
 d=out/'arm64';d.mkdir()
 for k in ('exe','zip','third_party_licenses'):
  f=m[k];n=f['name'];assert n==P.Path(n).name
  b=z.read(prefix+n);assert len(b)==f['bytes'] and sha(b)==f['sha256'];(d/n).write_bytes(b)
 (d/'build-manifest.json').write_text(json.dumps(m,indent=2))
 (d/'ci-provenance.json').write_text(json.dumps({'native_run':52939636572,'source_commit':source,'artifact_id':a['id'],'artifact_digest':a['digest']},indent=2))
z,a=fetch(52939584079,163902148121,'42e5388f9e07e5b93fd501d6d1df6fbeb5e8a854','v094-setup-bundle-x64')
with z:
 assert z.testzip() is None
 d=out/'x64';d.mkdir()
 p=json.loads(z.read('x64/setup-build-proof.json').decode('utf-8-sig'));n='CatCursor-Rust-v0.9.4-Windows-x64-Setup.exe';b=z.read('x64/'+n)
 assert p['source_commit']==source and p['architecture']=='x64' and sha(b)==p['setup_sha256']
 (d/n).write_bytes(b);(d/'setup-build-proof.json').write_text(json.dumps(p,indent=2))
print('Verified exact arm64 candidate and x64 setup.')
