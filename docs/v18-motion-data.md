# v1.8 rest / gait numeric source port

> Historical provenance. The original validation scripts and evidence can be consulted at the [pinned development archive](https://github.com/snowmanwa/CatCursor-Windows-rust/tree/4711dff977111a40b1cafa355cd7961e97c2d985); some historical commands are intentionally not present in the current production tree.

Upstream baseline **libook/CatCursor-Windows `bd5ee05331306d9ee756cff795179d7a9453f1e2`** (MIT), includes v1.8 and all stop-step, placement, and pose-level blend follow-up fixes. Fork baseline v0.6.0 `8789710dbbe96c5ad016dc2a887f2c1e4978b9cd`. This branch is limited to new clip channels/metadata and vector drawing entrypoints. Other branches own exact new species geometry and app state/settings/cache.

## Generator and numeric representation

The original [export_rest_clips.cjs](https://github.com/libook/CatCursor-Windows/blob/bd5ee05331306d9ee756cff795179d7a9453f1e2/tools/rig/export_rest_clips.cjs) exports pose channels from original fork JS sources; [rest_clips_gen.h](https://github.com/libook/CatCursor-Windows/blob/bd5ee05331306d9ee756cff795179d7a9453f1e2/src/rig/rest_clips_gen.h) contains 6,787 poses, 3,051 13-point tail arrays, and per-clip metadata. Attribution to upstream libook and ICLiuLi/CatCursor4Win (MIT) for rest/new breed work. We translate that exact output into immutable compiled Rust data, preserving the upstream C++ float storage and widening to f64 only as it does at geometry generation time. This is neither captured pixels nor frame replay; the original skeleton solver, contour generation, color hooks, and DrawSink run for every requested vector frame.

From a verified upstream checkout at the pinned commit:
```sh
npm ci --prefix /path/to/CatCursor-Windows/tools
node /path/to/CatCursor-Windows/tools/rig/export_rest_clips.cjs --check
python3 tools/port_rest_data.py /path/to/CatCursor-Windows/src/rig/rest_clips_gen.h
python3 tools/port_rest_data.py /path/to/CatCursor-Windows/src/rig/rest_clips_gen.h --check
rustc --edition=2021 --test src/clip_index.rs -o /tmp/v18-clip-index-tests
/tmp/v18-clip-index-tests
```
The runtime doesn't require npm, Node, Python, a network, or source headers. Twenty little-endian static data files split by 512 rows permit reviewed regeneration and independent byte comparison. 2,008,952 bytes (73 IEEE binary32 fields + 1 signed i32 per pose), 475,956 bytes (39 binary32 components per tail array); on demand access copies only current frame into numeric fields, so no heap copy of the whole data set. Actual RSS/working set impact and full parity remain independent QA obligations.

The checked-in upstream header has 2,972 noninteger numeric literals in its declared `int tail` initializers, e.g. 78.02564102564102. The conversion deliberately truncates toward zero like conversion to C++ int, preserving source semantics: 3,051 nonnegative indices, 3,736 absent (-1), nonnegative range 0–78 even though 3,051 arrays exist. Do not reset/round/interpolate these indices to "correct" apparent upstream exporter behavior; the acceptance target is the pinned native reference. If strict MSVC rejects the original list-initialization narrowing, independent C++ QA can explicitly cast those same literals to int and log the count as a build normalization; geometry/pixel algorithm must remain unchanged.

## Runtime API and exact enumeration

- `Clip::from_kind`, `Clip::meta_for(coat)`, 68 clip contracts. Legacy IDs and metadata are unchanged for the original 18 clips. NK IDs 18–67 use per-breed source lists; rest unsupported for old breeds other than black/orange. Stable gait classification uses exact contract table from upstream `animation_contract.h`.
- `frame_ids` follows original SpriteSupply order: existing cat animation IDs; eligible coat-specific rest clips; shared rest/gait/push motions; interleaved shared ball/flip IDs. 5,192 IDs each for black/orange, 5,554 silver, 5,531 Devon, 5,520 longhair, 1,698 for every other skin.
- `LiveRig::commands` routes NK frames through source data + same native solver; draws board, elevation, temporary tail override and orange front-separation, folded leg, sit question mark in exact order from upstream `graphics.h`.
- `LiveRig::gait_pose` extracts the 70-channel raw pose; refuses NK frames with any board/height/fold/tail override; `advance_gait_pose` implements shortest root yaw per `std::remainder`; `smoothed_command_buffer` and `RenderSession::render_smoothed_gait` generate a single intermediate skeleton with original renderer, never crossfade old pixels and never write persistent baked entries. Runtime caller owns transition serial/presentation and actual stable-envelope placement.

## Boundary

Generated data conversion/metadata tests are not a proof of command SHA-256 or BGRA/crop equality. New animal hook fields (`frontSeparation`, `adjustTail`) and 15 skins must be merged from skin branch before the full production compile. No changes to main, no release. Native Windows independent parity, new dynamic animations and application placement, cache lifecycle, theme/DPI and memory acceptance are tracked separately.
