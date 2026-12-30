# v0.5.0 release verification

- Frozen release source: `5bfb37529d17c18f1207d2a90b2aa9132a1d48ca` (E candidate plus version metadata, documentation and QA only).
- [Windows CI run 52670650766](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52670650766), production job 163000872212: 75 unit tests, real 599 frames / 59.8973 FPS benchmark, native 1698 black-cat cache and all four 379-case original command/pixel shards passed. This is cloud CI. The [physical report](v05-real-pc-performance.md) was recorded against pre-version-bump E, not the rebuilt binary.
- EXE 5,212,160 bytes; SHA-256 `52c5a356bc5624cbc8172a3225c5e12f8ce7747702667096b5cfe4df6f9789dc`.
- ZIP 3,040,585 bytes; SHA-256 `cda43203be91987e610b7ea11b681d99aecddd7744529bc110e81b22fc7f1a63`.
- ZIP contains the identical tested EXE; the publishing workflow revalidates the exact artifact and publicly downloads both files back for SHA comparison. No F/G1 experiments included.
