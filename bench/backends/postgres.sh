# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
#
# PostgreSQL backend: PostgreSQL 16.10 in Docker (the image extenddb-bench's
# local SUT pins), published on 127.0.0.1 only, pinned to the server CPU set.
# --durability always (default) = synchronous_commit=on; everysec =
# synchronous_commit=off (commits flushed by the WAL writer, about 3 x
# wal_writer_delay = 600 ms of loss window).

BACKEND_NAME=postgres
# For bench/conformance.sh: run-tests --backend value, and where backups go.
BACKEND_TEST_NAME=postgres
BACKEND_BACKUP_STORE=none
PG_IMAGE="${PG_IMAGE:-public.ecr.aws/docker/library/postgres:16.10-bookworm@sha256:38471f330eb885e04de130b768d6db4e10469e2311879c7e5c699f6d2d8a1c74}"

backend_default_bin() { echo "$XV_DEPS/bin/extenddb-postgres"; }

_pg_sync() {
  case "${XV_DURABILITY:-default}" in
    default|always) echo on ;;
    everysec) echo off ;;
    *) die "postgres: unknown --durability $XV_DURABILITY" ;;
  esac
}

backend_start_stores() {
  PG_CONTAINER="xv-$XV_STAGE-pg-$(basename "$XV_STATE" | tr 'A-Z' 'a-z')"
  PG_VOLUME="$PG_CONTAINER-data"
  echo "$PG_CONTAINER" > "$XV_STATE/container"
  docker volume create "$PG_VOLUME" >/dev/null
  # Listens on all interfaces inside the container only; the publish is loopback-only.
  docker run -d --name "$PG_CONTAINER" \
    --cpuset-cpus "$XV_SERVER_CPUS" \
    -p "127.0.0.1:$XV_STORE_PORT:5432" \
    -e POSTGRES_USER=postgres -e POSTGRES_PASSWORD="$XV_STORE_PASSWORD" -e POSTGRES_DB=postgres \
    -v "$PG_VOLUME":/var/lib/postgresql/data \
    "$PG_IMAGE" postgres \
      -c synchronous_commit="$(_pg_sync)" \
      -c max_connections=300 \
      -c shared_buffers=2GB \
      -c max_wal_size=256GB -c checkpoint_timeout=1d >/dev/null
  local i
  for i in $(seq 1 90); do
    docker exec "$PG_CONTAINER" pg_isready -h 127.0.0.1 -U postgres >/dev/null 2>&1 && break
    sleep 1
  done
  # The entrypoint restarts the server after first init; wait for TCP via the publish.
  for i in $(seq 1 60); do
    (exec 3<>"/dev/tcp/127.0.0.1/$XV_STORE_PORT") 2>/dev/null && \
      docker exec "$PG_CONTAINER" psql -h 127.0.0.1 -U postgres -c 'select 1' >/dev/null 2>&1 && return 0
    sleep 1
  done
  docker logs --tail 40 "$PG_CONTAINER" >&2
  die "postgres did not become ready"
}

backend_init() {
  EXTENDDB_PG_PASSWORD="$XV_STORE_PASSWORD" EXTENDDB_APP_PASSWORD="$XV_APP_PASSWORD" \
    "$XV_BIN" init --config "$XV_CONFIG" --backend postgres \
      --pg-host 127.0.0.1 --pg-port "$XV_STORE_PORT" --pg-user postgres \
      --extenddb-user extenddb --bind-addr 127.0.0.1
}

# For run-tests' CLI lifecycle session, which creates databases and roles as the
# PostgreSQL admin (CI sets the same variable).
backend_test_env() { echo "EXTENDDB_TEST_PG_ADMIN_CONNECTION_STRING=postgresql://postgres:$XV_STORE_PASSWORD@127.0.0.1:$XV_STORE_PORT"; }

backend_cpu_sources() {
  local id
  id="$(docker inspect -f '{{.Id}}' "$PG_CONTAINER")"
  echo "cgroup:/sys/fs/cgroup/cpuacct/docker/$id"
}

backend_storage_bytes() {
  # The data database only (init names it after the catalog without _catalog).
  docker exec "$PG_CONTAINER" psql -h 127.0.0.1 -U postgres -tAc "select pg_database_size('extenddb')"
}

backend_durability_json() {
  local sc fs
  sc="$(docker exec "$PG_CONTAINER" psql -h 127.0.0.1 -U postgres -tAc 'show synchronous_commit')"
  fs="$(docker exec "$PG_CONTAINER" psql -h 127.0.0.1 -U postgres -tAc 'show fsync')"
  jq -n --arg req "${XV_DURABILITY:-default}" --arg sc "$sc" --arg fs "$fs" --arg img "$PG_IMAGE" \
    '{requested: $req, postgres_synchronous_commit: $sc, postgres_fsync: $fs, image: $img}'
}

backend_stop_stores() {
  [ -n "${PG_CONTAINER:-}" ] || return 0
  docker rm -f "$PG_CONTAINER" >/dev/null 2>&1
  docker volume rm -f "$PG_VOLUME" >/dev/null 2>&1
}
