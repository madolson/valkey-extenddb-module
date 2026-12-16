#!/usr/bin/env bash
# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
# Valkey commands per GetItem: PutItem then GetItem at 5,000/s for 20 s (extenddb-bench loadgen),
# INFO commandstats delta per GetItem and Valkey's usec_per_call. Run under up.sh.
set -uo pipefail
LG="$XV_DEPS/target-bench/release/extenddb-bench"
cli() { REDISCLI_AUTH="$XV_STORE_PASSWORD" "${XV_VALKEY_CLI:-$XV_DEPS/valkey/src/valkey-cli}" -p "$XV_STORE_PORT" --no-auth-warning "$@"; }
env -u AWS_PROFILE AWS_CONFIG_FILE=/dev/null AWS_SHARED_CREDENTIALS_FILE=/dev/null AWS_CA_BUNDLE="$XV_CA" \
  aws dynamodb create-table --table-name bench --attribute-definitions AttributeName=pk,AttributeType=S \
  --key-schema AttributeName=pk,KeyType=HASH --billing-mode PAY_PER_REQUEST --endpoint-url "$XV_ENDPOINT" --region "$XV_REGION" >/dev/null
run() { taskset -c "${XV_LOADGEN_CPUS:-12-15}" "$LG" run --target "$XV_ENDPOINT" --table-name bench --tls-ca-bundle "$XV_CA" --aws-region "$XV_REGION" \
    --workload $1 --steps "start=5000,delta=0,n=1,dur=20s" --warmup 1s --keyspace 10000 --metrics-port $((XV_PORT_BASE + 20)) \
    --no-sut-health --no-sut-metrics --no-sut-sampling --output "$XV_STATE/lg-$RANDOM" 2>&1 | grep -o 'response_p50_us[^ ]*\|response_p99_us[^ ]*' | tail -2 | tr '\n' ' '; echo; }
run kv/putitem-1kb > /dev/null
cli CONFIG RESETSTAT > /dev/null
echo "getitem 5000/s 21 s: $(run kv/getitem-1kb)"
cli INFO commandstats | tr -d '\r' | grep cmdstat | sed 's/cmdstat_//; s/,rejected.*//' | awk -F'[:=,]' '{printf "%s calls/op=%.2f usec_per_call=%s\n", $1, $3/105000, $7}'
