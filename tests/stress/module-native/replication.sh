#!/usr/bin/env bash
# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
# Replication and AOF determinism of the module-native write paths (table
# state counters, TTL index, epoch sequence numbers, bounded steps): run the
# engine tests against a primary with a replica, then compare every key's
# DUMP on the replica, and on the primary after an AOF rewrite and restart.
# env: XV_PORT_BASE (default 21040; primary base+14, replica base+15).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
P1=$(( ${XV_PORT_BASE:-21040} + 14 )); P2=$(( P1 + 1 ))
SERVER="${XV_VALKEY_SERVER:-$HOME/ext-valkey/deps/valkey/src/valkey-server}"
CLI="${XV_VALKEY_CLI:-$HOME/ext-valkey/deps/valkey/src/valkey-cli}"
DIR="$(mktemp -d)"; PASS="$(head -c 24 /dev/urandom | od -An -tx1 | tr -d ' \n')"
MOD="$ROOT/target/release/libxv_ddb_module.so"
cd "$ROOT"; CARGO_TARGET_DIR=target cargo build -q --release -p xv-ddb-module
conf() { mkdir -p "$DIR/$1"; ( umask 077; printf 'bind 127.0.0.1 -::1\nprotected-mode yes\nport %s\nrequirepass %s\nmasterauth %s\ndir %s\nsave ""\nappendonly yes\nappendfsync everysec\nmaxmemory-policy noeviction\nloadmodule %s\nlogfile %s/valkey.log\n%s\n' \
  "$2" "$PASS" "$PASS" "$DIR/$1" "$MOD" "$DIR/$1" "${3:-}" > "$DIR/$1/valkey.conf" ); }
conf p "$P1"; conf r "$P2" "replicaof 127.0.0.1 $P1"
PIDS=()
start() { taskset -c "${XV_SERVER_CPUS:-0-3}" "$SERVER" "$DIR/$1/valkey.conf" & PIDS+=($!); }
trap 'for p in "${PIDS[@]}"; do kill $p 2>/dev/null || true; done; wait 2>/dev/null; rm -rf "$DIR"' EXIT
c() { local port=$1; shift; REDISCLI_AUTH="$PASS" "$CLI" --no-auth-warning -p "$port" "$@"; }
start p
for _ in $(seq 50); do [ "$(c $P1 PING 2>/dev/null)" = PONG ] && break; sleep 0.1; done
start r
for _ in $(seq 100); do [ "$(c $P2 INFO replication 2>/dev/null | tr -d '\r' | awk -F: '$1=="master_link_status"{print $2}')" = up ] && break; sleep 0.1; done
XV_TEST_VALKEY_URL="redis://:$PASS@127.0.0.1:$P1" CARGO_TARGET_DIR=target cargo test -q --release -p extenddb-storage-valkey --test engine -- --test-threads=1 2>&1 | grep "test result"
for _ in $(seq 100); do [ "$(c $P2 INFO replication 2>/dev/null | tr -d '\r' | awk -F: '$1=="master_link_status"{print $2}')" = up ] && break; sleep 0.1; done
c $P1 WAIT 1 5000 >/dev/null
digest() { python3 "$ROOT/tests/stress/module-native/digest.py" "$1" "$PASS"; }
digest $P1 > "$DIR/p.txt"; digest $P2 > "$DIR/r.txt"
echo "keys on primary: $(wc -l < "$DIR/p.txt")"
if cmp -s "$DIR/p.txt" "$DIR/r.txt"; then echo "PASS replica DUMP of every key equals the primary's"; else echo "FAIL replica differs"; diff "$DIR/p.txt" "$DIR/r.txt" | head; fi
c $P1 BGREWRITEAOF >/dev/null; sleep 1
for _ in $(seq 50); do [ "$(c $P1 INFO persistence | tr -d '\r' | awk -F: '$1=="aof_rewrite_in_progress"{print $2}')" = 0 ] && break; sleep 0.2; done
c $P1 SHUTDOWN SAVE 2>/dev/null || true; sleep 0.5; start p
for _ in $(seq 50); do [ "$(c $P1 PING 2>/dev/null)" = PONG ] && break; sleep 0.1; done
for _ in $(seq 50); do [ "$(c $P1 INFO persistence | tr -d '\r' | awk -F: '$1=="loading"{print $2}')" = 0 ] && break; sleep 0.1; done
digest $P1 > "$DIR/p2.txt"
EK=$(printf xvddb:epoch | od -An -tx1 | tr -d " \n"); grep -v "^$EK " "$DIR/p.txt" > "$DIR/p.f"; grep -v "^$EK " "$DIR/p2.txt" > "$DIR/p2.f"
if cmp -s "$DIR/p.f" "$DIR/p2.f"; then echo "PASS primary after AOF rewrite and restart equals before (epoch key aside)"; else echo "FAIL AOF reload differs"; diff "$DIR/p.f" "$DIR/p2.f" | head; fi
