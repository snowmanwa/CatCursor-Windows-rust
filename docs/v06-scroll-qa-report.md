# CatCursor v0.6 scroll-only QA — candidate, not release

2026-12-30. Baseline main `01804df39da4f9b0a1ae407b4edb526f7d86fc92`. Production candidate branch `qa/v0.6-scroll-repaint`, commit [5c6152a6aa626e04a0de33dff98c4140e3594026](https://github.com/snowmanwa/CatCursor-Windows-rust/commit/5c6152a6aa626e04a0de33dff98c4140e3594026). Only production file changed is `src/modern_settings.rs`; renderer, baking budget, audio, update, layout and assets unchanged. No merge, release, version bump or Mica enhancement. 
- Published v0.5 EXE SHA-256: `52c5a356bc5624cbc8172a3225c5e12f8ce7747702667096b5cfe4df6f9789dc`.
- Candidate EXE SHA-256: `2161c31f981f35647a1ac4b4487f2f61b1ec892af6b9174493b663bab031d574` (5,211,648 bytes).
- Performance QA source commit `e62f296b60bb5c32b24e10091c92d6f14f7b092e`; tests use the exact binaries, checked before execution. 

## Reproduction and regression

See [root-cause notes](https://github.com/snowmanwa/CatCursor-Windows-rust/blob/5c6152a6aa626e04a0de33dff98c4140e3594026/docs/v06-scroll-rootcause.md). The original synchronously calls MoveWindow with repaint while the RefCell state is mutably borrowed; reentrant owner draw cannot borrow state and consumes the draw without repainting. The patch batches repositioning without immediate redraw/copybits, queues full invalidation of child windows, and requeues paint on unavailable state. The DPI layout coordinates do not change.

| Evidence | Result |
|---|---|
| [Forced baseline native diagnostic](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52673660581/job/163010670149) | Actual Win32 96 DPI light rapid-reverse scenario: 82 skipped owner draws, 139,617 changed pixels against same-position full redraw. Requires explicit forced synchronous reentry; unforced VM did **not** reproduce physical symptom. |
| [Forced candidate recovery](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52674176984/job/163012356205) | Same scenario 91 deliberately forced skipped draws, final automatic recovery 0 pixel difference. 54 captured pairs zero; 6 unavailable at constrained 192 DPI. |
| [Independent native visual and interaction matrix](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52674176984/job/163012356109) | Both unforced baseline and candidate 24 scenarios × 7 checkpoints = 168 each. Zero differences after natural vs forced redraw, unstable clean frames, wrong child hits, failed native clicks and top roundtrip diffs. Screen actual 96 DPI, synthetic WM_DPICHANGED up to 192, light/dark, widths, wheel, scroll, resize and keyboard. |
| [Production tests](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52674176984/job/163012355817) | 76 unit tests; 1,698 baked frame comparisons zero differences. |
| [Original pixel parity](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52674176984) | All four native-parity jobs, 379 samples each, 1,516/1,516 exact. |

Raw screenshot artifact IDs from run 52673660581: 18209545264 (forced baseline); run 52674176984: 18209710352 (forced candidate), 18208019465 (independent native matrix). These are actual captured window pixels rather than mockups. First run overall failed only in the settings menu automation; this failure remains recorded, not relabeled as green.

## Exact-binary performance, Windows Server 2025 GitHub runner VM

[Run 52675028467](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52675028467) — both jobs succeeded as test execution, **not blanket acceptance**.

### Active and warm baked (five alternating 10 s trials per version/scenario)

[Job 163015163977, full raw logs](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52675028467/job/163015163977); artifact `v06-exact-active-fps` ID 18210400247. Private MiB and CPU (% of one core) are median of per-trial reported means; FPS and frame percentiles are medians of per-trial benchmark metrics.

| Scenario / metric | v0.5 | v0.6 candidate |
|---|---:|---:|
| Active 60 CPU % | 7.7032 | 7.5509 |
| Active private MiB | 13.1827 | 13.3388 |
| Active FPS | 59.9965 | 59.1980 |
| Active P95 ms | 17.0825 | 17.0854 |
| Active P99 ms | 17.1537 | 33.1430 |
| Warm baked CPU % | 1.9782 | 2.7821 |
| Warm baked private MiB | 7.7628 | 7.7236 |
| Warm baked FPS | 59.9978 | 59.9976 |
| Warm baked P99 ms | 17.1307 | 17.1035 |

Active FPS per test in trial order: baseline 59.9959/59.9971/59.8997/59.9970/59.9965; candidate 59.1980/59.9973/58.8983/59.9984/59.0991. Candidate active P99 was ~33 ms in 3 of 5 trials vs ~17 ms in all baseline trials. Warm CPU medians differ despite unchanged production render loop; VM timing is noisy, but non-regression **cannot be signed off**. Warm baked private memory is below 25 MiB in these short VM trials, not a substitute for a physical 20-minute test.

### Actual production settings window (3 cycles per version)

[Job 163015164311, full raw logs](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52675028467/job/163015164311), artifact `v06-exact-settings-window-memory` ID 18210425378; each version automatically opens real native settings via verified own tray popup, scrolls bottom and top, then closes. Private memory represents main application process including settings window.

| Phase | Samples per version | Mean MiB v0.5 → candidate | Peak MiB v0.5 → candidate | GDI peak v0.5 → candidate | USER peak v0.5 → candidate |
|---|---:|---:|---:|---:|---:|
| Before closed | 60 | 6.495 → 6.682 | 6.602 → 6.785 | 27 → 27 | 17 → 17 |
| Open static | 60 | 8.451 → 8.524 | 9.004 → 8.930 | 49 → 49 | 57 → 57 |
| Open bottom | 72 | 8.146 → 8.332 | 9.051 → 9.164 | 47 → 46 | 54 → 54 |
| Open top | 72 | 7.841 → 8.078 | 9.125 → 9.266 | 46 → 46 | 54 → 54 |
| After close | 120 | 6.587 → 6.824 | 7.875 → 8.109 | 45 → 45 | 55 → 55 |

No large increase is observed; three cycles don't establish absence of all leaks. Candidate's highest measured private memory 9.266 MiB. This is an actual native window in a VM, not physical Win11.

## Outstanding physical acceptance (NOT RUN)

- 100/125/150/175/200% actual Windows display scaling × light/dark; rapid/reverse wheel, scrollbar thumb, resizing, clipping and actual controls. Record observed result and screenshot/video for every combination. Synthetic DPI evidence does not substitute.
- Natural reproduction on original user PC before/after candidate, including the exact original problematic scenario.
- Active CPU/FPS, frame timing and wake responsiveness, same machine/conditions/version settings. Current cloud active FPS/P99 and warm CPU do not establish non-regression.
- Physical settings process private/GDI/USER before, while open/scrolling, after repeated closure.
- 20-minute physical size-55 baked-ready private memory mean <=25 MiB; no audible/visible wake stutter. 
- Six forced 192-DPI screenshot captures were unavailable due VM viewport; further physical evidence required.
- Final approval and subsequent versioned build/release are explicitly withheld. No glass change in v0.6.

Physical candidate + exact baseline and QA scripts were provided in the private delivery. Keep main and releases unchanged until owner's acceptance.
