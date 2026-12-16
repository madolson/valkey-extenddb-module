# Option: module-native (one Valkey module owns all ExtendDB state)

Branch `option/module-native-r4` (round 4, 2026-11-30; round 3 was `option/module-native`). Round 4's changes are in the "Round 4" section below and in sections 6 to 8; everything else describes round 3's build, unchanged. Pinned: ExtendDB `extenddb@5252eda` (`deps/LOCK.module-native`; tests ran from that checkout), Valkey `valkey@6c11c7f` (`deps/LOCK`), valkeymodule-rs `15ddf46` (`deps/LOCK.rust-module`). A locally patched `valkey@6c11c7f+waitaof` is used only where marked. Code: `crates/storage-valkey` (package `extenddb-storage-valkey`, the backend), `crates/xv-ddb-module` (module `xvddb`), `crates/xv-ddb-proto` (wire format). Results under `results/options/module-native/`. Line numbers are at this branch's head.

## 1. Summary

One Valkey module (`xvddb`) holds every piece of ExtendDB state: the IAM catalog, credentials, settings, migrations ledger, table metadata, items, LSIs and GSIs, stream shards and records, the TTL expiry index, backup jobs and snapshots. The backend crate depends only on `extenddb-storage`, `extenddb-core` and `extenddb-auth` (no other backend, no SQLite: `results/options/module-native/criterion1/cargo-tree.txt`). Every data operation is one round trip and is evaluated in the module with `extenddb-core`; every catalog mutation is one conditional multi-key command (`DDB.CX`); every O(table) or O(account) job (GSI backfill, DeleteTable, TTL fill and sweep, snapshot reads, restore loads, IAM cascades) runs in bounded steps. Paritysuite 1672 / 241 / 7, identical to SQLite's at the same pin (PostgreSQL 1621, rust-module 1611), including exact vector search; comprehensive 668 / 0 / 0, rust-integration 570 / 0 / 0, pytest 6233 / 1 / 40 / 0, where every difference from SQLite is a test that needs a SQLite binary or file (section 4); 1,202 B of `used_memory` per 1 KB item, down from 1,594 (PostgreSQL 1,216 on disk). At equal durability (section 8) it beats PostgreSQL's knee on every D0 workload (putitem 42,000 vs 7,000, pk-range 4,800 vs 1,100, scan 23.8 vs 9.5/s, twi-hotset >= 19,200 vs 900) and on 8 of 9 D1 workloads (gsi/query 325 vs 400 is the loss), with a 0.37 ms D0 PutItem p50 at the loadgen but a D1 p50 2.9x PostgreSQL's; synchronous replication of item writes costs about 3x p50 and half the throughput. Verdict: **recommend for the self-managed tier**: it closes every hybrid gap (GSI status, sizes, streams lineage, TTL, backups, catalog in-tree) with no regression, at the price of a module (no ElastiCache/MemoryDB) and an async-replication caveat that the `replica` profile closes for catalog writes at a measured cost.

## Round 4 (2026-11-30)

What changed, with evidence under `results/options/module-native-r4/`:

