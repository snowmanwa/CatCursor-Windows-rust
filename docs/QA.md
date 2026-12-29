# Original species hooks: pure Rust port and regression evidence

Upstream: libook/CatCursor-Windows commit `96d3ba0cdf69181f7e100f278c1098d9a8d170eb`, MIT. The original generator's `animals_gen.h` and `rig_engine.h` are the authority for all numeric data. No substitute drawings, sprite atlases, pre-rendered files, or C++ runtime are used by these modules.

## Implemented modules
- `generate_species.py` -> `animals_gen.rs`, `animals_gen-manifest.json`: source parser, 12 skins, 59 default declarations, all 678 source assignments, source hashes. 71 flattened scalar/spec fields and 9 metadata fields per skin. Original C++ `ccgen::allSkins()` and Rust `all_skins()` serialized streams exactly equal: 6,522 bytes, SHA256 `7e3cc5b6cd8c05202b18eeb7ef797cec0da259b06846cc1a6b8b6e00fe5446d3`. Reproduce using `validate_animals_data.py`.
- `species_hooks.rs`: Calico/Golden exact paint, including 3D coat tests, depth-guided raster, gradient and face-sample highlights.
- `panda_hooks.rs`: panda/maodie exact ears, skull, depth/raster coat, decals, eyes, reaction and mouth. Original f32 depth buffers and ARGB coat, 6 edge-fill passes.
- `dog_exact.rs`: canine pose, ear integration (20 steps, 14 smoothing iterations, 17/8 high/low ellipsoids), skull/jaw/tongue, 24-direction contour support, projected paint, occlusion, socks, tail and face markings. Original C++ erases a vector inside a captured-end range loop. This has undefined behavior in C++. Rust explicitly models the release reference's initialized backing slots and live length, avoiding invalid iterators while matching the observed order and duplicate contour paths. Do not generalize the C++ UB across unknown compilers. All six original detected canine discrepancies were fixed; regression recorded in `dog_compat.log`.
- `animal_hooks.rs`: strict registry for all 12 original skins, including independently completed retriever/hamster/rabbit modules; validates full required masks and exact family strings, unknown or incomplete registry fails closed.

## Actual tests
`species_probe_all --nocapture`: 9 passed; 48 real dynamic draw cases (12 skins × four poses, low/high scales), including registry, data, geometry and command/image sanity. No empty or non-finite draw streams. `test_all.log`.

`compare_species_full.py --full`: 672/672 Python-decoded original source C++ and Rust command comparisons for species indices 2–8, all 16 existing animal clips × first/middle/final frames, with valid varied directions, at size scales 0.39 and 1.0 (both normal/low internal render branch). 96/96 per skin. All opcodes, discrete arguments, colors and image dimensions agree. 658/672 raw f64 streams exactly equal; 14/672 floating-point roundoff only, max abs 2.13162820728e-14. Re-running every nonzero case confirms all values identical when converted to float32, as Direct2D consumes. All 142,860,136 embedded image pixel words exactly equal, not just a visual approximation. See `species_compare_full.json/log`, `species_compare_summary.json/log`, `summarize_species.py`.

Independent draw agent regression adds 233/233 cases (112 real high internal render branch at scale 2.5, all 16 clips across the seven species, plus 121 canine regressions). 229 raw perfect, other 4 f64 rounding ≤7.11e-15, float32 exact, 24,090,445 embedded coat pixel words identical. Other agents separately verified retriever and small species + base skeleton. See integrated QA reports for their detailed evidence.

## Boundary
These are actual runtime geometry and command comparisons, not Windows final compositor pixel/FPS or hardware mouse input tests. Final Direct2D Windows raster and whole-app validation are the integrator's responsibility. No real pointer was changed by these tests.
