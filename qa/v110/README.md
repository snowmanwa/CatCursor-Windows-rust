# ChasePaw v1.1 candidate — independent validation only

Base: published v1.0.1 `aa30219070d7bbafbfde1538c5f12e438d423ff0`.
This branch contains tests, **not** a feature implementation or a release.
After merging all source branches, commit only `qa/v110/QA_READY` containing
the exact pre-marker source SHA on `dev/v1.1-interactions`. The workflow
rejects any intervening source drift and explicitly checks out the named
source, so all tested and packaged EXEs share the same provenance.
Never create a marker on main, publish a release, or push an updater.

## Gates

- Protected-content SHA ledger (asset/clip/render/cache/updater/installer and
  dependencies; version-only package metadata). Reusing the same pack and
  frame format means a second 43,969-frame all-coat bake is not necessary.
  v1.0.1 historical strict evidence remains pinned to [run 52978917623](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52978917623).
- All current bin native tests on actual Windows x64 and ARM64, raw logs;
  independent 6,006-event classic off trace compared against the exact
  released v1.0.1 source, independently authored enhanced tap/hold/release/
  drag tests at five logical DPI factors, circle geometry traces at three
  sizes and three sample frequencies. These are deterministic **synthetic**
  event traces, not physical hardware RawInput.
- Fresh software Direct2D draws: selected x64 representatives from the pinned
  3,630 SHA historical ledger (every coat/clip family, extra hand/paw/roll/
  spin representatives); 540 same-ISA transitions on x64/ARM64; 225 native
  spinfall frames per architecture across each of the 15 animals, 55/78/116
  and 100/125/150/175/200% logical DPI; cross-ISA typed operands/BGRA/crop
  compared separately from raw f64 differences. Native DIB stride/alpha
  matrix from existing unit tests retained. No approximate image threshold.
- Native actual settings controls, live appearance and scrolling, plus exact
  candidate normal process and graceful laser cursor restoration: snapshot
  system shape bitmap/hotspot signatures inside disposable hosted Windows
  runners only. Genuine physical hardware, user session, cursor game/secure
  desktop, and crash/restart edge tests are separate. No active interaction
  on a user's PC.
- Candidate x64/ARM64 release-mode binaries with native PE metadata,
  static runtime proof, exact-byte EXE/ZIP/Setup artifacts, SHA256SUMS,
  installation/uninstallation/compatibility fixture. Frozen v1.0.1 parser
  reads actual candidate bytes through a synthetic API envelope, not a live
  release. No automatic publication.
- Actual normal hosted Windows x64 same-machine 4 balanced groups of
  published v1.0.1, v1.1 with enhancement off, v1.1 with enhancement on.
  Eight v1.1 runs plus four published runs, 12 s warm/48 s measure. Fixed
  non-circle 60 Hz cursor path, sampled actual cursor and owned native
  HWND movement; this is presentation proxy rather than internal FPS.
  A single actual published v1.0.1 black/78 pack/index seeds all these
  runs and short warm benchmarks, checked for unchanged SHA and timestamp
  before/after. Controlled active60, warm-cache, idle and sleep-wake
  app benchmarks retain CPU, FPS, p95, wake and memory evidence. No dropped
  runs or post-hoc CPU thresholds. Normal or controlled warm private mean
  must remain <=25 MiB and <=prior +1 MiB; CPU mean must not increase,
  fixed-rate FPS >=59 and <=0.25FPS/p95 0.25ms regression. Protected 16 MiB
  cache budget and native unit tests; actual old cache reuse here only.
  This is hosted synthetic/actual-program evidence, not physical PC.
- ARM64 normal enhanced application smoke; x64 normal is exercised by
  same-machine performance run. Failure to access the hosted desktop is
  an environment limitation, not a pass.

## Physical manual acceptance still required

Run actual artifact hash on real Windows 11 x64, and separately physical
ARM64: mouse, precision-touchpad, swapped-button and accessibility
settings; single/double/long hold, dragging and dropped releases while
Explorer moves files or a browser selects text; scroll; circles and shake
with both directions, repeated events and interrupted recovery; toggling
enhancement and saving settings; all 15 pets, sizes and opacity; mixed-DPI
dual monitors, 100–200% zoom, 60/120+Hz hardware, screen corners and
taskbar/menus, standard/custom pointer, fullscreen, sleep/resume, lock
screen, process crash and system cursor recovery. Record raw screenshots/
video, exact OS/DPI/monitor/architecture/input hardware, outcomes and
performance in a >=20-minute same-machine normal use run; distinguish
Windows hosted tests from these physical acceptance checks.
