#!/usr/bin/env bash
# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
#
# bench/run.sh --backend <name> --profile <smoke|full> --out <dir>
#              [--durability <everysec|always>] [--workloads w1,w2] [--calibrate]
#
# Starts the backend's stores and ExtendDB (isolated state dir, server pinned
# to XV_SERVER_CPUS), loads the seeded dataset, runs the workload set with the
# driver pinned to XV_LOADGEN_CPUS, stops everything it started, and writes
# per-workload JSON, setup.json, meta.json and summary.md into --out.
#
# --calibrate (PostgreSQL only, by convention) runs a knee search from scratch
# first and writes <out>/reference-rates.json; copy it to
# bench/reference-rates.json to change the rates every backend uses. Its fixed
# steps run after the overload of the knee search (PostgreSQL's async GSI queue
# and table bloat do not recover), so follow it with a normal full run and
# use that one as the baseline.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

BACKEND="" PROFILE="" OUT="" DURABILITY="default" WORKLOADS="" CALIBRATE=0
while [ $# -gt 0 ]; do
  case "$1" in
    --backend) BACKEND="$2"; shift 2 ;;
    --profile) PROFILE="$2"; shift 2 ;;
    --out) OUT="$2"; shift 2 ;;
    --durability) DURABILITY="$2"; shift 2 ;;
    --workloads) WORKLOADS="$2"; shift 2 ;;
    --calibrate) CALIBRATE=1; shift ;;
    -h|--help) sed -n '2,16s/^# \{0,1\}//p' "$0"; exit 0 ;;
    *) die "unknown argument $1" ;;
  esac
done
[ -n "$BACKEND" ] && [ -n "$PROFILE" ] && [ -n "$OUT" ] || die "need --backend, --profile and --out"
case "$DURABILITY" in default|everysec|always) ;; *) die "--durability is everysec or always" ;; esac
export XV_DURABILITY="$DURABILITY"
PROFILE_FILE="$XV_HARNESS/profiles/$PROFILE.env"
[ -f "$PROFILE_FILE" ] || die "no profile $PROFILE_FILE"
# shellcheck source=/dev/null
source "$PROFILE_FILE"
[ -x "$XV_DRIVER" ] || die "driver missing: (cd bench/driver && cargo build --release)"
WORKLOADS="${WORKLOADS:-kv/putitem-1kb,kv/getitem-1kb,kv/updateitem-1kb,kv/mixed-rw,cond/put-contention,query/pk-range,scan/full,gsi/query,txn/twi-hotset}"
REF="${XV_REFERENCE_RATES:-$XV_HARNESS/reference-rates.json}"

mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"
xv_load_backend "$BACKEND"
T0=$(date +%s)
UPTIME_BEFORE="$(uptime)"
trap 'xv_stop' EXIT
xv_up
cp "$XV_STATE/init.log" "$OUT/init.log" 2>/dev/null || true

DRIVER=(taskset -c "$XV_LOADGEN_CPUS" "$XV_DRIVER")
# shellcheck disable=SC2206
DS=($XV_DS)

# ---- dataset ----
log "loading dataset"
s0="$(backend_storage_bytes)"
kv="$("${DRIVER[@]}" setup --group kv "${DS[@]}")"
sleep 2
s1="$(backend_storage_bytes)"
others="[]"
for g in cond range gsi txn; do
  # A backend that refuses a group's tables (RFC-0002: unsupported features
  # fail loudly, e.g. a GSI) must not abort the run: record the refusal and
  # let that group's workloads fail on their own.
  if r="$("${DRIVER[@]}" setup --group "$g" "${DS[@]}" 2>"$OUT/setup-$g.err")"; then
    rm -f "$OUT/setup-$g.err"
  else
    log "setup group $g failed: $(tail -1 "$OUT/setup-$g.err")"
    r="$(jq -n --arg g "$g" --arg e "$(tail -1 "$OUT/setup-$g.err")" '{group: $g, setup_error: $e}')"
  fi
  others="$(jq -c --argjson r "$r" '. + [$r]' <<<"$others")"
done
s2="$(backend_storage_bytes)"
jq -n --argjson kv "$kv" --argjson others "$others" --arg s0 "$s0" --arg s1 "$s1" --arg s2 "$s2" '
  {kv: $kv, others: $others,
   storage_bytes: {before: ($s0|tonumber), after_kv: ($s1|tonumber), after_all: ($s2|tonumber)},
   storage_bytes_per_kv_item: ((($s1|tonumber) - ($s0|tonumber)) / $kv.items),
   storage_note: "kv items are 1000-byte val + pk + cnt; postgres: pg_database_size(data db); sqlite: file + wal; valkey: used_memory"}' \
  > "$OUT/setup.json"

