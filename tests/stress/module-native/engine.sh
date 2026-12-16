#!/usr/bin/env bash
# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
# Engine tests (4a-4e) for the module-native engine against a private
# valkey-server with the xvddb module: crates/storage-valkey/tests/engine.rs.
# usage: tests/stress/module-native/engine.sh [cargo test filter]
# env: XV_PORT_BASE (default 21040; Valkey on base+13), XV_SERVER_CPUS, XV_VALKEY_SERVER.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
PORT=$(( ${XV_PORT_BASE:-21040} + 13 ))
SERVER="${XV_VALKEY_SERVER:-$HOME/ext-valkey/deps/valkey/src/valkey-server}"
DIR="$(mktemp -d)"
PASS="$(head -c 24 /dev/urandom | od -An -tx1 | tr -d ' \n')"
cd "$ROOT"; T="${CARGO_TARGET_DIR:-target}"
CARGO_TARGET_DIR="$T" cargo build -q --release -p xv-ddb-module
( umask 077; printf 'bind 127.0.0.1 -::1\nprotected-mode yes\nport %s\nrequirepass %s\ndir %s\nsave ""\nappendonly no\nmaxmemory-policy noeviction\nloadmodule %s\nlogfile %s/valkey.log\n' \
  "$PORT" "$PASS" "$DIR" "$ROOT/$T/release/libxv_ddb_module.so" "$DIR" > "$DIR/valkey.conf" )
taskset -c "${XV_SERVER_CPUS:-0-3}" "$SERVER" "$DIR/valkey.conf" &
VK=$!
trap 'kill $VK 2>/dev/null; wait $VK 2>/dev/null; rm -rf "$DIR"' EXIT
for _ in $(seq 50); do (exec 3<>/dev/tcp/127.0.0.1/$PORT) 2>/dev/null && break; sleep 0.1; done
XV_TEST_VALKEY_URL="redis://:$PASS@127.0.0.1:$PORT" CARGO_TARGET_DIR="$T" \
  cargo test --release -p extenddb-storage-valkey --test "${XV_TEST_FILE:-engine}" -- --nocapture --test-threads=1 "$@"
