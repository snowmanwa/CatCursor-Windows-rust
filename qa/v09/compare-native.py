#!/usr/bin/env python3
"""Compare two actual production-process reports on one Windows runner.
No fabricated timing, input-to-photon, physical Win11 or release assertion.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import zipfile

PINNED_LEGACY_SHA = "7d150ec223de1edf87e12266faa4ff184fbe0cd4fa71bc8467a565353e052d5e"
ZIP_LIMIT = 3_800_000

def read(path):
    return json.loads(Path(path).read_text(encoding="utf-8-sig"))

def sha(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1024*1024), b""):
            h.update(chunk)
    return h.hexdigest()

def rows(base):
    arr = read(base/"summary.json")
    if not isinstance(arr,list):
        raise ValueError("summary.json must be an array")
    by = {x["phase"]:x for x in arr}
    needed = {"active60","idle","sleep-wake","baked-cold","baked-warm","normal-cold","baked-ready-normal","baked-warm-normal-restart"}
    if set(by) != needed or len(arr)!=len(needed):
        raise ValueError(f"incomplete/duplicate phases: {sorted(by)}")
    return by

def bench_number(row, field):
    s=row["metadata"]["benchmark_text"]
    m=re.search(rf"(?:^|\s){re.escape(field)}\s+(-?[0-9]+(?:\.[0-9]+)?)\b",s,re.M)
    if not m:
        raise ValueError(f"{row['phase']} missing actual {field}")
    f=float(m[1])
    if not 0<=f<1e12:
        raise ValueError(f"invalid actual measurement {field}")
    return f

def get(row, key):
    if key=="privateMeanMiB":
        val=row["private_mib"]["time_weighted_mean"]
    elif key=="privatePeakMiB":
        val=row["private_mib"]["max"]
    elif key=="cpuOneCorePercent":
        val=row["cpu_one_core_pct"]
    elif key=="coldWallSeconds":
        val=row["metadata"]["cold_wall_seconds"]
    elif key=="firstVisibleMs":
        val=row["metadata"]["first_visible_ms"]
    else:
        val=bench_number(row,key)
    if not isinstance(val,(int,float)) or not 0<=val<1e12:
        raise ValueError(f"invalid actual {row['phase']}.{key}: {val}")
    return val

def main():
    p=argparse.ArgumentParser()
    p.add_argument("--legacy",required=True,type=Path)
    p.add_argument("--candidate",required=True,type=Path)
    p.add_argument("--output",required=True,type=Path)
    p.add_argument("--candidate-exe",required=True,type=Path)
    p.add_argument("--candidate-zip",type=Path)
    p.add_argument("--require-gate",action="store_true")
    a=p.parse_args()
    l,c=rows(a.legacy),rows(a.candidate)
    lm,cm=read(a.legacy/"machine.json"),read(a.candidate/"machine.json")
    if lm["exe_sha256"]!=PINNED_LEGACY_SHA or cm["exe_sha256"]!=sha(a.candidate_exe) or lm["exe_sha256"]==cm["exe_sha256"]:
        raise ValueError("legacy/candidate source binary hashes do not match measured data")
    for k in ("os","build","cpu","logical_processors","coat","size","sample_seconds","monitor_seconds"):
        if lm[k]!=cm[k]:
            raise ValueError(f"not identical test host/settings: {k}")
    if lm["cache_revision"]!="frame-cache-v8" or cm["cache_revision"]!="frame-cache-v9-ee308dd4f1e6eba407d1772a8059b5c6f21d306ec557a9655b1f90bc3854894f":
        raise ValueError("wrong cache revision")
    def committed(path):
        return read(path/"baked-ready-normal/baked-pack.json")
    old,new=committed(a.legacy),committed(a.candidate)
    if old["name"]!=new["name"] or old["count"]!=new["count"] or old["scale"]!=new["scale"]:
        raise ValueError("actual old/new cache identity differs in frame target, not just content/version")
    old_after=read(a.candidate/"baked-ready-normal/old-v8-after.json")
    if not old_after["unchanged"] or old_after["sha256"]!=old["sha256"] or old_after["coldV9Hash"]!=new["sha256"]:
        raise ValueError("old v8 cache preservation evidence failed")
    old_restart=read(a.candidate/"baked-warm-normal-restart/old-v8-after-restart.json")
    if (not old_restart["unchanged"] or old_restart["expectedSha256"]!=old["sha256"]
            or old_restart["sha256"]!=old["sha256"] or old_restart["expectedTicks"]!=old_restart["actualTicks"]):
        raise ValueError("old v8 cache post-restart evidence failed")
    report={
        "scope":"same-runner actual desktop executables, controlled active/idle/wake and normal-mode cold/warm cache; no physical Win11 claim; no official M2 eval FPS comparison",
        "legacyMachine":lm,"candidateMachine":cm,"legacyPack":old,"candidatePack":new,
        "oldV8CachePreserved":True,"oldV8AfterRestart":old_restart,"rows":[],
        "notes":[
            "Active/idle/baked-warm CPU is measured actual process TotalProcessorTime / elapsed, one-core percentage; not eval-pack duty ratio.",
            "Cold and normal-monitor runs use actual production normal process; cursor trajectory is uncontrolled and not a strict CPU regression gate.",
            "Fixed active/idle/baked-warm benchmark uses black/78; normal selected coat/size and exact observed DPI scale recorded.",
            "Startup reported first visible owned layered HWND (~100ms polling); not input-to-photon latency.",
            "Short CI monitor is not the requested historical 20-minute physical monitor. Physical Win11 and human-perceived wake remain separate."
        ]
    }
    def add(phase,metric,gate=None,condition=None):
        before,after=get(l[phase],metric),get(c[phase],metric)
        row={"phase":phase,"metric":metric,"legacy":before,"candidate":after,
             "delta":after-before,"deltaPercent":(after-before)/before*100 if before else None}
        if gate:
            row.update(gate=gate,ok=bool(condition(before,after)))
        report["rows"].append(row)
    for phase in ("active60","idle","baked-warm"):
        add(phase,"fps") # sample rates differ on idle; direct actual FPS evidence
        add(phase,"p95_ms")
        add(phase,"cpuOneCorePercent","candidate CPU <= actual legacy",lambda x,y:y<=x)
        add(phase,"privateMeanMiB")
    add("sleep-wake","wake_first_ms","wake <= 50ms",lambda x,y:y<=50)
    add("sleep-wake","wake_max_interval_ms")
    add("sleep-wake","deep_cache_max_bytes","<= 8 MiB",lambda x,y:y<=8*1024*1024)
    add("sleep-wake","deep_cache_max_entries","<= 128",lambda x,y:y<=128)
    add("normal-cold","coldWallSeconds","candidate cold <= actual legacy",lambda x,y:y<=x)
    add("normal-cold","privatePeakMiB")
    add("baked-ready-normal","privateMeanMiB","<= 25 MiB",lambda x,y:y<=25)
    add("baked-ready-normal","privatePeakMiB")
    add("baked-warm","privateMeanMiB","<= 25 MiB",lambda x,y:y<=25)
    add("baked-warm-normal-restart","privateMeanMiB","<= 25 MiB",lambda x,y:y<=25)
    add("baked-warm-normal-restart","firstVisibleMs")
    # Present explicit application frame rate floor in addition to raw delta.
    report["activeFrameRateFloorOk"]=get(c["active60"],"fps")>=58 and get(c["baked-warm"],"fps")>=58
    report["cpuStrictNoRegression"]=all(x["ok"] for x in report["rows"] if x.get("gate")=="candidate CPU <= actual legacy")
    report["performanceGateOk"]=all(x["ok"] for x in report["rows"] if "ok" in x) and report["activeFrameRateFloorOk"]
    # ZIP must be actual packaged production EXE with matching hash; no
    # estimator, research adapter ZIP, or incomplete executable size proxy.
    report["releaseZip"]={"measured":False,"gateOk":False,"limitBytes":ZIP_LIMIT}
    if a.candidate_zip:
        with zipfile.ZipFile(a.candidate_zip) as z:
            names=[i for i in z.infolist() if not i.is_dir() and i.filename.lower().endswith(".exe")]
            actual_matches=[]
            for i in names:
                with z.open(i) as f:
                    h=hashlib.file_digest(f,"sha256").hexdigest()
                if h==cm["exe_sha256"]:
                    actual_matches.append(i.filename)
        measurement={"measured":True,"path":str(a.candidate_zip),"bytes":a.candidate_zip.stat().st_size,"sha256":sha(a.candidate_zip),"verifiedProductionExeEntries":actual_matches,"limitBytes":ZIP_LIMIT}
        measurement["gateOk"]=measurement["bytes"]<=ZIP_LIMIT and len(actual_matches)==1
        report["releaseZip"]=measurement
    report["packageAndPerformanceGateOk"]=bool(report["performanceGateOk"] and report["releaseZip"]["gateOk"])
    a.output.write_text(json.dumps(report,ensure_ascii=False,indent=2,allow_nan=False)+"\n",encoding="utf-8")
    lines=["# v0.9 actual production same-machine regression",report["scope"],"",
           "| Phase | Metric | v0.8.1 | Candidate | Δ | Criterion (observed) |",
           "|---|---|---:|---:|---:|---|"]
    for x in report["rows"]:
        criterion=(x.get("gate","diagnostic") + (": PASS" if x.get("ok") else ": FAIL" if "ok" in x else ""))
        lines.append(f"| {x['phase']} | {x['metric']} | {x['legacy']:.4f} | {x['candidate']:.4f} | {x['delta']:+.4f} | {criterion} |")
    lines += ["",f"Actual old v8 hash/mtime preserved: {report['oldV8CachePreserved']}",
              f"Performance gates: {report['performanceGateOk']}",f"Full production ZIP {report['releaseZip']}",*report["notes"]]
    a.output.with_suffix(".md").write_text("\n".join(lines)+"\n",encoding="utf-8")
    print(json.dumps({"output":str(a.output),"performanceGateOk":report["performanceGateOk"],"zip":report["releaseZip"]},ensure_ascii=False))
    return 1 if a.require_gate and not report["packageAndPerformanceGateOk"] else 0
if __name__=="__main__":
    raise SystemExit(main())
