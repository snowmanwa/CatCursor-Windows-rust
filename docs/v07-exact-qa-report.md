# CatCursor Rust v0.7.0 — independent upstream parity evidence

**Development candidate, not a release.** Rust source [9c8b44a5a1cd1e74002328217a261b8fc384edb6](https://github.com/snowmanwa/CatCursor-Windows-rust/commit/9c8b44a5a1cd1e74002328217a261b8fc384edb6). C++ reference pinned to [bd5ee05331306d9ee756cff795179d7a9453f1e2](https://github.com/libook/CatCursor-Windows/commit/bd5ee05331306d9ee756cff795179d7a9453f1e2), not merely the v1.8.0 tag. v0.6 was the production baseline. v1.6 evidence in qa/v16 is historical.

## Strict live renderer match (Windows Server runner, MSVC)
[Run 52691464290](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52691464290): **3,630/3,630 exact** in all three comparisons (independently generated command stream, full 600×600 premultiplied BGRA, production crop including offset and dimensions), 0 missing or duplicated cases, 0 first differences. Manifest SHA256 `acff0ae563b52f3a77d3d60f065f313a16bf8e06af0e0afcf0f7598376ef9ddc`. Consolidated CSV SHA256 `c1d899e919aa57c760416a4996b8afb78c92f8615d93cf31442fe6a88004244c` (UTF-8 BOM, sorted manifest_index, supplied separately; each original CSV is in the artifacts below).

| Group | Cases | Triple exact |
|---|---:|---:|
| Golden108 (15×108; old inputs retained) | 1620 | 1620 |
| Loading extensions | 270 | 270 |
| High meow | 4 | 4 |
| Stretch | 4 | 4 |
| Yarn | 1 | 1 |
| Yarnflip | 1 | 1 |
| Push gait | 725 | 725 |
| Rest cycle | 900 | 900 |
| Gait pose blend | 90 | 90 |
| Per-skin raw preview | 15 | 15 |
| **Total** | **3630** | **3630** |

| Shard | Job ID | Samples | SHA table, native build info and raw artifacts |
|---|---|---:|---|
| 0 | [163068993782](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52691464290/job/163068993782) |454| [ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52691464290/artifacts/18216850276) |
| 1 | [163068994020](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52691464290/job/163068994020) |454| [ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52691464290/artifacts/18216672081) |
| 2 | [163068993245](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52691464290/job/163068993245) |454| [ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52691464290/artifacts/18215792328) |
| 3 | [163068993720](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52691464290/job/163068993720) |454| [ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52691464290/artifacts/18216686771) |
| 4 | [163068993647](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52691464290/job/163068993647) |454| [ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52691464290/artifacts/18215563891) |
| 5 | [163068993676](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52691464290/job/163068993676) |454| [ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52691464290/artifacts/18216311719) |
| 6 | [163068993716](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52691464290/job/163068993716) |454| [ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52691464290/artifacts/18214679908) |
| 7 | [163068993712](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52691464290/job/163068993712) |452| [ZIP + raw previews](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52691464290/artifacts/18216401465) |

15 native previews all sit #9, yaw −45°, API size scale 1.0, opacity 1. PNGs are display-only alpha conversion from the exact raw 600×600 BGRA, no production art or frame replay. See [individual PNGs](v07-native-pets/) and [preview SHA table](v07-preview-sha256.csv).

## Actual native application
[Run 52691464365 / job 163068992967](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52691464365/job/163068992967): 96/96 Rust unit (including actual native all-15 pointer/top fence, rest/wake/stop test). Actual benchmark 599 frames/10.0004 s=59.8973 FPS; idle benchmark 488 frames/20.0167 s, rest_observed=true (five eligible coats intentionally use upstream breathing/rest movement). Native settings all 15 animals, packed apply/reset, old fallback/preview/toggles and 24×7=168 actual scroll screen checkpoints: zero differing pixels, unstable clean, bad child hits, failed clicks, or top roundtrip diffs. This run uses original opaque settings before the separate Acrylic patch; actual monitor 96 DPI plus synthetic changes 100–200% are not physical DPI coverage.

## Cache and memory
[Run 52691464552](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52691464552) all 8 jobs passed. 28,687 actual Rust live, disk and restarted cached frames triple exact (black/orange 5,192 each; classic 1,698; silver 5,554; Devon 5,531; blue-gray longhair 5,520). Exact transition vector output, native temporary-session release, cancel/restart and v6 cache untouched. v7 pack namespace isolation. Rabbit predecessor dependence retained, separately recorded 15/15 expected order-dependent differences; do not present as generic rabbit arbitrary-history equivalence. 16 MiB baked LRU budget kept, 15 coat × 3 resource switch cycles. Black steady40 private mean 17.902 MiB, longhair 18.430 MiB; GDI/USER/handles (0,2,141) before/after. These are **isolated Windows Server cache modules, not 20-minute physical Windows 11 app measurements**. User-specific v0.6 11.61 MiB result must not be reused as v0.7.
 
## Source provenance / earlier discrepancy resolution
- New cat source geometry was independently checked via real Linux command stream: initial 21/24 diverged at leg shadow image bounds (e.g. command #4474 C++ height 53 vs Rust 56); source-pinned vertical bounds intentionally exclude toe.y, fixed exactly. [24/24 corrected](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52690767117).
- 6,787 pose arrays, 3,051 tail arrays regenerated from pinned data; 2,972 fractional tail indexes truncated as original C++ does, not corrected to a guessed design. [Data conversion tests](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52690587224).
- Original-only raw probe first failed in DIB metadata inference, not in upstream C++ compile. Corrected probe measures real production allocation; 70/70 native-only smoke success [52690710625](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52690710625).
- [Upstream MIT attribution](https://github.com/libook/CatCursor-Windows/blob/bd5ee05331306d9ee756cff795179d7a9453f1e2/README.md) credits ICLiuLi/CatCursor4Win for the 3 cats, animations and tight-follow.

## Remaining acceptance
Physical Win11 100/125/150/175/200% DPI, theme, actual mouse/keyboard, transparent backdrop, login startup and 20-minute active+steady memory/CPU/FPS/actual settings window tests pending. Native Acrylic isolated Server test API request/paint corrected; compositor did not respond to fixture color swap. Do not label this as verified genuine Acrylic. No installer/updater replacement; existing startup reminder opens this fork's release page only. No release or main merge without owner approval.

## 15-card native backdrop integration (independent validation)

Source `5f16b4d25f4d8c4be192bdec799db0fae0219f19`, [Windows CI run 52692876822 / job 163073600049](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52692876822/job/163073600049). Default and QA-forced paths: all 15 cards, six follow controls, apply/reset; 336 live-vs-clean redraw comparisons across 24 configurations × seven transitions × two modes, zero changed pixels, zero child hits or mismatches. Artifact 18216039550 (SHA-256 `8e49087c4b468007d990f504af8798c156c531583f36bbad466f6bd4564a36ac`). Native screenshots [light](v07-settings-light.png) and [dark](v07-settings-dark.png) are actual 974×669 Windows Server fallback captures. Acrylic is requested via system DWM on supported Win11; forced Server fixture showed zero color delta. Actual composited Win11 transparency has **not** been demonstrated. Physical workstation glass, all actual DPI scales and 20-minute baked/performance and settings memory remain not run for v0.7.0. Do not infer physical results from earlier releases.

## Historical first executable candidate at 118811aa0ba78f0e44ea1937fe3b0bab2691213e

- [Final strict comparison](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52694208183): all eight shards pass; locally parsed all 3,630 report rows and found exact row-wise equality with the prior table (including three SHA matches per sample).
- [Final native CI](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52694208113/job/163077975609): 97 tests passed; 168 live redraw comparisons, zero changed/unstable pixels, child hits, or click failures; production benchmark 599 frames / 10.0004 s (59.8976 FPS), rest observation true (488 frames / 20.0001 s). Windows Server, not workstation data.
- Artifact 18217805642, archive SHA-256 `9e21cc7a5c3e3fd48b898791de45615357bf0d4c5a1c16a6c36ec4d37e25a02c`.
- Actual standalone x86-64 binary: 7,883,264 bytes, version 0.7.0, SHA-256 `082b8cec803bf63db190dd40e0d2a317b76252e053424dd0d2404ca0dbdbeea6`.
- Physical user test not executed. Physical script subsequently reviewed and corrected to select the requested skin, recognize legitimate zero GDI counts, and restore isolation on exception. No executable source changes.

## Released final full-surface Acrylic candidate

Actual executable source: `76ad130cc6354b1967c771a62ea2d78456479c2a`. [Final strict run 52697194200](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52697194200) all 8 shards pass, 3,630 sample command / full BGRA / production crop hashes. [Final native run 52697194180 job 163087721885](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52697194180/job/163087721885) passes 97 tests, 168 live redraw checkpoints, 599 frames / 10.0002 s = 59.8988 FPS and 489 frames / 20.0002 s idle (rest_observed true). Artifact 18219480189 archive SHA `5c1e63359871cd3218245016cfd4dffe961b185d43790cb9ffb59a02f456a9e6`; released raw EXE 7,890,944 bytes SHA `195e3e4efd18b9b93f37c87c6c5cc517919020da20a24e4b924b2dcf403e5938`.

[Semantic glass run 52696500119 job 163085465753](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52696500119/job/163085465753): 28/28 valid premultiplied BGRA surface audits (14 regions ×2 themes), 336/336 actual scroll checks zero difference. Preview, card, footer, language, labels/trackbar surfaces have partial alpha; avatar white pixels remain opaque. Windows Server fixture failed to demonstrate real backdrop color variation; owner confirmed outer Acrylic effect on earlier Win11 build but internal surfaces were opaque. Final internal compositing and 20-minute physical performance not verified. Latest [light](v07-settings-light.png) and [dark](v07-settings-dark.png) screens are 1008×704 actual Server fallback captures of the final build.

Owner approved v0.7 release after three bake-speed experiments showed no meaningful speedup; none of the experimental code is merged. Real first-time 5192-frame new-size bake took 120–180s on owner's PC. See [bake investigation and staged design](v07-bake-speed-investigation.md). Retain original renderer and 16 MiB budget; staged/resume not implemented. This explicit release approval does not imply physical test pass.
