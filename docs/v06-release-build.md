# v0.6.0 verified release build

- [Frozen source](https://github.com/snowmanwa/CatCursor-Windows-rust/commit/52ecbdb8f9cc9956b6034d16e072b46ea079eed3) (scroll fix plus version metadata/documentation/QA). [Windows CI run 52687783729](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52687783729), package job 163056973398: 76 unit tests, actual native UI controls, 1698 baked frames, size-55 cold/warm lifecycle and original command/pixel parity in four shards.
- EXE 5,211,648 bytes SHA-256 `a20b66a02306713726eef7686505ce21c5e987f41f5a1ba192613166cf32a12f`.
- ZIP 3,040,735 bytes SHA-256 `5e95b7d8c06e8e5de6d8575336d8f6cbd0cc30d20fd76d8327555ea1624d5f87`. Exact tested EXE inside ZIP. Publication checks artifact identity and downloads both release assets for SHA verification.
- Owner-supplied [physical performance report](v06-physical-performance-report.md) relates to source-equivalent pre-version-bump candidate, not this rebuilt EXE. 20-minute 11.61 MiB mean; settings 19.82 MiB, 10 cycles; cold CPU increase unresolved and actual 50-row visual matrix not run. Owner explicitly approved publishing with disclosed limitations. No glass or other production changes.
