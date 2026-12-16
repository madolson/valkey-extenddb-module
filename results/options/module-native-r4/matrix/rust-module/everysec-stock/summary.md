# rust-module full

Started 2026-11-30T15:11:29Z, wall 336 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"everysec","valkey_appendonly":"yes","valkey_appendfsync":"everysec","valkey_version":"255.255.255","layout":"rust-module"}

Uptime before:  15:11:29 up 15 days, 12:48,  0 users,  load average: 13.98, 13.09, 11.13
Uptime after:  15:17:05 up 15 days, 12:54,  0 users,  load average: 9.66, 13.33, 11.97

Storage per kv item (1 KB value): 1577 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| kv/putitem-1kb | 49000 (< 56000) | fixed | 1750 | 1749.97 | 1.36 | 17.45 | 29.09 |  |  | 0.24 | true |
| kv/putitem-1kb | 49000 (< 56000) | fixed | 3500 | 3500 | 1.39 | 9.05 | 58.59 |  |  | 0.23 | true |
| kv/putitem-1kb | 49000 (< 56000) | fixed | 5250 | 5249.83 | 1.79 | 46.34 | 80.9 |  |  | 0.21 | true |
| kv/putitem-1kb | 49000 (< 56000) | knee | 7000 | 6999.75 | 1.62 | 3.09 | 8.94 |  |  | 0.2 | true |
| kv/putitem-1kb | 49000 (< 56000) | knee | 14000 | 13999.75 | 1.75 | 6.46 | 15.93 |  |  | 0.18 | true |
| kv/putitem-1kb | 49000 (< 56000) | knee | 28000 | 27998.95 | 1.93 | 12.24 | 18.77 |  |  | 0.17 | true |
| kv/putitem-1kb | 49000 (< 56000) | knee | 56000 | 46091.2 | 169.73 | 361.98 | 457.22 | lg_overload=198098 |  | 0.14 | false |
| kv/putitem-1kb | 49000 (< 56000) | knee | 42000 | 41999.7 | 2.59 | 19.39 | 32.7 |  |  | 0.16 | true |
| kv/putitem-1kb | 49000 (< 56000) | knee | 49000 | 48998.7 | 3.03 | 17.04 | 24.88 |  |  | 0.14 | true |
| txn/twi-hotset | 900 (< 600) | fixed | 300 | 300 | 1.44 | 2.83 | 3.35 |  |  | 0.71 | true |
| txn/twi-hotset | 900 (< 600) | fixed | 600 | 600 | 1.55 | 217.09 | 370.69 |  |  | 0.68 | false |
| txn/twi-hotset | 900 (< 600) | fixed | 900 | 900 | 1.55 | 2.7 | 7.92 |  |  | 0.62 | true |
