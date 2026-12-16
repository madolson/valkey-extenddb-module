# Follow-up bench matrix, 2026-11-20

Five Valkey backends ran serially on one quiet host, on one valkey-server binary (`deps-phrange`, PHRANGE build), with the knee search uncapped. Every knee was found, except gsi/query, which is bracketed between 6,400 and 12,800. With AOF `everysec`, all five run point operations at 21,000 to 60,000 ops/s, 2.3 to 8x PostgreSQL's knee on the same workload, and they stop where the 8 server cores are saturated (ExtendDB uses 6 to 7 of them), not in Valkey. rust-module leads on writes (putitem 49,000), ranges (pk-range 3,000/s vs 1,600 for everyone else), scans (14.2/s vs 2.4 to 3.0 in the same run) and hot-set transactions (9,600/s vs 3,900 to 4,800). Under AOF `always` every option is fsync-latency bound at 2 to 3 busy cores: putitem 9,600 to 14,000/s (PostgreSQL 7,000), and hot-set transactions 490 to 710/s on the Lua and PathHash options (PostgreSQL 1,200) against 8,400/s on rust-module. EVALSHA matches FCALL within one bisection step everywhere. PHRANGE cuts pathhash's pk-range CPU by 16% and raises its scan knee, but its pk-range knee stays at 1,600/s like every non-module layout's: at 1,700/s the others hit an ExtendDB CPU cliff, and pathhash-range returns `server_5xx` at 4 of 8 cores. scan/full numbers depend on what ran earlier on the instance (fresh: 9.5/s for hash-functions, cause open), so compare them only inside this matrix. The driver never saturated: it peaked at 74% of its 16 cores at 64,000 reads/s.

## Knees

Highest passing rate, ops/s, and what bounded it (bench/README.md "Driver saturation"; the attribution is taken at the lowest failing step):

- `server CPU`: ExtendDB plus Valkey used at least 85% of the 8 pinned server cores.
- `valkey thread`: valkey-server used at least 0.9 cores (its main thread).
- `server latency`: the server failed the SLA without saturating CPU (fsync, contention, timeouts).
- `driver`: xvbench used more than 80% of its 16 cores, or its send lag was material. No knee is driver-bound.

`PG (first matrix)` is PostgreSQL's knee from `results/matrix/2026-11-20` (same host, same fixed rates, same SLA, knee search capped at 2x). The last three columns are the first matrix's knees for the backends it also ran, where `>= x` means x was the highest rate tried.

| Workload | PG (first matrix) | hash-functions | hash-functions-eval | pathhash | pathhash-range | rust-module | first matrix: hash-functions | pathhash | rust-module |
|---|---|---|---|---|---|---|---|---|---|
| kv/putitem-1kb | 7000 (< 14000) | 35000 (< 42000) server CPU | 35000 (< 42000) server CPU | 35000 (< 42000) server CPU | 35000 (< 42000) server CPU | 49000 (< 56000) server CPU | >= 14000 | >= 14000 | >= 14000 |
| kv/getitem-1kb | 16000 (< 32000) | 60000 (< 64000) server CPU | 60000 (< 64000) server CPU | 56000 (< 60000) server CPU | 56000 (< 60000) server CPU | 48000 (< 52000) server CPU | >= 32000 | >= 32000 | >= 32000 |
| kv/updateitem-1kb | 4250 (< 8500) | 29750 (< 34000) server CPU | 21250 (< 25500) server CPU | 29750 (< 34000) server CPU | 29750 (< 34000) server CPU | 34000 (< 51000) server CPU | >= 8500 | >= 8500 | >= 8500 |
| kv/mixed-rw | 16000 (< 32000) | 44000 (< 48000) server CPU | 44000 (< 48000) server CPU | 36000 (< 40000) server latency | 36000 (< 40000) server latency | 44000 (< 48000) server CPU | >= 32000 | >= 32000 | >= 32000 |
| cond/put-contention | 6000 (< 12000) | 42000 (< 48000) server CPU | 42000 (< 48000) server CPU | 24000 (< 30000) server latency | 24000 (< 30000) server latency | 48000 (< 72000) server CPU | >= 12000 | >= 12000 | >= 12000 |
| query/pk-range | 1600 (< 3200) | 1600 (< 1700) server CPU | 1600 (< 1700) server CPU | 1600 (< 1700) valkey thread | 1600 (< 1700) server latency | 3000 (< 3200) server CPU | 1600 (< 3200) | 1600 (< 3200) | >= 3200 |
| scan/full | 8.3 (< 9.5) | 2.7 (< 2.8) server latency | 2.4 (< 2.5) server latency | 2.5 (< 2.7) server latency | 3 (< 3.1) server latency | 14.2 (< 15.4) server CPU | 5.3 (< 5.9) | 3 (< 3.6) | 9.5 (< 19) |
| gsi/query | 400 (< 800) | 6400 (< 12800) server CPU | 6400 (< 12800) server CPU | 6400 (< 12800) server CPU | 6400 (< 12800) server CPU | 6400 (< 12800) server CPU | >= 800 | >= 800 | >= 800 |
| txn/twi-hotset | 1200 (< 2400) | 4800 (< 6000) server latency | 4800 (< 6000) server latency | 4200 (< 4500) server latency | 3900 (< 4200) server latency | 9600 (< 14400) server latency | >= 2400 | >= 2400 | >= 2400 |

Notes on the knee table:

- **gsi/query** `6400 (< 12800)` on every backend: the 6-step cap ran out while doubling (400, 800, ..., 12800). The knee is between 6,400 and 12,800, at least 16x PostgreSQL. Resolving it needs about 3 more steps (`XV_KNEE_MAX_STEPS=9`).
- **hash-functions-eval kv/updateitem 21,250 vs FCALL 29,750**: at 25,500/s FCALL passed with p99 46 ms and EVALSHA failed with p99 187 ms, both at 6 to 7 server cores. That is p99 volatility at saturation, one bisection step, not a measured EVALSHA cost. CPU per op at 50% is equal (0.32 s/1k). Every other workload has identical knees.
- **query/pk-range 1,600 (< 1,700)** on all four non-module layouts. On hash-functions, hash-functions-eval and pathhash, ExtendDB uses 3.8 cores at 1,600/s. At 1,700/s it uses 6.75 and CPU per query rises from 2.8 to 4.4 ms. The recheck (below) reproduces this with the server idle before every step, so the cliff is real, it is ExtendDB's, and it is not left-over work. pathhash-range fails at 1,700 on `server_5xx` instead, at 4 cores (section below). PostgreSQL's knee is also 1,600 (< 3,200). rust-module, whose Query is one module call, reaches 3,000.
- **scan/full** depends on single-op latency: one op paginates 50k items in about 0.9 to 1.1 s and the SLA is p50 <= 1 s, so a 5% latency change moves the knee by 30% or more. Compare scan/full by p50 at the 25% step, not by knee. See "Scan/full vs the first matrix".

## Durability `always`

PG (first matrix) is not shown because PostgreSQL has no AOF; its knees are 7000 / 4250 / 1200 at synchronous_commit=on.

| Workload | PG (first matrix) | hash-functions | hash-functions-eval | pathhash | pathhash-range | rust-module | first matrix: hash-functions | pathhash | rust-module |
|---|---|---|---|---|---|---|---|---|---|
| kv/putitem-1kb | - | 10500 (< 11375) server latency | 9625 (< 10500) server latency | 10500 (< 11375) server latency | 10500 (< 11375) server latency | 14000 (< 15750) server latency | 7000 (< 14000) | 7000 (< 14000) | >= 14000 |
| kv/updateitem-1kb | - | 8500 (< 9562.5) server latency | 8500 (< 9562.5) server latency | 10625 (< 11687.5) server latency | 10625 (< 11687.5) server latency | 12750 (< 13812.5) server latency | >= 8500 | >= 8500 | >= 8500 |
| txn/twi-hotset | - | 487.5 (< 525) server latency | 525 (< 562.5) server latency | 712.5 (< 750) server latency | 712.5 (< 750) server latency | 8400 (< 9600) server latency | 525 (< 600) | 675 (< 750) | >= 2400 |

Under `always`, Valkey fsyncs the AOF before replying to each write batch, and every option is latency bound at 2 to 3 server cores. The first matrix's `7000 (< 14000)` putitem knees resolve to 9,625 to 10,500. rust-module reaches 14,000 (why it fsyncs less per item is not established here). Hot-set transactions on the Lua and PathHash layouts stay at 490 to 710/s, matching the first matrix (525 to 675), while rust-module goes from `>= 2400` to 8,400.

## FCALL vs EVALSHA (hash-functions vs hash-functions-eval)

Same binary and data layout, with EVALSHA under the serverless emulation conf (FCALL, FUNCTION and others renamed away). Knees are identical on 8 of 9 everysec workloads, and on updateitem they differ by one bisection step (above). Under `always`, putitem is 10,500 (FCALL) vs 9,625 (EVALSHA), one step apart, updateitem is 8,500 for both, and twi-hotset is 487.5 vs 525. CPU per 1k ops at the 50% step is equal within 0.04 s on every workload except scan/full (864 vs 896 s per 1k scans, 4%). Point-workload p50s at the fixed rates agree within 0.1 ms. The 2 to 10% extra Valkey CPU per call that `reports/evalsha.md` measured is invisible end to end, because Valkey is at most 0.9 of the 7 busy server cores.

