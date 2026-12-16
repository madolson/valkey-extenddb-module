#!/usr/bin/env bash
# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
# docs/02 section 2 example: table pk (S), sk (N), one GSI, streams on;
# PutItem {pk: "u#1", sk: 42, a: "x"}; then what is in Valkey (valkey-cli).
set -euo pipefail
H="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../../bench" && pwd)"
source "$H/lib.sh"
xv_load_backend module-native
trap 'xv_stop' EXIT
xv_up >/dev/null 2>&1 || { cat "$XV_STATE/serve.log" >&2; exit 1; }
cli() { echo "127.0.0.1:$XV_STORE_PORT> $*"; REDISCLI_AUTH="$XV_STORE_PASSWORD" "$XV_DEPS/valkey/src/valkey-cli" --no-auth-warning -p "$XV_STORE_PORT" "$@"; }
echo "\$ aws dynamodb create-table --table-name demo (pk S HASH, sk N RANGE, GSI by_a on a, stream NEW_AND_OLD_IMAGES) --query TableDescription.TableId"
xv_aws create-table --table-name demo --attribute-definitions AttributeName=pk,AttributeType=S AttributeName=sk,AttributeType=N AttributeName=a,AttributeType=S \
  --key-schema AttributeName=pk,KeyType=HASH AttributeName=sk,KeyType=RANGE --billing-mode PAY_PER_REQUEST \
  --global-secondary-indexes 'IndexName=by_a,KeySchema=[{AttributeName=a,KeyType=HASH}],Projection={ProjectionType=ALL}' \
  --stream-specification StreamEnabled=true,StreamViewType=NEW_AND_OLD_IMAGES --query TableDescription.TableId
xv_aws wait table-exists --table-name demo
echo '$ aws dynamodb put-item --table-name demo --item {"pk":{"S":"u#1"},"sk":{"N":"42"},"a":{"S":"x"}}'
xv_aws put-item --table-name demo --item '{"pk":{"S":"u#1"},"sk":{"N":"42"},"a":{"S":"x"}}'
cli --scan
echo; echo "## every key, binary-safe (Python repr of the bytes)"
"$HOME/ext-valkey/venv/bin/python" -I - "$XV_STORE_PORT" "$XV_STORE_PASSWORD" <<'PY'
import socket, sys
port, pw = int(sys.argv[1]), sys.argv[2]
s = socket.create_connection(("127.0.0.1", port)); f = s.makefile("rb")
def cmd(*a):
    out = b"*%d\r\n" % len(a)
    for x in a:
        x = x if isinstance(x, bytes) else str(x).encode()
        out += b"$%d\r\n%s\r\n" % (len(x), x)
    s.sendall(out); return read()
def read():
    line = f.readline(); t, r = line[:1], line[1:-2]
    if t == b"+": return r.decode()
    if t == b":": return int(r)
    if t == b"-": return "(error) " + r.decode()
    if t == b"$":
        n = int(r); return None if n < 0 else f.read(n + 2)[:-2]
    if t == b"*":
        n = int(r); return None if n < 0 else [read() for _ in range(n)]
cmd("AUTH", pw)
cur, keys = b"0", []
while True:
    cur, ks = cmd("SCAN", cur, "COUNT", 100); keys += ks
    if cur == b"0": break
for k in sorted(keys):
    print(f"\nkey  {k!r}")
    print(f"     TYPE {cmd('TYPE', k)}   MEMORY USAGE {cmd('MEMORY', 'USAGE', k)}   DDB.INFO {cmd('DDB.INFO', k)}")
    d = cmd("DUMP", k)
    print(f"     DUMP ({len(d)} bytes) {d[:160]!r}{'...' if len(d) > 160 else ''}")
PY
