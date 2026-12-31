"""Instrument disposable copies only. Each replacement is anchored exactly once."""
import argparse, pathlib as P, subprocess as S, difflib, hashlib, json
p=argparse.ArgumentParser()
p.add_argument("kind",choices=["old","new"])
p.add_argument("evidence",type=P.Path)
a=p.parse_args()
pins={"old":"bc4381e52856458faa0acb311c40d20ccd40170a","new":"8a7ebbd55082d1dd627bdc917dbf86eb40d0a99b"}
raw=S.check_output(["git","show",pins[a.kind]+":src/cache.rs"])
original=raw.decode("utf-8")
source=original
def change(old,new):
    global source
    assert source.count(old)==1, ("anchor",a.kind,source.count(old),old)
    source=source.replace(old,new,1)
def begin(function):
    change(function,function+"""
 let profile_zero=Instant::now();let mut profile_marks=Vec::<(&str,f64)>::new();
 macro_rules! profile_mark {($n:expr)=>{{profile_marks.push(($n,profile_zero.elapsed().as_secs_f64()*1000.));}}}
""")
def mark_after(old,label):change(old,old+'profile_mark!("'+label+'");')
def emit(label):
    return 'eprintln!("CACHEPROFILE {}",serde_json::json!({"stage":"'+label+'","marks":profile_marks}));'
begin("fn bake(s:&Shared,j:Job,dir:&Path)->Result<Disk,String>{")
mark_after("let pack_guard=crate::m2::embedded::embedded_pack()?;","pack_acquired")
change("\n thread::scope(|scope|{","\n profile_mark!(\"workers_start\");\n thread::scope(|scope|{")
mark_after("drop(pack_guard);","workers_joined")
change("a.file.flush().map_err(ioerr)?;a.file.get_ref().sync_all().map_err(ioerr)?;drop(a);","a.file.flush().map_err(ioerr)?;profile_mark!(\"raw_flush\");a.file.get_ref().sync_all().map_err(ioerr)?;profile_mark!(\"raw_sync\");drop(a);")
if a.kind=="old":
    mark_after("let mut d=inspect(&temp,j.target)?;","stage_validated")
    change("  prune(dir,&path);","  profile_mark!(\"raw_published\");prune(dir,&path);profile_mark!(\"prune_finish\");")
    change("if d.reader.is_none(){return inspect(&d.path,j.target)}\n Ok(d)","if d.reader.is_none(){d=inspect(&d.path,j.target)?}\n profile_mark!(\"full_ready\");"+emit("bake")+"\n Ok(d)")
else:
    mark_after("let mut d=inspect_checked(&temp,j.target,Some((s,j)))?;","stage_validated")
    mark_after("staging.0=None;","raw_published")
    mark_after("let _=save_index(&d,j.target);\n prune_guarded(dir,&d.path,Some((s,j)));","prune_finish")
    change("prune_guarded(dir,&d.path,Some((s,j)));profile_mark!(\"prune_finish\");","profile_mark!(\"index_finish\");prune_guarded(dir,&d.path,Some((s,j)));profile_mark!(\"prune_finish\");profile_mark!(\"full_ready\");"+emit("bake"))
    begin("fn save_index(d:&Disk,t:Target)->Result<(),String>{")
    mark_after("let (size,sec,nano)=stamp(f)?;","stamp")
    mark_after("let digest=Sha256::digest(&out);out.extend_from_slice(&digest);","index_built")
    change("out_file.write_all(&out).map_err(ioerr)?;out_file.sync_all().map_err(ioerr)?;drop(out_file);","out_file.write_all(&out).map_err(ioerr)?;profile_mark!(\"index_write\");out_file.sync_all().map_err(ioerr)?;profile_mark!(\"index_sync\");drop(out_file);")
    mark_after("fs::rename(&tmp,index_path(&d.path)).map_err(ioerr)?;","index_rename")
    change("guard.0=None;Ok(())","guard.0=None;"+emit("index")+"Ok(())")
a.evidence.mkdir(parents=True,exist_ok=True)
instrumented=source.encode("utf-8")
(a.evidence/(a.kind+"-source.json")).write_text(json.dumps({"source_commit":pins[a.kind],"original_sha256":hashlib.sha256(raw).hexdigest(),"instrumented_sha256":hashlib.sha256(instrumented).hexdigest()},indent=2))
(a.evidence/(a.kind+"-instrumentation.diff")).write_text("".join(difflib.unified_diff(original.splitlines(True),source.splitlines(True),fromfile="original-cache.rs",tofile="profile-only-cache.rs")),encoding="utf-8")
P.Path("src/cache.rs").write_bytes(instrumented)
