# CatCursor Windows · Rust

[简体中文 / Bilingual README](README.md) | English

A lightweight native Windows desktop pet, built in **Rust + Win32 + Direct2D**. All 15 animals are generated in real time: skeletal motion, vector paths and coat details are computed natively. No WebView2, Electron, Node.js or Python runtime, and no prerecorded frame playback pretending to be live rendering.

## Stable download v0.8.0 (automatic updates remain on stable)

| Package | Link |
|---|---|
| Standalone Windows x64 EXE | [Download EXE](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.8.0/CatCursor-Rust-v0.8.0-Windows-x64.exe) |
| Portable Windows x64 ZIP (same tested EXE) | [Download ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.8.0/CatCursor-Rust-v0.8.0-Windows-x64.zip) |
| Verification | [SHA-256 checksums](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.8.0/SHA256SUMS.txt) · [Build manifest](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.8.0/build-manifest.json) |

[Release notes](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.8.0)

Exit any running older instance, then run the EXE directly or extract the ZIP. Preferences remain compatible. v0.8 creates an independent v8 cache because deterministic upstream output changed; previously generated v7 data is preserved. The first use of an uncached skin, size or DPI requires a new bake.

## v0.8.1 manual test build (pre-release)

> **Important: v0.8.1 has not been tested on a physical Windows 11 device. It has only passed Windows Server 2025 / cloud CI. If problems occur, exit it, remove or uninstall this build, and download [stable v0.8.0](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.8.0). Keep existing preferences and caches; no data deletion is required.** The pre-release is not offered by the automatic update notification.

- [Manual standalone EXE](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.8.1/CatCursor-Rust-v0.8.1-Windows-x64.exe) · [Manual portable ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.8.1/CatCursor-Rust-v0.8.1-Windows-x64.zip) · [SHA-256 checksums](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.8.1/SHA256SUMS.txt)
- Live animal, size, pointer mode, and opacity controls. For uncached size targets, a 200 ms trailing delay avoids repeated cold baking; ready targets are reused immediately.
- [Native CI](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52730388669): all 11 jobs, 114 production unit tests, all 3,630 independent command/BGRA/production-crop SHA comparisons, targeted cache lifecycle and full rabbit worker-pack parity succeeded. See [full v0.8.1 notes](docs/RELEASE-v0.8.1.md). The v0.8.0 extensive matrix below is historical evidence.

## The 15 pets

![Actual v0.8 native render previews](docs/v08-15-native-pets.png)

Black, orange, calico, golden, panda, maodie, dog, pug, dachshund, retriever, hamster, rabbit, silver, Devon and blue-gray longhair. [Individual original 600×600 PNG exports](docs/v08-native-pets/) · [per-preview raw BGRA SHA-256](docs/v08-preview-sha256.csv).

## What's new in stable v0.8

