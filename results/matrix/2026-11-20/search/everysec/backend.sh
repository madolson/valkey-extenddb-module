# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
#
# Option search: items as HASHes, GSIs/LSIs served by valkey-search.
#
# valkey-search needs glibc 2.38 and GCC 12 runtime, Amazon Linux 2 has glibc
# 2.26, so valkey-server (built from the deps/LOCK valkey SHA) and libsearch.so
# both run in an ubuntu:24.04 container built by deps/build-search.sh. The
# container listens on all interfaces inside its own network namespace only;
# the publish is 127.0.0.1:<port> (same rule as the PostgreSQL backend).
# Everything else (config, durability, password, CPU pinning) matches
# backends/lib/valkey-common.sh.
BACKEND_NAME=search
XV_VALKEY_LAYOUT=search
XV_SEARCH_DEPS="${XV_SEARCH_DEPS:-$XV_ROOT/deps-search}"
XV_SEARCH_IMAGE="${XV_SEARCH_IMAGE:-ubuntu@sha256:b35f8c42edf2f1c13abcb5434d8c2034a3f174a517cf0ca71ff3a1acb8a23640}"
source "$XV_HARNESS/backends/lib/valkey-common.sh"

backend_build() {
  [ -f "$XV_SEARCH_DEPS/valkey-search/.build-release/libsearch.so" ] || \
    "${XV_OPTION_WT:-$XV_REPO}/deps/build-search.sh"
}

backend_start_stores() {
  local sd deps conf
  mkdir -p "$XV_STATE/valkey"
  sd="$(readlink -f "$XV_STATE/valkey")"
  deps="$(readlink -f "$XV_SEARCH_DEPS")"
  [ -f "$deps/valkey-search/.build-release/libsearch.so" ] || die "search: run deps/build-search.sh first"
  conf="$sd/valkey.conf"
  ( umask 077; cat > "$conf" <<CONF
bind * -::*
protected-mode yes
port $XV_STORE_PORT
requirepass $XV_STORE_PASSWORD
dir $sd
appendonly yes
appendfsync $(_vk_fsync)
save ""
maxmemory-policy noeviction
logfile $sd/valkey.log
loadmodule /xv/valkey-search/.build-release/libsearch.so
CONF
  )
  [ -n "${XV_VALKEY_EXTRA_CONF:-}" ] && printf '%s\n' "$XV_VALKEY_EXTRA_CONF" >> "$conf"
  VK_CONTAINER="xv-${XV_STAGE}-vk-$(basename "$XV_STATE" | tr 'A-Z' 'a-z')"
  echo "$VK_CONTAINER" > "$XV_STATE/container"
  docker run -d --name "$VK_CONTAINER" --cpuset-cpus "$XV_SERVER_CPUS" \
    -u "$(id -u):$(id -g)" -p "127.0.0.1:$XV_STORE_PORT:$XV_STORE_PORT" \
    -v "$deps:/xv:ro" -v "$sd:$sd" \
    "$XV_SEARCH_IMAGE" /xv/valkey/src/valkey-server "$conf" >/dev/null
  local i
  for i in $(seq 1 100); do
    [ "$(_vk_cli PING 2>/dev/null)" = PONG ] && return 0
    sleep 0.2
  done
  tail -20 "$sd/valkey.log" >&2
  die "valkey-server (search container) did not start"
}

backend_cpu_sources() {
  echo "cgroup:/sys/fs/cgroup/cpuacct/docker/$(docker inspect -f '{{.Id}}' "$VK_CONTAINER")"
}

backend_stop_stores() {
  [ -n "${VK_CONTAINER:-}" ] || return 0
  _vk_cli SHUTDOWN NOSAVE >/dev/null 2>&1 || true
  docker rm -f "$VK_CONTAINER" >/dev/null 2>&1 || true
}
