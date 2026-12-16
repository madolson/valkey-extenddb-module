# hash-functions-eval full

Started 2026-11-21T00:15:18Z, wall 257 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"everysec","valkey_appendonly":"yes","valkey_appendfsync":"everysec","appendfsync_source":"valkey.conf (CONFIG renamed)","valkey_version":"255.255.255","layout":"hash-functions-eval","serverless_emulation":true}

Uptime before:  00:15:18 up 5 days, 21:52,  0 users,  load average: 5.23, 4.89, 5.25
Uptime after:  00:19:35 up 5 days, 21:56,  0 users,  load average: 9.61, 6.60, 5.75

Storage per kv item (1 KB value): 1435 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| query/pk-range | 1600 (< 1700) | fixed | 400 | 400 | 4.24 | 5.59 | 6 |  |  | 2.4 | true |
| query/pk-range | 1600 (< 1700) | fixed | 800 | 800 | 4.82 | 6.5 | 7.17 |  |  | 2.59 | true |
| query/pk-range | 1600 (< 1700) | fixed | 1200 | 1200 | 4.82 | 6.44 | 6.98 |  |  | 2.66 | true |
| query/pk-range | 1600 (< 1700) | knee | 1600 | 1600 | 5.02 | 6.71 | 7.52 |  |  | 2.75 | true |
| query/pk-range | 1600 (< 1700) | knee | 3200 | 2210.65 | 3835.9 | 5062.66 | 5419.01 | lg_overload=19785 |  | 3.39 | false |
| query/pk-range | 1600 (< 1700) | knee | 2400 | 2193.3 | 3651.58 | 4476.93 | 4612.1 | lg_overload=4134 |  | 3.41 | false |
| query/pk-range | 1600 (< 1700) | knee | 2000 | 2000 | 1205.25 | 2162.69 | 2392.06 |  |  | 3.73 | false |
| query/pk-range | 1600 (< 1700) | knee | 1800 | 1800 | 673.79 | 1105.92 | 1260.54 |  |  | 4.13 | false |
| query/pk-range | 1600 (< 1700) | knee | 1700 | 1700 | 599.04 | 974.34 | 1114.11 |  |  | 4.38 | false |
