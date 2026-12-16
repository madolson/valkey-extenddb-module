# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
# Option module-native: every piece of state (catalog, IAM, table metadata,
# items) in the xvddb Valkey module; crates/storage-valkey, no SQLite.
BACKEND_NAME=module-native
XV_VALKEY_LAYOUT=module-native
_mn_root="${XV_OPTION_WT:-$XV_REPO}"
# The binary installs the native backend only with XV_BACKEND=native (crates/valkey-extenddb/src/main.rs);
# export it so every harness path (run-matrix passes the raw binary) gets the native backend.
export XV_BACKEND=native
XV_VALKEY_MODULES="$_mn_root/target/release/libxv_ddb_module.so"
backend_build() {
  ( cd "$_mn_root" && CARGO_TARGET_DIR="$_mn_root/target" cargo build -q --release -p xv-ddb-module -p valkey-extenddb )
}
source "$XV_HARNESS/backends/lib/valkey-common.sh"

# Exported here, not in backend_default_bin: xv_load_backend calls that in a command
# substitution, so an export there was lost and the wrapper fell back to this worktree's
# target/release whatever XV_OPTION_WT said.
XV_NATIVE_BIN="${XV_NATIVE_BIN:-$_mn_root/target/release/valkey-extenddb}"; export XV_NATIVE_BIN
backend_default_bin() { echo "$XV_HARNESS/backends/lib/valkey-extenddb-native"; }

# No --sqlite-path: the catalog is in Valkey. Conformance runs write no
# catalog barrier (catalog_sync = "none" in the generated section; the lead
# measures the barrier's cost separately). XV_CATALOG_SYNC overrides.
backend_init() {
  VALKEY_EXTENDDB_URL="redis://:$XV_STORE_PASSWORD@127.0.0.1:$XV_STORE_PORT#catalog_sync=${XV_CATALOG_SYNC:-none}" \
    "$XV_BIN" init --config "$XV_CONFIG" --bind-addr 127.0.0.1 || return
  # No database file to put a default backup root beside: configure one.
  ( umask 077; mkdir -p "$XV_STATE/backups" )
  printf '\n[backup.store]\nkind = "filesystem"\n\n[backup.store.filesystem]\npath = "%s"\n' "$XV_STATE/backups" >> "$XV_CONFIG"
  # Optional: the client's multiplexed connection count (default 4), for a connection-bound check.
  if [ -n "${XV_MN_CONNECTIONS:-}" ]; then
    sed -i "s/^catalog_sync = \(.*\)$/catalog_sync = \1\nconnections = $XV_MN_CONNECTIONS/" "$XV_CONFIG"
    grep -q "^connections = $XV_MN_CONNECTIONS" "$XV_CONFIG" || die "could not set connections in $XV_CONFIG"
  fi
}

# Commands the suites run (`extenddb settings`, ...) read the catalog too.
backend_test_env() { echo "EXTENDDB__STORAGE__VALKEY__URL=redis://:$XV_STORE_PASSWORD@127.0.0.1:$XV_STORE_PORT"; }
