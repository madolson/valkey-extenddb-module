#!/usr/bin/env bash
# Synthesis spot check of one option backend, using the binary and backend file bench-matrix built.
# Usage: XV_PORT_BASE=20800 tools/synthesis_spot.sh <option> <probe> [valkey-cli command ...]
set -euo pipefail
opt=$1 probe=$2; shift 2
export XV_STAGE=synthesis XV_PORT_BASE="${XV_PORT_BASE:-20800}" XV_SERVER_CPUS="${XV_SERVER_CPUS:-0-7}"
export XV_OPTION_WT="$HOME/ext-valkey/wt/matrix-$opt" XV_BACKEND_FILE="$HOME/ext-valkey/wt/matrix-$opt/bench/backends/$opt.sh"
export XV_BACKEND_BIN="$XV_OPTION_WT/target/release/valkey-extenddb"
source "$(dirname "${BASH_SOURCE[0]}")/../bench/lib.sh"
xv_load_backend "$opt"
trap 'xv_stop' EXIT
xv_up >/dev/null 2>&1 || { tail -30 "$XV_STATE/serve.log" >&2; exit 1; }
echo "## $opt binary $(sha256sum "$XV_BIN" | cut -c1-12) $("$XV_BIN" version | head -1)"
"$HOME/ext-valkey/venv/bin/python3" -I "$(dirname "${BASH_SOURCE[0]}")/synthesis_spot.py" "$probe"
cli() { REDISCLI_AUTH="$XV_STORE_PASSWORD" "$HOME/ext-valkey/deps/valkey/src/valkey-cli" -h 127.0.0.1 -p "$XV_STORE_PORT" "$@"; }
echo "## keyspace"; cli INFO keyspace | grep -a db
for cmd in "$@"; do echo "\$ valkey-cli $cmd"; eval "cli $cmd" 2>&1 | head -12; done
echo "## listeners"; ss -ltnp 2>/dev/null | grep -E ":($XV_EXTENDDB_PORT|$XV_STORE_PORT) " | awk '{print $4, $6}'
