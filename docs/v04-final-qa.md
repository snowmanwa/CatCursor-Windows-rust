# CatCursor Rust v0.4 · 1.6 compatibility QA

Original GitHub v1.5.0 resolves to `96d3ba0cdf69181f7e100f278c1098d9a8d170eb`; v1.6.0 resolves to `7b6ddb85e858127a4d8c4ff6a757fbfb3f559a1d`.

Official comparison: [1.5.0...1.6.0](https://github.com/libook/CatCursor-Windows/compare/v1.5.0...v1.6.0). Feature commits include b1a054b (wake stretch, private Win32 message conflicts, FPS cap), 8a9964b (fullscreen auto-quiet); other commits restructure project, update docs and version. Existing upstream updater is ported to own GitHub releases.

## Source and independent golden evidence

- [Source audit, 72 items](../qa/v16/upstream-render-diff.json): 62 raw-identical resources/headers and 10 only normalized path/comment metadata. All 14 rig headers and 36 WAV + 5 upstream JS preserve semantics. No unnecessary edits to Rust renderer.
- [New upstream Linux oracle 1516/1516](../qa/v16/linux-upstream-1516.json), comparing fresh v1.6 original C++ command bytes with frozen historical v1.5/Rust references; not Windows pixel verification.
- First integrated core [CI 52565829539](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52565829539), 4 golden MSVC/Rust jobs each 379/379; production job 162644702563: 68 tests, 7 QA groups, 540 DPI rows, 1698 black-cat cache frames, actual 30/60/auto/idle processes passed.
- First actual modern settings UI capture [CI 52567163407](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52567163407/job/162649371466): modern native clicks, theme rendering, staged controls, test sound/paused/quiet gates passed. Legacy fallback English rate caption exceeded available width; shortened to Frame rate. Actual screenshots revealed bright native controls in dark theme, so dark control drawing was refined. Prior intermediate QA not final release certification.

## Boundaries

The runner is Windows Server 2025, not a physical Windows 11 laptop. Real exclusive game behavior, real multi-monitor high-refresh hardware, and audible physical endpoint output require real-device verification. Synthetic native WndProc audio callback and isolated silent native audio API tests are not actual audible output proof. The upstream rabbit's predecessor-dependent fold still differs in arbitrary-history playback, as documented in v0.3. No music or new downloaded assets are fabricated. Native theme chrome may differ by Windows version, and DWM Mica is best effort, not guaranteed physical transparency.

## Final-source evidence (2026-12-29 UTC)

Tested production commit `4f3e27c0fa5c7a77fa07abddde4ee867e9e2ca04`.

- [Windows CI 52568041781](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52568041781): all four independently generated v1.6 native MSVC / Rust parity jobs passed, 379 rows each (1516/1516 command, raw BGRA and crop comparison). [0](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52568041781/job/162652553427), [379](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52568041781/job/162652553406), [758](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52568041781/job/162652553214), [1137](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52568041781/job/162652554050). Logs contain complete per-case SHA tables.
- [Production job 162652553490](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52568041781/job/162652553490): 69 unit tests and seven QA groups passed (540 DPI/size/alpha comparisons, 1698 black-cat cache frames with migration/cancel/reopen, actual process frame pacing and sleep). Build warnings remain. The optional active-device XAudio2 probe explicitly failed with `XAudio2 native mixer unavailable (requires active Windows audio output)` in this headless runner; no claim of physical audible verification. This optional smoke was allowed to fail, not hidden. Audio event routing and asset/volume policy are covered by ordinary tests, but real output/rebinding remains a user-device check.
- [Native settings job 162652552776](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52568041781/job/162652552776): actual modern window clicks/captures passed, then the legacy assertion expected the prior English caption `Frame Rate Limit` instead of corrected `Frame rate`. **UI test-only correction** at `6516c90047d402ed88d80080e6abddb22f71c967` [independent rerun 52568558808 / job 162654239372](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52568558808/job/162654239372) passed both native windows (12 cards, staged apply/reset, controls, language, preview/pause guards, scrolling, themes). No production source change between these UI tests and packaged EXE. Four actual 1008 × 704 Windows captures are linked in README.
- The complete final run has a failed UI assertion, not a green overall badge: the corrected independent UI run is the evidence for that regression. Main combines the exact production tree with the test correction and documentation.

### Package provenance

- Tested executable: 5,208,064 bytes; SHA-256 `20b3df542eb8b5e600d00c99cee4220c1f993eb4cf06b961045672970f1be456`.
- Exact CI ZIP artifact 18165446715: 3,030,778 bytes; SHA-256 `515f6814722f55aa9fe80036496c9177ceffccdf5c5251ccc90a68c5bcb5f9ec`. Release workflow verifies this digest before uploading the same bytes. Public preview, not physical Win11 certification.

## Physical PC resource observation (2026-12-30)

[Maintainer-provided 20m49s observation](v04-real-pc-performance.md) on a real Windows PC: 123 timestamp groups and 246 process records, with the [CSV](v04-real-pc-samples.csv) rechecked. Main process consumed 23.94 CPU seconds (1.92% equivalent single-core utilization), private memory 162.3–179.5 MB (mean 174.6 MB), and both processes remained present in every sample. No sustained memory-growth trend was observed. Audio, display, GPU, frame pacing and longer stress tests were not measured; this is not a physical-device certification of those features.
