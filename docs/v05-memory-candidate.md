# v0.5 memory optimization candidate (not released)

Target: <=50 MiB private bytes for the complete app, ideally single digits at rest. Do not trim working sets or claim freed committed memory based on working-set changes. Current physical PC v0.4 mean private 174.6 MB; the first comparison runs both versions on one Windows Server 2025 runner, not the user's PC.

- Count raster capacity and collision-outline capacity in a bounded 2 MiB / 72-entry retained frame cache.
- Free the cache table, Direct2D surface, native layers and brushes at sleep/pause/size/skin change and after baking; preserve the numerical rig state.
- Limit retained Direct2D solid brushes to 256.
- Keep volume-event listeners; allocate the XAudio2 mixer only for an audible event and release idle voices/engine after sample duration plus eight seconds. Pause/mute/disable releases audio immediately. Physical first-sound behavior requires recheck.
- No visual simplification, changes to f64 pose equations, forced working set trims, or removal of the crash-recovery guard.
- Test actual published v0.4 binary and current candidate on the same disposable Windows runner. Compare active, sleep, baked and normal process memory; record CPU, handles, thread and frame pacing; new result not yet a release or physical certification.
