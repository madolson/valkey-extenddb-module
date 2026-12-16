# Summary: a Valkey storage backend for ExtendDB

2026-11-21, revised after the follow-up round. Citations: `docs/recommendation.md`.

**Recommendation.** Build `valkey-extenddb-storage` module-free first: the hash-functions layout (hashes plus one Lua library over FCALL or EVALSHA) as an Experimental backend with a SQLite catalog, after a small ExtendDB prerequisites RFC, with the native Rust module as the self-managed tier of the same crate. EVALSHA makes hash-functions the only built layout that can run on every ElastiCache type, serverless included, at no measured throughput cost. The module still wins wherever Valkey does the work; if the target is self-managed only, file it first.

## Options

Paritysuite passes of 1,920 (PostgreSQL 1611). Knee vs PostgreSQL's, AOF everysec unless noted, follow-up matrix with real ceilings (json, search, wasm not rerun: `>=` means never failed at 2x). Point ops are bound by ExtendDB's CPU; no knee is driver-bound.

| Option | Paritysuite | Performance vs PostgreSQL | Runs on | Verdict |
|---|---|---|---|---|
| hash-functions (FCALL or EVALSHA) | 1590 | point ops 2.75-7x; pk-range 1x; always: putitem 1.4-1.5x, hot txn 0.41-0.44x | all ElastiCache types (serverless emulated), self-managed | **First backend** |
| rust-module | 1611 (= PG) | point ops 2.75-8x; pk-range 1.9x; scan 4.8-6x the others; always: putitem 2x, hot txn 7x | self-managed only | **Self-managed tier** |
| pathhash + PHRANGE | 1608 | point ops 2.25-7x; pk-range 1x; always: hot txn 0.59x | self-managed `unstable` + PR; ElastiCache later | Revisit at ElastiCache release |
| json | 1608 | point ops >= 2x; always hot txn 0.44x | node-based ElastiCache (untested) | Reject: JSON adds nothing |
| search | 1557 | pk-range 0.38x; always updates 0.13x | unknown | Reject: no exact range index |
| wasm | 764 | point ops >= 2x | self-managed only | Reject: slower than native |

**EVALSHA.** Same per-test conformance as FCALL, 0 acknowledged writes lost across script-cache flushes and failover, 2-10% more Valkey CPU per call, same knees within one bisection step. Serverless still lacks WAIT/WAITAOF and cross-slot transactions, and its GSIs are non-atomic (always cluster mode).

**PATHHash.** PHRANGE (https://github.com/madolson/valkey/pull/230) turns a reverse read at the end of a 1M-item partition from 138,756 µs into 115 µs and cuts pk-range CPU 16%, but moves no knee except scan: ExtendDB caps pk-range at 1,600. It still trails rust-module on pk-range (1,600 vs 3,000), scan (3.0 vs 14.2/s) and hot transactions under always (712.5 vs 8,400/s).

**valkey-search for ranges.** No string range, f64 NUMERIC, lossy TAG, O(matches) sorted pages; a sorted set beat it on speed, CPU and memory. It would need a binary-safe, byte-ordered field with range queries and keyset seek.

## Ranked RFCs

1. **A. ExtendDB prerequisites.** Small, unblocks every backend.
2. **C. Module-free backend (FCALL or EVALSHA).** Widest reach; Streams, backups and a Valkey-side lease to build first.
3. **B. Rust module backend.** Most complete and fastest; self-managed only.
4. **E. Cluster outbox for GSIs and Streams.** More urgent: serverless is always cluster mode.
5. **D. PATHHash backend.** Waits for PATHHash and PHRANGE on ElastiCache; no everysec edge over C.

## Top risks

1. **Durability short of DynamoDB's contract.** Async replication; WAITAOF unmeasured and unavailable on serverless; failover and host crash barely tested.
2. **Managed claims untested.** Serverless was emulated by renaming commands; nothing ran against a real endpoint.
3. **ExtendDB Query CPU cliff** (2.8 to 4.4 ms per query between 1,600 and 1,700/s) caps module-free range throughput. Cause unknown.

## Next steps

File RFC-A. Move the managed-service startup fixes into the shared crate and test hash-functions-eval on real ElastiCache (P10, P7). Build Streams and backups for RFC-C.
