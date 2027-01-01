# v1.8 animal skin port (pinned)
Upstream pin: libook/CatCursor-Windows bd5ee05331306d9ee756cff795179d7a9453f1e2.
Three added breeds (IDs 12–14) derive from ICLiuLi/CatCursor4Win, MIT, as credited upstream. Existing 0–11 IDs and species data retained. `src/new_cats.rs` is a direct f64 transcription of `src/rig/new_cats.h` (Git blob b32b8fd568327e25aff876c8a27d1fe239158c42): projected skeletons, analytic coat/rasterization, point-in-polygon ear lining, leg/tail occlusion, actual path strokes, proportional skeleton modification. No image assets, stored frame outputs or runtime C++/JS.

> Historical provenance. The original validation scripts and evidence can be consulted at the [pinned development archive](https://github.com/snowmanwa/CatCursor-Windows-rust/tree/4711dff977111a40b1cafa355cd7961e97c2d985); some historical commands are intentionally not present in the current production tree.

Registry generator: first 12 `makeSpec` definitions are byte-identical between 7b6ddb8 and bd5ee05. Upstream exporter generates `src/rig/animals_gen.h` (Git blob 326cb7b94f73c968dfe08442693039ce4ef44de8). `qa/v18/convert_coats.py` transforms that header's numeric assignments and appended rows into new Rust spec data from the v0.6 generated module, preserving original rows. It can be rerun using the pinned upstream header and the v0.6 `src/animals_gen.rs`. New spec fields, hook bits and radius/shape/paint stages follow the pinned rig engine.

Upstream draw-stream changed radial primitive to include its focal centre for all gradients. Old legacy 1.6 stream hashes remain historical; compare new command stream against pinned C++ independently. Pinned renderer adds a tail clipping section even for default tail paint hooks. Legacy replay format must not be mistaken for v1.8 live commands.

Motion layer integration: `RigEngine.frontSeparation` (f64, default 0) and `RigEngine.adjustTail` (Option<[Vec3;13]>, default None) allow the rest pose runner to provide its temporary geometry. Use fresh values per draw; no new state in old clips. The `Pose.devonTailRelaxed` field is local to the Devon hook, default 0 and not part of the old serialized 70 pose channels.

This branch is a component port, not a release or assertion of pixel parity. The full integration must include independently generated C++/Rust MSVC command and pixel comparisons, new rest cycle, settings card UI, runtime behavior and cache isolation.
