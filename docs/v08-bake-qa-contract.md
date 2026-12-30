# v0.8 parallel bake QA contract (upstream 1.8.2)

This test suite covers the actual Rust production renderer and cache implementation. It does not change production cache behavior. Target upstream: libook/CatCursor-Windows at `c85768424807b92f77076855cda4f920c4a88ca2`. Baseline shipped Rust source: `e541268fdf54e1cb465a3b70fe0598a01b3baf0a` (v0.7). No physical Win11 result is inferred from Windows Server CI.

## Exact frame/pack verification

`examples/v08_parallel_bake_qa.rs` runs on Windows using real Direct2D and FrameCache. The integration workflow runs every coat (0–14) at scale .275 (55px, 100% DPI), plus black, dog, rabbit and blue-grey longhair at .6825 (78px, 175% DPI; same scale cited by upstream). Each matrix row runs 1, 2, 4 and 6 forced diagnostic workers sequentially on the **same hosted runner**, with a distinct isolated LOCALAPPDATA and cold exact key.

- Observes actual live worker count, monotonic frame progress, elapsed, and zero live render workers after complete atomic pack publish.
- Canonical frame ID order and complete exact v8 pack **SHA-256** must match across all worker counts.
- Every PNG decoded independently from pack records is compared on width, height, x/y crop and raw premultiplied BGRA SHA-256 against an independent ordered v0.8 RenderSession (not v1.8 old-history output). Every actual FrameCache disk read must agree without fallback.
- Full rabbit (1698 IDs) independent reverse and coprime permuted frame orders must produce identical crop+pixels.
- Warm restart at same key must be disk-ready without foreground native session or starting a worker; 96 sampled frame reads remain exact, 16 MiB/512 LRU limit, final pack SHA/mtime unchanged.
- Each cold variant has a deliberately complete **synthetic old v7** fixture at identical coat/scale; its SHA/mtime must remain unchanged and cold v8 workers must actually run. This is a namespace sentinel, not a claim to compare old upstream pixels.
- Actual cold sampled process private memory, working set, CPU seconds, handles/GDI/USER, and post-warm 96-frame 40×100ms sample are written to CSV. The module sample is not the user’s full application steady memory; peak 20ms polling is a sampled lower bound.
- Production default thread count separately tested, without the diagnostic override; 10 in-flight distinct target changes, 11th cancel on disable, no orphan staging/partial published file, create-directory failure state and recovery, front live vs cache, and completed 55→78→55 reuse.

The published order is intentionally canonical even if upstream's locked append records may arrive in scheduler-dependent order. Per-ID decoded equality is the substantive correctness gate. The physical equivalent of same-size first bake wall delay is also separately sampled by the full-app script below.

## Actual process measurements and acceptance

Windows Server workflow builds complete shipped v0.7 and integrated v0.8 apps on the same host. Both run isolated normal mode black or longhair at size 78; cold timer includes process launch, first valid target pack and final file hash, with 250ms sampling. Actual process CPU/FPS, cold peak private memory, fixed black/78 script-controlled foreground benchmarks (cold may still be in-progress), warm mode FPS/P95/P99 and 60-second normal-mode steady memory are measured. The owned control window receives bounded WM_NULL probes (500 ms timeout) for message-loop responsiveness; logs include P95, max and timeout count. This is not a visual click/paint test. The script refuses to compete with another CatCursor process and uses system pointer, no sound/update/auto-quiet or auto-start preferences, no input injection; it handles only its own launched executable process.

Absolute requested goals: classic 1698 frames ≤8s, new 5192–5554 ≤27s, ~2.5× on same comparable runner. CI reports absolute and relative gates for each worker count and observed environment, including failures; timings depend on host, DPI, scale and foreground load. Actual normal-mode candidate mean private memory goal ≤25 MiB, app warm/realtime CPU and FPS should not regress; do not turn noisy results into a pass. Forced counts do not imply the production default would use 6 workers on a smaller CI runner. Raw results must be preserved and no result claimed before execution.

## Physical user QA (after candidate compiled)

From a new folder, exit other CatCursor instances, then use 64-bit PowerShell. Obtain the executable SHA-256 from the candidate manifest and verify it first. For a 20-minute normal-mode post-ready monitor and actual foreground measurements, e.g.:

```powershell
.\qa\v08\perf-app.ps1 -Exe C:\path\CatCursorRust.exe -ExpectedSha256 '<verified candidate SHA>' -OutDir .\v08-black-78 -Coat 0 -Size 78 -MonitorSeconds 1200 -SampleSeconds 5 -MotionProbeSeconds 20
```

For a matched v0.7 physical baseline, use its known executable SHA, a different output directory and `-LegacyV07`. Compare identical display/DPI, size, coat and motion conditions on same machine. Repeat for classic dog coat6, rabbit coat11, and longhair coat14. Report 'normal-cold' actual full-app wall seconds and pack scale, not only benchmark mode. The benchmark modes always use fixed black/78; normal mode monitors selected coat. A 20-minute physical claim requires completing the full requested interval. Do not delete user's real cache; the diagnostic creates exclusive QA roots under OutDir. The candidate source should still separately pass independent pinned C++ exact QA and real Win11 interaction/display tests.
