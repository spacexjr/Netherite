#!/usr/bin/env bash
# Reproduce the Phase 2 Ghidra pass on the small/medium GDK modules.
# Full analysis of Minecraft.Windows.exe is intentionally excluded: see
# docs/phase2-analysis.md for the measured blocker.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
GHIDRA="${GHIDRA_HOME:-/opt/ghidra}"
TARGET_DIR="$ROOT/Minecraft26.63GDK"
PROJECT="$ROOT/analysis/ghidra"
SCRIPTS="$ROOT/scripts/ghidra"
export NETHERITE_OUT="$ROOT/analysis/functions"

mkdir -p "$NETHERITE_OUT" "$PROJECT"

TARGETS=(
  libHttpClient.GDK.dll
  XCurl.dll
  xcurl_real.dll
  Microsoft.Xbox.Services.C.Thunks.dll
  PlayFabMultiplayerGDK.dll
  fmod.dll
)

ARGS=()
for t in "${TARGETS[@]}"; do
  if [[ -f "$TARGET_DIR/$t" ]]; then
    ARGS+=(-import "$TARGET_DIR/$t")
  else
    echo "skip (missing): $t" >&2
  fi
done

"$GHIDRA/support/analyzeHeadless" "$PROJECT" netherite \
  "${ARGS[@]}" \
  -scriptPath "$SCRIPTS" \
  -postScript ExportFunctions.java \
  -analysisTimeoutPerFile 900
