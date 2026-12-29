# Reproducing the command baseline
C++ files are developer-only original MIT rig reference harnesses. They do not participate in the Rust app build or runtime. Obtain the exact upstream source (96d3ba0cdf69181f7e100f278c1098d9a8d170eb).
Linux reference: g++ -std=c++17 -O2 -ffp-contract=off -I<upstream>/Windows/native/rig tests/reference/rig_truth.cpp -o rig_truth
Rust: cargo build --release --locked --example command_truth
python3 docs/qa-golden/export_golden.py rig_truth target/release/examples/command_truth docs/qa-golden
The command format is CCCMD001, with count followed by little-endian f64 opcodes/arguments and each original premultiplied image's dimensions and u32 pixels. C++ and Rust streams are both independently generated, never fed one another's commands.
The output docs/qa-golden/golden108.csv gives one row per input with the two SHA-256 digests.
Windows-native MSVC, DPI, alpha, cache and desktop performance gates are tracked separately; never infer them from Linux or from a same-stream replay.
