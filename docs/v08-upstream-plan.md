# Rust v0.8 — v1.8.1 / v1.8.2 upstream delta

Production baseline Rust v0.7.0 `e541268fdf54e1cb465a3b70fe0598a01b3baf0a` (source tested `76ad130`); upstream reference pinned to `c85768424807b92f77076855cda4f920c4a88ca2`, actual v1.8.2 release. Old v1.8 exact SHA evidence is historical, not new baseline.

## Primary sources
- [v1.8.1 notes](https://github.com/libook/CatCursor-Windows/blob/c85768424807b92f77076855cda4f920c4a88ca2/docs/releases/v1.8.1.md)
- [v1.8.2 notes](https://github.com/libook/CatCursor-Windows/blob/c85768424807b92f77076855cda4f920c4a88ca2/docs/releases/v1.8.2.md)
- [ADR 0006: Software raster](https://github.com/libook/CatCursor-Windows/blob/c85768424807b92f77076855cda4f920c4a88ca2/docs/adr/0006-software-d2d-render-target.md)
- [ADR 0007: Parallel baking](https://github.com/libook/CatCursor-Windows/blob/c85768424807b92f77076855cda4f920c4a88ca2/docs/adr/0007-multithreaded-local-bake.md)

## Implementation boundary
- Use separate native D2D software contexts per worker. Dynamic atomic index, cap 6 while reserving logical core, worker cancellation and failure propagate, bounded ordered staging writer, join/flush/validate/atomic publish of complete cache pack. Same record encoding; new v8 namespace because v1.8.2 deterministic canvas and rabbit pose semantics can differ from v7 history. Preserve prior disk caches and renderer caches' 16 MiB hot budget. No approximation, no shared D2D object across threads.
- Move rabbit Ear.fold into pose, eliminate mutable history; existing Rust dog configuration and glyph constants already local/immutable. Reset canvas from scale on every frame. Final reference source takes precedence over early proposal.
- Preserve existing Rust cache release and lazy resources; verify settled animated sleep budget and wake recovery. Retain all original UI including Acrylic, settings and updater.
- Old C++ 1.8.1/legacy single-thread yields minor edge differences because persistent raster canvas varied by history; v0.8 acceptance targets independently generated **v1.8.2** command and pixels, not old command SHA. No approximate threshold substitution.
- User targets: classic 1,698 frame cold ≤8 s and five new cats 5,192–5,554 ≤27 s on comparable hardware, and lower or stable active CPU/FPS/hot private memory (≤25 MiB physical target). 1/2/4/6 workers with exact same sample, DPI and size, cancellation, rapid target switch, failure and restart, disk reuse, old cache isolation. Measure peak while parallel baking and post-bake steady separately. Actual physical Windows 11 vs Windows Server isolated results labeled distinctly.
- v0.7 main/release remains stable until maintainer approves candidate.
