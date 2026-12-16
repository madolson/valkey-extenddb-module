# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
# module-native on a 3-shard Valkey cluster: 3 primaries (XV_STORE_PORT..+2) and one replica each
# (XV_STORE_PORT+3..+5), cluster bus on port+30, every node bound to loopback, AOF as the
# standalone backend. Cluster layout: one slot per table (xv_ddb_proto::table_slot), the catalog
# in slot {c}. XV_CLUSTER_REPLICAS=0 starts the primaries only.
source "$XV_HARNESS/backends/module-native.sh"
BACKEND_NAME=module-native-cluster

_mnc_ports() { local i n=$((3 * (1 + ${XV_CLUSTER_REPLICAS:-1}))); for i in $(seq 0 $((n - 1))); do echo $((XV_STORE_PORT + i)); done; }
_mnc_cli() { local port="$1"; shift; REDISCLI_AUTH="$XV_STORE_PASSWORD" "$XV_VALKEY_CLI" -h 127.0.0.1 -p "$port" --no-auth-warning "$@"; }
_vk_cli() { _mnc_cli "$XV_STORE_PORT" "$@"; }

backend_start_stores() {
  local port conf m pids=()
  for port in $(_mnc_ports); do
    mkdir -p "$XV_STATE/valkey-$port"
    conf="$XV_STATE/valkey-$port/valkey.conf"
    ( umask 077; cat > "$conf" <<CONF
bind 127.0.0.1 -::1
protected-mode yes
port $port
cluster-port $((port + 30))
cluster-enabled yes
cluster-config-file nodes.conf
cluster-node-timeout 3000
requirepass $XV_STORE_PASSWORD
masterauth $XV_STORE_PASSWORD
dir $XV_STATE/valkey-$port
appendonly yes
appendfsync $(_vk_fsync)
save ""
maxmemory-policy noeviction
logfile $XV_STATE/valkey-$port/valkey.log
CONF
    )
    for m in ${XV_VALKEY_MODULES:-}; do echo "loadmodule $m" >> "$conf"; done
    [ -n "${XV_VALKEY_EXTRA_CONF:-}" ] && printf '%s\n' "$XV_VALKEY_EXTRA_CONF" >> "$conf"
    taskset -c "$XV_SERVER_CPUS" "$XV_VALKEY_SERVER" "$conf" &
    pids+=($!)
    xv_track_pid "$!"
    echo "$port $!" >> "$XV_STATE/cluster-pids"
  done
  VK_PID="${pids[0]}"
  for port in $(_mnc_ports); do
    for _ in $(seq 1 50); do [ "$(_mnc_cli "$port" PING 2>/dev/null)" = PONG ] && break; sleep 0.2; done
  done
  local nodes=() r=1
  [ "${XV_CLUSTER_REPLICAS:-1}" = 0 ] && r=0
  for port in $(_mnc_ports); do nodes+=("127.0.0.1:$port"); done
  REDISCLI_AUTH="$XV_STORE_PASSWORD" "$XV_VALKEY_CLI" --no-auth-warning --cluster create "${nodes[@]}" --cluster-replicas "$r" --cluster-yes > "$XV_STATE/cluster-create.log" 2>&1 \
    || { cat "$XV_STATE/cluster-create.log" >&2; die "cluster create failed"; }
  for _ in $(seq 1 100); do
    _mnc_cli "$XV_STORE_PORT" CLUSTER INFO | grep -q 'cluster_state:ok' && break
    sleep 0.2
  done
  # Replicas in sync before anything writes.
  for port in $(_mnc_ports | tail -n +4); do
    for _ in $(seq 1 100); do _mnc_cli "$port" INFO replication | grep -q 'master_link_status:up' && break; sleep 0.2; done
  done
}

eval "_mnc_init() $(declare -f backend_init | tail -n +2 | sed 's|#catalog_sync=|#cluster=true\&catalog_sync=|')"
backend_init() {
  _mnc_init || return
  # The serve URL comes from the env (no options), so the cluster flag goes in the file.
  if grep -q '^cluster = ' "$XV_CONFIG"; then sed -i 's/^cluster = .*/cluster = true/' "$XV_CONFIG"
  elif grep -q '^# cluster = false' "$XV_CONFIG"; then sed -i 's/^# cluster = false/cluster = true/' "$XV_CONFIG"
  else sed -i 's/^\[storage.valkey\]$/[storage.valkey]\ncluster = true/' "$XV_CONFIG"; fi
  grep -q '^cluster = true' "$XV_CONFIG" || die "could not set cluster = true in $XV_CONFIG"
}

backend_cpu_sources() { local port pid; while read -r port pid; do echo "pid:$pid"; done < "$XV_STATE/cluster-pids"; }

backend_storage_bytes() {
  local port t=0 b
  for port in $(_mnc_ports | head -3); do
    b="$(_mnc_cli "$port" INFO memory | tr -d '\r' | awk -F: '$1=="used_memory"{print $2}')"; t=$((t + b))
  done
  echo "$t"
}

backend_stop_stores() {
  [ -f "${XV_STATE:-/nonexistent}/cluster-pids" ] || return 0
  local port pid
  while read -r port pid; do _mnc_cli "$port" SHUTDOWN NOSAVE >/dev/null 2>&1 || kill "$pid" 2>/dev/null; done < "$XV_STATE/cluster-pids"
  while read -r port pid; do
    for _ in $(seq 1 40); do kill -0 "$pid" 2>/dev/null || break; sleep 0.25; done
    kill -9 "$pid" 2>/dev/null || true
  done < "$XV_STATE/cluster-pids"
}

