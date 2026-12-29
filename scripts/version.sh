#!/usr/bin/env bash
# Convenience wrapper around `netherite config` / `netherite version` /
# `netherite release`. Run from the project root.
set -euo pipefail

cd "$(dirname "$0")/.."

cmd="${1:-show}"
case "$cmd" in
  show)
    cargo run -q -p netherite -- version
    ;;
  set)
    ver="${2:?usage: version.sh set <version> [--sync]}"
    shift 2
    cargo run -q -p netherite -- version set "$ver" "$@"
    ;;
  sync)
    cargo run -q -p netherite -- version sync
    ;;
  validate)
    cargo run -q -p netherite -- config validate
    ;;
  release)
    cargo run -q -p netherite -- release "${@:2}"
    ;;
  metadata)
    cargo run -q -p netherite -- version release "${@:2}"
    ;;
  *)
    echo "usage: $0 {show|set <version> [--sync]|sync|validate|release|metadata}" >&2
    exit 2
    ;;
esac
