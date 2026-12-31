# ChasePaw · Windows v1.0.0

[中文](README.md) · [Release](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v1.0.0)

Lightweight native Windows desktop pet in Rust, Win32 and software Direct2D. All 15 animals generate live drawing commands, without Electron, WebView2, Node.js or prerecorded animation playback.

> **ChasePaw (formerly CatCursor Rust) v1.0.0:** the same independent community Rust port, not an official CatCursor release. Animals, rendering, audio, settings, caches, installed paths and the existing update channel are preserved; legacy EXE aliases support older updaters.

## Downloads · v1.0.0

| Download | Windows x64 | Windows ARM64 (native) |
|---|---|---|
| Standalone | [EXE](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.0.0/ChasePaw-v1.0.0-Windows-x64.exe) | [EXE](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.0.0/ChasePaw-v1.0.0-Windows-arm64.exe) |
| Portable | [ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.0.0/ChasePaw-v1.0.0-Windows-x64.zip) | [ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.0.0/ChasePaw-v1.0.0-Windows-arm64.zip) |
| Installer | [Setup](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.0.0/ChasePaw-v1.0.0-Windows-x64-Setup.exe) | [Setup](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.0.0/ChasePaw-v1.0.0-Windows-arm64-Setup.exe) |

[Checksums](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.0.0/SHA256SUMS.txt) · [Build manifest](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.0.0/build-manifest.json) · [Release notes](docs/RELEASE-v1.0.0.md)

- Fixes update preparation when GitHub's REST API returns HTTP 403/429, using the same official latest stable release's build manifest and SHA-256 list. Existing exact version, HTTPS, size, architecture, SHA-256 and rollback checks remain. If the older updater is blocked, download the current release manually once.
- Keeps the v0.9.4 Settings title-bar icon and DPI changes.
- Both x64 and native ARM64 executables. Optional Setup installs per-user without requesting administrator privileges and preserves settings/cache at uninstall. The Setup bootstrapper uses x86 emulation on ARM64; the installed executable is native ARM64.
- In-app updates select the running executable's own architecture and validate official SHA-256 and PE machine. To switch from emulated x64 to native ARM64, exit the old app and manually start the ARM64 download.
- ARM64 has an isolated baked cache; existing x64 cache identity is unchanged. All 15 animals, drawing engine, sounds, unified assets and native acrylic UI remain unchanged.
- Releases are not Authenticode-signed; verify SHA-256. ARM64 CI uses Windows 11 ARM64; physical-device acceptance is separate.

![Actual Direct2D native renders](docs/v09-15-native-pets.png)

### 设置界面 / Settings (Windows Server CI)

![Settings v0.9.4 light](docs/v094-settings-light.png)
![Settings v0.9.4 dark](docs/v094-settings-dark.png)

## Validation

- v1.0.0: 175 native tests per architecture; real v0.9.5 installation upgrade, uninstall and settings/cache retention passed. Old updater parsing of the actual candidate package: 6/6. ARM64 GUI automatic baking was not confirmed on the hosted desktop; 1,698 old-source native frames were generated and read by the new native implementation instead. Physical-device self-update remains unverified. [Native QA](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52949226651) · [Installer QA](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52951277852) · [Compatibility parser](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52951998396)
- v0.9.5: 14 Linux updater tests and 175 native unit tests per Windows architecture passed. On both architectures, the actual official v0.9.4 HTTP fallback/download, SHA/PE checks and native updater rollback passed. HTTP failure was injected in QA; the user's physical network was not reproduced. [Updater CI](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52942163464) · [Candidate CI](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52942662655).
- Historical v0.9.4 render/UI evidence (renderer unchanged; v1.0.0 UI brand changed):

- x64 raw command and crop SHA compared with the historical oracle: 540/540 exact.
- Cross-architecture actual typed Direct2D inputs, image bytes and native crop pixels: 540/540 exact.
- ARM64 raw command repeat comparison across independent processes: 540/540 exact.
- Cross-architecture raw f64 commands: 275/540 bit-exact, 265 contain low-bit differences. This is not a claim of cross-architecture raw f64 identity.
- x64 live scroll passed 168 checkpoints. ARM64 native settings operations and window screenshots passed; full live desktop scroll capture was occluded by a Windows system window in the cloud runner and remains unverified.
- Native and installer CI evidence is linked from the [release notes](docs/RELEASE-v0.9.4.md). Physical devices and real future public ARM64 self-update remain separately unverified.

## Build and provenance

Install MSVC Build Tools, Windows SDK and Rust. Run `build-windows.ps1 -TargetArch x64` or `build-windows.ps1 -TargetArch arm64`. See [installer README](installer/README.md), [release contract](docs/RELEASING.md), [notices](NOTICE.md).

The original cat character and animation engine were created by [@bitan_builds](https://x.com/bitan_builds). Please support the original creator at the [official CatCursor website](https://www.catcursor.space/). This is an independent community port.

MIT; thanks to [libook/CatCursor-Windows](https://github.com/libook/CatCursor-Windows), [ICLiuLi/CatCursor4Win](https://github.com/ICLiuLi/CatCursor4Win), [SpaceX-Vision/CatCursor](https://github.com/SpaceX-Vision/CatCursor) and contributors.
