# CatCursor Rust for Windows

An experimental single-executable Windows native port. Rust owns the Win32 application, message pump, input, settings, tray and cursor lifecycle; the original C++ animation, Direct2D/WIC and audio engine is statically linked. This is **not an all-Rust implementation** yet.

[Chinese README](README.md) · [v0.1.0 preview download](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.1.0/CatCursor-Rust-v0.1.0-Windows-x64.zip) · [SHA-256](releases/v0.1.0/checksums.txt)

Close the upstream CatCursor before launching the new executable. The default is the unchanged system pointer, with isolated preferences and cache. Autostart and laser mode are explicit opt-ins; this preview does not check for updates. The executable is unsigned.

Linux cross-compilation produced an actual x64 Windows GUI executable; 9/9 platform-independent tests passed, Windows test executable linked and all 36 WAV resources matched the originals. Real Windows GUI, touchpad, mixed-DPI, system cursor restoration and performance are not yet verified. See [implementation notes](docs/IMPLEMENTATION.md).

The complete pinned [upstream source](upstream/) is retained under [MIT](LICENSE). Upstream: [libook/CatCursor-Windows](https://github.com/libook/CatCursor-Windows), commit [96d3ba0](https://github.com/libook/CatCursor-Windows/commit/96d3ba0cdf69181f7e100f278c1098d9a8d170eb).
