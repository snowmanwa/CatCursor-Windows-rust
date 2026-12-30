# CatCursor upstream v1.8 + bd5ee05 strict parity QA

Pinned original: libook/CatCursor-Windows `bd5ee05331306d9ee756cff795179d7a9453f1e2`, source checkout verified clean. The historical v1.6 QA in qa/v16 is retained and is not accepted as evidence for the new pin.

## Two independent live paths

MSVC x64 uses production SpriteSupply::sprite, decode/rasterize, RigEngine, DrawSink and Direct2D renderer at this exact C++ pin. A disposable copy exposes private observation fields and fixes the canvas to 600×600 only for command and full-canvas probes. The adaptive crop uses original production rasterize (192–1280 grow by 64) and the actual DIB; the QA-only adapter observes the pointer at the exact two CreateDIBSection success sites. This avoids GetObject's bitmap metadata normalization (initial probe was too restrictive). The MSVC original successfully accepted generated int-tail literals with warning C4838/C4244 (no casts needed); suppress these two warnings in subsequent builds, as upstream placement_test build does. No cached frames, no prerecorded commands, no app desktop/cursor/registry changes. If MSVC refuses fractional literals in the integer tail member of generated RestFrame, only that conversion is made explicit in a disposable copy, with expected count checked and source/probe SHA logged; the upstream checkout is not touched. Every comparison launches fresh processes, preserving historic rabbit hook-state caveat and avoiding pre-call state mutation. Rust probe calls actual LiveRig::command_buffer and RenderSession::render; further smoothed pose samples use actual gaitPose/advanceGaitPose/render_smoothed_gait functions, not per-pixel crossfades.

New manifest is generated deterministically from old 1516 INPUT sample tuples/IDs (old hash/results stripped), plus 3 new skins × (108 gold + 18 Loading + high-meow + stretch). Yarn/flip remain shared, not falsely triplicated. Adds every actually available rest clip for all 5 eligible coats, cardinal + one diagonal, 0/quarter/mid/last frames, extra push gait phases, 90 pose smoothing transition rows, 15 explicit raw 600×600 preview rows. Native metadata validates actual source availability/dir/count; expected total 3,630 derived from pinned clip records (CI manifest is authority, no invented actions). 8 nonoverlapping shards compute ranges from full generated count; every report records full manifest SHA and per-row definitions/command SHA/raw BGRA SHA/crop SHA both sides, strict equality, first differing op/index/field/raw numeric bits/delta or pixel coordinates/count/channel maximum. If command diverges, pixels NOT RUN, except preview captures retained as clearly nonpassing evidence. Each preview includes raw BGRA and separate 600×600 PNG (display-only alpha conversion). No compositing substitute. 

## Real CI

Native-reference-only smoke branch `qa/v18-exact-qa`: original MSVC bring-up with 15 preview cases plus each coat/group representative. This proves only the *reference* path and emits no Rust acceptance passes. `qa/upstream-v1.8-bd5ee05` triggers real 8-shard independent original/Rust comparison. Inspect full reports, not badge alone. If build or image fails, disclose untested and mismatches. Upstream native historical QA and runtime transitions beyond selected samples remain separate; actual physical Windows DPI/CPU/cache measurements required, no claim from this harness.

PowerShell on Windows MSVC:
```powershell
.\qa\v18\run-ci.ps1 -RustProject $PWD -OutDir .\v18 -Shard 0 -ShardCount 8 -Jobs 2
# Original source smoke only
.\qa\v18\run-ci.ps1 -RustProject $PWD -OutDir .\ref -NativeOnly -Smoke
```
