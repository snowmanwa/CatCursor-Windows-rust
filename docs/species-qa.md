# Independent skin 2–8 renderer reference regression

Validated on the Linux cloud host with the original C++ reference
`v03-exact-qa/rig_truth` and independent Rust `rust_nine_check`.
The Rust test uses the original shared implementation modules and a separate
copy of the dog painter; only its legacy repaint traversal was replaced with
explicit initialized storage, matching the observed native oracle safely.
The species owner's subsequent canonical implementation was compared
independently on the initial failing case.

## Observed defect and compatibility boundary

Original `dog_exact.h` Lq (line 352) and sock repaint (line 555) erase
from an int vector while iterating a C++ range-for over that same vector.
This invalidates iterators. The observed GCC/libstdc++ release traversal
uses a captured end and stale initialized values left by shift-compaction.
A naive Rust unique remaining-candidate traversal does not preserve those
extra paths, which alters the actual output command stream.

Case: skin 6 (dog), clip 8 (pawLeft), direction 4, frame 7,
scale 0.39 and 1.0. Original: 6174 commands. Old Rust: 5836.
First difference: command 5320, within coat paint, not the common face.
The Rust safe compatibility model keeps initialized backing slots, tracks
logical live length, captures each iteration's end and explicitly
compacts only live entries without invalid references or unsafe code.
The independent compatibility candidate and species owner's new canonical
source both match the oracle at the failing case; canonical scale 0.39:
6174 commands, 2.5: 7448 commands, both maxAbs = 0.

The original C++ Windows release uses MSVC /O2 /MT, so a separate
Windows oracle may behave differently because the source operation is UB.
This finding proves only the observed reference semantics on this host.
No Windows D2D pixel or frame-time claims.

## Test result

233/233 full reference comparisons passed. Each of 7 skins x 16 clips
is independently sampled at actual high-detail scale 2.5; 121 further
dog-family directional/paw/etc. cases exercise the corrected repaint.

| skin | cases | passed | raw commands identical | image pixels exact |
|--:|--:|--:|--:|--:|
| 2 | 16 | 16 | 15 | 436045 |
| 3 | 16 | 16 | 14 | 0 |
| 4 | 16 | 16 | 15 | 11827200 |
| 5 | 16 | 16 | 16 | 11827200 |
| 6 | 57 | 57 | 57 | 0 |
| 7 | 56 | 56 | 56 | 0 |
| 8 | 56 | 56 | 56 | 0 |

5,295,298 f64 command values compared; 229 entire streams truly identical.
Four streams differ by at most 7.1054273576e-15 numerical units,
but all f32-converted command arrays are identical on those four.
All 24,090,445 image pixels exact. No common drawing module change required.
Machine-readable results: `compare_nine.json`; log: `compare_nine.log`.
Fixture source and isolated executable: `rust_nine_check.rs`, `dog_probe.rs`.
Canonical verification runner: `rust_nine_canonical.rs`.
