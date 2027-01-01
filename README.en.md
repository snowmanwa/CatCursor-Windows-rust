# ChasePaw · Windows v1.1.0

[中文 / Chinese README](README.md)

ChasePaw (formerly CatCursor Rust) is an independent lightweight native Windows desktop pet built in Rust + Win32 + Direct2D. It supports 15 live-generated animals, with no Electron, WebView2 or prerecorded animation-frame dependency.

## Downloads

| Package | Windows x64 | Native Windows ARM64 |
|---|---|---|
| Standalone EXE | [Download](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.1.0/ChasePaw-v1.1.0-Windows-x64.exe) | [Download](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.1.0/ChasePaw-v1.1.0-Windows-arm64.exe) |
| Portable ZIP | [Download](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.1.0/ChasePaw-v1.1.0-Windows-x64.zip) | [Download](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.1.0/ChasePaw-v1.1.0-Windows-arm64.zip) |
| Per-user Setup | [Download](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.1.0/ChasePaw-v1.1.0-Windows-x64-Setup.exe) | [Download](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.1.0/ChasePaw-v1.1.0-Windows-arm64-Setup.exe) |

[Release](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v1.1.0) · [Full release and validation notes](docs/RELEASE-v1.1.0.md#english) · [SHA-256 checksums](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.1.0/SHA256SUMS.txt) · [Build manifest](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.1.0/build-manifest.json)

## What's new: optional Enhanced interactions

Choose **Enhanced interactions (experimental)** in Settings → Preferences and select Apply. It is off by default; existing preferences and the classic interaction mode remain compatible.

- Short primary taps act on release. A qualifying double-tap uses the existing double-paw action, while a hold or sufficient movement starts the existing yarn/grab interaction. Windows swapped primary buttons and missing releases are handled.
- After three to five valid, same-direction circles, the pet uses its existing spin/fall animation at a fixed physical anchor, then rejoins normal following smoothly.
- Near display edges, enhanced placement seeks a visible position while preserving pointer clearance. Ordinary classic interior placement is unchanged.
- Sustained recognition of the standard Windows I-beam dims presentation to approximately 32% of the user's selected alpha, then restores it when the pointer role changes. No typed text is read. Oversized static sleep frames retain their original alpha before their DIB is released; dimming resumes with a drawable frame.
- The same 15 animals, animation assets, cache identities, 16 MiB hot-cache budget, installation identity and updater path are retained.

## Validation and measurements

The exact v1.1.0 source [36855635](https://github.com/snowmanwa/CatCursor-Windows-rust/commit/36855635bcf6e6b7f01f72284f3665f3058bf215) passed 237 native tests on each of x64 and ARM64. All 10,800 classic-motion comparison ticks across the 15 animals matched the v1.0.1 oracle; 880 native layered-window crop, visible BGRA and presentation-parameter samples matched per architecture. [Native proof](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53146628966).

The final same-machine hosted x64 warm-cache normal-mode private-memory means were 23.27 MiB (v1.0.1), 23.38 MiB (v1.1.0 classic) and 23.34 MiB (v1.1.0 enhanced). Memory, wake latency and the position-presentation proxy passed the test gates; some CPU and controlled FPS gates remained unmet. [Actual package, performance and installer evidence](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53147374069), [all values and limitations](docs/RELEASE-v1.1.0.md#english).

Hosted-native tests are not physical-device validation. ARM64 foreground desktop compositing and normal/laser-mode visibility and restoration were unavailable in the hosted environment, including the official predecessor comparison. Real physical input, mixed-monitor DPI behavior and end-to-end normal-user public auto-update handoff require physical acceptance. No general speedup claim is made.

The release tag pins the exact tested product source. The later main-branch README and release-note changes are documentation only; they do not change the executable source or manifest.

## Pets

![Fifteen native rendered animals](docs/v09-15-native-pets.png)

Black Cat, Orange Cat, Calico Cat, Golden Shaded Cat, Panda Cat, Maodie, Brown Dog, Pug, Dachshund, Golden Retriever, Golden Hamster, Gray Rabbit, Silver Shaded Cat, Devon Rex Calico and Blue-Gray British Longhair.

## Settings interface

Existing native settings screenshots show the retained light and dark visual design; the v1.1.0 executable adds the new preference toggle.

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
