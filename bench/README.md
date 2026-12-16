# bench/

The harness every stage uses. Contracts below are fixed on main; option branches add a backend file and nothing else here.

```
bench/run.sh          --backend <name> --profile <smoke|full> --out <dir> [--durability everysec|always] [--workloads a,b] [--calibrate]
bench/conformance.sh  --backend <name> --out <dir> [--suites parity,pytest,comprehensive,rust-integration,external] [--parallel N]
bench/run-matrix.sh   [--profile full|smoke] [--out <dir>] <backend[@branch]>...
bench/demo-hybrid.sh  [backend]          # valkey-extenddb + AWS CLI ListTables/CreateTable/PutItem session
bench/summarize.sh    <run dir>          # summary.md from a run's JSON
bench/driver/         xvbench, the open-loop load driver (cargo build --release)
bench/backends/       one file per backend
bench/profiles/       smoke.env, full.env
bench/reference-rates.json   PostgreSQL knees and the fixed rates every backend runs
```

Prerequisites: `deps/build.sh` (pinned deps, venv, Node), `(cd bench/driver && cargo build --release)`, and for Valkey backends `cargo build --release -p valkey-extenddb` at the repo root.

## Isolation

| Setting | Default | Meaning |
|---|---|---|
| `XV_PORT_BASE` | 20000 | ExtendDB on base+10, stores on base+11, base+12. Use your stage's block (pathhash 20200, bench-matrix 20900, ...). |
| `XV_SERVER_CPUS` | `0-7` | `taskset` set for ExtendDB and native stores; `docker --cpuset-cpus` for PostgreSQL. |
| `XV_LOADGEN_CPUS` | `16-31` | `taskset` set for xvbench (and for the test runners in conformance.sh). |
| `XV_STATE_ROOT` | `~/ext-valkey/state/bench-$XV_STAGE` | Each run makes `run-XXXXXX/` under it: ExtendDB's HOME (so `~/.extenddb` TLS and run dir are per-run), config, SQLite files, Valkey dir, per-run secrets. Deleted at exit unless `XV_KEEP_STATE=1`. |
| `XV_STAGE` | `core` | Names containers `xv-<stage>-pg-<run>`. |

ExtendDB state isolation: every `extenddb` subcommand runs with `HOME=<run dir>`, because ExtendDB derives its TLS cert, key and run dir from `$HOME/.extenddb` (`extenddb@2ef5613:crates/config/src/lib.rs:388-425`, `crates/app/src/init_helpers.rs:231-233`). `EXTENDDB__SERVER__PORT` pins the port.

Security: every listener is loopback. ExtendDB binds 127.0.0.1 with TLS and SigV4; PostgreSQL publishes `127.0.0.1:<port>` only; valkey-server binds `127.0.0.1 -::1`, `protected-mode yes`, with a per-run `requirepass`. Secrets are generated per run into `<run dir>/secrets` (mode 600) and reach processes by env; nothing secret is written to the repo or to `results/` (meta.json drops config lines matching password/secret/key/connection_string).

## Backend files: the contract

`bench/backends/<name>.sh` is sourced by `lib.sh`. It must set `BACKEND_NAME=<name>` and define:

| Function | Does |
|---|---|
| `backend_default_bin` | Echo the ExtendDB binary to serve (overridden by `XV_BACKEND_BIN`). |
| `backend_start_stores` | Start the stores in `$XV_STATE` on `$XV_STORE_PORT`, pinned to `$XV_SERVER_CPUS`; `xv_track_pid` every PID. Honour `$XV_DURABILITY` (`default`, `everysec`, `always`). |
| `backend_init` | Run `"$XV_BIN" init --config "$XV_CONFIG" ...` (HOME is already the run dir). |
| `backend_cpu_sources` | Echo `pid:<pid>` or `cgroup:<cpuacct dir>` for each store process; ExtendDB's own PID is added by the harness. |
| `backend_storage_bytes` | Echo bytes used by data now (PostgreSQL `pg_database_size`, SQLite file + WAL, Valkey `used_memory`). |
| `backend_durability_json` | Echo a JSON object of the durability settings actually in effect. |
| `backend_stop_stores` | Stop what `backend_start_stores` started. |