CPU_SOURCES=(--cpu-source "pid:$XV_SERVER_PID")
for c in $(backend_cpu_sources); do CPU_SOURCES+=(--cpu-source "$c"); done

knee_start() {
  case "$1" in
    scan/full) echo 4 ;;
    query/pk-range|gsi/query|txn/twi-hotset) echo 400 ;;
    *) echo 2000 ;;
  esac
}

# ---- workloads ----
REFOUT="{}"
IFS=',' read -r -a WLS <<<"$WORKLOADS"
for w in "${WLS[@]}"; do
  f="$OUT/$(echo "$w" | tr / -).json"
  # One scan/full op is the whole pagination of 50k items, so the point SLA
  # cannot apply; it gets p99 2 s, p50 1 s (a decision of this harness).
  p99="$XV_SLA_P99_MS" p50="$XV_SLA_P50_MS"
  [ "$w" = scan/full ] && p99=2000 p50=1000
  common=("${DS[@]}" --warmup-secs "$XV_WARMUP_SECS" --sla-p99-ms "$p99" --sla-p50-ms "$p50"
          --sla-error-ratio "$XV_SLA_ERROR_RATIO" "${CPU_SOURCES[@]}")
  if [ "$CALIBRATE" = 1 ]; then
    log "$w: calibration knee search"
    "${DRIVER[@]}" sweep --workload "$w" "${common[@]}" --knee-start "$(knee_start "$w")" \
      --knee-secs "$XV_KNEE_SECS" --knee-max-steps "$XV_CALIBRATE_MAX_STEPS" --out "$f.calibrate" 2>>"$OUT/driver.log" || true
    k="$(jq -r '.knee_rps // empty' "$f.calibrate")"
    [ -n "$k" ] || { log "$w: no passing rate in calibration"; continue; }
    REFOUT="$(jq -c --arg w "$w" --argjson k "$k" '. + {($w): {knee_rps: $k, fixed_rps: [($k*0.25), ($k*0.5), ($k*0.75)]}}' <<<"$REFOUT")"
    ref_knee="$k"
    fixed="$(jq -r --arg w "$w" '.[$w].fixed_rps | map(tostring) | join(",")' <<<"$REFOUT")"
  elif [ -f "$REF" ] && jq -e --arg w "$w" '.workloads[$w]' "$REF" >/dev/null; then
    ref_knee="$(jq -r --arg w "$w" '.workloads[$w].knee_rps' "$REF")"
    fixed="$(jq -r --arg w "$w" --argjson n "$XV_FIXED_COUNT" '.workloads[$w].fixed_rps[:$n] | map(tostring) | join(",")' "$REF")"
  else
    ref_knee=""
    fixed="$(knee_start "$w" | awk '{print $1/20}')"
    log "$w: no reference rate; fixed step at $fixed/s"
  fi
  log "$w: fixed [$fixed] x ${XV_FIXED_SECS}s, knee ${XV_KNEE_MAX_STEPS} x ${XV_KNEE_SECS}s (ref ${ref_knee:-none})"
  "${DRIVER[@]}" sweep --workload "$w" "${common[@]}" --fixed-rates "$fixed" --fixed-secs "$XV_FIXED_SECS" \
    ${ref_knee:+--knee-ref "$ref_knee"} --knee-start "$(knee_start "$w")" \
    --knee-secs "$XV_KNEE_SECS" --knee-max-steps "$([ "$CALIBRATE" = 1 ] && echo 0 || echo "$XV_KNEE_MAX_STEPS")" \
    --knee-resolution "${XV_KNEE_RESOLUTION:-1.1}" \
    ${XV_QUIESCE_MAX_SECS:+--quiesce-max-secs "$XV_QUIESCE_MAX_SECS"} \
    --out "$f" 2>>"$OUT/driver.log" || log "$w: driver exited non-zero (see driver.log)"
  if [ "$CALIBRATE" = 1 ] && [ -f "$f" ]; then
    # The calibration's knee is this run's knee.
    jq --slurpfile c "$f.calibrate" '.knee_rps = $c[0].knee_rps | .knee_upper_bound_rps = $c[0].knee_upper_bound_rps
        | .knee_is_lower_bound = $c[0].knee_is_lower_bound | .steps = ($c[0].steps + .steps)' "$f" > "$f.tmp" && mv "$f.tmp" "$f"
    rm -f "$f.calibrate"
  fi
done
if [ "$CALIBRATE" = 1 ]; then
  jq -n --argjson w "$REFOUT" --arg src "$OUT" --arg b "$BACKEND" \
    '{source_backend: $b, source_run: $src, fractions: [0.25, 0.5, 0.75], workloads: $w}' > "$OUT/reference-rates.json"
