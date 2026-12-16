# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
#
# Shared helpers for run.sh, conformance.sh and run-matrix.sh. Sourced, not run.
# The contract a backend file implements is in bench/README.md.

XV_ROOT="${XV_ROOT:-/home/matolson/ext-valkey}"
XV_DEPS="${XV_DEPS:-$XV_ROOT/deps}"
XV_HARNESS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
XV_REPO="$(cd "$XV_HARNESS/.." && pwd)"
# Port block of the calling stage: ExtendDB on base+10, stores from base+11.
XV_PORT_BASE="${XV_PORT_BASE:-20000}"
XV_STAGE="${XV_STAGE:-core}"
# Server (ExtendDB + stores) and load generator run on disjoint CPU sets.
XV_SERVER_CPUS="${XV_SERVER_CPUS:-0-7}"
XV_LOADGEN_CPUS="${XV_LOADGEN_CPUS:-16-31}"
XV_DRIVER="${XV_DRIVER:-$XV_HARNESS/driver/target/release/xvbench}"
XV_EXTENDDB_PORT=$((XV_PORT_BASE + 10))
XV_STORE_PORT=$((XV_PORT_BASE + 11))
XV_STORE_PORT2=$((XV_PORT_BASE + 12))
XV_ACCOUNT_ID=200000000001
XV_REGION=us-east-1

log() { printf '>>> [%s] %s\n' "$(date -u +%H:%M:%S)" "$*" >&2; }
die() { printf 'xv: %s\n' "$*" >&2; exit 1; }
rand_hex() { openssl rand -hex "${1:-16}"; }

# Records every PID this harness starts, so cleanup kills only those.
xv_track_pid() { echo "$1" >> "$XV_STATE/pids"; }

xv_load_backend() {
  local name="$1" file="${XV_BACKEND_FILE:-$XV_HARNESS/backends/$1.sh}"
  [ -f "$file" ] || die "no backend file $file"
  # shellcheck source=/dev/null
  source "$file"
  [ "$BACKEND_NAME" = "$name" ] || die "$file sets BACKEND_NAME=$BACKEND_NAME, expected $name"
  XV_BIN="${XV_BACKEND_BIN:-$(backend_default_bin)}"
  [ -x "$XV_BIN" ] || die "backend binary $XV_BIN is missing; run deps/build.sh or set XV_BACKEND_BIN"
}

xv_make_state() {
  local root="${XV_STATE_ROOT:-$XV_ROOT/state/bench-$XV_STAGE}"
  mkdir -p "$root"
  XV_STATE="$(mktemp -d "$root/run-XXXXXX")"
  chmod 700 "$XV_STATE"
  XV_CONFIG="$XV_STATE/extenddb.toml"
  XV_CA="$XV_STATE/.extenddb/tls/cert.pem"
  : > "$XV_STATE/pids"
  umask 077
  # Per-run secrets; never in the repo.
  cat > "$XV_STATE/secrets" <<EOF
XV_ADMIN_PASSWORD=$(rand_hex 24)
XV_STORE_PASSWORD=$(rand_hex 16)
XV_APP_PASSWORD=$(rand_hex 16)
EOF
  umask 022
  # shellcheck source=/dev/null
  source "$XV_STATE/secrets"
  export XV_STATE XV_CONFIG XV_CA
}

# Run an extenddb subcommand with the isolated state dir as HOME.
xv_extenddb() {
  env HOME="$XV_STATE" EXTENDDB__SERVER__PORT="$XV_EXTENDDB_PORT" "$XV_BIN" "$@"
}

xv_init() {
  log "extenddb init ($BACKEND_NAME) in $XV_STATE"
  ( cd "$XV_STATE" && export HOME="$XV_STATE" EXTENDDB__SERVER__PORT="$XV_EXTENDDB_PORT" EXTENDDB_ADMIN_USER=admin EXTENDDB_ADMIN_PASSWORD="$XV_ADMIN_PASSWORD" && backend_init ) \
    > "$XV_STATE/init.log" 2>&1 || { tail -30 "$XV_STATE/init.log" >&2; die "init failed"; }
  chmod 600 "$XV_CONFIG"
}

