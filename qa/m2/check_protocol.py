#!/usr/bin/env python3
"""Process-level smoke for the official ccpack adapter, adapted from M2 legacy smoke.

Uses only real compiled adapter and official v1 spec assets. This is not a
conformance report; official runner owns golden comparisons and degrade gates.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ap = argparse.ArgumentParser()
ap.add_argument("--adapter", type=Path, required=True)
ap.add_argument("--upstream", type=Path, required=True)
ap.add_argument("--out", type=Path, required=True)
a = ap.parse_args()
adapter = a.adapter.resolve()
up = a.upstream.resolve()
pack = up / "spec/generated/all-skins.ccpack"
req = {"skinKey": "black", "clipId": "clip.idle", "yawIndex": 0,
       "direction": 1, "frame": 35, "width": 600, "height": 600}
rows = []


def call(case, command, envelope=None, *, raw_input=None, expected_code=0,
         expected_ok=True, env=None, check=lambda r: True, more_args=()):
    data = raw_input if raw_input is not None else (
        json.dumps(envelope) if envelope is not None else "")
    row = {"case": case, "expected_code": expected_code, "expected_ok": expected_ok}
    rows.append(row)
    try:
        p = subprocess.run([str(adapter), command, *more_args], cwd=up,
                           input=data, encoding="utf-8", capture_output=True,
                           env={**os.environ, "CC_PROTOCOL_DISABLE_CAPABILITIES": "", **(env or {})},
                           timeout=120)
        row.update(exit_code=p.returncode, stderr=p.stderr)
        # Exactly one valid JSON object (no diagnostic text on stdout).
        response = json.loads(p.stdout)
        row["response"] = response
        assert p.returncode == expected_code, f"expected exit {expected_code}, got {p.returncode}"
        assert isinstance(response, dict) and response.get("protocolVersion") == 1
        assert response.get("command") == command
        if command != "capabilities":
            assert response.get("ok") is expected_ok
        if not expected_ok:
            assert isinstance(response.get("error"), str) and response["error"]
        assert check(response), "response content failed check"
        row["pass"] = True
        return response
    except BaseException as exc:
        row["pass"] = False
        row["failure"] = str(exc)
        return {}


def envelope(command="eval", request=None, pack_path=pack, **extra):
    return {"protocolVersion": 1, "command": command, "packPath": str(pack_path),
            "request": req if request is None else request, **extra}


def valid_eval(r):
    result = r.get("result", {})
    return (result.get("skinKey") == "black" and result.get("clipId") == "clip.idle"
            and isinstance(result.get("pose"), list) and len(result["pose"]) == 70
            and isinstance(result.get("skeleton"), dict)
            and isinstance(result.get("geometry"), dict)
            and isinstance(result.get("drawCommands"), list))


def valid_bench(r, iterations):
    x = r.get("result", {})
    return (x.get("engine", {}).get("stack") == "rust" and
            x.get("packBytes") == pack.stat().st_size and
            isinstance(x.get("workloads"), list) and x["workloads"] and
            x["workloads"][0].get("iterations") == iterations and
            x.get("summary", {}).get("singleFrameMsP50", 0) > 0)


caps = call("capabilities", "capabilities", check=lambda r:
            r.get("formatVersion", {}).get("major") == 1 and
            r.get("engine", {}).get("stack") == "rust" and
            isinstance(r.get("capabilities"), list))
ids = caps.get("capabilities", [])
call("disable declared capability list", "capabilities",
     env={"CC_PROTOCOL_DISABLE_CAPABILITIES": ",".join(ids)},
     check=lambda r: r.get("capabilities") == [])
call("wrong command", "invalid", expected_code=3, expected_ok=False,
     check=lambda r: r.get("errorCode") == "unsupported")
call("malformed JSON", "eval", raw_input="{not-json", expected_code=2, expected_ok=False)
call("empty input", "eval", raw_input="", expected_code=2, expected_ok=False)
call("wrong protocol", "eval", envelope() | {"protocolVersion": 2},
     expected_code=2, expected_ok=False)
call("command mismatch", "eval", envelope() | {"command": "render"},
     expected_code=2, expected_ok=False)
call("missing request", "eval", {k: v for k, v in envelope().items() if k != "request"},
     expected_code=2, expected_ok=False)
call("missing packPath", "eval", envelope() | {"packPath": None},
     expected_code=2, expected_ok=False)
call("missing render outPath", "render", envelope("render"),
     expected_code=2, expected_ok=False)
call("nonexistent input", "eval", envelope(pack_path=up / "not-a-real-pack"),
     expected_ok=False)
call("directory input", "eval", envelope(pack_path=up / "spec"),
     expected_ok=False)
for bad in sorted((up / "spec/fixtures/invalid").glob("*.ccpack")):
    call("official invalid pack: " + bad.name, "eval", envelope(pack_path=bad),
         expected_ok=False)

call("valid unknown section warns", "eval",
     envelope(request=req | {"frame":0}, pack_path=up / "spec/fixtures/valid/unknown-section.ccpack"),
     check=lambda r: any(isinstance(w, dict) and w.get("code") == "unknown_section"
                         for w in r.get("warnings",[])))
call("real eval", "eval", envelope(), check=valid_eval)
for field, value in [("skinKey","not-a-real-skin"), ("clipId", "clip.not-a-real-clip"),
                     ("direction",0), ("yawIndex",-1), ("frame",10**9)]:
    call("invalid eval " + field, "eval",
         envelope(request=req | {field:value}), expected_ok=False)

for cap in ("cc.raster.coat-mask.v1",):
    # Official runner is the authority on degrade fixtures and expected draw
    # streams. Here verify merely the protocol-reported skipped id/warning on
    # a specific declared/disabled optional capability with the panda skin.
    s = {"skinKey":"panda", "clipId":"clip.idle","yawIndex":3,"direction":16,
         "frame":2,"useCapabilities":[cap]}
    call("active capability marker", "eval", envelope(request=s),
         check=lambda r: any(c.get("op") == "capability" and c.get("capability") == cap
                             for c in r.get("result",{}).get("drawCommands",[])))
    call("disabled capability warning", "eval", envelope(request=s),
         env={"CC_PROTOCOL_DISABLE_CAPABILITIES":cap},
         check=lambda r: cap in r.get("skippedCapabilities", []) and
                         any(isinstance(w,dict) and w.get("code") == "capability_skipped" and
                             w.get("capability") == cap for w in r.get("warnings",[])) and
                         not any(c.get("op") == "capability" and c.get("capability") == cap
                                 for c in r.get("result",{}).get("drawCommands",[])))

call("real benchmark", "bench", envelope("bench", {"iterations": 2}),
     check=lambda r: valid_bench(r, 2))
call("official legacy bench-gate envelope", "bench", {
    "packPath": str(pack), "request": {"iterations": 2}},
    check=lambda r: valid_bench(r, 2))

with tempfile.TemporaryDirectory(prefix="m2-protocol-") as d:
    out = Path(d) / "frame.rgba"
    if sys.platform == "win32":
        result = call("Windows native render", "render", envelope("render", outPath=str(out)),
                      check=lambda r: r["result"]["format"] == "rgba8-premul")
        row = rows[-1]
        if row.get("pass") and out.is_file():
            pixels = out.read_bytes()
            row["raw_bytes"] = len(pixels)
            row["raw_sha256"] = hashlib.sha256(pixels).hexdigest()
            row["pass"] = (len(pixels) == 600*600*4 and
                           result["result"]["bytes"] == len(pixels) and
                           result["result"]["sha256"] == row["raw_sha256"] and
                           all(max(pixels[i:i+3]) <= pixels[i+3] for i in range(0,len(pixels),4)))
        elif row.get("pass"):
            row["pass"] = False
            row["failure"] = "render response did not create raw output"
        if out.exists():
            before = out.read_bytes()
            call("refuse existing output", "render", envelope("render", outPath=str(out)),
                 expected_ok=False)
            rows[-1]["pass"] &= out.read_bytes() == before
        else:
            # Missing output on failed first render is not a tested guard.
            rows.append({"case":"refuse existing output","pass":False,
                         "failure":"initial render failed; existing output guard unverified"})
    else:
        call("non-Windows render unsupported", "render",
             envelope("render", outPath=str(out)), expected_code=3, expected_ok=False,
             check=lambda r: r.get("errorCode") == "unsupported" and not out.exists())

report = {"spec": "spec-v1.0", "platform": sys.platform, "adapter": str(adapter),
          "pack_sha256": hashlib.sha256(pack.read_bytes()).hexdigest(),
          "cases": len(rows), "passed": sum(r.get("pass",False) for r in rows),
          "rows": rows}
report["ok"] = report["passed"] == report["cases"]
a.out.parent.mkdir(parents=True, exist_ok=True)
a.out.write_text(json.dumps(report, ensure_ascii=False, indent=2)+"\n", encoding="utf-8")
print(f"Adapter protocol smoke: {report['passed']}/{report['cases']} passed")
for row in rows:
    if not row.get("pass"):
        print("FAIL", row.get("case"), row.get("failure","content check failed"), file=sys.stderr)
sys.exit(0 if report["ok"] else 1)