- Follows upstream [1.8.1 and 1.8.2](https://github.com/libook/CatCursor-Windows/blob/c85768424807b92f77076855cda4f920c4a88ca2/docs/releases/v1.8.2.md), pinned to `c85768424807b92f77076855cda4f920c4a88ca2`. This is Rust **0.8.0**, not the upstream version number.
- Parallel local baking: up to six independent low-priority render contexts dynamically claim work. A bounded ordered staging writer makes complete packs deterministic; cancellation, generation checks, flush/validation, atomic publication and hot reuse are retained.
- Software Direct2D and fresh canvas per frame. Rabbit ear folding is part of the current pose rather than historical mutable state; existing Rust dog/local configuration and immutable glyph data remain thread safe.
- Stable deep rest clears old frames once and limits the cache to 8 MiB / 128 entries. Wake restores the ordinary budget. The 16 MiB hot baked-cache budget and renderer resource release remain.
- Native Win11 Desktop Acrylic, system light/dark, readable fallback, and unified preview, cards and footer. v0.6 scroll repaint fix retained.
- 15 pets, five updated rest/push-ball cats, tight follow, cursor modes, size/opacity/FPS controls, animal audio, fullscreen quiet, launch on login, and update notifications opening the fork's own release page.

## Measured performance

Same-host actual Windows Server (four logical cores, production default three workers), normal app size 78 / scale .39. Cold: process launch to valid committed pack. Steady: first 60 seconds after readiness.

| Pet | Frames | v0.7 cold | v0.8 cold | v0.8 steady private mean | v0.8 cold peak |
|---|---:|---:|---:|---:|---:|
| Black | 5,192 | 18.83 s | **9.33 s** | 14.56 MiB | 32.14 MiB |
| Longhair | 5,520 | 42.10 s | **20.14 s** | 13.63 MiB | 45.66 MiB |
| Panda | 1,698 | 14.63 s | **7.35 s** | 15.59 MiB | 81.05 MiB |
| Maodie | 1,698 | 14.69 s | **7.31 s** | 16.73 MiB | 74.14 MiB |

Actual application speedup 1.99–2.09× on these runners. The independent 1/2/4/6-worker matrix reached up to 2.46×, and 16 of 19 scale/coat rows met the absolute target. The four-core host was fastest with four forced workers, but production leaves a logical core free. The owner reported a physical first bake down from about two to three minutes to roughly ten-plus seconds, an uninstrumented observation with precise skin/DPI/size not recorded.

Separate deep-rest A/B with the renderer held fixed: private mean 15.91→9.10 MiB (42.8% reduction), first wake frame 12.61 ms, max wake gap 21.05 ms. Active and warm FPS were close to 60 in same-host actual app benchmarks; CPU results were mixed, so this is **not** a blanket CPU non-regression claim.

**Tradeoff:** more workers spend temporary CPU and memory to reduce bake wall time. Default app cold peak reached 81 MiB in one case, forced-six module stress peak about 123 MiB. Four fresh default-worker app cases settled below 25 MiB, but some forced-six cumulative module warm samples exceeded it. No all-pet physical or 20-minute physical memory claim.

## Native settings

Actual final Windows Server fallback screenshots, not simulated Win11 blur:

![Light settings](docs/v08-settings-light.png)
![Dark settings](docs/v08-settings-dark.png)

## Verification

- **3,630/3,630** independent upstream C++ and Rust command stream, 600×600 BGRA and production crop SHA-256 equality. No tolerance substitution.
- All **19** skin/scale matrix cases, 1/2/4/6 workers; **232,308** decoded per-frame records exact; canonical pack SHA identical and production cache API reads verified.
- Rabbit full 1,698 frames at two scales, forward/reverse across C++ and Rust; no history dependence in tested paths.
- 103/103 native unit tests; 168/168 live scroll repaint comparisons with no changed pixels; cancellation, ten in-flight target switches, write error/recovery, hot restart, v7 namespace isolation and size-switch warm reuse (12.26 ms) tested.
- Early process QA failed due to a transient PowerShell process-path lookup race; the corrected handle-based QA-only runs passed all four fresh app cases. No application source change.
- Historical original v1.8→v1.8.2 changes: 63 command hashes, 435 raw BGRA hashes, 445 crop hashes. The new strict reference is actual v1.8.2, not old v0.7 evidence.

[Strict comparison and all 3,630 SHA rows](qa/v182/evidence/README.md) · [Full worker matrix](docs/v08-bake-matrix-results.md) · [Actual app performance](docs/v08-app-perf-results.md) · [Deep-rest A/B](docs/v08-runtime-lifecycle.md)

Physical Win11 full DPI, real sound endpoint, longer CPU/FPS and memory testing remain outstanding. The user approved release based on the measured and observed results.

## Build

Windows x64 Visual Studio MSVC Build Tools, Windows SDK and stable Rust. Open the x64 Developer PowerShell:

```powershell
git clone https://github.com/snowmanwa/CatCursor-Windows-rust.git
cd CatCursor-Windows-rust
.\build-windows.ps1
```

Output: `target\x86_64-pc-windows-msvc\release\CatCursorRust.exe`.

## License & credits

[MIT](LICENSE). Based on [libook/CatCursor-Windows](https://github.com/libook/CatCursor-Windows). Thanks to its maintainers, [ICLiuLi/CatCursor4Win](https://github.com/ICLiuLi/CatCursor4Win) (MIT) for the new cats and motion/follow work, and all contributors. This is an independent Rust port, not the upstream official build. Original resources and attribution remain intact.