xv_serve() {
  log "serving on 127.0.0.1:$XV_EXTENDDB_PORT (cpus $XV_SERVER_CPUS)"
  ( cd "$XV_STATE" && exec env HOME="$XV_STATE" EXTENDDB__SERVER__PORT="$XV_EXTENDDB_PORT" \
      $(declare -F backend_serve_env >/dev/null && backend_serve_env) \
      taskset -c "$XV_SERVER_CPUS" "$XV_BIN" serve --foreground --config "$XV_CONFIG" ) \
      > "$XV_STATE/serve.log" 2>&1 &
  XV_SERVER_PID=$!
  xv_track_pid "$XV_SERVER_PID"
  local i
  for i in $(seq 1 120); do
    if curl -fsS --cacert "$XV_CA" "https://127.0.0.1:$XV_EXTENDDB_PORT/health" >/dev/null 2>&1; then
      return 0
    fi
    kill -0 "$XV_SERVER_PID" 2>/dev/null || break
    sleep 0.5
  done
  tail -30 "$XV_STATE/serve.log" >&2
  die "ExtendDB did not become healthy"
}

xv_manage() {
  env HOME="$XV_STATE" EXTENDDB_PASSWORD="$XV_ADMIN_PASSWORD" EXTENDDB__SERVER__PORT="$XV_EXTENDDB_PORT" \
    "$XV_BIN" manage --user admin --config "$XV_CONFIG" "$@"
}

# Bench account, IAM user with dynamodb:*, and an access key in $XV_STATE/key.json.
xv_provision() {
  xv_manage create-account --account-id "$XV_ACCOUNT_ID" --account-name bench >/dev/null
  xv_manage create-user --account-id "$XV_ACCOUNT_ID" --user-name bench >/dev/null 2>&1
  ( umask 077; xv_manage create-access-key --account-id "$XV_ACCOUNT_ID" --user-name bench > "$XV_STATE/key.json" )
  xv_manage put-user-policy --account-id "$XV_ACCOUNT_ID" --user-name bench --policy-name full-access \
    --policy-document '{"Version":"2012-10-17","Statement":[{"Effect":"Allow","Action":"dynamodb:*","Resource":"*"}]}' >/dev/null
  AWS_ACCESS_KEY_ID="$(jq -r .access_key_id "$XV_STATE/key.json")"
  AWS_SECRET_ACCESS_KEY="$(jq -r .secret_access_key "$XV_STATE/key.json")"
  [ -n "$AWS_ACCESS_KEY_ID" ] && [ "$AWS_ACCESS_KEY_ID" != null ] || die "no access key"
  export AWS_ACCESS_KEY_ID AWS_SECRET_ACCESS_KEY AWS_REGION="$XV_REGION"
  export XV_ENDPOINT="https://127.0.0.1:$XV_EXTENDDB_PORT" XV_CA_BUNDLE="$XV_CA"
}

# AWS CLI as a plain DynamoDB client: no profile, no IMDS, our CA.
xv_aws() {
  env -u AWS_PROFILE -u AWS_SESSION_TOKEN AWS_CONFIG_FILE=/dev/null AWS_SHARED_CREDENTIALS_FILE=/dev/null \
    AWS_EC2_METADATA_DISABLED=true AWS_CA_BUNDLE="$XV_CA" \
    aws dynamodb "$@" --endpoint-url "$XV_ENDPOINT" --region "$XV_REGION"
}

xv_stop() {
  set +e
  if [ -n "${XV_SERVER_PID:-}" ] && kill -0 "$XV_SERVER_PID" 2>/dev/null; then
    kill "$XV_SERVER_PID"
    for _ in $(seq 1 40); do kill -0 "$XV_SERVER_PID" 2>/dev/null || break; sleep 0.25; done
    kill -9 "$XV_SERVER_PID" 2>/dev/null
  fi
  declare -F backend_stop_stores >/dev/null && backend_stop_stores
  if [ "${XV_KEEP_STATE:-0}" != 1 ] && [ -n "${XV_STATE:-}" ] && [ -d "$XV_STATE" ]; then
    rm -rf "$XV_STATE"
  fi
  set -e
}

# Bring up stores + ExtendDB + bench credentials. Caller sets the EXIT trap.
xv_up() {
  xv_make_state
  log "backend $BACKEND_NAME: starting stores"
  backend_start_stores
  xv_init
  xv_serve
  xv_provision
}

xv_sha() { git -C "$1" rev-parse HEAD 2>/dev/null || echo unknown; }
