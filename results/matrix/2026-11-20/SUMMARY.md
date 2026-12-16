# Bench matrix, 2026-11-20

Every backend ran serially on one quiet host with the same harness, profile, rates and CPU pinning. All Valkey options beat PostgreSQL on every point workload (each passed 2x PostgreSQL's knee, the highest rate tested), and on GSI and hot-set transactions with AOF `everysec`. Only rust-module beats PostgreSQL on range reads and full scans. json, pathhash and hash-functions match it on query/pk-range (1600/s) but trail on scan/full (2.4 to 5.3/s vs 8.3), and search trails on both (600/s, 0.6/s). Under AOF `always`, hot-set transactions fall to 300 to 675/s on every Lua/Function option (PostgreSQL 1200) while rust-module still passes 2400. Absolute latencies below about 3 ms carry a 1 ms driver offset (see Spot checks), so compare backends by knee and tail, not by sub-millisecond p50 differences.

## Knees

Highest passing rate, ops/s. `>= x` means the search never failed: x is the last rate tried, 2x PostgreSQL's knee. A knee below the 25% fixed rate means the knee search bisected under a failed fixed step. wasm implements point ops only (`reports/wasm.md`); its GSI and txn tables are refused at setup (`wasm/everysec/setup.json`) and those workloads were not run.

| Workload | PG knee (ref) | postgres | sqlite | json | pathhash | search | rust-module | hash-functions | wasm |
|---|---|---|---|---|---|---|---|---|---|
| kv/putitem-1kb | 7000 | 7000 | 4375 | >= 14000 | >= 14000 | >= 14000 | >= 14000 | >= 14000 | >= 14000 |
| kv/getitem-1kb | 16000 | 16000 | >= 32000 | >= 32000 | >= 32000 | >= 32000 | >= 32000 | >= 32000 | >= 32000 |
| kv/updateitem-1kb | 4250 | 4250 | 3187.5 | >= 8500 | >= 8500 | >= 8500 | >= 8500 | >= 8500 | >= 8500 |
| kv/mixed-rw | 16000 | 16000 | 11000 | >= 32000 | >= 32000 | >= 32000 | >= 32000 | >= 32000 | >= 32000 |
| cond/put-contention | 6000 | 6000 | 4500 | >= 12000 | >= 12000 | >= 12000 | >= 12000 | >= 12000 | >= 12000 |
| query/pk-range | 1600 | 1600 | 1400 | 1600 | 1600 | 600 | >= 3200 | 1600 | not run |
| scan/full | 9.5 | 8.3125 | 7.125 | 2.375 | 2.96875 | 0.59375 | 9.5 | 5.34375 | not run |
| gsi/query | 400 | 400 | >= 800 | >= 800 | >= 800 | >= 800 | >= 800 | >= 800 | not run |
| txn/twi-hotset | 1200 | 1200 | 600 | >= 2400 | >= 2400 | >= 2400 | >= 2400 | >= 2400 | not run |


Durability `always` (AOF fsync per write), same rates:

| Workload | json | pathhash | search | rust-module | hash-functions | wasm |
|---|---|---|---|---|---|---|
| kv/putitem-1kb | 7000 | 7000 | 7000 | >= 14000 | 7000 | 7000 |
| kv/updateitem-1kb | >= 8500 | >= 8500 | 531.25 | >= 8500 | >= 8500 | >= 8500 |
| txn/twi-hotset | 525 | 675 | 300 | >= 2400 | 525 | not run |

Durability: PostgreSQL `synchronous_commit=on`, `fsync=on`; SQLite WAL with `synchronous=NORMAL` (hard-coded in ExtendDB); Valkey AOF `appendfsync everysec` unless the run is labeled `always`. Read back from each store into every `meta.json`.

## Per-workload tables

Columns: knee; the knee steps tried; p50, p99, p999 (ms) at the three fixed rates, 25/50/75% of PostgreSQL's knee (`FAIL` marks a step that missed the SLA); errors by class per rate (expected `ccf` outcomes of cond/put-contention are not errors, they are in the raw JSON); server CPU seconds per 1k ops (ExtendDB plus store) at the 50% step; storage per 1 KB kv item (PostgreSQL `pg_database_size`, SQLite file + WAL, Valkey `used_memory`, so memory vs disk); durability in effect. `scan/full` uses SLA p99 2 s / p50 1 s (one op is the whole 50k-item pagination).

### kv/putitem-1kb

| Backend | Run | Knee (ops/s) | Knee steps | p50, p99, p999 ms at 25% / 50% / 75% of PG knee | Errors by class (rate: errors) | CPU s / 1k ops at 50% | Bytes / kv item | Durability |
|---|---|---|---|---|---|---|---|---|
| postgres | default | 7000 (< 14000) | 7000 pass, 14000 fail | 2.78, 8.77, 28.67 / 2.74, 8.99, 30.29 / 3.03, 27.14, 33.63 | 14000: lg_overload=192969 | 0.56 | 1216 | sync_commit=on |
| postgres | drift-last | 7000 (< 14000) | 7000 pass, 14000 fail | 2.78, 9.21, 29.47 / 2.75, 6.18, 29.63 / 3.02, 24.4, 33.15 | 14000: lg_overload=191099 | 0.55 | 1215 | sync_commit=on |
| sqlite | default | 4375 (< 4812.5) | 4375 pass, 4812.5 fail | 1.79, 42.17, 52.64 / 1.89, 47.33, 52.67 / 1717.25, 1979.39, 2038.78 FAIL | 5250: lg_overload=13109; 4812: lg_overload=406 | 0.5 | 1428 | WAL sync=NORMAL |
| json | always | 7000 (< 14000) | 7000 pass, 14000 fail | 5.89, 9.02, 14.24 / 6.35, 9.5, 13.94 / 6.74, 10.82, 19.14 | 14000: lg_overload=49731 | 0.22 | 1457 | AOF always |
| json | everysec | >= 14000 | 7000 pass, 14000 pass | 1.25, 2.64, 3.12 / 1.36, 2.27, 2.53 / 1.56, 2.71, 6.4 | 0 | 0.24 | 1457 | AOF everysec |
| pathhash | always | 7000 (< 14000) | 7000 pass, 14000 fail | 5.96, 9.02, 13.97 / 6.5, 9.7, 19.09 / 7.16, 13.17, 21.2 | 14000: lg_overload=52442 | 0.22 | 1328 | AOF always |
| pathhash | everysec | >= 14000 | 7000 pass, 14000 pass | 1.25, 2.49, 3.2 / 1.38, 2.32, 3.15 / 1.68, 2.76, 4.21 | 0 | 0.24 | 1328 | AOF everysec |
| search | always | 7000 (< 14000) | 7000 pass, 14000 fail | 10.7, 16.11, 26.91 / 11.29, 17.21, 25.66 / 12.08, 17.98, 24.64 | 14000: lg_overload=80855 | 0.24 | 1434 | AOF always |
| search | everysec | >= 14000 | 7000 pass, 14000 pass | 1.33, 2.35, 3.75 / 1.41, 2.48, 5.13 / 1.77, 2.9, 6.48 | 0 | 0.26 | 1433 | AOF everysec |
| rust-module | always | >= 14000 | 7000 pass, 14000 pass | 5.67, 8.62, 12.02 / 6.01, 9.09, 17.41 / 6.28, 9.35, 12.26 | 0 | 0.2 | 1577 | AOF always |
| rust-module | everysec | >= 14000 | 7000 pass, 14000 pass | 1.2, 2.43, 2.94 / 1.31, 2.19, 3.21 / 1.43, 2.4, 9.16 | 0 | 0.22 | 1577 | AOF everysec |
| hash-functions | always | 7000 (< 14000) | 7000 pass, 14000 fail | 5.97, 9.18, 14.18 / 6.4, 9.81, 15.05 / 6.88, 11.8, 18.22 | 14000: lg_overload=54859,timeout=26,transport=20 | 0.22 | 1436 | AOF always |
| hash-functions | everysec | >= 14000 | 7000 pass, 14000 pass | 1.25, 2.5, 3.01 / 1.34, 2.27, 3.3 / 1.53, 2.67, 9.67 | 0 | 0.24 | 1436 | AOF everysec |
| wasm | always | 7000 (< 14000) | 7000 pass, 14000 fail | 5.71, 9.66, 20.98 / 5.99, 9.1, 16.2 / 6.24, 9.89, 16.37 | 0 | 0.2 | 1389 | AOF always |
| wasm | everysec | >= 14000 | 7000 pass, 14000 pass | 1.18, 2.4, 2.95 / 1.3, 2.2, 3.12 / 1.43, 2.4, 9.37 | 0 | 0.22 | 1390 | AOF everysec |

### kv/getitem-1kb

| Backend | Run | Knee (ops/s) | Knee steps | p50, p99, p999 ms at 25% / 50% / 75% of PG knee | Errors by class (rate: errors) | CPU s / 1k ops at 50% | Bytes / kv item | Durability |
|---|---|---|---|---|---|---|---|---|
| postgres | default | 16000 (< 32000) | 16000 pass, 32000 fail | 1.43, 2.35, 2.52 / 1.76, 3, 3.23 / 1.64, 4.17, 7.12 | 32000: lg_overload=321348 | 0.28 | 1216 | sync_commit=on |
| postgres | drift-last | 16000 (< 32000) | 16000 pass, 32000 fail | 1.43, 2.34, 2.5 / 1.75, 2.99, 3.25 / 1.66, 4.19, 7.2 | 32000: lg_overload=317651 | 0.28 | 1215 | sync_commit=on |
| sqlite | default | >= 32000 | 16000 pass, 32000 pass | 1.35, 2.21, 2.96 / 1.44, 2.51, 18.62 / 1.68, 3.13, 15.73 | 0 | 0.21 | 1428 | WAL sync=NORMAL |
| json | everysec | >= 32000 | 16000 pass, 32000 pass | 1.32, 2.18, 2.86 / 1.46, 2.5, 2.69 / 1.77, 2.92, 3.14 | 0 | 0.18 | 1457 | AOF everysec |
| pathhash | everysec | >= 32000 | 16000 pass, 32000 pass | 1.33, 2.35, 3.08 / 1.45, 2.48, 2.65 / 1.78, 2.94, 3.1 | 0 | 0.18 | 1328 | AOF everysec |
| search | everysec | >= 32000 | 16000 pass, 32000 pass | 1.37, 2.26, 2.78 / 1.47, 2.57, 2.88 / 1.78, 2.97, 3.34 | 0 | 0.18 | 1433 | AOF everysec |
| rust-module | everysec | >= 32000 | 16000 pass, 32000 pass | 1.33, 2.42, 3.08 / 1.45, 2.42, 2.59 / 1.6, 2.75, 2.92 | 0 | 0.18 | 1577 | AOF everysec |
| hash-functions | everysec | >= 32000 | 16000 pass, 32000 pass | 1.32, 2.23, 3.08 / 1.46, 2.44, 2.61 / 1.66, 2.81, 2.98 | 0 | 0.18 | 1436 | AOF everysec |
| wasm | everysec | >= 32000 | 16000 pass, 32000 pass | 1.3, 2.21, 2.89 / 1.45, 2.42, 2.6 / 1.57, 2.71, 2.88 | 0 | 0.18 | 1390 | AOF everysec |

### kv/updateitem-1kb

| Backend | Run | Knee (ops/s) | Knee steps | p50, p99, p999 ms at 25% / 50% / 75% of PG knee | Errors by class (rate: errors) | CPU s / 1k ops at 50% | Bytes / kv item | Durability |
|---|---|---|---|---|---|---|---|---|
| postgres | default | 4250 (< 8500) | 4250 pass, 8500 fail | 2.88, 5.07, 17.45 / 3.4, 6.01, 25.73 / 3.51, 9.18, 29.01 | 8500: lg_overload=106943 | 0.8 | 1216 | sync_commit=on |
| sqlite | default | 3187.5 (< 3718.8) | 4250 fail, 3718.8 fail | 1.47, 44.45, 53.79 / 1.73, 47.68, 54.14 / 12.44, 51.13, 55.01 | 4250: lg_overload=20281; 3719: lg_overload=4728 | 0.61 | 1428 | WAL sync=NORMAL |
| json | always | >= 8500 | 4250 pass, 8500 pass | 11.67, 15.65, 27.79 / 12.38, 19.05, 37.82 / 13.01, 50.91, 67.07 | 0 | 0.34 | 1457 | AOF always |
| json | everysec | >= 8500 | 4250 pass, 8500 pass | 1.3, 2.12, 3.05 / 1.35, 2.23, 2.4 / 1.42, 2.48, 5.89 | 0 | 0.32 | 1457 | AOF everysec |
| pathhash | always | >= 8500 | 4250 pass, 8500 pass | 11.56, 14.1, 17.04 / 11.92, 14.66, 25.6 / 12.56, 18, 27.02 | 0 | 0.32 | 1328 | AOF always |
| pathhash | everysec | >= 8500 | 4250 pass, 8500 pass | 1.28, 2.12, 3.04 / 1.34, 2.19, 2.57 / 1.42, 2.38, 3.04 | 0 | 0.31 | 1328 | AOF everysec |
| search | always | 531.2 (< 796.9) | 531.2 pass, 796.9 fail | 21.31, 28.25, 32.86 FAIL / 22.18, 27.7, 36.48 FAIL / 23.23, 33.82, 48.7 FAIL | 0 | 0.33 | 1434 | AOF always |
| search | everysec | >= 8500 | 4250 pass, 8500 pass | 1.37, 2.24, 2.72 / 1.43, 2.54, 5.06 / 1.66, 2.82, 4.44 | 0 | 0.37 | 1433 | AOF everysec |
| rust-module | always | >= 8500 | 4250 pass, 8500 pass | 5.47, 7.83, 10.18 / 5.85, 8.85, 14.49 / 6.05, 9.17, 14.64 | 0 | 0.25 | 1577 | AOF always |
| rust-module | everysec | >= 8500 | 4250 pass, 8500 pass | 1.22, 2.67, 2.96 / 1.29, 2.19, 3.02 / 1.35, 2.25, 3.4 | 0 | 0.25 | 1577 | AOF everysec |
| hash-functions | always | >= 8500 | 4250 pass, 8500 pass | 11.75, 14.93, 22.32 / 12.38, 18.3, 25.01 / 12.92, 20.27, 29.47 | 0 | 0.33 | 1436 | AOF always |
| hash-functions | everysec | >= 8500 | 4250 pass, 8500 pass | 1.3, 2.15, 3.05 / 1.35, 2.23, 3.44 / 1.42, 2.42, 3.11 | 0 | 0.31 | 1436 | AOF everysec |
| wasm | always | >= 8500 | 4250 pass, 8500 pass | 5.65, 8.92, 15.96 / 5.98, 8.47, 14.83 / 6.31, 9.38, 15.06 | 0 | 0.27 | 1389 | AOF always |
| wasm | everysec | >= 8500 | 4250 pass, 8500 pass | 1.26, 2.79, 3.03 / 1.31, 2.16, 2.76 / 1.39, 2.33, 2.53 | 0 | 0.27 | 1390 | AOF everysec |

### kv/mixed-rw

| Backend | Run | Knee (ops/s) | Knee steps | p50, p99, p999 ms at 25% / 50% / 75% of PG knee | Errors by class (rate: errors) | CPU s / 1k ops at 50% | Bytes / kv item | Durability |
|---|---|---|---|---|---|---|---|---|
| postgres | default | 16000 (< 32000) | 16000 pass, 32000 fail | 1.55, 4.31, 8.97 / 1.83, 5.05, 15.73 / 1.8, 16.73, 31.61 | 32000: lg_overload=464456 | 0.35 | 1216 | sync_commit=on |
| sqlite | default | 11000 (< 12000) | 10000 pass, 11000 pass | 1.59, 21.5, 77.95 / 1.45, 27.65, 61.22 / 1.48, 1585.15, 1782.78 FAIL | 0 | 0.3 | 1428 | WAL sync=NORMAL |
| json | everysec | >= 32000 | 16000 pass, 32000 pass | 1.36, 2.25, 2.67 / 1.63, 2.78, 3.04 / 1.75, 3.25, 9.07 | 0 | 0.2 | 1457 | AOF everysec |
| pathhash | everysec | >= 32000 | 16000 pass, 32000 pass | 1.35, 2.25, 3.03 / 1.68, 2.81, 3.01 / 1.73, 3.25, 4.75 | 0 | 0.19 | 1328 | AOF everysec |
| search | everysec | >= 32000 | 16000 pass, 32000 pass | 1.38, 2.38, 3.46 / 1.78, 2.92, 3.23 / 1.64, 3.21, 7.23 | 0 | 0.19 | 1433 | AOF everysec |
| rust-module | everysec | >= 32000 | 16000 pass, 32000 pass | 1.33, 2.23, 2.95 / 1.47, 2.53, 2.76 / 1.79, 2.96, 3.58 | 0 | 0.19 | 1577 | AOF everysec |
| hash-functions | everysec | >= 32000 | 16000 pass, 32000 pass | 1.35, 2.24, 3.09 / 1.54, 2.68, 2.94 / 1.77, 3.15, 4.97 | 0 | 0.2 | 1436 | AOF everysec |
| wasm | everysec | >= 32000 | 16000 pass, 32000 pass | 1.31, 2.28, 2.95 / 1.45, 2.5, 2.68 / 1.78, 2.94, 4.05 | 0 | 0.19 | 1390 | AOF everysec |

### cond/put-contention

| Backend | Run | Knee (ops/s) | Knee steps | p50, p99, p999 ms at 25% / 50% / 75% of PG knee | Errors by class (rate: errors) | CPU s / 1k ops at 50% | Bytes / kv item | Durability |
|---|---|---|---|---|---|---|---|---|
| postgres | default | 6000 (< 12000) | 6000 pass, 12000 fail | 2.06, 4.54, 7.97 / 1.89, 4.75, 5.5 / 1.98, 6.47, 9.23 | 12000: lg_overload=170259 | 0.64 | 1216 | sync_commit=on |
| sqlite | default | 4500 (< 5250) | 6000 fail, 5250 fail | 1.51, 9.39, 17.66 / 1.65, 16.57, 20.72 / 2.15, 21.65, 25.07 | 6000: lg_overload=33710; 5250: lg_overload=9076 | 0.49 | 1428 | WAL sync=NORMAL |
| json | everysec | >= 12000 | 6000 pass, 12000 pass | 1.25, 2.43, 2.86 / 1.32, 2.37, 3.06 / 1.42, 2.59, 3.38 | 0 | 0.24 | 1457 | AOF everysec |
| pathhash | everysec | >= 12000 | 6000 pass, 12000 pass | 1.3, 2.19, 2.92 / 1.35, 2.21, 2.56 / 1.5, 2.58, 2.8 | 0 | 0.26 | 1328 | AOF everysec |
| search | everysec | >= 12000 | 6000 pass, 12000 pass | 1.32, 2.35, 2.96 / 1.39, 2.46, 2.87 / 1.53, 2.76, 3.17 | 0 | 0.24 | 1433 | AOF everysec |
| rust-module | everysec | >= 12000 | 6000 pass, 12000 pass | 1.24, 2.67, 3.01 / 1.31, 2.23, 2.95 / 1.4, 2.29, 2.65 | 0 | 0.22 | 1577 | AOF everysec |
| hash-functions | everysec | >= 12000 | 6000 pass, 12000 pass | 1.26, 2.45, 2.85 / 1.33, 2.28, 2.89 / 1.42, 2.53, 2.88 | 0 | 0.23 | 1436 | AOF everysec |
| wasm | everysec | >= 12000 | 6000 pass, 12000 pass | 1.25, 2.67, 3.02 / 1.31, 2.33, 3.19 / 1.41, 2.33, 2.56 | 0 | 0.22 | 1390 | AOF everysec |

### query/pk-range

| Backend | Run | Knee (ops/s) | Knee steps | p50, p99, p999 ms at 25% / 50% / 75% of PG knee | Errors by class (rate: errors) | CPU s / 1k ops at 50% | Bytes / kv item | Durability |
|---|---|---|---|---|---|---|---|---|
| postgres | default | 1600 (< 3200) | 1600 pass, 3200 fail | 4.86, 6.36, 7.37 / 4.86, 6.55, 8.34 / 5.2, 7.78, 11.39 | 3200: lg_overload=28658 | 3.4 | 1216 | sync_commit=on |
| postgres | drift-last | 1600 (< 3200) | 1600 pass, 3200 fail | 4.88, 6.46, 7.23 / 4.75, 6.45, 8.18 / 4.94, 7.46, 11.62 | 3200: lg_overload=26647 | 3.26 | 1215 | sync_commit=on |
| sqlite | default | 1400 (< 1600) | 1600 fail, 1400 pass | 4.46, 5.78, 6.25 / 4.59, 6.79, 51.65 / 5.68, 7.71, 8.97 | 0 | 3.94 | 1428 | WAL sync=NORMAL |
| json | everysec | 1600 (< 3200) | 1600 pass, 3200 fail | 5.33, 6.71, 7.08 / 5.49, 7.42, 8.15 / 5.83, 15.5, 90.69 | 3200: lg_overload=33667 | 3.03 | 1457 | AOF everysec |
| pathhash | everysec | 1600 (< 3200) | 1600 pass, 3200 fail | 5.05, 6.57, 6.83 / 5.55, 7.46, 8.36 / 5.68, 8.11, 93.38 | 3200: lg_overload=44391 | 2.97 | 1328 | AOF everysec |
| search | everysec | 600 (< 700) | 600 pass, 700 fail | 6.41, 8.78, 9.23 / 2924.54, 2996.22, 3002.37 FAIL / 1235.97, 1913.86, 1927.17 FAIL | 800: server_5xx=14797; 1200: server_5xx=35633; 700: server_5xx=7010 | 7.28 | 1433 | AOF everysec |
| rust-module | everysec | >= 3200 | 1600 pass, 3200 pass | 3.22, 4.6, 5.04 / 3.48, 4.51, 4.77 / 3.44, 4.59, 63.01 | 0 | 1.62 | 1577 | AOF everysec |
| hash-functions | everysec | 1600 (< 3200) | 1600 pass, 3200 fail | 5.03, 6.38, 6.76 / 5.04, 6.81, 7.42 / 5.01, 6.88, 78.66 | 3200: lg_overload=34333 | 2.79 | 1436 | AOF everysec |

### scan/full

| Backend | Run | Knee (ops/s) | Knee steps | p50, p99, p999 ms at 25% / 50% / 75% of PG knee | Errors by class (rate: errors) | CPU s / 1k ops at 50% | Bytes / kv item | Durability |
|---|---|---|---|---|---|---|---|---|
| postgres | default | 8.3 (< 9.5) | 9.5 fail, 8.3 pass | 475.13, 501.76, 501.76 / 610.3, 672.77, 710.65 / 755.71, 827.9, 841.22 | 0 | 574.7 | 1216 | sync_commit=on |
| sqlite | default | 7.1 (< 8.3) | 9.5 fail, 8.3 fail | 452.35, 529.41, 529.41 / 622.08, 667.65, 680.45 / 958.98, 1097.73, 1110.02 | 0 | 682.75 | 1428 | WAL sync=NORMAL |
| json | everysec | 2.4 (< 3) | 3.6 fail, 3 fail | 992.77, 1130.49, 1130.49 / 1197.06, 1316.86, 1363.97 FAIL / 1844.22, 2019.33, 2061.31 FAIL | 0 | 813.66 | 1457 | AOF everysec |
| pathhash | everysec | 3 (< 3.6) | 3.6 fail, 3 pass | 879.62, 982.01, 982.01 / 1118.21, 1212.41, 1215.49 FAIL / 2656.26, 3051.52, 3149.82 FAIL | 0 | 833.03 | 1328 | AOF everysec |
| search | everysec | 0.6 (< 1.2) | 1.2 fail, 0.6 pass | 1659.9, 1917.95, 1917.95 FAIL / 25673.73, 30244.86, 30490.62 FAIL / 42303.49, 44072.96, 44072.96 FAIL | 7: lost=77,timeout=80 | 586.4 | 1433 | AOF everysec |
| rust-module | everysec | 9.5 (< 19) | 9.5 pass, 19 fail | 275.71, 291.07, 291.07 / 432.38, 489.21, 500.99 / 501.76, 625.66, 627.71 | 0 | 252.25 | 1577 | AOF everysec |
| hash-functions | everysec | 5.3 (< 5.9) | 5.9 fail, 5.3 pass | 796.67, 913.41, 913.41 / 936.96, 1018.88, 1024.51 / 1116.16, 1238.02, 1246.21 FAIL | 0 | 730.21 | 1436 | AOF everysec |

### gsi/query

| Backend | Run | Knee (ops/s) | Knee steps | p50, p99, p999 ms at 25% / 50% / 75% of PG knee | Errors by class (rate: errors) | CPU s / 1k ops at 50% | Bytes / kv item | Durability |
|---|---|---|---|---|---|---|---|---|
| postgres | default | 400 (< 800) | 400 pass, 800 fail | 18, 20.51, 20.96 / 18.02, 20.53, 62.49 / 18.21, 20.5, 27.25 | 800: gsi_not_visible=23930 | 7.27 | 1216 | sync_commit=on |
| sqlite | default | >= 800 | 400 pass, 800 pass | 15.67, 25.47, 139.78 / 15.38, 22.86, 27.77 / 15.22, 24.29, 29.09 | 0 | 3.49 | 1428 | WAL sync=NORMAL |
| json | everysec | >= 800 | 400 pass, 800 pass | 2.64, 3.94, 4.36 / 2.22, 3.09, 42.72 / 2.42, 7.13, 9.61 | 0 | 1.38 | 1457 | AOF everysec |
| pathhash | everysec | >= 800 | 400 pass, 800 pass | 2.62, 3.9, 4.2 / 2.49, 3.6, 40.73 / 2.24, 3.56, 3.75 | 0 | 1.28 | 1328 | AOF everysec |
| search | everysec | >= 800 | 400 pass, 800 pass | 2.92, 4.67, 34.17 / 2.71, 4.11, 4.59 / 2.52, 4.34, 4.71 | 0 | 1.46 | 1433 | AOF everysec |
| rust-module | everysec | >= 800 | 400 pass, 800 pass | 3.19, 3.57, 4 / 2.26, 3.35, 3.48 / 2.13, 3.39, 3.57 | 0 | 1.06 | 1577 | AOF everysec |
| hash-functions | everysec | >= 800 | 400 pass, 800 pass | 2.63, 3.87, 4.04 / 2.27, 3.5, 40.61 / 2.25, 3.54, 3.83 | 0 | 1.25 | 1436 | AOF everysec |

### txn/twi-hotset

| Backend | Run | Knee (ops/s) | Knee steps | p50, p99, p999 ms at 25% / 50% / 75% of PG knee | Errors by class (rate: errors) | CPU s / 1k ops at 50% | Bytes / kv item | Durability |
|---|---|---|---|---|---|---|---|---|
| postgres | default | 1200 (< 2400) | 1200 pass, 2400 fail | 5.37, 8.4, 28.13 / 6.03, 11.84, 35.1 / 7.21, 22.3, 41.92 | 2400: lg_overload=12695,timeout=7813,transport=7605 | 4.75 | 1216 | sync_commit=on |
| postgres | drift-last | 900 (< 600) | - | 5.33, 8.45, 31.2 / 112.89, 5001.22, 5005.31 FAIL / 7.72, 25.58, 40.03 | 600: timeout=7758 | 17.68 | 1215 | sync_commit=on |
| postgres | drift-last-rerun | 1200 (< 2400) | 1200 pass, 2400 fail | 4.8, 15.02, 29.74 / 5.5, 10.78, 33.73 / 6.23, 22.98, 39.87 | 2400: lg_overload=12066,timeout=7920,transport=7435 | 4.57 | 1213 | sync_commit=on |
| sqlite | default | 600 (< 675) | 750 fail, 675 fail | 2.29, 15.91, 19.55 / 3.12, 18.75, 31.36 / 102.97, 150.66, 155.52 FAIL | 0 | 2.25 | 1428 | WAL sync=NORMAL |
| json | always | 525 (< 600) | 450 pass, 525 pass | 5.83, 20.08, 36.9 / 20.53, 73.41, 118.78 FAIL / 86.72, 4874.24, 4988.93 FAIL | 900: timeout=9525,transport=2509 | 1.17 | 1457 | AOF always |
| json | everysec | >= 2400 | 1200 pass, 2400 pass | 1.85, 3.17, 3.34 / 1.71, 3.29, 4.8 / 1.66, 3.35, 4.34 | 0 | 1.01 | 1457 | AOF everysec |
| pathhash | always | 675 (< 750) | 750 fail, 675 pass | 5.33, 9.8, 28.91 / 13.44, 66.24, 100.29 / 26.22, 140.54, 215.17 FAIL | 0 | 1.06 | 1328 | AOF always |
| pathhash | everysec | >= 2400 | 1200 pass, 2400 pass | 1.74, 3.03, 3.14 / 1.71, 3, 3.27 / 1.73, 3.01, 3.79 | 0 | 0.91 | 1328 | AOF everysec |
| search | always | 300 (< 375) | 450 fail, 375 fail | 7.92, 12.86, 19.63 / 236.54, 1793.02, 2691.07 FAIL / 2087.93, 4943.87, 4997.12 FAIL | 900: timeout=14396,transport=2835 | 2.23 | 1434 | AOF always |
| search | everysec | >= 2400 | 1200 pass, 2400 pass | 1.94, 3.31, 4.02 / 1.96, 3.54, 4.03 / 1.7, 3.58, 4.13 | 0 | 1.21 | 1433 | AOF everysec |
| rust-module | always | >= 2400 | 1200 pass, 2400 pass | 4.3, 5.89, 8.23 / 5.62, 8.21, 12.73 / 5.74, 8.16, 10.68 | 0 | 0.66 | 1577 | AOF always |
| rust-module | everysec | >= 2400 | 1200 pass, 2400 pass | 1.45, 2.81, 2.96 / 1.41, 2.37, 2.54 / 1.53, 2.5, 2.65 | 0 | 0.66 | 1577 | AOF everysec |
| hash-functions | always | 525 (< 600) | 450 pass, 525 pass | 5.11, 19.92, 62.59 / 46.85, 4984.83, 5001.22 FAIL / 137.22, 5001.22, 5005.31 FAIL | 600: timeout=535; 900: timeout=8682,transport=4 | 0.94 | 1436 | AOF always |
| hash-functions | everysec | >= 2400 | 1200 pass, 2400 pass | 1.76, 3.07, 3.21 / 1.79, 3.03, 3.26 / 1.74, 3.02, 3.56 | 0 | 0.92 | 1436 | AOF everysec |

## Noise and drift

Before every run, `quiet-before.txt` in the run directory records `uptime`, per-core busy % over 5 s from `/proc/stat`, and the top 5 CPU processes. During the whole matrix `bench/matrix/noise-sampler.py` wrote one sample every 5 s to `noise.jsonl`, splitting CPU into this stage's processes (descendants of the driver and its containers), docker infra, kernel threads and foreign. Rule: rerun a backend once if a 30 s window averaged more than 2 foreign cores. No run came close (worst 0.83 cores), so no noise rerun was needed. The sampler refreshes its container list every 30 s, so a container's first seconds count as foreign (the `999:postgres` and `matolson:valkey-server` entries below); that overstates foreign load, never understates it.


Foreign = CPU of processes that are not this stage's (other users and sessions), cores, 5 s samples. Flag: a 30 s window (6 samples) averaging over 2 foreign cores.

| Backend | Run | Start UTC | Wall s | rc | Mean foreign | Max 30 s foreign | Mean mine | Flag | Top foreign process in worst window |
|---|---|---|---|---|---|---|---|---|---|
| postgres | default | 09:09:32 | 1494 | 0 | 0.10 | 0.81 | 4.42 | ok | 999:postgres 0.08 |
| postgres | drift-last | 13:09:29 | 620 | 0 | 0.10 | 0.83 | 4.95 | ok | 999:postgres 0.09 |
| postgres | drift-last-rerun | 13:28:04 | 199 | 0 | 0.18 | 0.79 | 3.24 | ok | 999:postgres 0.09 |
| sqlite | default | 09:34:33 | 1521 | 0 | 0.08 | 0.21 | 3.54 | ok | root:host-agent 0.09 |
| json | always | 12:17:56 | 535 | 0 | 0.08 | 0.14 | 1.76 | ok | root:yum 0.05 |
| json | everysec | 10:00:56 | 1462 | 0 | 0.11 | 0.50 | 3.11 | ok | root:find 0.41 |
| pathhash | always | 12:26:58 | 531 | 0 | 0.07 | 0.15 | 1.69 | ok | root:yum 0.05 |
| pathhash | everysec | 10:25:26 | 1462 | 0 | 0.07 | 0.12 | 3.11 | ok | root:host-agent 0.05 |
| search | always | 12:35:57 | 560 | 0 | 0.06 | 0.12 | 1.49 | ok | root:host-agent 0.07 |
| search | everysec | 10:49:56 | 1515 | 0 | 0.07 | 0.26 | 2.69 | ok | matolson:valkey-server 0.12 |
| rust-module | always | 12:45:25 | 524 | 0 | 0.07 | 0.11 | 1.57 | ok | root:host-agent 0.04 |
| rust-module | everysec | 11:15:19 | 1460 | 0 | 0.07 | 0.26 | 2.84 | ok | root:yum 0.19 |
| hash-functions | always | 12:54:17 | 538 | 0 | 0.06 | 0.08 | 1.63 | ok | root:host-agent 0.04 |
| hash-functions | everysec | 11:39:46 | 1462 | 0 | 0.06 | 0.14 | 3.16 | ok | root:yum 0.05 |
| wasm | always | 13:03:22 | 360 | 0 | 0.06 | 0.11 | 1.92 | ok | root:host-agent 0.06 |
| wasm | everysec | 12:04:15 | 813 | 0 | 0.08 | 0.32 | 3.29 | ok | root:yum 0.23 |


PostgreSQL ran first (09:09) and again last (13:09) on a fresh instance each time:

| Workload | First: knee, p50/p99 ms at 25/50/75% | Last: knee, p50/p99 ms at 25/50/75% | CPU s/1k at 50%, first / last |
|---|---|---|---|
| kv/putitem-1kb | 7000; 2.78/8.77, 2.74/8.99, 3.03/27.14 | 7000; 2.78/9.22, 2.75/6.18, 3.02/24.40 | 0.56 / 0.55 |
| kv/getitem-1kb | 16000; 1.43/2.35, 1.76/3.00, 1.64/4.18 | 16000; 1.43/2.34, 1.75/2.99, 1.66/4.19 | 0.28 / 0.28 |
| query/pk-range | 1600; 4.86/6.36, 4.86/6.56, 5.20/7.78 | 1600; 4.88/6.46, 4.76/6.45, 4.94/7.46 | 3.40 / 3.26 |
| txn/twi-hotset | 1200; 5.37/8.40, 6.03/11.84, 7.21/22.30 | 600 step FAILED: 5.34/8.45, 112.9/5001, 7.72/25.58 | 4.75 / 17.68 |
| txn/twi-hotset, rerun 13:28 | | 1200; 4.80/15.02, 5.50/10.78, 6.23/22.98 | 4.57 |

Drift: none. Knees are identical and p50 is within 0.3 ms everywhere. The one outlier is a transient: in the last run, txn/twi-hotset's 600/s step stalled (7,758 timeouts at 5 s, 43% of requests) and the 900/s step right after passed. Foreign load stayed under 0.3 cores in that window. A rerun of that workload on a fresh instance (`postgres/drift-last-rerun/`) reproduced the first run (knee 1200). Cause not established; PostgreSQL row-lock waits on the hot set are the likely suspect (CPU per op tripled in that step). Synthesis should treat PostgreSQL's hot-set transactions as prone to occasional multi-second stalls, not as drift.

## Spot checks

One independent number per backend: extenddb-bench's own loadgen (pinned `extenddb-bench@55943d4`, a different driver, 32 HTTP/2 connections), kv/putitem-1kb on its own `bench` table at 3,500/s (50% of PostgreSQL's knee) for 30 s after 10 s warm-up, same CPU sets, Valkey at AOF everysec (`bench/matrix/spot-all.sh`, raw output in `spot-check/<backend>/loadgen/`). Harness numbers are the 3,500/s kv/putitem-1kb fixed step.

