# hash-functions-eval full

Started 2026-11-20T22:51:22Z, wall 656 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"always","valkey_appendonly":"yes","valkey_appendfsync":"always","appendfsync_source":"valkey.conf (CONFIG renamed)","valkey_version":"255.255.255","layout":"hash-functions-eval","serverless_emulation":true}

Uptime before:  22:51:22 up 5 days, 20:28,  0 users,  load average: 2.21, 3.51, 4.69
Uptime after:  23:02:18 up 5 days, 20:39,  0 users,  load average: 2.35, 3.94, 4.53

Storage per kv item (1 KB value): 1434 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| kv/putitem-1kb | 9625 (< 10500) | fixed | 1750 | 1750 | 5.97 | 9.27 | 19.07 |  |  | 0.24 | true |
| kv/putitem-1kb | 9625 (< 10500) | fixed | 3500 | 3500 | 6.4 | 9.5 | 14.77 |  |  | 0.22 | true |
| kv/putitem-1kb | 9625 (< 10500) | fixed | 5250 | 5249.67 | 6.92 | 11.3 | 17.66 |  |  | 0.21 | true |
| kv/putitem-1kb | 9625 (< 10500) | knee | 7000 | 6999.7 | 7.46 | 13.38 | 20.69 |  |  | 0.2 | true |
| kv/putitem-1kb | 9625 (< 10500) | knee | 14000 | 11914.85 | 622.08 | 2185.22 | 3782.66 | lg_overload=41682 timeout=4 transport=2 |  | 0.19 | false |
| kv/putitem-1kb | 9625 (< 10500) | knee | 10500 | 10499.95 | 9.04 | 199.3 | 347.9 |  |  | 0.2 | false |
| kv/putitem-1kb | 9625 (< 10500) | knee | 8750 | 8749.95 | 7.96 | 22.85 | 34.34 |  |  | 0.2 | true |
| kv/putitem-1kb | 9625 (< 10500) | knee | 9625 | 9624.1 | 8.24 | 46.91 | 76.99 |  |  | 0.19 | true |
| kv/updateitem-1kb | 8500 (< 9562.5) | fixed | 1062.5 | 1062.47 | 11.78 | 15.54 | 26.56 |  |  | 0.35 | true |
| kv/updateitem-1kb | 8500 (< 9562.5) | fixed | 2125 | 2124.97 | 12.27 | 15.58 | 23.47 |  |  | 0.3 | true |
| kv/updateitem-1kb | 8500 (< 9562.5) | fixed | 3187.5 | 3187.47 | 12.93 | 20.64 | 37.5 |  |  | 0.28 | true |
| kv/updateitem-1kb | 8500 (< 9562.5) | knee | 4250 | 4249.6 | 13.51 | 22.67 | 39.1 |  |  | 0.27 | true |
| kv/updateitem-1kb | 8500 (< 9562.5) | knee | 8500 | 8499.8 | 16.8 | 39.81 | 58.88 |  |  | 0.25 | true |
| kv/updateitem-1kb | 8500 (< 9562.5) | knee | 17000 | 10809.4 | 694.78 | 2433.02 | 3915.78 | lg_overload=123773 timeout=10 transport=7 |  | 0.27 | false |
| kv/updateitem-1kb | 8500 (< 9562.5) | knee | 12750 | 11027.35 | 675.84 | 2267.14 | 3915.78 | lg_overload=34418 timeout=13 transport=11 |  | 0.27 | false |
| kv/updateitem-1kb | 8500 (< 9562.5) | knee | 10625 | 10624.85 | 122.43 | 653.31 | 1137.66 |  |  | 0.29 | false |
| kv/updateitem-1kb | 8500 (< 9562.5) | knee | 9562.5 | 9562 | 21.66 | 160.38 | 271.87 |  |  | 0.28 | false |
| txn/twi-hotset | 525 (< 562.5) | fixed | 300 | 300 | 5.27 | 9.74 | 20.03 |  |  | 1.02 | true |
| txn/twi-hotset | 525 (< 562.5) | fixed | 600 | 575.5 | 49.5 | 4984.83 | 5001.22 | timeout=735 |  | 0.97 | false |
| txn/twi-hotset | 525 (< 562.5) | fixed | 900 | 599.43 | 141.95 | 5001.22 | 5005.31 | timeout=9017 |  | 1.15 | false |
| txn/twi-hotset | 525 (< 562.5) | knee | 450 | 450 | 11.06 | 32.8 | 44.86 |  |  | 1.05 | true |
| txn/twi-hotset | 525 (< 562.5) | knee | 525 | 525 | 15.55 | 65.66 | 115.71 |  |  | 1.01 | true |
| txn/twi-hotset | 525 (< 562.5) | knee | 562.5 | 562.2 | 32.32 | 3999.74 | 4943.87 | timeout=6 |  | 0.99 | false |
