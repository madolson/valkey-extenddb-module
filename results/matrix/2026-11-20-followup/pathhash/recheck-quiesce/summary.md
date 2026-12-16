# pathhash full

Started 2026-11-21T00:19:44Z, wall 260 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"everysec","valkey_appendonly":"yes","valkey_appendfsync":"everysec","valkey_version":"255.255.255","layout":"pathhash"}

Uptime before:  00:19:44 up 5 days, 21:56,  0 users,  load average: 8.84, 6.49, 5.72
Uptime after:  00:24:03 up 5 days, 22:01,  0 users,  load average: 7.99, 6.41, 5.76

Storage per kv item (1 KB value): 1327 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| query/pk-range | 1600 (< 1700) | fixed | 400 | 400 | 4.31 | 5.6 | 5.94 |  |  | 2.46 | true |
| query/pk-range | 1600 (< 1700) | fixed | 800 | 800 | 5.24 | 6.95 | 7.54 |  |  | 2.67 | true |
| query/pk-range | 1600 (< 1700) | fixed | 1200 | 1200 | 5.32 | 7.12 | 7.88 |  |  | 2.78 | true |
| query/pk-range | 1600 (< 1700) | knee | 1600 | 1600 | 6.28 | 8.72 | 9.94 |  |  | 2.9 | true |
| query/pk-range | 1600 (< 1700) | knee | 3200 | 1849.25 | 4681.73 | 4857.85 | 4915.2 | lg_overload=27015 |  | 3.56 | false |
| query/pk-range | 1600 (< 1700) | knee | 2400 | 1938.8 | 4370.43 | 5427.2 | 5599.23 | lg_overload=9221 |  | 3.45 | false |
| query/pk-range | 1600 (< 1700) | knee | 2000 | 1944.25 | 3190.78 | 5271.55 | 5472.26 | lg_overload=1115 |  | 3.43 | false |
| query/pk-range | 1600 (< 1700) | knee | 1800 | 1800 | 1067.01 | 2875.39 | 3344.38 |  |  | 3.81 | false |
| query/pk-range | 1600 (< 1700) | knee | 1700 | 1699.95 | 695.3 | 1123.33 | 1244.16 |  |  | 4.4 | false |
