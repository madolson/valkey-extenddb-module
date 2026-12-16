#!/usr/bin/env bash
set -uo pipefail
R=/home/matolson/ext-valkey
for spec in hash-functions-eval@option/hash-functions-eval pathhash-range@option/pathhash-range hash-functions@option/hash-functions pathhash@option/pathhash rust-module@option/rust-module; do
  name="${spec%%@*}" branch="${spec#*@}" wt="$R/wt/matrix-$name"
  git -C "$R/wt/main" fetch -q origin "$branch"
  ref="$(git -C "$R/wt/main" rev-parse FETCH_HEAD)"
  if [ -d "$wt" ]; then git -C "$wt" checkout -q --detach "$ref"; else git -C "$R/wt/main" worktree add -q --detach "$wt" "$ref"; fi
  echo "$(date -u +%T) $name $ref build"
  ( cd "$wt" && CARGO_TARGET_DIR="$wt/target" cargo build -q --release -p valkey-extenddb ) || echo "$name build FAILED"
  if [ "$name" = rust-module ]; then ( cd "$wt" && CARGO_TARGET_DIR="$wt/target" cargo build -q --release -p xv-ddb-module ) || echo "module FAILED"; fi
  echo "$(date -u +%T) $name done"
done
