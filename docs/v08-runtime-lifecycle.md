# v0.8 upstream 1.8.1 runtime lifecycle port

Rust published baseline: `e541268fdf54e1cb465a3b70fe0598a01b3baf0a`; upstream `c85768424807b92f77076855cda4f920c4a88ca2` (v1.8.2, contains 1.8.1 lifecycle).

## Actual gaps, not a reimplementation of already lower-memory Rust paths

- The five animated new-rest cats set `Motion.state.sleeping` while still breathing/turning; only the legacy `period==0` scheduler pause had cleared memory in Rust. Port the upstream settled-sleep cache policy: clear rendered-frame LRU once on entry and keep 8 MiB /128 entries; restore existing 32 MiB realtime /16 MiB baked and 512-entry Rust limits when awake (no synchronous prefetch, no wake-time clear). No new permanent native session. The existing v0.5 ready-cache foreground/transient resource release remains intact. This API implementation belongs to the cache pool component.
- On realtime coat/size changes, clear the old-size/coat LRU immediately (not merely key mismatch). Existing baked mode target switching, cancellation, atomic cache, pause/fullscreen, scheduling, pose/animation, disk pack rules unchanged by this component.
- Existing audio lazy native engine, reset on mute/disabling, idle trim; lazy system-pointer guard and cursor objects; temporary update message; raw device removal (`RawInput::device_change`); and disk read handles scoped per frame already address the adjacent upstream 1.8.1 lifecycle changes. No unrelated UI, install/update download, sound semantics, or cursor recovery change. 1.8.1 software Direct2D target is another component.

## QA

New `--benchmark-sleep` uses the actual application UI thread, black/default 78, no cursor hook/input replacement/updates, 60 seconds stationary while normal animated rest continues, then a synthetic cursor move and five seconds of normal wake. Outputs first observed deep-rest time, first rendered wake latency, maximum wake frame gap, deep samples/cache bytes/entries, and pre-existing benchmark timing. Isolated GitHub CI same-runner compares identical app+motion instrumentation and v0.7 renderer; both use exact pool component snapshot d9dd90358199948f3f839970f3178249393a0690, baseline temporary no-op sleep API, candidate the actual sleep policy and its unit test. Does not measure the final new upstream software renderer or the actual parallel bake while benchmarking; final integrated CI and physical performance remain separate. Raw per-process samples record private/working set and CPU; role of runner variance noted. Do not infer physical wake or memory from cloud results.

A/B CI executes both code variants sequentially without publishing. Repo branch intentionally depends on the coordinated `FrameCache::set_sleep_cache` API; production cache.rs is owned by the pool component and not modified in this runtime commit.

QA provenance: initial run 52711129192 demonstrated a Cargo stale-mtime pitfall: copying the original cache source after editing baseline restored an earlier mtime and reused the previous binary (candidate `cargo build` completed in 0.07s), whereas `cargo test` compiled and its sleep-policy unit test passed. The 332-entry candidate cap failure was therefore rejected as stale-binary evidence, not a passing candidate. Subsequent CI uses separate target directories, requires differing executable SHA-256, and samples deep-sleep memory only after the measured actual sleep entry.
