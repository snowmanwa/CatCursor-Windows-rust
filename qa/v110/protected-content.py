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
files=set('animal_hooks animals_gen audio_native cache clip_index d2d dog_exact draw_sink panda_hooks pose retriever_exact rig_draw rig_engine rig_render small_exact species_hooks standard_paint yarn_draw rest_clips update_download update_install update_ui updates installation'.split())
def protected(p):
    return p.startswith(('assets/','src/rest_data/','src/m2/','installer/')) or (p.startswith('src/') and p[4:] in {f+'.rs' for f in files}) or (p.startswith('resources/') and p!='resources/app.rc') or p in ('build.rs','LICENSE','NOTICE.md')
old,new=tree(BASE),tree(HEAD)
paths=sorted(p for p in old.keys()|new.keys() if protected(p))
differences=[p for p in paths if old.get(p)!=new.get(p)]
records=[{'path':p,'git_blob':new[p],'sha256':sha(git('cat-file','blob',new[p]))} for p in paths if p in new]

# Permit only the explicitly approved geometry-reader addition to render.rs.
# The renderer's executable math and old crop/command implementation are
# otherwise byte-for-byte identical.
def file_at(ref,path):return git('show',ref+':'+path)
old_render,new_render=(file_at(r,'src/render.rs')for r in (BASE,HEAD))
accessor=b' pub(crate) fn placement_geometry(&self)->(&[(f32,f32)],f32){(&self.edge,self.top)}\n'
# Permit leading-space indentation only; do not normalize other source bytes.
new_lines=new_render.splitlines(keepends=True)
matches=[x for x in new_lines if x.strip()==accessor.strip()]
assert len(matches)==1 and new_render.replace(matches[0],b'',1)==old_render,'render.rs changed beyond authorized read-only accessor'
# Envelope metadata additions are allowed; original hull/TOP arrays and
# numerical placement function must remain bit-identical in source.
old_env,new_env=(file_at(r,'src/gait_envelope.rs')for r in (BASE,HEAD))
def region(b,start,end):
    a=b.index(start);z=b.index(end,a)
    return b[a:z]
hull_a,hull_b=(region(b,b'const HULLS:',b'#[derive(Default)] pub(super) struct Envelope')for b in (old_env,new_env))
def old_place(b):return region(b,b' pub(super) fn place(',b'\n }')+b'\n }'
assert hull_a==hull_b and old_place(old_env)==old_place(new_env),'legacy hull/TOP or placement math changed'
old_update=region(old_env,b' pub(super) fn update(',b' pub(super) fn place(')
new_update=region(new_env,b' pub(super) fn update(',b' pub(super) fn place(')
normalized=new_update.replace(b'self.edge.clear();self.footprint=None;',b'self.edge.clear();').replace(
 b'let q=(px*grow*scale as f32,py*grow*scale as f32);self.edge.push(q);if let Some(f)=&mut self.footprint{f.include(q.0,q.1);}else{self.footprint=Some(Footprint::from_point(q.0,q.1));}',
 b'self.edge.push((px*grow*scale as f32,py*grow*scale as f32));')
assert normalized==old_update,'legacy envelope edge generation changed beyond footprint bookkeeping'
partial=[{'path':'src/render.rs','old_sha256':sha(old_render),'new_sha256':sha(new_render),'unchanged_after_removing_readonly_accessor':True},
 {'path':'src/gait_envelope.rs','old_sha256':sha(old_env),'new_sha256':sha(new_env),'legacy_arrays_and_place_identical':True,'legacy_edge_math_identical_excluding_footprint_bookkeeping':True}]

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
report={'source':HEAD,'baseline':BASE,'protected_files':records,'changed_protected':differences,'approved_partial_changes':partial,'protected_unchanged':not differences,'physical_windows_tested':False,'scope':'Exact tracked asset/render/cache/updater/installer identity only, not a substitute for native interaction or pixel QA'}
out=pathlib.Path(sys.argv[1]);out.parent.mkdir(parents=True,exist_ok=True);out.write_text(json.dumps(report,indent=2)+'\n')
print(json.dumps({'source':HEAD,'protected_count':len(records),'changed_protected':differences,'ok':not differences},indent=2))
if differences:sys.exit(1)
