# v0.8 actual desktop app process measurements

Production source `62037e19875c344dba28fae83b7c9b0c3d26d006`, baseline shipped Rust v0.7 source `e541268fdf54e1cb465a3b70fe0598a01b3baf0a`. Actual Windows Server CI with four logical cores; production default pool (3 workers), isolated LOCALAPPDATA, no injected input, no installed user-source changes. Actual app normal mode, size78 scale .39 on both versions and all four runs; cold timer from process launch to first valid committed pack plus SHA, 250ms samples; post-ready normal steady sample 60s. This is **not** the user's physical Win11 20-minute gate.

The initial process QA failed only in the harness: PowerShell Process.Path was transiently empty at process startup. Corrected QA-only [`7d9626e17d392a3077dc60b2410344870b266740`](https://github.com/snowmanwa/CatCursor-Windows-rust/commit/7d9626e17d392a3077dc60b2410344870b266740) uses QueryFullProcessImageNameW on owned process HANDLE with bounded retry. Both original target cases passed in corrected run [52712625057](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52712625057). Additional QA-only branch [`e898c7268fdb4111530423a5a220a98b9266f976`](https://github.com/snowmanwa/CatCursor-Windows-rust/commit/e898c7268fdb4111530423a5a220a98b9266f976) ran fresh default-worker panda/maodie [52712879697](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52712879697). Both branches use unchanged identical application source; only QA workflow/script differs. The tested fixed script is `qa/v08/perf-app.ps1` blob SHA `a8dfd3ef91e1d92fffe5e7bd6eb9963489975625` from both corrected branches; integrate this script rather than the pre-fix harness.

## Cold and ready normal mode (actual selected coat)

| Coat | Frames | v0.7 → v0.8 wall seconds | Speedup | Cold time goal met | Cold peak private MiB | Cold CPU (% one core) | Post-ready 60s private mean MiB |
|---|---:|---:|---:|---|---:|---:|---:|
| [black](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52712625057/job/163138370729) | 5192 | 18.829→9.327 | 2.019× | met (27s) | 20.61→32.14 | 100.86→281.93 | 15.36→14.56 |
| [longhair](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52712625057/job/163138370019) | 5520 | 42.102→20.138 | 2.091× | met (27s) | 26.47→45.66 | 105.15→294.53 | 15.71→13.63 |
| [panda](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52712879697/job/163139205869) | 1698 | 14.627→7.353 | 1.989× | met (8s) | 36.97→81.05 | 106.01→293.26 | 19.46→15.59 |
| [maodie](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52712879697/job/163139205403) | 1698 | 14.690→7.311 | 2.009× | met (8s) | 38.34→74.14 | 106.94→283.62 | 19.97→16.73 |

All four actual selected-coat cold absolute goals (classic ≤8s; new ≤27s) and post-ready 60s mean-private goal ≤25 MiB satisfied on these hosts. Same-host per-case speedup 1.989–2.091×, **not 2.5×**. Parallel baking temporarily spends more CPU and memory to shorten wall duration. Fresh default-worker panda/maodie settle 15.59/16.73 MiB despite 81.05/74.14 MiB sampled cold peaks. The prior forced-six cumulative isolated module >25 MiB post-warm results are not reproduced in these fresh default-worker full app cases, but do not claim all 15 physical cases or six-worker steady memory validated. User wanted low memory, so high transient peak explicitly remains a tradeoff.

## Control message responsiveness during actual cold bake

WM_NULL SendMessageTimeoutW to owned unique non-layered HWND; no input injection or settings interaction; 500ms timeout. Message-loop responsiveness, not visual click/paint acceptance.

| Coat | v0.7 → v0.8 p95 ms | Max ms | Timeouts |
|---|---:|---:|---:|
| black | 3.13→0.30 | 7.28→0.79 | 0→0 |
| longhair | 5.43→11.71 | 24.81→18.27 | 0→0 |
| panda | 3.94→11.51 | 37.13→19.41 | 0→0 |
| maodie | 7.03→8.93 | 20.80→10.98 | 0→0 |

All four had zero timeouts. Some p95 increased but max remained below prior measured maxima for each case. P95 is under 12 ms in candidate. These observations do not validate visual Win11 DPI/blur behavior.

## Scripted fixed black/78 FPS/CPU benchmarks on the same hosts

All benchmarks below use **fixed black/78**, irrespective of the normal-mode coat shown for the hosting run. No inference of coat-specific frame rates. Cold-start 10s benchmark begins in state1 for both; baseline was still state1 when finished, candidate reached state2, so whole-window FPS may include warm tail and is not exclusively while worker runs.

| Run host (normal coat) | v0.7→v0.8 warm FPS | Warm CPU % one core | Real-time FPS | Real-time CPU % one core | Cold-start FPS |
|---|---:|---:|---:|---:|---:|
| black | 59.60→59.50 | 3.95→2.78 | 59.90→59.90 | 15.82→16.88 | 58.10→57.40 |
| longhair | 59.90→59.90 | 1.00→0.59 | 59.90→59.90 | 8.32→7.35 | 58.80→59.10 |
| panda | 59.60→59.60 | 3.38→4.76 | 59.90→59.80 | 13.00→14.75 | 58.10→57.80 |
| maodie | 59.60→59.60 | 2.76→3.97 | 59.90→59.90 | 11.46→18.54 | 57.60→57.90 |

FPS remained similar (candidate warm 59.50–59.90; realtime 59.80–59.90, cold-start 57.40–59.10). CPU measurements vary between host runs, fixed black warm CPU improved in two and increased in two; realtime CPU improved in one and increased in three. This is **not an unconditional warm/realtime CPU non-regression pass**. Additional repeated alternating physical tests required for CPU acceptance; steady normal-mode memory target observed on each test. Full samples, benchmark files, process records, cleanup and machine metadata are in run artifacts. Parsed original process comparisons: [JSON](v08-app-perf-results.json) and [CSV](v08-app-perf-results.csv).

## Physical observation (separate, uninstrumented)

Maintainer reported that v0.8 first-time cold bake now takes roughly “a dozen seconds”, previously approximately 120–180s. Exact coat, dimensions, DPI and timing method were not reported; this is a valuable end-user observation, not a controlled matched benchmark or 20-minute steady resource result. Do not compute an exact physical speedup multiplier from it.

See [QA contract and physical script](v08-bake-qa-contract.md), [all worker matrix results](v08-bake-matrix-results.md) and independent pinned C++ strict render evidence. No release claim or physical pass inferred here.
