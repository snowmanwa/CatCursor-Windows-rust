# Hamster/rabbit exact Rust hook ports

Direct field-by-field / expression-by-expression Rust translation of the original MIT upstream `Windows/native/rig/small_exact.h` (SHA256 08329072ba3350ea9e2c4d77f9ee1524c82ee56df15ecb607199e38bcf6500f2). This is a manual typed port checked against the actual C++ AST and full binary oracle; no conversion generator produces this source and no C++/JS executes in the application. The frozen runtime `small_exact.rs` SHA256 is b1e7db00c777d08c4858e9b4ec03c3160fc3f471cfb71995aebfba5d766e7e97.

## Source coverage

- Original `cc::sm` vector values, ellipsoid basis, cap/rim paths, 64-sample profiles and smoothing, silhouette capsules, projected head lump, depth-masked decal, rabbit cheek points, ear chain and rabbit profile all translated. Unused `ev`, `vecFrom3`, `SmallLeg` have no runtime behavior and are not reproduced as redundant helper aliases; exact vector operations are present.
- Hamster: family/mask 61, exact pose changes, cheek and nose channels, head/skull lumps, ear geometry, original fur/paw ordering and depths, belly and face clipping profiles, cheeks, inner ear, toe/mouth and nose decals. C++ `std::function` captures refactored into value-only leg records and draw calls taking an explicit mutable sink, retaining original invocation and ordering.
- Rabbit: family/mask 125, exact pose, skull and both long-ear chains, additional hind-foot lumps, belly/limb/head/rabbit ears/ear fill and clipping, tail, animated nose. Original mutable `lastFold` write in skull before SDF ears is preserved with thread-local cell rather than unsafe shared mutable global. The preceding skeleton ear query may still use preceding-frame fold, exactly as original source call order.
- Replaced only source-level C++ virtual/closure plumbing with Rust trait, record and safe value semantics. All draw commands, path ordering, colors, masks and math retained.

## Full source oracle

Independent C++ source-only test `small_ref.cpp` invokes original hooks and actual original `solveSkeleton` and `YA` to produce its true geometry and occlusion fields. For each animal and actual original runtime frame, it serializes skeleton and the exact occupied SDF ellipsoid coefficients for `hq`. Independent Rust test `small_ref.rs` receives those fixture fields so the comparison isolates this species layer from separate skeleton/SDF ports. It uses the actual Rust pose port, real generated skin structs, real shared Rust engine and real DrawSink; it independently computes the pose/shape hooks and complete custom paint/face command buffers from the fixture and compares all bytes to original C++.

| Coverage | Cases |
|---|---:|
| Hamster low/high | 1,634 + 1,634 |
| Rabbit low/high | 1,634 + 1,634 |
| Total | 6,536 |

| Stage | f64 values | Byte differences |
|---|---:|---:|
| 85-channel hooked pose, skull, ears, extra body lumps | 1,470,600 | 0 |
| Custom paint command stream + alpha state | 5,966,378 | 0 |
| Custom face/decal command stream + alpha state | 234,086 | 0 |
| **Total (19,608 records)** | **7,671,064** | **0** |

Nonfinite values 0. Original/Rust output bytes: 61,446,944 each. Both SHA256 f6ffb446702c242aa27c721387b63dc30f295da806abf6b36fb32baed91b63da. Fixture material 58,719,424 bytes, SHA256 a06d6572e8d431fa3020d2f35901482c053c846c8afbeacc80aab08cb5695854. Real all frame/direction counts from original clip indices. See `small_comparison.log`. Reproduce with `./small_run.sh` via the local test toolchain or verify stored results with `python3 small_verify.py`.

No claims on whole-engine command stream or Windows raster pixels yet: this isolates the complete two species hook layers at their original entry functions with true native input geometry. The downstream shared solver/SDF and renderer are separate tests.
