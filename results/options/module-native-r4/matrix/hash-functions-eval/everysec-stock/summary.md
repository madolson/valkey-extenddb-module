# hash-functions-eval full

Started 2026-11-30T15:17:15Z, wall 336 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"everysec","valkey_appendonly":"yes","valkey_appendfsync":"everysec","appendfsync_source":"valkey.conf (CONFIG renamed)","valkey_version":"255.255.255","layout":"hash-functions-eval","serverless_emulation":true}

Uptime before:  15:17:15 up 15 days, 12:54,  0 users,  load average: 9.96, 13.27, 11.96
Uptime after:  15:22:51 up 15 days, 13:00,  0 users,  load average: 21.07, 15.99, 13.38

Storage per kv item (1 KB value): 1435 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| kv/mixed-rw | 15000 (< 16000) | fixed | 4000 | 3999.87 | 1.39 | 2.59 | 5.37 |  |  | 0.21 | true |
| kv/mixed-rw | 15000 (< 16000) | fixed | 8000 | 7999.67 | 1.58 | 2.81 | 5.16 |  |  | 0.19 | true |
| kv/mixed-rw | 15000 (< 16000) | fixed | 12000 | 11999.43 | 1.85 | 24.93 | 96 |  |  | 0.17 | true |
| kv/mixed-rw | 15000 (< 16000) | knee | 16000 | 14917.9 | 1.83 | 1586.18 | 1675.26 | lg_overload=18472 server_5xx=3154 |  | 0.17 | false |
| kv/mixed-rw | 15000 (< 16000) | knee | 14000 | 13999.9 | 1.79 | 15.2 | 55.9 |  |  | 0.17 | true |
| kv/mixed-rw | 15000 (< 16000) | knee | 15000 | 14999.95 | 1.78 | 9.64 | 93.31 |  |  | 0.17 | true |
| txn/twi-hotset | 750 (< 787.5) | fixed | 300 | 300 | 1.81 | 22.69 | 52.9 |  |  | 0.98 | true |
| txn/twi-hotset | 750 (< 787.5) | fixed | 600 | 600 | 1.83 | 15.22 | 32.14 |  |  | 0.86 | true |
| txn/twi-hotset | 750 (< 787.5) | fixed | 900 | 900 | 2.09 | 376.83 | 495.62 |  |  | 0.85 | false |
| txn/twi-hotset | 750 (< 787.5) | knee | 750 | 750 | 1.88 | 20.21 | 52.99 |  |  | 0.94 | true |
| txn/twi-hotset | 750 (< 787.5) | knee | 825 | 825 | 2.65 | 388.35 | 704 |  |  | 1.13 | false |
| txn/twi-hotset | 750 (< 787.5) | knee | 787.5 | 787.5 | 2.12 | 770.56 | 1666.05 |  |  | 1.01 | false |
