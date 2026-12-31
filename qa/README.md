# Current QA / 当前测试入口

Main retains reusable test infrastructure and current workflows. Historical release-specific QA scripts and one-shot publish workflows remain in corresponding Git tags and CI run histories. Historical evidence and release documents are retained.

- `qa/v09/run-native.ps1` / `package-candidate.py`: MSVC native app, settings UI, cache and package checks.
- `qa/v092/init-msvc.ps1` / `check-render-ledger.py`: native target toolchain and strict x64 oracle.
- `qa/v09/run-strict.ps1`: independent historical oracle, including required fixture `qa/v16/golden108.csv` and reusable helpers in `qa/v182`.
- `installer/`: per-user Setup build and install/uninstall tests.
- ARM64 typed/crop/repeat evidence: [independent diagnostic CI](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52938467754), [reproducible diagnostic commit](https://github.com/snowmanwa/CatCursor-Windows-rust/tree/50a9af759b719d281be7fdcb04d77305fe11c665), and [desktop capture limitation](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52939636572). The raw cross-ISA f64 mismatch is explicitly preserved.

Old version names in reusable scripts are intentional. See the [release contract](../docs/RELEASING.md).
