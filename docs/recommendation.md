# Recommendation: a Valkey storage backend for ExtendDB

Stage synthesis, 2026-11-20; revised by stage followup-docs, 2026-11-21. Inputs: `reports/*.md` (not in the repo, including the follow-up reports phrange, evalsha and followup-matrix), `docs/00`, `docs/01`, each `docs/options/<x>.md` on its branch, `results/baseline/`, `results/matrix/2026-11-20/` (first matrix) and `results/matrix/2026-11-20-followup/` (follow-up matrix). One-page version: `docs/SUMMARY.md`.

**Recommendation (revised 2026-11-21).** Build it, module-free first. File a small ExtendDB prerequisites RFC (RFC-A), then a backend RFC for the **hash-functions** layout (plain hashes plus one Lua library, called by FCALL, or by EVALSHA where Functions are blocked) as an Experimental third-party backend `valkey-extenddb-storage`, with the **native Rust module** layout as the self-managed tier of the same crate (RFC-B). The EVALSHA port makes hash-functions the only built layout that can run on every ElastiCache deployment type, including serverless (emulated here, not yet run against the service), at no measured throughput cost. The follow-up matrix puts its point-operation ceilings at 2.75 to 7x PostgreSQL's knee and within one or two bisection steps of the module's, because ExtendDB's CPU is the bound there, not Valkey. The module still wins wherever Valkey does the work: PostgreSQL's exact paritysuite result, 1.9x the pk-range knee, 5x the scan rate in the same run, and 16 to 17x the hot-set transaction rate under AOF `always`. That earlier recommendation (module first) still holds if the target is self-managed Valkey only. PATHHash with the PHRANGE prototype fixes its reverse-range gap but measured no advantage over hash-functions; revisit it when PATHHash ships on ElastiCache. Section 6 has the new ranking and why.

Pins for every citation below (`deps/LOCK`): extenddb `2ef5613`, valkey `6c11c7f` (unstable), valkey-json `b0b6b63`, valkey-search `42d6c8a` (`deps/LOCK.search` on option/search), valkeymodule-rs `15ddf46`, extenddb-bench `55943d4`, dynamodb-conformance `d738a62`. Option branch heads as benchmarked: json `00020b2`, pathhash `d54c54d`, search `9b102c0`, rust-module `85154f8`, hash-functions `ef53ecd`, wasm `24e206f`; follow-up: hash-functions-eval `f845063`, pathhash-range `26d0dd2`, and the PHRANGE Valkey build madolson/valkey `ff4ba09` (branch `pathhash-range-reads` on unstable `6c11c7f`, `deps-phrange/LOCK`), which every follow-up matrix run used.

## Contents

