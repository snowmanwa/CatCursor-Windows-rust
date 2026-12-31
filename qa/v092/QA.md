# CatCursor v0.9.2 updater candidate QA

This is a **test branch only**, not a release. The workflow has a single push marker trigger: `qa/v092/READY.md` on `dev/v0.9.2-updater`. It cannot publish a release and requests read-only GitHub repository permission. Existing v0.9.1 release/update channel is not modified.

## Gates and evidence

- **Source provenance**: ancestor must be `238ed0a8116dbd30846db9480c19ca4ee98ab584`. Verify official pack wrapper SHA-256 `c8bf41104df309bdfb4b149171354d844dea98170bd482b33d5799cd1ffed51f`. All non-updater engine, rendering, cache, audio, movement and asset code is unchanged. Cargo dependencies/locked packages are unchanged except application version. Resource version alone may change. No blanket pixel test exemption if this check fails.
- **Deterministic production unit tests**, Linux and real Windows x64 MSVC: all app and adapter logic, release metadata/allowlist/digest rejection, cancellation and updater state, native ephemeral helper fixture with health/rollback, native update dialog tests. Important installer tests must appear as passed, not merely a successful cargo invocation with zero matching tests. Native UI tests use their own process/window; no production test-only environment or URL escape hatch.
- **Actual packaged EXE**: Windows build uses same static CRT and native resource test harness. Verify PE version and dependency list, embedded asset package and retired blobs, ZIP same EXE SHA and hard byte budget. Existing app, idle and wake benchmarks capture real process evidence; settings/scroll, cache lifecycle, rabbit pack, and old-cache rollback jobs run unchanged. No performance-improvement claim from one unpaired benchmark.
- **Benchmark updater isolation**: launch the actual packaged EXE in `--benchmark` mode under a fresh isolated profile with persisted `updates=1` and already-due old update-state record. Preferences, update state, all profile file SHA/size/mtime unchanged. Existing unit tests separately verify no fetch callback when disabled; this file test is not a packet capture.
- **Actual official transport**: independent Windows job invokes the ignored exact transport test, pinned v0.9.1 metadata and 5,056,000-byte standalone EXE SHA `a5dca79cd850b55c89fd7ba395c99c2ae52d91cebf5b15331f757de572ec5719`. Installed-version override exists only in test context, download is disposable and never executed or installed. Confirm exactly one test passed and explicit digest marker. A blocked/rate-limited network is **inconclusive, not a pass**; an integrity failure is a separate failure. Deterministic tests still run on unaffected jobs.
- **Native exact render smoke**: candidate 540/540 command/crop samples and crop geometry independently match published v0.9.1 exact ledger, whose SHA is pinned. This is a scoped updater regression, not a fresh full 3,630-frame trial.
- **Real same-pack cache compatibility**: hash-verified v0.9.1 public EXE and the actual v0.9.2 tested artifact, independently generate committed black/78 cache and open each other's persisted cache, with ready state and original SHA/mtime unchanged. No production cache paths touched. Previous older v8 rollback gate also runs.

All updater and native checks identify their exact source commit and, when relevant, binary SHA. Test acceptance needs actual Windows output. This workflow uses Windows Server hosted runners, not physical Windows 11. If real transport is unverified or a native fixture fails, disclose it and do not present the candidate as fully qualified. No auto-update promotion belongs in this candidate.

## Local tooling self-check

The QA scripts' syntax and exact-render comparator can be verified independently before native CI. Historical v0.9.1 native proof is only a test of the verifier itself; inject a one-row mismatch and require rejection. Never call historical output v0.9.2 evidence.

## Physical acceptance after candidate delivery

A genuine newer published version must exist before end-to-end public download/install can be exercised from a production v0.9.2 binary. A deterministic native fixture tests replace/relaunch/rollback without changing the live release or any production EXE. A physical machine should separately check update dialog readability, cancellation during actual network transfer, daily reminder behavior across a restart, manual check, non-admin writable installation path and failure recovery. System-wide or read-only installs must fail safely or use the existing manual GitHub release page, not auto-elevate. Preferences and cache directory should remain intact.
