# v1.6 fresh upstream parity QA
This harness is a copy of historical qa/native with a new upstream pin and path only. Historic v0.3 1516 runtime proof is not v0.4 test evidence. Run fresh Windows MSVC validation.

# Direct original-Windows MSVC comparison (not fixture replay)

**Status:** v1.6 pinned upstream Linux C++ fresh command generation was run against all 1,516 unchanged historical samples, 1,516 matches and zero differences (see linux-upstream-1516.json). New v1.6 Windows/MSVC C++ and v0.4 Rust command/BGRA comparison pending the actual GitHub Windows run. The earlier v0.3 cross-compilation/parser evidence remains historical only in qa/native/.

## What is compared

- Fixed original upstream MIT CatCursor-Windows v1.6.0 commit `7b6ddb85e858127a4d8c4ff6a757fbfb3f559a1d`, clean `src` verified. `build-native.ps1` initializes VS x64 developer environment, compiles the *original headers themselves* with MSVC `/O2 /std:c++17 /MT /fp:precise /utf-8 /EHsc` and records compiler/version, command-line flags, all rig header SHA-256, source and executable SHA-256. No GCC/LLVM-generated command fixture is used as a Windows reference.
- `native_truth.exe commands coat kind dir frame scale output`: actual original `RigEngine::draw`/`drawYarn` freshly evaluated at fixed canvas origin 300, canonical binary `CCCMD001` full f64 commands and embedded image BGRA words. Compares actual fresh `command_truth.exe` Rust output.
- `native_truth.exe raw600 ...`: same original fresh draw + original `RigRenderer` Direct2D actual 600×600 premultiplied BGRA output, compared with `live_raw600.rs` fresh Rust rig + Rust Direct2D backend.
- `native_truth.exe crop ...`: original adaptive canvas policy from `graphics.h` copied unchanged (start min 192, max 1024, grow 64 until at most 1280, actual rerender each growth), crops all actual alpha > 0, output `CCROP001` signed anchor x/y, width/height and premultiplied BGRA. Compared with actual independent `live_raster.exe` runtime crop. Each mode is a separate fresh process so a prior test cannot pre-mutate stateful rabbit hooks. No desktop overlay, cursor action, startup, registry or cache writes; just private files and offscreen D2D.
- `native_truth.exe deep ...`: full diagnostic `CCGOLD01`: raw pose, original post-draw skeleton, projected surfaces/depth, part and final SDF, full commands/images. Does not pre-call any stateful hook before actual draw; therefore no separate synthetic `pose.hooked` field.
- `run-native.py`: strict binary equality, no tolerance hiding behind pass; reports command/image/crop/raw SHA-256, first differing command with opcode/index/field/native+Rust values and exact floating bits, first differing pixel coordinate and BGRA, crop dimensions and separate crop pixel hash. Retains only first configured failed examples' binary payloads and native deep fields. Prior Linux hashes in manifest are labeled `prior_linux_*`, never used as the Windows reference. The script fails closed outside Windows or if original MSVC build provenance differs.

## Windows CI single step

Run on GitHub `windows-2022` or Windows x64 with Visual Studio C++ build tools, Windows SDK, Rust and Python installed. In your **CI checkout** containing the Rust realtime source and fixed golden108 manifest:

```powershell
pwsh -File .\msvc-native\run-ci.ps1 -RustProject .\catcursor-v03-realtime -Manifest .\golden108.json -OutDir .\msvc-golden-results -Jobs 2
```

It compiles fresh Windows/MSVC original and Rust/MSVC examples, adding only the QA `examples/live_raw600.rs` in the CI checkout, then runs all 1,516 cases. Upload `msvc-golden-results/comparison/report.json`, `.csv`, and `first-failures/`, plus `native-build/native-build.json`, `native-build/msvc-build.log`, `rust-build-info.txt` even if strict comparison fails. Option `-ReportOnly` keeps CI artifact upload reachable but **does not** turn failed rows into passes. Exclude target/build executables and any unrelated files when archiving, unless expressly required.

For elapsed-time handling, use exact index shards e.g. `-Start 0 -Count 379`, `-Start 379 -Count 379`, `-Start 758 -Count 379`, `-Start 1137 -Count 379`; every shard validates the complete manifest and records its hash, selected interval, and total 1,516. Check that all intervals are complete, nonoverlapping, and all report hashes correspond to one source/runtime build before claiming full coverage. MSVC-Linux floating point compiler behavior, especially upstream canine vector-erase during range iteration, must not be assumed identical. Explicit regression sample indices 703, 811, 919 correspond to dog/pug/dachshund pawLeft dir4 frame7 scale1.0; examine first command difference and native CCGOLD01 if any. If these diverge, record the actual MSVC first split rather than declaring Rust exact based on GCC Linux samples.

## Lower-level execution

```powershell
.\msvc-native\build-native.ps1 -OutDir .\native-build
.\native-build\native_truth.exe commands 6 8 4 7 1.0 .\canine.msvc.cccmd
.\native-build\native_truth.exe crop 6 8 4 7 1.0 .\canine.msvc.crop
.\native-build\native_truth.exe raw600 6 8 4 7 1.0 .\canine.msvc.raw600
.\native-build\native_truth.exe deep 6 8 4 7 1.0 .\canine.msvc.ccg
python .\msvc-native\run-native.py --manifest .\golden108.json --native .\native-build\native_truth.exe --build-info .\native-build\native-build.json --rust-command .\command_truth.exe --rust-crop .\live_raster.exe --rust-raw600 .\live_raw600.exe --out .\comparison
```
