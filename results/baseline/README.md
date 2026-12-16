# Baselines (stage core, provisional)

Pinned ExtendDB `2ef5613`, binaries `deps/bin/extenddb-{postgres,sqlite}`. Machine: 32 cores, Amazon Linux 2. Server CPUs 0-7, driver 16-31; conformance suites ran on 8-15 at the same time, so bench-matrix reruns these on a quiet machine.

## Conformance

| Suite | PostgreSQL | SQLite | Source |
|---|---|---|---|
| paritysuite, pass / fail / skip of 1,920 | 1611 / 244 / 65 | 1662 / 251 / 7 | `conformance/{postgres,sqlite}/parity.json` |
| run-tests --pytest, main session (serial) | 5672 passed, 0 failed, 110 skipped, 1 error | 5752 passed, 0 failed, 31 skipped | `conformance/postgres-pytest`, `conformance/sqlite-pytest` |
| run-tests --pytest, extra sessions | CLI lifecycle 40 passed, 16 skipped, 0 failed (rerun with the PostgreSQL admin URL) | backup-store wire 14 passed, 5 skipped | `conformance/postgres-pytest-cli`, `conformance/sqlite-pytest` |
| run-tests --comprehensive | 668 / 0 / 0 | 668 / 0 / 0 | `conformance/{postgres,sqlite}/comprehensive.log` |
| run-tests --rust-integration --release | 570 / 0 / 0 | 570 / 0 / 0 | `conformance/{postgres,sqlite}/rust-integration.log` |
| run-tests --external | N/A: no `external-suites.toml` in the pinned checkout | N/A | `conformance/*/external.log` |

PostgreSQL's 1 main-session error (`test_cli_settings_redaction.py::TestSettingsRedactionPostgres::test_list_and_get_mask_key_and_connection_string`) needs `EXTENDDB_TEST_PG_ADMIN_CONNECTION_STRING`; it passes in the `postgres-pytest-cli` rerun that sets it. With that, both baselines have zero failures in ExtendDB's own suites.

The `pytest` rows in `conformance/{postgres,sqlite}/summary.json` are superseded: that first pass used 8 xdist workers (login limiter 429s) and leaked `EXTENDDB__SERVER__PORT` into tests that start servers. See bench/README.md "Conformance".

## Bench (full profile)

PostgreSQL knee from the calibration search `bench/postgres-calibrate-20261120T022442Z` ("knee (< first failing rate)"); everything else from the fresh-instance run `bench/postgres-full-20261120T040559Z`, where every step at 25/50/75% and at the knee passed. SQLite: `bench/sqlite-full-20261120T032600Z`, 2 knee steps. p50 / p99 in ms at the 50% fixed rate; CPU = server CPU seconds per 1,000 ops at that rate.

| Workload | PG knee | PG p50 / p99 | PG CPU | SQLite knee | SQLite p50 / p99 | SQLite CPU |
|---|---|---|---|---|---|---|
| cond/put-contention | 6000.0 (< 6500.0) | 1.99 / 4.84 | 0.62 | 4500.0 (< 5250.0) | 1.63 / 17.54 | 0.49 |
| gsi/query | 400.0 (< 425.0) | 17.57 / 20.05 | 6.94 | >= 800.0 | 14.93 / 22.43 | 3.32 |
| kv/getitem-1kb | 16000.0 (< 20000.0) | 1.76 / 2.96 | 0.27 | >= 32000.0 | 1.44 / 2.48 | 0.21 |
| kv/mixed-rw | 16000.0 (< 20000.0) | 1.81 / 4.98 | 0.34 | 11000.0 (< 12000.0) | 1.45 / 24.91 | 0.3 |
| kv/putitem-1kb | 7000.0 (< 7500.0) | 2.73 / 8.26 | 0.55 | 3937.5 (< 4375.0) | 1.96 / 47.1 | 0.5 |
| kv/updateitem-1kb | 4250.0 (< 4500.0) | 3.47 / 5.24 | 0.76 | 3187.5 (< 3718.75) | 1.71 / 41.34 | 0.6 |
| query/pk-range | 1600.0 (< 1800.0) | 4.12 / 5.67 | 2.63 | 1400.0 (< 1600.0) | 4.41 / 6.09 | 3.73 |
| scan/full | 9.5 (< 10.0) | 359.17 / 399.36 | 354.03 | 7.125 (< 8.3125) | 566.78 / 644.1 | 626.95 |
| txn/twi-hotset | 1200.0 (< 1300.0) | 5.46 / 10.87 | 4.31 | 600.0 (< 675.0) | 3.21 / 19.14 | 2.23 |

Storage per 1 KB kv item: PostgreSQL 1216 bytes (pg_database_size of the data db), SQLite 1429 bytes (file + WAL).

Durability: PostgreSQL synchronous_commit=on, fsync=on. SQLite journal_mode=WAL, synchronous=NORMAL (hard-coded in storage-sqlite).

Wall time: PostgreSQL full 1997 s (1 knee step), SQLite 2318 s (2 knee steps), PostgreSQL calibration 3672 s.
