#!/usr/bin/env bash
# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
# Criterion 7: used_memory per kv item, the smoke dataset's kv group (xvbench setup, 1000-byte
# val + pk + cnt), exactly as bench/run.sh computes storage_bytes_per_kv_item. Run under up.sh.
# XV_MEM_ITEMS (default 10000, the smoke profile) sets --kv-items.
set -euo pipefail
cli() { REDISCLI_AUTH="$XV_STORE_PASSWORD" "$XV_DEPS/valkey/src/valkey-cli" -p "$XV_STORE_PORT" --no-auth-warning "$@"; }
used() { cli INFO memory | tr -d '\r' | awk -F: '$1=="used_memory"{print $2}'; }
n="${XV_MEM_ITEMS:-10000}"
s0="$(used)"
"${XV_DRIVER:-$HOME/ext-valkey/wt/main/bench/driver/target/release/xvbench}" setup --group kv --kv-items "$n" >/dev/null
sleep 2
s1="$(used)"
echo "kv items $n: used_memory $s0 -> $s1, $(( (s1 - s0) / n )) B/item"
cli --scan --count 1000 | head -3 | while read -r k; do echo "key ${k}: MEMORY USAGE $(cli MEMORY USAGE "$k")"; done
