# 02. Option doc template

Every option branch `option/<option>` writes `docs/options/<option>.md` with exactly the sections below, in this order, with these headings. Sections may be long; none may be missing. If a section has nothing yet, write "Not built" and why.

Rules that apply to every section: cite code as `repo@sha:path:line` (SHAs from `deps/LOCK`, plus any module SHA the option pins in its own `deps/LOCK.<option>`); cite behavior or numbers with the command and its output or a committed file under `results/options/<option>/`; mark anything not built as **proposed**. Writing rules: `~/.claude/rules/writing-tenets.md`.

## What an option branch adds (and nothing else)

| Path | What |
|---|---|
| `crates/valkey-extenddb-storage/src/layouts/<option>.rs` (+ `layouts/mod.rs`) | `pub async fn build(ctx: LayoutContext) -> Result<ValkeyEngine, BackendError>`. Replaces the `ValkeyEngine` fields it implements; leaves the rest on SQLite or sets explicit `Unsupported` stubs. |
| `crates/valkey-extenddb-storage/src/layout.rs` | One match arm `"<option>" => crate::layouts::<option>::build(ctx).await` and the name in `LAYOUTS`. |
| `bench/backends/<option>.sh` | `BACKEND_NAME=<option>`, `XV_VALKEY_LAYOUT=<option>`, optional `XV_VALKEY_MODULES` / `XV_VALKEY_EXTRA_CONF`, then `source "$XV_HARNESS/backends/lib/valkey-common.sh"`. Copy `bench/backends/valkey-unsupported.sh`. |
| `docs/options/<option>.md` | This template. |
| `results/options/<option>/` | Conformance and smoke bench output. |
| Optional: module source, Lua/WASM sources, `deps/LOCK.<option>` | Anything the layout loads into Valkey. Build it from `bench/backends/<option>.sh` or a `deps/build-<option>.sh`. |

Do not edit `bench/run.sh`, `bench/lib.sh`, `bench/driver/`, or the workload set on an option branch: `bench/run-matrix.sh` takes only the branch's binary and its `bench/backends/<option>.sh` and runs main's harness. A harness bug goes to main (say so in the report).

Commands an option stage runs (its port block in `XV_PORT_BASE`, e.g. pathhash 20200):

```bash
cargo build --release -p valkey-extenddb                       # -> target/release/valkey-extenddb
XV_PORT_BASE=20200 bench/conformance.sh --backend <option> --out results/options/<option>/conformance
XV_PORT_BASE=20200 bench/run.sh --backend <option> --profile smoke --out results/options/<option>/smoke
```

---

## 1. Summary

Five sentences at most: the layout in one sentence, what works, what does not, the headline conformance and smoke numbers beside the baselines, and the verdict for this option (recommend / viable with conditions / reject).

## 2. Design

The key layout with **concrete examples**: for a table with `pk` (S) and `sk` (N), one GSI and streams on, show the exact Valkey keys, types and values after `PutItem {pk: "u#1", sk: 42, a: "x"}`, as `valkey-cli` output from a running server. Use `keys.rs` (`KeyCodec`, `encode_s/n/b`, `tuple`) or say why not.

Cover: where items live; how the sort-key order is kept (and how `ScanIndexForward=false` and `BETWEEN` work); GSI and LSI maintenance; stream records; TTL; idempotency tokens; table metadata (SQLite catalog or Valkey); what code runs inside Valkey (Functions, module, WASM, none) and how it is versioned and loaded.

## 3. Operation mapping

One row per method of `TableEngine` (8) and `DataEngine` (11), `extenddb@2ef5613:crates/storage/src/lib.rs:224-532`, plus each other trait the option replaces (`MetadataEngine`, `StreamEngine`, `SnapshotEngine`, ...).

| Trait::method | Valkey commands (in order) | Round trips | Atomic unit | Notes |
|---|---|---|---|---|
| DataEngine::put_item | e.g. `FCALL xv_put 1 <key> ...` | 1 | one key / one slot | condition evaluated where |

Round trips are client-to-Valkey round trips for the common case; give the worst case where it differs (retries, pagination, WATCH aborts).

