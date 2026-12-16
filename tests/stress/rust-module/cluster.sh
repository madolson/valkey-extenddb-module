#!/usr/bin/env bash
# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
# 3-primary local cluster on 20490-20492 with the xvddb module, valkey-extenddb
# (layout rust-module, cluster = true) on 20480; then runs cluster.py.
set -uo pipefail
R="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$R"
source bench/lib.sh
XV_STAGE=rust-module; XV_PORT_BASE=20470; XV_EXTENDDB_PORT=20480; XV_SERVER_CPUS="${XV_SERVER_CPUS:-8-11}"
xv_make_state
D=$XV_DEPS/valkey/src; P=$XV_STORE_PASSWORD; M=$R/target/release/libxv_ddb_module.so
for p in 20490 20491 20492; do
  mkdir -p $XV_STATE/n$p
  ( umask 077; printf 'bind 127.0.0.1 -::1\nprotected-mode yes\nport %s\nrequirepass %s\nmasterauth %s\ncluster-enabled yes\ncluster-config-file nodes.conf\ndir %s\nsave ""\nappendonly yes\nloadmodule %s\n' $p $P $P $XV_STATE/n$p $M > $XV_STATE/n$p/v.conf )
  taskset -c "$XV_SERVER_CPUS" $D/valkey-server $XV_STATE/n$p/v.conf > $XV_STATE/n$p/log 2>&1 & echo $! >> $XV_STATE/pids
done
cleanup() { for pid in $(cat $XV_STATE/pids 2>/dev/null); do kill $pid 2>/dev/null; done; xv_stop >/dev/null 2>&1; sleep 1; [ -n "${XV_KEEP_STATE:-}" ] || rm -rf $XV_STATE; }
trap cleanup EXIT
sleep 1
REDISCLI_AUTH=$P $D/valkey-cli --no-auth-warning --cluster create 127.0.0.1:20490 127.0.0.1:20491 127.0.0.1:20492 --cluster-yes | tail -2
sleep 2
XV_BIN=$XV_REPO/target/release/valkey-extenddb
backend_init() { VALKEY_EXTENDDB_URL="redis://127.0.0.1:20490" VALKEY_EXTENDDB_LAYOUT=rust-module "$XV_BIN" init --config "$XV_CONFIG" --sqlite-path "$XV_STATE/catalog.sqlite" --bind-addr 127.0.0.1; }
BACKEND_NAME=rust-module-cluster
xv_init
sed -i 's/^# cluster = false/cluster = true/' $XV_CONFIG
backend_serve_env() { echo "EXTENDDB__STORAGE__VALKEY__URL=redis://:$P@127.0.0.1:20490"; }
xv_serve || { tail -20 $XV_STATE/serve.log; exit 1; }; xv_provision
echo "## [storage.valkey]"; sed -n '/^\[storage.valkey\]/,/^\[/p' $XV_CONFIG | grep -v '^#\|^$\|^\[auth'
echo "## CLUSTER INFO"; REDISCLI_AUTH=$P $D/valkey-cli --no-auth-warning -p 20490 CLUSTER INFO | grep -E 'cluster_state|cluster_known_nodes|slots_assigned'
export XV_ENDPOINT XV_CA XV_REGION XV_STATE XV_STORE_PASSWORD=$P XV_VALKEY_CLI=$D/valkey-cli
~/ext-valkey/venv/bin/python -I tests/stress/rust-module/cluster.py
