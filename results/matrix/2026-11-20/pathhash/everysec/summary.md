# pathhash full

Started 2026-11-20T10:25:26Z, wall 1460 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"everysec","valkey_appendonly":"yes","valkey_appendfsync":"everysec","valkey_version":"255.255.255","layout":"pathhash"}

Uptime before:  10:25:26 up 5 days,  8:02,  0 users,  load average: 2.14, 2.54, 3.50
Uptime after:  10:49:46 up 5 days,  8:27,  0 users,  load average: 2.38, 2.54, 3.31

Storage per kv item (1 KB value): 1328 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | >= 12000 | fixed | 1500 | 1500 | 1.3 | 2.19 | 2.92 |  | ccf=33982 | 0.26 | true |
| cond/put-contention | >= 12000 | fixed | 3000 | 2999.93 | 1.35 | 2.21 | 2.56 |  | ccf=67864 | 0.26 | true |
| cond/put-contention | >= 12000 | fixed | 4500 | 4499.93 | 1.5 | 2.58 | 2.8 |  | ccf=101830 | 0.26 | true |
| cond/put-contention | >= 12000 | knee | 6000 | 5999.93 | 1.79 | 2.89 | 3.06 |  | ccf=135725 | 0.24 | true |
| cond/put-contention | >= 12000 | knee | 12000 | 11999.97 | 1.74 | 3.29 | 5.72 |  | ccf=271456 | 0.21 | true |
| gsi/query | >= 800 | fixed | 100 | 100 | 2.62 | 3.9 | 4.2 |  |  | 1.51 | true |
| gsi/query | >= 800 | fixed | 200 | 200 | 2.49 | 3.6 | 40.74 |  |  | 1.28 | true |
| gsi/query | >= 800 | fixed | 300 | 300 | 2.24 | 3.56 | 3.76 |  |  | 1.19 | true |
| gsi/query | >= 800 | knee | 400 | 400 | 1.98 | 3.48 | 3.55 |  |  | 1.15 | true |
| gsi/query | >= 800 | knee | 800 | 800 | 1.88 | 4.11 | 4.73 |  |  | 1.12 | true |
| kv/getitem-1kb | >= 32000 | fixed | 4000 | 3999.93 | 1.33 | 2.35 | 3.09 |  |  | 0.2 | true |
| kv/getitem-1kb | >= 32000 | fixed | 8000 | 7999.83 | 1.45 | 2.48 | 2.65 |  |  | 0.18 | true |
| kv/getitem-1kb | >= 32000 | fixed | 12000 | 11999.6 | 1.78 | 2.94 | 3.1 |  |  | 0.16 | true |
| kv/getitem-1kb | >= 32000 | knee | 16000 | 15998.97 | 1.79 | 3.23 | 4.64 |  |  | 0.15 | true |
| kv/getitem-1kb | >= 32000 | knee | 32000 | 32000 | 1.74 | 3.96 | 8.87 |  |  | 0.15 | true |
| kv/mixed-rw | >= 32000 | fixed | 4000 | 3999.93 | 1.35 | 2.25 | 3.03 |  |  | 0.22 | true |
| kv/mixed-rw | >= 32000 | fixed | 8000 | 7999.57 | 1.68 | 2.81 | 3.01 |  |  | 0.19 | true |
| kv/mixed-rw | >= 32000 | fixed | 12000 | 12000 | 1.73 | 3.25 | 4.75 |  |  | 0.18 | true |
| kv/mixed-rw | >= 32000 | knee | 16000 | 15999.77 | 1.69 | 3.38 | 26.99 |  |  | 0.17 | true |
| kv/mixed-rw | >= 32000 | knee | 32000 | 32000 | 1.71 | 5.57 | 15.71 |  |  | 0.16 | true |
| kv/putitem-1kb | >= 14000 | fixed | 1750 | 1749.97 | 1.25 | 2.49 | 3.2 |  |  | 0.25 | true |
| kv/putitem-1kb | >= 14000 | fixed | 3500 | 3499.9 | 1.38 | 2.32 | 3.15 |  |  | 0.24 | true |
| kv/putitem-1kb | >= 14000 | fixed | 5250 | 5249.77 | 1.68 | 2.76 | 4.21 |  |  | 0.23 | true |
| kv/putitem-1kb | >= 14000 | knee | 7000 | 6999.83 | 1.82 | 3.06 | 11.36 |  |  | 0.22 | true |
| kv/putitem-1kb | >= 14000 | knee | 14000 | 13999.8 | 1.65 | 3.73 | 16.02 |  |  | 0.2 | true |
| kv/updateitem-1kb | >= 8500 | fixed | 1062.5 | 1062.47 | 1.28 | 2.12 | 3.04 |  |  | 0.33 | true |
| kv/updateitem-1kb | >= 8500 | fixed | 2125 | 2124.97 | 1.34 | 2.19 | 2.57 |  |  | 0.31 | true |
| kv/updateitem-1kb | >= 8500 | fixed | 3187.5 | 3187.43 | 1.42 | 2.38 | 3.05 |  |  | 0.3 | true |
| kv/updateitem-1kb | >= 8500 | knee | 4250 | 4249.97 | 1.59 | 2.75 | 4.08 |  |  | 0.3 | true |
| kv/updateitem-1kb | >= 8500 | knee | 8500 | 8499.93 | 1.72 | 3.25 | 12.36 |  |  | 0.27 | true |
| query/pk-range | 1600 (< 3200) | fixed | 400 | 400 | 5.06 | 6.57 | 6.84 |  |  | 2.72 | true |
| query/pk-range | 1600 (< 3200) | fixed | 800 | 800 | 5.56 | 7.46 | 8.36 |  |  | 2.97 | true |
| query/pk-range | 1600 (< 3200) | fixed | 1200 | 1200 | 5.68 | 8.11 | 93.38 |  |  | 3.13 | true |
| query/pk-range | 1600 (< 3200) | knee | 1600 | 1600 | 7.82 | 11.15 | 13.11 |  |  | 3.35 | true |
| query/pk-range | 1600 (< 3200) | knee | 3200 | 1720.2 | 4890.62 | 5169.15 | 5238.78 | lg_overload=44391 |  | 3.91 | false |
| scan/full | 2.97 (< 3.56) | fixed | 2.38 | 2.37 | 879.62 | 982.02 | 982.02 |  |  | 579.01 | true |
| scan/full | 2.97 (< 3.56) | fixed | 4.75 | 4.73 | 1118.21 | 1212.42 | 1215.49 |  |  | 833.03 | false |
| scan/full | 2.97 (< 3.56) | fixed | 7.13 | 7.1 | 2656.26 | 3051.52 | 3149.82 |  |  | 943.85 | false |
| scan/full | 2.97 (< 3.56) | knee | 3.56 | 3.53 | 1009.15 | 1084.42 | 1084.42 |  |  | 750.19 | false |
| scan/full | 2.97 (< 3.56) | knee | 2.97 | 2.97 | 957.95 | 1113.09 | 1113.09 |  |  | 678.99 | true |
| txn/twi-hotset | >= 2400 | fixed | 300 | 300 | 1.74 | 3.03 | 3.14 |  |  | 0.97 | true |
| txn/twi-hotset | >= 2400 | fixed | 600 | 600 | 1.71 | 3 | 3.27 |  |  | 0.91 | true |
| txn/twi-hotset | >= 2400 | fixed | 900 | 899.97 | 1.73 | 3.01 | 3.79 |  |  | 0.88 | true |
| txn/twi-hotset | >= 2400 | knee | 1200 | 1200 | 1.7 | 3.27 | 3.78 |  |  | 0.87 | true |
| txn/twi-hotset | >= 2400 | knee | 2400 | 2399.97 | 1.64 | 3.51 | 7.02 |  |  | 0.86 | true |
