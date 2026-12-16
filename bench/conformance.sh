#!/usr/bin/env bash
# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
#
# bench/conformance.sh --backend <name> --out <dir> [--suites parity,pytest,comprehensive,rust-integration,external]
#                      [--parallel N]   (pytest workers, default 1; comprehensive uses XV_COMPREHENSIVE_PARALLEL, default 8)
#
# Brings up one backend instance (same lib as run.sh), then runs, in order:
#   parity            paritysuite/dynamodb-conformance (vitest JSON reporter)
#   pytest            devtools/run-tests --extenddb --pytest
#   comprehensive     devtools/run-tests --extenddb --comprehensive
#   rust-integration  devtools/run-tests --extenddb --rust-integration
#   external          devtools/run-tests --extenddb --external
# The ExtendDB suites run from a copy of the pinned checkout in the state dir
# (run-tests writes discussions/ and may rewrite the config), with HOME set to
# the state dir so they find the instance's TLS cert. Writes <out>/<suite>.log,
# <out>/parity.json, and <out>/summary.json with pass/fail/skip and wall time
# per suite. XV_TEST_FILTER passes --filter (pytest -k) to run-tests.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

BACKEND="" OUT="" SUITES="parity,pytest,comprehensive,rust-integration,external" PAR="${XV_TEST_PARALLEL:-1}" CPAR="${XV_COMPREHENSIVE_PARALLEL:-8}"
while [ $# -gt 0 ]; do
  case "$1" in
    --backend) BACKEND="$2"; shift 2 ;;
    --out) OUT="$2"; shift 2 ;;
    --suites) SUITES="$2"; shift 2 ;;
    --parallel) PAR="$2"; shift 2 ;;
    -h|--help) sed -n '2,19s/^# \{0,1\}//p' "$0"; exit 0 ;;
    *) die "unknown argument $1" ;;
  esac
done
[ -n "$BACKEND" ] && [ -n "$OUT" ] || die "need --backend and --out"
mkdir -p "$OUT"; OUT="$(cd "$OUT" && pwd)"
xv_load_backend "$BACKEND"
REAL_HOME="$HOME"
VENV="${XV_VENV:-$XV_ROOT/venv}"
NODE_BIN="${XV_NODE_BIN:-$XV_ROOT/tools/node/bin}"
# Which backend run-tests should assume (its --backend gates backend-only tests)
# and where the instance writes backups (EXTENDDB_TEST_BACKUP_STORE).
TEST_BACKEND="${BACKEND_TEST_NAME:-$BACKEND}"
BACKUP_STORE="${BACKEND_BACKUP_STORE:-none}"

trap 'xv_stop' EXIT
xv_make_state
log "backend $BACKEND: starting stores"
backend_start_stores
xv_init
# run-tests restarts the server (daemon mode) unless import/export already
# allow $TMPDIR (/tmp); configure them up front so the instance stays ours.
printf '\n[import]\npaths = ["/tmp"]\n\n[export]\npaths = ["/tmp"]\n' >> "$XV_CONFIG"
# The port goes in the file, not the env: tests that start their own servers
# inherit the env, and EXTENDDB__SERVER__PORT would make them collide with this one.
sed -i "s/^# port = 18443 .*/port = $XV_EXTENDDB_PORT/" "$XV_CONFIG"
grep -q "^port = $XV_EXTENDDB_PORT" "$XV_CONFIG" || die "could not pin the port in $XV_CONFIG"
xv_serve
xv_provision

SUMMARY="[]"
add() { SUMMARY="$(jq -c --argjson e "$1" '. + [$e]' <<<"$SUMMARY")"; }

# pytest's last line: "== 12 failed, 340 passed, 5 skipped, 2 errors in 81.2s =="
pytest_counts() {
  local line
  # run-tests runs the main pytest session first, then small extra sessions
  # (e.g. backup store wire tests); count them all, keep each line.
  line="$(grep -E '^=+ .*(passed|failed|error|skipped).* in [0-9.]+s' "$1" | tr '\n' ' ' || true)"
  local p f s e
  sum() { grep -oE "[0-9]+ $1" <<<"$line" | awk '{s+=$1} END{print s+0}'; }
  p="$(sum passed)" f="$(sum failed)" s="$(sum skipped)" e="$(sum 'errors?')"
  jq -n --arg l "$line" --arg p "${p:-0}" --arg f "${f:-0}" --arg s "${s:-0}" --arg e "${e:-0}" \
    '{passed: ($p|tonumber), failed: ($f|tonumber), skipped: ($s|tonumber), errors: ($e|tonumber), raw: $l}'
}
# cargo test: sum every "test result: ... N passed; M failed; K ignored" line.
cargo_counts() {
  grep -E '^test result:' "$1" | awk '{for(i=1;i<=NF;i++){if($(i+1)~/^passed/)p+=$i; if($(i+1)~/^failed/)f+=$i; if($(i+1)~/^ignored/)s+=$i}} END{printf "{\"passed\":%d,\"failed\":%d,\"skipped\":%d,\"errors\":0}\n",p,f,s}'
}

SRC="$XV_STATE/extenddb-src"
prepare_src() {
  [ -d "$SRC" ] && return 0
  log "copying the pinned ExtendDB checkout for run-tests"
  rsync -a --exclude target --exclude discussions "$XV_DEPS/extenddb/" "$SRC/"
  mkdir -p "$SRC/target/release"
  ln -sf "$XV_BIN" "$SRC/target/release/extenddb"
  # Some suites call `extenddb settings` with the default --config extenddb.toml.
  ln -sf "$XV_CONFIG" "$SRC/extenddb.toml"
}

