# search full

Started 2026-11-20T12:35:57Z, wall 559 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"always","valkey_appendonly":"yes","valkey_appendfsync":"always","valkey_version":"255.255.255","layout":"search"}

Uptime before:  12:35:57 up 5 days, 10:13,  0 users,  load average: 1.87, 2.79, 3.14
Uptime after:  12:45:16 up 5 days, 10:22,  0 users,  load average: 3.72, 3.35, 3.25

Storage per kv item (1 KB value): 1433 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| kv/putitem-1kb | 7000 (< 14000) | fixed | 1750 | 1750 | 10.7 | 16.11 | 26.91 |  |  | 0.28 | true |
| kv/putitem-1kb | 7000 (< 14000) | fixed | 3500 | 3500 | 11.29 | 17.22 | 25.66 |  |  | 0.24 | true |
| kv/putitem-1kb | 7000 (< 14000) | fixed | 5250 | 5249.8 | 12.08 | 17.98 | 24.64 |  |  | 0.22 | true |
| kv/putitem-1kb | 7000 (< 14000) | knee | 7000 | 6999.93 | 11.98 | 19.01 | 29.58 |  |  | 0.22 | true |
| kv/putitem-1kb | 7000 (< 14000) | knee | 14000 | 11304.73 | 712.19 | 858.62 | 877.57 | lg_overload=80855 |  | 0.2 | false |
| kv/updateitem-1kb | 531.25 (< 796.88) | fixed | 1062.5 | 1062.43 | 21.31 | 28.26 | 32.86 |  |  | 0.47 | false |
| kv/updateitem-1kb | 531.25 (< 796.88) | fixed | 2125 | 2125 | 22.18 | 27.7 | 36.48 |  |  | 0.33 | false |
| kv/updateitem-1kb | 531.25 (< 796.88) | fixed | 3187.5 | 3187.43 | 23.23 | 33.82 | 48.7 |  |  | 0.31 | false |
| kv/updateitem-1kb | 531.25 (< 796.88) | knee | 531.25 | 531.23 | 13.91 | 26.8 | 31.7 |  |  | 0.56 | true |
| kv/updateitem-1kb | 531.25 (< 796.88) | knee | 796.88 | 796.87 | 20.58 | 27.55 | 62.94 |  |  | 0.38 | false |
| txn/twi-hotset | 300 (< 375) | fixed | 300 | 300 | 7.92 | 12.86 | 19.63 |  |  | 1.35 | true |
| txn/twi-hotset | 300 (< 375) | fixed | 600 | 600 | 236.54 | 1793.02 | 2691.07 |  |  | 2.23 | false |
| txn/twi-hotset | 300 (< 375) | fixed | 900 | 325.63 | 2087.94 | 4943.87 | 4997.12 | timeout=14396 transport=2835 |  | 9.39 | false |
| txn/twi-hotset | 300 (< 375) | knee | 450 | 450 | 79.23 | 546.82 | 803.33 |  |  | 1.69 | false |
| txn/twi-hotset | 300 (< 375) | knee | 375 | 375 | 30.85 | 163.33 | 270.33 |  |  | 1.58 | false |
