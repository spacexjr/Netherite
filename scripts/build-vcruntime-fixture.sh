#!/usr/bin/env bash
# Build and run the MSVC fixture for VCRUNTIME validation.
set -euo pipefail
XWIN="${XWIN:-$HOME/.cache/cargo-xwin/xwin}"
SRC="$(cd "$(dirname "$0")" && pwd)/vcruntime-msvc-fixture.cpp"
OUT="/tmp/scratchpad/vcruntime-msvc-fixture.exe"
clang-cl /EHsc /std:c++20 \
  -I"$XWIN/crt/include" \
  -I"$XWIN/sdk/include/10.0.26100/ucrt" \
  -I"$XWIN/sdk/include/10.0.26100/um" \
  -I"$XWIN/sdk/include/10.0.26100/shared" \
  -Xlinker /LIBPATH:$XWIN/crt/lib/x86_64 \
  -Xlinker /LIBPATH:$XWIN/sdk/lib/ucrt/x86_64 \
  -Xlinker /LIBPATH:$XWIN/sdk/lib/um/x86_64 \
  -fuse-ld=lld-link /Fe"$OUT" "$SRC" 2>&1 | tail -2
wine "$OUT" 2>&1 | grep -v fixme | grep -v "Please mention"