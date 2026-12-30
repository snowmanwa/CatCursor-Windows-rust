# v0.8 multithreaded bake matrix results — Windows Server CI

Production source: `62037e19875c344dba28fae83b7c9b0c3d26d006`; upstream reference pin c85768424807b92f77076855cda4f920c4a88ca2. Independent run [52711813645](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813645), all 19 full-matrix jobs plus lifecycle passed. The original run's two full-app process jobs failed due to a QA harness Process.Path lookup race, not rendering/cache mismatch; later QA-only correction and process measurements are separate.

- 15 coats × scale .275 plus black/dog/rabbit/longhair at .6825; 58,077 unique per-scale/coat frame IDs per worker variant, 232,308 decoded records across 1/2/4/6 variants. Every decoded per-ID premultiplied BGRA hash and crop geometry matched independent single-thread deterministic rendering and production FrameCache reads. Whole canonical pack SHA-256 matched across all variant counts. Rabbit exact reverse and shuffled orders passed at both scales.
- Actual workers all observed, old synthetic complete v7 sentinel untouched, hot restart no worker/native surface, 16 MiB borrowed LRU budget enforced.
- Lifecycle [job163135665030](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813645/job/163135665030): default worker calculation, 10 in-flight switches and one disable cancellation, no partial final pack or orphan staging, actual filesystem create-directory error and recovery, 55→78→55 reuse 12.258 ms.
- All reported hosts had 4 logical cores; actual default=3. Forced six oversubscribes these runners. Forced four was fastest in each of the 19 rows. All tests preserve canonical bytes; no old v1.8.0-history SHA comparison used as v1.8.2 truth.

| Coat | Scale | Frames | 1 worker s | 2 workers s | 4 workers s | 6 workers s | Best speedup | Absolute best time goal | Peak 6-worker private MiB | Warm96 6-worker mean MiB |
|---|---:|---:|---:|---:|---:|---:|---:|---|---:|---:|
| [black](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813645/job/163135665550) | 0.275 | 5192 | 14.139 | 8.635 | 6.646 | 7.120 | 2.13× | met (27s) | 41.79 | 12.76 |
| [black](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813645/job/163135665523) | 0.6825 | 5192 | 10.608 | 6.232 | 5.321 | 5.674 | 1.99× | met (27s) | 46.07 | 21.22 |
| [orange](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813645/job/163135665480) | 0.275 | 5192 | 9.728 | 5.724 | 4.549 | 4.818 | 2.14× | met (27s) | 43.24 | 14.85 |
| [calico](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813645/job/163135665439) | 0.275 | 1698 | 8.214 | 5.104 | 3.542 | 3.833 | 2.32× | met (8s) | 38.96 | 13.80 |
| [golden](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813645/job/163135665461) | 0.275 | 1698 | 6.076 | 4.085 | 3.259 | 3.467 | 1.86× | met (8s) | 57.49 | 12.01 |
| [panda](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813645/job/163135665484) | 0.275 | 1698 | 11.168 | 7.155 | 4.531 | 4.891 | 2.46× | met (8s) | 118.84 | 32.32 |
| [maodie](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813645/job/163135665299) | 0.275 | 1698 | 9.786 | 6.246 | 4.243 | 4.694 | 2.31× | met (8s) | 122.77 | 33.30 |
| [dog](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813645/job/163135664974) | 0.275 | 1698 | 5.041 | 3.109 | 2.413 | 2.562 | 2.09× | met (8s) | 40.25 | 11.00 |
| [dog](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813645/job/163135665297) | 0.6825 | 1698 | 5.919 | 3.604 | 3.065 | 3.213 | 1.93× | met (8s) | 45.38 | 18.09 |
| [pug](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813645/job/163135665515) | 0.275 | 1698 | 5.468 | 3.275 | 2.780 | 2.883 | 1.97× | met (8s) | 40.10 | 11.16 |
| [dachshund](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813645/job/163135665431) | 0.275 | 1698 | 3.244 | 1.888 | 1.525 | 1.607 | 2.13× | met (8s) | 43.18 | 12.69 |
| [retriever](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813645/job/163135665360) | 0.275 | 1698 | 5.708 | 3.375 | 2.653 | 2.743 | 2.15× | met (8s) | 46.78 | 13.95 |
| [hamster](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813645/job/163135665193) | 0.275 | 1698 | 3.513 | 2.095 | 1.734 | 1.793 | 2.03× | met (8s) | 41.86 | 10.65 |
| [rabbit](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813645/job/163135665399) | 0.275 | 1698 | 5.085 | 3.152 | 2.621 | 2.677 | 1.94× | met (8s) | 42.20 | 9.99 |
| [rabbit](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813645/job/163135665526) | 0.6825 | 1698 | 5.523 | 3.484 | 3.065 | 3.171 | 1.80× | met (8s) | 45.36 | 18.39 |
| [silver](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813645/job/163135665405) | 0.275 | 5554 | 61.232 | 38.273 | 27.692 | 28.433 | 2.21× | MISSED (27s) | 50.93 | 15.11 |
| [devon](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813645/job/163135665251) | 0.275 | 5531 | 67.517 | 40.373 | 28.561 | 29.435 | 2.36× | MISSED (27s) | 50.16 | 15.52 |
| [longhair](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813645/job/163135665552) | 0.275 | 5520 | 64.142 | 40.540 | 28.637 | 29.806 | 2.24× | MISSED (27s) | 58.33 | 14.96 |
| [longhair](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813645/job/163135665343) | 0.6825 | 5520 | 51.754 | 32.460 | 23.839 | 24.584 | 2.17× | met (27s) | 60.42 | 20.33 |

Full numerical table, including per-variant pack SHA-256 and CPU seconds: [v08-bake-matrix-results.csv](v08-bake-matrix-results.csv). Every job's raw frame/crop SHA CSV and cold timeline remain in its artifact. Absolute goal at fastest worker met 16/19 rows. Missed (new cats at .275): silver 27.692s, Devon 28.561s, longhair 28.637s (goal 27). Max speedup 2.465× (panda); no 2.5× claim on four-core forced-count runner. Best classic rows ≤8s. These are cache module wall times, not user's physical machine first-use time. Actual default 3-worker app cold, foreground benchmark, WM_NULL responsiveness and steady memory independently measured on fresh process QA runs.

Transient cold private memory grew with worker count. Forced6 peaks panda 118.84MiB and maodie122.77MiB; same-process sequential module warm96 means exceeded 25MiB for panda 4/6 (26.11/32.32) and maodie 4/6 (25.59/33.30). These samples are cumulative isolated module history across forced counts, not a fresh application or 20-minute physical acceptance. Follow-up fresh default-worker app tests of these two coats required. No all-coat steady ≤25 MiB claim.


[Final actual application process measurements (4/4 corrected runs)](v08-app-perf-results.md): black/new longhair and fresh panda/maodie. Distinguish cold peak from 60s steady and physical user's observation.
