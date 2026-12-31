#!/usr/bin/env python3
"""Strict pooled CPU evidence; consume EVERY predeclared native trial."""
import argparse, csv, json, re, sys
from collections import Counter
from decimal import Decimal
from pathlib import Path
D=Decimal
p=argparse.ArgumentParser()
p.add_argument("--root",type=Path,required=True)
a=p.parse_args();root=a.root
def readjson(path): return json.loads(path.read_text(encoding="utf-8-sig"),parse_float=Decimal)
def check(ok,msg):
    if not ok: raise RuntimeError(msg)
def scalar(x):
    return float(x) if isinstance(x,Decimal) else x
def machine_key(m):return {k:m[k] for k in ("os","build","cpu","logical_processors","gpu")}
def json_default(x):return float(x) if isinstance(x,Decimal) else str(x)
plan=readjson(root/"plan.json");seeds=readjson(root/"seeds.json");integrity=readjson(root/"seed-integrity.json")
check(plan["schema"]=="ccr-sustained-native-v2" and plan["noOutlierExclusion"] is True,"unrecognized plan")
same=plan["baselineKind"]=="v090-samepack";short=plan["shortOnly"] is True
check(same or plan["baselineKind"]=="v081-historical","unknown baseline")
check(plan["legacyExeSha"]==("583fcce6b989572e03d1e06f0de8b5dd80acd4396f616d3f0fdd27aac72295ca" if same else "7d150ec223de1edf87e12266faa4ff184fbe0cd4fa71bc8467a565353e052d5e"),"not published baseline")
check(plan["legacyExeSha"]!=plan["candidateExeSha"],"same executable")
phases=("active60","idle","baked-warm","normal-cold")
expected={x:int(plan["coldPairs"] if x=="normal-cold" else plan["pairsPerCpuMode"]) for x in phases}
check((expected["active60"]==expected["normal-cold"]==2 if short else 16<=expected["active60"]<=20 and expected["active60"]%2==0 and expected["normal-cold"]%2==0),"invalid predeclared counts")
check(D(plan["minimumSampledWallSecondsPerVersion"])>=(14 if short else 120),"minimum sustained evidence too short")
check(seeds["legacy"]["count"]==seeds["candidate"]["count"]==5192 and seeds["legacy"]["name"]==seeds["candidate"]["name"] and seeds["legacy"]["scale"]==seeds["candidate"]["scale"],"warm seed target mismatch")
for k in ("legacy","candidate"):
    q=integrity[k];check(q["unchanged"] is True and q["sha256"]==q["expectedSha256"]==seeds[k]["sha256"] and q["ticks"]==q["expectedTicks"]==seeds[k]["ticks"], "seed changed")
