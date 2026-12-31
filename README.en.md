# CatCursor Windows · Rust v0.9.2

[中文](README.md) · [Release](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.9.2)

Native Windows desktop pet in Rust, Win32 and software Direct2D; 15 live-generated animals with no browser runtime or prerecorded animation playback.

## Downloads

- [Standalone Windows x64 EXE](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.2/CatCursor-Rust-v0.9.2-Windows-x64.exe)
- [Portable Windows x64 ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.2/CatCursor-Rust-v0.9.2-Windows-x64.zip)
- [SHA-256 checksums](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.2/SHA256SUMS.txt) · [Build manifest](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.2/build-manifest.json)

## In-app updates

- Daily checks and a manual tray command; explicit download confirmation with progress and cancel.
- Official SHA-256 and x64 PE verification; safe backup, replacement, restart and rollback on failed startup. No persistent service or elevation. Existing preferences and caches are preserved.
- Manually download v0.9.2 once when upgrading from older versions; subsequent releases can use in-app updating.

## v0.9.1 performance improvements (retained)

- Cold baking: **21.26 s → 9.78 s (~54% less time)**, all four paired 5,520-frame tests improved on the same 4-vCPU Windows Server runner.
- Active CPU at 60 FPS (one-core normalization): 12.65% → 12.15%; warm private memory ~14.59 MiB.
- Optimized drawing commands, pose evaluation, frame indexing and PNG decoding without changing the official asset pack, rendering fidelity or animation behavior.

## Unified asset engine

Tracks upstream v1.9.0, official CCPACK v1.0 and CCIR with one shared pack. Existing live appearance/size/opacity settings, animations, sound, acrylic light/dark UI, parallel local baking, bounded caches, and separate cache namespace are retained.

![Actual Direct2D native renders](docs/v09-15-native-pets.png)

[v0.9.1 original 600×600 PNGs (unchanged assets/renderer)](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.1/v091-native-pets.zip) · [v0.9.2 exact 540-sample evidence](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.2/v092-exact-transitions540.csv)

![Light settings (Windows Server fallback)](docs/v09-settings-light.png)
![Dark settings (Windows Server fallback)](docs/v09-settings-dark.png)

## Validation

All eight CI jobs passed: 166 Windows unit tests, actual official release download verification, isolated native executable replacement/startup/rollback, 168 settings scroll checkpoints, 540 command/crop SHA comparisons, and bidirectional v0.9.1 cache reuse. Physical Windows 11 and a real public upgrade to a future release remain separate.

[Native CI](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52921891660) · [Release notes](docs/RELEASE-v0.9.2.md) · [Updater design](docs/UPDATER-v0.9.2.md)

## Build

Install stable Rust, Visual Studio MSVC Build Tools and Windows SDK, then run `build-windows.ps1`. See [Chinese README](README.md#build-from-source--源码构建).

MIT; thanks to [libook](https://github.com/libook/CatCursor-Windows), [ICLiuLi](https://github.com/ICLiuLi/CatCursor4Win) and contributors.
