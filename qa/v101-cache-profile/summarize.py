"""Pair all diagnostic trials; never interpret these as full-app CPU acceptance."""
import json, pathlib as P, statistics as S, sys
root=P.Path(sys.argv[1]); rows=[]
for i,order in enumerate([("old","new"),("new","old"),("old","new"),("new","old")],1):
 for kind in order:
  f=root/f"pair-{i}-{kind}"
  r=json.loads((f/"probe.json").read_text(encoding="utf-8-sig"))
  log=(f/"trial.log").read_text(encoding="utf-8-sig")
  marks=[json.loads(x.split("CACHEPROFILE ",1)[1]) for x in log.splitlines() if "CACHEPROFILE " in x]
  bake=[dict(x["marks"]) for x in marks if x["stage"]=="bake"]
  ind=[dict(x["marks"]) for x in marks if x["stage"]=="index"]
  assert len(bake)==1 and len(ind)==(1 if kind=="new" else 0),(i,kind,marks)
  b=bake[0]; a=ind[0] if ind else {}
  assert r["frames"]==5520 and r["sidecar_exists"]==(kind=="new")
  rows.append({"pair":i,"which":kind,**r,"bake_marks":b,"index_marks":a,
    "workers_ms":b["workers_joined"]-b["workers_start"],
    "raw_flush_ms":b["raw_flush"]-b["workers_joined"],"raw_sync_ms":b["raw_sync"]-b["raw_flush"],
    "stage_scan_ms":b["stage_validated"]-b["raw_sync"],
    "rename_ms":b["raw_published"]-b["stage_validated"],
    "post_publish_ms":b["full_ready"]-b["raw_published"],
    "index_full_ms":a.get("index_rename",0.0),
    "index_sync_ms":a["index_sync"]-a["index_write"] if a else 0.0,
    "miss_med_ms":S.median(x["wall_ms"] for x in r["misses"]),
    "miss_med_cycles":S.median(x["cycles"] for x in r["misses"]),
    "hit_med_ms":S.median(x["wall_ms"] for x in r["hits"]),
    "hit_med_cycles":S.median(x["cycles"] for x in r["hits"])})
assert len({r["raw_sha256"] for r in rows})==len({r["frame_digest"] for r in rows})==1,"source parity failed"
keys=["full_ready_ms","coordinator_elapsed_ms","workers_ms","raw_flush_ms","raw_sync_ms","stage_scan_ms","rename_ms","post_publish_ms","index_full_ms","index_sync_ms","attach_ms","cold_cycles","miss_med_ms","miss_med_cycles","hit_med_ms","hit_med_cycles"]
med={kind:{k:S.median(r[k] for r in rows if r["which"]==kind) for k in keys} for kind in ["old","new"]}
out={"scope":"instrumented same-machine cache module only, no application CPU gate", "raw_sha256":rows[0]["raw_sha256"],"frame_digest":rows[0]["frame_digest"],"medians":med,"rows":rows}
(root/"cache-profile-summary.json").write_text(json.dumps(out,indent=2))
print(json.dumps({k:v for k,v in out.items() if k!="rows"},indent=2))
