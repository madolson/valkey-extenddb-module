#!/usr/bin/env bash
# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
# bench/demo-hybrid.sh [backend]: start valkey-extenddb (default layout
# valkey-unsupported), then call it with the AWS CLI over SigV4: ListTables,
# CreateTable, ListTables, PutItem. Prints the session.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
xv_load_backend "${1:-valkey-unsupported}"
trap 'xv_stop' EXIT
xv_up >/dev/null 2>&1 || { cat "$XV_STATE/serve.log" >&2; exit 1; }
echo "## $("$XV_BIN" version | head -1) backend=$BACKEND_NAME"
grep -A12 '^\[storage\]' "$XV_CONFIG" | grep -v '^#\|^$'
echo; echo "## serve log (Valkey connect line)"
grep -a -i 'valkey connected\|storage:' "$XV_STATE/serve.log" | sed 's/\x1b\[[0-9;]*m//g' | head -3
run() { echo; echo "\$ aws dynamodb $*"; xv_aws "$@" 2>&1 || true; }
run list-tables
run create-table --table-name demo --attribute-definitions AttributeName=pk,AttributeType=S \
  --key-schema AttributeName=pk,KeyType=HASH --billing-mode PAY_PER_REQUEST --query 'TableDescription.[TableName,TableStatus]'
run list-tables
xv_aws wait table-exists --table-name demo
run put-item --table-name demo --item '{"pk":{"S":"a"}}'
echo; echo "## listeners"; ss -ltnp 2>/dev/null | grep -E ":($XV_EXTENDDB_PORT|$XV_STORE_PORT) " | awk '{print $4, $6}'