Optional: `backend_serve_env` (echo `NAME=value` words added to serve's env, e.g. `EXTENDDB__STORAGE__VALKEY__URL` with the password), `backend_build` (run-matrix calls it for branch backends, with `XV_OPTION_WT` = the branch worktree), `BACKEND_TEST_NAME` (run-tests `--backend`, default the name; Valkey backends use `sqlite` because the catalog is SQLite), `BACKEND_BACKUP_STORE` (`EXTENDDB_TEST_BACKUP_STORE`).

Valkey backends: set `BACKEND_NAME`, `XV_VALKEY_LAYOUT`, optionally `XV_VALKEY_MODULES` (space-separated `.so` paths, `loadmodule`) and `XV_VALKEY_EXTRA_CONF` (lines for valkey.conf), then `source "$XV_HARNESS/backends/lib/valkey-common.sh"`. That library starts `deps/valkey/src/valkey-server` (appendonly yes; everysec by default, `always` with `--durability always`; `maxmemory-policy noeviction`), inits `valkey-extenddb` with a SQLite catalog in the run dir, and passes the Valkey URL with password through `EXTENDDB__STORAGE__VALKEY__URL`. Shipped: `postgres.sh`, `sqlite.sh`, `valkey-unsupported.sh` (main's skeleton), `valkey-passthrough.sh` (hybrid binary, all traits on SQLite).

## Workloads (names are a contract)

One driver, `xvbench` (bench/driver), runs all nine. Every op is checked; a wrong answer is error class `wrong_result` and fails the step.

| Workload | One op | Dataset (full) |
|---|---|---|
| `kv/putitem-1kb` | PutItem `{pk, val: 1000 B, cnt: 0}`, random key | `xv_kv`, 100k items, pre-seeded |
| `kv/getitem-1kb` | GetItem, `ConsistentRead=true`; a miss is `wrong_result` | `xv_kv` |
| `kv/updateitem-1kb` | UpdateItem `SET val = :v ADD cnt :one` | `xv_kv` |
| `kv/mixed-rw` | 80% GetItem (consistent), 20% PutItem | `xv_kv` |
| `cond/put-contention` | PutItem `attribute_not_exists(pk)` on 100 hot keys, 64 SDK clients (64 HTTP/2 connections). Key names roll every 400 requests, so about 4 attempts race per key: 1 winner, 3 `ccf` (expected class, not an error). Two winners for one key is `wrong_result`. | `xv_cond`, empty |
| `query/pk-range` | Query `pk = :p AND sk BETWEEN :a AND :a+249`, `Limit 100`, `ConsistentRead`, all pages (3). Count, bounds and order checked. | `xv_range`, 50 partitions x 1,000 items (`sk` N, 200 B) |
| `scan/full` | Scan to the end; item count checked | `xv_range` (50k items) |
| `gsi/query` | UpdateItem `SET g = :new` (UPDATED_OLD), then Query the GSI every 5 ms until `:new` appears (2 s cap: `gsi_not_visible`), then Query the old value (still there: `gsi_stale_old`). Latency includes propagation; the lag alone is in `extra.visibility_lag_ms`. | `xv_gsi`, 10k items, GSI `by_g` |
| `txn/twi-hotset` | TransactWriteItems of 4 Updates `SET gk` on distinct keys, 90% from the hottest 1% (extenddb-bench's `hotset:0.01:0.9`). Cancellations are errors (`txn_canceled`). | `xv_txn`, 10k items, GSI `by_gk` |

Why not extenddb-bench's loadgen (pinned at `extenddb-bench@55943d4` in deps/LOCK and built by deps/build.sh): it has no `cond/put-contention`, `query/pk-range` or `gsi/query`; its `kv/getitem-1kb` is an eventually consistent GetItem (`loadgen/src/executor.rs:248`, no `consistent_read`); its `kv/updateitem-1kb` is `SET val` without `ADD` (`loadgen/src/workload/updateitem.rs:1`); and its local mode is built around a Docker SUT with PostgreSQL samplers. Mixing two drivers would make numbers incomparable, so xvbench drives every workload. It reuses loadgen's client setup (one hyper connector and HTTP/2 connection per SDK client, retries off, TCP_NODELAY; `bench/driver/src/client.rs`) and its SLA (p99 100 ms, p50 20 ms, errors 0.5%).

## Measurement

- Open loop: requests are scheduled at fixed intervals and latency is measured from the scheduled time, so queueing in the server shows up as latency. More than 8,192 in flight counts as `lg_overload` (an error).
- Each step sends `XV_WARMUP_SECS` (2 s) unrecorded, then measures. Pass = p99 <= SLA, p50 <= SLA, error ratio <= 0.5%, achieved >= 95% of offered. `scan/full` uses p99 2 s / p50 1 s because one op is the whole 50k-item pagination.
- Fixed rates: 25/50/75% of PostgreSQL's knee for that workload, read from `bench/reference-rates.json`, so every backend runs the same rates. Knee: up to `XV_KNEE_MAX_STEPS` 30 s steps after the fixed steps; the first tries PostgreSQL's knee, then double (on pass) or bisect. The reported knee is the highest passing rate; `knee_is_lower_bound` says the search never failed.
- `--calibrate` (used once, on PostgreSQL) runs a knee search from a per-workload start (doubling, then bisecting, up to 7 x 30 s steps) and writes `<out>/reference-rates.json`; copying it to `bench/reference-rates.json` changes the rates for everyone, so do not do that on an option branch. Its own fixed steps run after the knee search has overloaded the store and are not a baseline: on PostgreSQL the async GSI queue never drained (gsi/query p50 over 1 s at 100/s, `results/baseline/bench/postgres-calibrate-*/gsi-query.json`). The PostgreSQL baseline is the normal full run that followed.
- Driver saturation: every step's JSON has a `driver` object. `cores_busy`/`utilization` are xvbench's own utime+stime over the measured window (against the cores of its CPU set). `send_lag_ms` is scheduled time to the moment the request's task first runs: about 1 ms at p50 on an idle driver (tokio timer granularity, so every latency carries it), and it grows only when the driver itself is behind. `service_ms` is task start to completion (SDK, network, ExtendDB, store), and latency = send lag + service. `server_cpu_by_source` splits server CPU per process (ExtendDB pid, store pid or container). A failed step is driver-bound when utilization > 0.8 or send-lag p99 > 5 ms and > 10% of service p99; otherwise the failure is the server's. `peak_inflight` reaching `max_inflight` (8,192) is server queueing, not driver saturation.
- Knee resolution: bisection stops once upper/lower < `XV_KNEE_RESOLUTION` (default 1.1), or after `XV_KNEE_MAX_STEPS` steps; `XV_KNEE_SECS` sets the knee step length.
- CPU: utime+stime of ExtendDB and native stores from `/proc/<pid>/stat`, cgroup v1 `cpuacct.usage` for the PostgreSQL container, sampled around each measured window, divided by completed ops.
- Storage per item: `backend_storage_bytes` before and after the 100k-item kv load, divided by 100k.

Output of `run.sh`: `<workload>.json` per workload (every step: offered/achieved rate, p50/p99/p999/max, errors and expected outcomes by class, CPU, pass and why), `setup.json`, `meta.json` (backend, durability as read back from the store, CPU sets, uptime before and after, binary sha256, deps/LOCK, profile, sanitized ExtendDB config, harness SHA and dirty-file count), `summary.md`, `driver.log`, `init.log`.

Wall time: full is 9 workloads x (3 x 62 s fixed + `XV_KNEE_MAX_STEPS` x 32 s knee) plus about 2 minutes of loading. The default is 1 knee step (at PostgreSQL's knee), about 34 minutes, to stay under the 35-minute budget; the SQLite baseline ran with 2 steps and took 2318 s (`results/baseline/bench/sqlite-full-*/meta.json`). `XV_KNEE_MAX_STEPS=3` gives a usable knee for a backend much faster than PostgreSQL (about 43 minutes).

## Conformance

`bench/conformance.sh` brings up the backend like run.sh, then runs paritysuite (`npx vitest run --reporter=json`, Node 24) and ExtendDB's `devtools/run-tests --extenddb --<suite> --release` from a copy of the pinned checkout in the run dir. Defaults: pytest and comprehensive run serially (`--parallel 1`), matching CI where `--parallel` defaults to a third of the runner's 4 cores; 8 xdist workers trip ExtendDB's management login limiter and turn hundreds of tests into 429s. It writes `<suite>.log`, `parity.json` and `summary.json` / `summary.md` with pass/fail/skip/error and wall time per suite.

The Python venv is `~/ext-valkey/venv` (Python 3.12, ExtendDB `requirements.txt` test pins: boto3, psycopg2-binary, pytest, pytest-cov, pytest-xdist, requests). Later stages reuse it; `deps/build.sh` recreates it.
