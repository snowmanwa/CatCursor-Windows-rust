#!/usr/bin/env bash
# Linux cross-build. Install Rust 1.101.0 + x86_64-pc-windows-gnu and LLVM-MinGW
# 20261215 msvcrt separately; no installer or system writes by this script.
set -euo pipefail
cd "$(dirname "$0")"
: "${LLVM_MINGW:?Set LLVM_MINGW to the extracted LLVM-MinGW directory}"
export PATH="$LLVM_MINGW/bin:$PATH"
export CC_x86_64_pc_windows_gnu="$LLVM_MINGW/bin/x86_64-w64-mingw32-clang"
export CXX_x86_64_pc_windows_gnu="$LLVM_MINGW/bin/x86_64-w64-mingw32-clang++"
export AR_x86_64_pc_windows_gnu="$LLVM_MINGW/bin/llvm-ar"
export CATCURSOR_RC="$LLVM_MINGW/bin/x86_64-w64-mingw32-windres"
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="$(pwd)/link-llvm-mingw.sh"
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS="-L native=$LLVM_MINGW/x86_64-w64-mingw32/lib"
cargo test --locked
cargo build --locked --release --target x86_64-pc-windows-gnu
python3 tests/verify_pe.py
