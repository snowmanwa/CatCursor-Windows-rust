# CatCursor — Pure Rust v0.2.0 Preview

[Download the Windows x64 portable preview](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.2.0) · [中文](README.md)

![Actual Rust-generated preview of all 12 pets](docs/pure-render-preview.png)

A native Rust + Win32 port of [libook/CatCursor-Windows](https://github.com/libook/CatCursor-Windows). All active application code is Rust: native tray, layered windows, mouse and touchpad input, animation, vector rendering, cursor art, audio and frame caching. No C++ bridge or JavaScript runtime. The earlier hybrid implementation remains available at [v0.1.0](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.1.0).

Exit any running CatCursor first, extract the ZIP, then launch CatCursorRust.exe on Windows 10 2004+ or Windows 11 x64. The preview is unsigned. Verify its checksum. Settings are stored separately under %LOCALAPPDATA%\CatCursorPure. The system cursor is the default; autostart and laser replacement are opt-in. Use CatCursorRust.exe --restore if the system cursor needs restoration. No network update checks.

## Validation

- 32/32 host tests passed; all 20,376 animation frames rendered successfully.
- 1,308 extra DPI/pose samples passed.
- Actual 1,698-frame cold cache bake; 155 sampled frames matched the live Rust renderer.
- 70 cursor shape/size combinations matched the original geometry byte-for-byte.
- All 36 original WAV resources preserved byte-for-byte.
- Windows x64 release was cross-compiled. Actual Windows GUI, hardware touchpad and audio tests have not been performed.

The new renderer is a close-style procedural reconstruction, **not pixel-identical to the original SDF rig**. The image above was produced by this version's Rust renderer, not the upstream application.

## Build

`cargo test --release --locked`. For a verified cross-build, install Rust 1.101.0 and LLVM-MinGW 20261215 with the x86_64-pc-windows-gnu target, set LLVM_MINGW and run `./build-cross.sh`. Windows MSVC build instructions are in build-windows.ps1 (not tested on physical Windows).

MIT; upstream pinned at 96d3ba0cdf69181f7e100f278c1098d9a8d170eb. See LICENSE, licenses/, and docs/qa/.

