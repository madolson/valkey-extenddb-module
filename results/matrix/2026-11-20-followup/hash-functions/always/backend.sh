# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
# Option hash-functions: core Valkey only (HASH, sorted sets, one Function
# library loaded by the layout at startup). No modules.
BACKEND_NAME=hash-functions
XV_VALKEY_LAYOUT=hash-functions
backend_build() { (cd "${XV_OPTION_WT:-$XV_REPO}" && cargo build --release -p valkey-extenddb); }
source "$XV_HARNESS/backends/lib/valkey-common.sh"
