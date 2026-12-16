#!/usr/bin/env bash
# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
#
# bench/run-matrix.sh [--profile full|smoke] [--out <dir>] [--durability d] [--workloads a,b] <backend[@branch]>...
#
# Runs this checkout's harness (main's) over each backend, one at a time.
# A plain name (postgres, sqlite, valkey-unsupported) uses this checkout.
# name@branch (e.g. pathhash@option/pathhash) fetches origin/<branch> into a
# detached worktree at $XV_ROOT/wt/matrix-<name>, builds valkey-extenddb
# there, and takes only that binary and the branch's
# bench/backends/<name>.sh. If the backend file defines backend_build, it runs
# first with XV_OPTION_WT pointing at the worktree (for modules or scripts the
# layout loads). Everything else (run.sh, lib.sh, driver, workloads, reference
# rates) comes from this checkout. Output: <out>/<name>/ per backend and
# <out>/matrix.md.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
PROFILE=full OUT="" DUR=default WL=()
while [ $# -gt 0 ]; do
  case "$1" in
    --profile) PROFILE="$2"; shift 2 ;;
    --out) OUT="$2"; shift 2 ;;
    --durability) DUR="$2"; shift 2 ;;
    --workloads) WL=(--workloads "$2"); shift 2 ;;
    -h|--help) sed -n '2,17s/^# \{0,1\}//p' "$0"; exit 0 ;;
    --*) die "unknown flag $1" ;;
    *) break ;;
  esac
done
[ $# -gt 0 ] || die "name at least one backend"
OUT="${OUT:-$XV_REPO/results/matrix/$(date -u +%Y%m%dT%H%M%SZ)}"
mkdir -p "$OUT"; OUT="$(cd "$OUT" && pwd)"
FAILED=()
for spec in "$@"; do
  name="${spec%%@*}" branch=""
  [ "$spec" != "$name" ] && branch="${spec#*@}"
  dest="$OUT/$name"
  mkdir -p "$dest"
  if [ -n "$branch" ]; then
    wt="$XV_ROOT/wt/matrix-$name"
    log "$name: worktree of origin/$branch at $wt"
    git -C "$XV_REPO" fetch -q origin "$branch"
    # FETCH_HEAD is per worktree: resolve it here, where the fetch ran, and check out the
    # SHA (an existing $wt has its own, stale FETCH_HEAD).
    sha="$(git -C "$XV_REPO" rev-parse FETCH_HEAD)"
    if [ -d "$wt" ]; then
      git -C "$wt" checkout -q --detach "$sha"
    else
      git -C "$XV_REPO" worktree add -q --detach "$wt" "$sha"
    fi
    [ "$(git -C "$wt" rev-parse HEAD)" = "$sha" ] || { log "$name: $wt is not at $sha"; FAILED+=("$name"); continue; }
    log "$name: building valkey-extenddb at $sha"
    ( cd "$wt" && CARGO_TARGET_DIR="$wt/target" cargo build -q --release -p valkey-extenddb ) > "$dest/build.log" 2>&1 \
      || { log "$name: build failed (see $dest/build.log)"; FAILED+=("$name"); continue; }
    cp "$wt/bench/backends/$name.sh" "$dest/backend.sh" || { FAILED+=("$name"); continue; }
    # A branch's backend file may source files under $XV_HARNESS/backends/ that
    # exist only on that branch (another backend file, a conf). Point those at
    # the worktree; files main has stay main's. Rewrites go to backend-paths.txt.
    : > "$dest/backend-paths.txt"
    for p in $(grep -o '\$XV_HARNESS/backends/[A-Za-z0-9._/-]*' "$dest/backend.sh" | sort -u); do
      rel="${p#\$XV_HARNESS/backends/}"
      if [ ! -e "$XV_HARNESS/backends/$rel" ] && [ -e "$wt/bench/backends/$rel" ]; then
        sed -i "s|\$XV_HARNESS/backends/$rel|$wt/bench/backends/$rel|g" "$dest/backend.sh"
        echo "$rel -> $wt/bench/backends/$rel" >> "$dest/backend-paths.txt"
      fi
    done
    echo "{\"branch\": \"$branch\", \"sha\": \"$sha\"}" > "$dest/branch.json"
    ( export XV_OPTION_WT="$wt"
      source "$dest/backend.sh"
      if declare -F backend_build >/dev/null; then log "$name: backend_build"; backend_build; fi ) > "$dest/backend-build.log" 2>&1 \
      || { log "$name: backend_build failed"; FAILED+=("$name"); continue; }
    XV_OPTION_WT="$wt" XV_BACKEND_FILE="$dest/backend.sh" XV_BACKEND_BIN="$wt/target/release/valkey-extenddb" \
      "$XV_HARNESS/run.sh" --backend "$name" --profile "$PROFILE" --durability "$DUR" ${WL[@]+"${WL[@]}"} --out "$dest" > "$dest/run.log" 2>&1 \
      || FAILED+=("$name")
  else
    "$XV_HARNESS/run.sh" --backend "$name" --profile "$PROFILE" --durability "$DUR" ${WL[@]+"${WL[@]}"} --out "$dest" > "$dest/run.log" 2>&1 \
      || FAILED+=("$name")
  fi
  log "$name: done"
done

# Knee per workload per backend.
{
  echo "# Matrix ($PROFILE, durability $DUR)"
  echo
  printf '| Workload |'; for spec in "$@"; do printf ' %s |' "${spec%%@*}"; done; echo
  printf '|---|'; for _ in "$@"; do printf '%s' '---|'; done; echo
  for f in "$OUT/${1%%@*}"/*-*.json; do
    [ -f "$f" ] || continue
    w="$(jq -r '.workload // empty' "$f" 2>/dev/null)"; [ -n "$w" ] || continue
    printf '| %s |' "$w"
    for spec in "$@"; do
      g="$OUT/${spec%%@*}/$(basename "$f")"
      printf ' %s |' "$(jq -r 'if .knee_rps == null then "none" elif .knee_is_lower_bound then ">= \(.knee_rps*10|round/10)" else "\(.knee_rps*10|round/10)" end' "$g" 2>/dev/null || echo -)"
    done
    echo
  done
  [ ${#FAILED[@]} -eq 0 ] || echo -e "\nFailed: ${FAILED[*]}"
} > "$OUT/matrix.md"
cat "$OUT/matrix.md"
[ ${#FAILED[@]} -eq 0 ]
