#!/usr/bin/env python3
"""Retrieve immutable, already-tested native 0.9.5 bytes for packaging."""
import hashlib,json,pathlib as P,subprocess,zipfile,io,struct
repo='snowmanwa/CatCursor-Windows-rust'
SOURCE='aae45d1154ea324f9d89910f8c88baf9c7a4ffcc'
RUN=52942662655
sha=lambda b:hashlib.sha256(b).hexdigest()
def api(path):return json.loads(subprocess.check_output(['gh','api',path]))
r=api(f'repos/{repo}/actions/runs/{RUN}')
assert r['head_sha']==SOURCE and r['status']=='completed' and r['conclusion']=='success'
jobs=api(f'repos/{repo}/actions/runs/{RUN}/jobs?per_page=100')['jobs']
assert len(jobs)==2 and all(j['conclusion']=='success' for j in jobs)
# Independently completed updater tests: real WinHTTP 403/429 fallback both architectures.
q=api(f'repos/{repo}/actions/runs/52942163464')
assert q['head_sha']=='3f0bf20549a4fae6ac3d4516d8e3749ab09faa86' and q['conclusion']=='success'
assert len(api(f'repos/{repo}/actions/runs/52942163464/jobs?per_page=100')['jobs'])==3 and all(j['conclusion']=='success' for j in api(f'repos/{repo}/actions/runs/52942163464/jobs?per_page=100')['jobs'])
artifacts=api(f'repos/{repo}/actions/runs/{RUN}/artifacts?per_page=100')['artifacts']
out=P.Path('candidate-input');out.mkdir()
for arch,ident,digest,exe_hash,size,machine in [
 ('x64',18320826151,'6a7b5b92542eb2ff7bbdb17a8ba25b0681dbd617e555a1999f559f00897f0db2','05f8044412c0c5f30f2b1420d14a878b8836ea82e00542fdfdfce54585236b6b',5318144,0x8664),
 ('arm64',18319993635,'af10db52b4238539b2064042ee3d69c28581517cf71cb6ad56194133493d6087','c1c264a71da910dc0616509b49d09defce841c49e640079f6647a29d3bc9a499',4921856,0xaa64)
]:
 name=f'CatCursor-Rust-v0.9.5-Windows-{arch}.exe'
 a=[x for x in artifacts if x['id']==ident and x['name']==f'v095-native-candidate-{arch}' and not x['expired']]
 assert len(a)==1 and a[0]['digest']=='sha256:'+digest
 raw=subprocess.check_output(['gh','api',f'repos/{repo}/actions/artifacts/{ident}/zip'])
 assert sha(raw)==digest
 d=out/arch;d.mkdir()
 with zipfile.ZipFile(io.BytesIO(raw)) as z:
  assert z.testzip() is None and set(z.namelist())=={name,'build-proof.json','pe-dependents.txt'}
  proof=json.loads(z.read('build-proof.json').decode('utf-8-sig'))
  assert proof['source_commit']==SOURCE and proof['version']=='0.9.5' and proof['architecture']==arch and proof['candidate_only']
  assert proof['native_unit_tests']=='passed' and proof['startup_bench']=='passed' and proof['dynamic_msvc_runtime'] is False
  assert proof['updater_qa_run']==52942163464 and proof['pe_machine']==f'0x{machine:04x}'
  exe=z.read(name);assert len(exe)==proof['exe']['bytes']==size and sha(exe)==proof['exe']['sha256']==exe_hash
  assert exe[:2]==b'MZ';off=struct.unpack_from('<I',exe,60)[0];assert exe[off:off+4]==b'PE\0\0' and struct.unpack_from('<H',exe,off+4)[0]==machine and struct.unpack_from('<H',exe,off+24)[0]==0x20b
  (d/name).write_bytes(exe);(d/'build-proof.json').write_text(json.dumps(proof,indent=2)+'\n')
  (d/'pe-dependents.txt').write_bytes(z.read('pe-dependents.txt'))
 (d/'ci-provenance.json').write_text(json.dumps({'native_run':RUN,'source_commit':SOURCE,'artifact_id':ident,'artifact_digest':digest},indent=2)+'\n')
 print(arch,name,size,exe_hash)
