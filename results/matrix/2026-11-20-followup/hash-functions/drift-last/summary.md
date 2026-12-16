# hash-functions full

Started 2026-11-20T23:36:41Z, wall 871 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"everysec","valkey_appendonly":"yes","valkey_appendfsync":"everysec","valkey_version":"255.255.255","layout":"hash-functions"}

Uptime before:  23:36:41 up 5 days, 21:13,  0 users,  load average: 7.36, 5.29, 4.59
Uptime after:  23:51:12 up 5 days, 21:28,  0 users,  load average: 5.53, 5.23, 5.04

Storage per kv item (1 KB value): 1436 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| kv/getitem-1kb | 15000 (< 16000) | fixed | 4000 | 3999.83 | 1.32 | 2.22 | 2.96 |  |  | 0.21 | true |
| kv/getitem-1kb | 15000 (< 16000) | fixed | 8000 | 7999.97 | 1.45 | 2.47 | 8.56 |  |  | 0.18 | true |
| kv/getitem-1kb | 15000 (< 16000) | fixed | 12000 | 11999.5 | 1.66 | 2.81 | 2.98 |  |  | 0.16 | true |
| kv/getitem-1kb | 15000 (< 16000) | knee | 16000 | 15957.55 | 1.83 | 173.44 | 332.03 | transport=845 |  | 0.16 | false |
| kv/getitem-1kb | 15000 (< 16000) | knee | 14000 | 13998.6 | 1.85 | 2.97 | 3.15 |  |  | 0.16 | true |
| kv/getitem-1kb | 15000 (< 16000) | knee | 15000 | 14999.05 | 1.83 | 3.03 | 3.27 |  |  | 0.15 | true |
| kv/putitem-1kb | 35000 (< 42000) | fixed | 1750 | 1749.97 | 1.25 | 2.64 | 3.1 |  |  | 0.24 | true |
| kv/putitem-1kb | 35000 (< 42000) | fixed | 3500 | 3499.83 | 1.35 | 2.27 | 5.52 |  |  | 0.23 | true |
| kv/putitem-1kb | 35000 (< 42000) | fixed | 5250 | 5249.9 | 1.52 | 2.68 | 10.24 |  |  | 0.23 | true |
| kv/putitem-1kb | 35000 (< 42000) | knee | 7000 | 6999.6 | 1.85 | 2.94 | 12.82 |  |  | 0.22 | true |
| kv/putitem-1kb | 35000 (< 42000) | knee | 14000 | 13999.6 | 1.69 | 3.6 | 15.3 |  |  | 0.2 | true |
| kv/putitem-1kb | 35000 (< 42000) | knee | 28000 | 27999.95 | 1.78 | 14.92 | 22.1 |  |  | 0.18 | true |
| kv/putitem-1kb | 35000 (< 42000) | knee | 56000 | 41053.7 | 185.6 | 500.99 | 902.14 | lg_overload=298900 |  | 0.17 | false |
| kv/putitem-1kb | 35000 (< 42000) | knee | 42000 | 39069 | 199.04 | 504.83 | 1217.54 | lg_overload=58609 |  | 0.18 | false |
| kv/putitem-1kb | 35000 (< 42000) | knee | 35000 | 34999.1 | 2.01 | 25.68 | 45.31 |  |  | 0.18 | true |
| query/pk-range | 1600 (< 1700) | fixed | 400 | 400 | 5.18 | 6.52 | 7.05 |  |  | 2.71 | true |
| query/pk-range | 1600 (< 1700) | fixed | 800 | 800 | 5.1 | 6.83 | 7.43 |  |  | 2.83 | true |
| query/pk-range | 1600 (< 1700) | fixed | 1200 | 1199.97 | 5.08 | 6.8 | 7.79 |  |  | 2.89 | true |
| query/pk-range | 1600 (< 1700) | knee | 1600 | 1600 | 5.54 | 7.66 | 8.91 |  |  | 3.01 | true |
| query/pk-range | 1600 (< 1700) | knee | 3200 | 2141.15 | 3880.96 | 5734.4 | 6348.8 | lg_overload=21177 |  | 3.49 | false |
| query/pk-range | 1600 (< 1700) | knee | 2400 | 2129.1 | 3811.33 | 4849.66 | 5079.04 | lg_overload=5417 |  | 3.52 | false |
| query/pk-range | 1600 (< 1700) | knee | 2000 | 2000 | 1462.27 | 3235.84 | 3809.28 |  |  | 3.74 | false |
| query/pk-range | 1600 (< 1700) | knee | 1800 | 1799.95 | 854.02 | 1349.63 | 1607.68 |  |  | 4.14 | false |
| query/pk-range | 1600 (< 1700) | knee | 1700 | 1700 | 692.22 | 1276.93 | 1454.08 |  |  | 4.38 | false |
| txn/twi-hotset | 4800 (< 6000) | fixed | 300 | 300 | 1.85 | 3.19 | 3.33 |  |  | 1.08 | true |
| txn/twi-hotset | 4800 (< 6000) | fixed | 600 | 599.97 | 1.78 | 3.27 | 3.5 |  |  | 1.05 | true |
| txn/twi-hotset | 4800 (< 6000) | fixed | 900 | 900 | 1.6 | 2.97 | 3.66 |  |  | 1 | true |
| txn/twi-hotset | 4800 (< 6000) | knee | 1200 | 1199.95 | 1.63 | 3.33 | 3.66 |  |  | 0.96 | true |
| txn/twi-hotset | 4800 (< 6000) | knee | 2400 | 2399.9 | 1.63 | 3 | 8.98 |  |  | 0.9 | true |
| txn/twi-hotset | 4800 (< 6000) | knee | 4800 | 4800 | 2.3 | 23.38 | 146.56 |  |  | 0.84 | true |
| txn/twi-hotset | 4800 (< 6000) | knee | 9600 | 5624.3 | 832 | 4894.72 | 4993.02 | lg_overload=64808 timeout=7267 transport=7439 |  | 0.8 | false |
| txn/twi-hotset | 4800 (< 6000) | knee | 7200 | 5859.15 | 778.24 | 4935.68 | 4997.12 | lg_overload=12170 timeout=7044 transport=7602 |  | 0.77 | false |
| txn/twi-hotset | 4800 (< 6000) | knee | 6000 | 5955.15 | 4.54 | 4988.93 | 5001.22 | timeout=849 transport=43 |  | 0.76 | false |
