#!/usr/bin/env bash
# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
# bench/summarize.sh <run dir>: summary.md from a run's JSON files.
set -euo pipefail
D="$1"
jq -r '"# \(.backend) \(.profile)\n\nStarted \(.started_utc), wall \(.wall_secs) s, server CPUs \(.cpu_pinning.server), loadgen CPUs \(.cpu_pinning.loadgen).\nDurability: \(.durability | tostring)\n\nUptime before: \(.uptime_before)\nUptime after: \(.uptime_after)\n"' "$D/meta.json"
jq -r '"Storage per kv item (1 KB value): \(.storage_bytes_per_kv_item | floor) bytes (\(.kv.items) items).\n"' "$D/setup.json"
echo "| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |"
echo "|---|---|---|---|---|---|---|---|---|---|---|---|"
for f in "$D"/*-*.json; do
  case "$f" in */meta.json|*/setup.json|*/reference-rates.json) continue ;; esac
  jq -r '
    def r(x): if x == null then "-" elif (x|type) == "number" then (x*100|round/100|tostring) else (x|tostring) end;
    def kn: if .knee_rps == null then "none passed" elif .knee_is_lower_bound then ">= \(r(.knee_rps))" else "\(r(.knee_rps)) (< \(r(.knee_upper_bound_rps)))" end;
    . as $d | .steps[] | "| \($d.workload) | \($d|kn) | \(.phase) | \(r(.offered_rps)) | \(r(.achieved_rps)) | \(r(.p50_ms)) | \(r(.p99_ms)) | \(r(.p999_ms)) | \(.errors|to_entries|map("\(.key)=\(.value)")|join(" ")) | \(.expected|to_entries|map("\(.key)=\(.value)")|join(" ")) | \(r(.cpu_secs_per_1k_ops)) | \(.pass) |"' "$f"
done
