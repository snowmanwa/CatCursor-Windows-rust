# Native exact memory/CPU candidate, allocation reuse

C preserved the original renderer, logical cache and 1516/1516 parity, limited audio/network residency, and delayed native release. Its one active60 VM run had higher measured CPU and 591 vs 600 frames, so it is not certified as CPU-nonregressing.

D adds only allocation reuse: existing SDF horizontal scratch and contour arrays are reused with original per-call initialization where required (horizontal pass overwrites its whole read rectangle before vertical pass), prior SDF snapshot copied into retained allocation, DrawSink buffer reused and images discarded per frame, and the guard wait uses an Option slice rather than heap Vec. No arithmetic or control geometry changes. Long idle renderer releases scratch command buffer. Retain all old cache hit/eviction semantics and Direct2D DEFAULT. Require fresh native SHA parity, real CPU and wake A/B, then same physical PC private commit target before publishing.
