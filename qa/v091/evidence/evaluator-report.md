# v0.9 stable baseline → prepared production evaluator experiment

Baseline: main 21596b688526fa5cb95a9b0b906b26541e96ead2, production a10341b26ecb7ed0cf2c7d4b24a341e53d29470d. No upstream asset, format, mathematical pose, rendering geometry, cache, or settings changes in this patch. Rust 1.101.0, Linux x64, release opt-level=2 thin-LTO. No push/release.

## Changes

- `src/m2/eval.rs PreparedCatalog`: authoritative typed skinSpec, palette RGBA and dimension values; original hook program order/actual program indices, geometry demand, capability ids/masks computed once per session. `PreparedProduction` owns a dense immutable index/Arc (separate pack agent patch) and reusable scratch; `matches` tests Arc identity plus exact enabled capabilities, including clone changed Pack QA. No trust in public SHA string alone.
- `src/m2/ccir.rs VmScratch`: reuse stack and gradient storage per hook, reset all locals/stack/gradient values for each invocation. All runtime opcode, typed stack, finite, branch, save/restore, gradient index/radius, step limit and output-index checks retained. Collector gradient tokens validate structure without discarded serde JSON. Adapter full output stays in captured mode.
- `src/m2/eval.rs production_smoothed_from_index`: uses only compact metadata and per-thread bounded reusable scratch; no full Pack load. Prepared sample still calls upstream classic auxiliary formula then overwrites all canonical 70 channels, all f64.
- Integration-only rig_render diff local for testing (actual integration owned renderer agent). Generic production_frame remains callable for arbitrary QA Pack, and formal adapter still uses original skeleton/input logic. Scope patch only eval.rs, ccir.rs.

## Three paired same-machine release runs

Probe is existing examples/v09_eval_perf_probe with candidate-only one-call replacement to exercise PreparedProduction. Identical sample IDs, scale, output hashing, loop count. Binding construction outside timed loop (separately measured). Each run 43,009 sampled animal frames ×3 =129,027 evaluations, plus 2,376 native command traces and 450 smoothed traces. DrawSink aggregate includes every command bit and image pixel. Per-coat eval SHA includes output canonical pose+active capability IDs. All hashes match exactly across all runs. Benchmark wall time of evaluator+identical SHA updates, not full app/D2D CPU.

| repeat | baseline ms | candidate ms | delta |
|---:|---:|---:|---:|
| 1 | 4152.82 | 2303.95 | -44.52% |
| 2 | 3720.19 | 2372.62 | -36.22% |
| 3 | 2776.88 | 2061.81 | -25.75% |
| median | 3720.19 | 2303.95 | -38.07% |

| coat | median baseline µs | median prepared µs | delta |
|---|---:|---:|---:|
| black | 5.296 | 2.708 | -48.87% |
| orange | 7.790 | 1.100 | -85.88% |
| calico | 6.381 | 3.215 | -49.63% |
| golden | 76.876 | 53.175 | -30.83% |
| panda | 23.798 | 12.123 | -49.06% |
| maodie | 14.607 | 15.253 | 4.42% |
| dog | 28.050 | 26.277 | -6.32% |
| pug | 34.591 | 23.897 | -30.92% |
| dachshund | 35.662 | 25.067 | -29.71% |
| retriever | 24.852 | 25.530 | 2.73% |
| hamster | 35.874 | 20.979 | -41.52% |
| rabbit | 63.322 | 46.115 | -27.17% |
| silver | 24.766 | 17.028 | -31.25% |
| devon | 36.343 | 19.803 | -45.51% |
| longhair | 30.347 | 21.812 | -28.12% |

Native DrawSink SHA: 8fc6729ed3fbe8f192afd493fafd96c1600d4a0274c274ac2d05f55421221f36
Smoothed DrawSink SHA: f99962ca78a0bb78b5d06239294d80dbd8d00ac8c1936143aa2b5949b7a267c8

Maodie/retriever noisy per-coat medians +4.42/+2.73%; no claim every coat CPU gain. Longhair median reduction 8.53µs/frame = only ~0.58% of observed 1.48ms cold app CPU excess, not sufficient alone. The renderer/cache profiling and native repeated Windows tests remain authoritative.

Integrated interim dense selector unit tests: 46 passed, 0 failed, 1 existing ignored. Exact final dense selector rerun pending. Raw JSON and build/test logs adjacent.
