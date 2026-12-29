CatCursor Rust v0.4.0 public preview
==================================

Windows x64 portable build. Extract into a separate folder, close other CatCursor instances, and run CatCursorRust.exe. No installation, no changes to security settings required.

Based on CatCursor-Windows upstream v1.6.0 via:
https://github.com/libook/CatCursor-Windows/releases/tag/v1.6.0
Rust repository:
https://github.com/snowmanwa/CatCursor-Windows-rust

This version includes the native Win11-style settings window with twelve actual animal previews and system light/dark themes, fullscreen/game auto-quiet, monitor-aware automatic refresh (max 120 Hz) / 60 FPS / 30 FPS, sleep/wake changes, volume-directed voices, and an opt-out automatic release notification for this Rust repository. It never downloads or installs updates automatically. The updater ignores draft/prereleases.

The production build is released only after software QA. Physical Win11 mixed monitors, real endpoint audio, and exclusive fullscreen behavior require real-device confirmation. Gray rabbit's original predecessor-dependent ear-fold behavior remains a known cache limitation; v0.3 previews did not claim arbitrary-history equivalence. Disable local baking for rabbit if noticed.

MIT, original licenses and authors retained.
