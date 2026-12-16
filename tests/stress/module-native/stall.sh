#!/usr/bin/env bash
# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
# Criterion 5 driver, run under up.sh: loadgen GetItem at 1000/s on `bench` for the whole test,
# stall.py's phases on `big`, then each phase's loadgen steps (10 s windows inside the phase).
set -euo pipefail
D="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
OUT="${XV_STALL_OUT:?}"; mkdir -p "$OUT"
LG="$XV_DEPS/target-bench/release/extenddb-bench"
env -u AWS_PROFILE AWS_CONFIG_FILE=/dev/null AWS_SHARED_CREDENTIALS_FILE=/dev/null AWS_CA_BUNDLE="$XV_CA" \
  aws dynamodb create-table --table-name bench --attribute-definitions AttributeName=pk,AttributeType=S \
  --key-schema AttributeName=pk,KeyType=HASH --billing-mode PAY_PER_REQUEST --endpoint-url "$XV_ENDPOINT" --region "$XV_REGION" >/dev/null
export XV_STALL_PHASES="$OUT/phases.json"
python3_bin="$HOME/ext-valkey/venv/bin/python"
# Load first (stall.py loads `big` before its phases): start the loadgen once the load is done.
"$python3_bin" -u -I "$D/stall.py" > "$OUT/stall.txt" 2>&1 &
SP=$!
until grep -q '^loaded' "$OUT/stall.txt" 2>/dev/null || ! kill -0 $SP 2>/dev/null; do sleep 1; done
taskset -c "${XV_LOADGEN_CPUS:-16-19}" "$LG" run --target "$XV_ENDPOINT" --table-name bench --tls-ca-bundle "$XV_CA" \
  --aws-region "$XV_REGION" --workload kv/getitem-1kb --steps "start=1000,delta=0,n=${XV_STALL_STEPS:-60},dur=10s" --warmup 2s \
  --keyspace 10000 --metrics-port $((XV_PORT_BASE + 20)) --no-sut-health --no-sut-metrics --no-sut-sampling \
  --output "$OUT/loadgen" > "$OUT/loadgen.log" 2>&1 &
LP=$!
wait $SP; wait $LP || true
"$python3_bin" -I - "$OUT" <<'PY' | tee -a "$OUT/stall.txt"
import datetime, json, sys
out = sys.argv[1]
ph = json.load(open(f"{out}/phases.json"))
steps = json.load(open(f"{out}/loadgen/sweep.json"))
ts = lambda s: datetime.datetime.fromisoformat(s.replace("Z", "+00:00")[:26] + "+00:00").timestamp()
for p in ph:
    inside = [s for s in steps if ts(s["measure_started_at"]) >= p["start"] - 10 and ts(s["measure_started_at"]) <= p["end"]]
    if not inside:
        print(f"{p['phase']:12} loadgen GetItem: no 10 s step overlaps the phase"); continue
    r = [s["response_time"] for s in inside]
    print(f"{p['phase']:12} loadgen GetItem 1000/s, {len(inside)} steps overlapping: p50 max {max(x['p50_us'] for x in r)/1000:.2f} ms, "
          f"p99 max {max(x['p99_us'] for x in r)/1000:.2f} ms, max {max(x['max_us'] for x in r)/1000:.2f} ms, "
          f"errors {sum(s['failed_total'] for s in inside)}")
PY
