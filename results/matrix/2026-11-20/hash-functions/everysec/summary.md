# hash-functions full

Started 2026-11-20T11:39:47Z, wall 1459 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"everysec","valkey_appendonly":"yes","valkey_appendfsync":"everysec","valkey_version":"255.255.255","layout":"hash-functions"}

Uptime before:  11:39:47 up 5 days,  9:17,  0 users,  load average: 0.78, 1.89, 2.72
Uptime after:  12:04:06 up 5 days,  9:41,  0 users,  load average: 1.99, 2.36, 2.99

Storage per kv item (1 KB value): 1435 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | >= 12000 | fixed | 1500 | 1500 | 1.26 | 2.45 | 2.85 |  | ccf=33982 | 0.24 | true |
| cond/put-contention | >= 12000 | fixed | 3000 | 2999.87 | 1.33 | 2.28 | 2.89 |  | ccf=67862 | 0.23 | true |
| cond/put-contention | >= 12000 | fixed | 4500 | 4499.97 | 1.42 | 2.53 | 2.89 |  | ccf=101831 | 0.23 | true |
| cond/put-contention | >= 12000 | knee | 6000 | 5999.93 | 1.53 | 2.74 | 3.06 |  | ccf=135725 | 0.22 | true |
| cond/put-contention | >= 12000 | knee | 12000 | 11999.9 | 1.69 | 3.15 | 6.52 |  | ccf=271454 | 0.19 | true |
| gsi/query | >= 800 | fixed | 100 | 100 | 2.64 | 3.87 | 4.04 |  |  | 1.46 | true |
| gsi/query | >= 800 | fixed | 200 | 200 | 2.27 | 3.5 | 40.61 |  |  | 1.25 | true |
| gsi/query | >= 800 | fixed | 300 | 300 | 2.25 | 3.54 | 3.84 |  |  | 1.17 | true |
| gsi/query | >= 800 | knee | 400 | 400 | 1.92 | 3.46 | 3.69 |  |  | 1.13 | true |
| gsi/query | >= 800 | knee | 800 | 800 | 1.85 | 4.09 | 4.2 |  |  | 1.09 | true |
| kv/getitem-1kb | >= 32000 | fixed | 4000 | 3999.9 | 1.32 | 2.23 | 3.08 |  |  | 0.2 | true |
| kv/getitem-1kb | >= 32000 | fixed | 8000 | 7999.9 | 1.46 | 2.44 | 2.61 |  |  | 0.18 | true |
| kv/getitem-1kb | >= 32000 | fixed | 12000 | 11999.37 | 1.66 | 2.81 | 2.98 |  |  | 0.16 | true |
| kv/getitem-1kb | >= 32000 | knee | 16000 | 15999.73 | 1.81 | 3.1 | 3.38 |  |  | 0.15 | true |
| kv/getitem-1kb | >= 32000 | knee | 32000 | 31999.83 | 1.72 | 3.79 | 9.02 |  |  | 0.15 | true |
| kv/mixed-rw | >= 32000 | fixed | 4000 | 4000 | 1.35 | 2.24 | 3.09 |  |  | 0.22 | true |
| kv/mixed-rw | >= 32000 | fixed | 8000 | 7999.9 | 1.54 | 2.68 | 2.94 |  |  | 0.2 | true |
| kv/mixed-rw | >= 32000 | fixed | 12000 | 11999.9 | 1.77 | 3.16 | 4.97 |  |  | 0.17 | true |
| kv/mixed-rw | >= 32000 | knee | 16000 | 15998.83 | 1.73 | 3.35 | 30.27 |  |  | 0.17 | true |
| kv/mixed-rw | >= 32000 | knee | 32000 | 31999.87 | 1.71 | 4.23 | 12.9 |  |  | 0.16 | true |
| kv/putitem-1kb | >= 14000 | fixed | 1750 | 1749.93 | 1.25 | 2.5 | 3.01 |  |  | 0.24 | true |
| kv/putitem-1kb | >= 14000 | fixed | 3500 | 3499.87 | 1.34 | 2.27 | 3.3 |  |  | 0.24 | true |
| kv/putitem-1kb | >= 14000 | fixed | 5250 | 5250 | 1.53 | 2.67 | 9.67 |  |  | 0.23 | true |
| kv/putitem-1kb | >= 14000 | knee | 7000 | 6999.83 | 1.84 | 2.94 | 10.44 |  |  | 0.22 | true |
| kv/putitem-1kb | >= 14000 | knee | 14000 | 13999.93 | 1.67 | 3.55 | 15.95 |  |  | 0.2 | true |
| kv/updateitem-1kb | >= 8500 | fixed | 1062.5 | 1062.47 | 1.3 | 2.15 | 3.05 |  |  | 0.33 | true |
| kv/updateitem-1kb | >= 8500 | fixed | 2125 | 2124.97 | 1.35 | 2.23 | 3.44 |  |  | 0.31 | true |
| kv/updateitem-1kb | >= 8500 | fixed | 3187.5 | 3187.47 | 1.42 | 2.42 | 3.11 |  |  | 0.31 | true |
| kv/updateitem-1kb | >= 8500 | knee | 4250 | 4249.93 | 1.79 | 2.89 | 4 |  |  | 0.31 | true |
| kv/updateitem-1kb | >= 8500 | knee | 8500 | 8499.57 | 1.68 | 3.27 | 10.68 |  |  | 0.28 | true |
| query/pk-range | 1600 (< 3200) | fixed | 400 | 400 | 5.03 | 6.38 | 6.76 |  |  | 2.66 | true |
| query/pk-range | 1600 (< 3200) | fixed | 800 | 800 | 5.04 | 6.81 | 7.42 |  |  | 2.79 | true |
| query/pk-range | 1600 (< 3200) | fixed | 1200 | 1200 | 5.01 | 6.88 | 78.66 |  |  | 2.86 | true |
| query/pk-range | 1600 (< 3200) | knee | 1600 | 1600 | 5.59 | 7.8 | 9.18 |  |  | 3.05 | true |
| query/pk-range | 1600 (< 3200) | knee | 3200 | 2055.5 | 4134.91 | 4931.58 | 5214.21 | lg_overload=34333 |  | 3.64 | false |
| scan/full | 5.34 (< 5.94) | fixed | 2.38 | 2.37 | 796.67 | 913.41 | 913.41 |  |  | 518.17 | true |
| scan/full | 5.34 (< 5.94) | fixed | 4.75 | 4.73 | 936.96 | 1018.88 | 1024.51 |  |  | 730.21 | true |
| scan/full | 5.34 (< 5.94) | fixed | 7.13 | 7.1 | 1116.16 | 1238.02 | 1246.21 |  |  | 861.6 | false |
| scan/full | 5.34 (< 5.94) | knee | 5.94 | 5.93 | 1010.18 | 1082.37 | 1110.02 |  |  | 803.26 | false |
| scan/full | 5.34 (< 5.94) | knee | 5.34 | 5.33 | 970.24 | 1077.25 | 1082.37 |  |  | 768.37 | true |
| txn/twi-hotset | >= 2400 | fixed | 300 | 300 | 1.76 | 3.07 | 3.22 |  |  | 0.98 | true |
| txn/twi-hotset | >= 2400 | fixed | 600 | 600 | 1.79 | 3.03 | 3.26 |  |  | 0.92 | true |
| txn/twi-hotset | >= 2400 | fixed | 900 | 900 | 1.74 | 3.02 | 3.56 |  |  | 0.87 | true |
| txn/twi-hotset | >= 2400 | knee | 1200 | 1199.97 | 1.68 | 3.23 | 3.47 |  |  | 0.85 | true |
| txn/twi-hotset | >= 2400 | knee | 2400 | 2400 | 1.62 | 3.41 | 4.38 |  |  | 0.83 | true |
