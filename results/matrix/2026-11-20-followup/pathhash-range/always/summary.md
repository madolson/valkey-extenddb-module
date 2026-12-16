# pathhash-range full

Started 2026-11-20T23:13:24Z, wall 647 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"always","valkey_appendonly":"yes","valkey_appendfsync":"always","valkey_version":"255.255.255","layout":"pathhash"}

Uptime before:  23:13:24 up 5 days, 20:50,  0 users,  load average: 3.06, 3.72, 4.15
Uptime after:  23:24:11 up 5 days, 21:01,  0 users,  load average: 2.34, 3.48, 3.86

Storage per kv item (1 KB value): 1328 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| kv/putitem-1kb | 10500 (< 11375) | fixed | 1750 | 1750 | 5.96 | 8.99 | 14.07 |  |  | 0.25 | true |
| kv/putitem-1kb | 10500 (< 11375) | fixed | 3500 | 3499.93 | 6.5 | 9.57 | 14.82 |  |  | 0.22 | true |
| kv/putitem-1kb | 10500 (< 11375) | fixed | 5250 | 5249.93 | 7.12 | 11.18 | 19.79 |  |  | 0.21 | true |
| kv/putitem-1kb | 10500 (< 11375) | knee | 7000 | 6999.4 | 7.49 | 12.15 | 22.67 |  |  | 0.2 | true |
| kv/putitem-1kb | 10500 (< 11375) | knee | 14000 | 12531.2 | 647.17 | 775.68 | 799.23 | lg_overload=29372 |  | 0.18 | false |
| kv/putitem-1kb | 10500 (< 11375) | knee | 10500 | 10499.9 | 8.97 | 52.03 | 57.86 |  |  | 0.21 | true |
| kv/putitem-1kb | 10500 (< 11375) | knee | 12250 | 12249.15 | 204.29 | 334.08 | 340.48 |  |  | 0.2 | false |
| kv/putitem-1kb | 10500 (< 11375) | knee | 11375 | 11374.45 | 10.26 | 156.93 | 166.53 |  |  | 0.2 | false |
| kv/updateitem-1kb | 10625 (< 11687.5) | fixed | 1062.5 | 1062.47 | 11.54 | 15.14 | 26.32 |  |  | 0.35 | true |
| kv/updateitem-1kb | 10625 (< 11687.5) | fixed | 2125 | 2125 | 11.97 | 16.26 | 22.06 |  |  | 0.3 | true |
| kv/updateitem-1kb | 10625 (< 11687.5) | fixed | 3187.5 | 3187.4 | 12.42 | 15.43 | 30 |  |  | 0.28 | true |
| kv/updateitem-1kb | 10625 (< 11687.5) | knee | 4250 | 4249.9 | 13.05 | 21.07 | 35.33 |  |  | 0.27 | true |
| kv/updateitem-1kb | 10625 (< 11687.5) | knee | 8500 | 8499.55 | 15.4 | 26.3 | 34.46 |  |  | 0.24 | true |
| kv/updateitem-1kb | 10625 (< 11687.5) | knee | 17000 | 12502.2 | 648.19 | 1024.51 | 1212.42 | lg_overload=89939 |  | 0.25 | false |
| kv/updateitem-1kb | 10625 (< 11687.5) | knee | 12750 | 12366.1 | 558.59 | 1000.96 | 1180.67 | lg_overload=7673 |  | 0.26 | false |
| kv/updateitem-1kb | 10625 (< 11687.5) | knee | 10625 | 10624.25 | 18.45 | 61.6 | 69.5 |  |  | 0.27 | true |
| kv/updateitem-1kb | 10625 (< 11687.5) | knee | 11687.5 | 11687.15 | 23.94 | 232.96 | 358.4 |  |  | 0.26 | false |
| txn/twi-hotset | 712.5 (< 750) | fixed | 300 | 300 | 5.49 | 8.81 | 15.44 |  |  | 1.08 | true |
| txn/twi-hotset | 712.5 (< 750) | fixed | 600 | 600 | 13.62 | 68.99 | 108.86 |  |  | 1.17 | true |
| txn/twi-hotset | 712.5 (< 750) | fixed | 900 | 900 | 26.24 | 138.5 | 206.72 |  |  | 1.22 | false |
| txn/twi-hotset | 712.5 (< 750) | knee | 750 | 750 | 15.51 | 106.05 | 165.12 |  |  | 1.18 | false |
| txn/twi-hotset | 712.5 (< 750) | knee | 675 | 675 | 14.02 | 80.32 | 121.47 |  |  | 1.13 | true |
| txn/twi-hotset | 712.5 (< 750) | knee | 712.5 | 712.5 | 14.38 | 93.25 | 148.22 |  |  | 1.14 | true |
