# ChasePaw · Windows v1.2.0

[中文 / Chinese README](README.md)

ChasePaw (formerly CatCursor Rust) is an independent lightweight native Windows desktop pet built in Rust + Win32 + Direct2D. It supports 15 live-generated animals, with no Electron, WebView2 or prerecorded animation-frame dependency.

> **Repository address transition (planned):** The released project still uses `snowmanwa/CatCursor-Windows-rust`; no rename has happened. We plan to publish the dual-address v1.3.0 bridge at the current location and verify upgrading before renaming **the same repository** to `snowmanwa/ChasePaw`. Upgrade to the bridge before the rename; if an older updater cannot update afterwards, use the redirected release page to download manually. The new address may return 404 until the actual rename. [Migration and compatibility notes](docs/REPOSITORY-MIGRATION-v1.3.md#english)

## Downloads

| Package | Windows x64 | Native Windows ARM64 |
|---|---|---|
| Standalone EXE | [Download](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.2.0/ChasePaw-v1.2.0-Windows-x64.exe) | [Download](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.2.0/ChasePaw-v1.2.0-Windows-arm64.exe) |
| Portable ZIP | [Download](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.2.0/ChasePaw-v1.2.0-Windows-x64.zip) | [Download](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.2.0/ChasePaw-v1.2.0-Windows-arm64.zip) |
| Per-user Setup | [Download](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.2.0/ChasePaw-v1.2.0-Windows-x64-Setup.exe) | [Download](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.2.0/ChasePaw-v1.2.0-Windows-arm64-Setup.exe) |

[Release](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v1.2.0) · [Full release and validation notes](docs/RELEASE-v1.2.0.md#english) · [SHA-256 checksums](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.2.0/SHA256SUMS.txt) · [Build manifest](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.2.0/build-manifest.json)

## What's new: optional 17-role cat-themed cursors

Select System cursor mode, then enable **Use ChasePaw cursor theme** and confirm. The theme is off by default. The original laser, system and system-plus-dot modes remain unchanged.

- 17 original vector cursor roles, with native eight-frame ANI files for Busy and Background and static CUR for the other roles. Shapes and hotspots retain the role's meaning.
- Explicit confirmation, durable backup of the current user's cursor scheme values/types/paths, all-or-nothing role installation and one-click recovery. The recovery guard and restart logic protect abnormal exits; external scheme changes require an explicit conflict choice.
- An EXE-only update of an old Setup installation does not upgrade its uninstaller, so the theme safely refuses to activate. Use the new Setup to upgrade the installed version, or run the standalone EXE separately. The new uninstaller restores first and stops if restoration fails.
- Existing enhanced interactions, all 15 pets, original artwork/animation, cache identities, 16 MiB hot-cache budget, updater compatibility and configuration remain intact.

## Validation and measurements

Native x64 and ARM64 each passed 41 focused tests. The final cursor art completed 119 static size/role samples and 112 explicit native ANI frames per architecture with zero hotspot discrepancy. Resource cycles showed no continuing handle growth. Hosted x64 testing covered real opt-in, cancellation, theme changes, abnormal exit/restart, scheme conflicts, and restoration before uninstall. Some engineering performance targets remain unmet, and physical DPI clicks, actual timed animation, and ARM64 desktop use still need confirmation. See [full evidence and limitations](docs/RELEASE-v1.2.0.md#english).

Exact release source [03a6c1a1](https://github.com/snowmanwa/CatCursor-Windows-rust/commit/03a6c1a18567dbccf0d5d7912cbab8e0213891b4) · [native validation](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53160658688) · [final exact package and legacy updater verification](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53164356207). The release tag points to the tested executable source; later main documentation changes do not rebuild the package.

## Pets

![Fifteen native rendered animals](docs/v09-15-native-pets.png)

Black Cat, Orange Cat, Calico Cat, Golden Shaded Cat, Panda Cat, Maodie, Brown Dog, Pug, Dachshund, Golden Retriever, Golden Hamster, Gray Rabbit, Silver Shaded Cat, Devon Rex Calico and Blue-Gray British Longhair.

## Settings interface

Existing native settings screenshots show the retained light and dark visual design; v1.2.0 adds the optional cursor theme and recovery button; these are retained historical screenshots, not screenshots of the new feature.

![Light settings](docs/v094-settings-light.png)
![Dark settings](docs/v094-settings-dark.png)

## Compatibility and use

- Legacy `CatCursor-Rust` EXE aliases are byte-identical to the corresponding ChasePaw EXEs. Download the native ARM64 version where applicable; existing emulated x64 installs do not automatically change architecture.
- Per-user Setup preserves preferences and caches on uninstall. To roll back, exit and disable startup, uninstall the newer Setup, and use an older matching-architecture portable version from the [release history](https://github.com/snowmanwa/CatCursor-Windows-rust/releases). Do not force a downgrade into the installation directory.
- Binaries are unsigned; verify the official SHA-256 checksums. The existing updater channel and repository URL remain unchanged.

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
