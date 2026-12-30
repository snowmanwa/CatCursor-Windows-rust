# CatCursor Rust v0.8 — independent upstream v1.8.2 exact parity evidence

Validated executable-source tree: `62037e19875c344dba28fae83b7c9b0c3d26d006` on `qa/upstream-v1.8.2-c857684`. Independent MSVC C++ repository pin: `c85768424807b92f77076855cda4f920c4a88ca2` (released v1.8.2). QA source commit `400c2a336801de8e8f2d8b01c5495132529b2830`; no prerecorded artwork, no frame replay, no pixel tolerance. Actual Windows Server CI, not a physical Win11 desktop claim.

## Full strict results

[Run 52711813489](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813489) all ten jobs successful: 3,630 unique sample IDs, contiguous manifest index 0–3629, no duplicate or missing ID. **3,630/3,630** independent command stream, 600×600 raw BGRA and production cropped geometry + pixels all SHA-256 equal between new C++ and new Rust. Eight shard reports linked below, including original actual rendering metadata. Aggregate table was independently assembled from the complete JSON SAMPLE records in job logs and verified against all sample IDs in the old v0.7 table.

| shard | cases | job | artifact | ZIP SHA-256 |
|---:|---:|---|---|---|
|0|454|[163135664232](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813489/job/163135664232)|[18224906158](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813489/artifacts/18224906158)|`4fb50d3e18cc640e426d034c9c4d116a41b40adb2dc50cd5bbbff3637b748b32`|
|1|454|[163135664336](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813489/job/163135664336)|[18223793672](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813489/artifacts/18223793672)|`e6e15a3b890e2f0702e0926dd8523aeab1b00add42632a424986c1fbb0a906e6`|
|2|454|[163135664448](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813489/job/163135664448)|[18224037897](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813489/artifacts/18224037897)|`c03769759b6803745d6c0bd2afdae1de2e34db8435ba06338578d773152cc5d8`|
|3|454|[163135664257](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813489/job/163135664257)|[18225110457](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813489/artifacts/18225110457)|`babea1efc64dbf6234f446cc4add7c32afd79e81a6fe499d2ac47e3a4fb5bf63`|
|4|454|[163135664262](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813489/job/163135664262)|[18224109454](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813489/artifacts/18224109454)|`cc81d4ff0800558333cdfd615e3a40d3b91926f262075d675a855715a21ccb0b`|
|5|454|[163135664288](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813489/job/163135664288)|[18224114925](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813489/artifacts/18224114925)|`e9a08225a89eab13ef2b9770e25273f1ce27edf564b6256e96cbaec0524ee0e8`|
|6|454|[163135664383](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813489/job/163135664383)|[18224299737](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813489/artifacts/18224299737)|`1ea4d88b924a267269a356041649db2dc2f89db858434abc25f1524ef0b51863`|
|7|452|[163135664153](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813489/job/163135664153)|[18224057620](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813489/artifacts/18224057620)|`b955ee4171f793dd02d92a715d2ce2b8636abae35be06bb908008df12d31bbee`|

Shard 7 contains all 15 actual 600×600 preview raw BGRA and derived PNG files. The PNGs are display-only conversion, not the underlying raw hash or production frames.

## Aggregate original/new/Rust SHA table

Download [v08-v182-exact-3630.csv.gz](v08-v182-exact-3630.csv.gz). This is concatenated valid gzip members yielding a **single CSV with one header and 3630 rows**; standard Python `gzip.open()` transparently decompresses all members. The CSV includes sample definitions, native and Rust command/raw/crop/pixel SHA, crop geometry, all three exact match conditions, three historical native hashes, and three upstream-changed booleans.

* gzip 732,991 bytes, SHA-256 `545a0fbd798e674969dd024b9788ff2b39fe2d757f32b62969a350d5a7c1c71d`
* decompressed CSV 3,367,709 bytes, SHA-256 `d03caf3360ba08a94a8fc24da7ff9fcaac4570e4f7238cf1eeddbcb54abb11fc`
* `python -c "import gzip,shutil; f=gzip.open('v08-v182-exact-3630.csv.gz','rb'); o=open('v08-v182-exact-3630.csv','wb'); shutil.copyfileobj(f,o);f.close();o.close()"`

## Old baseline versus actual new original

Historical baseline `bd5ee05331306d9ee756cff795179d7a9453f1e2`, old [v0.7 strict rerun 52694208183](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52694208183). Compare actual independently generated C++ hashes by identical sample ID; not a regression test requiring old output to stay unchanged. Upstream moved to software Direct2D, reset each frame's canvas, and removed the rabbit fold history. Old-to-new differences are counted by hash, not pixel count or perceived difference.

| old original -> new original | changed sample IDs | unchanged sample IDs | changes by coat |
|---|---:|---:|---|
| command SHA |63|3567|rabbit 63|
| raw600 BGRA SHA |435|3195|golden 31, rabbit 63, silver 143, Devon 86, longhair 112|
| production crop SHA |445|3185|golden 30, rabbit 63, silver 152, Devon 86, longhair 114|

The current Rust matched the current C++ in all 3,630 cases despite these historical changes. Do not use historical output as new golden or describe the old artifacts as a v1.8.2 test.

## Full rabbit order, no historical dependency

Native and Rust each render all 1,698 canonical IDs, one persistent context per traversal, forward and reverse. Per-ID production crop geometry and pixel SHA exact for all four paths, at both scales. Same-direction entire batch byte streams also match between implementations; forward/reverse stream hash differs only because records have reversed order.

| scale | exact / total | job | artifact | forward batch SHA (both engines) | reverse batch SHA (both engines) |
|---|---|---|---|---|---|
| .39 | 1698/1698 | [163135664187](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813489/job/163135664187) | [18223609579](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813489/artifacts/18223609579) | `9207210c8345adb4b4c7500130949e8cd7762b2c3b58362a42ecb3b16de33d65` | `b4a5cfb7d47c5ac55809b66b30f2af59ba0397592f5c72a92a799d5801e58c8c` |
| .6825 |1698/1698| [163135663680](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813489/job/163135663680) | [18223279341](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813489/artifacts/18223279341) | `100eb7ca933712db4b98c2700c8c3b0814de20156e60d24aebe58212f99275e1` | `5d7291f4c3f54c60b69da45eaa5d7352591d2c8e6445c4a72d1a2e47c8cfe2b2` |

Rabbit artifact ZIP SHA: scale .39 `97a042bbee1e6c2f543edda632bba4ba053c1f576a0faf8e2282b911faa8c064`; scale .6825 `2b23934a9598c039b029227f93ac724cd5bec158e655723f8759535f5a36b11d`.

This proves deterministic actual render ordering on the two tested scales, not every possible size/DPI or concurrent cache lifecycle; the concurrent 1/2/4/6 worker bake and memory/performance tests have their own separate evidence.
