# sqlite full

Started 2026-11-20T03:26:00Z, wall 2318 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"default","sqlite_journal_mode":"WAL","sqlite_synchronous":"NORMAL","source":"extenddb@2ef5613:crates/storage-sqlite/src/sqlite_util.rs:24,27 (hard-coded)"}

Uptime before:  03:26:00 up 5 days,  1:03,  0 users,  load average: 7.83, 9.06, 9.72
Uptime after:  04:04:38 up 5 days,  1:41,  0 users,  load average: 2.76, 3.29, 4.75

Storage per kv item (1 KB value): 1429 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | 4500 (< 5250) | fixed | 1500 | 1499.98 | 1.49 | 11.03 | 21.46 |  | ccf=67875 | 0.49 | true |
| cond/put-contention | 4500 (< 5250) | fixed | 3000 | 2999.98 | 1.63 | 17.54 | 22.26 |  | ccf=135729 | 0.49 | true |
| cond/put-contention | 4500 (< 5250) | fixed | 4500 | 4499.97 | 2.02 | 99.84 | 167.68 |  | ccf=203583 | 0.48 | true |
| cond/put-contention | 4500 (< 5250) | knee | 6000 | 4996.33 | 1725.44 | 1778.69 | 1784.83 | lg_overload=30110 | ccf=106649 | 0.5 | false |
| cond/put-contention | 4500 (< 5250) | knee | 5250 | 5043.57 | 1480.7 | 1747.97 | 1750.02 | lg_overload=6192 | ccf=112768 | 0.5 | false |
| gsi/query | >= 800 | fixed | 100 | 100 | 15.73 | 18.86 | 27.9 |  |  | 3.55 | true |
| gsi/query | >= 800 | fixed | 200 | 200 | 14.93 | 22.43 | 28.22 |  |  | 3.32 | true |
| gsi/query | >= 800 | fixed | 300 | 300 | 15.03 | 23.84 | 28.53 |  |  | 3.14 | true |
| gsi/query | >= 800 | knee | 400 | 400 | 14.83 | 25.54 | 29.14 |  |  | 3.04 | true |
| gsi/query | >= 800 | knee | 800 | 800 | 14.71 | 27.54 | 29.42 |  |  | 2.8 | true |
| kv/getitem-1kb | >= 32000 | fixed | 4000 | 3999.92 | 1.3 | 2.31 | 2.94 |  |  | 0.25 | true |
| kv/getitem-1kb | >= 32000 | fixed | 8000 | 7999.82 | 1.44 | 2.48 | 2.86 |  |  | 0.21 | true |
| kv/getitem-1kb | >= 32000 | fixed | 12000 | 11999.73 | 1.67 | 3.06 | 4.58 |  |  | 0.19 | true |
| kv/getitem-1kb | >= 32000 | knee | 16000 | 15999.17 | 1.61 | 4.2 | 7.68 |  |  | 0.18 | true |
| kv/getitem-1kb | >= 32000 | knee | 32000 | 31999.87 | 1.75 | 36.45 | 77.12 |  |  | 0.17 | true |
| kv/mixed-rw | 11000 (< 12000) | fixed | 4000 | 3999.95 | 1.58 | 3.19 | 38.43 |  |  | 0.35 | true |
| kv/mixed-rw | 11000 (< 12000) | fixed | 8000 | 7999.87 | 1.45 | 24.91 | 48.45 |  |  | 0.3 | true |
| kv/mixed-rw | 11000 (< 12000) | fixed | 12000 | 11866.98 | 1.53 | 1940.48 | 2330.62 | lg_overload=7974 |  | 0.29 | false |
| kv/mixed-rw | 11000 (< 12000) | knee | 10000 | 10000 | 1.4 | 36.54 | 51.14 |  |  | 0.31 | true |
| kv/mixed-rw | 11000 (< 12000) | knee | 11000 | 10999.87 | 1.38 | 35.49 | 52.19 |  |  | 0.28 | true |
| kv/putitem-1kb | 3937.5 (< 4375) | fixed | 1750 | 1750 | 1.79 | 41.66 | 52.32 |  |  | 0.51 | true |
| kv/putitem-1kb | 3937.5 (< 4375) | fixed | 3500 | 3499.97 | 1.96 | 47.1 | 53.95 |  |  | 0.5 | true |
| kv/putitem-1kb | 3937.5 (< 4375) | fixed | 5250 | 4474.37 | 1832.96 | 2123.78 | 2140.16 | lg_overload=46538 |  | 0.52 | false |
| kv/putitem-1kb | 3937.5 (< 4375) | knee | 4375 | 4375 | 599.55 | 1098.75 | 1122.3 |  |  | 0.52 | false |
| kv/putitem-1kb | 3937.5 (< 4375) | knee | 3937.5 | 3937.5 | 2.13 | 49.82 | 53.98 |  |  | 0.51 | true |
| kv/updateitem-1kb | 3187.5 (< 3718.75) | fixed | 1062.5 | 1062.48 | 1.47 | 62.24 | 98.24 |  |  | 0.62 | true |
| kv/updateitem-1kb | 3187.5 (< 3718.75) | fixed | 2125 | 2125 | 1.71 | 41.34 | 53.09 |  |  | 0.6 | true |
| kv/updateitem-1kb | 3187.5 (< 3718.75) | fixed | 3187.5 | 3187.47 | 6.58 | 47.23 | 53.86 |  |  | 0.6 | true |
| kv/updateitem-1kb | 3187.5 (< 3718.75) | knee | 4250 | 3706.4 | 2336.77 | 2404.35 | 2406.4 | lg_overload=16308 |  | 0.6 | false |
| kv/updateitem-1kb | 3187.5 (< 3718.75) | knee | 3718.75 | 3681.9 | 1488.9 | 2396.16 | 2416.64 | lg_overload=1104 |  | 0.61 | false |
| query/pk-range | 1400 (< 1600) | fixed | 400 | 400 | 4.24 | 5.74 | 6.3 |  |  | 3.61 | true |
| query/pk-range | 1400 (< 1600) | fixed | 800 | 800 | 4.41 | 6.09 | 6.91 |  |  | 3.73 | true |
| query/pk-range | 1400 (< 1600) | fixed | 1200 | 1200 | 5.4 | 7.4 | 9.34 |  |  | 4.2 | true |
| query/pk-range | 1400 (< 1600) | knee | 1600 | 1600 | 115.58 | 200.83 | 202.5 |  |  | 4.42 | false |
| query/pk-range | 1400 (< 1600) | knee | 1400 | 1400 | 6.19 | 8.34 | 9.49 |  |  | 4.31 | true |
| scan/full | 7.13 (< 8.31) | fixed | 2.38 | 2.38 | 408.32 | 443.65 | 444.93 |  |  | 462.1 | true |
| scan/full | 7.13 (< 8.31) | fixed | 4.75 | 4.75 | 566.78 | 644.1 | 647.68 |  |  | 626.95 | true |
| scan/full | 7.13 (< 8.31) | fixed | 7.13 | 7.12 | 756.74 | 855.55 | 896 |  |  | 762.51 | true |
| scan/full | 7.13 (< 8.31) | knee | 9.5 | 9.5 | 7700.48 | 11649.02 | 11649.02 |  |  | 736.84 | false |
| scan/full | 7.13 (< 8.31) | knee | 8.31 | 8.3 | 1443.84 | 2652.16 | 2680.83 |  |  | 836.06 | false |
| txn/twi-hotset | 600 (< 675) | fixed | 300 | 300 | 2.26 | 16.74 | 74.24 |  |  | 2.8 | true |
| txn/twi-hotset | 600 (< 675) | fixed | 600 | 600 | 3.21 | 19.14 | 22.69 |  |  | 2.23 | true |
| txn/twi-hotset | 600 (< 675) | fixed | 900 | 900 | 83.97 | 109.38 | 115.2 |  |  | 1.66 | false |
| txn/twi-hotset | 600 (< 675) | knee | 750 | 750 | 27.6 | 41.63 | 49.86 |  |  | 1.98 | false |
| txn/twi-hotset | 600 (< 675) | knee | 675 | 675 | 21.76 | 39.1 | 47.01 |  |  | 2.16 | false |
