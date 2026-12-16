# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
# module-native plus one async replica (same appendfsync, on XV_STORE_PORT2) and the failover
# mitigation on: catalog_sync = "replica" (WAIT 1 + WAITAOF 1 0 after catalog writes) and
# data_sync_replicas = 1 (WAIT 1 after every item write, in the same round trip).
source "$XV_HARNESS/backends/module-native.sh"
BACKEND_NAME=module-native-replica

eval "_mnr_primary_start() $(declare -f backend_start_stores | tail -n +2)"
eval "_mnr_primary_stop() $(declare -f backend_stop_stores | tail -n +2)"
eval "_mnr_init() $(declare -f backend_init | tail -n +2)"

backend_start_stores() {
  _mnr_primary_start
  mkdir -p "$XV_STATE/valkey-replica"
  local conf="$XV_STATE/valkey-replica/valkey.conf" m
  ( umask 077; sed -e "s/^port .*/port $XV_STORE_PORT2/" -e "s|^dir .*|dir $XV_STATE/valkey-replica|" \
      -e "s|^logfile .*|logfile $XV_STATE/valkey-replica/valkey.log|" "$XV_STATE/valkey/valkey.conf" > "$conf"
    printf 'replicaof 127.0.0.1 %s\nmasterauth %s\n' "$XV_STORE_PORT" "$XV_STORE_PASSWORD" >> "$conf" )
  taskset -c "$XV_SERVER_CPUS" "$XV_VALKEY_SERVER" "$conf" &
  VKR_PID=$!
  xv_track_pid "$VKR_PID"
  local i
  for i in $(seq 1 100); do
    REDISCLI_AUTH="$XV_STORE_PASSWORD" "$XV_VALKEY_CLI" -p "$XV_STORE_PORT2" --no-auth-warning INFO replication 2>/dev/null \
      | grep -q 'master_link_status:up' && return 0
    sleep 0.2
  done
  die "replica did not sync"
}

backend_init() {
  XV_CATALOG_SYNC=replica _mnr_init || return
  # WAIT blocks its connection until a replica acks (about 5 ms under always), and the client
  # multiplexes requests per connection, so throughput is capped near connections / WAIT time:
  # give this variant 64 connections (XV_REPLICA_CONNECTIONS).
  sed -i "s/^catalog_sync = .*/catalog_sync = \"replica\"\ndata_sync_replicas = 1\nconnections = ${XV_REPLICA_CONNECTIONS:-64}/" "$XV_CONFIG"
  grep -q '^data_sync_replicas = 1' "$XV_CONFIG" || die "could not set data_sync in $XV_CONFIG"
}

backend_stop_stores() {
  if [ -n "${VKR_PID:-}" ]; then
    REDISCLI_AUTH="$XV_STORE_PASSWORD" "$XV_VALKEY_CLI" -p "$XV_STORE_PORT2" --no-auth-warning SHUTDOWN NOSAVE >/dev/null 2>&1 || kill "$VKR_PID" 2>/dev/null
  fi
  _mnr_primary_stop
}
