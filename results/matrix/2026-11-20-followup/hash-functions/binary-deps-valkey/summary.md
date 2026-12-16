# hash-functions full

Started 2026-11-21T00:37:07Z, wall 301 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"everysec","valkey_appendonly":"yes","valkey_appendfsync":"everysec","valkey_version":"255.255.255","layout":"hash-functions"}

Uptime before:  00:37:07 up 5 days, 22:14,  0 users,  load average: 1.41, 4.40, 5.42
Uptime after:  00:42:08 up 5 days, 22:19,  0 users,  load average: 8.37, 6.06, 5.73

Storage per kv item (1 KB value): 1435 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| scan/full | 9.5 (< 10.09) | fixed | 2.38 | 2.37 | 356.1 | 420.35 | 420.35 |  |  | 343.52 | true |
| scan/full | 9.5 (< 10.09) | fixed | 4.75 | 4.73 | 589.31 | 655.87 | 656.38 |  |  | 410.85 | true |
| scan/full | 9.5 (< 10.09) | fixed | 7.13 | 7.1 | 642.56 | 714.24 | 721.92 |  |  | 468.45 | true |
| scan/full | 9.5 (< 10.09) | knee | 9.5 | 9.5 | 708.1 | 782.85 | 788.99 |  |  | 510.58 | true |
| scan/full | 9.5 (< 10.09) | knee | 19 | 12.6 | 26198.02 | 31539.2 | 31801.34 | timeout=128 |  | 569.8 | false |
| scan/full | 9.5 (< 10.09) | knee | 14.25 | 14.2 | 18022.4 | 22331.39 | 22626.3 | timeout=1 |  | 507.5 | false |
| scan/full | 9.5 (< 10.09) | knee | 11.88 | 11.9 | 7401.47 | 11010.05 | 11067.39 |  |  | 602.44 | false |
| scan/full | 9.5 (< 10.09) | knee | 10.69 | 10.7 | 2394.11 | 3952.64 | 3997.7 |  |  | 657.43 | false |
| scan/full | 9.5 (< 10.09) | knee | 10.09 | 10.1 | 1355.78 | 1758.21 | 1788.93 |  |  | 657.67 | false |
