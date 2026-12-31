# ChasePaw · Windows v1.0.1

[中文 / 中文 README](README.md)

ChasePaw (formerly CatCursor Rust) is an independent lightweight native Windows desktop pet built in Rust + Win32 + Direct2D. It supports 15 live-generated animals, with no Electron, WebView2 or prerecorded animation-frame dependency.

## Downloads

| Package | Windows x64 | Windows ARM64 (native) |
|---|---|---|
| Standalone EXE | [Download](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.0.1/ChasePaw-v1.0.1-Windows-x64.exe) | [Download](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.0.1/ChasePaw-v1.0.1-Windows-arm64.exe) |
| Portable ZIP | [Download](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.0.1/ChasePaw-v1.0.1-Windows-x64.zip) | [Download](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.0.1/ChasePaw-v1.0.1-Windows-arm64.zip) |
| Per-user Setup | [Download](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.0.1/ChasePaw-v1.0.1-Windows-x64-Setup.exe) | [Download](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.0.1/ChasePaw-v1.0.1-Windows-arm64-Setup.exe) |

[Release notes](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v1.0.1) · [SHA-256 checksums](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.0.1/SHA256SUMS.txt) · [Build manifest](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.0.1/build-manifest.json)

## What's new

- Less redundant drawing, button polling, DIB allocation and wait-list allocation; compact lossless gait index.
- Cache validation, fast reuse and recovery from corrupted frames while preserving existing cache and settings compatibility.
- More reliable saving, retry feedback, keyboard focus scrolling, compact layout and high-contrast settings UI.
- Interrupted-update recovery and installer/uninstaller safety improvements; stable installation and updater identity.
- x64 and native ARM64 packaged as standalone EXE, ZIP and Setup.

## Measurements

The actual official v1.0.0 EXE and the exact v1.0.1 candidate EXE were tested on the same x64 hosted Windows machine ([full evidence](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52975599346)). Normal-mode warm-cache private memory: 26.14 → 24.53 MiB, observed single-core CPU: 6.42% → 6.04%. Separate short synthetic warm-cache measurement: private memory 14.54 → 13.70 MiB, CPU 1.05% → 0.65%, median FPS approximately 59.90 in both versions. CPU estimates vary across samples; these results are not universal physical-machine performance claims.

## Pets

![Fifteen native rendered animals](docs/v09-15-native-pets.png)

Black Cat, Orange Cat, Calico Cat, Golden Shaded Cat, Panda Cat, Maodie, Brown Dog, Pug, Dachshund, Golden Retriever, Golden Hamster, Gray Rabbit, Silver Shaded Cat, Devon Rex Calico and Blue-Gray British Longhair.

## Settings interface

Existing native settings screenshots (from the earlier visual baseline; use the current executable to see v1.0.1 interaction improvements):

![Light settings](docs/v094-settings-light.png)
![Dark settings](docs/v094-settings-dark.png)

## Validation and use

- Native strict regression: 3,630/3,630 x64 samples; 540/540 same-architecture transitions each; 540/540 cross-architecture typed Direct2D inputs and pixels (275/540 raw f64 matches). Baking matches 43,969 frames for all 15 x64 animals, and 7,252 frames for two representative ARM64 animals (remaining ARM64 full baking coverage pending). [Evidence](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52978917623).
- 198 native tests per architecture: [final build](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52974747383).
- Release package, Setup and frozen-updater compatibility evidence: [candidate workflow](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52979032686).
- Hosted Windows QA is not equivalent to physical Windows validation. Real-world public auto-update handoff in a normal non-elevated desktop remains separately unverified.
- Unsigned binaries are provided with SHA-256 checksums. The old-name EXE aliases are byte-identical to the new-name files, and installed data remains backward compatible.
- For a manual rollback from Setup, normally exit and disable startup first, uninstall the newer Setup (preferences and cache retained), then use the older matching architecture. Do not force a downgrade into the installation directory.

## Build

Windows + Visual Studio MSVC Build Tools + Windows SDK + Rust:

```powershell
.\build-windows.ps1 -TargetArch x64
.\build-windows.ps1 -TargetArch arm64
```

See [installer documentation](installer/README.md), [release contract](docs/RELEASING.md) and [QA guide](qa/README.md).

## License and attribution

Original cat character and animation engine by [@bitan_builds](https://x.com/bitan_builds). Support the original [official CatCursor site](https://www.catcursor.space/). ChasePaw is an independent community Rust port, not an official CatCursor release.

[MIT](LICENSE). Thanks to [libook/CatCursor-Windows](https://github.com/libook/CatCursor-Windows), [ICLiuLi/CatCursor4Win](https://github.com/ICLiuLi/CatCursor4Win), [SpaceX-Vision/CatCursor](https://github.com/SpaceX-Vision/CatCursor) and community contributors. See [NOTICE](NOTICE.md).
