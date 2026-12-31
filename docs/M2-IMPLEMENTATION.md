# Rust M2 spec-v1.0 research branch

**Research only.** This branch is based on CatCursor Rust v0.8.0 (`5a9f2d093ca5e9558c5c1500337fcd911b3e3bad`) as requested in upstream [#37](https://github.com/libook/CatCursor-Windows/issues/37). The published v0.8.1/main and update channel are unchanged. This document is not a conformance certificate.

## Pinned official inputs

- Upstream `libook/CatCursor-Windows` tag `spec-v1.0`, annotated tag object `663d6346e3734c5f4c8fe0a8e3a2005270cd3955`, peeled commit `583fa37d7279e24d60183fed1085a0430729fefe`. The official spec, fixture sets and runner are fetched unmodified at that revision.
- Pack hashes (SHA-256): production `animals.ccpack` (568496 B) `ee308dd4f1e6eba407d1772a8059b5c6f21d306ec557a9655b1f90bc3854894f`; all-skins (2769624 B) `cae671224e76aa87f1a57b37a1ca934f9b889babd5d13d4c1d428e40ece43d1b`; batch4 (2416008 B) `f69700c7d7ab65ba9edb447a225712f12ee78b152ccee5c26ea07f8d0623eaaa`. Official validator accepted all three.

## Independent implementation

- `src/m2/pack.rs`: bounded ccpack reader, CRC32 and digest, record/reference and CCIR static validation.
- `src/m2/eval.rs`, `ccir.rs`: packed pose/geometry and typed CCIR interpreter. No reading of golden results by adapter.
- `src/m2/render.rs`: reuse pure Rust vector rig and native Direct2D software rasterization for the Windows adapter, explicit BGRA premul → RGBA premul conversion; Linux returns unsupported. This follows the pinned native reference's use of packed pose and capability selection, not C++ FFI or fixture playback. Draw command/pose evaluation is independent.
- `src/bin/ccpack-adapter.rs`: process protocol `capabilities`, `eval`, `render`, `bench`; experimental independent executable, not the ordinary desktop entrypoint.
- `qa/m2/`: unmodified official conformance runner orchestration and independent protocol checks, benchmark trials, evidence. Legacy CCLAB001 checks were restored from prior research for reference only, deliberately not counted as formal results.

## Build/validation

```sh
git clone https://github.com/libook/CatCursor-Windows.git upstream
git -C upstream checkout 583fa37d7279e24d60183fed1085a0430729fefe
cargo build --release --locked --bin ccpack-adapter
cargo test --release --locked --bin ccpack-adapter
python qa/m2/run-official.py --upstream upstream --adapter target/release/ccpack-adapter --out m2-evidence
```

On Windows native MSVC use `--target x86_64-pc-windows-msvc`, the `.exe` adapter and the workflow for full official L2, batch4 and degradation. The conformance output and failed cases, not this document, determine pass status. Official L1/L2 tolerances do not imply the existing Rust desktop app's stricter SHA-equality standard; full desktop legacy regression remains separate.

## Important boundaries

No release, no automatic updates, no merge into main, no claims of full M2 until all official tests and same-host benchmark gates actually complete. The research adapter is not yet integrated into the desktop asset loader. Preserve original MIT attribution and upstream spec/license notice.

### Initial Linux verification (2026-12-31; not final Windows conformance)

- Official all-skins L0 1/1, L1 96/96; batch4 L0 1/1, L1 188/188, using upstream runner unchanged and pinned packs. The first run found six L1 failures from the zero squash channel being defaulted to 1.0 by the legacy geometry helper; canonical range handling fixed both suites. No tolerance or fixture was altered.
- Independent parser probe 33/33 (including 19 expected rejections); process protocol smoke 32/32. Native vector stream data-dependence and all-15 enabled-capability baseline parity component tests passed on Linux. Windows L2 remains separately required.
- The optional all-seven-disabled synthetic L1 subset is retained as a diagnostic: the published fixtures declare one required capability per case, so disabling the entire set simultaneously removes additional markers not removed by the runner's expected-command filtering. Do not weaken runtime degradation to retain disabled markers. Record this separately from the prescribed batch4 Windows L2 degrade report.
- Formal tolerances are distinct from legacy bit-exact screenshots. Official suite references are used only by test tools, never by the Rust executable. Linux `render` returns unsupported and never synthesizes substitute pixel output.
