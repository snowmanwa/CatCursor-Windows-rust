#!/usr/bin/env python3
"""Retrieve immutable, already-tested native PawCursor 1.0.0 bytes for packaging."""
import hashlib,json,pathlib as P,subprocess,zipfile,io,struct
repo='snowmanwa/CatCursor-Windows-rust'
SOURCE='71c678dda2d419f9333b8becd89be93594988eee'
RUN=52948295757
sha=lambda b:hashlib.sha256(b).hexdigest()
def api(path):return json.loads(subprocess.check_output(['gh','api',path]))
r=api(f'repos/{repo}/actions/runs/{RUN}')
assert r['head_sha']==SOURCE and r['status']=='completed' and r['conclusion']=='success'
jobs=api(f'repos/{repo}/actions/runs/{RUN}/jobs?per_page=100')['jobs']
assert len(jobs)==2 and all(j['conclusion']=='success' for j in jobs)
artifacts=api(f'repos/{repo}/actions/runs/{RUN}/artifacts?per_page=100')['artifacts']
out=P.Path('candidate-input');out.mkdir()
for arch,machine in [('x64',0x8664),('arm64',0xaa64)]:
 name=f'PawCursor-v1.0.0-Windows-{arch}.exe'
 a=[x for x in artifacts if x['name']==f'pawcursor-v100-{arch}' and not x['expired']]
 assert len(a)==1 and a[0]['digest'].startswith('sha256:')
 ident=a[0]['id'];digest=a[0]['digest'][7:]
 raw=subprocess.check_output(['gh','api',f'repos/{repo}/actions/artifacts/{ident}/zip'])
 assert sha(raw)==digest
 d=out/arch;d.mkdir()
 with zipfile.ZipFile(io.BytesIO(raw)) as z:
  assert z.testzip() is None and set(z.namelist())=={name,'build-proof.json','pe-dependents.txt'}
  proof=json.loads(z.read('build-proof.json').decode('utf-8-sig'))
  assert proof['source_commit']==SOURCE and proof['version']=='1.0.0' and proof['architecture']==arch and proof['candidate_only']
  assert proof['native_unit_tests']=='passed' and proof['startup_bench']=='passed' and proof['dynamic_msvc_runtime'] is False
  assert proof['brand']=='PawCursor' and proof['pe_machine']==f'0x{machine:04x}'
  exe=z.read(name);size=len(exe);exe_hash=sha(exe);assert size==proof['exe']['bytes'] and exe_hash==proof['exe']['sha256']
  assert exe[:2]==b'MZ';off=struct.unpack_from('<I',exe,60)[0];assert exe[off:off+4]==b'PE\0\0' and struct.unpack_from('<H',exe,off+4)[0]==machine and struct.unpack_from('<H',exe,off+24)[0]==0x20b
  (d/name).write_bytes(exe);(d/'build-proof.json').write_text(json.dumps(proof,indent=2)+'\n')
  (d/'pe-dependents.txt').write_bytes(z.read('pe-dependents.txt'))
 (d/'ci-provenance.json').write_text(json.dumps({'native_run':RUN,'source_commit':SOURCE,'artifact_id':ident,'artifact_digest':digest},indent=2)+'\n')
 print(arch,name,size,exe_hash)