if same:check(seeds["legacy"]["sha256"]==seeds["candidate"]["sha256"],"samepack warm bytes differ")
machine=None;seen=set();orders={x:Counter() for x in phases};rows=[];invalid=[]
def load_run(directory,phase,which):
    global machine
    m=readjson(directory/"machine.json")
    expected_sha=plan["legacyExeSha"] if which=="legacy" else plan["candidateExeSha"]
    check(m["exe_sha256"]==expected_sha,f"{directory}: exe hash mismatch")
    rev="frame-cache-v9-"+plan["officialPackSha256"] if same or which=="candidate" else "frame-cache-v8"
    check(m["cache_revision"]==rev,f"{directory}: cache revision differs")
    k=machine_key(m)
    if machine is None: machine=k
    check(machine==k,f"{directory}: runner identity differs")
    check(m["coat"]==(14 if phase=="normal-cold" else 0) and m["size"]==(55 if phase=="normal-cold" else 78),f"{directory}: settings mismatch")
    cleanup=readjson(directory/"cleanup.json")
    check(len(cleanup)>=1 and all(x["exited"] is True for x in cleanup),f"{directory}: cleanup incomplete")
    s=readjson(directory/phase/"summary.json")
    check(s["exe_sha256"]==expected_sha and s["phase"]==phase,f"{directory}: phase/sha mismatch")
    raw=list(csv.DictReader((directory/phase/"samples.csv").open(encoding="utf-8-sig",newline="")))
    check(len(raw)==s["samples"] and len(raw)>=2 and all(x["phase"]==phase for x in raw),f"{directory}: raw sample count/mode mismatch")
    times=[D(x["seconds"]) for x in raw];cpus=[D(x["cpu_s"]) for x in raw]
    check(all(y>=x for x,y in zip(times,times[1:])) and all(y>=x for x,y in zip(cpus,cpus[1:])),f"{directory}: invalid time series")
    wall=times[-1]-times[0];cpu=cpus[-1]-cpus[0]
    check(wall>0 and cpu>=0 and abs(wall-D(s["sampled_wall_seconds"]))<D("0.000001"),f"{directory}: inconsistent raw wall")
    cpu_pct=100*cpu/wall
    check(abs(cpu_pct-D(s["cpu_one_core_pct"]))<D("0.000001"),f"{directory}: inconsistent raw CPU")
    meta=s["metadata"];out=dict(cpu_s=cpu,wall_s=wall,cpu_one_core_pct=cpu_pct,private_mean_mib=s["private_mib"]["time_weighted_mean"],samples=len(raw),raw=str(directory.relative_to(root)))
    if phase=="normal-cold":
        pack=readjson(directory/"baked-ready-normal/baked-pack.json")
        check(meta["coat"]==14 and meta["size"]==55 and meta["pack_count"]==pack["count"]==5520 and meta["pack_sha256"]==pack["sha256"],f"{directory}: cold pack incomplete")
        check(D(meta["cold_wall_seconds"])>0,f"{directory}: invalid cold wall")
        out.update(cold_wall_s=D(meta["cold_wall_seconds"]),pack_sha256=pack["sha256"],pack_bytes=pack["bytes"],pack_name=pack["name"],pack_scale=pack["scale"])
        return out
    b=meta["benchmark_text"]
    check(not re.search(r"(?m)^probe ",b),f"{directory}: instrumented binary forbidden")
    f=re.search(r"\bfps ([0-9.]+)\b",b);q=re.search(r"(?m)^p95_ms ([0-9.]+)\b",b)
    check(f is not None and q is not None and meta["controlled"] is True,f"{directory}: missing native benchmark metrics")
    out.update(fps=D(f[1]),p95_ms=D(q[1]),baked_state=meta["actual_baked_state"])
    check(meta["actual_baked_state"]==(2 if phase=="baked-warm" else 0),f"{directory}: incorrect bake state")
    if phase=="idle":check(re.search(r"(?m)^rest_observed true\s*$",b),f"{directory}: no actual idle rest")
    if phase=="baked-warm":
        v=readjson(directory/"benchmark-warm-prepare/warm-cache-unchanged.json")
        seed=seeds[which]
        check(v["unchanged"] is True and v["sha256"]==v["expectedSha256"]==seed["sha256"] and v["actualTicks"]==v["expectedTicks"],f"{directory}: exact warm cache changed")
        out["warm_cache_verified"]=True
    return out
