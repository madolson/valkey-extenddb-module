# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
#
# Shared start/stop/env for every Valkey backend. A backend file sets
# BACKEND_NAME and XV_VALKEY_LAYOUT (and optionally XV_VALKEY_MODULES, a
# space-separated list of module .so paths, and XV_VALKEY_EXTRA_CONF, lines
# appended to valkey.conf), then sources this file. See bench/README.md.
#
# valkey-server: deps/valkey/src/valkey-server (pinned in deps/LOCK), bound to
# 127.0.0.1 and ::1, protected-mode yes, requirepass from the per-run secret,
# maxmemory-policy noeviction, pinned to XV_SERVER_CPUS.
# --durability everysec (default) = appendonly yes, appendfsync everysec;
# always = appendfsync always.

BACKEND_TEST_NAME="${BACKEND_TEST_NAME:-sqlite}"   # the catalog is SQLite; run-tests knows no valkey
BACKEND_BACKUP_STORE="${BACKEND_BACKUP_STORE:-filesystem}"
XV_VALKEY_SERVER="${XV_VALKEY_SERVER:-$XV_DEPS/valkey/src/valkey-server}"
XV_VALKEY_CLI="${XV_VALKEY_CLI:-$XV_DEPS/valkey/src/valkey-cli}"

backend_default_bin() { echo "$XV_REPO/target/release/valkey-extenddb"; }

_vk_fsync() {
  case "${XV_DURABILITY:-default}" in
    default|everysec) echo everysec ;;
    always) echo always ;;
    *) die "valkey: unknown --durability $XV_DURABILITY" ;;
  esac
}

_vk_cli() { REDISCLI_AUTH="$XV_STORE_PASSWORD" "$XV_VALKEY_CLI" -h 127.0.0.1 -p "$XV_STORE_PORT" --no-auth-warning "$@"; }

backend_start_stores() {
  mkdir -p "$XV_STATE/valkey"
  local conf="$XV_STATE/valkey/valkey.conf" m
  ( umask 077; cat > "$conf" <<CONF
bind 127.0.0.1 -::1
protected-mode yes
port $XV_STORE_PORT
requirepass $XV_STORE_PASSWORD
dir $XV_STATE/valkey
appendonly yes
appendfsync $(_vk_fsync)
save ""
maxmemory-policy noeviction
logfile $XV_STATE/valkey/valkey.log
CONF
  )
  for m in ${XV_VALKEY_MODULES:-}; do echo "loadmodule $m" >> "$conf"; done
  [ -n "${XV_VALKEY_EXTRA_CONF:-}" ] && printf '%s\n' "$XV_VALKEY_EXTRA_CONF" >> "$conf"
  taskset -c "$XV_SERVER_CPUS" "$XV_VALKEY_SERVER" "$conf" &
  VK_PID=$!
  xv_track_pid "$VK_PID"
  local i
  for i in $(seq 1 50); do
    [ "$(_vk_cli PING 2>/dev/null)" = PONG ] && return 0
    kill -0 "$VK_PID" 2>/dev/null || break
    sleep 0.2
  done
  tail -20 "$XV_STATE/valkey/valkey.log" >&2
  die "valkey-server did not start"
}

backend_init() {
  VALKEY_EXTENDDB_URL="redis://:$XV_STORE_PASSWORD@127.0.0.1:$XV_STORE_PORT" VALKEY_EXTENDDB_LAYOUT="$XV_VALKEY_LAYOUT" \
    "$XV_BIN" init --config "$XV_CONFIG" --sqlite-path "$XV_STATE/catalog.sqlite" --bind-addr 127.0.0.1
}

# The password reaches serve through ExtendDB's env layering, never the file.
backend_serve_env() { echo "EXTENDDB__STORAGE__VALKEY__URL=redis://:$XV_STORE_PASSWORD@127.0.0.1:$XV_STORE_PORT"; }

backend_cpu_sources() { echo "pid:$VK_PID"; }

backend_storage_bytes() { _vk_cli INFO memory | tr -d '\r' | awk -F: '$1=="used_memory"{print $2}'; }

backend_durability_json() {
  local aof fs
  aof="$(_vk_cli CONFIG GET appendonly | tail -1)"
  fs="$(_vk_cli CONFIG GET appendfsync | tail -1)"
  jq -n --arg req "${XV_DURABILITY:-default}" --arg aof "$aof" --arg fs "$fs" --arg layout "$XV_VALKEY_LAYOUT" \
    --arg ver "$(_vk_cli INFO server | tr -d '\r' | awk -F: '$1=="valkey_version"{print $2}')" \
    '{requested: $req, valkey_appendonly: $aof, valkey_appendfsync: $fs, valkey_version: $ver, layout: $layout}'
}

backend_stop_stores() {
  [ -n "${VK_PID:-}" ] || return 0
  _vk_cli SHUTDOWN NOSAVE >/dev/null 2>&1 || kill "$VK_PID" 2>/dev/null
  for _ in $(seq 1 40); do kill -0 "$VK_PID" 2>/dev/null || return 0; sleep 0.25; done
  kill -9 "$VK_PID" 2>/dev/null || true
}