## pathhash vs pathhash-range (PHPATHSCAN + PHGETALL vs PHRANGE)

Both run on the deps-phrange binary, and only `VALKEY_EXTENDDB_PATHHASH_READS` differs (`scan` vs `phrange`). Point workloads and GSI are identical. query/pk-range CPU at 50% drops from 3.26 to 2.75 s/1k ops (16%), and p50 at 25/50/75% drops from 5.5 to 5.9 ms to 4.8 ms. The knee stays at 1,600, but the failure mode changes. pathhash at 1,700/s saturates both ExtendDB (6.5 cores) and its Valkey thread (0.99 cores, `valkey thread`). pathhash-range at 1,700/s has ExtendDB at 4.1 cores and Valkey at 0.6, and fails on `server_5xx` (12,190 at 1,700/s and 15,742 at 1,800/s in the recheck, with no overload before them). That is a timeout or pool limit in the layout or ExtendDB, not CPU. Cause not established. The 5xx class is the one search showed on pk-range in the first matrix, so the next step is the ExtendDB log for that step: Valkey command timeout vs connection-pool wait. scan/full goes from 2.5 to 3.0/s, at 755 vs 855 s CPU per 1k scans. txn/twi-hotset is 4,200 vs 3,900 everysec and 712.5 for both under `always`. That is one bisection step, since twi-hotset does not read ranges.

## Driver saturation

Every step records xvbench's own CPU, send lag (scheduled time to task start), service time (task start to completion) and server CPU per process (`driver` object in each workload JSON). The highest driver load was 74% of 16 cores (11.9 cores, about 185 us CPU per request) at 64,000 getitem/s, where the server was already at 7.1 of 8 cores. The driver cannot carry much more: at 80% (the driver-bound threshold) it tops out near 70,000 requests/s. Finding read knees above that needs more driver cores (a second driver host, or the 8 idle cores 8-15 added to `XV_LOADGEN_CPUS`) or a cheaper client (SigV4 signing and TLS in the AWS SDK dominate its CPU). No other workload came within 2x of the driver limit. Send lag p50 is about 1 ms on every step (the tokio pacing granularity that `reports/bench-matrix.md` found), and its p99 stayed under 3 ms except in the one transient below.

## Harness changes and the recheck

- `e9941e6`: driver saturation signals, `XV_KNEE_SECS`/`XV_KNEE_RESOLUTION`, and run-matrix pointing branch-only backend files (`pathhash.sh` for pathhash-range, `conf/serverless-emulation.conf` for hash-functions-eval) at the worktree. Without it both backends fail to load on main's harness (`backend-paths.txt` in each run).
- `99c9377`: optional quiesce before each step (`XV_QUIESCE_MAX_SECS`). It is off in the main plan and on in the recheck.
- Latency is still measured from the scheduled time, and `bench/reference-rates.json` is unchanged, so the fixed-rate columns compare directly with the first matrix.

Recheck (`*/recheck-quiesce/`, fresh instance, driver waits until server CPU < 0.5 cores before every step): during the matrix, the steps that followed an overload step failed at rates just above the knee, which suggested left-over server work was depressing the bisection. The recheck rules that out. After a 56,000/s putitem overload the server was idle within the driver's 5 s drain (quiesce wait 1.0 s, 0.05 cores), and the knees reproduce: putitem 35,000, updateitem 29,750, pk-range 1,600 with 1,700 failing again at 6.75 ExtendDB cores. Also reproduced: hash-functions-eval, pathhash and pathhash-range pk-range at 1,600 (< 1,700), pathhash-range twi-hotset 4,200 (< 4,500; matrix 3,900, one step), rust-module pk-range 3,200 (< 3,600; matrix 3,000) and rust-module getitem 56,000 (< 60,000; matrix 48,000 (< 52,000)). Knees near saturation vary by one bisection step between runs (about 7 to 15%); the rust-module getitem difference (two steps) is the largest. Treat the knees as +-1 step.

## Scan/full vs the first matrix

hash-functions scan/full knee: first matrix 5.3, this matrix 2.7, recheck 4.2, and 9.5 in a scan-only run. p50 at the 25% step (2.375/s) tells the same story: 797, 955, 915 and 358 ms. Server CPU per scan: 518, 645, 583 and 342 s per 1k. The valkey binary is ruled out: scan-only on the first matrix's `deps/valkey` (`binary-deps-valkey/`) and on `deps-phrange` (`binary-deps-phrange/`) give the same 356 vs 358 ms, knee 9.5 (< 10.1) for both. Keys added by cond/put-contention are ruled out too, because the recheck ran no cond workload and was still slow (915 ms). What remains is that scan cost depends on what ran earlier on the same ExtendDB and Valkey instance: the recheck ran only putitem, updateitem and pk-range before it, with overload steps up to 56,000 writes/s. ExtendDB's CPU per scan doubles along with Valkey's (0.64 vs 1.21 ExtendDB cores at 2.375/s), so the cost is not only in Valkey. Cause not established. Consequences: (1) scan/full knees from either matrix are history-dependent lower values, not a backend's capacity on a fresh instance. hash-functions on a fresh instance (9.5) exceeds PostgreSQL's 8.3, which also ran after other workloads. (2) Compare scan/full only inside one matrix, all backends having the same history. (3) A per-workload fresh instance (or a scan run first) would remove the effect. This is a harness change for a future matrix, not done here.

## Noise and drift

Foreign = CPU of processes that are not this stage's, cores, 5 s samples. Flag: a 30 s window (6 samples) averaging over 2 foreign cores.

| Backend | Run | Start UTC | Wall s | rc | Mean foreign | Max 30 s foreign | Mean mine | Flag | Top foreign process in worst window |
|---|---|---|---|---|---|---|---|---|---|
| hash-functions | everysec | 19:48:43 | 2053 | 0 | 0.07 | 0.13 | 6.07 | ok | root:host-agent 0.08 |
| hash-functions | always | 22:40:16 | 658 | 0 | 0.06 | 0.10 | 2.42 | ok | root:host-agent 0.04 |
| hash-functions | binary-deps-phrange | 00:42:50 | 302 | 0 | 0.07 | 0.13 | 5.20 | ok | root:host-agent 0.06 |
| hash-functions | binary-deps-valkey | 00:37:06 | 303 | 0 | 0.06 | 0.07 | 5.19 | ok | root:host-agent 0.03 |
| hash-functions | drift-last | 23:36:39 | 875 | 0 | 0.09 | 0.70 | 5.20 | ok | matolson:toolbox 0.38 |
| hash-functions | recheck-quiesce | 23:51:31 | 907 | 0 | 0.07 | 0.17 | 5.63 | ok | root:host-agent 0.08 |
| hash-functions-eval | everysec | 20:23:03 | 2055 | 0 | 0.06 | 0.13 | 6.05 | ok | root:yum 0.05 |
| hash-functions-eval | always | 22:51:21 | 658 | 0 | 0.06 | 0.12 | 2.32 | ok | root:host-agent 0.07 |
| hash-functions-eval | recheck-quiesce | 00:15:17 | 259 | 0 | 0.06 | 0.08 | 6.17 | ok | root:host-agent 0.03 |
| pathhash | everysec | 20:57:25 | 2055 | 0 | 0.07 | 0.29 | 5.99 | ok | root:yum 0.23 |
| pathhash | always | 23:02:26 | 649 | 0 | 0.06 | 0.11 | 2.53 | ok | root:host-agent 0.06 |
| pathhash | recheck-quiesce | 00:19:43 | 261 | 0 | 0.07 | 0.10 | 5.89 | ok | root:host-agent 0.05 |
| pathhash-range | everysec | 21:31:47 | 2055 | 0 | 0.07 | 0.21 | 5.76 | ok | root:host-agent 0.17 |
| pathhash-range | always | 23:13:23 | 649 | 0 | 0.06 | 0.14 | 2.51 | ok | root:host-agent 0.09 |
| pathhash-range | recheck-quiesce | 00:06:45 | 504 | 0 | 0.08 | 0.14 | 3.82 | ok | root:host-agent 0.07 |
| rust-module | everysec | 22:06:10 | 2039 | 0 | 0.17 | 2.60 | 6.11 | RERUN | matolson:rustc 2.28 |
| rust-module | always | 23:24:19 | 733 | 0 | 0.06 | 0.11 | 3.17 | ok | root:yum 0.05 |
| rust-module | recheck-quiesce | 00:24:12 | 494 | 0 | 0.07 | 0.14 | 7.72 | ok | root:ssm-document-wo 0.07 |

The one flag, rust-module everysec, was my own work. At 22:07 to 22:08 UTC I compiled the quiesce driver with `nice -n 19 taskset -c 8-15` (up to 5.3 rustc cores), on CPUs that neither the server (0-7) nor the driver (16-31) use. That window covers the start of rust-module's kv/putitem-1kb (fixed steps). I did not rerun the 34-minute run because of the timebox. Its putitem knee (49,000) was measured after the window, and the window does not overlap any other workload (`noise.jsonl`). The low-rate putitem latencies of that run carry the asterisk. `toolbox` and `find` are the session's tooling and the host's, at up to 1 core.

