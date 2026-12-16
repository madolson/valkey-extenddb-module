#!/usr/bin/env bash
# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
#
# bench/matrix/spot-check.sh <backend> <out dir> [rate] [secs]
#
# Independent cross-check of one harness number: brings the backend up the
# same way run.sh does (same CPU sets, durability from XV_DURABILITY), creates
# extenddb-bench's own `bench` table (pk S) and runs extenddb-bench's loadgen
# (deps/LOCK pin, a different driver from xvbench) for kv/putitem-1kb at one
# fixed rate. Compare its p50/p99 with the harness's kv/putitem-1kb step at the
# same rate. Branch backends need XV_BACKEND_FILE, XV_BACKEND_BIN, XV_OPTION_WT.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../lib.sh"
BACKEND="$1" OUT="$2" RATE="${3:-3500}" SECS="${4:-30}"
LG="${XV_LOADGEN_BIN:-$XV_DEPS/target-bench/release/extenddb-bench}"
mkdir -p "$OUT"; OUT="$(cd "$OUT" && pwd)"
export XV_DURABILITY="${XV_DURABILITY:-default}"
xv_load_backend "$BACKEND"
trap 'xv_stop' EXIT
xv_up
xv_aws create-table --table-name bench --attribute-definitions AttributeName=pk,AttributeType=S \
  --key-schema AttributeName=pk,KeyType=HASH --billing-mode PAY_PER_REQUEST >/dev/null
for _ in $(seq 1 60); do
  [ "$(xv_aws describe-table --table-name bench --query Table.TableStatus --output text)" = ACTIVE ] && break; sleep 1
done
log "loadgen kv/putitem-1kb ${RATE}/s x ${SECS}s"
taskset -c "$XV_LOADGEN_CPUS" "$LG" run --target "$XV_ENDPOINT" --table-name bench --tls-ca-bundle "$XV_CA" \
  --aws-region "$XV_REGION" --workload kv/putitem-1kb --steps "${RATE}x${SECS}s" --warmup 10s \
  --keyspace 100000 --metrics-port $((XV_PORT_BASE + 20)) --no-sut-health --no-sut-metrics --no-sut-sampling --output "$OUT/loadgen" > "$OUT/loadgen.log" 2>&1 \
  || log "loadgen exited non-zero"
jq -n --arg b "$BACKEND" --arg r "$RATE" --arg s "$SECS" --arg d "$XV_DURABILITY" --arg bin "$(sha256sum "$XV_BIN" | cut -c1-16)" \
  '{backend: $b, rate: ($r|tonumber), secs: ($s|tonumber), durability: $d, binary_sha256_prefix: $bin}' > "$OUT/spot.json"