1. [Context](#1-context)
2. [How the evidence was checked](#2-how-the-evidence-was-checked)
3. [Options at a glance](#3-options-at-a-glance)
4. [Option sections](#4-options) (json, pathhash, search, rust-module, hash-functions, wasm, and the follow-ups hash-functions-eval and pathhash-range)
5. [Cross-cutting decisions](#5-cross-cutting-decisions)
6. [Candidate RFCs, ranked](#6-candidate-rfcs)
7. [Roadmap](#7-roadmap)
8. [Benchmark methodology and reproducibility](#8-benchmark-methodology-and-reproducibility)
9. [Not tested](#9-not-tested)

Follow-up additions (2026-11-21): sections 4.7 and 4.8, 5.8 (rewritten), 5.9 "Why not valkey-search for range queries", the follow-up matrix in section 3, and the re-ranked RFCs in section 6.

## 1. Context

### What ExtendDB requires of a backend

From `docs/00-rfc-process.md` and `docs/01-requirements.md`:

- A third-party backend implements the `StorageEngine` supertrait (`extenddb@2ef5613:crates/storage/src/lib.rs:745`) plus `CatalogStore` (`:780`). RFC-0002 calls several traits optional, but the supertrait makes them compile-time required; only `VectorSearchEngine` is truly optional. Unbuilt features must return explicit errors (RFC-0002, `docs/rfcs/0002-backend-plugin-policy.md:80-85`).
- RFC-0003 has 41 criteria (1.1 to 10.3) plus the manual 12 "must"s (MC-1 to MC-14). The high-risk rows for Valkey are 2.5 (index maintenance in the transaction), 3.1 and 3.5 (all-or-nothing TransactWriteItems and snapshot TransactGetItems), 5.1 (stream record atomic with the write), 6.1 (condition evaluation identical to `extenddb_core`), MC-1 (No Caching), MC-4 (isolation) and MC-14 (point-in-time backups). In cluster mode the first four are cross-slot by construction (`valkey@6c11c7f:src/cluster.c:1088-1107`).
- RFC-0003 requires no benchmarks. Reviewers of prior backend RFCs asked for write throughput "within roughly 10 percent of postgres" (#338) and for the tier to be stated as Experimental (#186). No backend RFC has actually gone through FCP (`docs/00` section 1).
- "No Caching": in-process caching of database state is prohibited without a cross-instance invalidation design and human approval (`extenddb@2ef5613:docs/manuals/12-extending-extenddb-storage.md:388-390`).

### Why Valkey fits, and where it does not

Fits:
- Single-threaded execution makes one Function or module command an atomic, serializable unit standalone. Every option used that for conditional writes and transactions and passed the RFC-0003 stress list (64-client ADD counter exact on all six, section 4).
- Binary-safe keys and memcmp-ordered sorted sets and rax trees give DynamoDB's key order with an order-preserving encoding (`crates/valkey-extenddb-storage/src/keys.rs`, 7 property tests at 4,000 cases, `results/core/crate-tests.txt`).
- Throughput: every Valkey option passed 2x PostgreSQL's knee on all five point workloads with AOF everysec (`results/matrix/2026-11-20/SUMMARY.md`). With the knee search uncapped, the five rerun layouts reach 2.25 to 8x, bound by ExtendDB's CPU on 8 cores (`results/matrix/2026-11-20-followup/SUMMARY.md`, ratios in `results/followup-docs/ratios.txt`).

Does not fit without work:
- **Durability contract.** DynamoDB acknowledges a write once it is durable across zones. Valkey replicates asynchronously; `appendfsync always` covers one node only (`valkey@6c11c7f:src/server.c:2063-2066`). Section 5.3.
- **Cluster atomicity.** No cross-slot atomic primitive exists. Every option either confines work to one slot or refuses it. Section 5.2.
- **Snapshots.** No MVCC, so MC-14 backups need a fence or a fork. Only rust-module built backups (standalone, one blocking `DDB.SCAN`).
- **Numbers.** Lua numbers and valkey-json numbers are doubles (`valkey@6c11c7f:deps/lua/src/luaconf.h:505`; `JSON.NUMINCRBY 12345678901234567890123456789012345678 1` returns `1.2345678901234568e+37`, reproduced in `results/synthesis/spot-json.txt`). valkey-search NUMERIC is f64. Every option therefore evaluates expressions in Rust, either in ExtendDB or in a module.
- **RAM.** 1,328 to 1,577 bytes of `used_memory` per 1 KB item, against PostgreSQL's 1,216 bytes on disk. Section 3.

## 2. How the evidence was checked

Every headline number below was re-derived from committed raw files, not taken from reports.

**Matrix knees and bytes per item.** `tools/verify_matrix.py` reads every `results/matrix/2026-11-20/<backend>/<run>/*.json` step list and `setup.json` and recomputes the knee (highest passing offered rate) and `(after_kv - before) / items`. All 98 knees and 16 bytes-per-item values agree with `SUMMARY.md` (`results/synthesis/verify-matrix.txt`, every row `True`).

**Conformance.** `tools/verify_conformance.py` recounts paritysuite from each `parity.json`'s per-test `assertionResults` (extracted with `git show origin/option/<x>:...`) and diffs each run against SQLite per test (`results/synthesis/verify-conformance.txt`):

```
backend         passed  failed  skipped  header_agrees  regress_vs_sqlite(fail/skip)  regress_by_area
sqlite          1662    251     7        True           0 (0/0)
postgres        1611    244     65       True           51 (0/51)    tier2/vectorSearch 35, tier3/error-messages 16
passthrough     1662    251     7        True           0 (0/0)
json            1608    247     65       True           54 (3/51)    vectorSearch 35, error-messages 16, tier2/backups 3
pathhash        1608    247     65       True           54 (3/51)    vectorSearch 35, error-messages 16, tier2/backups 3
search          1557    250     113      True           105 (6/99)   vectorSearch 35, error-messages 27, streams 18, multiAttributeKeys 14, partiql 5, backups 3
rust-module     1611    244     65       True           51 (0/51)    vectorSearch 35, error-messages 16
hash-functions  1590    247     83       True           72 (3/69)    vectorSearch 35, streams 18, error-messages 16, backups 3
wasm            764     437     719      True           900 (225/675) partiql 339, error-messages 208, query 85, transactions 52, scan 49
```

Also checked: rust-module's failing set is identical to PostgreSQL's, test for test (`rust-module fail set == postgres fail set: True`). Pytest, comprehensive and rust-integration counts match each branch's `summary.json`.

**Spot checks (one run per option).** `tools/synthesis_spot.sh <option> <probe>` starts the exact binary bench-matrix built (sha256 printed, matches `meta.json` for rust-module `ca71c425431f`), on ports 20810/20811, then runs `tools/synthesis_spot.py`: a 32x25 `ADD` counter, a 16-racer `attribute_not_exists` put on 20 keys, one option-specific probe, and a `valkey-cli` command. Results in `results/synthesis/spot-<option>.txt`:

| Option | Generic checks | Probe | valkey-cli |
|---|---|---|---|
| json | ADD 800/800; 20/20 keys one winner | GSI read-after-update, no wait, 100 rounds: 0 anomalies | `JSON.NUMINCRBY` on a 38-digit value returns `1.2345678901234568e+37` (report's precision claim holds) |
| pathhash | same | reverse BETWEEN Query Limit 5: `040..036`, LEK `036` | `PHPATHSCAN nosuch 0 REV` → `ERR syntax error`; `PHRANGE` → unknown command (no reverse or bounded range, as reported) |
| search | same | UpdateTimeToLive → `ValidationException (HTTP 400): TimeToLive is not supported` | `FT._LIST` (empty: no GSI in the spot table) |
| rust-module | same | reverse BETWEEN Query correct | `MODULE LIST` shows `xvddb` |
| hash-functions | same | streams table → `ValidationException (HTTP 400)` | `FUNCTION LIST` shows library `xvhf`, engine LUA |
| wasm | same | Query → `ValidationException (HTTP 400): Query is not supported` | `FUNCTION LIST` shows library `xvlayout`, engine `WASM` |

**Managed services.** Re-read the ElastiCache supported-commands page (`results/synthesis/managed-services.txt`).

**Follow-up matrix (2026-11-21).** `python3 -I tools/verify_matrix.py results/matrix/2026-11-20-followup` recomputes all 94 knees and bytes-per-item values from the step lists: every row agrees with `SUMMARY.md` (`results/followup-docs/verify-matrix.txt`). The ratios to PostgreSQL quoted below are in `results/followup-docs/ratios.txt`. The pk-range and scan step tables (CPU per 1k ops, p50, error classes per step, both the main run and the quiesced recheck) are in `results/followup-docs/verify-details.txt`. The PHRANGE micro-benchmark numbers are from `results/pathhash-range/phrange_cost.txt` on option/pathhash-range, the EVALSHA micro numbers from `results/hash-functions-eval/micro/` on option/hash-functions-eval.

### Disagreements found (raw data wins)

| Where | Report or doc says | Raw data says |
|---|---|---|
| Bytes per item, every option | Smoke values from option reports: json 1,468; pathhash 1,338; search 1,449; rust-module 1,581/1,572; hash-functions 1,445/1,454; wasm 1,394 | Matrix (100k items): json 1,457; pathhash 1,328; search 1,433; rust-module 1,577; hash-functions 1,436; wasm 1,390. This doc uses the matrix values. |
| json, hash-functions pk-range | Smoke failed 1600/s (json p50 90 ms; hash-functions `server_5xx`) | Matrix passes 1600/s (p50 7.4 and 5.6 ms). Smoke failures were CPU sharing. search's 600/s does reproduce. |
| hash-functions managed services | "works on every managed service"; ElastiCache and MemoryDB "Functions: yes" (marked unverified) | ElastiCache **serverless** lists `fcall`, `fcall_ro`, `function load` and `wait` as unavailable. Node-based ElastiCache does not restrict them. MemoryDB not re-checked. Section 5.8. |
| `SUMMARY.md` "under always ... rust-module still passes" putitem at 14000 | `>= 14000` vs 7000 for every other option | rust-module's 14000/s step passed with p99 93.7 ms against a 100 ms SLA; wasm failed the same step at p99 134.9 ms. A near tie, not a 2x lead. The twi-hotset gap (>= 2400 vs 300 to 675) is real. |
| hash-functions pytest | Report's conformance table is "final code" | Pytest ran at `0ad525e`, before the striped write locks (`fa51da9`); only parity, comprehensive and rust-integration were rerun on final code. |
| pathhash 13 `test_metrics_accounts` errors | "likely cause, not isolated" | json fixed the same 13 by registering layout workers through `spawn_workers` (`ComposedHooks`, option/json). Cause confirmed by that fix. |
| Planner fact: `PHSET key path field value` | | Needs `FIELDS n` (`valkey@6c11c7f:src/commands/phset.json`), found by core. |
| This doc (first version), sections 4.5 and 5.8: hash-functions runs on node-based ElastiCache "by the command list" | | As built at `ef53ecd` it cannot start there: `build` calls `server_facts` (`option/hash-functions:crates/valkey-extenddb-storage/src/layouts/hash_functions.rs:1670`), which sends `MODULE LIST` (`client.rs:103`), a command ElastiCache does not list (`managed-services.txt:11`). redis-rs was also built without TLS (`Cargo.toml:28`). option/hash-functions-eval fixed both, for the FCALL mode too (`hash_functions.rs:1717-1727`, `Cargo.toml:28` adds `tokio-rustls-comp`). json, pathhash, search and rust-module still call `server_facts` (`layouts/json.rs:119`, `layouts/pathhash/mod.rs:67`, `layouts/search.rs:92`, `layouts/rust_module/mod.rs:50`, each on its branch). |
| `reports/phrange.md`: the remaining gap to rust-module is pk-range CPU, "2.32 vs rust-module's 1.62 s/1k" (different runs) | | Same matrix, 800/s step: pathhash-range 2.75, rust-module 2.78 in the main run; 2.34 vs 1.43 in the quiesced recheck (`verify-details.txt`). The per-query CPU gap is not stable across runs. The knee gap (1,600 vs 3,000 to 3,200) is. |
| `reports/evalsha.md`: expect "the same knees as hash-functions within noise" | | Holds on 8 of 9 everysec workloads. updateitem is 21,250 vs 29,750 and `always` putitem 9,625 vs 10,500, one bisection step each; CPU per op at the 50% step is equal (followup SUMMARY.md, "FCALL vs EVALSHA"). Treated as noise, not a measured EVALSHA cost. |

## 3. Options at a glance

Conformance (paritysuite pass of 1,920; ExtendDB suites as pass/fail+error):

| Backend | paritysuite | pytest | comprehensive | rust-integration | Regressions vs SQLite, all causes |
|---|---|---|---|---|---|
| PostgreSQL | 1611 | 5672 / 1 | 668 / 0 | 570 / 0 | vector search only (51 skipped) |
| SQLite | 1662 | 5752 / 0 | 668 / 0 | 570 / 0 | baseline |
| json | 1608 | 5571 / 101 | 666 / 2 | 560 / 10 | vector 51, backups 3 |
| pathhash | 1608 | 5558 / 114 | 666 / 2 | 560 / 10 | vector 51, backups 3 |
| search | 1557 | 5427 / 236 | 593 / 79 | 555 / 15 | vector, streams, TTL, backups, multi-attribute keys |
| rust-module | **1611** | **5658 / 14** | **668 / 0** | **570 / 0** | vector 51 (same failing set as PostgreSQL) |
| hash-functions | 1590 | 5519 / 153 (at `0ad525e`) | 596 / 76 | 560 / 10 | vector, streams, backups |
| wasm | 764 | 3623 / 2043 | 396 / 276 | 205 / 365 | everything except point ops |

Matrix knees, ops/s, Valkey AOF everysec unless marked. The five layouts rerun in the follow-up matrix (`results/matrix/2026-11-20-followup/SUMMARY.md`, knee search uncapped, all on the PHRANGE valkey-server build) show their real ceilings; json, search, wasm and SQLite were not rerun and keep the first matrix's values, where `>= x` means x (2x PostgreSQL) was the highest rate tried. PostgreSQL is from the first matrix (capped at 2x, but it failed its 2x step on every workload, so its knees are real).

| Workload | PG | SQLite | json (1st) | search (1st) | wasm (1st) | hash-functions | hash-functions-eval | pathhash | pathhash-range | rust-module |
|---|---|---|---|---|---|---|---|---|---|---|
| kv/putitem-1kb | 7000 | 4375 | >= 14000 | >= 14000 | >= 14000 | 35000 | 35000 | 35000 | 35000 | 49000 |
| kv/getitem-1kb | 16000 | >= 32000 | >= 32000 | >= 32000 | >= 32000 | 60000 | 60000 | 56000 | 56000 | 48000 (recheck 56000) |
| kv/updateitem-1kb | 4250 | 3187.5 | >= 8500 | >= 8500 | >= 8500 | 29750 | 21250 | 29750 | 29750 | 34000 |
| kv/mixed-rw | 16000 | 11000 | >= 32000 | >= 32000 | >= 32000 | 44000 | 44000 | 36000 | 36000 | 44000 |
| cond/put-contention | 6000 | 4500 | >= 12000 | >= 12000 | >= 12000 | 42000 | 42000 | 24000 | 24000 | 48000 |
| query/pk-range | 1600 | 1400 | 1600 | 600 | not built | 1600 | 1600 | 1600 | 1600 | 3000 (recheck 3200) |
| scan/full (history-dependent) | 8.3 | 7.1 | 2.4 | 0.6 | not built | 2.7 | 2.4 | 2.5 | 3.0 | 14.2 |
| gsi/query | 400 | >= 800 | >= 800 | >= 800 | not built | 6400 to 12800 | 6400 to 12800 | 6400 to 12800 | 6400 to 12800 | 6400 to 12800 |
| txn/twi-hotset | 1200 | 600 | >= 2400 | >= 2400 | not built | 4800 | 4800 | 4200 | 3900 | 9600 |
| always: putitem | 7000 (sync_commit=on) | | 7000 | 7000 | 7000 | 10500 | 9625 | 10500 | 10500 | 14000 |
| always: updateitem | 4250 | | >= 8500 | 531 | >= 8500 | 8500 | 8500 | 10625 | 10625 | 12750 |
| always: twi-hotset | 1200 | | 525 | 300 | not built | 487.5 | 525 | 712.5 | 712.5 | 8400 |
| Bytes / 1 KB item | 1216 (disk) | 1428 (disk) | 1457 | 1433 | 1390 | 1436 | 1436 | 1328 | 1328 | 1577 |

How to read it:
- **Bounds.** Every follow-up everysec point-op knee is bound by server CPU: ExtendDB uses 6 to 7 of the 8 pinned cores, Valkey under 1. The exceptions are pathhash and pathhash-range on mixed-rw and put-contention, which fail on latency without saturating CPU. Every `always` knee is fsync-latency bound at 2 to 3 busy cores. Knees repeat within one bisection step (about 7 to 15%) across the recheck and drift runs; treat them as +-1 step.
- **Driver.** No follow-up knee is driver-bound. The driver peaked at 74% of its 16 cores at 64,000 getitem/s, so read knees above about 70,000/s would be; getitem at 56,000 to 60,000 is close to that limit.
- **gsi/query** is bracketed, not found: on all five layouts it passed 6,400, failed 12,800, and the 6-step cap left no step to bisect between them. At least 16x PostgreSQL.
- **query/pk-range 1,600** on all four non-module layouts is an ExtendDB CPU cliff, not Valkey: at 1,700/s CPU per query rises from 2.8 to 4.4 ms and ExtendDB jumps from 3.8 to 6.75 cores, reproduced with the server idle before every step. pathhash-range fails at 1,700 on `server_5xx` instead (16,102 errors in the main run, 12,190 in the recheck), at about 4 ExtendDB cores. Cause not established.
- **scan/full** depends on what ran earlier on the instance: hash-functions scans at 2.7/s in matrix order and 9.5/s on a fresh instance, with ExtendDB's CPU per scan doubling too. Compare scan/full only inside one matrix. Inside the follow-up matrix, rust-module scans 4.8 to 6.0x faster than the others.

RFC-0003 rubric totals from each option doc (section 5), Met / Partial / Not met / N/A:

| Option | Standalone | Cluster |
|---|---|---|
| json | 52 / 4 / 1 / 1 | 33 / 8 / 16 / 1 |
| pathhash | 51 / 5 / 1 / 1 | 40 / 15 / 2 / 1 |
| search | 44 / 2 / 2 / 10 | 1 / 0 / 0 / 57 (cluster refused) |
| rust-module | 51 / 6 / 1 / 0 | 33 / 7 / 18 / 0 |
| hash-functions | 41 / 6 / 1 / 10 | 34 / 12 / 2 / 10 |
| wasm | 22 / 6 / 29 / 1 | 21 / 7 / 29 / 1 |

The totals are self-scored and not comparable across options without reading the rows: hash-functions and pathhash score cluster rows Partial where json and rust-module score the same restriction (GSI refused in cluster) Not met.

## 4. Options

All six layouts share main's hybrid: SQLite catalog, credentials and management from `extenddb_storage_sqlite::backend()`, with `ValkeyEngine` swapping the data plane (`crates/valkey-extenddb-storage`, core report). All six evaluate DynamoDB expressions with `extenddb_core`; none evaluates in Lua. All six lost 0 acknowledged writes to `kill -9` of valkey-server under both everysec and always (process crash only; a host crash was not simulated).

### 4.1 json: items as valkey-json documents

Branch: https://github.com/madolson/valkey-extenddb-storage/tree/option/json, doc `docs/options/json.md`.

**Design.** One document per item, `{"v":<random 64-bit version>,"i":<DynamoDB-JSON item>}`, a per-partition sorted set of sort-key encodings, a per-table partition index. ExtendDB reads the image, evaluates in Rust, then one `FCALL xvjson_apply` checks the version and writes item, GSI/LSI projected copies, stream outbox record and token. Streams move from a Valkey outbox into SQLite's stream tables in commit order.

**API compatibility.** CRUD, conditions, Query, Scan segments, batch, synchronous GSI/LSI, transactions, TTL, Streams: built. Backups/restore/export, vector search: explicit errors. Cluster: GSIs, Streams and cross-partition transactions refused.

**Conformance.** Paritysuite 1608 (SQLite 1662, PG 1611); every regression is backups (3) or vector search (51). Pytest 5571 / 30 failed / 71 errors, nearly all backup fixtures (100) plus the catalog-path test.

**Matrix.** Point ops >= 2x PG. pk-range 1600 (= PG), scan/full 2.4/s (29% of PG), twi-hotset >= 2400. Under always: putitem 7000, twi-hotset 525 (44% of PG, retry storm: 97% of FCALLs conflicting in smoke). 1,457 B/item.

**Durability.** kill -9: 0 of 8,745 (always) and 0 of 10,596 (everysec) acknowledged writes lost. Cluster failover under load: 0 of 20,244 lost, 24 ServiceUnavailable during the outage (observation, not a guarantee; replication is async).

**Operations.** Needs valkey-json (built into ElastiCache). Functions. Reshard of 2,000 slots under 32 writers: 0 errors.

**Risks.** The JSON module is dead weight: a plain string holds a 1 KB item in the same memory and a 30-attribute item in half (1,814 vs 838 B), and JSON path updates pay off only far above 1 KB (`exp/encoding-wide.txt`, `exp/update-whole-vs-paths.txt`). Optimistic retries collapse on hot keys under always.

**Verdict.** Viable with conditions; dominated by hash-functions (same design, no module, more portable) and by rust-module (better on every axis). Not an RFC candidate on its own.

### 4.2 pathhash: tables in PATHHash keys

Branch: https://github.com/madolson/valkey-extenddb-storage/tree/option/pathhash, doc `docs/options/pathhash.md`.

**Design.** One PATHHash key per partition: path = order-preserving sort key, fields = top-level attributes. Hash-key-only tables share one PATHHash per bucket (64 buckets). Optimistic commit with a per-item version in one `FCALL xvph_apply`; `attribute_not_exists(<key>)` decided in Valkey. Query and Scan read client-side (PHPATHSCAN then PHGETALL per item), because Lua conversion of the replies costs more than the commands (Lua 459 vs 167 µs per 100 items, `results/pathhash/rangecost.txt`).

**API compatibility.** Everything json has, plus GSI backfill inside UpdateTable. Backups/PITR and vector search: explicit errors. Cluster default `{T:b}`: cross-bucket transactions and any write to a GSI table refused; `colocate` (`{T}`) makes everything work with one shard per table.

**Conformance.** Identical counts to json: paritysuite 1608, same 54 regressions. Pytest 5558 / 30 / 84 errors.

**Matrix.** First matrix: point ops >= 2x PG, pk-range 1600, scan/full 3.0/s, twi-hotset >= 2400; always putitem 7000, twi-hotset 675. Follow-up matrix (real ceilings): putitem 35,000, getitem 56,000, updateitem 29,750, mixed-rw 36,000 and put-contention 24,000 (the last two latency-bound, below hash-functions' 44,000 and 42,000), pk-range 1,600, twi-hotset 4,200; always putitem 10,500, updateitem 10,625, twi-hotset 712.5 (59% of PG). 1,328 B/item, the lowest of any Valkey option, but the same as a HASH per item (1,327.5 vs 1,325.3 at 100k, `results/pathhash/bigpartition.txt`): PATHHash buys order and one-slot partitions, not memory.

**Durability.** kill -9: 0 of 14,670 (everysec), 0 of 13,617 (always). Failover and slot migration not exercised.

**Operations.** Runs only on Valkey `unstable`; PATHHash is planned for 9.2 and is in no managed service today (`managed-services.txt:12`). madolson stated on 2026-11-20 that PATHHash will come to ElastiCache; section 5.8 lists what the layout still needs to run there. A 1M-item partition is a 66.7 MB key: DUMP 1.0 s, RESTORE 2.0 s, `PHPATHDEL WITHSUBPATHS` 438 ms synchronous.

**Risks.** Reverse Query is O(partition) on the shipped command set: 390 ms for 100 items at the end of a 1M-item partition, because PHPATHSCAN is forward-only with no upper bound (`valkey@6c11c7f:src/t_path_hash.c:760-769`, reproduced: `PHPATHSCAN ... REV` is a syntax error). The PHRANGE prototype removes this (section 4.8). Big partitions are big keys. Unreleased type.

**Verdict.** Viable with conditions. With real ceilings it is equal to hash-functions on putitem, updateitem and pk-range, behind on getitem (one step), mixed-rw and put-contention, and ahead only under `always` (updateitem 10,625 vs 8,500, twi-hotset 712.5 vs 487.5 to 525). Its advantage is structural (a partition is one key, so Query order and slot locality are free) plus 8% less memory. Worth an RFC once PATHHash, with PHRANGE, ships where users run Valkey (section 6, RFC-D).

### 4.3 search: valkey-search as the index layer

Branch: https://github.com/madolson/valkey-extenddb-storage/tree/option/search, doc `docs/options/search.md`. Stage verdict PARTIAL.

**Design.** HASH per item, per-table lex sorted set for base Query/Scan, Lua CAS Function for writes, one `FT.CREATE` per GSI/LSI over hex-encoded TAG and f64 NUMERIC shadow fields. ExtendDB re-checks every index result exactly.

**API compatibility.** CRUD, Query, Scan, batch, transactions, single-attribute GSI/LSI: built. Streams, TTL, backups, multi-attribute keys, vector indexes, cluster mode: explicit errors.

**Conformance.** Paritysuite 1557, 105 regressions (streams 18, multi-attribute keys 14, TTL and backups 6, vector 51, error-message probes). Comprehensive 593 / 28 / 51 errors.

**Matrix.** Worst range performance of any built layout: pk-range 600/s (38% of PG, `server_5xx` from Valkey command timeouts), scan/full 0.6/s (7% of PG). Under always, updateitem collapses at 531/s (p50 21 ms fails already at 25% load) and twi-hotset at 300/s.

**Thesis answer.** valkey-search cannot be an exact DynamoDB index. Raw TAG loses `,`, case, empty strings and edge whitespace (12 to 17 of 20 values exact); NUMERIC is f64 (38-digit values collide); no string range; SORTBY is O(matches) (16.7 ms at 10,000); 7 of 26 FilterExpressions differ from `extenddb_core`. A client-maintained sorted-set GSI in the same crate was faster (query p50 1.38 vs 1.60 ms), cheaper (209 vs 311 µs Valkey CPU) and smaller (685 vs 1,172 B/item) (`results/search/gsi-compare/`).

**Security finding.** valkey-search's cluster coordinator gRPC listens on `[::]:<port+20294>` with `InsecureServerCredentials` and no bind option (`valkey-search@42d6c8a:src/coordinator/server.cc:511-515`, `src/coordinator/util.h:38`); `requirepass` does not cover it. With a shard down, default `FT.SEARCH` returns partial results with no error (66,679 of 100,000).

**Verdict.** Reject as the GSI layer. At most a later FilterExpression accelerator with a superset-and-recheck contract, which needs a `DataEngine` filter parameter that does not exist (`extenddb@2ef5613:crates/storage/src/lib.rs:392-421`).

### 4.4 rust-module: a native Valkey module in Rust

Branch: https://github.com/madolson/valkey-extenddb-storage/tree/option/rust-module, doc `docs/options/rust-module.md`.

**Design.** Module `xvddb`, native type `xvddbpart`: one key per partition holding an ordered map (sorted Vec under 64 entries, BTreeMap above) plus one map per LSI. Every DataEngine call is one `DDB.*` command; the module links `extenddb_core` (1.8 MB cdylib) and calls the same evaluator functions storage-sqlite calls (`crates/xv-ddb-module/src/lib.rs:630-688`). GSIs are their own partition space maintained in the write command. `ReplicateVerbatim` with client-supplied ids and timestamps; RDB, AOF rewrite (`DDB.LOADRAW`), replica full sync and slot migration all DUMP-equal (`results/options/rust-module/replication.txt`).

**API compatibility.** Every TableEngine and DataEngine method, GSI, LSI, transactions as one command, Streams in the same command, TTL, **backups and restore** (the only option): built. Vector search refused. Cluster: single-slot work works including live slot migration under load (1,831 acknowledged increments, counter 1,831); GSIs, Streams, backups and multi-slot transactions refused explicitly.

**Conformance.** Paritysuite 1611 / 244 / 65, the same failing set as PostgreSQL, test for test. Comprehensive 668 / 0 and rust-integration 570 / 0, as on both baselines. Pytest 5658 / 1 / 13 errors: the catalog-path test and the 13 TTL-metric fixture errors from the shared-crate hooks gap (section 7 E1).

**Matrix.** At or above PG on all 9 workloads (everysec) and on the 3 always workloads, in both matrices. First matrix: pk-range >= 3200 (CPU 1.62 vs 3.40 s per 1k ops), scan/full 9.5/s, twi-hotset >= 2400 even under always. Follow-up matrix (real ceilings): putitem 49,000 (7x PG), getitem 48,000 (recheck 56,000; the only workload where it is not first: hash-functions reaches 60,000), updateitem 34,000, mixed-rw 44,000, put-contention 48,000, pk-range 3,000 (recheck 3,200; 1.9x every other layout), scan/full 14.2/s (4.8 to 6.0x the others in the same run), twi-hotset 9,600; always putitem 14,000, updateitem 12,750, twi-hotset 8,400 (7x PG, 12 to 17x the other Valkey layouts). Every op shape is one round trip (PutItem 13.0 µs, GetItem 1.5 µs, TWI of 4 37.2 µs of Valkey time, `roundtrips.md`). 1,577 B/item, the highest of the options (jemalloc's 1,280-byte class for a 1,030-byte item costs about 250 bytes).

**Durability.** kill -9: 0 of 7,448 (everysec), 0 of 6,540 (always).

**Operations.** Needs `loadmodule libxv_ddb_module.so`; module and ExtendDB versioned together. Cannot run on ElastiCache (no MODULE command, CONFIG restricted, `results/synthesis/managed-services.txt`) or MemoryDB (`module` restricted). Self-managed Valkey 8.0+ claimed by the SDK feature flag; tested only on `6c11c7f`.

**Risks.** A module panic is a server crash. One was found: valkeymodule-rs's `Context::create_string` calls `CString::new(..).unwrap()` (`valkeymodule-rs@15ddf46:src/redismodule.rs:155-157`) and aborted valkey-server on the first NUL-containing key; worked around with `create_from_slice`. O(table) commands block the server (`DDB.SCAN` for backups, `DDB.BACKFILL`). Wire-format versioning across rolling upgrades has no handshake yet.

**Verdict.** Viable with conditions. The best semantics, round trips and performance of any layout; the self-managed tier (section 6, RFC-B).

### 4.5 hash-functions: plain hashes plus Valkey Functions

Branch: https://github.com/madolson/valkey-extenddb-storage/tree/option/hash-functions, doc `docs/options/hash-functions.md`. Stage verdict PARTIAL.

**Design.** HASH per item (field per attribute), 64 hash-tag buckets per table, one bucket ZSET serving both Query and Scan, per-bucket version counter. Every write is HGETALL, Rust evaluation, then `FCALL xv_write` (version CAS + item + indexes). Striped in-process write locks (4,096 mutexes) replaced optimistic retry after twi-hotset under always made 174,137 retries for 4,833 commits.

**API compatibility.** CRUD, Query (including multi-attribute keys), Scan, batch, GSI/LSI with backfill, transactions with tokens, TTL: built. Streams, backups, vector search: explicit errors. Cluster: single-slot transactions only; GSI maintenance applied after the item write (not atomic).

**Conformance.** Paritysuite 1590, 72 regressions (streams 18, backups 3, vector 51). Comprehensive 596 / 25 / 51 errors, mostly streams fixtures.

**Matrix.** First matrix: point ops >= 2x PG, pk-range 1600, scan/full 5.3/s, twi-hotset >= 2400; always putitem 7000, twi-hotset 525. Follow-up matrix (real ceilings): putitem 35,000 (5x PG), getitem 60,000 (the highest of any layout), updateitem 29,750, mixed-rw 44,000, put-contention 42,000, pk-range 1,600 (= PG, ExtendDB CPU cliff), scan/full 2.7/s in matrix order (9.5 on a fresh instance), twi-hotset 4,800; always putitem 10,500 (1.5x PG), updateitem 8,500, twi-hotset 487.5 (41% of PG).

**Durability.** kill -9: 0 of 8,338 (everysec), 0 of 7,394 (always). The per-bucket version counter can regress after failover to an async replica, letting a stale CAS succeed against a different image (ABA, doc risk 8; fix proposed: include the replication ID in the version).

**Operations.** No module. Runs on Valkey 7.2.16, Redis 7.0.15 and 7.4.11 unchanged (`results/hash-functions/stress/compat.txt`). Node-based ElastiCache permits Functions, but this branch's startup sends `MODULE LIST` and has no TLS (section 2); ElastiCache serverless blocks Functions. Both are solved by option/hash-functions-eval (section 4.7), which supersedes this branch as the code to carry forward.

**Risks.** The write locks are in-process: two ExtendDB processes race again, and ExtendDB's SQLite catalog already limits it to one process. Streams and backups are the largest unbuilt pieces.

**Verdict.** Viable with conditions; the module-free backend (section 6, RFC-C), carried forward as hash-functions-eval (4.7).

### 4.6 wasm: WASM scripting engine

Branch: https://github.com/madolson/valkey-extenddb-storage/tree/option/wasm, doc `docs/options/wasm.md`. Stage verdict PARTIAL (point operations only, by design).

**Design.** A scripting-engine module (wasmtime and wasmi, ABI v4) loaded through `FUNCTION LOAD "#!wasm ..."`, guest library with `extenddb_core` compiled to wasm32-wasip1. One STRING of DynamoDB JSON per item.

**API compatibility.** Put/Get/Delete/Update with conditions, batch: built. Query, Scan, GSI/LSI, transactions, TTL, streams, backups: refused.

**Conformance.** Paritysuite 764 (900 regressions, all unbuilt features). No `InternalServerError` in parity or comprehensive.

**Matrix.** Five point workloads, all >= 2x PG; always putitem 7000.

**Per-call cost** (server µs per 1 KB conditional put, true/false, `results/options/wasm/percall/percall.txt`): native module 12.99/8.09, wasmtime 20.92/13.49 (23.23/15.18 with epoch interruption for `FUNCTION KILL`), wasmi 130.70/114.36, Lua version CAS 7.39/2.76. wasmtime compiles a 615 KB guest in 623 ms on the main thread, over Valkey's 500 ms load budget.

**Operations.** No managed service can load the engine. Prior art (`jeffparsons/valkey-wasm`) targets the pre-v2 ABI; no valkey-io engine exists (valkey-io/valkey#387).

**Verdict.** Reject as the backend's execution vehicle: a native module does the same work in 62% of the server time, and the sandbox only helps if a provider ships the engine. Keep `crates/wasm/cput-logic` (one Rust implementation compiling to native and wasm32) as an upgrade path.

### 4.7 hash-functions-eval: the hash-functions layout over EVALSHA (follow-up)

Branch: https://github.com/madolson/valkey-extenddb-storage/tree/option/hash-functions-eval (`f845063`), doc `docs/options/hash-functions-eval.md`. Stage verdict IMPLEMENTED.

**Design.** The hash-functions data layout, unchanged. `layout = "hash-functions-eval"` sends the same Lua library as EVALSHA / EVALSHA_RO instead of FCALL: one EVAL body per library function, generated from the one `hash_functions.lua` so the modes cannot drift (`crates/valkey-extenddb-storage/src/layouts/hash_functions.rs:114-140`). `SCRIPT LOAD` at startup; on `NOSCRIPT`, load and retry once (`:619-652`). Startup reads `INFO server` only (`:1717-1727`). redis-rs gains rustls so `rediss://` works (`Cargo.toml:28`); serverless is TLS-only. `range_reads = "function"` is refused in this mode because `xv_range` builds keys inside the script (`hash_functions.lua:151`); the default pipelined mode is unaffected.

**Serverless emulation.** `bench/backends/conf/serverless-emulation.conf` renames FCALL, FCALL_RO, FUNCTION, KEYS, WAIT, CONFIG, DEBUG and MODULE away. Every run below used it. Commandstats show only `evalsha`, `evalsha_ro` and `script|load`, 0 failed calls; the FCALL layout on the same conf refuses to start (`results/hash-functions-eval/stress/run.txt`, `fcall-refused.txt`).

**Conformance and stress.** Identical to FCALL per test: paritysuite 1590 / 247 / 83 with 0 status differences over 1,920 tests; the same 153 pytest, 80 comprehensive and 11 rust-integration failing ids. Stress 14/14. Cluster (3+3) line for line the FCALL run. `SCRIPT FLUSH` on every node every second during writes: 25 NOSCRIPT reloads, 0 client errors, 13,922 of 13,922 acknowledged writes present. Primary `kill -9`: replica promoted in 1.5 s, 16 retryable 503s, 12,987 of 12,987 present. TLS against `valkey/valkey:7.2`: 14/14.

**Cost.** Raw calls: EVALSHA costs 0.3 to 1.2 µs more Valkey CPU per call (2 to 10%) on every path in both runs, for example a 1 KB write 13.0 to 14.1 µs (`results/hash-functions-eval/micro/micro.txt`). End to end it is invisible: the follow-up matrix knees match FCALL on 8 of 9 everysec workloads and differ by one bisection step on updateitem (21,250 vs 29,750, p99 volatility at saturation, equal CPU per op) and `always` putitem (9,625 vs 10,500). Valkey is at most 0.9 of the 7 busy server cores, so its extra microsecond does not reach the knee.

**What serverless still cannot have.** WAIT is blocked and WAITAOF is not listed, so the proposed HA durability mode (5.3) cannot exist there. Serverless is always cluster mode, so cross-slot transactions are refused and GSI maintenance is not atomic with the item write, permanently, until RFC-E. Streams and backups are unbuilt, as on hash-functions. Not tested against the real service: SCRIPT LOAD routing through the serverless endpoint, scaling, IAM auth, request size limits, cluster and TLS together.

**Verdict.** Implemented. Makes the module-free layout deployable on ElastiCache serverless at no measured throughput cost. This is the branch RFC-C should build on.

### 4.8 pathhash-range: pathhash reads through PHRANGE (follow-up)

Branch: https://github.com/madolson/valkey-extenddb-storage/tree/option/pathhash-range (`26d0dd2`), doc `docs/options/pathhash-range.md`. Valkey PR: https://github.com/madolson/valkey/pull/230 (open, `needs-review`). Stage verdict IMPLEMENTED.

**Valkey change.** `PHRANGE key start end [REV] [LIMIT offset count] [WITHVALUES]` (`madolson/valkey@ff4ba09:src/t_path_hash.c` `phrangeCommand`, `src/commands/phrange.json`). Bounds use ZRANGE BYLEX syntax (`zsetParseLexRange`); the rax iterator seeks to the first bound, so a call is O(log N + offset + M) in either direction. WITHVALUES returns `[path, field map]`, the shape of `PHPREFIXES WITHVALUES`. The first doc's ask `PHPATHSCAN ... WITHVALUES` was dropped because valkey-io/valkey#4706 settled that PHPATHSCAN returns names only; `PHRANGE key [P (succ(P) WITHVALUES` is the prefix scan with values. `unit/type/path_hash`: 55 passed, 0 failed, also under ASAN (`results/pathhash-range/tcl.log`, `tcl-asan.log`).

**Layout change.** `reads = "phrange"` turns every Query and Scan page into one `PHRANGE ... LIMIT 0 limit+1 WITHVALUES` with all bounds in the command; ScanIndexForward=false sends REV. `reads = "scan"` (PHPATHSCAN then PHGETALL per item) is the default and runs on the same binary. Conformance identical to option/pathhash (parity 1608 / 247 / 65, 0 regressions per test); stress 9/9 with commandstats proving PHRANGE ran and PHPATHSCAN did not.

**Before and after, server CPU per read of 100 items with values** (`results/pathhash-range/phrange_cost.txt`):

| Read | PHPATHSCAN + PHGETALL | PHRANGE |
|---|---|---|
| 1,000-item partition, forward | 162 µs | 114 µs |
| 1,000-item partition, reverse | 209 µs | 115 µs |
| 1M-item partition, forward from the middle | 179 µs | 120 µs |
| 1M-item partition, reverse at the end | 138,756 µs (556 ms at the client) | 115 µs |
| 1M-item partition, reverse ending at the middle | 70,436 µs | 120 µs |

**Before and after, follow-up matrix** (pathhash vs pathhash-range, one binary, only the read path differs): pk-range CPU at the 800/s step 3.26 to 2.75 s per 1k queries (-16%) and p50 5.8 to 4.8 ms; scan/full 2.5 to 3.0/s; every point workload and GSI identical; twi-hotset 4,200 vs 3,900 (one step; it reads no ranges). The pk-range knee stays at 1,600: at 1,700/s pathhash saturates ExtendDB and its Valkey thread, pathhash-range fails on `server_5xx` at about 4 ExtendDB cores (a timeout or pool limit, not diagnosed).

**What remains versus rust-module** (same matrix): pk-range knee 1,600 vs 3,000 to 3,200; scan/full 3.0 vs 14.2/s (Scan still walks 64 bucket directories with one PHRANGE per partition, `data.rs` `scan_dir`); hot-set transactions under `always` 712.5 vs 8,400/s (optimistic commits through a Lua Function lose races once fsync sits in the read-to-commit window); putitem 35,000 vs 49,000; backups unbuilt. The asks that would address the transaction gap (field compare-and-set on PHSET, atomic path replace) and the delete cost (lazy subtree delete) are still proposed.

**Verdict.** Implemented. Closes both measured read gaps of section 4.2 at the command level and cuts range CPU; it does not move any knee except scan/full, because ExtendDB, not Valkey, is the range bottleneck.

## 5. Cross-cutting decisions

### 5.1 Hybrid catalog vs all-Valkey catalog

All six options used the hybrid: SQLite holds catalog, credentials, management and (for json, pathhash, rust-module) stream shard metadata; Valkey holds items, indexes and records. It cost no conformance by itself (passthrough layout = SQLite exactly, `results/core/conformance-valkey-passthrough`), needed no ExtendDB patch, and `TableKeyInfo` reaches every DataEngine call from the catalog, so the data plane needs no metadata in Valkey and MC-1 is not at stake.

Costs:
- One SQLite catalog file serves one ExtendDB process (serve lock, `extenddb@2ef5613:crates/storage-sqlite/src/lib.rs:232-240`). Multi-instance ExtendDB needs a PostgreSQL catalog (same composition over `extenddb_storage_postgres::backend()`, proposed, not built), which means operating PostgreSQL next to Valkey.
- The catalog owns GSI status and table sizes: storage-sqlite flips a GSI ACTIVE inside `update_table` (`extenddb@2ef5613:crates/storage-sqlite/src/update_table.rs:755`) before a Valkey backfill finishes (RFC-0003 2.4, flagged by four options), and DescribeTable sizes count SQLite's empty tables.

An all-Valkey catalog means reimplementing `CatalogStore`, credentials, management and MC-3 cascades without foreign keys. Nobody built it; it buys single-system operation and nothing measurable.

**Recommendation:** hybrid. SQLite catalog for single-instance (v1, Experimental), PostgreSQL catalog for multi-instance (P1). Ask ExtendDB for a hook that lets the data plane own GSI status transitions (P0). Revisit all-Valkey only if users reject running PostgreSQL beside Valkey.

### 5.2 Standalone vs cluster

Measured: every option that ran a cluster (json, pathhash, rust-module, hash-functions, wasm on 3 local primaries) handled single-partition work correctly, json and rust-module through live slot migration under load, json through failover. None supports atomic cross-partition TransactWriteItems or synchronous GSIs across slots; they refuse with ValidationException, except hash-functions, which applies GSI writes non-atomically. CROSSSLOT is enforced by the server before a script runs (`valkey@6c11c7f:src/cluster.c:1088-1107`).

DynamoDB partitions map onto hash tags naturally: one tag per partition key keeps items and LSIs in one slot. What does not map: GSIs (keyed by another attribute), Streams shards, and transactions over up to 100 items across tables. The three ways out are (a) one slot per table (pathhash `colocate`: works, one shard per table), (b) an outbox in the base slot drained by a worker (eventually consistent GSIs and streams, exactly what storage-postgres already does with its async GSI queue and 10 ms propagation delay, `extenddb@2ef5613:crates/storage-postgres/src/lib.rs:237`), (c) a commit protocol with intent records for cross-slot transactions. (b) and (c) are proposed, not built.

**Recommendation:** v1 targets standalone with replicas. Cluster mode ships with explicit refusals for cross-slot work (what rust-module does now) and an optional per-table colocate knob. The outbox design for GSIs and Streams is P1 because it gives cluster mode PostgreSQL's own GSI semantics; a cross-slot transaction protocol is P2 and needs its own RFC.

### 5.3 Durability

When a reply is sent: Valkey writes the AOF buffer in `beforeSleep` before replies; with `appendfsync always` it fsyncs first (`valkey@6c11c7f:src/server.c:2063-2066`, `src/aof.c:1370`). No layout uses `WAIT` or `WAITAOF`.

| Mode | Process crash | Host crash | Failover | Measured cost |
|---|---|---|---|---|
| everysec | 0 lost (all six, kill -9) | up to about 1 s lost (by code; not simulated) | unreplicated writes lost | baseline |
| always | 0 lost | none (by code; not simulated) | unreplicated writes lost | Follow-up matrix: putitem knee 35,000 → 9,625 to 10,500 on the Lua/PathHash layouts (1.4 to 1.5x PG), 49,000 → 14,000 on rust-module (2x PG), p50 1.3 → 6 ms; twi-hotset 487.5 to 712.5 on the Lua/PathHash layouts (41 to 59% of PG), 8,400 on rust-module |
| always + `WAITAOF 1 1` | 0 lost | none | replica has it on disk | **not measured** |

DynamoDB's contract (acknowledged = durable on more than one machine) is only approached by the third row. PostgreSQL's baseline is `synchronous_commit=on`, one node; SQLite's is `synchronous=NORMAL`, hard-coded (`extenddb@2ef5613:crates/storage-sqlite/src/sqlite_util.rs:27`), so neither baseline meets DynamoDB's contract either.

**Recommendation:** default `appendfsync always`, which matches PostgreSQL's single-node guarantee and still matches PostgreSQL's putitem knee. Offer `WAITAOF <n> <ms>` per write as a documented HA mode (P0: build and measure). `everysec` only as an explicit opt-in documented as "may lose about one second on host crash". The optimistic-CAS layouts collapse on hot keys under always (fsync widens the read-validate-write window, `valkey@6c11c7f:src/server.c:2063-2066`); this is a structural reason to evaluate inside Valkey.

### 5.4 Consistency

Every layout reads from the primary for every read, ConsistentRead or not (`crates/valkey-extenddb-storage/src/client.rs`). `DataEngine::get_item` has no consistency flag (`extenddb@2ef5613:crates/storage/src/lib.rs:325-329`), so replica reads would need a trait change. GSIs in every built Valkey layout are synchronous: the stress checks saw the new value on the first query with no wait (300/300 json, 100/100 rust-module, reproduced 100/100 for json in `results/synthesis/spot-json.txt`), where PostgreSQL and SQLite lag about 14 ms (`results/baseline/bench/postgres-full-20261120T040559Z/gsi-query.json` `extra.visibility_lag_ms`). That is stronger than DynamoDB, which allows stale GSI reads. Under failover, async replication can drop acknowledged writes a client already read.

**Recommendation:** primary-only reads in v1. Replica reads for eventually consistent requests are P2 and need a consistency flag on `get_item`/`query` (ExtendDB). Document the failover window.

### 5.5 Indexes: valkey-search vs client-maintained

Measured head to head in option/search (section 4.3): the client-maintained sorted set is exact, faster, smaller and cheaper per update; valkey-search is lossy for DynamoDB key types, O(matches) for sorted pages, and returns partial results silently when a shard is down.

**Recommendation:** client-maintained, written in the same atomic unit as the item (script, Function or module command). Do not use valkey-search for GSIs/LSIs. Revisit it only for FilterExpression pushdown as a superset filter, after ExtendDB adds a filter parameter. Section 5.9 covers range queries specifically.

### 5.6 Where expressions are evaluated

| Where | Options | Evidence |
|---|---|---|
| ExtendDB (read, evaluate, CAS write) | json, pathhash, search, hash-functions | Exact semantics; 2 round trips per conditional write; optimistic retry storms on hot keys under always (json 97% conflicts; hash-functions needed in-process locks) |
| Lua | none | Doubles (`deps/lua/src/luaconf.h:505`); rejected by every stage |
| Native module linking `extenddb_core` | rust-module | Exact; 1 round trip; no read-then-write window; twi-hotset 8,400 under always (follow-up matrix) vs 487.5 to 712.5 for the ExtendDB-evaluating layouts |
| WASM guest linking `extenddb_core` | wasm | Exact; 1.6x native server time; JIT load exceeds the 500 ms budget |

`Expr` and `UpdateAction` have no serde derives (`extenddb@2ef5613:crates/core/src/expression/ast.rs:7-83`), so both server-side options hand-wrote an AST codec that must track ExtendDB releases.

**Recommendation:** in the module, using `extenddb_core`, where modules are allowed. In ExtendDB with a version CAS where they are not. Never in Lua. Ask ExtendDB for a stable serialized form of the AST (P0).

### 5.7 Valkey as a cache tier in front of PostgreSQL (paper analysis)

Not built. What the numbers say:

- Reads: PostgreSQL's getitem knee is 16000/s; every Valkey layout passed 32000/s, and the rerun layouts reach 48,000 to 60,000. Server CPU per 1k GetItems is 0.28 s (PG) vs 0.18 s (Valkey, ExtendDB included). A read-through cache could at most roughly double eventually consistent read throughput; ExtendDB's own CPU remains.
- Writes gain nothing: every write still commits in PostgreSQL (putitem knee 7000), plus an invalidation. Conditional writes, transactions and UpdateItem must read PostgreSQL, not the cache.
- ConsistentRead (and every `get_item`, which has no flag) must bypass or be invalidated synchronously across every ExtendDB instance. That is the cross-instance invalidation design the No Caching rule demands (`docs/manuals/12-extending-extenddb-storage.md:388-390`), and CLIENT TRACKING-based invalidation is asynchronous, so a reader can see a value older than a committed write.
- Operationally it is two stateful systems for one dataset.

**Recommendation:** no cache tier. It violates No Caching unless a human-approved invalidation design exists, it helps only eventually consistent reads, and Valkey as the primary data plane already delivers the read gain plus 2x the write knee.

### 5.8 Managed-service availability

Sources: the ElastiCache supported-commands page (`results/synthesis/managed-services.txt`, read 2026-11-20), option/wasm's MemoryDB read, the serverless emulation of section 4.7, and three facts madolson gave on 2026-11-20: ElastiCache serverless blocks FCALL and FUNCTION but allows EVAL and EVALSHA (`managed-services.txt:7-9` agrees); PATHHash will come to ElastiCache; custom modules are unavailable on managed services.

What every layout needs before any ElastiCache deployment, whatever its data commands: no `MODULE LIST` at startup (only hash-functions-eval's branch has dropped it, section 2) and, for serverless, TLS (only that branch builds it). Both are small shared-crate changes; the table assumes them only where it says so.

| Option | Data-plane needs | ElastiCache node-based | ElastiCache serverless | MemoryDB | Self-managed |
|---|---|---|---|---|---|
| hash-functions-eval | Lua scripts (EVALSHA) | yes, either mode; not run against the service | **yes, emulated** (section 4.7); not run against the service | unverified (EVALSHA and FCALL are core commands; not re-checked) | yes, Valkey 7.2+ and Redis 7.0+ |
| hash-functions (FCALL) | Functions | yes once the startup fix from hash-functions-eval is taken; as built at `ef53ecd`, no (`MODULE LIST`) | no (no FCALL) | unverified | yes |
| pathhash, pathhash-range | PATHHash (unreleased; PHRANGE only on madolson/valkey#230), Functions (`xvph_apply`, `data.rs:269`, `mod.rs:138`) | when PATHHash ships there, plus the startup fix; the PHRANGE read path also needs PHRANGE upstream | when PATHHash ships, plus an EVALSHA port of `xvph.lua` (proposed, not built; the hash-functions-eval pattern applies, since every key is passed in KEYS, `xvph.lua:3-4`) and TLS | no PATHHash | `unstable` only |
| json | valkey-json, Functions | plausible (JSON built in); untested; startup fix needed | JSON is supported (`managed-services.txt:10`), FCALL is not: needs an EVALSHA port (proposed) | unverified | yes |
| search | valkey-search 1.3.0 behaviors, Functions | unknown (built-in search version unverified) | Search is supported, FCALL is not; version behaviors unknown | unknown | yes (glibc 2.38) |
| rust-module | custom module | no (no MODULE, CONFIG restricted) | no | no (`module` restricted) | yes |
| wasm | custom module | no | no | no | yes |

Serverless also blocks `WAIT` and does not list `WAITAOF`, so the HA durability mode in 5.3 needs node-based or self-managed. Serverless is always cluster mode, so every layout there has the cluster limits of 5.2.

**Recommendation:** the module-free path is hash-functions-eval's code, carried in one crate with both call modes. It is the only built layout that reaches every ElastiCache deployment type. rust-module stays self-managed only, and the RFC says so. PATHHash becomes a managed-service candidate when it ships on ElastiCache; port `xvph.lua` to EVALSHA then, not before. The managed claims need a real deployment test (roadmap P7), not documentation.

### 5.9 Why not valkey-search for range queries

ElastiCache serverless supports Search (`managed-services.txt:10`), so valkey-search looks like the managed-service answer to Query and GSI ranges. option/search measured why it is not (`docs/options/search.md` on option/search, valkey-search `42d6c8a`, 1.3.0):

1. **No exact range over DynamoDB keys.** There is no string range in valkey-search (`search.md` section 11 item 1). NUMERIC is f64, so 38-digit numbers collide: `[12345678901234567890123456789012345678 ...]` returns both ...678 and ...679 (`results/search/probes/probe_index.txt`, `search.md` 5 row 1.3). Raw TAG loses `,` (the default separator), case, empty strings, edge whitespace and, under 1.3.0, non-UTF-8 values: 12 to 17 of 20 raw values exact. The layout only worked by indexing hex of the order-preserving encoding as TAG (exact match only) plus a monotone f64 of the first 6 encoded bytes as a superset, then re-filtering and re-sorting in Rust (`search.md` section 2, `search.rs:144`, `:240`). At that point the index is a coarse filter.
2. **Sorted pages cost O(matches), not O(page).** `FT.SEARCH ... SORTBY ... LIMIT 0 10` costs 0.41 ms at 100 matches, 2.01 ms at 1,000 and 16.66 ms at 10,000, about 1.7 µs per match (`results/search/probes/probe_sortby.txt`). Each GSI page re-sorts the whole remaining range, so paginating a large partition is quadratic overall.
3. **It lost to a sorted set on every measure.** In the same crate, a client-maintained sorted-set GSI was exact by construction, faster (query p50 1.38 vs 1.60 ms), cheaper (209 vs 311 µs Valkey CPU) and smaller (685 vs 1,172 B/item) (`results/search/gsi-compare/`). FT ingestion also makes `DEL` cost 6.82 vs 1.39 µs and `HSET` 5.32 vs 1.81 µs (`search.md` section 8).
4. **Base-table ranges do not need it.** The search layout's own base Query used a lex sorted set, not FT, and still collapsed at pk-range 600/s on Valkey main-thread Lua work (`search.md` section 11 item 5). Every other module-free layout reaches 1,600 with sorted sets or PATHHash, where ExtendDB's CPU is the limit.
5. **Cluster behavior is unsafe by default.** Every GSI query fans out to every shard (about 0.25 ms extra at 3 shards, 2x on SORTBY queries), and with a shard down the default returns partial results with no error (66,679 of 100,000; `search.enable-partial-results yes`, `valkey-search@42d6c8a:docs/topics/search.md:108`). Only `ALLSHARDS` errors. The coordinator gRPC listens on all interfaces with insecure credentials (`valkey-search@42d6c8a:src/coordinator/server.cc:511-515`).

**The one capability valkey-search would need:** a binary-safe field type ordered by raw bytes, with range queries and keyset seek (`FT.SEARCH` over `[lo, hi]` on that field, sorted by it, resuming after a given value and key) at O(log N + page) cost. That single field type answers items 1 and 2, the blockers; `search.md` section 12 lists it as separate asks (an exact-bytes TAG or "KEY" type with lexicographic range, `src/indexes/tag.cc`, and top-k SORTBY with a seek key). It would make valkey-search an exact ordered index, which is what a GSI is. Without it, a sorted set or PATHHash already provides the ordered index, atomically with the item write, and also on serverless through EVALSHA. Partial results (item 5) are a separate correctness issue that `ALLSHARDS` works around.

## 6. Candidate RFCs

### RFC-A. ExtendDB prerequisites for hybrid and non-SQL backends

**Scope.** ExtendDB-side changes every Valkey option hit, filed before any backend RFC, each its own PR per reviewers' "shared code changes go in their own PR" (`docs/00` 5.10): composable `ServerRuntimeHooks` with `MetricsCollector` for layout workers (13 pytest errors in json-before-fix, pathhash, rust-module, hash-functions); `StorageError::Unsupported` mapped to ValidationException in `crates/engine/src/ttl.rs:217-235` and `streams.rs:492` (today a 500, retried 9 times by the CLI); backend-owned GSI status during backfill (RFC-0003 2.4); serde or a stable binary form for `Expr`/`UpdateAction`; `max_item_size_bytes` passed to the data engine (`crates/storage/src/server_components.rs:225`); test fixes (catalog path from `[storage.sqlite]` in `tests/test_table_operations.py:239`; rust-integration `tables()` fixture creating GSI tables, `tests/rust/src/test_base.rs:140-180`).
**Needs from ExtendDB:** the above. **From Valkey:** nothing.
**Evidence:** reports of all six stages; citations above.
**Cost:** small to medium (about 6 PRs). **Risk:** low; no behavior change for in-tree backends except the 500 → 400 mapping.

### RFC-B. Valkey backend: native Rust module data plane, SQLite catalog (self-managed tier)

**Scope.** The rust-module layout as the self-managed layout of `valkey-extenddb-storage`, Experimental tier: module `xvddb` with `extenddb_core` inside, standalone Valkey with replicas, `appendfsync always` default, WAITAOF HA mode, SQLite catalog single-instance, cluster mode with explicit refusals and single-slot work. Same crate and catalog composition as RFC-C; the layout is a config choice.
**Needs from ExtendDB:** RFC-A. **From Valkey:** nothing for standalone; valkeymodule-rs binary-safe `create_string`.
**Evidence:** paritysuite equal to PostgreSQL test for test; comprehensive 668/0 and rust-integration 570/0; at or above PG on all 9 workloads (everysec) and the 3 always workloads in both matrices; follow-up matrix: pk-range 3,000 to 3,200 (1.9x every other layout), scan 4.8 to 6.0x the others in the same run, hot-set transactions under always 8,400/s (7x PG, 12 to 17x the other Valkey layouts); backups and restore built; replication, RDB, AOF rewrite and slot migration DUMP-equal.
**Cost:** medium (the code exists; RFC, fuzzing, version handshake, WAITAOF, CI). **Risk:** a panic crashes the server (fuzz the decoder, catch_unwind at the command boundary); self-managed only; blocking O(table) commands for backup and backfill.

### RFC-C. Valkey backend: module-free script data plane (hash-functions, FCALL or EVALSHA)

**Scope.** The hash-functions layout as carried on option/hash-functions-eval (`f845063`): one Lua library, called by FCALL where Functions are allowed and by EVALSHA / EVALSHA_RO where they are not, TLS, no `MODULE LIST`. Targets ElastiCache serverless and node-based, MemoryDB (unverified), self-managed Valkey 7.2+ and Redis 7.0+. Experimental tier. Must build before acceptance: Streams (per-bucket outbox written in `xv_write`), backups (per-table write fence; MC-14), a Valkey-side lease in place of the in-process write locks so more than one ExtendDB process is safe, and the replication ID in the version counter (ABA after failover). Durability: `appendfsync always` where the operator controls it, WAITAOF mode on node-based and self-managed, the service's own durability on serverless (documented as such).
**Needs from ExtendDB:** RFC-A, PostgreSQL catalog for multi-instance. **From Valkey:** nothing.
**Evidence:** paritysuite 1590, every regression an unbuilt feature, identical per test in both call modes; serverless emulation, NOSCRIPT, failover and TLS tests (section 4.7); follow-up matrix 2.75 to 7x PG on everysec point ops, 1.4 to 2x on always putitem and updateitem, below PG only on always hot-set transactions (41 to 44%); EVALSHA costs nothing measurable end to end.
**Cost:** medium to large (Streams and backups are the remaining bulk). **Risk:** hot-key contention under always; ABA after failover; not yet run against a real managed endpoint; serverless is always cluster mode, so GSI maintenance there is not atomic with the item write until RFC-E.

### RFC-D. Valkey backend: PATHHash data plane, SQLite catalog

**Scope.** The pathhash layout with the PHRANGE read path, once PATHHash ships where users run Valkey (ElastiCache, per madolson, and Valkey 9.2 self-managed).
**Needs from ExtendDB:** RFC-A. **From Valkey:** PATHHash in a release and on ElastiCache; PHRANGE upstream (prototype: https://github.com/madolson/valkey/pull/230, `since` 9.3.0 because 9.2 is at rc2); field compare-and-set on PHSET (`IFEQ`) and atomic path replace for the hot-key transaction gap; lazy subtree delete. `PHPATHSCAN ... WITHVALUES` is no longer asked for (valkey-io/valkey#4706; PHRANGE covers it). **From the project:** an EVALSHA port of `xvph.lua` for serverless, the shared-crate startup and TLS fixes.
**Evidence:** conformance as json (1608), unchanged by PHRANGE; PHRANGE makes reverse reads flat in partition size (138,756 to 115 µs at the end of a 1M-item partition) and cuts pk-range CPU 16%; follow-up matrix equal to hash-functions on putitem, updateitem and pk-range, behind on mixed-rw (36,000 vs 44,000) and put-contention (24,000 vs 42,000), ahead under always (updateitem 10,625 vs 8,500, hot-set 712.5 vs 487.5 to 525); lowest memory (1,328 B/item, 8% under hash-functions).
**Cost:** medium on our side, plus upstream Valkey work. **Risk:** blocked on an unreleased type and an unmerged command; big partitions are big keys; no measured advantage over RFC-C at everysec.

### RFC-E. Cluster-scale data plane: slot-local outbox for GSIs and Streams

**Scope.** Cross-cutting design for RFC-B/C/D in cluster mode: GSI and stream records in the base item's slot, drained to index and shard slots by leased workers; eventually consistent GSIs like storage-postgres; transactions stay single-slot.
**Needs:** RFC-A hooks; worker leases in Valkey. **From Valkey:** nothing required; a cross-slot atomic primitive would remove the transaction limit (not proposed).
**Evidence:** analysis only (`docs/01` notes 1, 6, 7; option docs section 6). ElastiCache serverless is always cluster mode (`docs/options/hash-functions-eval.md` section 8), which makes this the gap between RFC-C and correct GSIs there. **Cost:** large. **Risk:** high; no prototype.

### Ranking (revised 2026-11-21)

| Rank | RFC | Why |
|---|---|---|
| 1 | A | Unchanged. Unblocks every backend, small, low risk, each item has evidence. File first. |
| 2 | **C (first backend)** | The only built layout that can run on every ElastiCache deployment type, MemoryDB and self-managed. EVALSHA costs nothing measurable. Its everysec point-op ceilings match the module's within one or two bisection steps because ExtendDB is the bound. Streams, backups and the lease must be built first. |
| 3 | **B (self-managed tier)** | Still the best layout on every axis where Valkey does the work, and the closest to done (PG-equal conformance, backups and Streams built). Cannot run on any managed service. Filed as the second layout of the same crate. |
| 4 | E | Same rank, more urgent: serverless is always cluster mode, so RFC-C's main new target refuses cross-slot transactions and maintains GSIs non-atomically until E exists. No prototype yet. |
| 5 | D | No longer blocked on PATHHash reaching managed services in principle (it will ship on ElastiCache), but still blocked on the release and on PHRANGE upstream, and the follow-up matrix shows no everysec advantage over C. Revisit when PATHHash with PHRANGE ships on ElastiCache; its edge under `always` and its 8% memory saving are the case for it then. |

Rejected outright, unchanged: json (dominated by C and B; an EVALSHA port would put it on serverless, but it still adds nothing over C), search (cannot index DynamoDB keys exactly, section 5.9), wasm (slower than native, no deployment target).

**What changed and what still holds.** The first ranking put B first and said to pursue C "if a managed target becomes a requirement". The three follow-up facts make it one: serverless allows EVAL, PATHHash is headed for ElastiCache, and custom modules stay unavailable on every managed service. So C and B swap. The earlier reasoning for B still holds on its own terms: it is the only layout at or above PostgreSQL everywhere, the only one with PG-equal conformance, and the only one whose hot-key transactions survive `appendfsync always`. If the project's users are on self-managed Valkey, file B first. The trade-off is reach against completeness: C reaches every deployment but needs Streams and backups built and stays at 41 to 44% of PostgreSQL on hot-set transactions under `always`; B is nearly done but reaches only self-managed users.

## 7. Roadmap

Size: S (days), M (1 to 3 weeks), L (a month or more). "Blocks" = blocks Experimental acceptance of RFC-B ("yes") or RFC-C ("C"). Items added by the follow-up are marked (2026-11-21).

### ExtendDB side

| Pri | Item | Why | Option | Blocks | Size |
|---|---|---|---|---|---|
| P0 | E1. Composable runtime hooks with `MetricsCollector` for layout workers (`crates/storage/src/hooks.rs:47-64`) | 13 pytest errors (TTL metrics) in rust-module, pathhash, hash-functions; RFC-0003 10.1 | all | yes | S |
| P0 | E2. Map `Unsupported` to ValidationException in TTL and Streams handlers (`crates/engine/src/ttl.rs:217-235`, `streams.rs:492`) | 500 retried by clients | all partial layouts | no | S |
| P0 | E3. Backend-owned GSI status during backfill (`storage-sqlite/src/update_table.rs:755`) | RFC-0003 2.4 | all hybrid | yes | M |
| P0 | E4. Serde or stable binary form for `Expr`/`UpdateAction`/`ExpressionMaps` (`crates/core/src/expression/ast.rs:7-90`) | Server-side evaluators hand-mirror the AST | rust-module, wasm | yes (maintenance) | S |
| P1 | E5. Test-infra fixes: catalog path lookup, GSI-free rust-integration fixture, per-backend capability-aware skips | False failures for hybrid and partial backends | all | no | S |
| P1 | E6. Capability discovery: a backend declares unsupported features so suites and clients skip instead of fail | RFC-0002 explicit errors, cleaner conformance | all | no | M |
| P1 | E7. PostgreSQL-catalog hybrid composition | Multi-instance ExtendDB | all | no (Experimental is single-instance) | M |
| P1 | E8. `max_item_size_bytes` to the data engine (`server_components.rs:225`) | Layouts guess the limit | pathhash, rust-module | no | S |
| P2 | E9. Filter parameter on `DataEngine::query/scan` (`crates/storage/src/lib.rs:392-421`) | Pushdown impossible for any backend | search | no | M |
| P2 | E10. Consistency flag on reads | Replica reads | all | no | M |
| P1 | E11. Profile the Query CPU cliff (2026-11-21): CPU per pk-range query 2.8 → 4.4 ms and ExtendDB 3.8 → 6.75 cores between 1,600 and 1,700 queries/s on every non-module layout, reproduced quiesced (`results/matrix/2026-11-20-followup/*/recheck-quiesce/query-pk-range.json`) | Caps every module-free layout's pk-range at PostgreSQL's knee; super-linear cost under load (lock or allocator contention are candidates, unverified) | all except rust-module | no | M |

### Valkey side

| Pri | Item | Why | Option | Blocks | Size |
|---|---|---|---|---|---|
| P0 | V1. valkeymodule-rs: binary-safe `Context::create_string` (`src/redismodule.rs:155-157`) | Panics and crashes the server on NUL bytes | rust-module | no (worked around) | S |
| P0 | V2. valkey-search: bind and auth for the coordinator gRPC (`src/coordinator/server.cc:511-515`) | Unauthenticated listener on all interfaces | search, anyone running valkey-search cluster | no | S |
| P1 | V3. PATHHash: upstream PHRANGE (prototype https://github.com/madolson/valkey/pull/230, `needs-review`; 55/55 path_hash tests, ASAN clean); then `PHSET IFEQ` and atomic path replace, lazy `PHPATHDEL`. `PHPATHSCAN WITHVALUES` dropped (valkey-io/valkey#4706) | PHRANGE: reverse reads flat in partition size, pk-range CPU -16% (measured). IFEQ: the hot-key transaction gap under always (proposed) | pathhash | RFC-D | M |
| P1 | V4. Docs: module scripting engines must pass `!` to `ValkeyModule_Call` to replicate (`tests/modules/helloscripting.c:381` uses `ESCX`); valkeymodule-rs bundles a pre-v2 engine header | Silent non-replication | wasm, any engine | no | S |
| P1 | V5. valkey-search: error, not partial results, when a shard is down by default | Silent degradation | search | no | S |
| P2 | V6. A cross-slot atomic primitive or documented 2PC building block | Cluster transactions and synchronous GSIs | all | no | L |
| P2 | V7. Cheaper Lua conversion of range replies | Functions cannot serve range reads | pathhash, hash-functions | no | M |

### Project work

| Pri | Item | Why | Blocks | Size |
|---|---|---|---|---|
| P0 | P1. Build and measure WAITAOF HA mode (`WAITAOF 1 1` per write) under the matrix | DynamoDB's acknowledged-write contract; cost unknown | yes | S |
| P0 | P2. Fuzz the rust-module payload decoder; catch_unwind at the command boundary; wire-format version handshake | Crash blast radius; rolling upgrades | yes | M |
| P0 | P3. CI: build, clippy, paritysuite + comprehensive + rust-integration on every PR against the module | RFC-0003 conformance as a gate | yes | M |
| P0 | P4. Fix xvbench pacing (sub-ms timer, `bench/driver/src/main.rs:235`) | About 1 ms driver offset hides Valkey latency differences; the follow-up matrix measured it as about 0.85 ms send lag at p50 | no | S |
| P0 | P10. Shared crate, managed-service startup (2026-11-21): take hash-functions-eval's `INFO server`-only startup and rustls build into the shared crate for every layout (`client.rs:103` sends `MODULE LIST`; `Cargo.toml:28`) | Without it no layout but hash-functions-eval starts on ElastiCache, and none but it connects to serverless | C | S |
| P1 | P5. Failover, host crash and multi-host tests (section 9) | Untested durability claims | yes for Stable tier | M |
| P1 | P6. File upstream issues for V1, V2, V4, V5 and ExtendDB E1 to E5 | Nothing was filed by any stage | no | S |
| P0 | P7. Managed deployment test of hash-functions-eval on ElastiCache serverless and node-based: SCRIPT LOAD routing through the serverless endpoint, NOSCRIPT during scaling, IAM auth, request size limits for 100-item TransactWriteItems, conformance and stress | Managed claims rest on documentation and emulation only (section 4.7) | C | S |
| P2 | P8. Streams and backups for hash-functions (RFC-C) | Module-free path | no | L |
| P2 | P9. Memory: pack small items per partition in the module (1,577 B/item, about 250 B jemalloc slack) | RAM cost | no | M |
| P1 | P11. Harness (2026-11-21): fresh ExtendDB and Valkey instance per workload (scan/full cost depends on run history: hash-functions 9.5/s fresh vs 2.7/s in matrix order), `XV_KNEE_MAX_STEPS=9` to resolve gsi/query, driver cores 8-15 for read knees above about 70,000/s | Remaining measurement gaps in the follow-up matrix | no | S |
| P2 | P12. Diagnose pathhash-range `server_5xx` at 1,700 pk-range queries/s with ExtendDB at about 4 cores (`XV_KEEP_STATE=1`; Valkey command timeout vs pool wait) | Hides whether PHRANGE could lift the pk-range knee | no | S |
| P2 | P13. EVALSHA port of `xvph.lua` (2026-11-21), when PATHHash ships on ElastiCache | PATHHash on serverless (RFC-D) | no | S |

## 8. Benchmark methodology and reproducibility

- **Machine.** AMD EPYC 9R14, 32 cores (1 thread per core, 1 NUMA node), 246 GB RAM, Amazon Linux 2, kernel 5.10.273-289.1133.amzn2int.x86_64, Docker 25.0.18. Server (ExtendDB and store) pinned to CPUs 0-7, driver to 16-31.
- **Pins.** Listed at the top of this doc; binary sha256 per run in each `meta.json`; PostgreSQL image `postgres:16.10-bookworm@sha256:38471f33...`.
- **Driver.** xvbench (`bench/driver`), open loop, latency from scheduled time, checks every answer. Chosen over extenddb-bench's loadgen, which lacks three workloads and differs on two (core report).
- **Profile.** `full` with `XV_FIXED_SECS=30` and `XV_KNEE_MAX_STEPS=2`; fixed steps at 25/50/75% of PostgreSQL's calibrated knee (`bench/reference-rates.json`), then knee steps at 1x and 2x. SLA p99 100 ms, p50 20 ms, errors 0.5% (scan/full p99 2 s, p50 1 s). Dataset 100k 1 KB kv items, 50 x 1,000 range items, 10k GSI items, 10k txn items, seed 42.
- **Commands** (from main):

```
(cd bench/driver && cargo build --release)
XV_STAGE=bench-matrix XV_PORT_BASE=20900 XV_FIXED_SECS=30 XV_KNEE_MAX_STEPS=2 \
  bench/matrix/run-all.sh results/matrix/2026-11-20 results/matrix/2026-11-20/plan.txt
XV_STAGE=bench-matrix XV_PORT_BASE=20900 bench/matrix/spot-all.sh results/matrix/2026-11-20/spot-check 3500 30
python3 -I bench/matrix/summarize-matrix.py results/matrix/2026-11-20
python3 -I tools/verify_matrix.py results/matrix/2026-11-20          # synthesis re-derivation
bench/conformance.sh --backend <name> --out <dir>                    # per backend
```

- **Noise.** Serial runs; `noise.jsonl` sampled foreign CPU every 5 s; worst 30 s window 0.83 foreign cores (rule: rerun above 2); no reruns needed. PostgreSQL first and last: identical knees, p50 within 0.3 ms, except one transient twi-hotset stall in the last run that a fresh rerun did not reproduce.
- **Follow-up matrix (2026-11-21).** Same machine, pinning, dataset, seed, SLA and fixed rates; five backends (hash-functions, hash-functions-eval, pathhash, pathhash-range, rust-module), all on the PHRANGE valkey-server (`deps-phrange`, sha256 `673ee6ed...2d02`, recorded per run). `XV_KNEE_MAX_STEPS=6`, `XV_KNEE_SECS=20`, `XV_KNEE_RESOLUTION=1.1`, `XV_FIXED_SECS=30`; everysec for all nine workloads, always for three. A quiesced recheck, a drift run and a binary check (deps/valkey vs deps-phrange, same scan/full) ran after it. Command, from main: `XV_STAGE=followup-matrix XV_PORT_BASE=21900 XV_VALKEY_SERVER=... XV_VALKEY_CLI=... XV_FIXED_SECS=30 XV_KNEE_SECS=20 XV_KNEE_MAX_STEPS=6 XV_KNEE_RESOLUTION=1.1 bench/matrix/run-all.sh results/matrix/2026-11-20-followup results/matrix/2026-11-20-followup/plan.txt`; the rest is in that directory's SUMMARY.md "Reproducibility". One noise flag (rust-module everysec, the stage's own driver build on idle CPUs 8-15 during putitem's fixed steps; the putitem knee was measured after the window).
- **Known limits.**
  - First matrix: most Valkey knees are lower bounds (`>= 2x PG`). The follow-up matrix replaced them for the five rerun layouts; json, search and wasm keep lower bounds.
  - Follow-up matrix: gsi/query bracketed between 6,400 and 12,800; scan/full history-dependent; knees +-1 bisection step.
  - xvbench adds up to about 1 ms of driver delay (`main.rs:235`, tokio 1 ms timer): loadgen measured 0.33 to 0.37 ms p50 where xvbench reported 1.30 to 1.41 ms. Knees and anything above about 5 ms are unaffected.
  - 30 s steps make the matrix incomparable with `results/baseline/` (60 s). Compare inside the matrix.
  - One Valkey thread, no IO threads, single node; a Valkey cluster would scale point ops but not the single-partition pk-range shape.
  - Option-stage smoke numbers ran with sibling stages on the box and are not cited for performance here.

## 9. Not tested

| Gap | Why it matters | How to test next |
|---|---|---|
| Host crash (power loss) | everysec loss window and always guarantee are argued from code only | VM or `echo b > /proc/sysrq-trigger` on a disposable host during the kill -9 harness (`tests/stress/*/crash*.sh`); count acknowledged-but-missing |
| Failover with replicas (except one json run) | Async replication drops acknowledged writes; hash-functions ABA | 1 primary + 2 replicas, Sentinel or cluster failover under the stress counter; with and without WAITAOF |
| WAITAOF cost | HA durability mode is unmeasured | Matrix `always` subset with `WAITAOF 1 1` appended per write |
| Multi-host | All runs on one box, loopback | Store, ExtendDB and driver on separate hosts in one AZ, then across AZs; repeat the matrix |
| Multi-instance ExtendDB | SQLite catalog allows one process; in-process locks (hash-functions) | PostgreSQL catalog composition (E7), 2 to 4 ExtendDB processes behind one endpoint, rerun stress and cond/put-contention |
| Large datasets | 100k items; RAM is the limit (about 15.7 GB per 10M 1 KB items for rust-module, before replicas) | 10M and 100M items, `maxmemory` near full, OOM mapping (9.2), RDB/AOF rewrite and full-sync times |
| Big partitions | DUMP/RESTORE and migration of a 1M-item key take seconds (pathhash) | Partition sizes 10k to 10M in the rust-module type; slot migration and backup latency impact on other clients |
| Long soak | Memory fragmentation (module defrag moves top-level only), outbox growth, TTL worker drift | 24 to 72 h mixed workload with TTL and Streams; track `used_memory`, `mem_fragmentation_ratio`, p99 |
| Cluster conformance | No suite ran in cluster mode | `bench/conformance.sh` against a 3-primary cluster with `cluster = true`; expect only the documented refusals |
| Managed services | No deployment on any managed service; serverless only emulated (command renames) | P7 for hash-functions-eval on ElastiCache serverless and node-based |
| Real Valkey knees | Measured for five layouts in the follow-up matrix; json, search, wasm still lower bounds; gsi/query bracketed | P11 |
| PHRANGE in a released Valkey | Prototype on madolson/valkey#230 only | Upstream review; rerun pathhash-range on the released build |
