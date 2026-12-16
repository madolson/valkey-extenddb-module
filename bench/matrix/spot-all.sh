#!/usr/bin/env bash
# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
# bench/matrix/spot-all.sh <out dir> [rate] [secs]: spot-check.sh for every matrix
# backend (or XV_SPOT_BACKENDS), serially, using the matrix worktrees ($XV_ROOT/wt/matrix-<name>).
set -uo pipefail
H="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="$1" RATE="${2:-3500}" SECS="${3:-30}"
R="${XV_ROOT:-/home/matolson/ext-valkey}"
for b in ${XV_SPOT_BACKENDS:-postgres sqlite json pathhash search rust-module hash-functions wasm}; do
  d="$OUT/$b"; mkdir -p "$d"
  "$H/matrix/quiet-check.sh" > "$d/quiet-before.txt" 2>&1
  if [ -d "$R/wt/matrix-$b" ]; then
    wt="$R/wt/matrix-$b"
    # XV_SPOT_MATRIX_DIR: use run-matrix's copy of the backend file (paths to
    # branch-only files already rewritten, see run-matrix.sh).
    bf="$wt/bench/backends/$b.sh"
    [ -n "${XV_SPOT_MATRIX_DIR:-}" ] && [ -f "$XV_SPOT_MATRIX_DIR/$b/everysec/backend.sh" ] && bf="$XV_SPOT_MATRIX_DIR/$b/everysec/backend.sh"
    XV_DURABILITY=everysec XV_OPTION_WT="$wt" XV_BACKEND_FILE="$bf" \
      XV_BACKEND_BIN="$wt/target/release/valkey-extenddb" "$H/matrix/spot-check.sh" "$b" "$d" "$RATE" "$SECS" > "$d/run.log" 2>&1
  else
    "$H/matrix/spot-check.sh" "$b" "$d" "$RATE" "$SECS" > "$d/run.log" 2>&1
  fi
  echo "$b rc=$?"
done
