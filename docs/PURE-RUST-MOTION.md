# Pure Rust 0.2 motion and host implementation

The original 0.1 release remains available separately. This experimental source has no C++ bridge declarations or calls in `src/`, and does not compile the upstream native project. It uses Rust for procedural sprite drawing, motion, Win32 layered-window presentation, cache, audio, and native cursor creation. Windows operating-system APIs and resource compilation remain ordinary platform dependencies.

## Preserved behavior (implementation, not a Windows-device acceptance claim)

- The upstream animation identity packing and nominal timings: 12 coat indices, 18 clip IDs, 1698 generated frame identities per animal/scale including mirrored yarn frames.
- Follow motion uses the former speed thresholds, angle interpolation, elliptical target spacing, monitor bounds, and 3-pass actual sprite silhouette clearance. The noninteractive pet clears the logical 12 px pointer circle and 44 px title-bar strip, scaled to monitor DPI.
- 1.1 s sit, 2.3 s lie-down, 4.4 s sleep transition, 3.6 s breathing cycle, then a static sleeping frame with no animation timer. Wake starts on subsequent actual pointer movement. Inactivity in the Windows host releases cached GDI images and memory frames.
- Left/right/middle button paw actions, wheel/precision-touchpad roll, and the actual direction-reversal gesture detector. Hard shake uses 2.2 s `SpinFall`; controlled soft shake uses 2.6 s `Purr360` and permitted loop sound. Voice/loop sound is suppressed while muted or when endpoint state is unavailable.
- Dragging uses Stretch, actual ball offset (20.4 radius and 15.75-height anchor geometry), mirrored tail direction deadband, velocity damping and 0.9 s release/fade. Real separate cat/yarn DIBs update the layered windows with original opacity semantics.
- Original operational shell: typed settings, unique message IDs, input registered only in normal active mode, system pointer default, original rasterized laser shapes, guarded opt-in system cursor substitution, tray lifecycle, session/display/power recovery, and isolated preferences/startup/cache.

## Intentional difference

The 0.2 sprite renderer is a new procedural tiny-skia vector implementation. It retains recognizable species, color patterns, crop offsets, animation categories and motion behavior, but it is **not** a faithful port of the upstream SDF/morphology renderer and has no claim to its pixel-level golden-frame equivalence. Rendering uses actual alpha-masked vector pixels, not reused upstream prerecorded bitmaps. The 0.1 build retains the original C++ renderer and remains the fallback if the user prefers that visual design.

## Check scope

Pure tests exercise pointer gesture trajectories, real rendered motion frames/pose IDs, sleep/wake, drag/release, negative virtual monitor coordinates and DPI-scaled actual opaque-pixel clearances. Windows cross-compilation and PE/source inspection are distinct from Windows runtime acceptance. Native audio playback, driver-specific touchpads, multi-monitor DPI notifications, guard crash behavior, and CPU/GPU/latency must still be verified on a real Windows machine.
