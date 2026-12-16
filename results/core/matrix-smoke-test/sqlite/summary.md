# sqlite smoke

Started 2026-11-20T02:50:10Z, wall 231 s, server CPUs 8-15, loadgen CPUs 8-15.
Durability: {"requested":"default","sqlite_journal_mode":"WAL","sqlite_synchronous":"NORMAL","source":"extenddb@2ef5613:crates/storage-sqlite/src/sqlite_util.rs:24,27 (hard-coded)"}

Uptime before:  02:50:10 up 5 days, 27 min,  0 users,  load average: 9.88, 11.84, 9.79
Uptime after:  02:54:01 up 5 days, 31 min,  0 users,  load average: 12.64, 11.74, 10.16

Storage per kv item (1 KB value): 1753 bytes (10000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | >= 200 | fixed | 100 | 100 | 1.42 | 2.88 | 17.5 |  | ccf=792 | 0.69 | true |
| cond/put-contention | >= 200 | knee | 200 | 200 | 1.43 | 2.74 | 4.1 |  | ccf=1509 | 0.6 | true |
| gsi/query | >= 40 | fixed | 20 | 20 | 16.59 | 20.37 | 23.6 |  |  | 4.35 | true |
| gsi/query | >= 40 | knee | 40 | 40 | 16.21 | 18.9 | 20.34 |  |  | 4.15 | true |
| kv/getitem-1kb | >= 200 | fixed | 100 | 100 | 1.24 | 2.29 | 2.46 |  |  | 0.42 | true |
| kv/getitem-1kb | >= 200 | knee | 200 | 200 | 1.38 | 2.24 | 5.51 |  |  | 0.37 | true |
| kv/mixed-rw | >= 200 | fixed | 100 | 100 | 1.36 | 2.38 | 2.68 |  |  | 0.48 | true |
| kv/mixed-rw | >= 200 | knee | 200 | 200 | 1.45 | 2.36 | 3.14 |  |  | 0.43 | true |
| kv/putitem-1kb | >= 200 | fixed | 100 | 100 | 1.57 | 2.48 | 15.02 |  |  | 0.7 | true |
| kv/putitem-1kb | >= 200 | knee | 200 | 200 | 1.15 | 2.73 | 26.21 |  |  | 0.64 | true |
| kv/updateitem-1kb | >= 200 | fixed | 100 | 100 | 1.74 | 4.44 | 25.97 |  |  | 0.79 | true |
| kv/updateitem-1kb | >= 200 | knee | 200 | 200 | 1.16 | 2.41 | 32.4 |  |  | 0.72 | true |
| query/pk-range | >= 40 | fixed | 20 | 20 | 4.48 | 5.63 | 5.82 |  |  | 3.55 | true |
| query/pk-range | >= 40 | knee | 40 | 40 | 3.99 | 5.53 | 5.67 |  |  | 3.15 | true |
| scan/full | >= 0.4 | fixed | 0.2 | 0.2 | 87.23 | 90.43 | 90.43 |  |  | 100 | true |
| scan/full | >= 0.4 | knee | 0.4 | 0.4 | 77.76 | 87.49 | 87.49 |  |  | 95 | true |
| txn/twi-hotset | >= 40 | fixed | 20 | 20 | 2.71 | 13.25 | 13.86 |  |  | 4.5 | true |
| txn/twi-hotset | >= 40 | knee | 40 | 40 | 2.4 | 11.35 | 14.13 |  |  | 3.93 | true |