- **Cluster mode works for a table** (section 6). Layout: one hash slot per table (`{<table_id>}` on every key of the table), the catalog in slot `{c}`. GSIs, LSIs, counters, TTL, streams, backups and restore, vector indexes and single-table transactions now run on a 3-shard cluster; cross-table transactions answer `Unsupported`. Atomic slot migration and a kill -9 failover during writes lose nothing acknowledged (`cluster/ha.txt`).
- **Catalog in cluster mode was broken in round 3** and is fixed: `DDB.CX` declares no keys, so the cluster client routed it by its first argument (the wire version, `"3"`) to whichever node owns that slot, and its `HSET`s on `{c}` keys failed there; `xvddb:seq`/`xvddb:epoch` have no hash tag either. Now the client routes `DDB.CX` to the slot of its first key (`ValkeyClient::query_at`, `crates/storage-valkey/src/client.rs`) and the counters are per tag (`xvddb:{c}:seq`). A second bug the first cluster run found: redis-rs `route_command` answers a server error as `Ok(Value::ServerError)`, so a failed precondition looked like success (duplicate CreateTable succeeded, concurrent UpdateTable lost a write); `query_at` now turns it into an error.
- **gsi/query** (section 8): profiled; the cause is round trips times the event loop's fsync under `appendfsync always`, not CPU or the schema in the payload. One round trip removed per GSI Query (`DDB.CDEREF`), 7.2 -> 5.2 event-loop cycles per op.
- **GSI backfill step**: time-bounded (1 ms, `BFSTEP_BUDGET_US`); 1M-item backfill's largest command 2 ms (was 7 ms). Bounding it exposed a latent bug in the module's bounded walk (`walk_items`): a step whose cursor partition had nothing left ended the walk early, so a 100k-item backfill went ACTIVE with 60% of its entries; fixed, and checked at 100k and 1M items.
- **WAITAOF**: two Valkey fixes, madolson/valkey PRs 240 and 241 (section 7); durability checks rerun on the patched build.
- **Matrix with 16 driver cores** (section 8): module-native's point-op knees are server ceilings (7.2 to 7.4 of 8 cores) and equal round 3's: D0 putitem 42,000, updateitem 34,000, put-contention 48,000, twi-hotset 19,200 vs PostgreSQL 8,312 / 5,047 / 6,375 / 825; D1 putitem 13,125 vs 4,812, twi-hotset 6,000 vs 1,275. Losses: D1 gsi/query 325 vs 400, pk-range 1,300 vs 2,600; getitem 26,000 with tail episodes not explained. The host was shared with another session during the matrix (measured).
- **Harness**: `bench/run-matrix.sh` reuses `wt/matrix-<name>` worktrees (resolve `FETCH_HEAD` where the fetch ran); `module-native.sh` exports `XV_NATIVE_BIN` at source time (it was set inside a command substitution, so the wrapper always ran this worktree's `target/release` binary whatever `XV_OPTION_WT` said); origin/main merged for the matrix harness.

## 2. Design

### Keys, from a running server

`tests/stress/module-native/design_example.sh` creates `demo` (`pk` S, `sk` N, GSI `by_a` on `a`, stream NEW_AND_OLD_IMAGES) and puts `{pk: "u#1", sk: 42, a: "x"}` on a fresh deployment (`results/options/module-native/design-example.txt`, abridged):

```
127.0.0.1:21011> --scan
xv:p:{a2609eeb-8b2a-48a3-990c-859c22e415a2:7dd4900b54042ce8}:u#1          # base partition (module type)
xv:p:{a2609eeb-...-859c22e415a2.a9c44f79-...-2d7ef9100581:be5ffa197ecee51f}:x   # GSI by_a partition
xv:d:{a2609eeb-8b2a-48a3-990c-859c22e415a2}                                 # scan directory of the table
xv:s:{shardId-a2609eeb-8b2a-48a3-990c-859c22e415a2-1795654909870402}        # stream shard log (lineage id)
xv:c:{c}:tbl:200000000001:demo      xv:c:{c}:tst:a2609eeb-...   xv:c:{c}:tbls:200000000001
xv:c:{c}:acct:200000000001          xv:c:{c}:usr:200000000001:bench   xv:c:{c}:ak:AKIAEXTENDDB6V2VNQG1
xv:c:{c}:mig:ledger                 xv:c:{c}:srv:abadc479985d4b8688837627b4a23f65   xv:c:{c}:set
xvddb:epoch                         xvddb:seq
```

| Key | What |
|---|---|
| `xv:p:{<table_id>:<fnv64>}:<enc pk>` | Partition (module type `xvddbpart`): ordered map `enc(sk)` -> stored item, plus one map per LSI. Unchanged from rust-module (`docs/options/rust-module.md` section 2). |
| `xv:p:{<table_id>.<index_id>:...}` | GSI partition, same type. |
| `xv:d:{<space>}` | Scan directory (sorted set, hash order: parallel scan segments are hash ranges). |
| `xv:e:{<table_id>}` | TTL expiry index: sorted set, score = TTL attribute value, member = pk+sk. Kept by the write command. |
| `xv:s:{<shard id>}` | Stream shard log; shard ids from `extenddb_storage::stream_lineage::shard_id`. |
| `xv:c:{c}:...` | The catalog: every catalog key shares the hash tag `{c}`, so any catalog write is one slot. |
| `xv:c:{c}:tbl:<acct>:<name>`, `tbls:<acct>`, `tblid:<id>` | Table record (`TableRecord`: the `TableDescription`, index records with backfill cursors, shard list, TTL state; `crates/storage-valkey/src/meta.rs`), per-account table index, id lookup. |
| `xv:c:{c}:tst:<table_id>` | Table state hash read by every write command: `g:<gsi>` (the GSIs the write maintains, whatever its key info said), `n`/`b` (item count and size bytes, `HINCRBY` in the write), `ttl` (attribute), `sv`/`sh` (stream view and shards). |
| `xv:c:{c}:acct:`, `usr:`, `grp:`, `role:`, `ak:`, `sess:`, `pol:`, ... | IAM records: hashes, `d` = JSON, `v` = version; listings are lex sorted sets. Layout table in `crates/storage-valkey/src/catalog/mod.rs` module docs. |
| `xv:c:{c}:mig:*`, `srv:*` | ADR-0023 ledger with checksums, migration lock, serving registrations with TTL renewal (`crates/storage-valkey/src/migrations.rs`). |
| `xv:c:{c}:bk:*` | Backup records, restore jobs, claims with generations, maintenance claim (`crates/storage-valkey/src/backup/mod.rs`). |
| `xvddb:epoch`, `xvddb:seq` | Replication epoch and the version counter (section 7). |

### The catalog substrate

The catalog needs no DynamoDB semantics, only "check these, then write these, atomically, once". `DDB.CX <wire> <ncond> (<expect> <argc> <cmd>...)* <nops> (<argc> <cmd>...)*` (`crates/xv-ddb-module/src/cat.rs:177`) runs every precondition (read-only commands from a fixed list, compared with an expected reply), and only if all pass, runs the ops (write commands from a fixed list). `$VER` in an op becomes a fresh version `<epoch>.<seq>`; ops replicate as executed, wrapped in MULTI/EXEC. A failed precondition answers `XVCOND <i>` and writes nothing. The client builds these as `Tx` (`crates/storage-valkey/src/cat.rs`) and maps `Cond(i)` to the right `OpError`. `DDB.CLIST` returns a listing and each member's record in one command. `DDB.CXF` is the same command without `deny-oom`, capped at 1,024 ops, for deletes and revocations (section 10).

Every `CatalogStore` part is built on it (`crates/storage-valkey/src/catalog/`): ManagementStore, AdminStore, PasswordHashStore, SettingsStore, MetricsStore, RateLimitStore, AuthorizationStore, plus the CredentialStore (`credential.rs`), bootstrapper (`bootstrap.rs`: `init`, `destroy` by SCAN + UNLINK in batches of 500, `migrate`), ADR-0023 migrations on the shared runner (`migrations.rs`), diagnostics (`diagnostics.rs`) and the operations engine. Secrets are encrypted with `SecretKeys` exactly as storage-sqlite does, then stored base64. No in-process cache (manual 12 "No Caching" `:388`): every read goes to Valkey; settings are read on each use.

### Cascades (manual 12 "CASCADE Semantics" `:396`)

Bounded work is one `DDB.CX`; unbounded children go first in batches of 100, each its own command, then the owner is deleted by a command that requires its child indexes to be empty (retrying if a child appeared, at most 16 rounds).

| Operation | Final `DDB.CX` (atomic) | Batched first |
|---|---|---|
| `delete_account` | record, `accts`, `acctname`; requires `tbls:<a>` empty (`HasDependents`, `catalog/iam.rs:285`) and no users, groups, roles, policies | each user, group, role cascade; orphan policies; failed logins |
| `delete_user` | record, tags, policies, boundary; requires no keys and no groups | access keys, memberships, failed logins |
| `delete_group` | record, policies; requires no members | memberships |
| `delete_role` | record, tags, policies, boundary; requires no sessions | sessions |
| CreateTable | requires `acct:<id>` in the same command, so `delete_account` and CreateTable cannot interleave | |

Evidence: `results/options/module-native/catalog/cargo-test.txt`, `unbounded_cascades_run_in_batches`: 250 memberships, 230 sessions and 120 users each removed in several commands, no keys left.

### Indexes, counters, TTL, streams (engine)

- GSIs stay synchronous in the write command (rust-module), with the GSI list taken from the table state hash, not the client's key info. Adding a GSI: status CREATING, then `DDB.BFSTEP` in batches of 256 driven by the background task, then ACTIVE (`crates/xv-ddb-module/src/native.rs:235`). Test `gsi_creating_until_incremental_backfill_done`: "backfill of 1000 items took 4 bounded steps (batch 256); CREATING until the last ... GSI entries 1000" (`results/options/module-native/engine/engine-tests.txt`).
- ItemCount and TableSizeBytes: `HINCRBY n/b` in the write command; DescribeTable reads them. Test: "scan 200 items / 28726 bytes; DescribeTable ItemCount 200 TableSizeBytes 28726".
- TTL: the write keeps `xv:e:{table}` when TTL is on; enabling fills it with `DDB.TTLSTEP` (512 per step); the sweep reads due members with `DDB.TTLDUE` and deletes through the DataEngine with the TTL condition and service identity, recording `TimeToLiveDeletedItemCount`. Test: "expiry index 602 entries; sweep deleted 201; 402 items left".
- Streams: shard ids by `stream_lineage::shard_id`; `sequence_number_width` 40 (20 digits of epoch, 20 of per-shard counter); per-record creation time; `retention_hours` from the worker; `first_sequence_number_at_or_after` by `DDB.SFIRST`. Test: "after failover (log lost 2 records, epoch+1): newest 00000000000000000002 00000000000000000002 > old max 00000000000000000001 00000000000000000003".
- DeleteTable: record DELETING (or freed at once when the control-plane delay is under 1 s, as SQLite), data dropped by `DDB.DROPSTEP` (512 per step); a write with stale key info gets TableNotFound (table state hash gone). Test: "3000 items dropped in 6 DDB.DROPSTEP calls of 512; keys left for the table: 0".
- Query/Scan pages capped at 10,000 items or 8 MiB.
- Vector indexes (ADR-0004 exact scan, ADR-0005 shared lifecycle; `engine/vector.rs`, module `vector.rs`): a GSI-shaped space per index, kept by the write command through the `g:` registry. Partition = the index's HASH attribute (unscoped: one partition), entry = base key -> vector packed as f32 + the projected rest of the item (`p::vector_entry`). `DDB.VSCAN` scores at most `256 Ki / dims` entries (16 to 4,096) of one partition per call and returns that page's top-k; the client merges pages. UpdateTable builds through the shared `complete_build` (CREATING, `Backfilling` true, ACTIVE, 1 s floor), each batch one `DDB.BFSTEP` of `64 Ki / dims` items (16 to 500); a server start rebuilds a CREATING index (`rebuild_index`). Scores as storage-sqlite (f64; cosine and Euclidean lower is closer, dot product higher). Measured at 1,024 dimensions, 4,000 items, 4 tenants (`vector/stress-vector.txt`): results equal a brute force; a tenant-scoped search reads 4 pages of its 1,000 entries (0.97 ms max each, 11.9 ms total) where an unscoped one reads 16 (0.48 ms max, 16.1 ms); `DDB.BFSTEP` 5.4 ms per 64 items. Before the packed copy (`stress-vector-unpacked-4d66697.txt`): 20 ms per page, `DDB.BFSTEP` 69 ms per 500.

### Backups, restore, snapshots

Snapshot sessions in the module (`crates/xv-ddb-module/src/snap.rs`): `DDB.SNAPOPEN` reads the table record and opens the session in one command (definition and items fixed at one instant); `DDB.SNAPREAD` pages the directory with at most 256 partition opens and 4 MiB per call; the first write to an item the reader has not reached saves that item's pre-image (copy-on-write per item, not per partition, so one big partition is never an O(partition) copy). Sessions end on idle (300 s), size (1 GiB), drop of the space, restart or failover (`SnapshotExpired`). Restore: `DDB.BULKLOAD` batches of 250 items or 1 MiB, checking the job generation and recording progress in the same command; `finish_restore` is one `DDB.CX`. `LegacyBackupReader` answers empty: this backend never wrote legacy backups. Evidence (`results/options/module-native/backup/`): consistency under racing writes 0 missing / 0 extra / 0 changed (with copy-on-write removed: 504 / 646 / 1027); ExtendDB's `snapshot_conformance::run` passes (and fails on the no-copy mutant); 1M items snapshot in 1.19 s with `SNAPREAD` max 0.52 ms.

### What runs inside Valkey

`libxv_ddb_module.so` (valkeymodule-rs, `extenddb-core`, zstd). Commands: rust-module's 17, plus `DDB.CX`, `DDB.CXF`, `DDB.CLIST`, `DDB.HELLO`, `DDB.BFSTEP`, `DDB.TTLSTEP`, `DDB.TTLDUE`, `DDB.DROPSTEP`, `DDB.SFIRST`, `DDB.SDROP`, `DDB.SNAPOPEN/SNAPREAD/SNAPCLOSE/SNAPINFO`, `DDB.BULKLOAD`, `DDB.DEBUGPANIC` (disabled unless loaded with `debug-panic yes`). Every command runs inside `catch_unwind` (`lib.rs:1421`). Wire version 2, accepted range `[WIRE_MIN, WIRE]` (`cat.rs:41-45`), checked by `DDB.HELLO` at startup.

## 3. Operation mapping

Data plane unchanged from rust-module: every DataEngine method is one `DDB.*` command (rust-module `roundtrips.md`: PutItem 13.0 µs, GetItem 1.5 µs, TWI of 4 37.2 µs of Valkey time). What moved from SQLite into Valkey:

| Trait::method | Valkey commands | Round trips | Atomic unit | Notes |
|---|---|---|---|---|
| TableEngine::create_table | `DDB.CX` (record, state hash, indexes, account check) | 1 | catalog slot | Vector indexes registered in the same command. |
| TableEngine::delete_table | `DDB.CXF`; then `DDB.DROPSTEP` per 512 items in the background | 1 + background | record | No O(table) command. |
| TableEngine::describe_table | `HGETALL` record, state hash | 2 | | Counters exact. |
| TableEngine::list_tables | `DDB.CLIST tbls:<acct>` | 1 | | |
| TableEngine::update_table | `DDB.CX`; GSI add: `DDB.BFSTEP` steps, then `DDB.CX` ACTIVE | 1 + background | | CREATING until backfilled. |
| TableEngine::table_key_info / index_info* | `HGETALL` record | 1 | | |
| MetadataEngine (TTL, tags, ...) | `DDB.CX` / `HGETALL`; TTL enable then `DDB.TTLSTEP` | 1 | | |
| StreamEngine::describe_stream / list_streams | record reads, `DDB.SLAST` per shard | 1-2 | | |
| StreamEngine::get_stream_records | `DDB.SREAD` | 1 | | u128 sequence numbers. |
| StreamEngine::first_sequence_number_at_or_after | `DDB.SFIRST` | 1 | | Linear in the shard's retained records. |
| StreamEngine::cleanup_expired_stream_records | `DDB.STRIM` bounded | 1 per batch | | |
| WorkerStore::process_control_plane_transitions | `DDB.CX` per due transition | 1 each | record | |
| SnapshotEngine::open_table_snapshot | `DDB.SNAPOPEN`, `DDB.SNAPREAD` pages | 1 + pages | one instant | |
| VectorSearchEngine::search_vectors | record reads, then `DDB.VSCAN` per page | 2 + ceil(partition / page) | page | Exact top-k merged by the client; scoped search reads one partition. |
| RestoreEngine::bulk_load / finish_restore | `DDB.BULKLOAD` per batch / `DDB.CX` | per batch / 1 | batch / job | |
| BackupCatalog (30 methods) | `DDB.CX` / `DDB.CLIST` | 1 | catalog slot | Claims fenced by generation. |
| CatalogStore (85 methods) | `DDB.CX` / `HGETALL` / `DDB.CLIST`; cascades in batches | 1 (bounded) | catalog slot | Plus the barrier (section 7). |

## 4. API compatibility matrix

| DynamoDB operation or feature | Status | Conformance evidence |
|---|---|---|
| Item ops, conditions, update expressions, Query, Scan, batch, transactions (tokens) | Supported (rust-module's module) | paritysuite 0 newly failing vs SQLite 5252eda (`engine/parity-diff-module-native-vs-sqlite-5252eda.txt`) |
| GSI, LSI (create, UpdateTable add/remove, incremental backfill, CREATING until done) | Supported | engine test 4a; paritysuite `tier2/updateTable/gsi` |
| Streams (lineage shard ids, AT_TIMESTAMP, retention) | Supported | engine test 4c; paritysuite streams |
| TTL (expiry index) | Supported | engine test 4d |
| Backups (on-demand, restore), snapshots | Supported; PITR not | backup tests; paritysuite backups 4/5 (PITR fails as on rust-module) |
| IAM, management, auth (accounts, users, groups, roles, keys, sessions, policies, ABAC tags) | Supported (native catalog) | pytest IAM filter 1024 / 0 failed / 25 skipped vs SQLite 1038 / 11 skipped (`catalog/e2e/deltas-final.txt`) |
| Vector search (exact FLAT KNN, CreateTable and UpdateTable indexes, partition pre-filter, all three distance functions) | Supported (standalone and, round 4, cluster) | branch `mn/vec`: paritysuite 1672 / 241 / 7, test-for-test equal to SQLite 5252eda (the 58 skips run: 51 pass, 7 fail as on SQLite); pytest `-k vector` 71 / 0 / 1, equal to SQLite (`vector/`) |
| Cluster mode (round 4) | Every feature above within one table (one slot per table); transactions across tables refused | section 6: cluster paritysuite 1669 / 244 / 7, the 3 extra failures cross-table transactions |

| Suite | PostgreSQL 5252eda | SQLite 5252eda | rust-module (2ef5613) | module-native |
|---|---|---|---|---|
| paritysuite (pass / fail / skip) | 1621 / 234 / 65 | 1672 / 241 / 7 | 1611 / 244 / 65 | **1672 / 241 / 7** |
| pytest (pass / fail / skip / err) | 6204 / 0 / 126 / 0 | 6257 / 0 / 36 / 0 | 5658 / 1 / 111 / 13 | 6233 / 1 / 40 / 0 |
| comprehensive | 668 / 0 / 0 | 668 / 0 / 0 | 668 / 0 / 0 | 668 / 0 / 0 |
| rust-integration | 570 / 0 / 0 | 570 / 0 / 0 | 570 / 0 / 0 | 570 / 0 / 0 |

Sources: `results/options/module-native/conformance-final/summary.json` (this branch's head `e128e79`, all four suites in one run), `baseline-5252eda/{sqlite,postgres}/summary.json`; before vector search was merged, the same backend measured parity 1621 / 234 / 65 and pytest 6162 / 1 / 111 (`conformance/`). The harness writes `deps/LOCK` (2ef5613) into `summary.json`; the tests ran from the 5252eda checkout (`XV_DEPS=~/ext-valkey/deps-module-native`). Paritysuite: 0 newly failing and 0 newly skipped against SQLite (`vector/parity-diff-vs-sqlite.txt`); the 7 vector tests that fail fail on SQLite too. pytest per test against SQLite (`conformance-final/pytest-vs-sqlite.txt`): 9 PASSED -> SKIPPED, all needing a SQLite-built binary or file (`test_gsi_async_queue_sqlite` 5, `test_resource_tag_migration` 2, `test_allow_credential_import_sqlite` 1, `test_cli_settings_redaction` 1), and 1 PASSED -> FAILED, `test_delete_of_a_deleting_table_returns_its_description`, which opens the catalog through `config_value("storage.sqlite", "path")` (`extenddb@5252eda:tests/test_table_operations.py`) and gets nothing from a `[storage.valkey]` config: a harness limit, same as rust-module. rust-module's 13 errors (`test_metrics_accounts.py`, the TTL metric its worker could not record) are gone: the native TTL sweep records `TimeToLiveDeletedItemCount`. Two rust-integration vector tests failed before UpdateItem validated the vector of the new image in the module (wrong-dimension vectors through `SET emb = if_not_exists(emb, :v)` were accepted); fixed (`vector/fix-update-validation-*`).

## 5. RFC-0003 rubric

Rows changed against rust-module's scoring (`docs/options/rust-module.md` section 5); every other row keeps rust-module's score and evidence, because the data plane is the same module code.

| # | Standalone | Cluster | Evidence | Notes |
|---|---|---|---|---|
| 2.4 | Met (was Partial) | Not met | engine test 4a: CREATING until 4 bounded `DDB.BFSTEP`s finish | Cluster: GSIs refused. |
| 5.3 | Met | Not met | Shard ids by `stream_lineage::shard_id`, shards in the table record | No SQLite. |
| 5.5 | Met (was Partial) | Not met | `retention_hours` from the worker honored, bounded `DDB.STRIM`; test 4c "retention 1h dropped 0, retention 0h dropped 2" | |
| 5.6 | Met | Not met | Epoch-prefixed 40-digit sequence numbers sort after any pre-failover number (test 4c) | Leeroy B2. |
| 10.1 | Met (was Not met) | Partial | Workers run from the backend's own `ServerRuntimeHooks` (`NativeHooks`), with `WorkerContext` metrics | Cluster: TTL refused. |
| 10.3 | Met | Met | Shards, UpdateTable in Valkey | |
| MC-3 | Met | Met | Catalog in Valkey, cascades as section 2 | delete_account checks `tbls:<a>` in the same command. |
| MC-11..13 | Met | Met | Native catalog; IAM filter 0 failed | |
| MC-14 | Met (was Partial) | Not met | Snapshot sessions with per-item copy-on-write; `snapshot_conformance::run` passes | |
| R2-2 | Met (was Partial) | Not met | Section 4: paritysuite no failure outside SQLite's set, comprehensive and rust-integration 100%, pytest's one failure reads the SQLite file | |

Totals. Standalone: Met 56, Partial 2 (6.2, R2-3), Not met 0, N/A 0. Cluster: Met 33, Partial 8, Not met 17, N/A 0.

Round 4, cluster column only (standalone unchanged): one slot per table (section 6) turns every cluster Not met into Met (2.1-2.6, 3.2, 5.1-5.6, MC-2, MC-5, MC-14; evidence: cluster paritysuite fails only 3 tests beyond standalone, all cross-table transactions), and 3.3 (the token shares the table's slot), 9.1 (directories are kept inside the write command in cluster too) and 10.1 (TTL runs) from Partial to Met. R2-2 cluster becomes Partial (suites run on the cluster; cross-table transactions fail). 3.1, 3.5 and MC-4 stay Partial: atomic within one table, `Unsupported` across tables. Cluster totals: Met 52, Partial 6 (3.1, 3.5, MC-4, 6.2, R2-2, R2-3), Not met 0, N/A 0.

## 6. Standalone vs cluster mode

### Layout (round 4)

**Decision: one hash slot per table.** Every key of a table carries the hash tag `{<table_id>}`: partitions (`xv:p:{T}:<pk>`), GSI and vector partitions (`xv:p:{T}.<index_id>:<pk>`), scan directories (`xv:d:{T}`, `xv:d:{T}.<index_id>`), the expiry index (`xv:e:{T}`), the GSI registry, stream shard logs (`xv:s:{T}:<shard id>`) and their registry (`xv:d:{T}:__streams`), the table state hash (`xv:t:{T}`), the restore job shadow (`xv:j:{T}`), and the stream epoch (`xvddb:{T}:epoch`). The catalog stays in slot `{c}` with its own counters (`xvddb:{c}:seq`, `xvddb:{c}:epoch`). Standalone keys are unchanged: the layout is chosen by `xv_ddb_proto::set_table_slot`, which the module sets from the server's cluster flag at load and the client from its `cluster` setting; `DDB.HELLO` reports the module's and startup refuses a mismatch (`crates/storage-valkey/src/startup.rs`). Keys from a running cluster (`tests/stress/module-native-r4/cluster_smoke.sh`): every non-catalog key of the table on one node, the catalog on another.

Why: every write path (item, GSI entries, counters, TTL index, stream record, directory) stays one atomic module command with no coordinator, exactly the standalone code; the alternative, per-partition slots, makes every GSI write a cross-slot write that needs an asynchronous outbox per slot, table-wide counters summed across slots, and a per-slot copy of the table state, none of which exists. Costs: a table is bounded by one shard's memory and one core, and a hot table cannot be spread (tables spread by table id). Transactions across tables are cross-slot (`Unsupported`, as before); within one table they now work.

What a table larger than one shard would need (**proposed**, not built): per-partition-group slots (`{T:<n>}` for n of a fixed group count, chosen at CreateTable and grown by splitting); the table state replicated into every group with a version, written by the catalog's second command; GSI entries written to an outbox in the item's slot and moved to the GSI's slot by a background mover (DynamoDB GSIs are eventually consistent, so this matches the API); counters as per-group deltas summed by DescribeTable; Scan over groups in order; transactions within one group only, or a two-phase commit on top.

Catalog writes that touch table state (CreateTable, UpdateTable, DeleteTable, TTL, streams) are two commands in cluster mode: the catalog `DDB.CX` and a second `DDB.CX` on the table's slot (`Cat::run`, `crates/storage-valkey/src/cat.rs`). CreateTable writes the table state first (an orphan state hash for a table id that never committed is never read); the others write it after the catalog commits; DeleteTable's drop job deletes the state hash again in case of a crash in between. Snapshots read the record before and after `DDB.SNAPOPEN` and retry if its version moved. Restore is fenced by a shadow of the job's `st` and `gen` in the target's slot, written after every catalog change of the job; progress goes to the job record by a second, generation-fenced command after each batch (a crash in between reapplies the batch with `reapplying`).

### Evidence

Conformance on a 3-shard cluster (3 primaries, 3 replicas, AOF everysec; `bench/backends/module-native-cluster.sh`) at `c754ee4`, beside standalone at the same commit (`conformance-final/` and `cluster/conformance-final/`):

| Suite (pass / fail / skip) | standalone | 3-shard cluster | Cluster-only failures |
|---|---|---|---|
| paritysuite | 1672 / 241 / 7 | 1669 / 244 / 7 | 3: cross-table `TransactGetItems`, `TransactWriteItems` (2) |
| comprehensive | 668 / 0 / 0 | 668 / 0 / 0 | |
| rust-integration | 570 / 0 / 0 | 568 / 2 / 0 | 2: `transact_get_across_tables`, `transact_write_across_tables` |
| pytest (pass / fail / skip / err) | 6233 / 1 / 40 / 0 | 6233 / 1 / 40 / 0 | none (the one failure on both is the SQLite-file harness test, section 4) |

Standalone is test-for-test round 3's result (paritysuite: 0 tests changed status). The first cluster run (before the routing fix and before backups and vector indexes worked in cluster mode, `cluster/conformance/`) had pytest 6062 / 30 / 111 / 71, 99 of them CreateBackup refusals; that run is what found the two routing bugs (Round 4 section).

Slot migration and failover during writes (`tests/stress/module-native-r4/cluster_ha.py`, `cluster/ha.txt`; 8 writers through ExtendDB, PutItem with a GSI attribute, stream on):

```
## migrate: took 0.16 s; acknowledged {'before-migrate': 3768, 'during-migrate': 102, 'after-migrate': 3764}; errors {}; error span none
   acknowledged 7634, missing 0 {}; scan 7634; GSI entries 7634; ItemCount 7634
   stream records 7634 (duplicate sequence numbers 0); every after-migrate record sorts after the earlier ones in its shard: True
## failover: took 5.29 s; acknowledged {'before-failover': 3793, 'during-failover': 39, 'after-failover': 2730}; errors {'during-failover/ServiceUnavailable': 40, 'after-failover/ServiceUnavailable': 8}; error span 5.05 s
   acknowledged 14196, missing 0 {}; scan 14196; GSI entries 14196; ItemCount 14196
   stream records 14196 (duplicate sequence numbers 0); every after-failover record sorts after the earlier ones in its shard: True
```

`CLUSTER MIGRATESLOTS` moved the table's slot in 0.16 s with no client error (the module opts in to atomic slot migration: its keys reach the target through `aof_rewrite` as `DDB.LOADRAW`, then the source's replicated commands, which run there as REPLICATED and so never bump the epoch). kill -9 of the slot's primary: 48 requests answered 503 over 5 s (cluster-node-timeout 3 s, then the client's topology refresh), nothing acknowledged was lost here (async replication can lose the last writes; round 3's 4b/4c analysis applies per shard), and the promoted replica's first write bumped the table's epoch (2 -> 3), so stream sequence numbers keep increasing. One test run each; the failover window depends on `cluster-node-timeout`.

Limits in cluster mode: cross-table transactions (`TransactWriteItems`/`TransactGetItems` across tables) answer `Unsupported`; `destroy` refuses; a table is one shard.

## 7. Durability and consistency

### Catalog writes are durable whatever the data profile (4a)

Every catalog `DDB.CX` carries a barrier in the same round trip (`Cat::run`, `crates/storage-valkey/src/cat.rs:162`): `waitaof` (`WAITAOF 1 0 t`, the `latency` default) or `replica` (`WAIT 1 t` + `WAITAOF 1 0 t`, the `durable` default). A barrier that times out answers `NotDurable`, mapped to 503. Metrics, failed-login and rate-limit counters skip it.

Measured (`tests/stress/module-native/catalog_barrier.py`, `results/options/module-native/durability/catalog-barrier.txt`; one client, a 3-op catalog write; perf counts the server's fdatasync calls):

```
unpatched everysec cx           n= 2000 p50=     57.7us p99=     77.1us  fdatasync=1
unpatched everysec cx+waitaof   n=  300 p50= 100551.4us p99= 200852.7us  acked_numlocal>=1=300 fdatasync=34
patched   everysec cx+waitaof   n=  300 p50=1002500.8us p99=1003538.0us  acked_numlocal>=1=300 fdatasync=300
unpatched always   cx           n= 2000 p50=   2847.6us p99=   3509.5us  fdatasync=2000
unpatched always   cx+waitaof   n= 1000 p50=   3043.8us p99=   9586.0us  fdatasync=1000
```

Stock Valkey acknowledged 300 barriers with 34 fsyncs: under everysec `WAITAOF` is not a barrier (the known bug, `valkey@6c11c7f:src/aof.c:1206-1215`). With the one-line patch (`results/options/module-native/durability/valkey-waitaof-everysec.patch`: update `fsynced_reploff_pending` in that branch only when `aof_last_incr_fsync_offset == aof_last_incr_size`), every acknowledgement waited for a real fsync: a catalog write costs about 1.0 s under everysec (the background fsync is once per second) and nothing extra under `always`. So: under everysec on stock Valkey the catalog is as durable as the data (ack before fsync, at most about 1 s at risk on a host crash); with the patch it is fsync-durable at about 1 s per IAM or DDL write; under `always` it is fsync-durable for free. Concurrent catalog writes share one fsync. Conformance runs set `catalog_sync = "none"`; the pytest IAM suites otherwise take hours.

### Round 4: the two WAITAOF fixes in Valkey

Both are needs-review PRs on the staging fork, each with a test that fails without it; no matching upstream issue (valkey-io/valkey #5571 and #5572 are related: WAITAOF advancing after an fdatasync EIO).

- **https://github.com/madolson/valkey/pull/240**, `WAITAOF` under everysec acknowledges unfsynced writes. Round 3's one-line patch was not enough: it covered a write with no fsync requested yet, but `aof_last_incr_fsync_offset` advances when the background fsync is *requested*, not when it completes, so an ack could still arrive while the fsync was running. With fdatasync slowed to 300 ms (LD_PRELOAD), 30 x `SET` + `WAITAOF 1 0`: acks with no completed fsync, stock 29 of 30, round 3's patch 29 of 30, PR 240 0 of 30. It also waits for the old INCR file's close-time fsync after an AOF rewrite.
- **https://github.com/madolson/valkey/pull/241**, `WAITAOF n>=1` 1 s floor: the replica answers `REPLCONF GETACK` before its own beforeSleep fsync and reports the fsync only in the once-a-second ACK. The fix remembers the GETACK offset and sends an ACK in beforeSleep once `fsynced_reploff` reaches it. 50 x pipelined `SET` + `WAITAOF 1 1 1000`, primary and replica under always: p50 1003.4 -> 5.7 ms, p99 1004.0 -> 7.0 ms (`results/options/module-native-r4/durability/waitaof-measure.txt`).

The patched build (6c11c7f + both diffs, `deps/LOCK.module-native-r4`) reran round 3's checks (`results/options/module-native-r4/durability/`): `catalog-barrier.txt`, 300 `DDB.CX` + `WAITAOF 1 0` under everysec, stock acknowledged all 300 with 21 fdatasyncs (p50 65 ms), patched 300 with 300 (p50 1.007 s); `failover-*.txt`, 4b and 4c unchanged (epoch fencing holds, the async revoke comes back, the `replica` barrier never acknowledges it), and the cost table:

| Barrier | everysec stock / patched p50 | always stock / patched p50 |
|---|---|---|
| `WAITAOF 1 0` | 0.10 ms (no fsync waited) / 1,007 ms | 2.8 / 3.6 ms |
| `WAITAOF 1 1` | 1,006 / 1,007 ms | 1,007 / **5.6 ms** |
| `WAIT 1` + `WAITAOF 1 0` (`replica`) | 0.12 / 1,007 ms | 5.6 / 5.6 ms |

With PR 241, `WAITAOF 1 1` under always costs what `replica` costs today and adds the replica's own fsync. `catalog_sync = "replica"` keeps `WAIT 1` + `WAITAOF 1 0` so it works on stock Valkey; switching to `WAITAOF 1 1` once the fix ships is **proposed**. Under everysec any fsync barrier costs up to the 1 s fsync period. The always-mode `DDB.CX` rows of `catalog-barrier.txt` ran while the cluster conformance suite loaded the same disk (p50 34 ms against round 3's 2.8 ms) and are not comparable; the failover cost table ran later and matches round 3.

### No version reuse after failover (4b)

Versions are `<epoch>.<seq>`. `xvddb:epoch` is bumped (INCR, replicated before the write it precedes) by the first primary write after the module loads or a role change to primary (`cat.rs:93`, `lib.rs:1496`). Stream sequence numbers carry the same epoch in their high 20 digits. Items carry no client-visible version: conditions are evaluated in the module against the current image, so there is no CAS to reuse. `tests/stress/module-native/failover.py` (primary + async replica; lag by SIGSTOP of the replica; failover by kill -9 of the primary and restart of the replica from its own AOF as primary; `durability/failover-everysec.txt`, same under always):

```
4b old primary: v1=000001.000000000001 (replicated), stale client read v2=000001.000000000002 (acked, never replicated)
4b new primary: a writer CAS from v1 mints 000002.000000000002; epoch 2
4b same sequence part as the lost version: True (without the epoch the versions would be equal: ABA)
4b stale CAS with v2 rejected: XVCOND 0
4b promotion: epoch before 1, first write on the promoted replica mints 000002.000000000002
```

### Revoked credentials after failover (4c)

```
4c async (catalog_sync none/waitaof): revoke acked [b'000001.000000000002', 1]; after failover the key is BACK: {"status":"Active"}
4c replica barrier (catalog_sync replica): DDB.CX -> [..., 1], WAIT 1 1000 -> 0, WAITAOF 1 0 1000 -> [1, 0] after 1081 ms
   (WAIT answered 0 < 1: Cat::run returns NotDurable, the revoke is reported failed, ExtendDB answers 503); after failover the key is present (revoke was never acknowledged)
```

With async replication a revoked key returns after a lagged failover. The mitigation is `catalog_sync = "replica"`: a revocation is acknowledged only once a replica holds it, so a failover to that replica cannot resurrect it (it needs the failover to pick an acknowledged replica: Sentinel and cluster failover prefer the most advanced one). Cost, healthy replica, one client (`failover-*.txt`):

| Barrier | everysec p50 / p99 | always p50 / p99 |
|---|---|---|
| none | 57.6 / 87.0 µs | 3,606 / 5,972 µs |
| `WAIT 1` | 93.4 / 132.7 µs | 5,583 / 6,770 µs |
| `WAITAOF 1 0` (patched) | 1,004 / 1,004 ms | 3,633 / 4,791 µs |
| `WAITAOF 1 1` | 1,004 / 1,914 ms | 1,003 / 1,004 ms |
| `WAIT 1` + `WAITAOF 1 0` (`replica`) | 1,004 / 1,004 ms | 5,595 / 12,847 µs |

`WAITAOF 1 1` costs about 1 s even under `always`: a replica answers the primary's GETACK while processing the stream, before its own fsync in beforeSleep (`valkey@6c11c7f:src/replication.c:1921`, `src/server.c:2066-2078`), and reports the fsync in its next once-a-second ACK (inferred from the code and the measurement). Hence `replica` = `WAIT 1` + local `WAITAOF`. Epoch fencing alone does not help here: a revocation is a delete, and a lost delete has no version to fence.

Item writes get the same option, `data_sync_replicas = 1` (`WAIT 1` in the write's pipeline, `engine/data.rs:138`): `tests/stress/module-native/replica_sync.py` "200 PutItem with WAIT 1: 0.94 ms each (boto3, sequential); PASS PutItem with the replica stopped: 503 ServiceUnavailable" (`durability/replica-data-sync.txt`).

### kill -9 (4d)

`tests/stress/rust-module/durability.py` on module-native (`durability/kill9.txt`):

```
appendfsync=everysec: 6667 acknowledged increments over 32 keys (3844 before kill -9 of pid 31466); lost acknowledged: 0 on 0 keys []
appendfsync=always: 6493 acknowledged increments over 32 keys (3638 before kill -9 of pid 32386); lost acknowledged: 0 on 0 keys []
```

Process crash only (page cache survives); a host crash under everysec can lose about 1 s.

ConsistentRead and read-your-writes: all reads go to the primary; no in-process cache.

## 8. Performance

### Nothing stalls the server (criterion 5)

`tests/stress/module-native/stall.sh` under `up.sh` (server CPUs 8-11, loadgen 4-7; `results/options/module-native/stall-1m/`): 1,000,000 items of about 200 B in `big`; extenddb-bench's open-loop loadgen runs GetItem at 1,000/s on a separate table for the whole test (10 s steps); a separate process PINGs Valkey every 1 ms; Valkey's `latency-monitor-threshold` is 1 ms and SLOWLOG logs commands over 1 ms. Phases: UpdateTable adding a GSI until ACTIVE, CreateBackup until AVAILABLE, DeleteTable until every key of the table is gone.

| Phase | Took | Longest command (LATENCY `command` max) | SLOWLOG max (last 128 over 1 ms) | PING max | GetItem p99 per 10 s step during the phase |
|---|---|---|---|---|---|
| GSI backfill, 1M items | 208 s | 7 ms | 2.2 ms (`DDB.BFSTEP`) | 17.9 ms | 1.2 to 1.4 ms, one step 6.8 ms |
| Backup (snapshot) | 6.3 s | under 1 ms (no event) | none | 0.8 ms | 1.1 ms |
| DeleteTable, 1M items | 103 s | 4 ms | 2.1 ms (`DDB.DROPSTEP`) | 17.6 ms | 1.1 to 1.3 ms, one step 15.5 ms |
| Idle, after the phases | | | | | 0.5 ms, one step 14.3 ms |

Against the targets (no stall over 5 ms, GetItem p99 under 2 ms): backup and DeleteTable meet the stall target, GSI backfill misses it once (7 ms; the steps are 256 items, and most take under 2.2 ms). GetItem p99 is 1.1 to 1.4 ms in 18 of 20 steps during the jobs, against 0.5 ms idle; the two outliers (6.8 and 15.5 ms) match an idle step at 14.3 ms that coincides with a compile on the host (01:32:25), so they are host noise, not Valkey: the longest Valkey command in those windows was 7 ms. The host also ran the PostgreSQL baseline benchmark and a conformance run. The first run of the same test with the host busier (`stall-1m-noisy/`) showed a 115 ms `aof-write` event: an AOF rewrite's fsync contending for the disk blocked the main thread's AOF write, Valkey's own behavior under disk pressure, not a module command. The old rust-module answers: one `DDB.SCAN` over 1M items took 362 ms, and over 1M hash-only partitions 1.73 s (`backup/stall-1m*.txt`).

Round 4 rerun (`results/options/module-native-r4/stall-1m/stall.txt`, same script, server CPUs 16-23, loadgen 24-27, at `c754ee4`) with `DDB.BFSTEP` time-bounded at 1 ms:

```
gsi-backfill took   225.1 s | PING (separate process, every 1 ms) n=202800 p50=0.033 p99=1.530 max=15.944 ms
             LATENCY LATEST (event, time, latest ms, max ms, ...) [['command', 1796032441, 1, 2, 4257, 4240], ['aof-write-alone', ..., 1, 2, 8, 7], ['aof-write', ..., 1, 2, 8, 7], ['fork', ..., 6, 6, 6, 1]]
             SLOWLOG entries over 1 ms: 128, max 1764 us, commands ['DDB.BFSTEP']
             GSI query g=g0007 Count=1000 (expect 1000)
backup       took     6.1 s | ... LATENCY LATEST []  SLOWLOG entries over 1 ms: 0
delete-table took   103.1 s | ... LATENCY LATEST [['command', ..., 2, 4, 2005, 1953]]  SLOWLOG max 2131 us ['DDB.DROPSTEP']
gsi-backfill loadgen GetItem 1000/s, 14 steps overlapping: p50 max 0.36 ms, p99 max 1.37 ms, max 16.46 ms, errors 0
backup       loadgen GetItem 1000/s, 1 steps overlapping: p50 max 0.36 ms, p99 max 1.08 ms, max 2.25 ms, errors 0
delete-table loadgen GetItem 1000/s, 6 steps overlapping: p50 max 0.34 ms, p99 max 1.40 ms, max 3.55 ms, errors 0
```

Largest command during the backfill 2 ms (was 7 ms), DeleteTable 4 ms, backup under 1 ms: every phase meets the 5 ms target; GetItem p99 at most 1.40 ms in every step (round 3 had two steps at 6.8 and 15.5 ms). The 6 ms `fork` is the AOF rewrite's fork, not a command. The PING max of 15.9 ms during the backfill is not explained by any Valkey latency event over 2 ms besides that fork. The first rerun of this test went ACTIVE after 9 s with 40 of 1,000 entries for `g0007`: the time bound made a step end mid-batch, and the module's walk then ended early when the step's first partition had nothing left (`walk_items`, `crates/xv-ddb-module/src/native.rs`), a latent bug of round 3's walk that the 256-item cut almost never hit. `tests/stress/module-native-r4/gsi_backfill_check.py` reproduced it (100k items: 60% indexed; round 3's build and a 1 s budget: 100%) and passes after the fix at 100k items and with a 20 us budget (`results/options/module-native-r4/gsi-backfill-check.txt`).

### gsi/query under appendfsync always (round 4)

`tests/stress/module-native-r4/gsi_profile.py` (`results/options/module-native-r4/gsi-profile/`): gsi/query at fixed rates under always, with Valkey's commands per op, event-loop cycles per op and time in the AOF write+fsync per cycle (`INFO debug` `eventloop_duration_aof_sum`), plus `MONITOR` of one op. Before is round 3's build, after is this branch; the cluster conformance run shared the disk, so latencies are smoke numbers.

```
before (e128e79)  rate | p50 / p99 ms | cycles per op | AOF write+fsync per cycle | event loop per cycle
                  100 | 5.06 / 6.78  | 7.17 | 404 us | 430 us
                  300 | 10.64 / 38.78 | 5.58 | 508 us | 533 us
                  400 | 36.32 / 43.10 | 1.30 | 1828 us | 1911 us
after             100 | 5.06 / 6.84  | 5.18 | 560 us | 592 us
                  300 | 9.94 / 20.32 | 4.21 | 659 us | 688 us
                  400 | 27.52 / 33.28 | 1.17 | 2037 us | 2129 us
```

The cause: under `appendfsync always` Valkey fsyncs the AOF in the main thread in beforeSleep and writes every reply of that event-loop iteration after it, reads included (`valkey@6c11c7f:src/server.c:2066`, `src/aof.c:1370`). With writes arriving continuously, each round trip of a request waits for the current iteration's fsync, so an op costs about one fsync per sequential round trip. At 400 ops/s the event loop is 95% fdatasync (2.0 of 2.1 ms per cycle) with the server at 0.3 cores: the knee is the fsync rate, not CPU, which is why round 3 saw it fail on p50 with the server idle. `MONITOR` of one op showed 9 sequential round trips: UpdateItem = table record, then the three authorization reads (concurrent), then `DDB.WRITE`; each GSI Query = `HGETALL tblid:<id>` then `HGETALL tbl:<a>:<n>` (ExtendDB's `index_info_by_table_id`) then `DDB.QUERY`. The schema in every write is not the cause: 301 AOF bytes per op, and the fsync cost does not depend on it at this size. Fix: `load_by_id` is one round trip (`DDB.CDEREF`, `crates/xv-ddb-module/src/cat.rs`), so a GSI Query is 2; cycles per op 7.2 -> 5.2, p50 at 400/s 36 -> 28 ms. The rest is ExtendDB's per-request reads (no caching allowed, manual 12) and Valkey's fsync-before-reply; PostgreSQL's group commit does not hold reads behind other sessions' fsyncs. The matrix (below) measures the knee.

### Matrix, round 4: 16 driver cores, patched Valkey (criterion 8)

`bench/matrix/run-all.sh` with `bench/matrix/plan-20261130-r4.txt` (`~/ext-valkey/state/module-native-r4/matrix.sh`): serial, server CPUs 0-7, xvbench on 16-31 (16 cores, as the 2026-11-20 follow-up matrix), the follow-up's knee settings (`XV_KNEE_MAX_STEPS=6`, 20 s knee steps, resolution 1.1, 30 s fixed steps), origin/main's harness merged into this branch. Every Valkey backend ran the patched Valkey; PostgreSQL and SQLite ExtendDB 5252eda; module-native at `b80500a` (code `c754ee4`), hash-functions-eval `f845063`, rust-module `85154f8`. Raw output: `results/options/module-native-r4/matrix/<backend>/<label>/`, tables by `tools/r4-matrix-table.py` (`d0-table.md`, `d1-table.md`, with the lowest failing step's driver and server cores and fail reason). Knee in ops/s (scan/full: scans/s), `(< x)` the lowest failing step.

D0 (Valkey everysec, PostgreSQL `synchronous_commit=off`, SQLite WAL NORMAL):

| Workload | module-native | hash-functions-eval | rust-module | postgres | sqlite |
|---|---|---|---|---|---|
| kv/putitem-1kb | 42000 (< 49000) | 28000 (< 35000) | 13125 (< 14000) | 8312.5 (< 8750) | 3718.75 (< 3937.5) |
| kv/getitem-1kb | 26000 (< 28000) | 44000 (< 48000) | 60000 (< 64000) | 18000 (< 19000) | 7500 (< 8000) |
| kv/updateitem-1kb | 34000 (< 51000) | 11687.5 (< 12750) | 21250 (< 25500) | 5046.88 (< 5312.5) | 1992.19 (< 2125) |
| kv/mixed-rw | 48000 (< 52000) | 10500 (< 11000) | 36000 (< 40000) | 14000 (< 15000) | 11000 (< 12000) |
| cond/put-contention | 48000 (< 72000) | 22500 (< 24000) | 36000 (< 42000) | 6375 (< 6750) | 4125 (< 4500) |
| query/pk-range | 4800 (< 5200) | 1500 (< 1600) | 1200 (< 1300) | 2200 (< 2400) | 1700 (< 1800) |
| scan/full | 23.75 (< 26.125) | 9.5 (< 10.0938) | 13.0625 (< 14.25) | 13.0625 (< 14.25) | 8.90625 (< 9.5) |
| gsi/query | >= 12800 | 2400 (< 2800) | 2800 (< 3200) | 400 (< 425) | 800 (< 900) |
| txn/twi-hotset | 19200 (< 38400) | >= 900 | 1125 (< 1200) | 825 (< 900) | none |

D1 (Valkey always, PostgreSQL `synchronous_commit=on`; hash-functions-eval and rust-module ran four workloads, `-` = not run):

| Workload | module-native | hash-functions-eval | rust-module | postgres |
|---|---|---|---|---|
| kv/putitem-1kb | 13125 (< 14000) | 4812.5 (< 5250) | 13125 (< 14000) | 4812.5 (< 5250) |
| kv/getitem-1kb | 13000 (< 14000) | - | - | 11000 (< 12000) |
| kv/updateitem-1kb | 8500 (< 9562.5) | >= 3187.5 | 11687.5 (< 12750) | >= 3187.5 |
| kv/mixed-rw | 11000 (< 12000) | - | - | 12000 (< 13000) |
| cond/put-contention | 11250 (< 12000) | - | - | 6000 (< 6375) |
| query/pk-range | 1300 (< 1400) | - | - | 2600 (< 2800) |
| scan/full | 21.375 (< 23.75) | - | - | 13.0625 (< 14.25) |
| gsi/query | 325 (< 350) | >= 300 | >= 300 | 400 (< 425) |
| txn/twi-hotset | 6000 (< 7200) | 56.25 (< 60.9375) | 7200 (< 8400) | 1275 (< 1350) |

Reading it:

- **module-native's point-op knees are now server ceilings**: putitem 42,000, updateitem 34,000, mixed-rw 48,000, put-contention 48,000 and twi-hotset 19,200 fail with ExtendDB plus Valkey at 7.2 to 7.4 of 8 server cores and the driver at 5 to 11 of 16 (round 3's 8-core driver was the bound). They equal round 3's values for putitem, updateitem and put-contention; twi-hotset (19,200 vs >= 19,200) and pk-range (4,800) and scan/full (23.75) also match. Against PostgreSQL at equal durability: 5x putitem, 6.7x updateitem, 3.4x mixed-rw, 7.5x put-contention, 2.2x pk-range, 1.8x scan, 23x twi-hotset (D0); 2.7x putitem, 1.9x put-contention, 4.7x twi-hotset, 1.6x scan (D1).
- **getitem is the exception**: 26,000 at D0 with the server at 3.9 of 8 cores and p99 577 ms at 28,000 (round 3: 56,000; rust-module in this run: 60,000). Rechecks at the end of the plan (`getitem` lines of `bench/matrix/plan-20261130-r4-getitem.txt`, `-conn16.txt`; one run each, back to back): round 3's code under this harness 44,000; this branch again 14,000; this branch with 16 Valkey connections fails a fixed step (8,000/s, p99 168 ms) and passes the next (12,000/s, p99 5.4 ms). Every failing step fails on p99 episodes of hundreds of ms at 1.5 to 3.9 server cores, and round 3's code shows the same episodes at fixed steps (4,000/s p99 31 ms, 12,000/s 51 ms); per GetItem both builds send the same Valkey commands at the same cost (`getitem-cmds.txt`: `DDB.GET` 1.0 per op, 1.5 us). So the knee is set by when a tail episode lands in a 20 s step. Whether this branch has more of them is **not established**; the episodes' cause is not found.
- **D1 losses**: gsi/query 325 vs 400 (fails on p50 26.6 ms > 20 ms at 350/s, server 0.3 cores: the fsync-per-round-trip bound of section 8; round 3 failed the same step at p50 35.7 ms, so the round trip removed lowered the latency but not the knee by a bisection step), pk-range 1,300 vs 2,600 and mixed-rw 11,000 vs 12,000, both failing on p99 tails (146 and 112 ms) with the server at 2 cores. Under always every read waits for the event loop's fsync whenever any write is in flight (section 8), and the host was not quiet (below).
- **The host was shared.** Another session ran on this box during the matrix (its Valkey containers pinned to CPUs 0-15, Rust compiles and test runs): the noise sampler (`noise.jsonl`) measured foreign load averaging 1.2 to 2.4 cores per run with peaks of 12 cores, for example 11.9 cores of `rustc` at 11:04:15, during module-native's getitem knee steps. hash-functions-eval and rust-module came out far below the 2026-11-20 follow-up matrix on writes (rust-module putitem 13,125 vs 49,000, twi-hotset 1,125 vs 9,600; hash-functions-eval mixed-rw 10,500 vs 44,000), and the stock-Valkey reruns did not settle why: rust-module putitem 13,125 (D0 run) and 35,000 (rerun) on the patched build against 49,000 on stock (`everysec-stock`, `everysec-patched2`), each run failing on p99 episodes, not at server saturation, except stock's (7.1 cores). module-native's putitem on the patched build (42,000 at 7.2 cores) equals round 3's on stock, so the patch does not cap write throughput there; a cost of PRs 240/241 for other write paths is not ruled out and is a review item for the PRs. Treat this matrix's cross-backend gaps as indicative where a knee failed on p99 tails at low server CPU; the server-CPU-bound module-native knees are the reliable numbers.

### Matrix, round 3: equal durability (criterion 8)

`bench/run-matrix.sh --profile full` on this box, serially, server on CPUs 16-23 (8 cores, as the prior matrix), xvbench on 24-31 (8 cores; the prior matrix gave it 16), `XV_KNEE_MAX_STEPS` 5 for module-native and 2 for the baselines (PostgreSQL fails its 2x step everywhere, so its knees are real), PostgreSQL and SQLite rebuilt at 5252eda and rerun in the same session. Raw output: `results/options/module-native/bench/{d0,d0-native,d1,d1-native}/`, tables by `tools/bench-table.py`, knee bounds by `tools/bench-bounds.py` (`bench/d0-bounds.txt`). Classes per the draft RFC (lines 609-617): **D0** = Valkey `appendfsync everysec`, PostgreSQL `synchronous_commit=off` (its first run in this project), SQLite WAL `synchronous=NORMAL`. **D1** = Valkey `appendfsync always`, PostgreSQL `synchronous_commit=on`. SQLite's mode is hard-coded (`extenddb@5252eda:crates/storage-sqlite/src/sqlite_util.rs:27`): `NORMAL` in WAL mode does not fsync each commit, so SQLite is D0 only.

#### D0

Knee (ops/s; scan/full in scans/s), then p50 / p99 at the 25%-of-reference fixed step (xvbench reads about 1 ms high at p50, recommendation.md:541):

| Workload | PostgreSQL (sync_commit off) | SQLite (NORMAL) | module-native (everysec) |
|---|---|---|---|
| kv/putitem-1kb | 7000; 1.70 / 5.12 ms | 3937.5; 1.77 / 38.82 ms | 42000; 1.26 / 2.54 ms |
| kv/getitem-1kb | 16000; 1.39 / 2.33 ms | >= 32000; 1.24 / 2.62 ms | 56000; 1.28 / 2.76 ms |
| kv/updateitem-1kb | 2921.9; 1.82 / 3.07 ms | 3187.5; 1.50 / 37.50 ms | 34000; 1.27 / 2.52 ms |
| kv/mixed-rw | 6000; 1.61 / 42.91 ms | 11000; 1.57 / 3.32 ms | 48000; 1.29 / 2.48 ms |
| cond/put-contention | 3750; 1.78 / 2.95 ms | 4125; 1.51 / 8.16 ms | 48000; 1.25 / 2.50 ms |
| query/pk-range | 1100; 3.45 / 5.22 ms | 1600; 3.28 / 4.99 ms | 4800; 3.15 / 4.41 ms |
| scan/full | 9.5; 305 / 319 ms | 8.3; 353 / 381 ms | 23.8; 217 / 227 ms |
| gsi/query | 400; 16.58 / 18.16 ms | >= 800; 15.88 / 20.19 ms | >= 6400; 2.53 / 3.74 ms |
| txn/twi-hotset | 900; 4.24 / 6.83 ms | 675; 2.24 / 17.55 ms | >= 19200; 1.46 / 2.71 ms |
| bytes per kv item | 1,216 (on disk) | 1,426 (file + WAL) | 1,201 (`used_memory`) |

What bounded the knees (`bench/d0-bounds.txt`, the lowest failing step): module-native's point workloads (putitem, getitem, updateitem, mixed-rw, put-contention) are **driver bound**: xvbench used 6.4 to 7.3 of its 8 cores with 70 to 90 ms send lag while the server used 4 to 7 cores, so those knees are lower bounds. pk-range (server 6.7 cores) and scan/full (7.0 cores) are server bound; twi-hotset and gsi/query passed every step tried. PostgreSQL is server latency or CPU bound everywhere with the driver under 5 cores.

Beside the prior matrix (`results/matrix/2026-11-20-followup/SUMMARY.md` on main: rust-module at 2ef5613, 16 driver cores, everysec): putitem 49,000, getitem 48,000, updateitem 34,000, mixed-rw 44,000, put-contention 48,000, pk-range 3,000, scan/full 14.2, gsi/query 6,400 (bracketed), twi-hotset 9,600; hash-functions 35,000 / 60,000 / 29,750 / 44,000 / 42,000 / 1,600 / 2.7 / 6,400 / 4,800. module-native's pk-range (4,800 vs 3,000) and scan/full (23.8 vs 14.2) gains come from Query and Scan being one module call per page with items stored compressed (fewer bytes copied out of Valkey); the driver-bound point-op knees cannot be ranked against the prior 16-core-driver numbers.

#### D1

| Workload | PostgreSQL (sync_commit on) | module-native (always) | module-native (always) + replica, `catalog_sync replica`, `data_sync_replicas 1`, 64 connections |
|---|---|---|---|
| kv/putitem-1kb | 7000; 2.73 / 6.58 ms | 13125; 6.05 / 9.07 ms | about 6,000 (3,500/s passes, 7,000/s delivers 6,074); 18.05 / 21.63 ms at 1,000/s |
| kv/getitem-1kb | 16000; 1.41 / 3.84 ms | 56000; 1.28 / 2.78 ms | not run |
| kv/updateitem-1kb | 4250; 2.71 / 4.76 ms | 10625; 5.95 / 9.61 ms | not run |
| kv/mixed-rw | 3000; 1.52 / 115.58 ms | 40000; 5.70 / 9.14 ms | not run |
| cond/put-contention | 6000; 1.95 / 4.39 ms | 36000; 2.63 / 7.96 ms | not run |
| query/pk-range | 1600; 3.43 / 5.27 ms | 4800; 3.15 / 4.43 ms | not run |
| scan/full | 9.5; 311 / 320 ms | 23.8; 220 / 233 ms | not run |
| gsi/query | 400; 17.68 / 20.27 ms | **325**; 5.02 / 7.24 ms | not run |
| txn/twi-hotset | 900; 5.52 / 885 ms | 4800; 4.59 / 7.27 ms | not run |

The replica column is a loadgen run, not the matrix (`tests/stress/module-native/replica_bench.sh`, `bench/d1-replica-spot/summary.txt`; same box, server CPUs 8-15): the matrix run of the replica variant answered 503 to every request (`bench/d1-native/module-native-replica-failed-4-connections/`). Cause: `WAIT` blocks its connection until a replica acknowledges (about 5 ms under always), and the backend multiplexes all requests over `connections` (default 4), so throughput is capped near connections / WAIT time; past it requests queue behind WAITs and hit the 1 s command timeout. With 64 connections the variant works: PutItem 1,000/s p50 18.05 / p99 21.63 ms, 3,500/s p50 18.89 / p99 25.50 ms, and it tops out near 6,000/s; the same runs without the replica (`module-native/`) gave p50 4.92 / 6.46 ms and passed 10,500/s. So synchronous replication of item writes costs about 3x p50 latency and half the throughput under always; for catalog writes alone (the mitigation criterion 4c needs) it costs 2 ms each (section 7). **Proposed**: a dedicated connection pool for writes that WAIT, or a module-side wait on the replica offset.

Bounds (`bench/d1-bounds.txt`): module-native putitem and updateitem fail at 2.5 cores on p99 (fsync latency), twi-hotset on p50 at 2.3 cores, getitem and mixed-rw on the driver. The one D1 loss is **gsi/query, 325 vs PostgreSQL's 400**: it fails on p50 (35.7 ms at 350/s) with the server at 0.3 cores, so it is fsync latency in the update-then-query chain, not CPU; its p50 at the 100/s step (5.0 ms) is a third of PostgreSQL's. Cause not established; a candidate is AOF volume: every `DDB.WRITE` replicates verbatim with the table's whole schema in its payload (**proposed**: a schema digest instead). Prior matrix under always: rust-module putitem 14,000, updateitem 12,750, twi-hotset 8,400; hash-functions 10,500 / 8,500 / 487.5; PostgreSQL 7,000 / 4,250 / 1,200. twi-hotset here (4,800) is below rust-module's 8,400 at 2ef5613 on a busier host; not explained.



### Latency spot checks (extenddb-bench loadgen, open loop)

PutItem 1 KB at 3,500/s for 30 s (`bench/matrix/spot-check.sh` on main; `results/options/module-native/bench/spot/`): module-native everysec p50 0.373 / p99 1.627 ms; PostgreSQL synchronous_commit=off 0.624 / 0.801 ms; SQLite NORMAL 0.498 / 31.487 ms; module-native always 6.095 / 9.983 ms; PostgreSQL synchronous_commit=on 2.131 / 12.391 ms. At D0 module-native has the lowest p50 (0.37 ms: sub-millisecond at the loadgen) and a p99 between PostgreSQL's and SQLite's. At D1 its p50 is 2.9x PostgreSQL's (Valkey fsyncs the AOF before it answers each event-loop batch; why PostgreSQL's commit is cheaper here was not measured); its p99 is lower than PostgreSQL's.



## 9. Memory footprint

`tests/stress/module-native/mem.sh` (the smoke kv group, 10,000 items of 1,000-byte `val` + `pk` + `cnt`, `used_memory` delta as `bench/run.sh` computes it; `results/options/module-native/memory/bytes-per-item.txt`):

```
## XV_NO_ITEM_COMPRESSION=1 (stored items raw, the prior format)
kv items 10000: used_memory 1988056 -> 17937320, 1594 B/item
## default (zstd level 1 for items over 256 B)
kv items 10000: used_memory 1988184 -> 14008680, 1202 B/item
```

Against rust-module 1,577 (1,594 here with this stage's table state and TTL bookkeeping), PostgreSQL 1,216 on disk, SQLite 1,429. The fix: stored items carry a format byte and are zstd level 1 compressed above 256 B when that saves an eighth (`crates/xv-ddb-proto/src/lib.rs:245-275`). The module stores and returns the compressed bytes; the client decompresses, so GetItem costs Valkey no extra CPU and moves fewer bytes. The 1,030-byte item fell out of jemalloc's 1,280-byte class into 768. Caveat: the bench payload is random alphanumeric (about 6 bits per byte), so the saving is entropy coding only; incompressible items stay raw (no loss), JSON-like text compresses more. The remaining 430 B per item are the Valkey key (robj, dict entry, a 60-byte key name with the 36-character table id), the partition struct and the directory member. **Proposed**: short table ids in key names (about 40 B) and a module-native directory instead of a sorted set (about 50 B).

## 10. Operational requirements

- Valkey 8.0+ with modules (built and tested on `6c11c7f`). Self-managed only: ElastiCache and MemoryDB cannot load custom modules.
- `loadmodule libxv_ddb_module.so`; module and backend built from one commit (wire range check).
- Startup refuses an evicting `maxmemory-policy` and, outside `profile = "ephemeral"`, AOF off, read through `INFO memory` / `INFO persistence` (no CONFIG, no MODULE LIST). Evidence `results/options/module-native/robustness/startup-refusals.txt`: init and serve both refuse with "Valkey maxmemory-policy is allkeys-lru; this backend needs noeviction" and "Valkey AOF is off (aof_enabled:0); profile Latency needs appendonly yes".
- Error mapping (`crates/storage-valkey/src/errors.rs:18`): OOM -> LimitExceeded (400); BUSY, LOADING, READONLY, MASTERDOWN, TRYAGAIN, CLUSTERDOWN, I/O -> Transient (503, SDKs retry); module validation -> ValidationException. Measured (`robustness/oom-busy.txt`): PutItem on a full instance 400 LimitExceededException; GetItem, DeleteItem, `delete-access-key` and DeleteTable succeed on the full instance; BUSY (a Lua loop past `busy-reply-threshold`) gives 503 ServiceUnavailable.
- Panics: an injected panic answers `DDBPANIC injected by DDB.DEBUGPANIC`, the server keeps the same `process_id` and answers PING (`robustness/panic-and-wire.txt`). A panic mid-apply can leave that command's keys partly written and unreplicated; every command checks before it writes, so the window is the apply phase.
- Rolling upgrade: module N accepts wire `[N-1, N]` (`WIRE_MIN`); upgrade replicas first (they apply the old primary's replicated commands), fail over, then restart ExtendDB instances on the new version. Today `WIRE_MIN = WIRE = 2`: the first wire change must keep decoding the previous payloads for one version. Analyzed, not tested.
- Cluster: the catalog in one slot, each table in one slot (section 6); `destroy` refuses in cluster mode; the module declares atomic slot migration support.

## 11. Risks and open questions

1. **Major: catalog rollback on failover with async replication.** Measured (4c). Resolved by `catalog_sync = "replica"` at about 2 ms extra under `always`, 1 s under everysec with the WAITAOF patch; needs a failover controller that promotes an acknowledged replica.
2. **Major: WAITAOF under everysec is broken in Valkey 8.0+.** Without the fix, `waitaof` under everysec gives no fsync guarantee. Resolve: madolson/valkey PR 240 (needs review, then upstream); PR 241 removes the 1 s floor of `WAITAOF n>=1` (section 7).
3. **Major: module deployment.** Self-managed only; a module crash is a server crash (panics are caught, aborts in C are not).
4. **Major: synchronous item replication by WAIT is head-of-line blocking.** `WAIT` holds its multiplexed connection; with 4 connections the replica variant failed every request under load (section 8). Resolve: a write pool sized for it or a module-side replica-offset wait. Catalog-only replication (criterion 4c) is unaffected at its write rates.
5. **Resolved (round 4): GSI backfill step outlier.** `DDB.BFSTEP` is time-bounded (1 ms); 1M-item backfill max command 2 ms, GetItem p99 at most 1.40 ms (section 8).
6. **Minor (round 4): cluster mode is one shard per table.** A table cannot outgrow one shard or one core, and transactions across tables are refused (section 6, with the proposed design for multi-shard tables).
7. **Minor (round 4): gsi/query under always is fsync-bound.** Each sequential round trip of a request waits for an event-loop fsync (section 8); ExtendDB's per-request catalog reads set the round-trip count.
8. **Minor: unbounded walks left:** a Scan on an LSI walks partitions without that LSI; `DDB.SFIRST` is linear in a shard's records; backup listings are O(backups) client-side.
9. **Minor: several ExtendDB servers on one Valkey all run the background task**; steps are idempotent and version-checked, so they only repeat work.

## 12. Roadmap dependencies

- ExtendDB: none required (built on 5252eda unchanged). Nice to have: serde on `Expr`/`UpdateAction` (`extenddb@5252eda:crates/core/src/expression/ast.rs`), so the module needs no hand-written AST encoding; the harness writes `deps/LOCK` into `summary.json` regardless of the checkout used.
- Valkey: the WAITAOF fixes, https://github.com/madolson/valkey/pull/240 (everysec acks before fsync) and https://github.com/madolson/valkey/pull/241 (replica reports its fsync promptly), staged on the fork for review, not yet upstream.

## Against the upstream RFC

Roberto Luna-Rojas's draft (ExtendDB PR #1396) and Leeroy Hannigan's review, mapped to this design.

### Leeroy's blockers

| Item | This design | Evidence |
|---|---|---|
| B1 replayed TWI fails | Token checked and written inside `DDB.TXN` before any condition (rust-module), so a replay returns success | rust-module functional "replay and mismatch"; paritysuite transactions pass |
| B2 old stream shard model | Lineage shard ids, 40-digit epoch-prefixed sequence numbers, per-record creation time, worker `retention_hours`, AT_TIMESTAMP | engine test 4c |
| B3 no rollback after a failed Function | Module commands check everything before the first write; `DDB.CX` runs every precondition first and only allowlisted ops that cannot fail on keys this backend owns; panics caught | `cat.rs` docs; panic test |
| B4 durability profiles | RDB-only and eviction refused at startup; catalog barrier per profile; failover loss measured and closed by `replica`; WAITAOF bug measured and patched | section 7 |
| B5 gate not evaluable | Section 8 reports D0 and D1 side by side, PostgreSQL rerun in the same session, loadgen spot checks for latency | section 8 |

### Leeroy's M-items

| Item | This design |
|---|---|
| M1 round-trip table | Every DataEngine call is one command; BatchGet/Write stay the engine's per-item loop (one round trip each); no trait change asked. |
| M2 long Functions | No Lua; module commands are bounded (pages 10,000 items / 8 MiB, backfill 256, drop 512, snapshot 256 partitions / 4 MiB, restore 250 items / 1 MiB). Measured: section 8, "Nothing stalls the server". |
| M3 L1 metrics | Not addressed. |
| M4 baselines | PostgreSQL and SQLite rerun at 5252eda in this session (section 8). |
| M5 TTL attribute on writes | The write reads the TTL attribute from the table state hash in the same command; no `TableKeyInfo` change. |
| M6 GSI presence cache, stale entries, multi-attribute keys | No cache: the module takes the GSI list from the table state hash on every write; backfill steps run in the module against the current item, so no stale entry. Multi-attribute GSI keys are `tuple` encodings (rust-module). |
| M7 delete paths, destroy | DeleteTable incremental by table id; directory entries removed when a partition empties; `destroy` walks the prefix with SCAN in batches and refuses while a server or migration holds the catalog. |
| M8 item version | No item versions exposed; catalog versions `<epoch>.<seq>` never reset or repeat (4b). |
| M9 migrations vs ADR-0023, global Functions | ADR-0023 ledger with checksums, migration lock, serving registrations (`migrations.rs`); the module is versioned by its wire range, not a global library name. |
| M10 full instance | `ddb.write`/`ddb.txn`/`ddb.cxf`/`ddb.dropstep` run under OOM for deletes only; measured. |
| M11 search mode | Exact vector search in the module (`DDB.VSCAN`, section 2); no ANN, per ADR-0004. |
| M12 Phase 1 exit | Transactions, streams, TTL, backups all built in one phase. |
| M13 managed services | Not met: modules cannot load on ElastiCache or MemoryDB (accepted for this tier). |
| M14 backups | Store-backed snapshots via `SnapshotEngine`, no second in-memory copy beyond copy-on-write pre-images (capped at 1 GiB per session). |
| M15 replica reads | Primary only. |
| M16 per-backend rules | Inherited from rust-module's module (REMOVE-only updates on a missing key write nothing, no REMOVE record for a missing item, TWI key checks first). |

### Roberto's open questions

| # | Answer here |
|---|---|
| 1 Reference hardware | This box, 8 server cores pinned, loopback; section 8. |
| 2 Client library | redis-rs 1.8 (rust-module decision). |
| 3 Item blob | Compact binary with a format byte; zstd above 256 B (section 9). The format byte is the migration path. |
| 4 Search visibility | N/A (no search). |
| 5 Server-thread interference | Caps listed under M2; measured in section 8. |
| 6 HNSW | N/A. |
| 7 Snapshot design | Built: per-item copy-on-write sessions; the write-path check is one atomic load when no session is open. |
| 8 Durability default | Catalog barrier separate from data durability; `latency` default with `waitaof` (needs the Valkey fix to mean fsync), `durable` adds `replica`. |
| 9 Managed Valkey | No (module). |
| 10 Gate values | Section 8 gives D0 and D1 knees and p50/p99 beside PostgreSQL and SQLite. |