| Backend | Harness p50 / p99 ms | loadgen p50 / p99 ms | loadgen verdict | Agrees? |
|---|---|---|---|---|
| postgres | 2.74 / 8.99 | 2.15 / 11.79 | pass | yes (pass, p99 within 30%) |
| sqlite | 1.89 / 47.33 | 0.50 / 31.89 | pass | pass/fail yes; p50 differs by 1.4 ms |
| json | 1.36 / 2.28 | 0.35 / 0.43 | pass | pass/fail yes; harness about 1 ms higher |
| pathhash | 1.38 / 2.32 | 0.36 / 0.45 | pass | same |
| search | 1.41 / 2.48 | 0.37 / 0.68 | pass | same |
| rust-module | 1.31 / 2.19 | 0.33 / 0.42 | pass | same |
| hash-functions | 1.34 / 2.27 | 0.35 / 0.45 | pass | same |
| wasm | 1.30 / 2.20 | 0.33 / 0.42 | pass | same |

Verdicts agree on every backend, and the ranking is the same. Absolute latency does not. xvbench reports about 1 ms more at p50 and 1.8 ms more at p99 on the Valkey backends. Cause: xvbench's pacing loop wakes on `tokio::time::sleep(Duration::from_micros(500))` (`bench/driver/src/main.rs:235`). tokio's timer has 1 ms resolution, so a request is issued up to about 1 ms after its scheduled time, and the driver measures latency from the scheduled time (`main.rs:221-225`). That offset is driver-side, not backend latency. It matters only where latencies are a few ms: the Valkey options' kv p50s (1.3 to 1.4 ms) are mostly driver offset and cannot be ranked against each other. Knees, failures and anything over about 5 ms are unaffected (SLA p50 is 20 ms). The driver was not changed mid-matrix because that would make the runs incomparable; fixing it (spin or `tokio::time::Instant`-based pacing with sub-ms sleeps on a dedicated thread) is follow-up harness work.

