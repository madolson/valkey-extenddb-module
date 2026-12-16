# rust-module full

Started 2026-11-21T00:24:13Z, wall 489 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"everysec","valkey_appendonly":"yes","valkey_appendfsync":"everysec","valkey_version":"255.255.255","layout":"rust-module"}

Uptime before:  00:24:13 up 5 days, 22:01,  0 users,  load average: 6.83, 6.22, 5.71
Uptime after:  00:32:22 up 5 days, 22:09,  0 users,  load average: 14.74, 9.01, 6.83

Storage per kv item (1 KB value): 1576 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| kv/getitem-1kb | 56000 (< 60000) | fixed | 4000 | 3999.83 | 1.35 | 2.22 | 2.68 |  |  | 0.23 | true |
| kv/getitem-1kb | 56000 (< 60000) | fixed | 8000 | 7999.93 | 1.47 | 2.48 | 2.71 |  |  | 0.19 | true |
| kv/getitem-1kb | 56000 (< 60000) | fixed | 12000 | 11999.97 | 1.65 | 2.8 | 3.04 |  |  | 0.16 | true |
| kv/getitem-1kb | 56000 (< 60000) | knee | 16000 | 15999.85 | 1.82 | 3.08 | 3.35 |  |  | 0.15 | true |
| kv/getitem-1kb | 56000 (< 60000) | knee | 32000 | 31997.85 | 1.75 | 3.68 | 4.69 |  |  | 0.14 | true |
| kv/getitem-1kb | 56000 (< 60000) | knee | 64000 | 56448 | 128.13 | 276.22 | 303.62 | lg_overload=150990 |  | 0.13 | false |
| kv/getitem-1kb | 56000 (< 60000) | knee | 48000 | 47999.85 | 1.91 | 3.63 | 9.41 |  |  | 0.14 | true |
| kv/getitem-1kb | 56000 (< 60000) | knee | 56000 | 55999.45 | 2.48 | 4.74 | 8.26 |  |  | 0.13 | true |
| kv/getitem-1kb | 56000 (< 60000) | knee | 60000 | 58354.6 | 7.09 | 210.3 | 243.71 | lg_overload=32400 transport=493 |  | 0.13 | false |
| query/pk-range | 3200 (< 3600) | fixed | 400 | 400 | 3.13 | 4.43 | 4.62 |  |  | 1.43 | true |
| query/pk-range | 3200 (< 3600) | fixed | 800 | 800 | 3.2 | 4.12 | 4.48 |  |  | 1.43 | true |
| query/pk-range | 3200 (< 3600) | fixed | 1200 | 1200 | 3.23 | 4.33 | 4.56 |  |  | 1.46 | true |
| query/pk-range | 3200 (< 3600) | knee | 1600 | 1599.95 | 3.39 | 4.42 | 4.81 |  |  | 1.48 | true |
| query/pk-range | 3200 (< 3600) | knee | 3200 | 3199.95 | 3.8 | 5.28 | 10.55 |  |  | 1.54 | true |
| query/pk-range | 3200 (< 3600) | knee | 6400 | 4125.9 | 1992.7 | 2525.18 | 2693.12 | lg_overload=45478 |  | 1.66 | false |
| query/pk-range | 3200 (< 3600) | knee | 4800 | 3991.75 | 2011.14 | 3008.51 | 3190.78 | lg_overload=16162 |  | 1.72 | false |
| query/pk-range | 3200 (< 3600) | knee | 4000 | 3812.95 | 1851.39 | 2912.26 | 3194.88 | lg_overload=3738 |  | 1.83 | false |
| query/pk-range | 3200 (< 3600) | knee | 3600 | 3388.95 | 954.37 | 2418.69 | 3008.51 | server_5xx=4219 |  | 2.11 | false |
