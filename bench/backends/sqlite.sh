# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
#
# SQLite backend: no external store. ExtendDB opens the file itself with
# PRAGMA journal_mode=WAL and synchronous=NORMAL, hard-coded at
# extenddb@2ef5613:crates/storage-sqlite/src/sqlite_util.rs:24,27, so
# --durability cannot change it; it is recorded as is.

BACKEND_NAME=sqlite
# For bench/conformance.sh: run-tests --backend value, and where backups go.
BACKEND_TEST_NAME=sqlite
BACKEND_BACKUP_STORE=filesystem

backend_default_bin() { echo "$XV_DEPS/bin/extenddb-sqlite"; }

backend_start_stores() {
  case "${XV_DURABILITY:-default}" in
    default) ;;
    *) log "sqlite: --durability $XV_DURABILITY ignored (WAL + synchronous=NORMAL is fixed in ExtendDB)" ;;
  esac
}

backend_init() {
  "$XV_BIN" init --config "$XV_CONFIG" --sqlite-path "$XV_STATE/data.sqlite" --bind-addr 127.0.0.1
}

backend_cpu_sources() { :; }   # the store runs inside the ExtendDB process

backend_storage_bytes() {
  # Main file plus WAL; the WAL holds pages not yet checkpointed.
  local total=0 f
  for f in "$XV_STATE"/data.sqlite "$XV_STATE"/data.sqlite-wal; do
    [ -f "$f" ] && total=$((total + $(stat -c %s "$f")))
  done
  echo "$total"
}

backend_durability_json() {
  jq -n --arg req "${XV_DURABILITY:-default}" \
    '{requested: $req, sqlite_journal_mode: "WAL", sqlite_synchronous: "NORMAL",
      source: "extenddb@2ef5613:crates/storage-sqlite/src/sqlite_util.rs:24,27 (hard-coded)"}'
}

backend_stop_stores() { :; }
