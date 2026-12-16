# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
# Option pathhash: one Valkey 9.2 PATHHash per DynamoDB partition (docs/options/pathhash.md).
# The Lua library is compiled into the binary and loaded at startup (FUNCTION LOAD REPLACE),
# so there is nothing extra to build. Layout knobs (optional, for measurements):
#   XV_PATHHASH_BUCKETS (64), XV_PATHHASH_HASH_ONLY (bucket | per-key)
BACKEND_NAME=pathhash
XV_VALKEY_LAYOUT=pathhash
source "$XV_HARNESS/backends/lib/valkey-common.sh"
backend_serve_env() {
  echo "EXTENDDB__STORAGE__VALKEY__URL=redis://:$XV_STORE_PASSWORD@127.0.0.1:$XV_STORE_PORT"
  [ -n "${XV_PATHHASH_BUCKETS:-}" ] && echo "VALKEY_EXTENDDB_PATHHASH_BUCKETS=$XV_PATHHASH_BUCKETS"
  [ -n "${XV_PATHHASH_HASH_ONLY:-}" ] && echo "VALKEY_EXTENDDB_PATHHASH_HASH_ONLY=$XV_PATHHASH_HASH_ONLY"
  return 0
}
