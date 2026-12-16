#!/usr/bin/env bash
# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
# D1 with and without the replica mitigation, PutItem 1 KB through extenddb-bench's loadgen at
# fixed rates (run under up.sh with XV_DURABILITY=always; XV_BACKEND_NAME picks the variant).
set -euo pipefail
OUT="${XV_RB_OUT:?}"; mkdir -p "$OUT"
env -u AWS_PROFILE AWS_CONFIG_FILE=/dev/null AWS_SHARED_CREDENTIALS_FILE=/dev/null AWS_CA_BUNDLE="$XV_CA" \
  aws dynamodb create-table --table-name bench --attribute-definitions AttributeName=pk,AttributeType=S \
  --key-schema AttributeName=pk,KeyType=HASH --billing-mode PAY_PER_REQUEST --endpoint-url "$XV_ENDPOINT" --region "$XV_REGION" >/dev/null
sleep 2
taskset -c "${XV_LOADGEN_CPUS:-0-7}" "$XV_DEPS/target-bench/release/extenddb-bench" run --target "$XV_ENDPOINT" --table-name bench \
  --tls-ca-bundle "$XV_CA" --aws-region "$XV_REGION" --workload kv/putitem-1kb --steps "${XV_RB_STEPS:-1000x10s,3500x10s,7000x10s,10500x10s}" \
  --warmup 5s --keyspace 100000 --metrics-port $((XV_PORT_BASE + 20)) --no-sut-health --no-sut-metrics --no-sut-sampling \
  --output "$OUT/loadgen" > "$OUT/loadgen.log" 2>&1 || true
python3 - "$OUT" <<'PY'
import json, sys
for s in json.load(open(f"{sys.argv[1]}/loadgen/sweep.json")):
    r = s["response_time"]
    print(f"{s['step_target_rps']:>6}/s achieved {s['achieved_rps']:.0f} p50 {r['p50_us']/1000:.2f} p99 {r['p99_us']/1000:.2f} max {r['max_us']/1000:.1f} ms failed {s['failed_total']} {s['verdict']}")
PY
