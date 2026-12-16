#!/usr/bin/env bash
# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
# module-native on a 3-shard cluster: a table with a GSI, a stream and TTL; counters, Query,
# stream records, a two-item TWI, where its keys live, DeleteTable cleanup.
set -uo pipefail
H="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../../bench" && pwd)"
source "$H/lib.sh"
xv_load_backend module-native-cluster
trap "xv_stop" EXIT
export XV_TTL_SWEEP_SECS=2
UPLOG="$XV_ROOT/logs/r4-up-$$.log"; xv_up > "$UPLOG" 2>&1 || { tail -20 "$UPLOG"; exit 1; }
cli() { local p="$1"; shift; REDISCLI_AUTH="$XV_STORE_PASSWORD" "$XV_VALKEY_CLI" -p "$p" --no-auth-warning "$@"; }
xs() { env -u AWS_PROFILE -u AWS_SESSION_TOKEN AWS_CONFIG_FILE=/dev/null AWS_SHARED_CREDENTIALS_FILE=/dev/null AWS_EC2_METADATA_DISABLED=true AWS_CA_BUNDLE="$XV_CA" aws dynamodbstreams "$@" --endpoint-url "$XV_ENDPOINT" --region "$XV_REGION"; }
A() { echo "\$ aws dynamodb $1 ..." >&2; xv_aws "$@" 2>&1; }
A create-table --table-name tbl1 --attribute-definitions AttributeName=pk,AttributeType=S AttributeName=g,AttributeType=S --key-schema AttributeName=pk,KeyType=HASH --billing-mode PAY_PER_REQUEST --global-secondary-indexes "IndexName=by_g,KeySchema=[{AttributeName=g,KeyType=HASH}],Projection={ProjectionType=ALL}" --stream-specification StreamEnabled=true,StreamViewType=NEW_AND_OLD_IMAGES --query TableDescription.TableStatus
for i in 1 2 3 4 5; do A put-item --table-name tbl1 --item "{\"pk\":{\"S\":\"k$i\"},\"g\":{\"S\":\"x\"},\"ttl\":{\"N\":\"1\"}}"; done
A query --table-name tbl1 --index-name by_g --key-condition-expression "g = :g" --expression-attribute-values '{":g":{"S":"x"}}' --query Count
A describe-table --table-name tbl1 --query "Table.[ItemCount,TableSizeBytes]" --output text
A update-time-to-live --table-name tbl1 --time-to-live-specification Enabled=true,AttributeName=ttl --output text
arn=$(xv_aws describe-table --table-name tbl1 --query Table.LatestStreamArn --output text)
n=0
for s in $(xs describe-stream --stream-arn "$arn" --query "StreamDescription.Shards[].ShardId" --output text 2>/dev/null); do
  it=$(xs get-shard-iterator --stream-arn "$arn" --shard-id "$s" --shard-iterator-type TRIM_HORIZON --query ShardIterator --output text)
  c=$(xs get-records --shard-iterator "$it" --query "length(Records)"); n=$((n + c))
done
echo "stream records: $n"
A transact-write-items --transact-items '[{"Put":{"TableName":"tbl1","Item":{"pk":{"S":"a"}}}},{"Put":{"TableName":"tbl1","Item":{"pk":{"S":"b"}}}}]' && echo "twi ok"
for _ in $(seq 1 30); do c=$(xv_aws scan --table-name tbl1 --query Count); [ "$c" = 2 ] && break; sleep 1; done
echo "scan after TTL sweep: $c (5 expired items, 2 TWI items)"
echo "## keys per node (catalog keys {c} omitted)"
for p in $(seq "$XV_STORE_PORT" $((XV_STORE_PORT + 2))); do cli "$p" --scan | grep -v ':c:{c}:' | sort | sed "s/^/$p /"; echo "$p catalog keys: $(cli "$p" --scan | grep -c ':c:{c}:')"; done
A delete-table --table-name tbl1 --query TableDescription.TableStatus
sleep 3
echo "## keys after DeleteTable (catalog omitted)"
for p in $(seq "$XV_STORE_PORT" $((XV_STORE_PORT + 2))); do cli "$p" --scan | grep -v ':c:{c}:' | sort | sed "s/^/$p /"; done
grep -ai 'error\|panic' "$XV_STATE/serve.log" | head -5
true
