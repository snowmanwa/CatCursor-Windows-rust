# Baked lifecycle memory candidate — not a release

User physical evidence: DEFAULT Direct2D 2.08→38.65 MiB after 96 frames; 21.6 MiB after dropping renderer. SOFTWARE produced different real hashes and was rejected. Audio mixer delta 0.55 MiB. Original user's v0.4 20-minute run was small, baking enabled after startup. Separate maintainer-provided C++ v1.7 comparison on a 175% DPI Intel PC, 78-size warmed baked replay: C++19.6 vs Rust52.2 MiB; independent test dropping ready session 50.9→35.2 MiB. These machine/settings differ from the first 175MB report.

Changes: warm cache index is validated and installed synchronously before first request (same v6 format and exact key); after ready, drop foreground RenderSession and after completion/cancel drop worker RenderSession on same owning thread, keep only logical scalar canvas history and thread-local Rabbit state. Baked LRU accounts actual pixel+outline capacity up to 16MiB/512, realtime retains original 32MiB logical pixel budget. Decode avoids unnecessary pixel copy via Pixmap::take. Keep baseline sound behavior, F64 rig and Direct2D DEFAULT. No clearing working sets, no rebaking ready content or changing disk format.

Must pass 1516 independent pixel tests, actual baked/real CPU, initial warm and post-ready resource invariants, and physical-device measurement before release.
