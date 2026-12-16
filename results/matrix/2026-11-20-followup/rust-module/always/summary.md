# rust-module full

Started 2026-11-20T23:24:20Z, wall 730 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"always","valkey_appendonly":"yes","valkey_appendfsync":"always","valkey_version":"255.255.255","layout":"rust-module"}

Uptime before:  23:24:20 up 5 days, 21:01,  0 users,  load average: 2.28, 3.44, 3.84
Uptime after:  23:36:30 up 5 days, 21:13,  0 users,  load average: 8.70, 5.47, 4.64

Storage per kv item (1 KB value): 1577 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| kv/putitem-1kb | 14000 (< 15750) | fixed | 1750 | 1750 | 5.69 | 8.55 | 10.35 |  |  | 0.22 | true |
| kv/putitem-1kb | 14000 (< 15750) | fixed | 3500 | 3499.97 | 5.99 | 9.2 | 15.78 |  |  | 0.2 | true |
| kv/putitem-1kb | 14000 (< 15750) | fixed | 5250 | 5249.93 | 6.27 | 9.22 | 13.38 |  |  | 0.19 | true |
| kv/putitem-1kb | 14000 (< 15750) | knee | 7000 | 6999.6 | 6.59 | 10.36 | 16.58 |  |  | 0.18 | true |
| kv/putitem-1kb | 14000 (< 15750) | knee | 14000 | 14000 | 7.98 | 95.68 | 100.22 |  |  | 0.16 | true |
| kv/putitem-1kb | 14000 (< 15750) | knee | 28000 | 16061.75 | 497.66 | 612.35 | 621.57 | lg_overload=238728 |  | 0.16 | false |
| kv/putitem-1kb | 14000 (< 15750) | knee | 21000 | 15999.4 | 498.18 | 616.96 | 628.74 | lg_overload=99998 |  | 0.17 | false |
| kv/putitem-1kb | 14000 (< 15750) | knee | 17500 | 16166.55 | 496.9 | 602.11 | 612.86 | lg_overload=26669 |  | 0.16 | false |
| kv/putitem-1kb | 14000 (< 15750) | knee | 15750 | 15748.9 | 79.61 | 251.9 | 256.9 |  |  | 0.17 | false |
| kv/updateitem-1kb | 12750 (< 13812.5) | fixed | 1062.5 | 1062.47 | 5.48 | 7.98 | 15.25 |  |  | 0.3 | true |
| kv/updateitem-1kb | 12750 (< 13812.5) | fixed | 2125 | 2125 | 5.84 | 9.6 | 18.19 |  |  | 0.26 | true |
| kv/updateitem-1kb | 12750 (< 13812.5) | fixed | 3187.5 | 3187.43 | 6.02 | 8.82 | 14.74 |  |  | 0.24 | true |
| kv/updateitem-1kb | 12750 (< 13812.5) | knee | 4250 | 4249.9 | 6.19 | 9.02 | 18.45 |  |  | 0.23 | true |
| kv/updateitem-1kb | 12750 (< 13812.5) | knee | 8500 | 8499.75 | 7.26 | 11.76 | 18.19 |  |  | 0.21 | true |
| kv/updateitem-1kb | 12750 (< 13812.5) | knee | 17000 | 14762.75 | 546.3 | 667.14 | 674.82 | lg_overload=44725 |  | 0.2 | false |
| kv/updateitem-1kb | 12750 (< 13812.5) | knee | 12750 | 12749.75 | 8.41 | 95.1 | 110.02 |  |  | 0.21 | true |
| kv/updateitem-1kb | 12750 (< 13812.5) | knee | 14875 | 14874.6 | 302.08 | 491.78 | 493.31 |  |  | 0.2 | false |
| kv/updateitem-1kb | 12750 (< 13812.5) | knee | 13812.5 | 13811.8 | 10.42 | 198.53 | 204.54 |  |  | 0.22 | false |
| txn/twi-hotset | 8400 (< 9600) | fixed | 300 | 300 | 4.31 | 5.84 | 9.95 |  |  | 0.77 | true |
| txn/twi-hotset | 8400 (< 9600) | fixed | 600 | 600 | 5.68 | 8.27 | 11.71 |  |  | 0.7 | true |
| txn/twi-hotset | 8400 (< 9600) | fixed | 900 | 899.97 | 5.86 | 9.53 | 17.18 |  |  | 0.65 | true |
| txn/twi-hotset | 8400 (< 9600) | knee | 1200 | 1200 | 6.1 | 9.29 | 27.23 |  |  | 0.63 | true |
| txn/twi-hotset | 8400 (< 9600) | knee | 2400 | 2399.85 | 6.54 | 9.21 | 12.77 |  |  | 0.59 | true |
| txn/twi-hotset | 8400 (< 9600) | knee | 4800 | 4799.55 | 7.87 | 12.2 | 21.57 |  |  | 0.51 | true |
| txn/twi-hotset | 8400 (< 9600) | knee | 9600 | 9599.7 | 14.74 | 210.05 | 219.14 |  |  | 0.48 | false |
| txn/twi-hotset | 8400 (< 9600) | knee | 7200 | 7199.7 | 9.65 | 20.85 | 29.92 |  |  | 0.51 | true |
| txn/twi-hotset | 8400 (< 9600) | knee | 8400 | 8399.65 | 10.85 | 90.62 | 101.38 |  |  | 0.49 | true |
