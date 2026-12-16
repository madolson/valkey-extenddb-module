# module-native full

Started 2026-11-30T15:06:31Z, wall 172 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"everysec","valkey_appendonly":"yes","valkey_appendfsync":"everysec","valkey_version":"255.255.255","layout":"module-native"}

Uptime before:  15:06:31 up 15 days, 12:43,  0 users,  load average: 13.81, 12.42, 10.30
Uptime after:  15:09:23 up 15 days, 12:46,  0 users,  load average: 15.09, 13.05, 10.85

Storage per kv item (1 KB value): 1200 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| kv/getitem-1kb | 14000 (< 15000) | fixed | 4000 | 3999.93 | 1.6 | 47.17 | 85.31 |  |  | 0.19 | true |
| kv/getitem-1kb | 14000 (< 15000) | fixed | 8000 | 7999.93 | 1.48 | 2.51 | 2.99 |  |  | 0.18 | true |
| kv/getitem-1kb | 14000 (< 15000) | fixed | 12000 | 11999.73 | 1.73 | 9.71 | 29.55 |  |  | 0.16 | true |
| kv/getitem-1kb | 14000 (< 15000) | knee | 16000 | 15990.3 | 2.04 | 148.35 | 244.74 | transport=194 |  | 0.15 | false |
| kv/getitem-1kb | 14000 (< 15000) | knee | 14000 | 13999.1 | 1.88 | 31.06 | 81.41 |  |  | 0.16 | true |
| kv/getitem-1kb | 14000 (< 15000) | knee | 15000 | 14848.4 | 2.4 | 745.47 | 911.87 | lg_overload=2325 transport=702 |  | 0.15 | false |
