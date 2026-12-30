# v0.4.0 — Public preview

Upstream Windows 1.6 behavior is integrated, including native system-theme settings, fullscreen auto-quiet, frame-rate limits, wake behavior, volume-directed audio event routing and own-repository update notifications. Final MSVC/Rust parity is 1516/1516; production QA 69 unit tests, 7 groups, 540 DPI/size/alpha comparisons and 1698 black-cat cache frames passed. Native modern and legacy settings passed the corrected independent UI job. See [final evidence](docs/v04-final-qa.md).

Known limits: headless Windows Server has no active audio output, so optional XAudio2 device smoke failed and physical sound remains unverified. Rabbit predecessor-dependent ear folding still limits arbitrary-history cached/realtime equivalence. Physical Windows 11 mixed DPI, multiple monitors and exclusive game behavior are not certified.

Physical Windows resource monitor, 2026-12-30: [20m49s, 123 sample groups](docs/v04-real-pc-performance.md), main process mean private memory 174.6 MB and 1.92% equivalent one-core CPU. No sustained private-memory growth observed in this run. This is a separate user-device observation, not a long-duration stress test or audio/FPS verification.
