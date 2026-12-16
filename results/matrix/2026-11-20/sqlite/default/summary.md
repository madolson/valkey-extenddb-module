# sqlite full

Started 2026-11-20T09:34:33Z, wall 1516 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"default","sqlite_journal_mode":"WAL","sqlite_synchronous":"NORMAL","source":"extenddb@2ef5613:crates/storage-sqlite/src/sqlite_util.rs:24,27 (hard-coded)"}

Uptime before:  09:34:33 up 5 days,  7:11,  0 users,  load average: 7.16, 7.16, 9.23
Uptime after:  09:59:49 up 5 days,  7:37,  0 users,  load average: 2.29, 3.59, 4.94

Storage per kv item (1 KB value): 1427 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | 4500 (< 5250) | fixed | 1500 | 1500 | 1.51 | 9.39 | 17.66 |  | ccf=33982 | 0.49 | true |
| cond/put-contention | 4500 (< 5250) | fixed | 3000 | 2999.9 | 1.65 | 16.58 | 20.72 |  | ccf=67863 | 0.49 | true |
| cond/put-contention | 4500 (< 5250) | fixed | 4500 | 4499.93 | 2.15 | 21.65 | 25.07 |  | ccf=101830 | 0.48 | true |
| cond/put-contention | 4500 (< 5250) | knee | 6000 | 4876.17 | 1776.64 | 1821.7 | 1825.79 | lg_overload=33710 | ccf=103085 | 0.5 | false |
| cond/put-contention | 4500 (< 5250) | knee | 5250 | 4947.37 | 1643.52 | 1772.54 | 1780.74 | lg_overload=9076 | ccf=109967 | 0.5 | false |
| gsi/query | >= 800 | fixed | 100 | 100 | 15.67 | 25.47 | 139.78 |  |  | 3.84 | true |
| gsi/query | >= 800 | fixed | 200 | 200 | 15.38 | 22.86 | 27.78 |  |  | 3.49 | true |
| gsi/query | >= 800 | fixed | 300 | 300 | 15.22 | 24.29 | 29.09 |  |  | 3.3 | true |
| gsi/query | >= 800 | knee | 400 | 400 | 14.79 | 25.3 | 29.02 |  |  | 3.2 | true |
| gsi/query | >= 800 | knee | 800 | 800 | 14.92 | 28.32 | 30.35 |  |  | 2.94 | true |
| kv/getitem-1kb | >= 32000 | fixed | 4000 | 3999.83 | 1.35 | 2.21 | 2.96 |  |  | 0.26 | true |
| kv/getitem-1kb | >= 32000 | fixed | 8000 | 8000 | 1.44 | 2.51 | 18.62 |  |  | 0.21 | true |
| kv/getitem-1kb | >= 32000 | fixed | 12000 | 11999.77 | 1.68 | 3.13 | 15.73 |  |  | 0.19 | true |
| kv/getitem-1kb | >= 32000 | knee | 16000 | 15999.1 | 1.61 | 4.23 | 7.56 |  |  | 0.18 | true |
| kv/getitem-1kb | >= 32000 | knee | 32000 | 31999.13 | 1.73 | 21.14 | 66.56 |  |  | 0.17 | true |
| kv/mixed-rw | 11000 (< 12000) | fixed | 4000 | 3999.77 | 1.59 | 21.5 | 77.95 |  |  | 0.36 | true |
| kv/mixed-rw | 11000 (< 12000) | fixed | 8000 | 7999.93 | 1.45 | 27.65 | 61.22 |  |  | 0.3 | true |
| kv/mixed-rw | 11000 (< 12000) | fixed | 12000 | 11999.7 | 1.48 | 1585.15 | 1782.78 |  |  | 0.28 | false |
| kv/mixed-rw | 11000 (< 12000) | knee | 10000 | 9999.97 | 1.4 | 42.91 | 75.9 |  |  | 0.3 | true |
| kv/mixed-rw | 11000 (< 12000) | knee | 11000 | 10999.83 | 1.41 | 40.67 | 54.14 |  |  | 0.28 | true |
| kv/putitem-1kb | 4375 (< 4812.5) | fixed | 1750 | 1749.97 | 1.79 | 42.18 | 52.64 |  |  | 0.51 | true |
| kv/putitem-1kb | 4375 (< 4812.5) | fixed | 3500 | 3499.93 | 1.89 | 47.33 | 52.67 |  |  | 0.5 | true |
| kv/putitem-1kb | 4375 (< 4812.5) | fixed | 5250 | 4813 | 1717.25 | 1979.39 | 2038.78 | lg_overload=13109 |  | 0.5 | false |
| kv/putitem-1kb | 4375 (< 4812.5) | knee | 4375 | 4374.93 | 15.52 | 51.46 | 56.26 |  |  | 0.51 | true |
| kv/putitem-1kb | 4375 (< 4812.5) | knee | 4812.5 | 4798.87 | 1044.99 | 1823.74 | 1850.37 | lg_overload=406 |  | 0.5 | false |
| kv/updateitem-1kb | 3187.5 (< 3718.75) | fixed | 1062.5 | 1062.5 | 1.47 | 44.45 | 53.79 |  |  | 0.62 | true |
| kv/updateitem-1kb | 3187.5 (< 3718.75) | fixed | 2125 | 2124.9 | 1.73 | 47.68 | 54.14 |  |  | 0.61 | true |
| kv/updateitem-1kb | 3187.5 (< 3718.75) | fixed | 3187.5 | 3187.4 | 12.44 | 51.14 | 55.01 |  |  | 0.61 | true |
| kv/updateitem-1kb | 3187.5 (< 3718.75) | knee | 4250 | 3573.83 | 2433.02 | 2492.42 | 2498.56 | lg_overload=20281 |  | 0.61 | false |
| kv/updateitem-1kb | 3187.5 (< 3718.75) | knee | 3718.75 | 3561.13 | 2073.6 | 2488.32 | 2494.46 | lg_overload=4728 |  | 0.62 | false |
| query/pk-range | 1400 (< 1600) | fixed | 400 | 400 | 4.46 | 5.78 | 6.25 |  |  | 3.68 | true |
| query/pk-range | 1400 (< 1600) | fixed | 800 | 800 | 4.6 | 6.79 | 51.65 |  |  | 3.94 | true |
| query/pk-range | 1400 (< 1600) | fixed | 1200 | 1200 | 5.68 | 7.72 | 8.98 |  |  | 4.37 | true |
| query/pk-range | 1400 (< 1600) | knee | 1600 | 1599.97 | 303.62 | 456.45 | 461.06 |  |  | 4.44 | false |
| query/pk-range | 1400 (< 1600) | knee | 1400 | 1400 | 6.88 | 40.32 | 43.39 |  |  | 4.56 | true |
| scan/full | 7.13 (< 8.31) | fixed | 2.38 | 2.37 | 452.35 | 529.41 | 529.41 |  |  | 522.68 | true |
| scan/full | 7.13 (< 8.31) | fixed | 4.75 | 4.73 | 622.08 | 667.65 | 680.45 |  |  | 682.75 | true |
| scan/full | 7.13 (< 8.31) | fixed | 7.13 | 7.1 | 958.98 | 1097.73 | 1110.02 |  |  | 834.27 | true |
| scan/full | 7.13 (< 8.31) | knee | 9.5 | 9.5 | 12935.17 | 17743.87 | 17776.64 |  |  | 699.19 | false |
| scan/full | 7.13 (< 8.31) | knee | 8.31 | 8.3 | 4448.26 | 7225.34 | 7266.3 |  |  | 825.74 | false |
| txn/twi-hotset | 600 (< 675) | fixed | 300 | 300 | 2.3 | 15.91 | 19.55 |  |  | 2.92 | true |
| txn/twi-hotset | 600 (< 675) | fixed | 600 | 600 | 3.12 | 18.75 | 31.36 |  |  | 2.25 | true |
| txn/twi-hotset | 600 (< 675) | fixed | 900 | 899.97 | 102.98 | 150.66 | 155.52 |  |  | 1.67 | false |
| txn/twi-hotset | 600 (< 675) | knee | 750 | 750 | 30.19 | 43.62 | 47.84 |  |  | 2 | false |
| txn/twi-hotset | 600 (< 675) | knee | 675 | 675 | 23.25 | 92.1 | 146.3 |  |  | 2.19 | false |
