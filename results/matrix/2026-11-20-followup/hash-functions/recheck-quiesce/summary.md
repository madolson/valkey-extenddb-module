# hash-functions full

Started 2026-11-20T23:51:32Z, wall 904 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"everysec","valkey_appendonly":"yes","valkey_appendfsync":"everysec","valkey_version":"255.255.255","layout":"hash-functions"}

Uptime before:  23:51:32 up 5 days, 21:28,  0 users,  load average: 4.10, 4.92, 4.94
Uptime after:  00:06:36 up 5 days, 21:43,  0 users,  load average: 4.67, 5.90, 5.74

Storage per kv item (1 KB value): 1435 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| kv/putitem-1kb | 35000 (< 42000) | fixed | 1750 | 1749.97 | 1.25 | 2.63 | 3.04 |  |  | 0.24 | true |
| kv/putitem-1kb | 35000 (< 42000) | fixed | 3500 | 3499.83 | 1.35 | 2.25 | 3.16 |  |  | 0.23 | true |
| kv/putitem-1kb | 35000 (< 42000) | fixed | 5250 | 5249.73 | 1.51 | 2.66 | 9.72 |  |  | 0.23 | true |
| kv/putitem-1kb | 35000 (< 42000) | knee | 7000 | 6999.8 | 1.85 | 2.91 | 7.65 |  |  | 0.21 | true |
| kv/putitem-1kb | 35000 (< 42000) | knee | 14000 | 13999.9 | 1.69 | 3.56 | 15.99 |  |  | 0.2 | true |
| kv/putitem-1kb | 35000 (< 42000) | knee | 28000 | 27999.35 | 1.79 | 15.48 | 23.82 |  |  | 0.18 | true |
| kv/putitem-1kb | 35000 (< 42000) | knee | 56000 | 40912.65 | 181.25 | 549.89 | 1185.79 | lg_overload=301744 |  | 0.17 | false |
| kv/putitem-1kb | 35000 (< 42000) | knee | 42000 | 39089.15 | 196.99 | 552.45 | 1060.86 | lg_overload=58198 |  | 0.18 | false |
| kv/putitem-1kb | 35000 (< 42000) | knee | 35000 | 34999.7 | 2.01 | 22.21 | 37.38 |  |  | 0.18 | true |
| kv/updateitem-1kb | 29750 (< 34000) | fixed | 1062.5 | 1062.47 | 1.28 | 2.1 | 3.02 |  |  | 0.32 | true |
| kv/updateitem-1kb | 29750 (< 34000) | fixed | 2125 | 2125 | 1.35 | 2.23 | 12.03 |  |  | 0.32 | true |
| kv/updateitem-1kb | 29750 (< 34000) | fixed | 3187.5 | 3187.4 | 1.42 | 2.42 | 3.77 |  |  | 0.31 | true |
| kv/updateitem-1kb | 29750 (< 34000) | knee | 4250 | 4249.8 | 1.76 | 2.87 | 7.42 |  |  | 0.31 | true |
| kv/updateitem-1kb | 29750 (< 34000) | knee | 8500 | 8499.9 | 1.67 | 3.26 | 11.18 |  |  | 0.28 | true |
| kv/updateitem-1kb | 29750 (< 34000) | knee | 17000 | 16999.95 | 1.72 | 8.65 | 17.84 |  |  | 0.26 | true |
| kv/updateitem-1kb | 29750 (< 34000) | knee | 34000 | 30321.9 | 240.26 | 773.12 | 1550.34 | lg_overload=73550 |  | 0.24 | false |
| kv/updateitem-1kb | 29750 (< 34000) | knee | 25500 | 25499.75 | 2.4 | 47.74 | 80.38 |  |  | 0.26 | true |
| kv/updateitem-1kb | 29750 (< 34000) | knee | 29750 | 29750 | 2.65 | 23.52 | 36.64 |  |  | 0.23 | true |
| query/pk-range | 1600 (< 1700) | fixed | 400 | 400 | 4.71 | 5.92 | 6.39 |  |  | 2.56 | true |
| query/pk-range | 1600 (< 1700) | fixed | 800 | 800 | 4.93 | 6.64 | 7.38 |  |  | 2.68 | true |
| query/pk-range | 1600 (< 1700) | fixed | 1200 | 1200 | 4.92 | 6.61 | 7.26 |  |  | 2.71 | true |
| query/pk-range | 1600 (< 1700) | knee | 1600 | 1599.95 | 5.14 | 7.9 | 78.78 |  |  | 2.81 | true |
| query/pk-range | 1600 (< 1700) | knee | 3200 | 2200.8 | 3866.62 | 5177.34 | 5668.86 | lg_overload=19979 |  | 3.41 | false |
| query/pk-range | 1600 (< 1700) | knee | 2400 | 2161.35 | 3688.45 | 4726.78 | 4935.68 | lg_overload=4771 |  | 3.46 | false |
| query/pk-range | 1600 (< 1700) | knee | 2000 | 1999.95 | 1333.25 | 2557.95 | 2951.17 |  |  | 3.74 | false |
| query/pk-range | 1600 (< 1700) | knee | 1800 | 1800 | 753.15 | 1359.87 | 1631.23 |  |  | 4.14 | false |
| query/pk-range | 1600 (< 1700) | knee | 1700 | 1700 | 658.43 | 1118.21 | 1287.17 |  |  | 4.37 | false |
| scan/full | 4.16 (< 4.45) | fixed | 2.38 | 2.37 | 914.94 | 989.18 | 989.18 |  |  | 583.38 | true |
| scan/full | 4.16 (< 4.45) | fixed | 4.75 | 4.73 | 1018.88 | 1070.08 | 1080.32 |  |  | 815.42 | false |
| scan/full | 4.16 (< 4.45) | fixed | 7.13 | 7.1 | 1632.26 | 1793.02 | 1860.61 |  |  | 946.29 | false |
| scan/full | 4.16 (< 4.45) | knee | 3.56 | 3.55 | 956.42 | 1046.53 | 1046.53 |  |  | 740.85 | true |
| scan/full | 4.16 (< 4.45) | knee | 4.16 | 4.15 | 999.94 | 1072.13 | 1072.13 |  |  | 790 | true |
| scan/full | 4.16 (< 4.45) | knee | 4.45 | 4.45 | 1038.85 | 1116.16 | 1116.16 |  |  | 822.81 | false |
