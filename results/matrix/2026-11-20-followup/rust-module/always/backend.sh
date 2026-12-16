# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
# Option rust-module: items in the xvddb Valkey module (crates/xv-ddb-module),
# one native key per partition, conditions and updates evaluated in Valkey.
BACKEND_NAME=rust-module
XV_VALKEY_LAYOUT=rust-module
_rm_root="${XV_OPTION_WT:-$XV_REPO}"
XV_VALKEY_MODULES="$_rm_root/target/release/libxv_ddb_module.so"
backend_build() {
  ( cd "$_rm_root" && CARGO_TARGET_DIR="$_rm_root/target" cargo build -q --release -p xv-ddb-module )
}
source "$XV_HARNESS/backends/lib/valkey-common.sh"
