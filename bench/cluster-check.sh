#!/usr/bin/env bash
# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
# 3-primary local cluster on 20040-20042, valkey-extenddb layout=unsupported with cluster=true.
set -uo pipefail
cd /home/matolson/ext-valkey/wt/main
source bench/lib.sh
XV_PORT_BASE=20020; XV_EXTENDDB_PORT=20030; XV_SERVER_CPUS=8-15
xv_make_state
D=$XV_DEPS/valkey/src; P=$XV_STORE_PASSWORD
for p in 20040 20041 20042; do
  mkdir -p $XV_STATE/n$p
  ( umask 077; printf 'bind 127.0.0.1 -::1\nprotected-mode yes\nport %s\nrequirepass %s\nmasterauth %s\ncluster-enabled yes\ncluster-config-file nodes.conf\ndir %s\nsave ""\nappendonly no\n' $p $P $P $XV_STATE/n$p > $XV_STATE/n$p/v.conf )
  taskset -c 8-15 $D/valkey-server $XV_STATE/n$p/v.conf > $XV_STATE/n$p/log 2>&1 & echo $! >> $XV_STATE/pids
done
sleep 1
REDISCLI_AUTH=$P $D/valkey-cli --no-auth-warning --cluster create 127.0.0.1:20040 127.0.0.1:20041 127.0.0.1:20042 --cluster-yes | tail -2
sleep 2
XV_BIN=$XV_REPO/target/release/valkey-extenddb
backend_init() { VALKEY_EXTENDDB_URL="redis://127.0.0.1:20040" VALKEY_EXTENDDB_LAYOUT=unsupported "$XV_BIN" init --config "$XV_CONFIG" --sqlite-path "$XV_STATE/catalog.sqlite" --bind-addr 127.0.0.1; }
BACKEND_NAME=cluster-check
xv_init
sed -i 's/^# cluster = false/cluster = true/; s|^# cluster_urls = \[\]|cluster_urls = ["redis://127.0.0.1:20041", "redis://127.0.0.1:20042"]|' $XV_CONFIG
backend_serve_env() { echo "EXTENDDB__STORAGE__VALKEY__URL=redis://:$P@127.0.0.1:20040"; }
# cluster_urls need the password too; pass them by env as well.
sed -i "s|^cluster_urls = .*|cluster_urls = []|" $XV_CONFIG
xv_serve || { for p in $(cat $XV_STATE/pids); do kill $p; done; exit 1; }; xv_provision
echo "## [storage.valkey]"; sed -n '/^\[storage.valkey\]/,/^\[/p' $XV_CONFIG | grep -v '^#\|^$\|^\[auth'
echo "## serve log"; grep -a 'valkey connected' $XV_STATE/serve.log | sed 's/\x1b\[[0-9;]*m//g'
echo "## CLUSTER INFO"; REDISCLI_AUTH=$P $D/valkey-cli --no-auth-warning -p 20040 CLUSTER INFO | grep -E 'cluster_state|cluster_known_nodes|slots_assigned'
echo '$ aws dynamodb list-tables'; xv_aws list-tables
for pid in $(cat $XV_STATE/pids); do kill $pid 2>/dev/null; done; sleep 1; rm -rf $XV_STATE
