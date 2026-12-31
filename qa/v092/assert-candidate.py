#!/usr/bin/env python3
"""v0.9.2 updater-only provenance checks; no claim of actual native QA."""
import argparse, copy, hashlib, json, pathlib, re, subprocess, tomllib
p=argparse.ArgumentParser()
p.add_argument('--root',type=pathlib.Path,default=pathlib.Path('.'))
p.add_argument('--out',type=pathlib.Path,required=True)
a=p.parse_args(); root=a.root.resolve()
base='238ed0a8116dbd30846db9480c19ca4ee98ab584'
def git(*args): return subprocess.check_output(['git','-C',str(root),*args])
head=git('rev-parse','HEAD').decode().strip()
assert subprocess.call(['git','-C',str(root),'merge-base','--is-ancestor',base,head])==0,'baseline not ancestor'
pack=root/'assets/animal-pack/animals.ccpack.deflate'
digest=hashlib.sha256(pack.read_bytes()).hexdigest()
assert digest=='c8bf41104df309bdfb4b149171354d844dea98170bd482b33d5799cd1ffed51f'
assert git('diff','--name-only',base,head,'--','assets','src/rest_data','qa/v16/golden108.csv','qa/m2','qa/v182/generate-manifest.py')==b'','immutable source inputs differ'
# All non-updater engine, audio, cache, rendering, movement and asset code must be unchanged.
allow={'src/app.rs','src/main.rs','src/updates.rs','src/update_download.rs','src/update_install.rs',
       'src/update_ui.rs','src/host.rs','src/pump.rs','src/settings_ui.rs','src/modern_settings.rs',
       'src/config.rs'}
diff=git('diff','--name-only',base,head).decode().splitlines()
changed_src=[f for f in diff if f.startswith('src/')]
assert all(f in allow for f in changed_src),f'unexpected non-updater product source edits: {set(changed_src)-allow}'
assert {'src/update_download.rs','src/update_install.rs'}<=set(changed_src),'updater modules missing'
assert git('diff','--name-only',base,head,'--','build.rs')==b'','build.rs changed'
# Existing package settings and dependencies stay exactly the same. The new updater
# uses existing sha2/serde_json and the existing Windows system libraries.
old=tomllib.loads(git('show',base+':Cargo.toml').decode());new=tomllib.loads((root/'Cargo.toml').read_text(encoding='utf-8'))
assert new['package']['version']=='0.9.2','candidate must be v0.9.2'
old['package']['version']='0.9.2'
assert old==new,'Cargo package changed beyond version (new dependency/feature/profile?)'
old_lock=tomllib.loads(git('show',base+':Cargo.lock').decode());new_lock=tomllib.loads((root/'Cargo.lock').read_text(encoding='utf-8'))
roots=[x for x in old_lock['package'] if x['name']=='catcursor-rust']
assert len(roots)==1 and roots[0]['version']=='0.9.1'
roots[0]['version']='0.9.2'
assert old_lock==new_lock,'locked packages changed beyond own version'
old_rc=git('show',base+':resources/app.rc').decode()
new_rc=(root/'resources/app.rc').read_text(encoding='utf-8')
assert new_rc.replace('\r\n','\n')==old_rc.replace('\r\n','\n').replace('0,9,1,0','0,9,2,0').replace('"0.9.1"','"0.9.2"'),'resource changes beyond version'
assert git('diff','--name-only',base,head,'--','resources')==b'resources/app.rc\n','unexpected resource changes'
a.out.parent.mkdir(parents=True,exist_ok=True)
report={'baseline_commit':base,'source_commit':head,'version':'0.9.2','pack_wrapper_sha256':digest,
        'pack_wrapper_bytes':pack.stat().st_size,'pack_raw_sha256':'ee308dd4f1e6eba407d1772a8059b5c6f21d306ec557a9655b1f90bc3854894f',
        'changed_product_sources':changed_src,'all_changed':diff,'unchanged_locked_dependencies':True,
        'unchanged_non_updater_engine_sources':True,'unchanged_cache_renderer_assets':True,
        'scope':'static source/asset provenance only; native runtime tests remain required','physical_win11_tested':False}
a.out.write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report,indent=2))