## Failures

No backend failed to build or run in the final matrix. Recorded in `failed-attempts/`: the first attempt at json, pathhash and search failed in 1 s with `fatal: git checkout: --detach does not take a path argument 'FETCH_HEAD'` (a run-matrix.sh bug, fixed in `8d8f2cf`, and the three were rerun). Workload failures within runs are in the tables above (for example search's query/pk-range `server_5xx` at 700/s and above, and the `lg_overload` failures at 2x knee).

## Reproducibility

Machine: AMD EPYC 9R14, 32 cores (1 thread per core, 1 NUMA node), 246 GB RAM, Amazon Linux 2, kernel 5.10.273-289.1133.amzn2int.x86_64, Docker 25.0.18. Server (ExtendDB and stores) pinned to CPUs 0-7 (`taskset`, or `docker --cpuset-cpus` for the PostgreSQL and search containers); driver on CPUs 16-31.

Pins (`deps/LOCK`): extenddb `2ef56139ef68b1210e67130726e32e550005635f`, extenddb-bench `55943d4376061e4b95202ef76b8936d5875e1fae`, valkey `6c11c7fb22d207f685ed992d9959cb648e125046`, valkey-json `b0b6b63ececb8b8a32726241d0a563382838b435`; PostgreSQL image `postgres:16.10-bookworm@sha256:38471f33...`. Option branch SHAs (each run's `branch.json`): json `00020b21290245a193722ca66088e7a73f7be7a6`, pathhash `d54c54d35ef3b24f2dd3f805eb1ff9972b8c7ed4`, search `9b102c059bab09bda3674b48237387d1a7ce6d42`, rust-module `85154f8f85f64cdabefc21ecc386db4a4221ced5`, hash-functions `ef53ecd7ec9c1d6227f8f1bfad60b118c7e8a01f`, wasm `24e206f9458392d6cfd4cc8ce0758d17f7cb2ef1`. Binary sha256 per run in `meta.json`. Harness: run.sh, lib.sh, driver and profiles are identical in every run (`git diff 65be670 HEAD -- bench ':!bench/matrix'` touches only run-matrix.sh's worktree fix).

Profile: `full` with `XV_FIXED_SECS=30` (default 60) and `XV_KNEE_MAX_STEPS=2` (default 1). Dataset: 100k kv items x 1 KB, 50 range partitions x 1,000 items, 10k GSI items, 10k txn items, seed 42. Fixed rates from `bench/reference-rates.json` (PostgreSQL calibration); 2 s unrecorded warm-up per step; SLA p99 100 ms, p50 20 ms, errors 0.5%. Effective values are in each `meta.json` under `profile_effective`. Why: the plan (7 full runs, 6 durability-always subsets, a drift run, spot checks) did not fit 6 hours at 60 s fixed steps and 1 knee step, and 1 knee step would have reported every Valkey option as `>= PostgreSQL knee` and nothing else. 30 s steps still give 3,000 to 480,000 samples per step.

Commands, from the repo root of main:

```
(cd bench/driver && cargo build --release)
XV_STAGE=bench-matrix XV_PORT_BASE=20900 XV_FIXED_SECS=30 XV_KNEE_MAX_STEPS=2 \
  bench/matrix/run-all.sh results/matrix/2026-11-20 results/matrix/2026-11-20/plan.txt
XV_STAGE=bench-matrix XV_PORT_BASE=20900 XV_FIXED_SECS=30 XV_KNEE_MAX_STEPS=2 \
  bench/matrix/run-all.sh results/matrix/2026-11-20 results/matrix/2026-11-20/plan-rerun.txt
XV_STAGE=bench-matrix XV_PORT_BASE=20900 bench/matrix/spot-all.sh results/matrix/2026-11-20/spot-check 3500 30
python3 -I bench/matrix/summarize-matrix.py results/matrix/2026-11-20
```

`run-all.sh` calls `bench/run-matrix.sh --profile full --durability <d> [--workloads ...] <backend[@branch]>` once per plan line, which builds each option branch in `~/ext-valkey/wt/matrix-<name>` (plus its `backend_build`) and runs main's `bench/run.sh`. Layout: `<backend>/<label>/` holds the per-workload JSON, `setup.json`, `meta.json`, `summary.md`, `driver.log`, `run.log`, `quiet-before.txt`, `window.json`; `noise.jsonl` and `progress.log` cover the whole matrix.
