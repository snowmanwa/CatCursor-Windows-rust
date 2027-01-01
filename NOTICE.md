# Notices and attribution / 署名与许可证

ChasePaw (formerly CatCursor Rust) is an independent native Rust port of [libook/CatCursor-Windows](https://github.com/libook/CatCursor-Windows), licensed under MIT. The v0.9 development branch follows upstream Windows v1.9.0 and the official cross-stack asset specification v1.0; see [integration notes](docs/V09-INTEGRATION.md) for locked source revisions. It does not represent an official upstream Windows build.

- Original CatCursor and Windows implementation: [SpaceX-Vision/CatCursor](https://github.com/SpaceX-Vision/CatCursor), [libook/CatCursor-Windows](https://github.com/libook/CatCursor-Windows), and their contributors (MIT).
- Three new cats, rest cycle, four ball-pushing gaits and close-follow work: [ICLiuLi/Meowse](https://github.com/ICLiuLi/Meowse) (formerly CatCursor4Win) (MIT).
- v1.4 design references: [ICLiuLi/Meowse](https://github.com/ICLiuLi/Meowse) (MIT; demand-driven caching, bitmap reuse, scheduling and multi-display) and [Nemo-TuTu/CatCursor-Native](https://github.com/Nemo-TuTu/CatCursor-Native) (MIT; text/context-aware interactions, dragging, pause hotkey and visual lure concepts). Native ChasePaw implementations do not add third-party executables or external imagery.
- Retriever model and embedded animal sound effects are inherited from the upstream v1.3.0 MIT project; existing asset attribution is preserved.
- The official `.ccpack` and the canonical spec, tools and conformance fixtures are derived from upstream assets and retain their MIT attribution. Only the validated production pack is embedded in the production executable. Research fixtures and reference golden images are not release payloads.
- Dependency licenses are recorded in `licenses/`; Rust source, build instructions and Cargo dependency lock remain in the repository. Tiny-skia continues to support existing PNG/cache operations, not replace the native Direct2D production renderer.

No new proprietary art, sound or runtime dependency is introduced. The MIT license text is included with distributions.
