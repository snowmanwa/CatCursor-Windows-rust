# CatCursor Rust 0.1 — implementation scope and validation

## Provenance

Untouched upstream checkout: `libook/CatCursor-Windows`, commit `96d3ba0cdf69181f7e100f278c1098d9a8d170eb` (v1.5.0 source). The original MIT notice and artwork/audio provenance remain with the source distribution. This is a separate experimental fork and has no published update source; no update request is sent.

## Runtime architecture

`src/main.rs` → `app::entry()` → single-instance check + COM initialization → `Host` + `Pet` + `Scheduler` → Rust message pump and actual application state. A system tray and three transparent layered windows are created by Rust, not by a separate C++ process. Rust owns pause/resume, actual mouse/touchpad input state, drag and release actions, settings, system-pointer/laser-dot/laser modes, start-at-login registry (only on explicit action), and elevated relaunch (only on explicit action).

The C++ bridge is a **static in-process** dependency, not a sidecar executable or a launcher. It preserves the original exact Pet animation/render/gesture path and SpriteSupply/Direct2D/WIC/rig/audio data, keeping its original 12 species, animation clips, opacity, placement/yarn-ball behavior and native rendering. Bridge calls return explicit result codes, cannot unwind C++ exceptions through Rust, and hold opaque thread-confined handles. The separate background cache worker belongs to this engine, and the Rust runtime requests/polls state without a C++ App/main pump.

- `src/host.rs`: Win32 WndProc and ephemeral input extraction; the WndProc queues typed events without borrowing an App object across dispatch.
- `src/input.rs`, `src/pump.rs`: input decoding and scheduler. WM_APP +1..+8 are centrally unique. Volume callbacks deliberately use +5/+6/+7, no longer sharing bake or update IDs. Normal idle waits are timer-free apart from the ordinary one-second fallback probe.
- `src/config.rs`, `src/settings_ui.rs`: typed settings and native resource dialog. Fresh/imported settings default to actual system cursor, not a globally substituted cursor. Legacy settings are read-only; writes target `%LOCALAPPDATA%\CatCursorRust\preferences.txt`; cache/log are separately rooted as well.
- `src/cursor.rs`: Rust owns actual `SetSystemCursor` and `SPI_SETCURSORS`, generates original cursor geometry through the bridge, and uses a ready-handshake guard that receives precisely three inherited handles. It prevents a new fork instance replacing cursors while previous crash recovery is still running. Normal and benchmark mode share `Local\CatCursor.Windows` (same as upstream) to avoid cache races and competing global cursor replacements.
- `native/`: only the required C++ engine bridge and clearly labeled upstream-derived source. No upstream `App` or `wWinMain` in the linked engine.

## Safe testing

The native Windows program was cross-compiled, not launched on the Linux build computer. The Linux test suite checks platform-independent configuration, input, scrolling and unique dispatch IDs. Actual Windows cursor installation and restoration, device-specific Precision Touchpad reports, Direct2D visual playback, and FPS/CPU/memory remain Windows-device QA requirements.

Run Windows benchmarks only after closing any CatCursor and in a writable directory:

```
CatCursorRust.exe --benchmark
CatCursorRust.exe --benchmark-baked
CatCursorRust.exe --benchmark-idle
```

These paths use simulated cursor coordinates, do not register raw input or a live volume monitor, do not launch cursor recovery, do not change the system pointer, do not read/write preferences, do not change startup settings, and do not contact an update source. The C++ engine can initialize its independent local frame-cache directory. A baked benchmark is not representative until its report shows `baked_state 2` (ready). The report records observed frame intervals/FPS, percentiles, and idle-window frame count. The guard is omitted from benchmark timing, so comparisons to upstream process totals must disclose that difference.

Recommended actual-device checklist: three pointer modes, all 12 animals and size/opacity settings, left/right/middle click, both scroll directions and precision touchpad, drag/drop, mouse-shake, audio/mute and output-device changes, lock/unlock/wake, tray restart, DPI and dual-monitor coordinates, pause/resume, graceful exit, recovery after forcibly ending main process, startup opt-in, and cancellation/restart of local baking. Never claim these pass before performing them on real Windows. If system cursors remain altered after both processes are killed, explicitly run `CatCursorRust.exe --restore` or reapply the Windows mouse pointer scheme.
