# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
# Hybrid native-engine: every engine trait from crates/storage-valkey (module-native),
# SQLite catalog/credentials/bootstrapper (crates/valkey-extenddb-storage layout native-engine).
BACKEND_NAME=native-engine
XV_VALKEY_LAYOUT=native-engine
_rm_root="${XV_OPTION_WT:-$XV_REPO}"
XV_VALKEY_MODULES="$_rm_root/target/release/libxv_ddb_module.so"
backend_build() {
  ( cd "$_rm_root" && CARGO_TARGET_DIR="$_rm_root/target" cargo build -q --release -p xv-ddb-module )
}
source "$XV_HARNESS/backends/lib/valkey-common.sh"
