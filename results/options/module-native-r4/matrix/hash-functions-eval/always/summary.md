# hash-functions-eval full

Started 2026-11-30T14:37:01Z, wall 618 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"always","valkey_appendonly":"yes","valkey_appendfsync":"always","appendfsync_source":"valkey.conf (CONFIG renamed)","valkey_version":"255.255.255","layout":"hash-functions-eval","serverless_emulation":true}

Uptime before:  14:37:01 up 15 days, 12:14,  0 users,  load average: 10.36, 12.05, 11.80
Uptime after:  14:47:19 up 15 days, 12:24,  0 users,  load average: 5.12, 7.11, 9.34

Storage per kv item (1 KB value): 1435 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| gsi/query | 300 (< 100) | fixed | 100 | 100 | 5.57 | 128.77 | 183.68 |  |  | 1.5 | false |
| gsi/query | 300 (< 100) | fixed | 200 | 200 | 5.59 | 135.94 | 187.26 |  |  | 1.34 | false |
| gsi/query | 300 (< 100) | fixed | 300 | 300 | 10.68 | 20.96 | 37.79 |  |  | 1.23 | true |
| kv/putitem-1kb | 4812.5 (< 5250) | fixed | 1750 | 1750 | 6.46 | 33.22 | 72 |  |  | 0.27 | true |
| kv/putitem-1kb | 4812.5 (< 5250) | fixed | 3500 | 3499.93 | 6.89 | 75.78 | 113.47 |  |  | 0.23 | true |
| kv/putitem-1kb | 4812.5 (< 5250) | fixed | 5250 | 5249.9 | 7.37 | 107.58 | 178.69 |  |  | 0.21 | false |
| kv/putitem-1kb | 4812.5 (< 5250) | knee | 4375 | 4374.9 | 6.9 | 10.94 | 15.55 |  |  | 0.22 | true |
| kv/putitem-1kb | 4812.5 (< 5250) | knee | 4812.5 | 4812.35 | 7.33 | 27.26 | 71.74 |  |  | 0.22 | true |
| kv/updateitem-1kb | 3187.5 (< 2125) | fixed | 1062.5 | 1062.5 | 13.41 | 93.63 | 118.91 |  |  | 0.37 | true |
| kv/updateitem-1kb | 3187.5 (< 2125) | fixed | 2125 | 2124.97 | 13.42 | 113.54 | 156.54 |  |  | 0.33 | false |
| kv/updateitem-1kb | 3187.5 (< 2125) | fixed | 3187.5 | 3187.4 | 13.75 | 79.36 | 120 |  |  | 0.3 | true |
| txn/twi-hotset | 56.25 (< 60.94) | fixed | 300 | 300 | 5.92 | 461.82 | 830.98 |  |  | 1.02 | false |
| txn/twi-hotset | 56.25 (< 60.94) | fixed | 600 | 536.73 | 63.3 | 4997.12 | 5001.22 | timeout=1898 |  | 1.03 | false |
| txn/twi-hotset | 56.25 (< 60.94) | fixed | 900 | 559 | 265.73 | 5001.22 | 5005.31 | timeout=10108 transport=122 |  | 1.25 | false |
| txn/twi-hotset | 56.25 (< 60.94) | knee | 150 | 150 | 5.36 | 204.42 | 354.82 |  |  | 1.35 | false |
| txn/twi-hotset | 56.25 (< 60.94) | knee | 75 | 75 | 5.45 | 442.62 | 727.04 |  |  | 1.53 | false |
| txn/twi-hotset | 56.25 (< 60.94) | knee | 37.5 | 37.5 | 6.04 | 70.08 | 94.66 |  |  | 1.89 | true |
| txn/twi-hotset | 56.25 (< 60.94) | knee | 56.25 | 56.25 | 5.3 | 7.31 | 9.33 |  |  | 1.4 | true |
| txn/twi-hotset | 56.25 (< 60.94) | knee | 65.63 | 65.6 | 5.46 | 788.48 | 1315.84 |  |  | 1.41 | false |
| txn/twi-hotset | 56.25 (< 60.94) | knee | 60.94 | 60.95 | 5.74 | 432.38 | 658.94 |  |  | 1.48 | false |