Drift: hash-functions ran first (19:48) and last (23:36, `drift-last/`, 4 workloads). putitem 35,000, pk-range 1,600 and twi-hotset 4,800 are identical, with fixed-rate p50 within 0.07 ms. getitem's first knee step at 16,000/s failed in the last run (p99 173 ms, 845 `transport` errors) with the server at 2.4 cores and send-lag p99 at 153 ms, so the driver and its connections stalled, not the server. Bisection then stopped at 15,000 because the search never doubled past a failure. The first run passed 60,000. This is a client transient, and the next steps at 14,000 and 15,000 passed with p99 3 ms.

## Spot checks

extenddb-bench's loadgen (`extenddb-bench@55943d4`, 32 HTTP/2 connections) ran kv/putitem-1kb at 3,500/s for 30 s after 10 s warm-up against each backend, at AOF everysec on the same valkey-server (`spot-check/<backend>/`). The harness numbers come from the 3,500/s fixed step. xvbench service time is the new task-start-to-completion measure.

| Backend | xvbench p50 / p99 ms | xvbench service p50 / p99 ms | loadgen p50 / p99 ms | loadgen verdict | Agrees? |
|---|---|---|---|---|---|
| hash-functions | 1.34 / 2.24 | 0.51 / 0.72 | 0.35 / 0.44 | pass | yes |
| hash-functions-eval | 1.36 / 2.28 | 0.52 / 0.74 | 0.36 / 0.47 | pass | yes |
| pathhash | 1.39 / 2.33 | 0.54 / 0.77 | 0.35 / 0.44 | pass | yes |
| pathhash-range | 1.39 / 2.34 | 0.55 / 0.77 | 0.35 / 0.43 | pass | yes |
| rust-module | 1.30 / 2.23 | 0.47 / 0.67 | 0.33 / 0.41 | pass | yes |

The verdicts and the ranking agree. Splitting xvbench's latency confirms the first matrix's diagnosis: about 0.85 ms of its p50 is send lag (the 1 ms tokio pacing granularity). The remaining 0.15 to 0.2 ms over loadgen is xvbench's per-request client cost (AWS SDK, SigV4), and the rest is the same server time.

## Reproducibility

Machine and pinning as in the first matrix: AMD EPYC 9R14, 32 cores, 246 GB, Amazon Linux 2, kernel 5.10.273-289.1133.amzn2int.x86_64. Server (ExtendDB and valkey-server) on CPUs 0-7, driver on 16-31, CPUs 8-15 idle.

