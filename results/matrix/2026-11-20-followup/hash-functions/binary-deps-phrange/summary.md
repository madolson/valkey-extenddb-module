# hash-functions full

Started 2026-11-21T00:42:52Z, wall 300 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"everysec","valkey_appendonly":"yes","valkey_appendfsync":"everysec","valkey_version":"255.255.255","layout":"hash-functions"}

Uptime before:  00:42:52 up 5 days, 22:20,  0 users,  load average: 4.48, 5.36, 5.51
Uptime after:  00:47:52 up 5 days, 22:25,  0 users,  load average: 7.58, 5.95, 5.61

Storage per kv item (1 KB value): 1435 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| scan/full | 9.5 (< 10.09) | fixed | 2.38 | 2.37 | 357.89 | 422.91 | 422.91 |  |  | 342.39 | true |
| scan/full | 9.5 (< 10.09) | fixed | 4.75 | 4.73 | 587.78 | 656.38 | 666.11 |  |  | 404.3 | true |
| scan/full | 9.5 (< 10.09) | fixed | 7.13 | 7.1 | 642.56 | 708.61 | 715.26 |  |  | 468.92 | true |
| scan/full | 9.5 (< 10.09) | knee | 9.5 | 9.5 | 727.04 | 791.04 | 792.58 |  |  | 521.21 | true |
| scan/full | 9.5 (< 10.09) | knee | 19 | 11.95 | 24854.53 | 30294.02 | 31113.22 | timeout=141 |  | 600.54 | false |
| scan/full | 9.5 (< 10.09) | knee | 14.25 | 14.2 | 17973.25 | 22413.31 | 22855.68 | timeout=1 |  | 507.92 | false |
| scan/full | 9.5 (< 10.09) | knee | 11.88 | 11.9 | 7352.32 | 10993.66 | 11026.43 |  |  | 602.73 | false |
| scan/full | 9.5 (< 10.09) | knee | 10.69 | 10.7 | 2746.37 | 4481.02 | 4517.89 |  |  | 658.55 | false |
| scan/full | 9.5 (< 10.09) | knee | 10.09 | 10.1 | 1434.62 | 1811.46 | 1863.68 |  |  | 657.13 | false |
