# v0.9 production CCIR evaluator CPU experiment

Base: 9453aaf5eb519cad56bd6530009231ab72d57db2. Isolated experiment only. Linux amd64, rustc 1.101.0, identical opt-level=2 thin-LTO release settings. Benchmark `examples/v09_eval_perf_probe.rs` (saved here). Native Windows app and D2D pixel tests not run by this worker.

## Source audit and change

- `src/m2/eval.rs:125` build_frame_eval solves a duplicate canonical skeleton even when none of the selected hooks read it; the RigEngine subsequently solves the rendering skeleton as usual. Exact selected-program scan at new `geometry_required` checks LOAD_INPUT 16–42 and implicit geometry opcodes 43/44/45. Standard has zero programs; calico.paint has CALL_CAP + return only. Other official families demand real geometry and retain solver/morph processing. No dynamic VM branch/operation skipped.
- `src/m2/eval.rs:167` retains all palette inputs, but production dimension fields reuse the same already parsed authoritative spec instead of parsing animal dims a second time (coat fields cannot change these dims). Adapter still builds original input defaults.
- `src/m2/eval.rs:254` selects actual HookProgram values once, executes same VM, returns explicit deduplicated cap IDs and skipped IDs. No-program result returns empty only after native/spec validation.
- `src/m2/ccir.rs:49,67,108` production capture mode does not serialize unused draw JSON or retain unused pose output maps. Stack pops, finite value checks, negative arc/gradient radius checks, gradient index/stops, save/restore, state, dynamic branches and limits remain identical. Full adapter JSON remains original.

## Results

Each repeat: 43,009 packed animal frames ×3 = 129,027 production eval calls, identical SHA updates in timing region. 2,376 sampled production command buffers (all coats; 16 classics + six eligible rest types with 3 directions ×3 frames; includes duplicates for single-yaw). Smoothed sample subset 450, f64 overrides. Command SHA includes every f32 DrawSink command bit and all image bytes. All eval SHA per coat and command hashes equal in all 3 paired runs. This is not a pixel or full-app CPU claim.

| Repeat | baseline eval ms | collector eval ms | delta |
|---:|---:|---:|---:|
| 1 | 4283.97 | 2478.72 | -42.14% |
| 2 | 4335.96 | 2685.13 | -38.07% |
| 3 | 4639.26 | 2551.60 | -45.00% |
| median | 4335.96 | 2551.60 | -41.15% |

| coat | median baseline µs | median collector µs | delta |
|---|---:|---:|---:|
| black | 9.277 | 3.970 | -57.21% |
| orange | 9.139 | 4.070 | -55.47% |
| calico | 10.534 | 5.942 | -43.59% |
| golden | 89.416 | 59.845 | -33.07% |
| panda | 26.182 | 17.159 | -34.46% |
| maodie | 23.444 | 17.049 | -27.28% |
| dog | 28.574 | 23.844 | -16.55% |
| pug | 38.246 | 23.722 | -37.98% |
| dachshund | 28.803 | 23.504 | -18.40% |
| retriever | 33.778 | 24.026 | -28.87% |
| hamster | 50.656 | 24.920 | -50.80% |
| rabbit | 91.197 | 40.670 | -55.40% |
| silver | 38.320 | 20.002 | -47.80% |
| devon | 41.765 | 22.172 | -46.91% |
| longhair | 41.427 | 26.401 | -36.27% |

Production DrawSink SHA: 8fc6729ed3fbe8f192afd493fafd96c1600d4a0274c274ac2d05f55421221f36
Smoothed DrawSink SHA: f99962ca78a0bb78b5d06239294d80dbd8d00ac8c1936143aa2b5949b7a267c8

## Reproducibility

Checkout base; copy probe source to examples; cargo build --release --example v09_eval_perf_probe; run binary 3 times separately before and after applying v09-eval-perf.patch. Raw baseline/optimized JSON and release logs adjacent. Combined patch (with m2_pack lossless f32-at-rest) is separate and must be validated using Windows CI plus native warm/cold application tests before acceptance. The installed frame-cache and actual UI runtime are not touched by this experiment.
