# rust-module full

Started 2026-11-30T15:23:29Z, wall 241 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"everysec","valkey_appendonly":"yes","valkey_appendfsync":"everysec","valkey_version":"255.255.255","layout":"rust-module"}

Uptime before:  15:23:29 up 15 days, 13:00,  0 users,  load average: 15.59, 15.19, 13.21
Uptime after:  15:27:30 up 15 days, 13:04,  0 users,  load average: 21.96, 17.17, 14.30

Storage per kv item (1 KB value): 1577 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| kv/putitem-1kb | 35000 (< 42000) | fixed | 1750 | 1749.97 | 1.34 | 3.16 | 4.3 |  |  | 0.25 | true |
| kv/putitem-1kb | 35000 (< 42000) | fixed | 3500 | 3499.87 | 1.45 | 3.33 | 6.24 |  |  | 0.23 | true |
| kv/putitem-1kb | 35000 (< 42000) | fixed | 5250 | 5249.97 | 1.58 | 3.73 | 8.17 |  |  | 0.21 | true |
| kv/putitem-1kb | 35000 (< 42000) | knee | 7000 | 6999.7 | 1.74 | 4.3 | 9.85 |  |  | 0.2 | true |
| kv/putitem-1kb | 35000 (< 42000) | knee | 14000 | 13999.65 | 1.87 | 10.18 | 17.54 |  |  | 0.19 | true |
| kv/putitem-1kb | 35000 (< 42000) | knee | 28000 | 27999.05 | 2.17 | 14.62 | 24.03 |  |  | 0.17 | true |
| kv/putitem-1kb | 35000 (< 42000) | knee | 56000 | 37486.35 | 209.79 | 429.57 | 491.78 | lg_overload=370254 |  | 0.15 | false |
| kv/putitem-1kb | 35000 (< 42000) | knee | 42000 | 41388.35 | 10.31 | 330.5 | 417.79 | lg_overload=12189 |  | 0.15 | false |
| kv/putitem-1kb | 35000 (< 42000) | knee | 35000 | 34998.9 | 2.46 | 12.87 | 18.99 |  |  | 0.17 | true |