Pins: extenddb `2ef56139ef68b1210e67130726e32e550005635f`, extenddb-bench `55943d4376061e4b95202ef76b8936d5875e1fae` (`deps/LOCK`). valkey-server for every run: `~/ext-valkey/deps-phrange/bin/valkey-server`, madolson/valkey `pathhash-range-reads` `ff4ba099827aeeb3c431c9c0c13728d82874668d` on valkey-io/valkey unstable `6c11c7fb22d2`, sha256 `673ee6ed...2d02` (`deps-phrange/LOCK`), recorded per run in `meta.json` `valkey_server`. The exception is `hash-functions/binary-deps-valkey`, which ran `deps/valkey/src/valkey-server` (6c11c7fb, sha256 `274c1ee5...d62c`, the first matrix's binary). Option SHAs (`branch.json`): hash-functions `ef53ecd7ec9c1d6227f8f1bfad60b118c7e8a01f`, hash-functions-eval `f845063bd2206908a8d9a2b3257064e4e45a541c`, pathhash `d54c54d35ef3b24f2dd3f805eb1ff9972b8c7ed4`, pathhash-range `26d0dd238ee46cb1d62904c8ad85369a6b6f3567`, rust-module `85154f8f85f64cdabefc21ecc386db4a4221ced5`. Driver: one build for the whole main plan (sha256 `d8183f89...`, harness `e9941e6`). The recheck and binary runs used the quiesce build (`eae1df21...`, `99c9377`), which with quiesce off behaves the same. `harness_sha` differs per run because results were committed between runs. Only `bench/matrix/` and the README changed between them, and the one dirty file in the first run is `summarize-followup.py`.

Profile `full` with `XV_FIXED_SECS=30` (same as the first matrix, so the fixed-rate columns are comparable), `XV_KNEE_SECS=20` (first matrix 30), `XV_KNEE_MAX_STEPS=6` (first matrix 2) and `XV_KNEE_RESOLUTION=1.1`. Dataset, seed 42, SLA and `bench/reference-rates.json` are unchanged (sha256 in `meta.json`). Durability: AOF `everysec` for all nine workloads, then `always` for kv/putitem-1kb, kv/updateitem-1kb and txn/twi-hotset, read back into each `meta.json` (hash-functions-eval reads `appendfsync` from valkey.conf because CONFIG is renamed).

```
(cd bench/driver && cargo build --release)
XV_STAGE=followup-matrix XV_PORT_BASE=21900 \
XV_VALKEY_SERVER=$HOME/ext-valkey/deps-phrange/bin/valkey-server XV_VALKEY_CLI=$HOME/ext-valkey/deps-phrange/bin/valkey-cli \
XV_FIXED_SECS=30 XV_KNEE_SECS=20 XV_KNEE_MAX_STEPS=6 XV_KNEE_RESOLUTION=1.1 \
  bench/matrix/run-all.sh results/matrix/2026-11-20-followup results/matrix/2026-11-20-followup/plan.txt
# recheck: same env plus XV_QUIESCE_MAX_SECS=60, plan-recheck.txt
# binary check: XV_QUIESCE_MAX_SECS=60; plan-binary.txt with XV_VALKEY_SERVER unset, plan-binary2.txt with it set
XV_STAGE=followup-matrix XV_PORT_BASE=21900 XV_VALKEY_SERVER=... XV_VALKEY_CLI=... \
XV_SPOT_MATRIX_DIR=results/matrix/2026-11-20-followup \
XV_SPOT_BACKENDS="hash-functions hash-functions-eval pathhash pathhash-range rust-module" \
  bench/matrix/spot-all.sh results/matrix/2026-11-20-followup/spot-check 3500 30
python3 -I bench/matrix/summarize-followup.py results/matrix/2026-11-20-followup results/matrix/2026-11-20
```

The wrapper scripts that ran these are `wrappers/` (copies of `~/ext-valkey/state/followup-matrix-*.sh`). Layout: `<backend>/<label>/` with labels `everysec`, `always`, `drift-last`, `recheck-quiesce`, `binary-deps-valkey` and `binary-deps-phrange`. Each holds the per-workload JSON (every step, with its `driver` object), `meta.json`, `setup.json`, `backend.sh` (the copy actually sourced), `backend-paths.txt`, `quiet-before.txt` and `window.json`. `noise.jsonl` and `progress.log` cover everything. Wall time per everysec run is about 2,050 s.


## Per-workload tables

Columns as in the first matrix, plus the bound attribution. The `postgres (first matrix)` row is the reference. Runs: `everysec`, `always`, `drift-last`, `recheck-quiesce` (quiesced, subset), and `binary-*` (scan/full only).

### kv/putitem-1kb

| Backend | Run | Knee (ops/s) | Knee steps | p50, p99, p999 ms at 25% / 50% / 75% of PG knee | Errors by class (rate: errors) | CPU s / 1k ops at 50% | Bytes / kv item | Durability | Bound (lowest failing step, or highest step) |
|---|---|---|---|---|---|---|---|---|---|
| postgres (first matrix) | default | 7000 (< 14000) | 7000 pass, 14000 fail | 2.78, 8.77, 28.67 / 2.74, 8.99, 30.29 / 3.03, 27.14, 33.63 | 14000: lg_overload=192969 | 0.56 | 1216 | sync_commit=on | not recorded (first-matrix driver) |
| hash-functions | everysec | 35000 (< 42000) | 7000 pass, 14000 pass, 28000 pass, 56000 fail, 42000 fail, 35000 pass | 1.25, 2.57, 3.07 / 1.34, 2.24, 3.15 / 1.51, 2.66, 9.55 | 56000: lg_overload=288838; 42000: lg_overload=49724 | 0.23 | 1436 | AOF everysec | server CPU: at 42000/s driver 54%, lag p99 2.49 ms, service p99 616.45 ms, ExtendDB 6.41 / Valkey 0.78 cores |
| hash-functions | always | 10500 (< 11375) | 7000 pass, 14000 fail, 10500 pass, 12250 fail, 11375 fail | 5.95, 9.52, 16.99 / 6.39, 10.01, 17.05 / 6.84, 11.05, 18.67 | 14000: lg_overload=30131,timeout=3,transport=2 | 0.22 | 1436 | AOF always | server latency: at 11375/s driver 16%, lag p99 2.23 ms, service p99 233.34 ms, ExtendDB 2.07 / Valkey 0.24 cores |
| hash-functions | drift-last | 35000 (< 42000) | 7000 pass, 14000 pass, 28000 pass, 56000 fail, 42000 fail, 35000 pass | 1.25, 2.64, 3.1 / 1.35, 2.27, 5.52 / 1.52, 2.68, 10.24 | 56000: lg_overload=298900; 42000: lg_overload=58609 | 0.23 | 1436 | AOF everysec | server CPU: at 42000/s driver 52%, lag p99 2.43 ms, service p99 503.81 ms, ExtendDB 6.41 / Valkey 0.77 cores |
| hash-functions | recheck-quiesce | 35000 (< 42000) | 7000 pass, 14000 pass, 28000 pass, 56000 fail, 42000 fail, 35000 pass | 1.25, 2.63, 3.04 / 1.35, 2.25, 3.16 / 1.51, 2.66, 9.72 | 56000: lg_overload=301744; 42000: lg_overload=58198 | 0.23 | 1436 | AOF everysec | server CPU: at 42000/s driver 53%, lag p99 2.42 ms, service p99 551.42 ms, ExtendDB 6.42 / Valkey 0.77 cores |
| hash-functions-eval | everysec | 35000 (< 42000) | 7000 pass, 14000 pass, 28000 pass, 56000 fail, 42000 fail, 35000 pass | 1.24, 2.58, 3.04 / 1.36, 2.28, 3.58 / 1.55, 2.69, 9.23 | 56000: lg_overload=324767; 42000: lg_overload=89587 | 0.23 | 1436 | AOF everysec | server CPU: at 42000/s driver 53%, lag p99 2.48 ms, service p99 614.4 ms, ExtendDB 6.38 / Valkey 0.79 cores |
| hash-functions-eval | always | 9625 (< 10500) | 7000 pass, 14000 fail, 10500 fail, 8750 pass, 9625 pass | 5.97, 9.27, 19.07 / 6.39, 9.5, 14.77 / 6.92, 11.3, 17.66 | 14000: lg_overload=41682,timeout=4,transport=2 | 0.22 | 1435 | AOF always | server latency: at 10500/s driver 14%, lag p99 2.21 ms, service p99 198.4 ms, ExtendDB 1.9 / Valkey 0.24 cores |
| pathhash | everysec | 35000 (< 42000) | 7000 pass, 14000 pass, 28000 pass, 56000 fail, 42000 fail, 35000 pass | 1.25, 2.57, 3.63 / 1.39, 2.33, 2.96 / 1.69, 2.77, 4.16 | 56000: lg_overload=338346; 42000: lg_overload=100769 | 0.24 | 1328 | AOF everysec | server CPU: at 42000/s driver 52%, lag p99 2.67 ms, service p99 385.79 ms, ExtendDB 6.2 / Valkey 0.89 cores |
| pathhash | always | 10500 (< 11375) | 7000 pass, 14000 fail, 10500 pass, 12250 fail, 11375 fail | 5.95, 9.24, 16.14 / 6.5, 9.4, 15.35 / 7.12, 11.56, 20.29 | 14000: lg_overload=30417 | 0.22 | 1328 | AOF always | server latency: at 11375/s driver 15%, lag p99 2.23 ms, service p99 172.29 ms, ExtendDB 2.01 / Valkey 0.29 cores |
| pathhash-range | everysec | 35000 (< 42000) | 7000 pass, 14000 pass, 28000 pass, 56000 fail, 42000 fail, 35000 pass | 1.27, 2.51, 3.19 / 1.39, 2.33, 3.6 / 1.67, 2.76, 6.61 | 56000: lg_overload=319446; 42000: lg_overload=82374 | 0.24 | 1328 | AOF everysec | server CPU: at 42000/s driver 53%, lag p99 2.68 ms, service p99 371.2 ms, ExtendDB 6.22 / Valkey 0.89 cores |
| pathhash-range | always | 10500 (< 11375) | 7000 pass, 14000 fail, 10500 pass, 12250 fail, 11375 fail | 5.96, 8.99, 14.07 / 6.5, 9.57, 14.82 / 7.12, 11.18, 19.79 | 14000: lg_overload=29372 | 0.22 | 1328 | AOF always | server latency: at 11375/s driver 16%, lag p99 2.23 ms, service p99 156.29 ms, ExtendDB 2.02 / Valkey 0.3 cores |
| rust-module | everysec | 49000 (< 56000) | 7000 pass, 14000 pass, 28000 pass, 56000 fail, 42000 pass, 49000 pass | 1.2, 2.65, 8.84 / 1.3, 2.23, 3.88 / 1.43, 2.41, 8.99 | 56000: lg_overload=157367 | 0.22 | 1576 | AOF everysec | server CPU: at 56000/s driver 62%, lag p99 3.15 ms, service p99 352.77 ms, ExtendDB 6.53 / Valkey 0.46 cores |
| rust-module | always | 14000 (< 15750) | 7000 pass, 14000 pass, 28000 fail, 21000 fail, 17500 fail, 15750 fail | 5.69, 8.55, 10.35 / 5.99, 9.2, 15.78 / 6.27, 9.21, 13.38 | 28000: lg_overload=238728; 21000: lg_overload=99998; 17500: lg_overload=26669 | 0.2 | 1577 | AOF always | server latency: at 15750/s driver 22%, lag p99 2.24 ms, service p99 251.01 ms, ExtendDB 2.52 / Valkey 0.15 cores |

### kv/getitem-1kb

| Backend | Run | Knee (ops/s) | Knee steps | p50, p99, p999 ms at 25% / 50% / 75% of PG knee | Errors by class (rate: errors) | CPU s / 1k ops at 50% | Bytes / kv item | Durability | Bound (lowest failing step, or highest step) |
|---|---|---|---|---|---|---|---|---|---|
| postgres (first matrix) | default | 16000 (< 32000) | 16000 pass, 32000 fail | 1.43, 2.35, 2.52 / 1.76, 3, 3.23 / 1.64, 4.17, 7.12 | 32000: lg_overload=321348 | 0.28 | 1216 | sync_commit=on | not recorded (first-matrix driver) |
| hash-functions | everysec | 60000 (< 64000) | 16000 pass, 32000 pass, 64000 fail, 48000 pass, 56000 pass, 60000 pass | 1.33, 2.39, 3.05 / 1.47, 2.46, 7.83 / 1.66, 2.81, 2.97 | 64000: lg_overload=169911 | 0.18 | 1436 | AOF everysec | server CPU: at 64000/s driver 71%, lag p99 2.49 ms, service p99 279.55 ms, ExtendDB 7.35 / Valkey 0.18 cores |
| hash-functions | drift-last | 15000 (< 16000) | 16000 fail, 14000 pass, 15000 pass | 1.32, 2.21, 2.96 / 1.45, 2.46, 8.56 / 1.66, 2.81, 2.98 | 16000: transport=845 | 0.18 | 1436 | AOF everysec | driver: at 16000/s driver 21%, lag p99 153.6 ms, service p99 30.51 ms, ExtendDB 2.39 / Valkey 0.17 cores |
| hash-functions-eval | everysec | 60000 (< 64000) | 16000 pass, 32000 pass, 64000 fail, 48000 pass, 56000 pass, 60000 pass | 1.32, 2.19, 2.93 / 1.46, 2.46, 12.71 / 1.65, 2.8, 2.97 | 64000: lg_overload=224894 | 0.18 | 1436 | AOF everysec | server CPU: at 64000/s driver 69%, lag p99 2.52 ms, service p99 256.51 ms, ExtendDB 7.38 / Valkey 0.16 cores |
| pathhash | everysec | 56000 (< 60000) | 16000 pass, 32000 pass, 64000 fail, 48000 pass, 56000 pass, 60000 fail | 1.34, 2.23, 3.01 / 1.46, 2.5, 11.5 / 1.78, 2.93, 3.1 | 64000: lg_overload=232208; 60000: lg_overload=47894 | 0.19 | 1328 | AOF everysec | server CPU: at 60000/s driver 71%, lag p99 2.24 ms, service p99 227.33 ms, ExtendDB 7.06 / Valkey 0.41 cores |
| pathhash-range | everysec | 56000 (< 60000) | 16000 pass, 32000 pass, 64000 fail, 48000 pass, 56000 pass, 60000 fail | 1.33, 2.2, 2.96 / 1.47, 2.5, 12.28 / 1.78, 2.92, 3.08 | 64000: lg_overload=216722,transport=98223; 60000: lg_overload=137206 | 0.19 | 1328 | AOF everysec | server CPU: at 60000/s driver 71%, lag p99 2.51 ms, service p99 274.18 ms, ExtendDB 7.12 / Valkey 0.37 cores |
| rust-module | everysec | 48000 (< 52000) | 16000 pass, 32000 pass, 64000 fail, 48000 pass, 56000 fail, 52000 fail | 1.31, 2.23, 3.05 / 1.45, 2.46, 14.36 / 1.63, 2.79, 2.98 | 64000: lg_overload=81271,transport=173771; 56000: lg_overload=7484; 52000: lg_overload=920,transport=1185 | 0.18 | 1576 | AOF everysec | server CPU: at 52000/s driver 67%, lag p99 2.36 ms, service p99 248.83 ms, ExtendDB 7.14 / Valkey 0.18 cores |
| rust-module | recheck-quiesce | 56000 (< 60000) | 16000 pass, 32000 pass, 64000 fail, 48000 pass, 56000 pass, 60000 fail | 1.35, 2.21, 2.68 / 1.47, 2.48, 2.71 / 1.65, 2.8, 3.04 | 64000: lg_overload=150990; 60000: lg_overload=32400,transport=493 | 0.19 | 1576 | AOF everysec | server CPU: at 60000/s driver 70%, lag p99 2.19 ms, service p99 209.28 ms, ExtendDB 7.07 / Valkey 0.36 cores |

### kv/updateitem-1kb

| Backend | Run | Knee (ops/s) | Knee steps | p50, p99, p999 ms at 25% / 50% / 75% of PG knee | Errors by class (rate: errors) | CPU s / 1k ops at 50% | Bytes / kv item | Durability | Bound (lowest failing step, or highest step) |
|---|---|---|---|---|---|---|---|---|---|
| postgres (first matrix) | default | 4250 (< 8500) | 4250 pass, 8500 fail | 2.88, 5.07, 17.45 / 3.4, 6.01, 25.73 / 3.51, 9.18, 29.01 | 8500: lg_overload=106943 | 0.8 | 1216 | sync_commit=on | not recorded (first-matrix driver) |
| hash-functions | everysec | 29750 (< 34000) | 4250 pass, 8500 pass, 17000 pass, 34000 fail, 25500 pass, 29750 pass | 1.29, 2.11, 3.03 / 1.34, 2.21, 3.03 / 1.42, 2.43, 3.39 | 34000: lg_overload=92961,timeout=18,transport=12 | 0.32 | 1436 | AOF everysec | server CPU: at 34000/s driver 45%, lag p99 1.84 ms, service p99 897.02 ms, ExtendDB 6.48 / Valkey 0.73 cores |
| hash-functions | always | 8500 (< 9562.5) | 4250 pass, 8500 pass, 17000 fail, 12750 fail, 10625 fail, 9562.5 fail | 11.74, 14.4, 20.46 / 12.22, 15.62, 23.86 / 12.82, 18.46, 25.36 | 17000: lg_overload=117190; 12750: lg_overload=25923,timeout=1 | 0.31 | 1436 | AOF always | server latency: at 9562.5/s driver 13%, lag p99 2.18 ms, service p99 99.45 ms, ExtendDB 2.42 / Valkey 0.25 cores |
| hash-functions | recheck-quiesce | 29750 (< 34000) | 4250 pass, 8500 pass, 17000 pass, 34000 fail, 25500 pass, 29750 pass | 1.28, 2.1, 3.02 / 1.35, 2.23, 12.03 / 1.42, 2.42, 3.77 | 34000: lg_overload=73550 | 0.32 | 1436 | AOF everysec | server CPU: at 34000/s driver 45%, lag p99 1.87 ms, service p99 772.61 ms, ExtendDB 6.47 / Valkey 0.75 cores |
| hash-functions-eval | everysec | 21250 (< 25500) | 4250 pass, 8500 pass, 17000 pass, 34000 fail, 25500 fail, 21250 pass | 1.29, 2.1, 2.98 / 1.35, 2.22, 2.37 / 1.42, 2.44, 3.23 | 34000: lg_overload=112615 | 0.32 | 1436 | AOF everysec | server CPU: at 25500/s driver 34%, lag p99 1.36 ms, service p99 186.88 ms, ExtendDB 6.11 / Valkey 0.83 cores |
| hash-functions-eval | always | 8500 (< 9562.5) | 4250 pass, 8500 pass, 17000 fail, 12750 fail, 10625 fail, 9562.5 fail | 11.78, 15.54, 26.56 / 12.27, 15.57, 23.47 / 12.93, 20.64, 37.5 | 17000: lg_overload=123773,timeout=10,transport=7; 12750: lg_overload=34418,timeout=13,transport=11 | 0.3 | 1435 | AOF always | server latency: at 9562.5/s driver 13%, lag p99 2.18 ms, service p99 159.49 ms, ExtendDB 2.39 / Valkey 0.26 cores |
| pathhash | everysec | 29750 (< 34000) | 4250 pass, 8500 pass, 17000 pass, 34000 fail, 25500 pass, 29750 pass | 1.33, 2.16, 2.46 / 1.35, 2.23, 2.44 / 1.42, 2.41, 3.22 | 34000: lg_overload=80753 | 0.33 | 1328 | AOF everysec | server CPU: at 34000/s driver 45%, lag p99 1.86 ms, service p99 451.58 ms, ExtendDB 6.45 / Valkey 0.72 cores |
| pathhash | always | 10625 (< 11687.5) | 4250 pass, 8500 pass, 17000 fail, 12750 fail, 10625 pass, 11687.5 fail | 11.55, 16.89, 25.39 / 11.9, 17.49, 29.84 / 12.52, 17.74, 32.13 | 17000: lg_overload=89203; 12750: lg_overload=7550 | 0.3 | 1328 | AOF always | server latency: at 11687.5/s driver 16%, lag p99 2.18 ms, service p99 202.62 ms, ExtendDB 2.8 / Valkey 0.28 cores |
| pathhash-range | everysec | 29750 (< 34000) | 4250 pass, 8500 pass, 17000 pass, 34000 fail, 25500 pass, 29750 pass | 1.34, 2.21, 2.51 / 1.35, 2.22, 2.38 / 1.43, 2.4, 2.9 | 34000: lg_overload=103676 | 0.33 | 1328 | AOF everysec | server CPU: at 34000/s driver 45%, lag p99 1.91 ms, service p99 478.72 ms, ExtendDB 6.48 / Valkey 0.69 cores |
| pathhash-range | always | 10625 (< 11687.5) | 4250 pass, 8500 pass, 17000 fail, 12750 fail, 10625 pass, 11687.5 fail | 11.54, 15.13, 26.32 / 11.97, 16.25, 22.06 / 12.42, 15.43, 30 | 17000: lg_overload=89939; 12750: lg_overload=7673 | 0.3 | 1328 | AOF always | server latency: at 11687.5/s driver 16%, lag p99 2.19 ms, service p99 232.19 ms, ExtendDB 2.81 / Valkey 0.28 cores |
| rust-module | everysec | 34000 (< 51000) | 4250 pass, 8500 pass, 17000 pass, 34000 pass, 68000 fail, 51000 fail | 1.25, 2.72, 3.02 / 1.28, 2.19, 3 / 1.36, 2.26, 3.22 | 68000: lg_overload=628427; 51000: lg_overload=350414 | 0.27 | 1576 | AOF everysec | server CPU: at 51000/s driver 49%, lag p99 2.86 ms, service p99 408.83 ms, ExtendDB 6.6 / Valkey 0.45 cores |
| rust-module | always | 12750 (< 13812.5) | 4250 pass, 8500 pass, 17000 fail, 12750 pass, 14875 fail, 13812.5 fail | 5.47, 7.98, 15.25 / 5.84, 9.6, 18.19 / 6.02, 8.81, 14.73 | 17000: lg_overload=44725 | 0.26 | 1577 | AOF always | server latency: at 13812.5/s driver 19%, lag p99 2.19 ms, service p99 197.76 ms, ExtendDB 2.79 / Valkey 0.18 cores |

### kv/mixed-rw

| Backend | Run | Knee (ops/s) | Knee steps | p50, p99, p999 ms at 25% / 50% / 75% of PG knee | Errors by class (rate: errors) | CPU s / 1k ops at 50% | Bytes / kv item | Durability | Bound (lowest failing step, or highest step) |
|---|---|---|---|---|---|---|---|---|---|
| postgres (first matrix) | default | 16000 (< 32000) | 16000 pass, 32000 fail | 1.55, 4.31, 8.97 / 1.83, 5.05, 15.73 / 1.8, 16.73, 31.61 | 32000: lg_overload=464456 | 0.35 | 1216 | sync_commit=on | not recorded (first-matrix driver) |
| hash-functions | everysec | 44000 (< 48000) | 16000 pass, 32000 pass, 64000 fail, 48000 fail, 40000 pass, 44000 pass | 1.35, 2.28, 3.02 / 1.56, 2.69, 3.3 / 1.78, 3.13, 3.44 | 64000: lg_overload=319518; 48000: lg_overload=10763 | 0.2 | 1436 | AOF everysec | server CPU: at 48000/s driver 63%, lag p99 2.41 ms, service p99 317.95 ms, ExtendDB 7.08 / Valkey 0.36 cores |
| hash-functions-eval | everysec | 44000 (< 48000) | 16000 pass, 32000 pass, 64000 fail, 48000 fail, 40000 pass, 44000 pass | 1.34, 2.23, 2.84 / 1.55, 2.69, 2.91 / 1.77, 3.15, 5.69 | 64000: lg_overload=347790; 48000: lg_overload=46562 | 0.2 | 1436 | AOF everysec | server CPU: at 48000/s driver 63%, lag p99 2.49 ms, service p99 346.11 ms, ExtendDB 7.03 / Valkey 0.36 cores |
| pathhash | everysec | 36000 (< 40000) | 16000 pass, 32000 pass, 64000 fail, 48000 fail, 40000 fail, 36000 pass | 1.36, 2.24, 2.62 / 1.69, 2.82, 3.04 / 1.73, 3.25, 4.34 | 64000: lg_overload=348446; 48000: lg_overload=64851 | 0.2 | 1328 | AOF everysec | server latency: at 40000/s driver 49%, lag p99 1.33 ms, service p99 104 ms, ExtendDB 5.83 / Valkey 0.71 cores |
| pathhash-range | everysec | 36000 (< 40000) | 16000 pass, 32000 pass, 64000 fail, 48000 fail, 40000 fail, 36000 pass | 1.36, 2.27, 3.15 / 1.67, 2.81, 3.01 / 1.74, 3.24, 4.7 | 64000: lg_overload=347748; 48000: lg_overload=45994 | 0.2 | 1328 | AOF everysec | server latency: at 40000/s driver 50%, lag p99 1.34 ms, service p99 100.99 ms, ExtendDB 5.8 / Valkey 0.71 cores |
| rust-module | everysec | 44000 (< 48000) | 16000 pass, 32000 pass, 64000 fail, 48000 fail, 40000 pass, 44000 pass | 1.37, 2.26, 2.91 / 1.49, 2.58, 2.77 / 1.81, 3.07, 8.07 | 64000: lg_overload=265544 | 0.2 | 1576 | AOF everysec | server CPU: at 48000/s driver 60%, lag p99 1.58 ms, service p99 114.94 ms, ExtendDB 6.48 / Valkey 0.56 cores |

### cond/put-contention

| Backend | Run | Knee (ops/s) | Knee steps | p50, p99, p999 ms at 25% / 50% / 75% of PG knee | Errors by class (rate: errors) | CPU s / 1k ops at 50% | Bytes / kv item | Durability | Bound (lowest failing step, or highest step) |
|---|---|---|---|---|---|---|---|---|---|
| postgres (first matrix) | default | 6000 (< 12000) | 6000 pass, 12000 fail | 2.06, 4.54, 7.97 / 1.89, 4.75, 5.5 / 1.98, 6.47, 9.23 | 12000: lg_overload=170259 | 0.64 | 1216 | sync_commit=on | not recorded (first-matrix driver) |
| hash-functions | everysec | 42000 (< 48000) | 6000 pass, 12000 pass, 24000 pass, 48000 fail, 36000 pass, 42000 pass | 1.26, 2.57, 2.95 / 1.33, 2.3, 2.93 / 1.42, 2.53, 2.89 | 48000: lg_overload=106439 | 0.24 | 1436 | AOF everysec | server CPU: at 48000/s driver 56%, lag p99 1.97 ms, service p99 779.77 ms, ExtendDB 7.18 / Valkey 0.35 cores |
| hash-functions-eval | everysec | 42000 (< 48000) | 6000 pass, 12000 pass, 24000 pass, 48000 fail, 36000 pass, 42000 pass | 1.26, 2.52, 2.94 / 1.32, 2.31, 3 / 1.43, 2.56, 2.91 | 48000: lg_overload=118900 | 0.24 | 1436 | AOF everysec | server CPU: at 48000/s driver 57%, lag p99 2.01 ms, service p99 925.7 ms, ExtendDB 7.08 / Valkey 0.36 cores |
| pathhash | everysec | 24000 (< 30000) | 6000 pass, 12000 pass, 24000 pass, 48000 fail, 36000 fail, 30000 fail | 1.31, 2.2, 2.94 / 1.36, 2.25, 2.52 / 1.5, 2.6, 2.77 | 48000: lg_overload=224707; 36000: lg_overload=47823 | 0.27 | 1328 | AOF everysec | server latency: at 30000/s driver 38%, lag p99 1.29 ms, service p99 119.74 ms, ExtendDB 5.89 / Valkey 0.7 cores |
| pathhash-range | everysec | 24000 (< 30000) | 6000 pass, 12000 pass, 24000 pass, 48000 fail, 36000 fail, 30000 fail | 1.3, 2.22, 2.96 / 1.38, 2.24, 2.49 / 1.5, 2.59, 2.78 | 48000: lg_overload=216997; 36000: lg_overload=34088 | 0.27 | 1328 | AOF everysec | server latency: at 30000/s driver 38%, lag p99 1.33 ms, service p99 253.18 ms, ExtendDB 5.91 / Valkey 0.65 cores |
| rust-module | everysec | 48000 (< 72000) | 6000 pass, 12000 pass, 24000 pass, 48000 pass, 96000 fail, 72000 fail | 1.27, 2.42, 2.88 / 1.29, 2.19, 2.79 / 1.4, 2.3, 2.5 | 96000: lg_overload=1017137; 72000: lg_overload=627028 | 0.23 | 1576 | AOF everysec | server CPU: at 72000/s driver 54%, lag p99 1.93 ms, service p99 565.76 ms, ExtendDB 6.85 / Valkey 0.3 cores |

### query/pk-range

| Backend | Run | Knee (ops/s) | Knee steps | p50, p99, p999 ms at 25% / 50% / 75% of PG knee | Errors by class (rate: errors) | CPU s / 1k ops at 50% | Bytes / kv item | Durability | Bound (lowest failing step, or highest step) |
|---|---|---|---|---|---|---|---|---|---|
| postgres (first matrix) | default | 1600 (< 3200) | 1600 pass, 3200 fail | 4.86, 6.36, 7.37 / 4.86, 6.55, 8.34 / 5.2, 7.78, 11.39 | 3200: lg_overload=28658 | 3.4 | 1216 | sync_commit=on | not recorded (first-matrix driver) |
| hash-functions | everysec | 1600 (< 1700) | 1600 pass, 3200 fail, 2400 fail, 2000 fail, 1800 fail, 1700 fail | 5.23, 6.52, 6.83 / 5.14, 7.37, 185.73 / 5.14, 6.8, 7.45 | 3200: lg_overload=23710; 2400: lg_overload=7377 | 2.9 | 1436 | AOF everysec | server CPU: at 1700/s driver 13%, lag p99 1.74 ms, service p99 1678.34 ms, ExtendDB 6.77 / Valkey 0.67 cores |
| hash-functions | drift-last | 1600 (< 1700) | 1600 pass, 3200 fail, 2400 fail, 2000 fail, 1800 fail, 1700 fail | 5.18, 6.52, 7.05 / 5.1, 6.83, 7.43 / 5.08, 6.8, 7.79 | 3200: lg_overload=21177; 2400: lg_overload=5417 | 2.83 | 1436 | AOF everysec | server CPU: at 1700/s driver 13%, lag p99 1.71 ms, service p99 1276.93 ms, ExtendDB 6.75 / Valkey 0.69 cores |
| hash-functions | recheck-quiesce | 1600 (< 1700) | 1600 pass, 3200 fail, 2400 fail, 2000 fail, 1800 fail, 1700 fail | 4.71, 5.92, 6.39 / 4.93, 6.64, 7.38 / 4.92, 6.61, 7.26 | 3200: lg_overload=19979; 2400: lg_overload=4771 | 2.68 | 1436 | AOF everysec | server CPU: at 1700/s driver 13%, lag p99 1.72 ms, service p99 1118.21 ms, ExtendDB 6.75 / Valkey 0.69 cores |
| hash-functions-eval | everysec | 1600 (< 1700) | 1600 pass, 3200 fail, 2400 fail, 2000 fail, 1800 fail, 1700 fail | 5.41, 6.73, 7.06 / 5.2, 7.68, 197.12 / 5.22, 6.92, 7.62 | 3200: lg_overload=25591; 2400: lg_overload=9024; 2000: lg_overload=1128 | 2.94 | 1436 | AOF everysec | server CPU: at 1700/s driver 13%, lag p99 1.71 ms, service p99 2299.9 ms, ExtendDB 6.75 / Valkey 0.67 cores |
| hash-functions-eval | recheck-quiesce | 1600 (< 1700) | 1600 pass, 3200 fail, 2400 fail, 2000 fail, 1800 fail, 1700 fail | 4.24, 5.59, 6 / 4.82, 6.5, 7.17 / 4.82, 6.44, 6.98 | 3200: lg_overload=19785; 2400: lg_overload=4134 | 2.59 | 1435 | AOF everysec | server CPU: at 1700/s driver 13%, lag p99 1.69 ms, service p99 973.82 ms, ExtendDB 6.77 / Valkey 0.67 cores |
| pathhash | everysec | 1600 (< 1700) | 1600 pass, 3200 fail, 2400 fail, 2000 fail, 1800 fail, 1700 fail | 5.54, 7.12, 7.87 / 5.82, 9.49, 213.63 / 5.92, 7.97, 8.78 | 3200: lg_overload=27953; 2400: lg_overload=9949; 2000: lg_overload=1574 | 3.26 | 1328 | AOF everysec | valkey thread: at 1700/s driver 12%, lag p99 1.6 ms, service p99 1681.41 ms, ExtendDB 6.37 / Valkey 0.99 cores |
| pathhash | recheck-quiesce | 1600 (< 1700) | 1600 pass, 3200 fail, 2400 fail, 2000 fail, 1800 fail, 1700 fail | 4.31, 5.6, 5.93 / 5.24, 6.95, 7.54 / 5.32, 7.12, 7.88 | 3200: lg_overload=27015; 2400: lg_overload=9221; 2000: lg_overload=1115 | 2.67 | 1328 | AOF everysec | valkey thread: at 1700/s driver 12%, lag p99 1.58 ms, service p99 1122.3 ms, ExtendDB 6.5 / Valkey 0.99 cores |
| pathhash-range | everysec | 1600 (< 1700) | 1600 pass, 3200 fail, 2400 fail, 2000 fail, 1800 fail, 1700 fail | 4.88, 6.06, 6.7 / 4.79, 9.79, 224.13 / 4.78, 6.54, 7.42 | 3200: lg_overload=34317; 2400: lg_overload=11764,server_5xx=21849; 2000: lg_overload=2210,server_5xx=23542; 1800: lg_overload=5349,server_5xx=4882; 1700: server_5xx=16102 | 2.75 | 1328 | AOF everysec | server latency: at 1700/s driver 11%, lag p99 2.11 ms, service p99 4104.19 ms, ExtendDB 3.85 / Valkey 0.55 cores |
| pathhash-range | recheck-quiesce | 1600 (< 1700) | 1600 pass, 3200 fail, 2400 fail, 2000 fail, 1800 fail, 1700 fail | 4.16, 5.47, 6.13 / 4.42, 6.2, 6.9 / 4.36, 6.02, 6.9 | 3200: lg_overload=33609; 2400: lg_overload=11948,server_5xx=17769; 2000: lg_overload=6941,server_5xx=8749; 1800: server_5xx=15742; 1700: server_5xx=12190 | 2.34 | 1328 | AOF everysec | server latency: at 1700/s driver 11%, lag p99 2.1 ms, service p99 3758.08 ms, ExtendDB 4.08 / Valkey 0.59 cores |
| rust-module | everysec | 3000 (< 3200) | 1600 pass, 3200 fail, 2400 pass, 2800 pass, 3000 pass | 4.93, 7.39, 8.54 / 4.83, 7.42, 199.81 / 4.11, 5.8, 6.47 | 0 | 2.78 | 1576 | AOF everysec | server CPU: at 3200/s driver 24%, lag p99 1.42 ms, service p99 546.82 ms, ExtendDB 6.89 / Valkey 0.33 cores |
| rust-module | recheck-quiesce | 3200 (< 3600) | 1600 pass, 3200 pass, 6400 fail, 4800 fail, 4000 fail, 3600 fail | 3.13, 4.43, 4.62 / 3.2, 4.12, 4.48 / 3.23, 4.33, 4.56 | 6400: lg_overload=45478; 4800: lg_overload=16162; 4000: lg_overload=3738; 3600: server_5xx=4219 | 1.43 | 1576 | AOF everysec | server CPU: at 3600/s driver 29%, lag p99 1.55 ms, service p99 2416.64 ms, ExtendDB 6.8 / Valkey 0.35 cores |

### scan/full

| Backend | Run | Knee (ops/s) | Knee steps | p50, p99, p999 ms at 25% / 50% / 75% of PG knee | Errors by class (rate: errors) | CPU s / 1k ops at 50% | Bytes / kv item | Durability | Bound (lowest failing step, or highest step) |
|---|---|---|---|---|---|---|---|---|---|
| postgres (first matrix) | default | 8.3 (< 9.5) | 9.5 fail, 8.3 pass | 475.13, 501.76, 501.76 / 610.3, 672.77, 710.65 / 755.71, 827.9, 841.22 | 0 | 574.7 | 1216 | sync_commit=on | not recorded (first-matrix driver) |
| hash-functions | everysec | 2.7 (< 2.8) | 3.6 fail, 3 fail, 2.7 pass, 2.8 fail | 955.39, 1051.65, 1051.65 / 1075.2, 1179.65, 1184.77 FAIL / 2568.19, 3305.47, 3424.26 FAIL | 0 | 863.73 | 1436 | AOF everysec | server latency: at 2.8/s driver 1%, lag p99 5.86 ms, service p99 1135.62 ms, ExtendDB 1.85 / Valkey 0.2 cores |
| hash-functions | binary-deps-phrange | 9.5 (< 10.1) | 9.5 pass, 19 fail, 14.2 fail, 11.9 fail, 10.7 fail, 10.1 fail | 357.89, 422.91, 422.91 / 587.77, 656.38, 666.11 / 642.56, 708.61, 715.26 | 19: timeout=141; 14: timeout=1 | 404.3 | 1436 | AOF everysec | server latency: at 10.1/s driver 5%, lag p99 5.83 ms, service p99 1807.36 ms, ExtendDB 5.91 / Valkey 0.73 cores |
| hash-functions | binary-deps-valkey | 9.5 (< 10.1) | 9.5 pass, 19 fail, 14.2 fail, 11.9 fail, 10.7 fail, 10.1 fail | 356.1, 420.35, 420.35 / 589.31, 655.87, 656.38 / 642.56, 714.24, 721.92 | 19: timeout=128; 14: timeout=1 | 410.85 | 1436 | AOF everysec | server latency: at 10.1/s driver 5%, lag p99 5.86 ms, service p99 1756.16 ms, ExtendDB 5.94 / Valkey 0.71 cores |
| hash-functions | recheck-quiesce | 4.2 (< 4.5) | 3.6 pass, 4.2 pass, 4.5 fail | 914.94, 989.18, 989.18 / 1018.88, 1070.08, 1080.32 FAIL / 1632.26, 1793.02, 1860.61 FAIL | 0 | 815.42 | 1436 | AOF everysec | server latency: at 4.5/s driver 2%, lag p99 6.32 ms, service p99 1115.13 ms, ExtendDB 3.34 / Valkey 0.33 cores |
| hash-functions-eval | everysec | 2.4 (< 2.5) | 3.6 fail, 3 fail, 2.7 fail, 2.5 fail | 998.4, 1148.93, 1148.93 / 1106.94, 1213.44, 1223.68 FAIL / 3405.82, 4599.81, 4677.63 FAIL | 0 | 895.99 | 1436 | AOF everysec | server latency: at 2.5/s driver 1%, lag p99 3.23 ms, service p99 1114.11 ms, ExtendDB 1.65 / Valkey 0.18 cores |
| pathhash | everysec | 2.5 (< 2.7) | 3.6 fail, 3 fail, 2.7 fail, 2.5 pass | 932.86, 1092.61, 1092.61 / 1130.49, 1197.06, 1217.54 FAIL / 3047.42, 3489.79, 3567.61 FAIL | 0 | 854.58 | 1328 | AOF everysec | server latency: at 2.7/s driver 1%, lag p99 6.1 ms, service p99 1087.49 ms, ExtendDB 1.59 / Valkey 0.27 cores |
| pathhash-range | everysec | 3 (< 3.1) | 3.6 fail, 3 pass, 3.3 fail, 3.1 fail | 967.17, 1108.99, 1108.99 / 1100.8, 1191.93, 1192.96 FAIL / 1729.54, 1890.3, 1916.93 FAIL | 0 | 755.14 | 1328 | AOF everysec | server latency: at 3.1/s driver 2%, lag p99 4.94 ms, service p99 1140.73 ms, ExtendDB 1.81 / Valkey 0.24 cores |
| rust-module | everysec | 14.2 (< 15.4) | 9.5 pass, 19 fail, 14.2 pass, 16.6 fail, 15.4 fail | 283.65, 295.68, 295.68 / 438.78, 496.13, 500.74 / 492.54, 544.25, 558.08 | 0 | 259.65 | 1576 | AOF everysec | server CPU: at 15.4/s driver 7%, lag p99 5.82 ms, service p99 1250.3 ms, ExtendDB 6.93 / Valkey 0.24 cores |

### gsi/query

| Backend | Run | Knee (ops/s) | Knee steps | p50, p99, p999 ms at 25% / 50% / 75% of PG knee | Errors by class (rate: errors) | CPU s / 1k ops at 50% | Bytes / kv item | Durability | Bound (lowest failing step, or highest step) |
|---|---|---|---|---|---|---|---|---|---|
| postgres (first matrix) | default | 400 (< 800) | 400 pass, 800 fail | 18, 20.51, 20.96 / 18.02, 20.53, 62.49 / 18.21, 20.5, 27.25 | 800: gsi_not_visible=23930 | 7.27 | 1216 | sync_commit=on | not recorded (first-matrix driver) |
| hash-functions | everysec | 6400 (< 12800) | 400 pass, 800 pass, 1600 pass, 3200 pass, 6400 pass, 12800 fail | 2.61, 3.94, 4.29 / 2.31, 3.01, 3.35 / 2.34, 3.63, 4.1 | 12800: lg_overload=62401 | 1.38 | 1436 | AOF everysec | server CPU: at 12800/s driver 48%, lag p99 1.43 ms, service p99 1002.5 ms, ExtendDB 6.53 / Valkey 0.55 cores |
| hash-functions-eval | everysec | 6400 (< 12800) | 400 pass, 800 pass, 1600 pass, 3200 pass, 6400 pass, 12800 fail | 2.61, 3.94, 4.31 / 2.25, 3.85, 4.18 / 2.33, 3.61, 4.05 | 12800: lg_overload=66408 | 1.41 | 1436 | AOF everysec | server CPU: at 12800/s driver 47%, lag p99 1.44 ms, service p99 1012.22 ms, ExtendDB 6.43 / Valkey 0.54 cores |
| pathhash | everysec | 6400 (< 12800) | 400 pass, 800 pass, 1600 pass, 3200 pass, 6400 pass, 12800 fail | 2.65, 3.95, 4.22 / 2.2, 3.55, 3.69 / 2.35, 3.62, 4.11 | 12800: lg_overload=70076 | 1.38 | 1328 | AOF everysec | server CPU: at 12800/s driver 47%, lag p99 1.43 ms, service p99 1040.89 ms, ExtendDB 6.39 / Valkey 0.58 cores |
| pathhash-range | everysec | 6400 (< 12800) | 400 pass, 800 pass, 1600 pass, 3200 pass, 6400 pass, 12800 fail | 2.62, 3.91, 4.3 / 2.24, 3.59, 4.02 / 2.27, 3.56, 3.98 | 12800: lg_overload=68383 | 1.31 | 1328 | AOF everysec | server CPU: at 12800/s driver 47%, lag p99 1.42 ms, service p99 1041.92 ms, ExtendDB 6.33 / Valkey 0.57 cores |
| rust-module | everysec | 6400 (< 12800) | 400 pass, 800 pass, 1600 pass, 3200 pass, 6400 pass, 12800 fail | 2.46, 3.55, 4.06 / 1.92, 3.52, 3.65 / 2.17, 3.37, 3.72 | 12800: lg_overload=25621 | 1.07 | 1576 | AOF everysec | server CPU: at 12800/s driver 52%, lag p99 1.4 ms, service p99 939.01 ms, ExtendDB 6.54 / Valkey 0.48 cores |

### txn/twi-hotset

| Backend | Run | Knee (ops/s) | Knee steps | p50, p99, p999 ms at 25% / 50% / 75% of PG knee | Errors by class (rate: errors) | CPU s / 1k ops at 50% | Bytes / kv item | Durability | Bound (lowest failing step, or highest step) |
|---|---|---|---|---|---|---|---|---|---|
| postgres (first matrix) | default | 1200 (< 2400) | 1200 pass, 2400 fail | 5.37, 8.4, 28.13 / 6.03, 11.84, 35.1 / 7.21, 22.3, 41.92 | 2400: lg_overload=12695,timeout=7813,transport=7605 | 4.75 | 1216 | sync_commit=on | not recorded (first-matrix driver) |
| hash-functions | everysec | 4800 (< 6000) | 1200 pass, 2400 pass, 4800 pass, 9600 fail, 7200 fail, 6000 fail | 1.85, 3.18, 3.28 / 1.71, 3.19, 4.24 / 1.64, 3.02, 3.33 | 9600: lg_overload=66667,timeout=7201,transport=7592; 7200: lg_overload=15586,timeout=7266,transport=7134; 6000: timeout=932,transport=500 | 1.04 | 1436 | AOF everysec | server latency: at 6000/s driver 9%, lag p99 1.38 ms, service p99 4988.93 ms, ExtendDB 3.55 / Valkey 0.83 cores |
| hash-functions | always | 487.5 (< 525) | 450 pass, 525 fail, 487.5 pass | 5.24, 6.92, 14.95 / 45.25, 4988.93, 5001.22 FAIL / 138.5, 5001.22, 5005.31 FAIL | 600: timeout=1145; 900: timeout=9257,transport=1 | 0.97 | 1436 | AOF always | server latency: at 525/s driver 1%, lag p99 2.09 ms, service p99 728.06 ms, ExtendDB 0.43 / Valkey 0.1 cores |
| hash-functions | drift-last | 4800 (< 6000) | 1200 pass, 2400 pass, 4800 pass, 9600 fail, 7200 fail, 6000 fail | 1.85, 3.19, 3.33 / 1.78, 3.27, 3.5 / 1.59, 2.97, 3.65 | 9600: lg_overload=64808,timeout=7267,transport=7439; 7200: lg_overload=12170,timeout=7044,transport=7602; 6000: timeout=849,transport=43 | 1.05 | 1436 | AOF everysec | server latency: at 6000/s driver 9%, lag p99 1.35 ms, service p99 4984.83 ms, ExtendDB 3.71 / Valkey 0.84 cores |
| hash-functions-eval | everysec | 4800 (< 6000) | 1200 pass, 2400 pass, 4800 pass, 9600 fail, 7200 fail, 6000 fail | 1.88, 3.19, 3.33 / 1.74, 3.19, 3.48 / 1.66, 3.1, 3.4 | 9600: lg_overload=61893,timeout=6887,transport=7113; 7200: lg_overload=12308,timeout=7026,transport=7078; 6000: timeout=2203,transport=879 | 1.03 | 1436 | AOF everysec | server latency: at 6000/s driver 10%, lag p99 1.42 ms, service p99 4984.83 ms, ExtendDB 3.63 / Valkey 0.81 cores |
| hash-functions-eval | always | 525 (< 562.5) | 450 pass, 525 pass, 562.5 fail | 5.27, 9.74, 20.03 / 49.5, 4984.83, 5001.22 FAIL / 141.95, 5001.22, 5005.31 FAIL | 600: timeout=735; 900: timeout=9017; 562: timeout=6 | 0.97 | 1435 | AOF always | server latency: at 562.5/s driver 1%, lag p99 2.09 ms, service p99 3997.7 ms, ExtendDB 0.45 / Valkey 0.1 cores |
| pathhash | everysec | 4200 (< 4500) | 1200 pass, 2400 pass, 4800 fail, 3600 pass, 4200 pass, 4500 fail | 1.86, 3.17, 3.28 / 1.74, 3.21, 3.42 / 1.67, 3.05, 4.06 | 4800: lg_overload=26912,timeout=12694,transport=10363; 4500: lg_overload=18996,timeout=6673,transport=9574 | 1.04 | 1328 | AOF everysec | server latency: at 4500/s driver 7%, lag p99 1.98 ms, service p99 4382.72 ms, ExtendDB 4.03 / Valkey 0.87 cores |
| pathhash | always | 712.5 (< 750) | 750 fail, 675 pass, 712.5 pass | 5.48, 9.47, 22.13 / 13.59, 66.62, 102.91 / 25.57, 128.38, 186.88 FAIL | 0 | 1.15 | 1328 | AOF always | server latency: at 750/s driver 1%, lag p99 2.12 ms, service p99 102.97 ms, ExtendDB 0.72 / Valkey 0.15 cores |
| pathhash-range | everysec | 3900 (< 4200) | 1200 pass, 2400 pass, 4800 fail, 3600 pass, 4200 fail, 3900 pass | 1.85, 3.16, 3.29 / 1.74, 3.21, 3.46 / 1.67, 3.06, 3.33 | 4800: lg_overload=20472,timeout=8686,transport=6317; 4200: lg_overload=10660,timeout=6150,transport=4914 | 1.04 | 1328 | AOF everysec | server latency: at 4200/s driver 6%, lag p99 1.87 ms, service p99 4702.21 ms, ExtendDB 3.65 / Valkey 0.8 cores |
| pathhash-range | always | 712.5 (< 750) | 750 fail, 675 pass, 712.5 pass | 5.49, 8.81, 15.44 / 13.62, 68.99, 108.86 / 26.24, 138.5, 206.72 FAIL | 0 | 1.17 | 1328 | AOF always | server latency: at 750/s driver 1%, lag p99 2.15 ms, service p99 105.09 ms, ExtendDB 0.73 / Valkey 0.15 cores |
| pathhash-range | recheck-quiesce | 4200 (< 4500) | 1200 pass, 2400 pass, 4800 fail, 3600 pass, 4200 pass, 4500 fail | 1.81, 3.14, 3.27 / 1.72, 3.21, 5.39 / 1.68, 3.07, 3.73 | 4800: lg_overload=52479,timeout=14586,transport=20006; 4500: lg_overload=45575,timeout=15048,transport=20194 | 1.02 | 1328 | AOF everysec | valkey thread: at 4500/s driver 10%, lag p99 2.25 ms, service p99 4960.26 ms, ExtendDB 5.39 / Valkey 1 cores |
| rust-module | everysec | 9600 (< 14400) | 1200 pass, 2400 pass, 4800 pass, 9600 pass, 19200 fail, 14400 fail | 1.55, 2.97, 3.1 / 1.68, 2.69, 2.93 / 1.65, 2.7, 2.84 | 19200: lg_overload=132506; 14400: lg_overload=36919 | 0.78 | 1576 | AOF everysec | server latency: at 14400/s driver 25%, lag p99 1.65 ms, service p99 753.15 ms, ExtendDB 5.69 / Valkey 0.72 cores |
| rust-module | always | 8400 (< 9600) | 1200 pass, 2400 pass, 4800 pass, 9600 fail, 7200 pass, 8400 pass | 4.31, 5.83, 9.95 / 5.67, 8.27, 11.71 / 5.86, 9.53, 17.18 | 0 | 0.7 | 1577 | AOF always | server latency: at 9600/s driver 13%, lag p99 2.12 ms, service p99 209.28 ms, ExtendDB 4.21 / Valkey 0.4 cores |

