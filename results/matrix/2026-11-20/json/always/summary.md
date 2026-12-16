# json full

Started 2026-11-20T12:17:57Z, wall 533 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"always","valkey_appendonly":"yes","valkey_appendfsync":"always","valkey_version":"255.255.255","layout":"json"}

Uptime before:  12:17:57 up 5 days,  9:55,  0 users,  load average: 5.69, 4.11, 3.49
Uptime after:  12:26:50 up 5 days, 10:04,  0 users,  load average: 2.65, 3.32, 3.37

Storage per kv item (1 KB value): 1457 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| kv/putitem-1kb | 7000 (< 14000) | fixed | 1750 | 1749.97 | 5.89 | 9.02 | 14.24 |  |  | 0.24 | true |
| kv/putitem-1kb | 7000 (< 14000) | fixed | 3500 | 3499.87 | 6.35 | 9.5 | 13.94 |  |  | 0.22 | true |
| kv/putitem-1kb | 7000 (< 14000) | fixed | 5250 | 5249.93 | 6.74 | 10.82 | 19.14 |  |  | 0.21 | true |
| kv/putitem-1kb | 7000 (< 14000) | knee | 7000 | 6999.67 | 7.4 | 12.25 | 21.2 |  |  | 0.2 | true |
| kv/putitem-1kb | 7000 (< 14000) | knee | 14000 | 12342.3 | 654.85 | 795.65 | 818.69 | lg_overload=49731 |  | 0.19 | false |
| kv/updateitem-1kb | >= 8500 | fixed | 1062.5 | 1062.5 | 11.67 | 15.65 | 27.79 |  |  | 0.43 | true |
| kv/updateitem-1kb | >= 8500 | fixed | 2125 | 2124.97 | 12.38 | 19.06 | 37.82 |  |  | 0.34 | true |
| kv/updateitem-1kb | >= 8500 | fixed | 3187.5 | 3187.5 | 13.01 | 50.91 | 67.07 |  |  | 0.31 | true |
| kv/updateitem-1kb | >= 8500 | knee | 4250 | 4249.93 | 13.54 | 31.81 | 53.12 |  |  | 0.29 | true |
| kv/updateitem-1kb | >= 8500 | knee | 8500 | 8499.73 | 16.12 | 29.71 | 39.14 |  |  | 0.26 | true |
| txn/twi-hotset | 525 (< 600) | fixed | 300 | 300 | 5.83 | 20.08 | 36.9 |  |  | 1.09 | true |
| txn/twi-hotset | 525 (< 600) | fixed | 600 | 600 | 20.53 | 73.41 | 118.78 |  |  | 1.17 | false |
| txn/twi-hotset | 525 (< 600) | fixed | 900 | 498.83 | 86.72 | 4874.24 | 4988.93 | timeout=9525 transport=2509 |  | 4.05 | false |
| txn/twi-hotset | 525 (< 600) | knee | 450 | 450 | 12.62 | 40.19 | 58.53 |  |  | 1.15 | true |
| txn/twi-hotset | 525 (< 600) | knee | 525 | 524.97 | 18.75 | 60.83 | 103.23 |  |  | 1.17 | true |
