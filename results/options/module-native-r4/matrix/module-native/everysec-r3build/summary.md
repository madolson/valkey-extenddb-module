# module-native full

Started 2026-11-30T15:01:45Z, wall 238 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"everysec","valkey_appendonly":"yes","valkey_appendfsync":"everysec","valkey_version":"255.255.255","layout":"module-native"}

Uptime before:  15:01:45 up 15 days, 12:39,  0 users,  load average: 12.04, 8.82, 8.84
Uptime after:  15:05:43 up 15 days, 12:42,  0 users,  load average: 21.81, 13.34, 10.48

Storage per kv item (1 KB value): 1201 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| kv/getitem-1kb | 44000 (< 48000) | fixed | 4000 | 4000 | 1.55 | 30.82 | 54.5 |  |  | 0.2 | true |
| kv/getitem-1kb | 44000 (< 48000) | fixed | 8000 | 7999.53 | 1.49 | 2.63 | 3.79 |  |  | 0.18 | true |
| kv/getitem-1kb | 44000 (< 48000) | fixed | 12000 | 11999.27 | 1.81 | 50.85 | 159.23 |  |  | 0.16 | true |
| kv/getitem-1kb | 44000 (< 48000) | knee | 16000 | 15999.25 | 1.82 | 3.24 | 8.14 |  |  | 0.15 | true |
| kv/getitem-1kb | 44000 (< 48000) | knee | 32000 | 31998.6 | 1.76 | 6.45 | 10.94 |  |  | 0.14 | true |
| kv/getitem-1kb | 44000 (< 48000) | knee | 64000 | 51220.45 | 10.1 | 181.63 | 248.96 | lg_overload=23370 transport=232214 |  | 0.13 | false |
| kv/getitem-1kb | 44000 (< 48000) | knee | 48000 | 47480.4 | 2.16 | 191.87 | 278.78 | lg_overload=1982 transport=8382 |  | 0.14 | false |
| kv/getitem-1kb | 44000 (< 48000) | knee | 40000 | 39999.5 | 1.76 | 5.64 | 10.44 |  |  | 0.15 | true |
| kv/getitem-1kb | 44000 (< 48000) | knee | 44000 | 43998.5 | 1.89 | 5.86 | 10.97 |  |  | 0.15 | true |
