# sqlite full

Started 2026-11-26T01:40:54Z, wall 2310 s, server CPUs 16-23, loadgen CPUs 24-31.
Durability: {"requested":"everysec","sqlite_journal_mode":"WAL","sqlite_synchronous":"NORMAL","source":"extenddb@2ef5613:crates/storage-sqlite/src/sqlite_util.rs:24,27 (hard-coded)"}

Uptime before:  01:40:54 up 10 days, 23:18,  0 users,  load average: 9.78, 7.87, 7.65
Uptime after:  02:19:24 up 10 days, 23:56,  0 users,  load average: 3.12, 3.31, 4.35

Storage per kv item (1 KB value): 1425 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | 4125 (< 4500) | fixed | 1500 | 1499.97 | 1.51 | 8.16 | 15.88 |  | ccf=67874 | 0.48 | true |
| cond/put-contention | 4125 (< 4500) | fixed | 3000 | 2999.95 | 1.65 | 17.63 | 20.48 |  | ccf=135727 | 0.48 | true |
| cond/put-contention | 4125 (< 4500) | fixed | 4500 | 4500 | 2.09 | 108.29 | 163.84 |  | ccf=203585 | 0.48 | false |
| cond/put-contention | 4125 (< 4500) | knee | 3750 | 3749.9 | 1.67 | 19.28 | 21.62 |  | ccf=84849 | 0.48 | true |
| cond/put-contention | 4125 (< 4500) | knee | 4125 | 4125 | 1.76 | 20.11 | 22.69 |  | ccf=93343 | 0.48 | true |
| gsi/query | >= 800 | fixed | 100 | 100 | 15.88 | 20.19 | 29.76 |  |  | 3.34 | true |
| gsi/query | >= 800 | fixed | 200 | 200 | 15.18 | 22.56 | 27.7 |  |  | 3.16 | true |
| gsi/query | >= 800 | fixed | 300 | 300 | 14.97 | 25.41 | 29.3 |  |  | 3.01 | true |
| gsi/query | >= 800 | knee | 400 | 400 | 14.7 | 26.9 | 29.55 |  |  | 2.94 | true |
| gsi/query | >= 800 | knee | 800 | 800 | 14.85 | 28.05 | 33.22 |  |  | 2.69 | true |
| kv/getitem-1kb | >= 32000 | fixed | 4000 | 3999.97 | 1.24 | 2.62 | 3.1 |  |  | 0.24 | true |
| kv/getitem-1kb | >= 32000 | fixed | 8000 | 7999.95 | 1.37 | 2.51 | 7.14 |  |  | 0.2 | true |
| kv/getitem-1kb | >= 32000 | fixed | 12000 | 11999.87 | 1.66 | 3.19 | 7.22 |  |  | 0.18 | true |
| kv/getitem-1kb | >= 32000 | knee | 16000 | 15999.37 | 1.62 | 5.27 | 8.66 |  |  | 0.17 | true |
| kv/getitem-1kb | >= 32000 | knee | 32000 | 31999.23 | 1.97 | 27.52 | 56.06 |  |  | 0.16 | true |
| kv/mixed-rw | 11000 (< 12000) | fixed | 4000 | 3999.9 | 1.57 | 3.32 | 38.59 |  |  | 0.33 | true |
| kv/mixed-rw | 11000 (< 12000) | fixed | 8000 | 8000 | 1.41 | 24.21 | 70.27 |  |  | 0.29 | true |
| kv/mixed-rw | 11000 (< 12000) | fixed | 12000 | 11881.2 | 1.5 | 1863.68 | 2314.24 | lg_overload=7118 |  | 0.28 | false |
| kv/mixed-rw | 11000 (< 12000) | knee | 10000 | 9999.87 | 1.36 | 34.69 | 43.78 |  |  | 0.29 | true |
| kv/mixed-rw | 11000 (< 12000) | knee | 11000 | 10999.97 | 1.37 | 32.06 | 43.01 |  |  | 0.27 | true |
| kv/putitem-1kb | 3937.5 (< 4375) | fixed | 1750 | 1749.98 | 1.77 | 38.82 | 42.94 |  |  | 0.51 | true |
| kv/putitem-1kb | 3937.5 (< 4375) | fixed | 3500 | 3499.97 | 1.98 | 41.7 | 45.15 |  |  | 0.5 | true |
| kv/putitem-1kb | 3937.5 (< 4375) | fixed | 5250 | 4462.4 | 1826.82 | 2131.97 | 2140.16 | lg_overload=47251 |  | 0.52 | false |
| kv/putitem-1kb | 3937.5 (< 4375) | knee | 4375 | 4374.93 | 753.66 | 1247.23 | 1286.14 |  |  | 0.51 | false |
| kv/putitem-1kb | 3937.5 (< 4375) | knee | 3937.5 | 3937.27 | 2.06 | 42.3 | 51.52 |  |  | 0.49 | true |
| kv/updateitem-1kb | 3187.5 (< 3718.75) | fixed | 1062.5 | 1062.5 | 1.5 | 37.5 | 100.54 |  |  | 0.61 | true |
| kv/updateitem-1kb | 3187.5 (< 3718.75) | fixed | 2125 | 2125 | 1.72 | 40.42 | 44 |  |  | 0.6 | true |
| kv/updateitem-1kb | 3187.5 (< 3718.75) | fixed | 3187.5 | 3187.47 | 8.8 | 42.27 | 49.6 |  |  | 0.6 | true |
| kv/updateitem-1kb | 3187.5 (< 3718.75) | knee | 4250 | 3707.13 | 2334.72 | 2398.21 | 2414.59 | lg_overload=16283 |  | 0.6 | false |
| kv/updateitem-1kb | 3187.5 (< 3718.75) | knee | 3718.75 | 3704.73 | 1462.27 | 2357.25 | 2363.39 | lg_overload=419 |  | 0.6 | false |
| query/pk-range | 1600 (< 3200) | fixed | 400 | 400 | 3.28 | 4.99 | 5.32 |  |  | 2.69 | true |
| query/pk-range | 1600 (< 3200) | fixed | 800 | 800 | 3.63 | 4.39 | 6.2 |  |  | 2.88 | true |
| query/pk-range | 1600 (< 3200) | fixed | 1200 | 1200 | 3.87 | 5.5 | 7.66 |  |  | 3.13 | true |
| query/pk-range | 1600 (< 3200) | knee | 1600 | 1599.97 | 4.76 | 9.66 | 20.16 |  |  | 3.35 | true |
| query/pk-range | 1600 (< 3200) | knee | 3200 | 1916.4 | 4481.02 | 4497.41 | 4501.5 | lg_overload=38508 |  | 3.76 | false |
| scan/full | 8.31 (< 9.5) | fixed | 2.38 | 2.38 | 352.51 | 380.93 | 385.02 |  |  | 391.47 | true |
| scan/full | 8.31 (< 9.5) | fixed | 4.75 | 4.75 | 433.15 | 510.21 | 541.18 |  |  | 475.44 | true |
| scan/full | 8.31 (< 9.5) | fixed | 7.13 | 7.12 | 545.79 | 610.3 | 633.86 |  |  | 600.21 | true |
| scan/full | 8.31 (< 9.5) | knee | 9.5 | 9.5 | 1073.15 | 1147.9 | 1164.29 |  |  | 736.18 | false |
| scan/full | 8.31 (< 9.5) | knee | 8.31 | 8.3 | 661.5 | 785.41 | 818.18 |  |  | 666.71 | true |
| txn/twi-hotset | 675 (< 750) | fixed | 300 | 300 | 2.24 | 17.55 | 117.25 |  |  | 2.71 | true |
| txn/twi-hotset | 675 (< 750) | fixed | 600 | 599.98 | 2.94 | 19.01 | 21.66 |  |  | 2.14 | true |
| txn/twi-hotset | 675 (< 750) | fixed | 900 | 900 | 54.24 | 68.74 | 76.1 |  |  | 1.63 | false |
| txn/twi-hotset | 675 (< 750) | knee | 750 | 750 | 24.35 | 39.52 | 48.48 |  |  | 1.92 | false |
| txn/twi-hotset | 675 (< 750) | knee | 675 | 675 | 19.12 | 34.3 | 37.5 |  |  | 2.11 | true |
