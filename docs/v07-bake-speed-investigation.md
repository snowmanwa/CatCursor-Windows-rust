# v0.7 cold bake speed investigation / next-version proposal

This is an experimental branch only, not deployment. Tested source `fc93ddced989de4634ef3c8109f08c8b684e5500` (v0.7 candidate). User reports first cold size takes 120–180 seconds for 5,192 frames (~29–43 frames/s) on their physical computer; they clarified that returning to a completed size is not the problem. Windows Server module tests below are not the physical desktop app, and do not reproduce concurrent GUI/foreground motion.

## Diagnosis

- Exact target identity = coat ID + full f64 scale bits (size * monitor DPI / 200). At a new unbaked size anti-aliasing, crop dimensions, and pixel phase change; no reusing/resizing existing rendered BGRA. Full frame counts: black/orange 5192, silver 5554, Devon 5531, longhair 5520; classic 1698. No new theme/UI changes.
- Current worker generates ordered rig/D2D/crop/edge, then lossless PNG and exact indexed pack. It starts immediately on a separate thread; no intentional throttle/sleep, only yield every eight frames. Cold live app may concurrently create a separate live RenderSession for frame misses. Fullscreen auto-quiet/pause cancels; pre-ready size switch cancels and removes incomplete staging. Valid completed same-scale pack loads warm immediately, does not need a re-bake. 
- tiny-skia 0.11.4 already uses PNG 0.17.16 default Fast compression. Replacing exact PNG with a lossy/downsampled image is forbidden.
- Full-group source equivalence analysis shows only ~0.4%–3% duplicate exact pose/tail inputs on new rests; not enough to promise major speedup; do not use sampled endpoint duplicate percentages as complete population data. Rabbit's deliberate prior-pose TLS and canvas growth are stateful.
- Existing disk limits 128MiB per pack, 160MiB aggregate, max 8 files; existing memory LRU 16MiB, 512 entries. No limit or namespace change here.

## Measured baseline/candidate
Same-runner actual full frame generation, independent PNG and API comparison of every ID at size55 and78, DPI100%; pack **SHA byte-identical** per pair. Full cold wall excludes later profiling passes. Render/PNG are separately timed later independent passes, so not an additive timing breakdown.

| coat | size | baseline cold | IO-only candidate cold | baseline independent render | baseline independent PNG | pack bytes |
|---|---:|---:|---:|---:|---:|---:|
| Black | 55 | 17.104s | 16.851s | 15.976s | .269s | 19,003,798 |
| Black | 78 | 18.817s | 19.018s | 17.057s | .438s | 28,716,228 |
| Longhair | 55 | 51.020s | 55.985s | 50.862s | .248s | 24,328,456 |
| Longhair | 78 | 55.626s | 59.083s | 57.070s | .453s | 39,625,595 |

[CI 52697342888](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52697342888), code `075184b3d800083711dd0e8e093aacb3e0be4325`: all 21,424 frame comparisons per variant exact (5192*2 + 5520*2); hashes and exact CSV in artifacts. For both coats 55→78→55 warm ~39–42ms, fresh FrameCache ~39–42ms; both exact packs retained, combined below 160MiB. IO-only full regression [52697757644](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52697757644) 8/8 passed; not a meaningful acceleration.

Second experiment (IO + skip only unused collision outline during bake; decoded/live packets still construct all edges) code `3b01b89329c29a251758df53590c1781b9aff4e5`; [speed 52698309637](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52698309637), [full regression 52698309695](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52698309695). Black baseline 12.909s/13.648s vs candidate 13.051s/14.577s (55/78), SHA zero difference; runner variation is substantial, no measured speedup. Longhair and all regressions were pending when this section was initially written.

## Separate proposed v0.8 staged system (not implemented; do not advertise as a fix)

Goal: significantly lower **time to useful common-frame cache** for a cold exact size, rather than claim the full 5,000-frame generation can be made fast without evidence. Use exact vector commands for every rendered frame, never spatial/temporal approximation or hidden frame replay.

1. Keep v7 complete packs and preference keys readable and untouched. Add versioned private partial-record format/store, explicit exact coat/scale/rig generation hash, record count/checksums, atomically staged validated indexed append. Incomplete data deliberately not reported ready; reject corrupt, invalid/duplicate IDs, oversized/truncated data, dangerous paths, mismatched source/scale. Bound partial and completed disk budgets, protect active target. Same 16MiB LRU.
2. Prioritize commonly used clip groups *only where order independence is proved*: stand, walk/run and common sit/idle directions; persist on-demand cache-miss frames when canonical generation provenance proven. Cold exact size falls back to live vector render as today. Show '常用帧就绪 / 完整烘焙进行中' instead of '完整缓存已就绪'. Track useful-frame latency and full completion independently. Do not claim CPU savings from stopping before full cache.
3. Complete remaining exact IDs in background, yield cooperatively between short batches if foreground actively rendering. Resume on restart/size switch from validated checkpoints instead of repeating all completed work. For stateful rabbit historical TLS, preserve existing ordered/full path unchanged. For other coats, prove full cache output identical to ordered v7 path at all scales; dynamic canvas history must be accounted for. If reordering changes crop, retain canonical order or a validated deterministic checkpoint schedule; do not conceal pixel difference.
4. Single ordered native render worker first; avoid uncontrolled parallel D2D. PNG compression is <1–2% of wall, an encoder pipeline has tiny theoretical benefit and more peak memory. A bounded geometry reuse experiment may be tested independently only if keys include exact f32 geometry segments and fill mode and pixel proof passes; no retained cross-frame COM resources, avoid production runtime behavior change.
5. Measurements: same-runner 3 repeats black/longhair 55/78/116 each at 100/125/150/175/200%; exact frame/crop SHA and size/alpha, time to hot subset and full completion, cancellation multiple times and restart, old v7 packs unchanged, unchanged 16MiB LRU and both RenderSessions released, physical app FPS/CPU/private memory mid-bake and after ready. Physical compare same monitor/DPI, same size and coat, cold only, autoquiet disabled in isolated config, system pointer/no updates, log actual pack key and elapsed. No claiming lower full wall unless actual evidence supports it.

Shipping decision: keep v0.7 stable until a new experiment demonstrates meaningful user-visible cold improvement with zero exactness regression. Neither IO buffering nor skip-edge black results meets that bar. No merge or release from this branch without owner decision.
