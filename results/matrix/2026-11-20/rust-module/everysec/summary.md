# rust-module full

Started 2026-11-20T11:15:20Z, wall 1456 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"everysec","valkey_appendonly":"yes","valkey_appendfsync":"everysec","valkey_version":"255.255.255","layout":"rust-module"}

Uptime before:  11:15:20 up 5 days,  8:52,  0 users,  load average: 2.04, 2.08, 3.01
Uptime after:  11:39:36 up 5 days,  9:16,  0 users,  load average: 0.83, 1.94, 2.75

Storage per kv item (1 KB value): 1576 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | >= 12000 | fixed | 1500 | 1499.97 | 1.24 | 2.67 | 3.01 |  | ccf=33982 | 0.22 | true |
| cond/put-contention | >= 12000 | fixed | 3000 | 2999.87 | 1.31 | 2.23 | 2.95 |  | ccf=67862 | 0.22 | true |
| cond/put-contention | >= 12000 | fixed | 4500 | 4499.97 | 1.4 | 2.29 | 2.65 |  | ccf=101831 | 0.22 | true |
| cond/put-contention | >= 12000 | knee | 6000 | 6000 | 1.45 | 2.44 | 3.07 |  | ccf=135726 | 0.21 | true |
| cond/put-contention | >= 12000 | knee | 12000 | 11999.63 | 1.8 | 3.03 | 3.28 |  | ccf=271446 | 0.18 | true |
| gsi/query | >= 800 | fixed | 100 | 100 | 3.19 | 3.57 | 4 |  |  | 1.19 | true |
| gsi/query | >= 800 | fixed | 200 | 200 | 2.26 | 3.35 | 3.48 |  |  | 1.06 | true |
| gsi/query | >= 800 | fixed | 300 | 300 | 2.13 | 3.39 | 3.57 |  |  | 1.01 | true |
| gsi/query | >= 800 | knee | 400 | 400 | 1.77 | 3.36 | 3.5 |  |  | 0.99 | true |
| gsi/query | >= 800 | knee | 800 | 800 | 1.9 | 3.58 | 3.91 |  |  | 0.93 | true |
| kv/getitem-1kb | >= 32000 | fixed | 4000 | 3999.87 | 1.33 | 2.42 | 3.08 |  |  | 0.2 | true |
| kv/getitem-1kb | >= 32000 | fixed | 8000 | 7999.77 | 1.45 | 2.42 | 2.59 |  |  | 0.18 | true |
| kv/getitem-1kb | >= 32000 | fixed | 12000 | 11999.43 | 1.6 | 2.75 | 2.92 |  |  | 0.16 | true |
| kv/getitem-1kb | >= 32000 | knee | 16000 | 15999.27 | 1.83 | 3.08 | 3.36 |  |  | 0.15 | true |
| kv/getitem-1kb | >= 32000 | knee | 32000 | 31999.8 | 1.75 | 3.76 | 8.94 |  |  | 0.14 | true |
| kv/mixed-rw | >= 32000 | fixed | 4000 | 3999.97 | 1.33 | 2.24 | 2.95 |  |  | 0.21 | true |
| kv/mixed-rw | >= 32000 | fixed | 8000 | 7999.9 | 1.47 | 2.53 | 2.76 |  |  | 0.19 | true |
| kv/mixed-rw | >= 32000 | fixed | 12000 | 11999.3 | 1.79 | 2.97 | 3.58 |  |  | 0.17 | true |
| kv/mixed-rw | >= 32000 | knee | 16000 | 15999.7 | 1.78 | 3.29 | 28.14 |  |  | 0.16 | true |
| kv/mixed-rw | >= 32000 | knee | 32000 | 31998.87 | 1.73 | 4.1 | 11.73 |  |  | 0.15 | true |
| kv/putitem-1kb | >= 14000 | fixed | 1750 | 1749.97 | 1.2 | 2.43 | 2.94 |  |  | 0.22 | true |
| kv/putitem-1kb | >= 14000 | fixed | 3500 | 3499.93 | 1.31 | 2.19 | 3.21 |  |  | 0.22 | true |
| kv/putitem-1kb | >= 14000 | fixed | 5250 | 5249.87 | 1.43 | 2.4 | 9.16 |  |  | 0.21 | true |
| kv/putitem-1kb | >= 14000 | knee | 7000 | 6999.87 | 1.46 | 2.51 | 3.13 |  |  | 0.2 | true |
| kv/putitem-1kb | >= 14000 | knee | 14000 | 13999.6 | 1.74 | 3.24 | 11.08 |  |  | 0.17 | true |
| kv/updateitem-1kb | >= 8500 | fixed | 1062.5 | 1062.5 | 1.22 | 2.67 | 2.96 |  |  | 0.27 | true |
| kv/updateitem-1kb | >= 8500 | fixed | 2125 | 2124.9 | 1.29 | 2.19 | 3.02 |  |  | 0.25 | true |
| kv/updateitem-1kb | >= 8500 | fixed | 3187.5 | 3187.33 | 1.36 | 2.25 | 3.41 |  |  | 0.25 | true |
| kv/updateitem-1kb | >= 8500 | knee | 4250 | 4250 | 1.42 | 2.38 | 3.01 |  |  | 0.25 | true |
| kv/updateitem-1kb | >= 8500 | knee | 8500 | 8499.73 | 1.82 | 3.04 | 6.1 |  |  | 0.22 | true |
| query/pk-range | >= 3200 | fixed | 400 | 400 | 3.22 | 4.6 | 5.04 |  |  | 1.67 | true |
| query/pk-range | >= 3200 | fixed | 800 | 800 | 3.48 | 4.51 | 4.77 |  |  | 1.62 | true |
| query/pk-range | >= 3200 | fixed | 1200 | 1200 | 3.44 | 4.59 | 63.01 |  |  | 1.64 | true |
| query/pk-range | >= 3200 | knee | 1600 | 1600 | 3.51 | 4.59 | 5.11 |  |  | 1.63 | true |
| query/pk-range | >= 3200 | knee | 3200 | 3199.97 | 4.02 | 5.7 | 7.01 |  |  | 1.72 | true |
| scan/full | 9.5 (< 19) | fixed | 2.38 | 2.37 | 275.71 | 291.07 | 291.07 |  |  | 220.14 | true |
| scan/full | 9.5 (< 19) | fixed | 4.75 | 4.73 | 432.38 | 489.22 | 500.99 |  |  | 252.25 | true |
| scan/full | 9.5 (< 19) | fixed | 7.13 | 7.1 | 501.76 | 625.66 | 627.71 |  |  | 343.38 | true |
| scan/full | 9.5 (< 19) | knee | 9.5 | 9.5 | 523.01 | 590.34 | 619.52 |  |  | 383.68 | true |
| scan/full | 9.5 (< 19) | knee | 19 | 19 | 3907.58 | 7049.22 | 8069.12 |  |  | 375.3 | false |
| txn/twi-hotset | >= 2400 | fixed | 300 | 300 | 1.45 | 2.82 | 2.96 |  |  | 0.71 | true |
| txn/twi-hotset | >= 2400 | fixed | 600 | 600 | 1.41 | 2.37 | 2.54 |  |  | 0.66 | true |
| txn/twi-hotset | >= 2400 | fixed | 900 | 899.97 | 1.53 | 2.51 | 2.65 |  |  | 0.63 | true |
| txn/twi-hotset | >= 2400 | knee | 1200 | 1199.97 | 1.5 | 2.62 | 3.64 |  |  | 0.61 | true |
| txn/twi-hotset | >= 2400 | knee | 2400 | 2400 | 1.83 | 2.92 | 3.17 |  |  | 0.56 | true |
