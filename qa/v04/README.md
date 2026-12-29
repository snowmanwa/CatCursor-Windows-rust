# v0.4 release qualification (Windows MSVC)

Run against a frozen candidate, never an installed user's real settings:

    ./run-v04.ps1 -Candidate C:/qa/CatCursor -OutDir C:/qa/v04-result -PinnedUpstream C:/qa/upstream-v1.6 -RunDpi -RunFullCache -RunBenchmark

PowerShell 7 / Windows x64 MSVC Rust toolchain. Use a new output directory.
The runner copies candidate source/build resources, records exact source
hashes, isolates LOCALAPPDATA, performs actual cargo tests and builds,
and retains logs/JSON/CSV. The test seam is appended only to a copy of
updates.rs inside the example-support directory. The original production
application source and source hashes are untouched. No normal application
startup, shared preference writes, cursor changes, Registry writes, browser
opening, or uncontrolled update HTTP calls. Only production benchmark modes
are started.

## Gates

| Gate | Evidence |
| --- | --- |
| Settings migration | Actual Settings parse/load/save, 24 rate/bake/quiet/update combinations, exact old file preservation, malformed/oversized read and write failure |
| Auto quiet | Negative-coordinate monitor geometry, 2px tolerance, own/shell/maximized/cloaked exclusion, manual pause/disable/own UI transitions; actual read-only host foreground/display-rate query |
| FPS | Actual pure rate cap (30/60/auto, 120 max, 60 fallback), missed-slot logic, actual Motion periods, production --benchmark/--benchmark-fps30/--benchmark-auto/--benchmark-idle subprocesses, min interval and sleep-zero |
| Sleep | Actual FrameCache + motion rendering, logical DPI jitter, slow wake, fast wake, upgrade/explicit interruption |
| Updates | Actual production worker/parser/cache with injected HTTP success/failure, exact HTTPS repo allowlist, malformed redirect, numerical version, 24h throttle, pending/quiet defer, disable, no duplicate after restart, cancellation race, failure retains metadata but no notice |
| Audio | Production unit test actual COM notification method + hidden HWND event dispatch, independent direction/mute and cooldown, 36 embedded WAV coverage; real XAudio2 device test opt-in separately |
| Prior rendering | Existing 180×3 exact MSVC command + crop + actual cache DPI matrix, all 12 skins; pinned 1.6 native original if selected |
| Cache | Existing real 1698-frame bake, migration, cancellation, warm/reopen, alpha/pixel comparison |

A skipped flag is NOT PASS. A failed step remains in final report; no
first-error-only green result. No invented FPS or physical device results.

## Physical-device checklist (NOT covered by offscreen CI)

1. Use a real Windows session with 100/125/150/175/200% displays, different
   refresh monitors, taskbar/autohide and fullscreen game/video; compare
   auto-quiet enter/leave, manual pause state, cursor restoration, no overlay
   or audio while quiet.
2. Scroll Windows volume controls and use hardware media/volume keys:
   directional animation/sound, mute/zero silence, unmute, rapid up/down,
   USB/Bluetooth output reconnect, missing device; never assert sound heard
   merely because a COM callback or zero-gain XAudio2 smoke test accepted a
   WAV buffer.
3. In a dedicated QA account/test environment only, enable updater and
   observe public this fork release metadata with actual network. No
   download/installation until explicitly chosen by user. Verify offline,
   timeout and stale response, and no popup during fullscreen/quiet. CI
   injected transport tests do not certify browser dialogs, TLS/network
   availability, or physical interactions.

The cloud workspace at authoring time had no Windows, no PowerShell and
no Rust compiler, so all scripts require the actual Windows CI run. Report
physical-device checklist separately as not run if no suitable device.
