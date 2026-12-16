# Option: rust-module (custom Valkey module in Rust)

Branch `option/rust-module`. Pinned: ExtendDB `extenddb@2ef5613`, Valkey `valkey@6c11c7f` (`deps/LOCK`), valkeymodule-rs `valkeymodule-rs@15ddf46` (`deps/LOCK.rust-module`). Results under `results/options/rust-module/`. Code: `crates/xv-ddb-module` (the module, `xvddb`), `crates/xv-ddb-proto` (wire format and the module's ordered map), `crates/valkey-extenddb-storage/src/layouts/rust_module/` (the layout). Line numbers below are at this branch's head.

## 1. Summary

Each DynamoDB partition is one Valkey key of a native module type holding an ordered map from encoded sort key to the encoded item (plus one map per LSI); every DataEngine call is one `DDB.*` command, and the module evaluates conditions and update expressions with `extenddb-core` itself, linked into the 1.8 MB cdylib. Built and measured: every TableEngine and DataEngine method, GSI and LSI maintained in the write command, TransactWriteItems / TransactGetItems as one command, Streams (record appended in the same command as the write), TTL, backups and restore, replication, RDB, AOF rewrite and slot migration of the type. Not built: vector search; in cluster mode GSIs, Streams, backups and multi-slot transactions return explicit errors. Paritysuite 1611 pass / 244 fail / 65 skip, beside SQLite 1662 / 251 / 7 and PostgreSQL 1611 / 244 / 65, with no failure SQLite does not also have (the 58 extra skips are vector search); comprehensive 668 / 0 / 0 and rust-integration 570 / 0 / 0 as on both baselines; pytest 5658 passed, 1 failed, 13 errors, all a test-harness catalog lookup or the TTL metric this layout cannot record; every op shape measured is 1 round trip, all 9 smoke workloads pass at PostgreSQL's knee in both durability modes, 1,581 bytes of `used_memory` per 1 KB item. Verdict: **viable with conditions**: the best semantics and round-trip count of any Valkey layout, but it runs only where custom modules can be loaded (not ElastiCache or MemoryDB today), a module bug is a server crash, and the module must be versioned with ExtendDB.

## 2. Design

### Keys, from a running server

`tests/stress/rust-module/design_example.sh` creates table `demo` (`pk` S HASH, `sk` N RANGE, GSI `by_a` on `a`, stream `NEW_AND_OLD_IMAGES`), puts `{pk: "u#1", sk: 42, a: "x"}`, then lists every key. Output, `results/options/rust-module/design-example.txt`:

```
127.0.0.1:20461> --scan
xv:s:{shardId-ea512d8e-d254-4fd2-b73d-3c1fcb512f74-1795154530325402}
xv:d:{__streams}
xv:p:{ea512d8e-d254-4fd2-b73d-3c1fcb512f74:7dd4900b54042ce8}:u#1
xv:p:{ea512d8e-d254-4fd2-b73d-3c1fcb512f74.3afdb00e-8616-49a0-ad26-10669cad6220:be5ffa197ecee51f}:x
xv:d:{ea512d8e-d254-4fd2-b73d-3c1fcb512f74}
xv:d:{ea512d8e-d254-4fd2-b73d-3c1fcb512f74.3afdb00e-8616-49a0-ad26-10669cad6220}

key  b'xv:p:{ea512d8e-d254-4fd2-b73d-3c1fcb512f74:7dd4900b54042ce8}:u#1\x00\x00'
     TYPE xvddbpart   MEMORY USAGE 226   DDB.INFO ['partition', 1, 0, 56]
key  b'xv:p:{ea512d8e-...-aa14c3b11bae.3afdb00e-...:be5ffa197ecee51f}:x\x00\x00'
     TYPE xvddbpart   MEMORY USAGE 269   DDB.INFO ['partition', 1, 0, 56]
key  b'xv:s:{shardId-ea512d8e-...-1795154530325402}'
     TYPE xvddbpart   MEMORY USAGE 720   DDB.INFO ['stream-log', 1, 1795154551069000]
```

| Key | What | Value |
|---|---|---|
| `xv:p:{<table_id>:<fnv64(enc pk)>}:<enc pk>` | Base partition. `KeyCodec::partition_key("p", ...)` (`crates/valkey-extenddb-storage/src/keys.rs:250`), so the hash tag is the partition. | `Part { items: Entries, lsi: BTreeMap<lsi name, Entries> }` (`crates/xv-ddb-module/src/lib.rs:39-42`). `items`: `enc(sk tuple)` -> encoded item. |
| `xv:p:{<table_id>.<index_id>:<fnv64(enc gsi pk)>}:<enc gsi pk>` | GSI partition: a GSI is its own "space" of the same type. | `items`: `enc(gsi sk) enc(base pk) enc(base sk)` -> projected item. |
| `xv:d:{<space>}` | Scan directory of a space. | Sorted set of `fnv64(enc pk)` (8 bytes, big-endian) `enc pk`, one per non-empty partition. |
| `xv:s:{<shard id>}` | One stream shard's records. | `Log { last, recs: seq -> (created ms, record JSON) }`. |
| `xv:d:{__streams}` | Registry of shard logs, for retention. | Directory of log key names. |
| `xv:tok:{<account>}:<account>:<token>` | ClientRequestToken. | String = request fingerprint, PTTL 600,000 ms. |

Encodings are `keys.rs` unchanged: `encode_s/n/b`, `tuple`, `begins_with_prefix` (`xv-ddb-proto` includes the file by path, `crates/xv-ddb-proto/src/lib.rs:23-25`, so the module and the layout encode identically). Items are a tag/length/value binary form (`crates/xv-ddb-proto/src/lib.rs:141-243`), not JSON; the module stores the bytes the layout sent and GetItem returns them.

### Order, ranges, direction

`Entries` (`crates/xv-ddb-proto/src/entries.rs`) is an ordered map: an exactly sized sorted `Vec` up to 64 entries, a `BTreeMap` beyond. Order is byte order of the order-preserving encodings, so S is UTF-8 byte order, N numeric, B unsigned bytes. The layout turns the key condition into byte bounds (`query_bounds`, `crates/valkey-extenddb-storage/src/layouts/rust_module/mod.rs:422`): equalities on a prefix of the RANGE attributes become a prefix, then `<`, `<=`, `>`, `>=`, `BETWEEN`, `begins_with` become `[lo, hi)` using `prefix_successor`; prefix-freeness makes the bounds exact even with index entry suffixes. `DDB.QUERY` (`crates/xv-ddb-module/src/lib.rs:929`) iterates the range forward or `.rev()` for `ScanIndexForward=false`, starts after `ExclusiveStartKey`'s entry key, reads `limit` and reports whether one more exists, so `LastEvaluatedKey` is present iff more items exist, like storage-sqlite's `finalize` (`extenddb@2ef5613:crates/storage-sqlite/src/data/query_scan.rs:543-562`).

The first version used `BTreeMap` for every partition. Smoke measured 2,173 bytes per 1 KB item; a B-tree leaf allocates 11 slots (about 640 bytes in jemalloc's size classes) even for one entry. The Vec form brought it to 1,573 (section 9). `entries_match_btreemap` checks `Entries` against `BTreeMap` for get/insert/remove and every bound shape in both directions across the switch (`cargo test -p xv-ddb-proto`, 15 passed).

### Scan and parallel scan

Directory order is hash order, so segment `s` of `n` is one contiguous hash range (`segment_bounds`, `crates/xv-ddb-proto/src/lib.rs:645`), and `scan_key_in_segment` is a pure function of the key. Standalone: `DDB.SCAN` walks the directory and each partition inside one command (`crates/xv-ddb-module/src/lib.rs:961`). Cluster: the directory is in its own slot, so the layout reads runs of members with `DDB.DIRRANGE` and queries each partition (`scan_cluster`, `mod.rs:1187`).

### Indexes

Every write carries the table's schema (key attributes, attribute definitions, every GSI and LSI with its projection) in its payload (`put_schema`, `crates/xv-ddb-proto/src/lib.rs:566`). `maintain_indexes` (`crates/xv-ddb-module/src/lib.rs:397`) removes the old image's entry and inserts the new image's projected entry, LSIs inside the base partition, GSIs in their own partitions, in the same command. GSIs are therefore synchronous, unlike storage-sqlite's and storage-postgres's async queue (`index_propagation_delay_ms` 10 by default, core report). UpdateTable adding a GSI backfills in one `DDB.BACKFILL` command after the catalog creates the index; the same command records the GSI in a per-table registry (`xv:x:{<table_id>}`), and every write merges the registry into the schema it was sent (`merge_registry`). The registry exists because the first full pytest run failed `test_gsi_online_backfill.py::test_gsi_added_under_concurrent_writes_matches_table` ("2 items indexed more than once"): a write that read its key info before the GSI existed and ran after the backfill changed `g` without removing the old entry. With the registry both cases pass (`results/options/rust-module/conformance-gsi-online`). Dropping a GSI removes it from the registry (`DDB.IDXDEL`).

### Streams

Shards stay in the SQLite catalog (DescribeStream, ListStreams, shard validation and assignment forward to storage-sqlite). Records live in Valkey: a write with a `StreamCapture` carries the shard's log key, view type, region, user identity, an event id and a timestamp generated by the layout (`stream_section`, `mod.rs:243`); the module builds the `StreamRecord` with `extenddb-core`'s type and appends it in the same command, after the condition passed and only if the write happened (`append_record`, `lib.rs:518`). Sequence numbers are `max(last + 1, created_ms * 1000)` per shard, 21 digits. GetRecords and LATEST read the log (`get_stream_records_valkey`, `mod.rs:1089`); a layout worker trims records older than 24 h every 5 minutes (`DDB.STRIM`).

### TTL

TTL settings stay in the catalog. storage-sqlite's TTL worker runs against the SQLite engine, not this one, so the layout runs its own (`ttl_sweep`, `mod.rs:1268`): every 60 s (`XV_RM_TTL_SWEEP_SECS`) it scans each TTL table and deletes expired items through `DataEngine::delete_item` with `attribute_exists(#ttl) AND #ttl <= :now` and the TTL service identity, the same condition and identity as `extenddb@2ef5613:crates/storage-sqlite/src/workers.rs:195-340`. A full scan per sweep; **proposed**: an expiry index kept by the write command.

### Idempotency tokens

Checked and stored inside `DDB.TXN` with the writes (`lib.rs:758`): same fingerprint replays, different fingerprint is a mismatch, PTTL 10 minutes. `cleanup_expired_idempotency_tokens` returns 0 (Valkey expires them).

### Table metadata

SQLite catalog, as on main. The layout wraps TableEngine to delete a table's Valkey data after DeleteTable (`DDB.DROPSPACE`, or per-partition `DEL` in cluster mode) and to refuse what it does not build (`create_table_checked`, `mod.rs:838`). No Valkey-side copy of metadata: every write sends the schema it got from the engine's `TableKeyInfo`.

### Backups and restore

Backups reuse storage-sqlite's catalog, job claims, file format and progress tracking. Snapshot: SQLite's `open_table_snapshot` supplies description and info, and the items are every item of the table read in one `DDB.SCAN` command (one point in time; the server is blocked for the scan) (`open_table_snapshot_valkey`, `mod.rs:995`). Restore: `bulk_load` lands items in SQLite's restore target (its fencing and counts stay authoritative); `finish_restore` copies them into Valkey before SQLite flips the table ACTIVE (`mod.rs:1011`). The SQLite copy stays in the catalog file (**proposed**: drop it).

### What runs inside Valkey

`libxv_ddb_module.so`: valkeymodule-rs, `extenddb-core` (expression parser types, condition evaluator, update evaluator, validation, `StreamRecord` serde), serde_json, `xv-ddb-proto`; 87 crates in `cargo tree`, no non-libc shared library (`ldd`: libgcc_s, librt, libpthread, libm, libdl, libc). It builds into a cdylib with no change to `extenddb-core`: the crate is sync and has no async runtime. The allocator is ValkeyAlloc, so module memory is in `used_memory`. Loaded with `loadmodule` from `bench/backends/rust-module.sh`; module type `xvddbpart`, encoding version 1. The layout refuses to start if `MODULE LIST` lacks `xvddb` (`build`, `mod.rs:47`).

Commands (`lib.rs:1282`): `DDB.WRITE` (Put/Delete/Update/ConditionCheck), `DDB.TXN`, `DDB.GET`, `DDB.MGET`, `DDB.QUERY`, `DDB.SCAN`, `DDB.DIRRANGE`, `DDB.DIR`, `DDB.BACKFILL`, `DDB.DROPSPACE`, `DDB.SREAD`, `DDB.SLAST`, `DDB.SAPPEND`, `DDB.STRIM`, `DDB.LOADRAW` (AOF rewrite form), `DDB.INFO`. Every command declares its keys (`firstkey 1`, `lastkey 1` or `-2`), then one binary payload.

Replication and AOF: writes call `ValkeyModule_ReplicateVerbatim` (`valkey@6c11c7f:src/module.c:3886`) only when they wrote. That is exact because every command is deterministic given its arguments: event ids and timestamps come from the client, and condition evaluation is pure.

## 3. Operation mapping

Round trips measured by diffing `INFO commandstats` over 500 ops per shape (`tests/stress/rust-module/roundtrips.py`, `results/options/rust-module/roundtrips.md`):

| Operation | Valkey commands per op (= round trips) | Valkey usec per op |
|---|---|---|
| PutItem 1 KB | 1.00 | 13.0 |
| GetItem (consistent) | 1.00 | 1.5 |
| PutItem attribute_not_exists (CCF) | 1.00 | 6.2 |
| UpdateItem SET + ADD | 1.00 | 14.5 |
| DeleteItem | 1.00 | 9.2 |
| Query 25 of 100 (one page) | 1.00 | 4.2 |
| PutItem with GSI | 1.00 | 13.5 |
| PutItem with stream | 1.00 | 22.6 |
| TransactWriteItems 4 Updates | 1.00 | 37.2 |
| TransactGetItems 4 | 1.00 | 3.2 |

| Trait::method | Valkey commands (in order) | Round trips | Atomic unit | Notes |
|---|---|---|---|---|
| TableEngine::create_table | SQLite catalog | 0 | SQLite | Refuses vector indexes; in cluster also GSIs and streams. |
| TableEngine::delete_table | SQLite, then `DDB.DROPSPACE` per space | 1 per space (cluster: 1 + 1 per partition) | per space | Blocking O(items) standalone. |
| TableEngine::describe_table | SQLite | 0 | | `ItemCount`/`TableSizeBytes` come from SQLite's stats pass, which sees no items (0). |
| TableEngine::list_tables | SQLite | 0 | | |
| TableEngine::update_table | SQLite, then `DDB.BACKFILL` per added GSI, or `DDB.IDXDEL` and `DDB.DROPSPACE` per removed GSI | 0-2 | one command per index | Writes with stale key info still maintain an added GSI (registry). |
| TableEngine::table_key_info | SQLite | 0 | | |
| TableEngine::index_info | SQLite | 0 | | |
| TableEngine::index_info_by_table_id | SQLite | 0 | | |
| DataEngine::put_item | `DDB.WRITE` | 1 (cluster, new partition: 2, `DDB.DIR ADD`) | partition + its GSI partitions + stream log (standalone) | Condition evaluated in the module. |
| DataEngine::get_item | `DDB.GET` | 1 | | |
| DataEngine::delete_item | `DDB.WRITE` | 1 (cluster, emptied partition: 2) | as put | |
| DataEngine::update_item | `DDB.WRITE` | 1 | as put | Update actions, size and index-key validation in the module. |
| DataEngine::query | `DDB.QUERY` | 1 per page | one key | |
| DataEngine::scan | `DDB.SCAN` | 1 per page (cluster: 1 + 1 per partition) | standalone: the page | |
| DataEngine::scan_key_in_segment | none | 0 | | Hash of the encoded partition key. |
| DataEngine::transact_get_items | `DDB.MGET` | 1 | all keys, one command | Cluster: one slot only, else Unsupported. |
| DataEngine::transact_write_items | `DDB.TXN` | 1 (cluster: + 1 `DDB.DIR` per new partition) | all items, indexes, stream records, token | Cluster: one slot only. |
| DataEngine::cleanup_expired_idempotency_tokens | none | 0 | | Valkey TTL. |
| StreamEngine::get_stream_records | SQLite `validate_shard`, `DDB.SREAD` | 1 | | |
| StreamEngine::latest_sequence_number | `DDB.SLAST` | 1 | | |
| StreamEngine::write_stream_record | `DDB.SAPPEND` | 1 | | Not on the data path (records come from the write commands). |
| StreamEngine::cleanup_expired_stream_records | `DDB.STRIM` | 1 | | |
| StreamEngine (others) | SQLite | 0 | | Shards, describe, list, assign. |
| MetadataEngine | SQLite | 0 | | TTL settings, tags. |
| SnapshotEngine::open_table_snapshot | SQLite, `DDB.SCAN` (whole table) | 1 | one command | |
| RestoreEngine::finish_restore | SQLite scan, pipelined `DDB.WRITE`, SQLite | 1 pipeline per 1,000 items | per item | |
| RestoreEngine (others) | SQLite | 0 | | |

## 4. API compatibility matrix

| DynamoDB operation or feature | Status | Conformance evidence |
|---|---|---|
| PutItem / GetItem / UpdateItem / DeleteItem | Supported | paritysuite: no failure outside SQLite's set; `functional.txt` |
| Condition and update expressions | Supported (`extenddb-core` in the module) | paritysuite tier1-3 condition/update files: same failures as SQLite |
| Query (forward, reverse, BETWEEN, begins_with, Limit, pagination) | Supported | `functional.txt`, stress 6 |
| Scan (Limit, parallel Segment/TotalSegments) | Supported | `functional.txt` (segments partition the table), `cluster.txt` |
| GSI, LSI (create with table, UpdateTable add/remove, backfill) | Supported standalone; GSI Unsupported in cluster | paritysuite `tier2/updateTable/gsi.test.ts` passes; stress 5 |
| BatchGetItem / BatchWriteItem | Supported (engine calls the single-item methods) | `functional.txt` |
| TransactGetItems / TransactWriteItems (ClientRequestToken) | Supported standalone; one slot in cluster | `functional.txt`, stress 4, `cluster.txt` |
| Streams (DescribeStream, GetShardIterator, GetRecords) | Supported standalone; Unsupported in cluster | paritysuite `tier2/streams/basic.test.ts` (18) passes; stress 7 |
| TTL | Supported (sweep worker) | `functional.txt` (TTL sweep) |
| PartiQL | Supported (engine translates to the DataEngine) | paritysuite: same as SQLite |
| Backups (CreateBackup, Restore), PITR, export/import | Backups and restore supported standalone; PITR and export as SQLite | paritysuite `tier2/backups/onDemand.test.ts` passes |
| Tags, describe limits, table classes | Supported (catalog) | paritysuite |
| Vector search | Unsupported (refused at CreateTable/UpdateTable) | 58 paritysuite vector tests skip themselves |

Counts, `XV_PORT_BASE=20400 bench/conformance.sh --backend rust-module --out results/options/rust-module/conformance` (all four suites in one run, binary at `7da17c3`, 07:14 to 08:24 UTC), beside the baselines on main (`results/baseline/README.md`):

| Suite | PostgreSQL | SQLite | rust-module |
|---|---|---|---|
| paritysuite (pass / fail / skip of 1,920) | 1611 / 244 / 65 | 1662 / 251 / 7 | 1611 / 244 / 65 |
| `run-tests --pytest` (pass / fail / skip / error) | 5672 / 0 / 110 / 1 | 5752 / 0 / 31 / 0 | 5658 / 1 / 111 / 13 |
| `run-tests --comprehensive` | 668 / 0 / 0 | 668 / 0 / 0 | 668 / 0 / 0 |
| `run-tests --rust-integration` | 570 / 0 / 0 | 570 / 0 / 0 | 570 / 0 / 0 |
| `run-tests --external` | N/A | N/A | N/A (no `external-suites.toml`, as on main) |

Failure classes the option adds over SQLite (pytest; paritysuite, comprehensive and rust-integration add none):

- `test_table_operations.py::TestDeleteTable::test_delete_of_a_deleting_table_returns_its_description` (1 failure): test harness. The test opens the catalog itself through `config_value("storage.sqlite", "path")` (`extenddb@2ef5613:tests/test_table_operations.py:239`); this backend's config has `[storage.valkey] catalog_path`, so it asserts `the SQLite catalog must be a file the test can open: None`. Any `[storage.valkey]` layout hits it, not only this one.
- `test_metrics_accounts.py` (13 errors, one module fixture): `within 420s the metrics lacked a row the tests read`. The fixture waits for seven per-account rows, one of them `TimeToLiveDeletedItemCount` (`extenddb@2ef5613:tests/test_metrics_accounts.py:281`), which only storage-sqlite's TTL worker records (`metrics.record_ttl_deletion`, `extenddb@2ef5613:crates/storage-sqlite/src/workers.rs:292`). This layout's TTL worker has no `MetricsCollector` (it is not spawned through `ServerRuntimeHooks`, RFC-0003 10.1). The assertion text is truncated, so which row was missing is inferred, not printed.

Earlier full run (binary `155dc9a`, `results/options/rust-module/conformance-first-run`): pytest 5656 / 3 / 111 / 13; the 2 extra failures were `test_gsi_online_backfill.py::test_gsi_added_under_concurrent_writes_matches_table` (both parameters), a real bug fixed by the GSI registry (section 2).

`tools/parity-diff.py results/baseline/conformance/sqlite/parity.json results/options/rust-module/conformance/parity.json` gives the paritysuite difference: 0 newly failing, 58 newly skipped (all vector search: `tier2/vectorSearch/*` and the vector error-message files), 0 passing here that fail on SQLite. The 7 fewer failures than SQLite are tests SQLite fails that skip here (5 `vectorSearch`, 2 vector error-message tests).

## 5. RFC-0003 rubric

Evidence files are under `results/options/rust-module/`; `mod.rs` is `crates/valkey-extenddb-storage/src/layouts/rust_module/mod.rs`, `lib.rs` is `crates/xv-ddb-module/src/lib.rs`.

| # | Standalone | Cluster | Evidence | Notes |
|---|---|---|---|---|
| 1.1 | Met | Met | `KeyCodec` and the S/N/B encodings from main (`crates/valkey-extenddb-storage/src/keys.rs:194-264`, 7 property tests in `results/core/crate-tests.txt`), shared by module and layout through `crates/xv-ddb-proto/src/lib.rs:23-25`. Paritysuite key tests: no failure outside SQLite's set. | Identity is `table_id` plus the encoded key; the hash only picks the slot. |
| 1.2 | Met | Met | Composite keys are `tuple` of prefix-free parts (`keys.rs:204`); index entry keys append prefix-free base keys (`lib.rs:397-470`). | The hash tag is `{<table_id>:<hex fnv64>}`, written before any user byte, so braces in user data never change routing. |
| 1.3 | Met | Met | N stays a decimal string in the item; comparisons and arithmetic are `extenddb-core`'s BigDecimal code running in the module; key encoding rejects more than 38 digits or out-of-range exponents (`keys.rs:105-165`). | |
| 1.4 | Met | Met | `encode_b` is unsigned byte order; `Entries` compares bytes (`crates/xv-ddb-proto/src/entries.rs`); `begins_with` is a byte prefix range (`query_bounds`, `mod.rs:422`). | |
| 2.1 | Met | Not met | GSI entry key = `enc(gsi sk) enc(base pk) enc(base sk)` in the GSI's partition (`lib.rs:397-470`). | Cluster: GSIs refused (`mod.rs:838`). |
| 2.2 | Met | Not met | The write decodes the old image whenever the table has an index (`plan`, `lib.rs:630`) and removes its entry before inserting the new one. Stress 5: old value never visible, new visible on the first query, 100 trials (`stress.txt`). | |
| 2.3 | Met | Not met | Items without every index key are skipped (`has_keys`); wrong types: `validate_index_keys` before PutItem (`mod.rs`), `validate_index_key_types_after_update` in the module after UpdateItem. Paritysuite `transactWriteIndexKeys`, `transactIndexKeys`: pass. | |
| 2.4 | Partial | Not met | `DDB.BACKFILL` builds the index in one command after the catalog's UpdateTable returns (`update_table_checked`, `mod.rs:857`). Paritysuite `tier2/updateTable/gsi.test.ts` passes. | The SQLite catalog flips the GSI ACTIVE before the backfill command runs, so for that window a Query on the new GSI sees it partial. Fix: run the backfill inside the catalog's CREATING phase (needs an ExtendDB hook). |
| 2.5 | Met | Not met | `DDB.TXN` applies every op, its index changes and stream records in one command (`ddb_txn`, `lib.rs:758`). | |
| 2.6 | Met | Not met | LEK carries index keys plus base keys (`Target::lek`); `ExclusiveStartKey` becomes the entry key and the key condition's bounds still apply (`range_page`). Paritysuite index pagination files: same as SQLite. | |
| 2.7 | Met | Met | The engine rejects ConsistentRead on a GSI; the layout claims nothing. GSIs are in fact synchronous here. | |
| 3.1 | Met | Partial | One `DDB.TXN`: conditions for all ops first, then writes, indexes, stream records, token (`lib.rs:758-826`). Functional "twi cancel is all-or-nothing" (`functional.txt`). | Cluster: only when every item hashes to one slot; otherwise CROSSSLOT, surfaced as `ValidationException: ... not supported` (`cluster.txt`). |
| 3.2 | Met | Not met | Records appended by `apply` inside the same command (`lib.rs:690`). Functional: TWI with 2 Puts gives 2 INSERT records (`functional.txt`). | Cluster: streams refused. |
| 3.3 | Met | Partial | Token checked and written in the `DDB.TXN` command, PTTL 600 s (`lib.rs:773-778`, `817-823`). Functional: replay and mismatch (`functional.txt`). | Cluster: token in the first item's slot; a replay with a different first item is not caught as a mismatch. |
| 3.4 | Met | Met | Per-op reasons in input order with the old item for ALL_OLD; key faults use `CancellationReason::resolve_key_faults` like storage-sqlite (`twi_key_checks`, `mod.rs:312`). Paritysuite `transactWrite*`, `transactGetItems`: no failure outside SQLite's set. | |
| 3.5 | Met | Partial | `DDB.MGET` reads every item in one command (`lib.rs:842`). | Cluster: one slot only. |
| 4.1 | Met | Met | No optimistic concurrency anywhere; every write is one command. Stress 1: 20 trials of two concurrent PutItems, both succeed. | |
| 4.2 | Met | Met | Condition evaluated in the command. Stress 2: 50 trials, exactly one winner and one CCF each. | |
| 4.3 | Met | Met | Commands serialize on the main thread, so no transaction ever conflicts. Stress 4: 200 races TWI vs PutItem, `{'txn:ok': 200, 'put:ok': 200}`, no 500. | DynamoDB itself would return TransactionConflict sometimes; never conflicting is allowed. |
| 4.4 | Met | Met | Stress 3: 64 clients x 50 `ADD n :one` = 3,200, read 3,200, 0 errors. | |
| 4.5 | Met | Met | Reads go to the primary (`client.rs:9`). | |
| 5.1 | Met | Not met | Record appended in the write command iff the write happened (`append_record`, `lib.rs:518`); a failed condition writes no record (functional). | |
| 5.2 | Met | Not met | Per-shard `last` is monotonic (`lib.rs:539`). Stress 7: 32 concurrent writers, 640 records, every key's records in sequence order. | |
| 5.3 | Met | Not met | Shard ids from the catalog include the table id; one log per shard; GetRecords checks the ARN's shard with storage-sqlite's `validate_shard` and answers "Stream does not exist" for a foreign shard, as storage-sqlite does (`get_stream_records_valkey`, `mod.rs`). `test_stream_shard_ownership.py` passes in `conformance-rerun/comprehensive.log`. | The first full run (before the wording fix) failed it on the message only. |
| 5.4 | Met | Not met | Images by view type in `append_record`; functional MODIFY old and new images; paritysuite `tier2/streams/basic.test.ts` (18) pass. | |
| 5.5 | Partial | Not met | `DDB.STRIM` every 5 minutes drops records older than 24 h (`workers::spawn`, `mod.rs`). | A record can stay readable up to 5 minutes past 24 h. |
| 5.6 | Met | Not met | Shards are storage-sqlite's (stable across restart and redundant UpdateTable); DescribeStream takes a closed shard's ending sequence number from its log (`describe_stream_valkey`, `mod.rs`), since storage-sqlite's own record table is empty. `test_stream_disable.py` passes in `conformance-rerun/comprehensive.log`. | |
| 6.1 | Met | Met | The module calls `extenddb_core::expression::evaluate_condition` and `apply_update_validated` (`plan`, `lib.rs:630-688`), the same functions as storage-sqlite. | |
| 6.2 | Partial | Partial | No dead code paths (`cargo build` warns on none). | `fwd.rs` carries a file-level `allow(unused_imports, unused_variables)` like main's generated `delegate.rs`. |
| 6.3 | Met | Met | This document; unbuilt pieces are marked proposed. | |
| 7.1 | Met | Met | `limit` is the number of entries the module reads (`range_page`); the engine filters afterwards. | |
| 7.2 | Met | Met | `more` is "one more entry exists" (`range_page`, `ddb_scan`); LEK only then. | |
| 7.3 | Met | Met | Segments are contiguous hash ranges of the directory (`segment_bounds`, unit test `segments_cover`). Functional: 4 segments partition 61 items exactly; cluster: 3 segments give all 300. | |
| 7.4 | Met | Met | Order-preserving encodings plus byte order; functional query order over negative and positive N, reverse pagination. | |
| 8.1 | Met | Met | Item keys by `table_id` (UUID per table); tokens keyed by account; stream logs by shard id (table-scoped). | |
| 8.2 | Met | Met | A recreated table gets a new `table_id`; DeleteTable drops the old space (`drop_space`, `mod.rs:931`; cluster: 0 keys left in `cluster.txt`). | |
| 9.1 | Met | Partial | Unbuilt features fail with explicit errors (R2-1). | Cluster: a crash between a write and its `DDB.DIR ADD` hides the new partition from Scan (not from Get or Query) until it is written again. |
| 9.2 | Met | Met | `map_err` (`mod.rs:96`): module validation -> `Validation`, CROSSSLOT/unsupported -> `Unsupported` (a ValidationException), I/O -> `Transient`, rest `Internal`. | |
| 10.1 | Not met | Not met | TTL sweep and stream trim are tokio tasks spawned by the layout (`workers::spawn`). | main's composition keeps SQLite's `runtime_hooks` whole; see section 12. |
| 10.2 | Met | Met | No cache. | |
| 10.3 | Met | Met | Shards and UpdateTable live in storage-sqlite. | |
| MC-1 | Met | Met | No in-process state; the schema rides on every write from the engine's `TableKeyInfo`. | |
| MC-2 | Met | Not met | As 5.2. | |
| MC-3 | Met | Met | Catalog is storage-sqlite's. | |
| MC-4 | Met | Partial | As 3.1 and 3.5. | Cluster: one slot. |
| MC-5 | Met | Not met | As 5.1. | |
| MC-6 | Met | Met | As 6.1, inside the command that writes. | |
| MC-7 | Met | Met | No locks; commands serialize. | |
| MC-8 | Met | Met | A ConditionCheck or Delete on a missing item and the rest of the transaction are one command. | |
| MC-9 | Met | Met | Codec covers S, N, B, SS, NS, BS, L, M, BOOL, NULL (`item_round_trip` test). | |
| MC-10 | Met | Met | TTL deletes go through `DataEngine::delete_item` with the TTL condition and identity (`ttl_sweep`). Functional "TTL sweep". | |
| MC-11 | Met | Met | Catalog unchanged. | |
| MC-12 | Met | Met | Catalog unchanged. | |
| MC-13 | Met | Met | Catalog unchanged. | |
| MC-14 | Partial | Not met | Snapshot items read in one `DDB.SCAN` (one instant); the definition comes from SQLite's snapshot opened just before. Paritysuite `tier2/backups/onDemand.test.ts`, rust-integration `backup_restore`, `restore_active_completeness` (see section 4). | The definition and the items are two reads, not one instant: a write between them is not covered. Cluster: refused. |
| R2-1 | Met | Met | Vector indexes refused; cluster GSI, Streams, backups, cross-slot transactions refused with "is not supported by the Valkey layout 'rust-module'" (`cluster.txt`). | |
| R2-2 | Partial | Not met | Section 4 counts: paritysuite has no failure outside SQLite's set, comprehensive and rust-integration 100%, pytest 1 failure + 13 errors (harness, metrics). | Cluster: the suites were not run against a cluster. |
| R2-3 | Partial | Partial | Compatibility matrix in this document (section 4). | Not in a crate README. |

Totals. Standalone: Met 51, Partial 6, Not met 1, N/A 0. Cluster: Met 33, Partial 7, Not met 18, N/A 0.
High-risk rows not Met: 2.5 (standalone Met, cluster Not met), 3.1 (standalone Met, cluster Partial), 3.5 (standalone Met, cluster Partial), 5.1 (standalone Met, cluster Not met), MC-4 (standalone Met, cluster Partial), MC-14 (standalone Partial, cluster Not met).

## 6. Standalone vs cluster mode

Hash tags: everything of one partition (items, its LSIs) shares the slot of `{<table_id>:<fnv64(enc pk)>}`; a GSI partition has its own tag; a table's directory has `{<table_id>}`; a stream shard log `{<shard id>}`; a token `{<account>}` standalone, the first item's tag in cluster.

Measured on a local 3-primary cluster (ports 20490-20492, `tests/stress/rust-module/cluster.sh`, `results/options/rust-module/cluster.txt`):

```
PASS partitions spread over the 3 primaries: DBSIZE {20490: 12, 20491: 13, 20492: 6}
PASS conditional put is evaluated in the module (CCF)  ConditionalCheckFailedException: The conditional request failed
PASS query reverse BETWEEN on one partition  ['183', '153', '123', '93', '63', '33', '3']
PASS scan across slots (directory + one DDB.QUERY per partition): 300 items
PASS parallel scan segments: 300 items
PASS TransactWriteItems within one partition (one slot) commits
PASS TransactWriteItems across slots fails loudly  ValidationException: A multi-item operation across hash slots (cluster mode) is not supported by the Valkey layout 'rust-module'
PASS TransactGetItems across slots fails loudly  ValidationException: ...
PASS GSI in cluster mode fails loudly  ValidationException: A global secondary index in cluster mode is not supported ...
PASS Streams in cluster mode fail loudly  ValidationException: Streams in cluster mode is not supported ...
PASS slot 13030 migrated 20492->20490 (1 keys; MIGRATE serializes with the type's rdb_save) under load: 1831 acknowledged increments, counter 1831, client errors {}
PASS DeleteTable removes partitions and directory across nodes: 0 keys left, plus 1 ClientRequestToken keys with PTTL [597461] ms
```

| Operation | Cluster behaviour |
|---|---|
| Single-item read/write, conditional write, update, Query | Same as standalone: one key, one slot, one command. |
| Scan | Directory read (`DDB.DIRRANGE`) plus one command per partition. Not a snapshot (DynamoDB's Scan is not either). |
| Directory upkeep | Second command after a write that creates or empties a partition (`dir_upkeep`, `mod.rs:198`). A crash between the two hides the new partition from Scan until it is written again (**gap**). TransactWriteItems adds directory entries before the transaction (phantoms are harmless). |
| TransactWriteItems / TransactGetItems | Atomic when every item is in one slot (one partition, or partitions that collide); otherwise CROSSSLOT (`valkey@6c11c7f:src/cluster.c:1088-1107`), surfaced as an explicit error. Cross-shard atomicity would need a coordinator: two-phase writes with per-item intent records in each slot, or a single "transaction log" slot that every participant consults, either way extra round trips and a recovery path. **Proposed**, not built. |
| ClientRequestToken | Token key shares the first item's slot, so a replay whose first item differs is not detected as a mismatch (**gap**). |
| GSI | Cross-slot by construction; refused at CreateTable/UpdateTable. Would need async propagation (an outbox in the base slot drained by a worker), giving the same eventually consistent GSIs as storage-postgres. **Proposed**. |
| Streams | Shard log in another slot; refused. **Proposed**: per-slot logs with a merge on read. |
| TTL | Works (scan plus single-key deletes). |
| Backups, restore | Refused (one-command snapshot is standalone only). |
| DeleteTable | Per-partition `DEL` across nodes. |
| Slot migration | `MIGRATE` serializes the type through `rdb_save`/`rdb_load`; the test above migrated the slot of a partition receiving a stream of UpdateItem ADDs (1,831 acknowledged) and lost none; redis-rs followed the `ASK`/`MOVED` redirects (0 client errors). Multi-key commands during migration of one of their slots get `TRYAGAIN` from Valkey; the layout surfaces it as an internal error (not exercised). |
| Failover | Not tested. A replica promoted after an `appendfsync`-less acknowledgment can lose writes, as for every Valkey layout (section 7). |

## 7. Durability and consistency

When success is returned: the module command runs, `ReplicateVerbatim` propagates it to the AOF buffer, and `beforeSleep` calls `flushAppendOnlyFile` before `handleClientsWithPendingWrites` (`valkey@6c11c7f:src/server.c:2066,2086`). With `appendfsync always` the reply is sent after the fsync; with `everysec`, after the `write(2)` to the AOF and before the background fsync. Neither waits for replicas; the layout does not use `WAIT`/`WAITAOF` (**proposed**: an option to append `WAITAOF 1 0` for host-crash durability).

| Failure | everysec | always |
|---|---|---|
| valkey-server process crash (kill -9) | 0 acknowledged writes lost, measured | 0 lost, measured |
| Host crash | up to about 1 s of acknowledged writes | none |
| Failover to a replica | writes not yet replicated (async replication) | same: AOF fsync does not cover the replica |

kill -9 under 32 writers, restart from the AOF (`tests/stress/rust-module/durability.py`, `results/options/rust-module/durability-kill9.txt`, run at `6d442f1`; the write path has not changed since except the registry lookup):

```
appendfsync=everysec: 7448 acknowledged increments over 32 keys (4317 before kill -9 of pid 11650); lost acknowledged: 0 on 0 keys []
appendfsync=always: 6540 acknowledged increments over 32 keys (3747 before kill -9 of pid 12576); lost acknowledged: 0 on 0 keys []
```

Replica, RDB and AOF-rewrite round trips (`tests/stress/rust-module/replication.py`, `results/options/rust-module/replication.txt`; DUMP goes through the type's `rdb_save`, so equal bytes mean equal partitions):

```
primary: 204 keys {'xvddbpart': 124, 'string': 80}, 8003 entries in partition keys (items + GSI entries)
PASS replica converged after full sync + live writes: 204 keys, DUMP equal for every key
PASS RDB round trip: 204 keys, DUMP equal for every key
PASS AOF rewrite round trip: DUMP equal for every key
PASS base AOF is aof_rewrite output: 124 DDB.LOADRAW records for 124 module keys
MEMORY USAGE on a module key (mem_usage callback): 1211
```

ConsistentRead: every read goes to the primary (redis-rs default, `crates/valkey-extenddb-storage/src/client.rs:9`). Eventually consistent reads also go to the primary. Read-your-writes across ExtendDB instances: yes, no state in the instance. No Caching rule: the layout holds no database state; the schema is sent on every write from the engine's `TableKeyInfo`.

## 8. Performance

Smoke only (`bench/run.sh --backend rust-module --profile smoke`, 10k kv items, 10 range partitions, 10 s steps; server CPUs 12-15, loadgen 16-19 and 28-31, chosen as the idlest CPUs by sampling `/proc/stat`; the sibling stages and this stage's conformance run were loading the box, load average 10 to 19 in `summary.md`). The PostgreSQL columns are the full profile (100k kv items, 50k-item scan), so only the kv rows compare like for like. Fixed step = 25% of PostgreSQL's knee, knee step = PostgreSQL's knee. Raw: `results/options/rust-module/smoke/{everysec,always}/`.

| Workload | PG knee (full) | PG p50 / p99 at 50% (full) | everysec 25% step p50 / p99 | everysec at PG knee p50 / p99, pass | always 25% step p50 / p99 | always at PG knee p50 / p99, pass | CPU s / 1k ops (everysec, 25%; PG at 50%) |
|---|---|---|---|---|---|---|---|
| cond/put-contention | 6000.0 (< 6500.0) | 1.99 / 4.84 | 1.68 / 7.34 | 1.9 / 4.36, true | 2.57 / 8.62 | 5.49 / 12.3, true | 0.26 (0.62) |
| gsi/query | 400.0 (< 425.0) | 17.57 / 20.05 | 2.71 / 8.51 | 2.09 / 4.32, true | 5.34 / 10.98 | 19.23 / 68.8, true | 1.55 (6.94) |
| kv/getitem-1kb | 16000.0 (< 20000.0) | 1.76 / 2.96 | 1.46 / 2.68 | 1.98 / 9.06, true | 1.48 / 2.7 | 2.01 / 11.71, true | 0.19 (0.27) |
| kv/mixed-rw | 16000.0 (< 20000.0) | 1.81 / 4.98 | 1.7 / 4.24 | 2.4 / 14.12, true | 6.08 / 16.4 | 7.21 / 16.98, true | 0.2 (0.34) |
| kv/putitem-1kb | 7000.0 (< 7500.0) | 2.73 / 8.26 | 1.4 / 3.12 | 2.09 / 7.66, true | 6.11 / 10.25 | 7.4 / 19.44, true | 0.24 (0.55) |
| kv/updateitem-1kb | 4250.0 (< 4500.0) | 3.47 / 5.24 | 1.31 / 2.92 | 1.9 / 4.21, true | 6.42 / 10.4 | 6.51 / 13.58, true | 0.27 (0.76) |
| query/pk-range | 1600.0 (< 1800.0) | 4.12 / 5.67 | 3.26 / 4.88 | 10.72 / 42.08, true | 3.13 / 4.53 | 3.83 / 11.98, true | 1.64 (2.63) |
| scan/full | 9.5 (< 10.0) | 359.17 / 399.36 | 63.2 / 85.44 | 54.5 / 73.79, true | 52 / 63.46 | 56.93 / 83.46, true | 49.58 (354.03) |
| txn/twi-hotset | 1200.0 (< 1300.0) | 5.46 / 10.87 | 1.78 / 5.8 | 1.8 / 6.4, true | 7.37 / 36.22 | 8.27 / 25.86, true | 0.91 (4.31) |

Every workload passed at PostgreSQL's knee in both durability modes, so the smoke profile found no knee (it runs one knee step). What bounds it: every op is one Valkey command of 2 to 37 µs (section 3); at PostgreSQL's kv knees that is at most 7,000 x 10.6 µs = 7% of Valkey's main thread for PutItem and 16,000 x 1.9 µs = 3% for GetItem, so ExtendDB itself (HTTP/2, SigV4, JSON, the engine) is the bound and dominates `CPU s / 1k ops`. `appendfsync always` adds about 5 ms to every write's p50 (one fsync per event-loop batch) and leaves reads unchanged. Earlier smoke runs on CPUs 8-11 while a sibling stage was using them failed the knee step of kv/getitem, kv/mixed-rw, query/pk-range, gsi/query and txn in some runs and not others; those runs were discarded, not cherry-picked: CPU contention, not the layout, moved those numbers. The full profile on a quiet machine decides.

### Matrix (bench-matrix stage)

Pending.

## 9. Memory footprint

`used_memory` delta per 1 KB kv item, `setup.json` `storage_bytes_per_kv_item` (10,000 items): **1,581 bytes** (everysec run), 1,572 (always run), against PostgreSQL 1,216 and SQLite 1,429 bytes on disk. The first build (BTreeMap per partition) measured 2,173.

Where it goes for one hash-only item (value about 1,030 bytes encoded): the item buffer rounded to jemalloc's 1,280-byte class (about 250 bytes of internal fragmentation); one Valkey key (robj, embedded 60-byte key name, dict entry: about 130); the boxed value and its one-slot Vec (about 130); the directory member (about 50 B). A 10M-item table of 1 KB items needs about 15.7 GB of RAM before replicas; each GSI with ALL projection roughly doubles that, KEYS_ONLY adds about 200 bytes per item. Range tables (many items per partition) pay the key overhead once per partition. **Proposed**: pack small items into one allocation per partition, and compress values.

## 10. Operational requirements

- Valkey: built and tested on `valkey@6c11c7f` (unstable, 9.x). valkeymodule-rs feature `min-valkey-compatibility-version-8-0`, so 8.0+ should load it (untested).
- Module: `libxv_ddb_module.so` from this branch, built with Rust 1.95 and libclang (bindgen). Versioned with the ExtendDB release it links: the wire format and `extenddb-core` semantics must match the layout's. Type `xvddbpart` encoding version 1 (`rdb_load` refuses another version).
- Config: `loadmodule .../libxv_ddb_module.so`, `appendonly yes`, `maxmemory-policy noeviction` (bench/backends/lib/valkey-common.sh).
- ACL: the `DDB.*` commands on keys `xv:*`, plus `INFO`, `MODULE LIST` at startup, `DEL` (cluster DeleteTable).
- Managed services: **cannot run it today**. ElastiCache's command reference lists the supported commands and modules (JSON, Bloom, search, large-object `BLOB.*`), has no `MODULE` command and restricts `config` (https://docs.aws.amazon.com/AmazonElastiCache/latest/dg/SupportedCommands.html, read 2026-11-20). MemoryDB was not checked; it offers no custom-module loading that we know of (**unverified**). Self-managed Valkey or a service that accepts customer modules only.
- Blast radius: a module bug is a server crash. Found during this stage: valkeymodule-rs's `Context::create_string` goes through `CString::new(..).unwrap()` (`valkeymodule-rs@15ddf46:src/redismodule.rs:155-157`) and panics on a NUL byte; encoded keys contain NULs, so the first PutItem aborted valkey-server (`crashed by signal: 6`, stack `ValkeyString::create` <- `Store::part` <- `plan`). Fixed by `create_from_slice` (`crates/xv-ddb-module/src/lib.rs:243`).

## 11. Risks and open questions

1. **Blocker for managed deployments**: custom modules are not loadable on ElastiCache (section 10). Resolve: a managed offering that accepts the module, or upstreaming the type into Valkey or an official module.
2. **Major**: crash blast radius. Every panic aborts the server. Resolve: `panic = "abort"` audit, fuzzing the payload decoder (`xv-ddb-proto` returns errors, but a fuzz run is not done), and catch_unwind at the command boundary.
3. **Major**: cluster mode loses GSIs, Streams, backups and multi-slot transactions. Resolve: async GSI outbox, per-slot stream logs, or confine tables to one hash tag (gives up scale-out).
4. **Major**: long single commands block the server: `DDB.SCAN` for a backup, `DDB.BACKFILL`, `DDB.DROPSPACE`, and a full-table TTL sweep page are O(table). Resolve: forked snapshot (`ValkeyModule_Fork`) for backups, incremental backfill with a cursor, lazy delete.
5. **Major**: versioning. The layout and module must agree on the wire format and on `extenddb-core`'s behaviour; a rolling upgrade needs both versions to coexist. Resolve: a version handshake at startup (the type has an encoding version; the commands do not yet).
6. **Minor**: defrag moves only the top-level allocation (`lib.rs:232`); Rust collections cannot be relocated through the callback.
7. **Minor**: DescribeTable `ItemCount` is 0 (SQLite's stats pass sees no items).
8. **Minor**: a write whose key info still lists a GSI that UpdateTable just dropped writes entries into the dropped space (orphaned memory, never read).
9. **Minor**: restore leaves a dead copy of the restored items in the SQLite catalog file.
10. **Minor**: background workers are tokio tasks spawned by the layout, not `ServerRuntimeHooks::spawn_workers` (RFC-0003 10.1).

## 12. Roadmap dependencies

ExtendDB side:
- `LayoutContext` carries no `max_item_size_bytes`; the layout uses `extenddb-core`'s default 409,600 (`extenddb@2ef5613:crates/core/src/limits/mod.rs:9`). Ask: pass `ServerComponentsOptions`' item size limit to the data engine factory (`extenddb@2ef5613:crates/storage/src/server_components.rs:225`).
- `Expr` and `UpdateAction` have no serde derives (`extenddb@2ef5613:crates/core/src/expression/ast.rs:7-83`), so this option hand-writes their encoding. Ask: derive `Serialize`/`Deserialize`, or a stable binary form, so a server-side evaluator does not track the AST by hand.
- A backend cannot add its own workers to `ServerRuntimeHooks` while reusing SQLite's (main's composition takes SQLite's hooks whole). Ask: composable hooks.
- No patch carried.

Valkey side:
- Nothing missing for standalone. For cluster: a cross-slot atomic primitive does not exist (`valkey@6c11c7f:src/cluster.c:1088-1107`), which is what multi-partition transactions and synchronous GSIs need. No upstream issue filed.
- valkeymodule-rs: `Context::create_string` panics on NUL bytes (`valkeymodule-rs@15ddf46:src/redismodule.rs:157`); ask for a binary-safe default. No issue filed yet.