## 4. API compatibility matrix

| DynamoDB operation or feature | Status | Conformance evidence |
|---|---|---|
| PutItem / GetItem / UpdateItem / DeleteItem | Supported / Partial / Unsupported / Not tested | test files or counts |
| Condition and update expressions | | |
| Query (forward, reverse, BETWEEN, begins_with, Limit, pagination) | | |
| Scan (Limit, parallel Segment/TotalSegments) | | |
| GSI, LSI (create with table, UpdateTable add/remove, backfill) | | |
| BatchGetItem / BatchWriteItem | | |
| TransactGetItems / TransactWriteItems (ClientRequestToken) | | |
| Streams (DescribeStream, GetShardIterator, GetRecords) | | |
| TTL | | |
| PartiQL | | |
| Backups (CreateBackup, Restore), PITR, export/import | | |
| Tags, describe limits, table classes | | |

Then the counts, from `bench/conformance.sh` output, beside the baselines committed on main:

| Suite | PostgreSQL | SQLite | <option> |
|---|---|---|---|
| paritysuite (pass / fail / skip of 1,920) | `results/baseline/conformance/postgres/summary.json` | `results/baseline/conformance/sqlite/summary.json` | |
| `run-tests --pytest` (pass / fail / skip / error) | | | |
| `run-tests --comprehensive` | | | |
| `run-tests --rust-integration` | | | |
| `run-tests --external` | | | |

Explain every failure class the option adds over SQLite (the option's catalog is SQLite, so SQLite is the fair floor).

## 5. RFC-0003 rubric

Copy every row of `docs/01-requirements.md` (1.1 to 10.3, MC-1 to MC-14, R2-1 to R2-3) using its "Per-option scoring template". Standalone and cluster scored separately. End with the totals line.

## 6. Standalone vs cluster mode

What changes in cluster mode: hashtag scheme and what shares a slot; which operations become Partial or Unsupported (multi-item transactions, cross-partition atomicity, GSI maintenance, streams); slot migration (TRYAGAIN, ASK) during multi-key operations; failover behavior. Say whether cluster mode was run (it should be, at least a 3-primary local cluster in the option's port block) and paste what was observed.

## 7. Durability and consistency

When success is returned relative to the AOF fsync (`appendfsync everysec` vs `always`), whether `WAITAOF`/`WAIT` gates the reply, what an acknowledged write survives (process crash, host crash, failover), ConsistentRead (primary only), read-your-writes across ExtendDB instances, and the No Caching rule (manual 12). Back each claim with a citation or a test (kill -9 the server mid-load and count lost acknowledged writes, if you can).

## 8. Performance

Smoke numbers from `bench/run.sh --profile smoke` now, in the table `bench/summarize.sh` prints, next to the baseline smoke or full numbers. Matrix numbers are filled by stage bench-matrix later: leave a "Matrix (bench-matrix stage)" subsection with "pending". Say what bounded each knee (server CPU, Valkey main thread, round trips, client).

## 9. Memory footprint

`used_memory` delta per item from `setup.json` (`storage_bytes_per_kv_item`) for the 1 KB kv items, and per range item if measured, beside PostgreSQL and SQLite on-disk bytes. Explain the overhead (key encoding, per-key object overhead, index entries, stream entries) and what a 10M-item table costs in RAM.

## 10. Operational requirements

Valkey version (minimum, and what in unstable it needs), modules and their versions, Functions/scripts to load, config the layout requires (`maxmemory-policy noeviction`, `appendonly`, ...), ACL commands and keys it needs, and availability on managed services (Amazon ElastiCache for Valkey, MemoryDB, others): can each run it today, yes or no and why (module support, Functions support, version).

## 11. Risks and open questions

Ranked, each labeled blocker / major / minor, each with what would resolve it.

## 12. Roadmap dependencies

Two lists, each item with an owner side and a concrete ask:

- ExtendDB side: trait or API changes (`extenddb@2ef5613:path:line`), with a patch under `patches/` if one was carried.
- Valkey side: missing primitives or fixes (`valkey@6c11c7f:path:line`), and whether an upstream issue exists.