fi

# ---- meta ----
DUR_JSON="$(backend_durability_json)"
UPTIME_AFTER="$(uptime)"
jq -n \
  --arg backend "$BACKEND" --arg profile "$PROFILE" --arg durability "$DURABILITY" \
  --argjson durability_actual "$DUR_JSON" \
  --arg started "$(date -u -d "@$T0" +%FT%TZ)" --argjson wall "$(( $(date +%s) - T0 ))" \
  --arg uptime_before "$UPTIME_BEFORE" --arg uptime_after "$UPTIME_AFTER" \
  --arg server_cpus "$XV_SERVER_CPUS" --arg loadgen_cpus "$XV_LOADGEN_CPUS" \
  --arg harness_sha "$(xv_sha "$XV_REPO")" --arg harness_dirty "$(git -C "$XV_REPO" status --porcelain -- bench | wc -l)" \
  --arg bin "$XV_BIN" --arg bin_sha256 "$(sha256sum "$XV_BIN" | cut -d' ' -f1)" \
  --arg bin_version "$("$XV_BIN" version 2>/dev/null | tr '\n' ' ')" \
  --arg lock "$(cat "$XV_REPO/deps/LOCK" 2>/dev/null || true)" \
  --arg profile_env "$(grep -v '^#' "$PROFILE_FILE")" \
  --argjson profile_effective "$(jq -n --arg ds "$XV_DS" --argjson fc "$XV_FIXED_COUNT" --argjson fs "$XV_FIXED_SECS" \
      --argjson ks "$XV_KNEE_SECS" --argjson km "$XV_KNEE_MAX_STEPS" --argjson kr "${XV_KNEE_RESOLUTION:-1.1}" --argjson qz "${XV_QUIESCE_MAX_SECS:-0}" --argjson ws "$XV_WARMUP_SECS" \
      '{XV_DS: $ds, XV_FIXED_COUNT: $fc, XV_FIXED_SECS: $fs, XV_KNEE_SECS: $ks, XV_KNEE_MAX_STEPS: $km, XV_KNEE_RESOLUTION: $kr, XV_QUIESCE_MAX_SECS: $qz, XV_WARMUP_SECS: $ws}')" \
  --argjson store_bin "$(if [ -n "${XV_VALKEY_SERVER:-}" ] && [ -x "$XV_VALKEY_SERVER" ]; then
      jq -n --arg p "$XV_VALKEY_SERVER" --arg h "$(sha256sum "$XV_VALKEY_SERVER" | cut -d' ' -f1)" \
        --arg v "$("$XV_VALKEY_SERVER" --version 2>/dev/null)" '{path: $p, sha256: $h, version: $v}'; else echo null; fi)" \
  --arg driver_sha256 "$(sha256sum "$XV_DRIVER" | cut -d' ' -f1)" \
  --arg ref "$([ -f "$REF" ] && sha256sum "$REF" | cut -d' ' -f1 || echo none)" \
  --arg calibrate "$CALIBRATE" --arg workloads "$WORKLOADS" \
  --arg host "$(hostname)" --arg nproc "$(nproc)" --arg kernel "$(uname -r)" \
  --arg config "$(grep -v -i -E 'password|secret|key|connection_string' "$XV_CONFIG" | grep -v '^\s*#' | grep -v '^\s*$')" \
  '{backend: $backend, profile: $profile, durability_requested: $durability, durability: $durability_actual,
    started_utc: $started, wall_secs: $wall, uptime_before: $uptime_before, uptime_after: $uptime_after,
    cpu_pinning: {server: $server_cpus, loadgen: $loadgen_cpus, tool: "taskset -c; docker --cpuset-cpus"},
    harness_sha: $harness_sha, valkey_server: $store_bin, driver_sha256: $driver_sha256, harness_uncommitted_files: ($harness_dirty|tonumber),
    extenddb_binary: {path: $bin, sha256: $bin_sha256, version: $bin_version},
    deps_lock: $lock, profile_env: $profile_env, profile_effective: $profile_effective, reference_rates_sha256: $ref, calibrate: ($calibrate == "1"),
    workloads: ($workloads | split(",")), host: {name: $host, nproc: ($nproc|tonumber), kernel: $kernel},
    extenddb_config_non_secret: $config}' > "$OUT/meta.json"

"$XV_HARNESS/summarize.sh" "$OUT" > "$OUT/summary.md"
cat "$OUT/summary.md"
log "done in $(( $(date +%s) - T0 ))s: $OUT"
