# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
# Option wasm: SQLite catalog; PutItem/DeleteItem/UpdateItem run inside Valkey
# in the xvwasm module's WASM scripting engine (crates/wasm), GetItem is GET.
# XV_WASM_ENGINE=wasm (wasmtime, default) | wasmi | native (same logic compiled
# into the module) picks where the item-write code runs.
BACKEND_NAME=wasm
XV_VALKEY_LAYOUT=wasm
_XW_ROOT="${XV_OPTION_WT:-$XV_REPO}"
XV_WASM_ENGINE="${XV_WASM_ENGINE:-wasm}"
XV_WASM_GUEST="${XV_WASM_GUEST:-$_XW_ROOT/crates/wasm/target/wasm32-wasip1/release/xv_wasm_guest.wasm}"
XV_VALKEY_MODULES="${XV_VALKEY_MODULES:-$_XW_ROOT/crates/wasm/target/release/libxv_wasm_engine.so}"
source "$XV_HARNESS/backends/lib/valkey-common.sh"

# Guest (wasm32-wasip1) and module, from the branch worktree. rustup target
# wasm32-wasip1 is required (rustup target add wasm32-wasip1).
backend_build() {
  ( cd "$_XW_ROOT/crates/wasm" \
    && CARGO_TARGET_DIR=target cargo build -q --release -p xv-wasm-guest --target wasm32-wasip1 \
    && CARGO_TARGET_DIR=target cargo build -q --release -p xv-wasm-engine )
}

eval "_vk_common_serve_env() $(declare -f backend_serve_env | tail -n +2)"
backend_serve_env() { _vk_common_serve_env; echo "XV_WASM_ENGINE=$XV_WASM_ENGINE XV_WASM_GUEST=$XV_WASM_GUEST"; }

eval "_vk_common_init() $(declare -f backend_init | tail -n +2)"
backend_init() { XV_WASM_ENGINE="$XV_WASM_ENGINE" XV_WASM_GUEST="$XV_WASM_GUEST" _vk_common_init; }

eval "_vk_common_durability_json() $(declare -f backend_durability_json | tail -n +2)"
backend_durability_json() { _vk_common_durability_json | jq --arg e "$XV_WASM_ENGINE" '. + {wasm_engine: $e}'; }
