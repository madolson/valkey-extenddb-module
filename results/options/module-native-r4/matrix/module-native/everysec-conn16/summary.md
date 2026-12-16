# module-native full

Started 2026-11-30T15:09:32Z, wall 108 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"everysec","valkey_appendonly":"yes","valkey_appendfsync":"everysec","valkey_version":"255.255.255","layout":"module-native"}

Uptime before:  15:09:32 up 15 days, 12:46,  0 users,  load average: 14.33, 12.96, 10.85
Uptime after:  15:11:20 up 15 days, 12:48,  0 users,  load average: 14.79, 13.21, 11.15

Storage per kv item (1 KB value): 1198 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| kv/getitem-1kb | 12000 (< 8000) | fixed | 4000 | 3999.87 | 1.41 | 3.06 | 36.83 |  |  | 0.22 | true |
| kv/getitem-1kb | 12000 (< 8000) | fixed | 8000 | 7999.93 | 1.71 | 167.55 | 323.07 |  |  | 0.19 | false |
| kv/getitem-1kb | 12000 (< 8000) | fixed | 12000 | 11999.73 | 1.83 | 5.39 | 10.43 |  |  | 0.17 | true |
