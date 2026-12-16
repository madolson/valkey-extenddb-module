#!/usr/bin/env bash
# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
# ExtendDB RSS under a steady load: loadgen PutItem then GetItem (5,000/s, 60 s each) on
# `bench`, RSS of the valkey-extenddb process every 10 s. Run under up.sh.
set -uo pipefail
LG="$XV_DEPS/target-bench/release/extenddb-bench"
env -u AWS_PROFILE AWS_CONFIG_FILE=/dev/null AWS_SHARED_CREDENTIALS_FILE=/dev/null AWS_CA_BUNDLE="$XV_CA" \
  aws dynamodb create-table --table-name bench --attribute-definitions AttributeName=pk,AttributeType=S \
  --key-schema AttributeName=pk,KeyType=HASH --billing-mode PAY_PER_REQUEST --endpoint-url "$XV_ENDPOINT" --region "$XV_REGION" >/dev/null
pid=$(pgrep -f "valkey-extenddb serve.*$XV_CONFIG" | head -1)
for w in kv/putitem-1kb kv/getitem-1kb kv/getitem-1kb; do
  taskset -c "${XV_LOADGEN_CPUS:-12-15}" "$LG" run --target "$XV_ENDPOINT" --table-name bench --tls-ca-bundle "$XV_CA" --aws-region "$XV_REGION" \
    --workload $w --steps "start=5000,delta=0,n=1,dur=60s" --warmup 1s --keyspace 10000 --metrics-port $((XV_PORT_BASE + 20)) \
    --no-sut-health --no-sut-metrics --no-sut-sampling --output "$XV_STATE/lg-$RANDOM" > /dev/null 2>&1 &
  lp=$!
  while kill -0 $lp 2>/dev/null; do echo "$(date +%T) $w extenddb rss_kb $(ps -o rss= -p $pid)"; sleep 10; done
done
