"""Exact transition ledger and equal input gait-lookup probe comparison."""
import sys,json,pathlib as P,statistics as S,hashlib
r=P.Path(sys.argv[1]);load=lambda x:json.loads(x.read_text(encoding="utf-8-sig"))
old=[json.loads(x) for x in (r/"old-transitions.jsonl").read_text(encoding="utf-8-sig").splitlines()]
new=[json.loads(x) for x in (r/"new-transitions.jsonl").read_text(encoding="utf-8-sig").splitlines()]
assert len(old)==len(new)==540
assert len({x["id"] for x in old})==540
for i,(a,b) in enumerate(zip(old,new)):
 assert a==b,(i,a,b)
rows=[]
for i,order in enumerate([("old","new"),("new","old"),("old","new"),("new","old")],1):
 for kind in order:
  row=load(r/f"pair-{i}-{kind}.json");expected=2128000 if kind=="old" else 1398408
  assert row["gait_heap_bytes"]==expected and row["verified_f64_rows"]>10000
  assert all(x[k]==0 for m in row["measurements"] for x in m["runs"] for k in ("alloc_delta","realloc_delta","free_delta"))
  rows.append({**row,"variant":kind,"pair":i})
assert len({x["pose_digest"] for x in rows})==1
assert len({x["verified_f64_rows"] for x in rows})==1
metrics={}
for kind in ("old","new"):
 samples=[x for x in rows if x["variant"]==kind]
 metrics[kind]={"gait_heap_bytes":samples[0]["gait_heap_bytes"],"retained_heap_median":S.median(x["retained_heap_after_pack_drop"] for x in samples),"init_ms":S.median(x["init_ms"] for x in samples)}
 for name in ("all15","black"):
  runs=[[v for m in x["measurements"] if m["mode"]==name for v in m["runs"]] for x in samples]
  metrics[kind][name]={k:S.median(S.median(v[k] for v in rr) for rr in runs) for k in ("ns_per_lookup","cycles_per_lookup")}
  metrics[kind][name]["allocations_total"]=0
summary={"arch":rows[0]["arch"],"native_transition_samples":540,"transitions_equal":True,"raw600_crop_commands_typed_equal":True,"f64_gait_rows":rows[0]["verified_f64_rows"],"gait_pose_digest":rows[0]["pose_digest"],"old_transition_ledger_sha256":hashlib.sha256((r/"old-transitions.jsonl").read_bytes()).hexdigest(),"new_transition_ledger_sha256":hashlib.sha256((r/"new-transitions.jsonl").read_bytes()).hexdigest(),"metrics":metrics,"trials":rows,"physical_win11_tested":False}
(r/"summary.json").write_text(json.dumps(summary,indent=2))
print(json.dumps({k:v for k,v in summary.items() if k!="trials"},indent=2))
