#!/usr/bin/env bash
# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
#
# deps/build.sh [--fetch-only]: clone every repo in deps/LOCK at its SHA into
# $XV_DEPS (default ~/ext-valkey/deps), then build them with the commands that
# LOCK records. Idempotent: existing checkouts are moved to the pinned SHA.
# Tools (uv, Node 24) go to $XV_ROOT/tools; the venv to $XV_ROOT/venv.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
XV_ROOT="${XV_ROOT:-/home/matolson/ext-valkey}"
XV_DEPS="${XV_DEPS:-$XV_ROOT/deps}"
TOOLS="$XV_ROOT/tools"
J="${JOBS:-16}"
log() { printf '>>> %s\n' "$*" >&2; }
mkdir -p "$XV_DEPS/bin" "$TOOLS/bin"

grep -v '^#' "$HERE/LOCK" | grep '|' | while IFS='|' read -r name url sha; do
  d="$XV_DEPS/$name"
  if [ ! -d "$d/.git" ]; then
    log "clone $name"
    git clone --quiet "$url" "$d"
  fi
  git -C "$d" fetch --quiet origin "$sha" 2>/dev/null || git -C "$d" fetch --quiet origin
  git -C "$d" -c advice.detachedHead=false checkout --quiet "$sha"
  [ "$(git -C "$d" rev-parse HEAD)" = "$sha" ] || { echo "$name not at $sha" >&2; exit 1; }
done
[ "${1:-}" = --fetch-only ] && exit 0

# Tools: uv (python-build-standalone) and Node 24 built for glibc 2.17.
if [ ! -x "$TOOLS/bin/uv" ]; then
  log "uv 0.13.9"
  mkdir -p "$TOOLS/dl-uv"
  ( cd "$TOOLS/dl-uv" && gh release download 0.13.9 --repo astral-sh/uv \
      -p 'uv-x86_64-unknown-linux-musl.tar.gz' -p 'uv-x86_64-unknown-linux-musl.tar.gz.sha256' --clobber \
    && sha256sum -c uv-x86_64-unknown-linux-musl.tar.gz.sha256 && tar xzf uv-x86_64-unknown-linux-musl.tar.gz \
    && cp uv-x86_64-unknown-linux-musl/uv* "$TOOLS/bin/" )
fi
NODE_V=v24.22.3
if [ ! -x "$TOOLS/node/bin/node" ]; then
  log "node $NODE_V"
  mkdir -p "$TOOLS/dl-node"
  ( cd "$TOOLS/dl-node" && f="node-$NODE_V-linux-x64-glibc-217.tar.xz" \
    && curl -sSfO "https://unofficial-builds.nodejs.org/download/release/$NODE_V/$f" \
    && curl -sSfO "https://unofficial-builds.nodejs.org/download/release/$NODE_V/SHASUMS256.txt" \
    && grep " $f\$" SHASUMS256.txt | sha256sum -c && tar xJf "$f" -C "$TOOLS" \
    && ln -sfn "node-$NODE_V-linux-x64-glibc-217" "$TOOLS/node" )
fi
export UV_PYTHON_INSTALL_DIR="$TOOLS/python" UV_CACHE_DIR="$TOOLS/uv-cache"
if [ ! -x "$XV_ROOT/venv/bin/python" ]; then
  log "venv"
  "$TOOLS/bin/uv" python install 3.12
  "$TOOLS/bin/uv" venv --python 3.12 "$XV_ROOT/venv"
fi
grep -E '^(boto3|psycopg2|pytest|requests)' "$XV_DEPS/extenddb/requirements.txt" > "$XV_ROOT/venv/requirements-xv.txt"
VIRTUAL_ENV="$XV_ROOT/venv" "$TOOLS/bin/uv" pip install -q -r "$XV_ROOT/venv/requirements-xv.txt" cmake

log "valkey"
make -C "$XV_DEPS/valkey" -j"$J" BUILD_TLS=no >/dev/null
log "valkey-json"
( cd "$XV_DEPS/valkey-json" && PATH="$XV_ROOT/venv/bin:$PATH" SERVER_VERSION=unstable \
    VALKEY_SERVER_PATH="$XV_DEPS/valkey/src/valkey-server" VALKEY_MODULE_H_PATH="$XV_DEPS/valkey/src/valkeymodule.h" \
    ./build.sh --release >/dev/null )
log "extenddb (postgres, sqlite)"
( cd "$XV_DEPS/extenddb" && export CARGO_TARGET_DIR="$XV_DEPS/target-extenddb" \
  && cargo build -q --release -p extenddb && cp "$CARGO_TARGET_DIR/release/extenddb" "$XV_DEPS/bin/extenddb-postgres" \
  && cargo build -q --release -p extenddb --no-default-features --features sqlite \
  && cp "$CARGO_TARGET_DIR/release/extenddb" "$XV_DEPS/bin/extenddb-sqlite" )
log "extenddb-bench loadgen"
( cd "$XV_DEPS/extenddb-bench/loadgen" && CARGO_TARGET_DIR="$XV_DEPS/target-bench" cargo build -q --release )
log "dynamodb-conformance npm ci"
( cd "$XV_DEPS/dynamodb-conformance" && PATH="$TOOLS/node/bin:$PATH" npm ci --no-audit --no-fund >/dev/null )
log "xvbench driver"
( cd "$HERE/../bench/driver" && CARGO_TARGET_DIR="$PWD/target" cargo build -q --release )
log "done"
