# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
# Option hash-functions-eval: the hash-functions layout calling its Lua code
# with EVALSHA instead of FCALL, against a Valkey with the ElastiCache
# serverless restrictions emulated (conf/serverless-emulation.conf: no FCALL,
# FUNCTION, KEYS, WAIT, CONFIG, DEBUG, MODULE).
BACKEND_NAME=hash-functions-eval
XV_VALKEY_LAYOUT=hash-functions-eval
XV_VALKEY_EXTRA_CONF="$(grep -v '^#' "/home/matolson/ext-valkey/wt/matrix-hash-functions-eval/bench/backends/conf/serverless-emulation.conf")"
backend_build() { (cd "${XV_OPTION_WT:-$XV_REPO}" && cargo build --release -p valkey-extenddb); }
source "$XV_HARNESS/backends/lib/valkey-common.sh"

# CONFIG is gone: report durability from INFO persistence (aof_enabled) and the
# valkey.conf this harness wrote (INFO does not show appendfsync).
backend_durability_json() {
  local aof fs
  aof="$(_vk_cli INFO persistence | tr -d '\r' | awk -F: '$1=="aof_enabled"{print ($2==1?"yes":"no")}')"
  fs="$(awk '$1=="appendfsync"{print $2}' "$XV_STATE/valkey/valkey.conf")"
  jq -n --arg req "${XV_DURABILITY:-default}" --arg aof "$aof" --arg fs "$fs" --arg layout "$XV_VALKEY_LAYOUT" \
    --arg ver "$(_vk_cli INFO server | tr -d '\r' | awk -F: '$1=="valkey_version"{print $2}')" \
    '{requested: $req, valkey_appendonly: $aof, valkey_appendfsync: $fs, appendfsync_source: "valkey.conf (CONFIG renamed)", valkey_version: $ver, layout: $layout, serverless_emulation: true}'
}
