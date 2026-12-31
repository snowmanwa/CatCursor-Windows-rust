# CatCursor Windows · Rust v0.9.0

[中文](README.md) · [Release](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.9.0)

Native Windows desktop pet in Rust, Win32 and software Direct2D; 15 live-generated animals with no browser runtime or prerecorded animation playback.

## Downloads

- [Standalone Windows x64 EXE](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.0/CatCursor-Rust-v0.9.0-Windows-x64.exe)
- [Portable Windows x64 ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.0/CatCursor-Rust-v0.9.0-Windows-x64.zip)
- [SHA-256 checksums](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.0/SHA256SUMS.txt) · [Build manifest](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.0/build-manifest.json)

## Unified asset engine

Tracks upstream v1.9.0, official CCPACK v1.0 and CCIR with one shared pack. Existing live appearance/size/opacity settings, animations, sound, acrylic light/dark UI, parallel local baking, bounded caches, and separate cache namespace are retained.

![Actual Direct2D native renders](docs/v09-15-native-pets.png)

[15 original 600×600 PNGs with SHA-256](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.0/v09-native-pets.zip) · [Exact per-sample evidence](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.0/v09-exact-3630.csv.gz)

![Light settings (Windows Server fallback)](docs/v09-settings-light.png)
![Dark settings (Windows Server fallback)](docs/v09-settings-dark.png)

## Validation

Native Windows Server CI: 3,630/3,630 upstream C++ vs Rust command, 600×600 BGRA and crop SHA; 540/540 transition before/after comparisons; official L2 1,641, batch4 645, degradation 7. Native UI, cache lifecycle and rollback jobs succeeded. Physical Windows 11 long-duration and DPI acceptance remains separate.

[Complete native CI](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52889737026) · [Release notes](docs/RELEASE-v0.9.0.md). Manual download; stop any previous instance first. Uncached targets require a first bake.

## Build

Install stable Rust, Visual Studio MSVC Build Tools and Windows SDK, then run `build-windows.ps1`. See [Chinese README](README.md#build-from-source--源码构建).

MIT; thanks to [libook](https://github.com/libook/CatCursor-Windows), [ICLiuLi](https://github.com/ICLiuLi/CatCursor4Win) and contributors.