run_extenddb_suite() {
  local suite="$1" log="$OUT/$1.log" t0 rc=0
  prepare_src
  log "suite $suite"
  t0=$(date +%s)
  ( cd "$SRC" && env -u AWS_ACCESS_KEY_ID -u AWS_SECRET_ACCESS_KEY -u AWS_PROFILE HOME="$XV_STATE" CARGO_HOME="${CARGO_HOME:-$REAL_HOME/.cargo}" RUSTUP_HOME="${RUSTUP_HOME:-$REAL_HOME/.rustup}" \
      CARGO_TARGET_DIR="$XV_ROOT/cache/target-extenddb-tests" \
      PATH="$VENV/bin:$REAL_HOME/.cargo/bin:$PATH" \
      EXTENDDB_TEST_ENDPOINT="https://localhost:$XV_EXTENDDB_PORT" \
      EXTENDDB_ADMIN_PASSWORD="$XV_ADMIN_PASSWORD" EXTENDDB_ADMIN_USER=admin \
      EXTENDDB_TEST_BACKUP_STORE="$BACKUP_STORE" \
      $(declare -F backend_test_env >/dev/null && backend_test_env) \
      taskset -c "$XV_LOADGEN_CPUS" devtools/run-tests --extenddb "--$suite" --backend "$TEST_BACKEND" \
        --config "$XV_CONFIG" --release ${XV_TEST_FILTER:+--filter "$XV_TEST_FILTER"} $([ "$suite" = pytest ] && echo "--parallel=$PAR") $([ "$suite" = comprehensive ] && echo "--parallel=$CPAR") \
  ) > "$log" 2>&1 || rc=$?
  local counts
  case "$suite" in
    rust-integration) counts="$(cargo_counts "$log")" ;;
    external) counts="$(jq -n --arg t "$(grep -E 'Tests run:|BUILD|passed|failed' "$log" | tail -3 | tr '\n' ' ')" '{raw: $t}')" ;;
    *) counts="$(pytest_counts "$log")" ;;
  esac
  add "$(jq -c --arg s "$suite" --argjson c "$counts" --argjson rc "$rc" --argjson w "$(( $(date +%s) - t0 ))" \
    '{suite: $s, exit: $rc, wall_secs: $w} + $c' <<<'{}')"
  log "suite $suite: exit $rc, $(jq -c . <<<"$counts")"
}

run_parity() {
  local dir="$XV_STATE/parity" t0 rc=0
  log "suite parity"
  rsync -a "$XV_DEPS/dynamodb-conformance/" "$dir/"
  # As paritysuite's scripts/run-extenddb.sh:153 does before a run.
  xv_extenddb settings --config "$XV_CONFIG" set control_plane_delay_seconds 0 >/dev/null 2>&1 || true
  t0=$(date +%s)
  ( cd "$dir" && env PATH="$NODE_BIN:$PATH" DYNAMODB_ENDPOINT="https://127.0.0.1:$XV_EXTENDDB_PORT" \
      NODE_EXTRA_CA_CERTS="$XV_CA" AWS_REGION="$XV_REGION" \
      taskset -c "$XV_LOADGEN_CPUS" npx vitest run --reporter=json --outputFile="$OUT/parity.json" ) \
      > "$OUT/parity.log" 2>&1 || rc=$?
  local c='{}'
  [ -f "$OUT/parity.json" ] && c="$(jq -c '{passed: .numPassedTests, failed: .numFailedTests, skipped: (.numPendingTests + .numTodoTests), total: .numTotalTests}' "$OUT/parity.json")"
  add "$(jq -c --argjson c "$c" --argjson rc "$rc" --argjson w "$(( $(date +%s) - t0 ))" \
    '{suite: "parity", exit: $rc, wall_secs: $w} + $c' <<<'{}')"
  log "suite parity: exit $rc, $c"
}

IFS=',' read -r -a SL <<<"$SUITES"
for s in "${SL[@]}"; do
  case "$s" in
    parity) run_parity ;;
    pytest|comprehensive|rust-integration|external) run_extenddb_suite "$s" ;;
    *) die "unknown suite $s" ;;
  esac
done

"$XV_HARNESS/redact.sh" "$OUT"/*.log
jq -n --arg b "$BACKEND" --arg bin "$XV_BIN" --arg sha "$(sha256sum "$XV_BIN" | cut -d' ' -f1)" \
  --arg tb "$TEST_BACKEND" --arg bs "$BACKUP_STORE" --argjson s "$SUMMARY" \
  --arg lock "$(grep '|' "$XV_REPO/deps/LOCK" | grep -v '^#')" --arg date "$(date -u +%FT%TZ)" \
  '{backend: $b, binary: $bin, binary_sha256: $sha, run_tests_backend: $tb, backup_store: $bs, finished_utc: $date,
    deps_lock: $lock, suites: $s}' > "$OUT/summary.json"
jq -r '"| Suite | Exit | Passed | Failed | Skipped | Errors | Wall s |", "|---|---|---|---|---|---|---|",
  (.suites[] | "| \(.suite) | \(.exit) | \(.passed // "-") | \(.failed // "-") | \(.skipped // "-") | \(.errors // "-") | \(.wall_secs) |")' \
  "$OUT/summary.json" | tee "$OUT/summary.md"
