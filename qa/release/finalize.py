import json,pathlib,hashlib,subprocess,os
source,final=os.environ['SOURCE'],os.environ['FINAL']
def changed():return subprocess.check_output(['git','-C','final','diff','--name-only',source,final],text=True).splitlines()
allowed={'README.md','README.en.md','docs/RELEASE-v1.4.0.md','docs/gifs/groom.gif','docs/gifs/laser-chase.gif','docs/gifs/tail-chase.gif','docs/gifs/yarn-ball.gif','tools/release/assemble.py','tools/release/package-candidate.py'}
assert set(changed())==allowed
def stable(ref):
 lines=subprocess.check_output(['git','-C','final','ls-tree','-r',ref],text=True).splitlines()
 return sorted([l for l in lines if l.split('\t',1)[1] not in allowed])
left=stable(source);right=stable(final);assert left==right
equiv={'executable_build_commit':source,'executable_build_tree':'cc5806c59d7fb24b786293cfe2d458b60db40c44','release_commit':final,'release_tree':'872ab22eb9691f42ad10e2df788f82f64efab22d','changed_paths':sorted(allowed),'unchanged_exact_tree_entries':len(left),'unchanged_tree_entries_sha256':hashlib.sha256(('\n'.join(left)+'\n').encode()).hexdigest(),'build_inputs_unchanged':True,'note':'Reused byte-identical sealed native EXEs; a57 build provenance preserved. This is source equivalence, not a second build.'}
(pathlib.Path('source-equivalence.json')).write_text(json.dumps(equiv,indent=2)+'\n')
out=pathlib.Path('release-assets');p=out/'build-manifest.json';m=json.loads(p.read_text())
assert m['source_commit']==m['release_commit']==source
# Release source identity is the final source tree, executable actual build identity stays in nested evidence and explicit field.
m.update(source_commit=final,release_commit=final,executable_build_commit=source,source_equivalence=equiv,production_release_source_tree=equiv['release_tree'],source_commit_semantics='Release source identity verified equivalent to exact sealed executable build inputs. No second compilation; executable_build_commit records actual compilation.',candidate_only=False,published=False,publication_status_at_assembly='draft; GitHub release metadata is authoritative after publication',actual_v13_setup_upgrade=True,actual_v13_uninstaller_after_exe_only_update=True,old_binary_helper_auto_install_e2e_tested=False,actual_physical_desktop_tested=False,frozen_updater_actual_asset_parser_verified=True)
assert all(a['native_build']['source_commit']==source and a['setup_test']['source_commit']==source for a in m['architectures'].values())
p.write_text(json.dumps(m,indent=2)+'\n',encoding='utf-8')
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
sums=out/'SHA256SUMS.txt';sums.write_text(''.join(f'{sha(p)}  {p.name}\n' for p in sorted(out.iterdir()) if p!=sums),encoding='ascii')
assert len(list(out.iterdir()))==12
# Parser relevant metadata unchanged except valid release source SHA.
for arch,a in m['architectures'].items():
  old=f'CatCursor-Rust-v1.4.0-Windows-{arch}.exe';new=f'ChasePaw-v1.4.0-Windows-{arch}.exe'
  assert a['exe']['name']==old and sha(out/old)==a['exe']['sha256']==sha(out/new) and (out/old).stat().st_size==a['exe']['bytes']
print('FINAL_SOURCE_EQUIVALENCE',json.dumps(equiv));print('MANIFEST',sha(p),'SUMS',sha(sums))
