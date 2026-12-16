# json full

Started 2026-11-20T10:00:57Z, wall 1459 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"everysec","valkey_appendonly":"yes","valkey_appendfsync":"everysec","valkey_version":"255.255.255","layout":"json"}

Uptime before:  10:00:57 up 5 days,  7:38,  0 users,  load average: 1.33, 3.05, 4.66
Uptime after:  10:25:16 up 5 days,  8:02,  0 users,  load average: 2.53, 2.62, 3.53

Storage per kv item (1 KB value): 1456 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | >= 12000 | fixed | 1500 | 1499.97 | 1.25 | 2.43 | 2.86 |  | ccf=33982 | 0.24 | true |
| cond/put-contention | >= 12000 | fixed | 3000 | 2999.9 | 1.32 | 2.37 | 3.06 |  | ccf=67863 | 0.24 | true |
| cond/put-contention | >= 12000 | fixed | 4500 | 4499.83 | 1.42 | 2.59 | 3.38 |  | ccf=101827 | 0.24 | true |
| cond/put-contention | >= 12000 | knee | 6000 | 5999.8 | 1.58 | 2.85 | 3.56 |  | ccf=135721 | 0.22 | true |
| cond/put-contention | >= 12000 | knee | 12000 | 11999.6 | 1.7 | 3.26 | 7.27 |  | ccf=271445 | 0.19 | true |
| gsi/query | >= 800 | fixed | 100 | 100 | 2.64 | 3.94 | 4.36 |  |  | 1.54 | true |
| gsi/query | >= 800 | fixed | 200 | 200 | 2.22 | 3.09 | 42.72 |  |  | 1.38 | true |
| gsi/query | >= 800 | fixed | 300 | 300 | 2.42 | 7.13 | 9.61 |  |  | 1.55 | true |
| gsi/query | >= 800 | knee | 400 | 400 | 2.09 | 2.89 | 3.58 |  |  | 1.2 | true |
| gsi/query | >= 800 | knee | 800 | 799.97 | 1.7 | 3.12 | 3.33 |  |  | 1.13 | true |
| kv/getitem-1kb | >= 32000 | fixed | 4000 | 3999.9 | 1.32 | 2.18 | 2.86 |  |  | 0.2 | true |
| kv/getitem-1kb | >= 32000 | fixed | 8000 | 7999.93 | 1.46 | 2.5 | 2.69 |  |  | 0.18 | true |
| kv/getitem-1kb | >= 32000 | fixed | 12000 | 11999.53 | 1.77 | 2.93 | 3.14 |  |  | 0.16 | true |
| kv/getitem-1kb | >= 32000 | knee | 16000 | 15999.73 | 1.79 | 3.22 | 3.68 |  |  | 0.15 | true |
| kv/getitem-1kb | >= 32000 | knee | 32000 | 31999.4 | 1.73 | 4.71 | 12.52 |  |  | 0.15 | true |
| kv/mixed-rw | >= 32000 | fixed | 4000 | 3999.9 | 1.36 | 2.25 | 2.67 |  |  | 0.22 | true |
| kv/mixed-rw | >= 32000 | fixed | 8000 | 7999.83 | 1.63 | 2.78 | 3.04 |  |  | 0.2 | true |
| kv/mixed-rw | >= 32000 | fixed | 12000 | 11999.9 | 1.75 | 3.25 | 9.07 |  |  | 0.18 | true |
| kv/mixed-rw | >= 32000 | knee | 16000 | 15998.97 | 1.72 | 3.8 | 25.62 |  |  | 0.18 | true |
| kv/mixed-rw | >= 32000 | knee | 32000 | 31999.97 | 1.7 | 5.33 | 13.34 |  |  | 0.16 | true |
| kv/putitem-1kb | >= 14000 | fixed | 1750 | 1749.93 | 1.25 | 2.64 | 3.12 |  |  | 0.24 | true |
| kv/putitem-1kb | >= 14000 | fixed | 3500 | 3499.87 | 1.36 | 2.28 | 2.53 |  |  | 0.24 | true |
| kv/putitem-1kb | >= 14000 | fixed | 5250 | 5250 | 1.56 | 2.71 | 6.4 |  |  | 0.23 | true |
| kv/putitem-1kb | >= 14000 | knee | 7000 | 6999.7 | 1.84 | 2.94 | 5.68 |  |  | 0.22 | true |
| kv/putitem-1kb | >= 14000 | knee | 14000 | 13999.87 | 1.68 | 3.57 | 14.43 |  |  | 0.2 | true |
| kv/updateitem-1kb | >= 8500 | fixed | 1062.5 | 1062.5 | 1.3 | 2.13 | 3.05 |  |  | 0.34 | true |
| kv/updateitem-1kb | >= 8500 | fixed | 2125 | 2124.9 | 1.35 | 2.23 | 2.4 |  |  | 0.32 | true |
| kv/updateitem-1kb | >= 8500 | fixed | 3187.5 | 3187.47 | 1.42 | 2.48 | 5.89 |  |  | 0.32 | true |
| kv/updateitem-1kb | >= 8500 | knee | 4250 | 4249.8 | 1.83 | 2.93 | 5.86 |  |  | 0.31 | true |
| kv/updateitem-1kb | >= 8500 | knee | 8500 | 8499.6 | 1.69 | 3.32 | 12.55 |  |  | 0.29 | true |
| query/pk-range | 1600 (< 3200) | fixed | 400 | 400 | 5.33 | 6.72 | 7.08 |  |  | 2.78 | true |
| query/pk-range | 1600 (< 3200) | fixed | 800 | 800 | 5.49 | 7.42 | 8.15 |  |  | 3.03 | true |
| query/pk-range | 1600 (< 3200) | fixed | 1200 | 1200 | 5.83 | 15.5 | 90.69 |  |  | 3.29 | true |
| query/pk-range | 1600 (< 3200) | knee | 1600 | 1600 | 7.4 | 22.83 | 29.66 |  |  | 3.3 | true |
| query/pk-range | 1600 (< 3200) | knee | 3200 | 2077.73 | 4050.94 | 4431.87 | 4562.94 | lg_overload=33667 |  | 2.94 | false |
| scan/full | 2.38 (< 2.97) | fixed | 2.38 | 2.37 | 992.77 | 1130.49 | 1130.49 |  |  | 597.32 | true |
| scan/full | 2.38 (< 2.97) | fixed | 4.75 | 4.73 | 1197.06 | 1316.86 | 1363.97 |  |  | 813.66 | false |
| scan/full | 2.38 (< 2.97) | fixed | 7.13 | 7.1 | 1844.22 | 2019.33 | 2061.31 |  |  | 894.46 | false |
| scan/full | 2.38 (< 2.97) | knee | 3.56 | 3.53 | 1112.06 | 1238.02 | 1284.1 |  |  | 727.45 | false |
| scan/full | 2.38 (< 2.97) | knee | 2.97 | 2.97 | 1064.96 | 1204.22 | 1204.22 |  |  | 671.01 | false |
| txn/twi-hotset | >= 2400 | fixed | 300 | 300 | 1.85 | 3.17 | 3.34 |  |  | 1.08 | true |
| txn/twi-hotset | >= 2400 | fixed | 600 | 600 | 1.71 | 3.29 | 4.8 |  |  | 1.01 | true |
| txn/twi-hotset | >= 2400 | fixed | 900 | 900 | 1.66 | 3.35 | 4.34 |  |  | 0.98 | true |
| txn/twi-hotset | >= 2400 | knee | 1200 | 1200 | 1.63 | 3.5 | 4.51 |  |  | 0.98 | true |
| txn/twi-hotset | >= 2400 | knee | 2400 | 2399.97 | 1.78 | 4.06 | 16.94 |  |  | 0.96 | true |
