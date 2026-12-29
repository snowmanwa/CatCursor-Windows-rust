# Realtime v0.3 Windows cache QA

This is the **test plan and compiled harness**, not a claim the Windows test has passed. Compile from this production source:

```
cargo build --locked --release --example cache_qa
```

The Linux cross compile used the same production source with the Windows GNU x86-64 target and succeeded; standalone console PE `target/x86_64-pc-windows-gnu/release/examples/cache_qa.exe`. Run on Windows:

```powershell
.\cache_qa.exe "$env:RUNNER_TEMP\catcursor-cache-audit"
```

The harness creates an exclusive new `cache-qa-<pid>-<time>\` run directory beneath that output parent. It redirects its own process's LOCALAPPDATA into the run, starts no desktop pet, never changes system cursors, and does not register input, install software, contact a network, or modify the user's cache. It uses the actual production `src/cache.rs::FrameCache`, `src/rig_render.rs::RenderSession`, and original numeric rig/Direct2D pipeline. A fresh child process is spawned only to reopen the isolated pack.

## Coverage and output

1. Structurally valid full-format old v0.2 (CCRP0003 / frame-cache-v3) and v0.5-style (CCRP0005 / frame-cache-v5) marker packs; deliberately distinct synthetic one-pixel PNG payload, **not actual historic animal artwork**. Both old files must remain unchanged. A wrong old magic file placed at the exact new v6 target path must be rejected, survive an interrupted attempt unchanged, and be replaced only by a complete v6 pack.
2. Start real background orange bake and wait until at least one frame actually completes. Switch to black, observe at least one actual frame, cancel, verify state 0 and cleanup of staging files; no partial final pack from the canceled jobs.
3. Restart same black target and wait for the real production state 2 with all 1,698 original frame IDs, including both 32-frame yarn variants. Test the exact non-four-decimal scale 0.34375 (55px/200×125% display scale). v6 header stores exact f64 bits, not rounded scale. Independently parse every actual cache record and decode PNG from disk. Compare to direct realtime RenderSession and production FrameCache output. Check width/height, x/y anchor and all premultiplied BGRA bytes. A production disk load failure sets state 3; status is checked on every sample, memory cache starts empty, and all expected IDs and PNGs are independently read. This isolates disk path from silent realtime fallback by production source's actual verified ready/target/record state.
4. Start entirely new process, reopen same actual on-disk file with production API (no explicit direct session), independently read and compare all 1,698 SHA256 and metadata. All original persisted cache bytes and file modification timestamp must remain unchanged, no staging pack generated.
5. Measure real full cold bake, explicit realtime rendering, PNG decode and cache API reading, new-process warm inspection and full read. Record 256 alpha-channel histogram bins and per-frame counts for all translucent pixels, precisely alpha=16 and alpha=36. BGRA is 8 bits per channel (32-bit pixels), not a fabricated 16/36-bit pixel format.
6. Additional 72 realtime-only samples across 0.48125, 0.78, 0.3438 and 0.34375 verify the production non-baked path and exact scale. These are **not** additional complete bakes. Test 15 rabbit frame IDs after original minimum/maximum previous fold predecessors and repeat same previous fold. Report state dependence separately; do not assert cached arbitrary-history rabbit equivalence without a separate correction/proof.

Output files in the unique run directory:

- `summary.json`: bake, cancellation, original-cache isolation, direct/persisted/API compare stats and independent rabbit order probe result.
- `warm-summary.json`: separate process confirmation, exact cache bytes and metadata, elapsed read times.
- `frame-sha256.csv`: every 1,698 original ID/direction/frame, dimensions/anchor, alpha counts, SHA256 of direct BGRA bytes, independently decoded stored PNG BGRA, production API BGRA.
- `warm-sha256.csv`: every 1,698 frames after fresh-process cache reopen.
- `alpha-histogram.csv`, `warm-alpha-histogram.csv`: all 256 levels; exactly equal required.
- `extra-scales-sha256.csv`, `rabbit-order-probe.csv`: additional exact-scale and prior-frame diagnostics.
- `cache-sha.txt`: SHA256 of complete v6 persisted pack. Actual pack and old marker files are confined to the isolated localappdata subfolder, and need not be distributed.

The minimal internal SHA256 implementation was also compiled/run independently on the host and passed the standard empty, abc and million-a known input vectors.

## Current pre-Windows evidence

The production numerical Linux command generator's same-ID rabbit order probe passed repeated identical predecessor 15/15, **different predecessor changed commands 15/15**. Root cause is original mutable rabbit `lastFold` written by skull after preceding solveSkeleton uses ears; original hook order was preserved in the Rust port. This is an original temporal-dependency issue, not a new PNG cache corruption defect. A canonical fold-source fix would be a deliberate behavioral bug fix and needs separate baseline validation.

This document does not claim any Windows bake completed; only actual Windows runner results can establish that.
