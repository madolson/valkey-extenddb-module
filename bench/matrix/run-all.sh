#!/usr/bin/env bash
# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
#
# bench/matrix/run-all.sh <out dir> <plan file>
#
# Serial driver for the bench-matrix stage. Each plan line is
#   <label> <backend[@branch]> <durability> <workloads|all>
# and becomes one bench/run-matrix.sh call (one backend). Before each line it
# records quiet-check.sh output; the noise sampler runs for the whole plan.
# Raw results land in <out>/<backend>/<label>/.
set -uo pipefail
H="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="$1" PLAN="$2"
mkdir -p "$OUT/.tmp"
OUT="$(cd "$OUT" && pwd)"
python3 -I "$H/matrix/noise-sampler.py" $$ "xv-${XV_STAGE:-core}" "$OUT/noise.jsonl" 5 &
SAMPLER=$!
trap 'kill $SAMPLER 2>/dev/null' EXIT
echo "sampler $SAMPLER" >> "$OUT/progress.log"
while read -r label spec dur wl; do
  case "$label" in ''|'#'*) continue ;; esac
  name="${spec%%@*}" dest="$OUT/$name/$label"
  if [ -f "$dest/meta.json" ]; then echo "skip $label $spec (done)" >> "$OUT/progress.log"; continue; fi
  mkdir -p "$dest"
  "$H/matrix/quiet-check.sh" > "$dest/quiet-before.txt" 2>&1
  args=(--profile full --durability "$dur" --out "$OUT/.tmp/$name-$label")
  [ "$wl" = all ] || args+=(--workloads "$wl")
  t0=$(date +%s)
  echo "$(date -u +%FT%TZ) start $label $spec $dur $wl" >> "$OUT/progress.log"
  "$H/run-matrix.sh" "${args[@]}" "$spec" > "$dest/matrix.log" 2>&1; rc=$?
  t1=$(date +%s)
  if [ -d "$OUT/.tmp/$name-$label/$name" ]; then
    cp -a "$OUT/.tmp/$name-$label/$name/." "$dest/" && rm -rf "$OUT/.tmp/$name-$label"
  fi
  jq -n --arg l "$label" --arg s "$spec" --arg d "$dur" --arg w "$wl" --argjson t0 "$t0" --argjson t1 "$t1" --argjson rc "$rc" \
    '{label: $l, spec: $s, durability: $d, workloads: $w, start: $t0, end: $t1, rc: $rc}' > "$dest/window.json"
  echo "$(date -u +%FT%TZ) end $label $spec rc=$rc $((t1 - t0))s" >> "$OUT/progress.log"
done < "$PLAN"