try:
    for item in plan["plan"]:
        phase=item["phase"];i=item["pair"];order=tuple(item["order"])
        check(phase in phases and 1<=i<=expected[phase] and (phase,i) not in seen and order in (("legacy","candidate"),("candidate","legacy")),f"misdeclared trial {item}")
        seen.add((phase,i));orders[phase][order]+=1
        directory=root/item["dir"]
        legacy=load_run(directory/"legacy",phase,"legacy");cand=load_run(directory/"candidate",phase,"candidate")
        row=dict(phase=phase,pair=i,order=list(order),legacy=legacy,candidate=cand)
        # Exact no-increase comparison of rational rates, without margin or rounding.
        if phase=="normal-cold":
            check(legacy["pack_name"]==cand["pack_name"] and legacy["pack_scale"]==cand["pack_scale"],f"{directory}: cold target mismatch")
            row["individual_no_increase"]=cand["cold_wall_s"]<=legacy["cold_wall_s"]
        else:
            row["individual_no_increase"]=cand["cpu_s"]*legacy["wall_s"]<=legacy["cpu_s"]*cand["wall_s"]
            row["cpu_delta_pct_points"]=cand["cpu_one_core_pct"]-legacy["cpu_one_core_pct"]
            row["fps_floor_ok"]=phase=="idle" or (legacy["fps"]>=58 and cand["fps"]>=58)
            row["warm_memory_ok"]=phase!="baked-warm" or cand["private_mean_mib"]<=25
        rows.append(row)
    check(len(seen)==sum(expected.values()),"incomplete predeclared trials")
    for phase,c in expected.items():
        check(orders[phase][("legacy","candidate")]==orders[phase][("candidate","legacy")]==c//2,f"{phase}: AB/BA imbalance")
    results={}
    for phase in phases:
        rs=[x for x in rows if x["phase"]==phase];check(len(rs)==expected[phase],f"{phase}: count mismatch")
        if phase=="normal-cold":
            old=sum(x["legacy"]["cold_wall_s"] for x in rs);new=sum(x["candidate"]["cold_wall_s"] for x in rs)
            results[phase]=dict(pairs=len(rs),legacy_total_wall_s=old,candidate_total_wall_s=new,legacy_mean_s=old/len(rs),candidate_mean_s=new/len(rs),pooled_no_increase=new<=old,individual_passes=sum(x["individual_no_increase"] for x in rs),all_individual_no_increase=all(x["individual_no_increase"] for x in rs))
            continue
        old_cpu=sum(x["legacy"]["cpu_s"] for x in rs);old_wall=sum(x["legacy"]["wall_s"] for x in rs)
        new_cpu=sum(x["candidate"]["cpu_s"] for x in rs);new_wall=sum(x["candidate"]["wall_s"] for x in rs)
        minimum=D(plan["minimumSampledWallSecondsPerVersion"]);coverage=old_wall>=minimum and new_wall>=minimum
        results[phase]=dict(pairs=len(rs),legacy_cpu_s=old_cpu,legacy_wall_s=old_wall,candidate_cpu_s=new_cpu,candidate_wall_s=new_wall,
            legacy_cpu_one_core_pct=100*old_cpu/old_wall,candidate_cpu_one_core_pct=100*new_cpu/new_wall,
            cpu_delta_pct_points=100*new_cpu/new_wall-100*old_cpu/old_wall,
            pooled_no_increase=new_cpu*old_wall<=old_cpu*new_wall,
            coverage_ok=coverage,individual_passes=sum(x["individual_no_increase"] for x in rs),all_individual_no_increase=all(x["individual_no_increase"] for x in rs),
            all_fps_floor_ok=all(x["fps_floor_ok"] for x in rs),all_warm_memory_ok=all(x["warm_memory_ok"] for x in rs),
            legacy_private_weighted_mib=sum(x["legacy"]["private_mean_mib"]*x["legacy"]["wall_s"] for x in rs)/old_wall,
            candidate_private_weighted_mib=sum(x["candidate"]["private_mean_mib"]*x["candidate"]["wall_s"] for x in rs)/new_wall)
    aggregate=all(x["pooled_no_increase"] and x.get("coverage_ok",True) and x.get("all_fps_floor_ok",True) and x.get("all_warm_memory_ok",True) for x in results.values())
    report=dict(schema="ccr-sustained-native-v2",machine=machine,plan=plan,results=results,rows=rows,sustainedAggregateGateOk=aggregate,shortOnly=short,short_only=short,qualificationEligible=(not short and aggregate),
        allIndividualPairsNoIncrease=all(x["individual_no_increase"] for x in rows),
        originalStrictFullAndShortRepeatGates="SEPARATE_NOT_OVERRIDDEN",
        qualification="Short diagnostic only; cannot qualify release." if short else "No release decision. Sustained same-runner average, not continuous physical desktop or 20-minute real-world test; all original independent gates remain.",
        noOutlierExclusion=True)
    (root/"sustained.json").write_text(json.dumps(report,indent=2,default=json_default)+"\n",encoding="utf-8")
    print(json.dumps({"sustainedAggregateGateOk":aggregate,"allIndividualPairsNoIncrease":report["allIndividualPairsNoIncrease"],"results":results},indent=2,default=json_default))
    sys.exit(0 if aggregate else 1)
except Exception as e:
    (root/"sustained-incomplete.json").write_text(json.dumps({"error":str(e),"completed_rows":rows,"sustainedAggregateGateOk":False},indent=2,default=json_default)+"\n",encoding="utf-8")
    raise
