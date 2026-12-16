# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
# Layout json (option/json): one valkey-json document per item, a Valkey
# Function library (xvjson, loaded by the layout at startup) for atomic writes.
# Module: deps/valkey-json/build/src/libjson.so at the deps/LOCK SHA.
# Layout options: XV_JSON_OPTIONS="update_mode = \"paths\"" etc. are written
# to [storage.valkey.json] after init (see docs/options/json.md). No backend_build:
# run-matrix.sh builds the branch binary, and the Function library is compiled into it.
BACKEND_NAME=json
XV_VALKEY_LAYOUT=json
XV_VALKEY_MODULES="${XV_VALKEY_MODULES:-$XV_DEPS/valkey-json/build/src/libjson.so}"
source "$XV_HARNESS/backends/lib/valkey-common.sh"

eval "_vk_common_init() $(declare -f backend_init | tail -n +2)"
backend_init() {
  _vk_common_init || return
  if [ -n "${XV_JSON_OPTIONS:-}" ]; then
    printf '\n[storage.valkey.json]\n%s\n' "$XV_JSON_OPTIONS" >> "$XV_CONFIG"
  fi
}

