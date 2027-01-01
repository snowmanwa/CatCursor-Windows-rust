#!/usr/bin/env python3
"""Fail closed if v1.0.1 assets/renderer/cache/updater/installer change.

This is not a pixel test by itself. The native golden and DPI probes are separate.
"""
import hashlib,json,pathlib,subprocess,sys,tomllib
ROOT=pathlib.Path(__file__).resolve().parents[2]
BASE='aa30219070d7bbafbfde1538c5f12e438d423ff0'
HEAD=subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip()
def git(*a):return subprocess.check_output(['git',*a],cwd=ROOT)
def sha(b):return hashlib.sha256(b).hexdigest()
def tree(ref):
    out={}
    for entry in git('ls-tree','-rz','--full-tree',ref).split(b'\0'):
        if entry:
            t,p=entry.split(b'\t',1);mode,typ,oid=t.decode().split()
            if typ=='blob':out[p.decode()]=oid
    return out
files=set('animal_hooks animals_gen audio_native cache clip_index d2d dog_exact draw_sink gait_envelope panda_hooks pose render retriever_exact rig_draw rig_engine rig_render small_exact species_hooks standard_paint yarn_draw rest_clips update_download update_install update_ui updates installation'.split())
def protected(p):
    return p.startswith(('assets/','src/rest_data/','src/m2/','installer/')) or (p.startswith('src/') and p[4:] in {f+'.rs' for f in files}) or (p.startswith('resources/') and p!='resources/app.rc') or p in ('build.rs','LICENSE','NOTICE.md')
old,new=tree(BASE),tree(HEAD)
paths=sorted(p for p in old.keys()|new.keys() if protected(p))
differences=[p for p in paths if old.get(p)!=new.get(p)]
records=[{'path':p,'git_blob':new[p],'sha256':sha(git('cat-file','blob',new[p]))} for p in paths if p in new]
old_manifest=tomllib.loads(git('show',BASE+':Cargo.toml').decode())
new_manifest=tomllib.loads(git('show',HEAD+':Cargo.toml').decode())
old_manifest['package']['version']=new_manifest['package']['version']
assert old_manifest==new_manifest,'Cargo changes beyond version; inspect independently'
for ref in (BASE,HEAD):
    assert git('show',ref+':assets/animal-pack/animals.ccpack.deflate')
assert sha(git('show',HEAD+':assets/animal-pack/animals.ccpack.deflate'))=='c8bf41104df309bdfb4b149171354d844dea98170bd482b33d5799cd1ffed51f'
locks=[tomllib.loads(git('show',r+':Cargo.lock').decode()) for r in (BASE,HEAD)]
for p in locks[0]['package']:
    if p['name']=='catcursor-rust' and 'source' not in p:p['version']='1.1.0'
assert locks[0]==locks[1],'unexpected dependency changes'
report={'source':HEAD,'baseline':BASE,'protected_files':records,'changed_protected':differences,'protected_unchanged':not differences,'physical_windows_tested':False,'scope':'Exact tracked asset/render/cache/updater/installer identity only, not a substitute for native interaction or pixel QA'}
out=pathlib.Path(sys.argv[1]);out.parent.mkdir(parents=True,exist_ok=True);out.write_text(json.dumps(report,indent=2)+'\n')
print(json.dumps({'source':HEAD,'protected_count':len(records),'changed_protected':differences,'ok':not differences},indent=2))
if differences:sys.exit(1)
