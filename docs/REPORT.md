# Pure Rust original animation pose port

Source: CatCursor-Windows original MIT native rig, `Windows/native/rig/pose_clips.h` (2,011 lines), pinned upstream snapshot used for CatCursor 0.3. This is a real-time f64 numerical port, not a sprite atlas, animation-frame lookup, or a C++ bridge. The Rust application does not load or call the C++ test oracle. The Rust implementation computes every requested time and direction; it caches only the source keyframe Hermite tangents/sequence constructions using thread-safe `LazyLock`. The original 70 flattened fields, 10 ear control fields, and 5 extra species channels are all represented exactly. All original 16 pet clips and 12 skins are included. The separate two yarn animations are drawing-only and have no animal Pose.

## Public API

- `Pose`: exact upstream nested structures and default values; public original channel names, f64. Copy/Clone/Default.
- `make_pose(key, t, yaw, style_coat: Option<&str>)`: direct equivalent of original `makePose`.
- `make_frame_pose(key, f, n, yaw, style_coat)`: source loop and endpoint rules for exact frame sampling. Valid runtime indices tested exhaustively; protective denominator guard for invalid caller values.
- `pose_for(key, animal, coat, t, yaw)`: convenience wrapper using retriever style for `animal == "golden"` (upstream skin family distinguishes canine_upstream).
- `rest_pose()`, `pose_to_array(&Pose)`, `array_to_pose(&[f64;70], &mut Pose)`, `pose_all_channels(&Pose)`.

## Verified differential result

Original C++ header compiled independently with g++17 -O2 -ffp-contract=off. Rust source compiled separately with rustc 1.101.0 -C opt-level=2 (no C++ object linked). Test uses actual runtime skin style names and direction rules from original graphics.h; frame count/loop metadata are source clip indices. Schema/order: coat then clip then direction then frame. Each case emits 85 little-endian IEEE-754 f64 values: original poseToArray order (70), left ear fold/g[0..2]/floor, right ear same, reaction/hamCheek/hamNose/rabTip/rabNose.

| Coverage | Pose count | Channel values | Byte differences |
|---|---:|---:|---:|
| Every original animal runtime frame ID (12×1,634) | 19,608 | 1,666,680 | 0 |
| Additional continuous t/yaw samples (12×16×17×101) | 329,664 | 28,021,440 | 0 |
| Total | 349,272 | 29,688,120 | 0 |

Both output files 237,504,960 bytes, SHA256 9d64b36488771adfb498c1d2c78c2c13be3bbc52b38b7ee301599027bb185eb0. Maximum numeric absolute difference 0; nonfinite 0. The original first 19,608 runtime samples include Loading, all original keyframes, full eight/sixteen directions where applicable, `yaw=-PI/4` for one-direction clips. Additional samples include negative and positive yaw and endpoints at t=0/1.

The translation tool `gen.py` consumes the source namespace clang AST. It preserves operation order, numeric casts and constants, defaults, nested conditional lvalue aliasing, C++ std min/max semantics, original sequence construction. A few structural Rust borrow fixes avoid temporary leg/ear copies. The frozen Rust port requires no AST tooling at runtime. `reference.cpp` is independent source-only QA, never a linked runtime component. `run.sh` reruns the comparison via the installed isolated toolchain; use `verify.py` on generated outputs to check exact equality without large memory allocation.

This result stops at native original `makeFramePose`. Further species geometry hooks, skeleton/SDF, draw commands, native Direct2D/GDI rasterization and actual Windows integration are separate validation layers. Linux f64 math equality does not alone prove Windows raster pixels; no claim of real Windows run is made by this test.
