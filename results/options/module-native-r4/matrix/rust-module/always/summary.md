# rust-module full

Started 2026-11-30T14:47:28Z, wall 809 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"always","valkey_appendonly":"yes","valkey_appendfsync":"always","valkey_version":"255.255.255","layout":"rust-module"}

Uptime before:  14:47:28 up 15 days, 12:24,  0 users,  load average: 5.04, 7.02, 9.28
Uptime after:  15:00:57 up 15 days, 12:38,  0 users,  load average: 7.40, 7.72, 8.51

Storage per kv item (1 KB value): 1577 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| gsi/query | 300 (< 200) | fixed | 100 | 100 | 5.15 | 7.42 | 9.98 |  |  | 1.27 | true |
| gsi/query | 300 (< 200) | fixed | 200 | 200 | 5.27 | 704.51 | 853.5 |  |  | 1.14 | false |
| gsi/query | 300 (< 200) | fixed | 300 | 300 | 10.86 | 51.36 | 78.27 |  |  | 1.23 | true |
| kv/putitem-1kb | 13125 (< 14000) | fixed | 1750 | 1749.97 | 5.95 | 9.43 | 14.28 |  |  | 0.24 | true |
| kv/putitem-1kb | 13125 (< 14000) | fixed | 3500 | 3500 | 6.19 | 9.35 | 14.54 |  |  | 0.2 | true |
| kv/putitem-1kb | 13125 (< 14000) | fixed | 5250 | 5249.93 | 6.46 | 9.82 | 19.3 |  |  | 0.19 | true |
| kv/putitem-1kb | 13125 (< 14000) | knee | 7000 | 6999.6 | 7.3 | 13.59 | 20.08 |  |  | 0.18 | true |
| kv/putitem-1kb | 13125 (< 14000) | knee | 14000 | 13999.2 | 12.68 | 145.66 | 155.39 |  |  | 0.17 | false |
| kv/putitem-1kb | 13125 (< 14000) | knee | 10500 | 10499.6 | 7.7 | 14.48 | 23.23 |  |  | 0.17 | true |
| kv/putitem-1kb | 13125 (< 14000) | knee | 12250 | 12249.5 | 8.17 | 17.68 | 29.18 |  |  | 0.17 | true |
| kv/putitem-1kb | 13125 (< 14000) | knee | 13125 | 13125 | 9.1 | 34.11 | 45.44 |  |  | 0.17 | true |
| kv/updateitem-1kb | 11687.5 (< 12750) | fixed | 1062.5 | 1062.47 | 5.96 | 11.07 | 19.5 |  |  | 0.28 | true |
| kv/updateitem-1kb | 11687.5 (< 12750) | fixed | 2125 | 2125 | 6.03 | 44.54 | 88.64 |  |  | 0.25 | true |
| kv/updateitem-1kb | 11687.5 (< 12750) | fixed | 3187.5 | 3187.43 | 6.53 | 69.69 | 116.54 |  |  | 0.24 | true |
| kv/updateitem-1kb | 11687.5 (< 12750) | knee | 4250 | 4250 | 6.45 | 9.82 | 16.85 |  |  | 0.23 | true |
| kv/updateitem-1kb | 11687.5 (< 12750) | knee | 8500 | 8500 | 7.35 | 11.42 | 17.89 |  |  | 0.2 | true |
| kv/updateitem-1kb | 11687.5 (< 12750) | knee | 17000 | 14218.85 | 562.17 | 676.86 | 689.66 | lg_overload=55610 |  | 0.2 | false |
| kv/updateitem-1kb | 11687.5 (< 12750) | knee | 12750 | 12749.3 | 10.14 | 137.98 | 147.71 |  |  | 0.22 | false |
| kv/updateitem-1kb | 11687.5 (< 12750) | knee | 10625 | 10624.95 | 7.78 | 13.44 | 20.66 |  |  | 0.21 | true |
| kv/updateitem-1kb | 11687.5 (< 12750) | knee | 11687.5 | 11686.9 | 8.19 | 18.7 | 30.37 |  |  | 0.2 | true |
| txn/twi-hotset | 7200 (< 8400) | fixed | 300 | 300 | 4.5 | 7.27 | 10.05 |  |  | 0.76 | true |
| txn/twi-hotset | 7200 (< 8400) | fixed | 600 | 600 | 6 | 11.06 | 17.73 |  |  | 0.68 | true |
| txn/twi-hotset | 7200 (< 8400) | fixed | 900 | 900 | 6.48 | 12.12 | 17.34 |  |  | 0.65 | true |
| txn/twi-hotset | 7200 (< 8400) | knee | 1200 | 1200 | 6.67 | 13.43 | 31.65 |  |  | 0.63 | true |
| txn/twi-hotset | 7200 (< 8400) | knee | 2400 | 2399.9 | 7.17 | 12.82 | 19.28 |  |  | 0.57 | true |
| txn/twi-hotset | 7200 (< 8400) | knee | 4800 | 4799.85 | 8.56 | 15.74 | 26.62 |  |  | 0.5 | true |
| txn/twi-hotset | 7200 (< 8400) | knee | 9600 | 9599.85 | 181.89 | 598.53 | 606.21 |  |  | 0.46 | false |
| txn/twi-hotset | 7200 (< 8400) | knee | 7200 | 7199.9 | 10.06 | 21.98 | 31.89 |  |  | 0.53 | true |
| txn/twi-hotset | 7200 (< 8400) | knee | 8400 | 8399.65 | 12.63 | 326.65 | 335.62 |  |  | 0.51 | false |
