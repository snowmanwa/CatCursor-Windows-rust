# CatCursor Windows · Rust v0.9.4

[中文](README.md) · [Release](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.9.4)

Lightweight native Windows desktop pet in Rust, Win32 and software Direct2D. All 15 animals generate live drawing commands, without Electron, WebView2, Node.js or prerecorded animation playback.

## Downloads

| Download | Windows x64 | Windows ARM64 (native) |
|---|---|---|
| Standalone | [EXE](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.4/CatCursor-Rust-v0.9.4-Windows-x64.exe) | [EXE](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.4/CatCursor-Rust-v0.9.4-Windows-arm64.exe) |
| Portable | [ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.4/CatCursor-Rust-v0.9.4-Windows-x64.zip) | [ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.4/CatCursor-Rust-v0.9.4-Windows-arm64.zip) |
| Installer | [Setup](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.4/CatCursor-Rust-v0.9.4-Windows-x64-Setup.exe) | [Setup](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.4/CatCursor-Rust-v0.9.4-Windows-arm64-Setup.exe) |

[Checksums](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.4/SHA256SUMS.txt) · [Build manifest](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.4/build-manifest.json) · [Release notes](docs/RELEASE-v0.9.4.md)

- Restores the Settings title-bar icon including DPI changes.
- Both x64 and native ARM64 executables. Optional Setup installs per-user without requesting administrator privileges and preserves settings/cache at uninstall. The Setup bootstrapper uses x86 emulation on ARM64; the installed executable is native ARM64.
- In-app updates select the running executable's own architecture and validate official SHA-256 and PE machine. To switch from emulated x64 to native ARM64, exit the old app and manually start the ARM64 download.
- ARM64 has an isolated baked cache; existing x64 cache identity is unchanged. All 15 animals, drawing engine, sounds, unified assets and native acrylic UI remain unchanged.
- Releases are not Authenticode-signed; verify SHA-256. ARM64 CI uses Windows 11 ARM64; physical-device acceptance is separate.

![Actual Direct2D native renders](docs/v09-15-native-pets.png)

### 设置界面 / Settings (Windows Server CI)

![Settings v0.9.4 light](docs/v094-settings-light.png)
![Settings v0.9.4 dark](docs/v094-settings-dark.png)

## Validation

- x64 raw command and crop SHA compared with the historical oracle: 540/540 exact.
- Cross-architecture actual typed Direct2D inputs, image bytes and native crop pixels: 540/540 exact.
- ARM64 raw command repeat comparison across independent processes: 540/540 exact.
- Cross-architecture raw f64 commands: 275/540 bit-exact, 265 contain low-bit differences. This is not a claim of cross-architecture raw f64 identity.
- x64 live scroll passed 168 checkpoints. ARM64 native settings operations and window screenshots passed; full live desktop scroll capture was occluded by a Windows system window in the cloud runner and remains unverified.
- Native and installer CI evidence is linked from the [release notes](docs/RELEASE-v0.9.4.md). Physical devices and real future public ARM64 self-update remain separately unverified.

## Build and provenance

Install MSVC Build Tools, Windows SDK and Rust. Run `build-windows.ps1 -TargetArch x64` or `build-windows.ps1 -TargetArch arm64`. See [installer README](installer/README.md), [release contract](docs/RELEASING.md), [notices](NOTICE.md).

MIT; thanks to [libook/CatCursor-Windows](https://github.com/libook/CatCursor-Windows), [ICLiuLi/CatCursor4Win](https://github.com/ICLiuLi/CatCursor4Win), [SpaceX-Vision/CatCursor](https://github.com/SpaceX-Vision/CatCursor) and contributors.
