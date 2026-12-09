#!/usr/bin/env bash
# Hash every file in the read-only target exactly once, sorted and
# NUL-safe, into analysis/hashes/. Re-run to prove the target is untouched.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TARGET="$ROOT/Minecraft26.63GDK"
OUT="$ROOT/analysis/hashes"

if [[ ! -d "$TARGET" ]]; then
  echo "target not found: $TARGET" >&2
  exit 1
fi

mkdir -p "$OUT"
STAMP="$(date -u +%Y%m%dT%H%M%SZ)"
FILE="$OUT/sha256-tree-$STAMP.txt"

find "$TARGET" -type f -print0 | sort -z | xargs -0 sha256sum >"$FILE"
echo "wrote $FILE ($(wc -l <"$FILE") files)"
