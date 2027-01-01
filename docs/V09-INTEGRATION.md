# CatCursor Rust v0.9.0 — desktop integration (development)

> Historical provenance. The original validation scripts and evidence can be consulted at the [pinned development archive](https://github.com/snowmanwa/CatCursor-Windows-rust/tree/4711dff977111a40b1cafa355cd7961e97c2d985); some historical commands are intentionally not present in the current production tree.

**Not released; the current stable/manual release and the updater endpoint are unchanged.**

## Locked sources

- Rust production baseline `f277698dc63fbe0fdcb17a89e93aacb1cb5d4aa3` (v0.8.1).
- Independent M2 implementation `b9ca045fa092122ff285f8b95498a87908d5ac88` (spec v1.0).
- Upstream Windows v1.9.0 `1fa709d38b43c91bc812a41a4413201d40fef061`.
- Specification `spec-v1.0` commit `583fa37d7279e24d60183fed1085a0430729fefe`.
- Post-tag upstream `228b05d0fe610f44b5488de4c32d2916dfbf02e0` changes only the conformance retirement test (split L1/L2 gate), not assets or production runtime.
- Production `animals.ccpack` expected size 568,496 B, SHA-256 `ee308dd4f1e6eba407d1772a8059b5c6f21d306ec557a9655b1f90bc3854894f`; upstream embedded deflate resource 413,437 B. 15 skins, 493 clips, 18,258 frames, 1,685 tails, 45 hook programs, 7 optional capabilities.

## Upstream delta

[Upstream release](https://github.com/libook/CatCursor-Windows/releases/tag/v1.9.0) switches the 15 existing animals to the standardized asset container and CCIR, retires generated static animal/rest assets, and adds compatibility, performance and size gates. No new skins or unrelated user-facing features are asserted. Upstream reported a smaller EXE/ZIP; the Rust desktop must measure its own size, not reuse upstream's result.

## Desktop acceptance contract

1. Accept the validated official pack directly. Replace production generation data at real live, preview and bake entry points, not only in a CLI adapter. No legacy asset duplication disguised as migration; no C++ FFI or prerecorded pixel frames masquerading as realtime.
2. Keep existing native GUI, instant animal/size/pointer/opacity controls, 200 ms size debounce, staged preferences, scroll repaint, sound, full-screen pause, startup and updater behavior. A hot-cache start must not load unnecessary heavyweight data. Preserve 16 MiB resident cache cap, max six workers, session cleanup, rabbit pose dependency, transactional cache publication and previous on-disk caches. Any generation-version incompatibility must be explicitly isolated without deleting user data.
3. Official pack L0/L1/L2, optional-capability fallback, performance and size gates. Independently compare old v1.8.2 strict 3,630-command/BGRA/crop baseline, report first divergence and full table if assets differ. Separately compare actual v1.9 production oracle where available. Official tolerance is not zero-SHA evidence. New release candidate must not claim exact parity without a true independent zero-difference test.
4. Windows native test: all 15 skins, realtime+parallel bake, settings and transitions, 100–200% DPI, cache cancellation/restart/rollback, active and idle CPU/FPS, baked private memory <=25 MiB goal, no visible wake stutter. Windows Server CI is not physical Win11.
5. Full desktop standalone EXE and portable ZIP (same EXE), checksums and source pin, ZIP <=3,800,000 bytes. Measure actual full artifacts, not a CLI research adapter. No main merge, release or update notice until user approval. Reuse current historical test evidence only as history.

## Work log

2026-12-31: Cleanly cherry-picked the two M2 commits on top of v0.8.1. Production integration is now in progress; no v0.9 runtime tests yet. Existing M2 independent adapter passed official L2 (1,641 samples) in run 52878672305 within the official tolerance, which is not a full desktop or strict SHA acceptance result.

Credits: libook/CatCursor-Windows and its contributors (MIT); inherited upstream and previous Rust attribution remain intact.

2026-12-31 integration checkpoint: official compressed bytes match upstream exactly. The desktop now validates the embedded production pack and runtime clip registry; LiveRig, preview generation, smoothed pose commands and parallel baking use the same pack. The complete expanded pack is shared while a renderer/bake needs it; on release only compact 2,128,000-byte deduplicated stable-gait rows and metadata remain. Cache identity includes the SHA of the pack; v7/v8 caches are preserved for rollback but will not be consumed by v0.9. Cold baking of each selected uncached v0.9 target is expected once. Old static rest data and BGRA preview files remain historical repository files but are not referenced by production modules. Native morphology hook registry and classic auxiliary formula fields remain as required by the actual v1.9 production renderer.

Linux native-logic test of integrated desktop source: 102 passed, zero failures, one explicitly ignored upstream-path fixture run separately. The loader's isolated six-thread probe shared one allocation and released all strong references. This is not Windows rendering or private-memory acceptance. The evaluator's diagnostic found 24,510/24,510 classic source frames differ from prior legacy f64 values (577,922 changed channels; first black idle local 0 channel 17: old 53.086585323969295, official 53.086585998535156; maximum absolute channel difference 0.0613054433939075882). This is precisely why old SHA results cannot establish new parity. The independent Windows test must measure the old and new C++ production renderers and the new Rust renderer separately; upstream official L2 tolerance and strict output SHA are separate gates.
