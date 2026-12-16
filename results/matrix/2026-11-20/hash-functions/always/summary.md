# hash-functions full

Started 2026-11-20T12:54:18Z, wall 536 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"always","valkey_appendonly":"yes","valkey_appendfsync":"always","valkey_version":"255.255.255","layout":"hash-functions"}

Uptime before:  12:54:18 up 5 days, 10:31,  0 users,  load average: 2.24, 3.19, 3.30
Uptime after:  13:03:14 up 5 days, 10:40,  0 users,  load average: 2.49, 2.71, 3.03

Storage per kv item (1 KB value): 1435 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| kv/putitem-1kb | 7000 (< 14000) | fixed | 1750 | 1750 | 5.97 | 9.18 | 14.18 |  |  | 0.24 | true |
| kv/putitem-1kb | 7000 (< 14000) | fixed | 3500 | 3499.83 | 6.4 | 9.82 | 15.06 |  |  | 0.22 | true |
| kv/putitem-1kb | 7000 (< 14000) | fixed | 5250 | 5249.9 | 6.88 | 11.8 | 18.22 |  |  | 0.21 | true |
| kv/putitem-1kb | 7000 (< 14000) | knee | 7000 | 6999.8 | 7.43 | 12.86 | 19.26 |  |  | 0.2 | true |
| kv/putitem-1kb | 7000 (< 14000) | knee | 14000 | 12169.53 | 624.13 | 2263.04 | 4005.89 | lg_overload=54859 timeout=26 transport=20 |  | 0.2 | false |
| kv/updateitem-1kb | >= 8500 | fixed | 1062.5 | 1062.47 | 11.75 | 14.93 | 22.32 |  |  | 0.42 | true |
| kv/updateitem-1kb | >= 8500 | fixed | 2125 | 2124.93 | 12.38 | 18.3 | 25.01 |  |  | 0.33 | true |
| kv/updateitem-1kb | >= 8500 | fixed | 3187.5 | 3187.5 | 12.92 | 20.27 | 29.47 |  |  | 0.3 | true |
| kv/updateitem-1kb | >= 8500 | knee | 4250 | 4249.97 | 13.5 | 22.03 | 30.53 |  |  | 0.28 | true |
| kv/updateitem-1kb | >= 8500 | knee | 8500 | 8499.8 | 16.8 | 41.31 | 61.12 |  |  | 0.26 | true |
| txn/twi-hotset | 525 (< 600) | fixed | 300 | 300 | 5.11 | 19.92 | 62.59 |  |  | 0.98 | true |
| txn/twi-hotset | 525 (< 600) | fixed | 600 | 582.17 | 46.85 | 4984.83 | 5001.22 | timeout=535 |  | 0.94 | false |
| txn/twi-hotset | 525 (< 600) | fixed | 900 | 610.47 | 137.22 | 5001.22 | 5005.31 | timeout=8682 transport=4 |  | 1.12 | false |
| txn/twi-hotset | 525 (< 600) | knee | 450 | 450 | 11.06 | 37.66 | 78.59 |  |  | 1.01 | true |
| txn/twi-hotset | 525 (< 600) | knee | 525 | 525 | 15.58 | 64.7 | 101.12 |  |  | 0.99 | true |
