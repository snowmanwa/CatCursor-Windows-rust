#!/usr/bin/env bash
set -euo pipefail
: "${LLVM_MINGW:?Set LLVM_MINGW}"
ARGS=()
for a in "$@"; do
 case "$a" in
  -lgcc_eh) ARGS+=("$LLVM_MINGW/x86_64-w64-mingw32/lib/libunwind.a");;
  -lgcc) ARGS+=("$LLVM_MINGW/lib/clang/23/lib/windows/libclang_rt.builtins-x86_64.a");;
  *) ARGS+=("$a");;
 esac
done
exec "$LLVM_MINGW/bin/x86_64-w64-mingw32-clang" -static "${ARGS[@]}"
