# v1.2 cursor-targeted candidate QA

This QA branch is not a release branch. It packages only the exact final product commit
named in QA_READY. No published release/tag/latest changes, no product recompilation
between test and package, no user machine. The GitHub-hosted runner is disposable.

## Scope
- Source/path protection: v1.1 product assets, CatPack/CCIR, cache, rendering,
  pose/motion, updater, installer and dependencies unchanged. No full animal bake,
  old 3,630-golden suite, or unrelated performance long test is repeated.
- Windows native x64 and ARM64 focused module tests; exact version/PE/EXE hash.
- Independent native art and format QA: final (not historical) art, 17×7 single-size
  CUR files (16,24,32,48,64,96,128), source alpha/hotspots, GetIconInfo dimensions,
  actual DrawIconEx compositing on #F5F6F8 and #1C1F26. Raw contact sheets and hashes.
  Rounding bound <=3 RGB channels is an integer cursor compositing check, not an
  animal rendering tolerance. Animated roles 2 and 3 use **single-size** ANI files
  and explicitly draw eight native frames; unsupported native loader is separately
  recorded with static fallback. Explicit frames do not certify elapsed physical
  cursor animation; product-side installed cursor checks also come from the cursor
  implementation's native transaction evidence.
- Frozen v1.1 source parser reads real v1.2 file: modes 0/1/2 preserved, mode3
  defaults System in old reader; new mode requires exact canonical marker. No real
  user settings are read or changed.
- Actual HWND fixtures: four modes including Theme 2123, legacy combo1005,
  owner ACK success/failure, native child geometry/hit/scroll, 96–192 DPI via
  production WM_DPICHANGED, light/dark and narrow/wide. x64 compositor live vs
  clean where observable. ARM64 hosted foreground is known constrained: window-only
  native layout/thread focus/PrintWindow is explicitly not real desktop compositing.
- Same actual packaged application, owned production control WM_SETTINGS entry,
  persistent setting, old three modes, exact original cursor role signatures,
  repeat switches/GDI/USER evidence, pause/resume, simulated display event, owned
  fullscreen-quiet when foreground allowed, graceful exit, actual same-exe
  production guard after parent crash, Theme restart. Optional missing OS roles
  and actual known theme-limitation info dialogs are recorded; never suppress an
  unrelated error. Disposable runner custom scheme uses two of its own output
  CUR files with exact typed registry-value backup & restore and SPI; emergency
  cleanup is not counted as an application's successful restoration. No user's
  real registry or desktop is modified.
- Single short mirrored same-host x64 real-app old v1.1 release vs exact candidate
  OFF and Theme, 12 s prewarm + 12 s observed per trial, actual cursor movement,
  system-pointer role/guard ownership verification, CPU/private memory/GDI/USER,
  guard included in total resource measurements. Window-position update proxy is not
  physical monitor FPS. Separate short actual internal default benchmark only;
  Theme is not said to be enabled in the program's benchmark mode. Hosted timings
  are measured and reported, not declared equivalent by assumptions.
- Actual frozen v1.1 updater parser accepts candidate aliases, manifest and SHA
  against exact EXE bytes; no live update or external publishing. Both architectures
  get verified portable EXE, ZIP, Setup (if native Setup and package checks pass).

All unsupported, obstructed, unobservable or failed scopes are explicit; no hidden
retry/threshold relaxation. Physical Windows, real mixed-DPI monitor transitions,
physical mouse input and actual timed cursor animation require physical acceptance.
