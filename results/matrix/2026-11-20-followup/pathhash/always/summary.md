# pathhash full

Started 2026-11-20T23:02:27Z, wall 647 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"always","valkey_appendonly":"yes","valkey_appendfsync":"always","valkey_version":"255.255.255","layout":"pathhash"}

Uptime before:  23:02:27 up 5 days, 20:39,  0 users,  load average: 1.99, 3.81, 4.48
Uptime after:  23:13:14 up 5 days, 20:50,  0 users,  load average: 3.45, 3.82, 4.19

Storage per kv item (1 KB value): 1328 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| kv/putitem-1kb | 10500 (< 11375) | fixed | 1750 | 1750 | 5.95 | 9.24 | 16.14 |  |  | 0.25 | true |
| kv/putitem-1kb | 10500 (< 11375) | fixed | 3500 | 3500 | 6.5 | 9.4 | 15.35 |  |  | 0.22 | true |
| kv/putitem-1kb | 10500 (< 11375) | fixed | 5250 | 5249.93 | 7.12 | 11.56 | 20.29 |  |  | 0.21 | true |
| kv/putitem-1kb | 10500 (< 11375) | knee | 7000 | 6999.8 | 7.51 | 12.28 | 21.89 |  |  | 0.2 | true |
| kv/putitem-1kb | 10500 (< 11375) | knee | 14000 | 12478.8 | 649.73 | 780.8 | 805.38 | lg_overload=30417 |  | 0.18 | false |
| kv/putitem-1kb | 10500 (< 11375) | knee | 10500 | 10499.5 | 9 | 55.49 | 58.43 |  |  | 0.21 | true |
| kv/putitem-1kb | 10500 (< 11375) | knee | 12250 | 12249.65 | 192.64 | 310.27 | 316.67 |  |  | 0.2 | false |
| kv/putitem-1kb | 10500 (< 11375) | knee | 11375 | 11374.85 | 10.18 | 173.18 | 182.78 |  |  | 0.2 | false |
| kv/updateitem-1kb | 10625 (< 11687.5) | fixed | 1062.5 | 1062.47 | 11.55 | 16.9 | 25.39 |  |  | 0.35 | true |
| kv/updateitem-1kb | 10625 (< 11687.5) | fixed | 2125 | 2124.87 | 11.9 | 17.49 | 29.84 |  |  | 0.3 | true |
| kv/updateitem-1kb | 10625 (< 11687.5) | fixed | 3187.5 | 3187.4 | 12.52 | 17.74 | 32.13 |  |  | 0.28 | true |
| kv/updateitem-1kb | 10625 (< 11687.5) | knee | 4250 | 4249.8 | 13.04 | 17.93 | 25.87 |  |  | 0.27 | true |
| kv/updateitem-1kb | 10625 (< 11687.5) | knee | 8500 | 8499.65 | 15.2 | 24.93 | 35.87 |  |  | 0.24 | true |
| kv/updateitem-1kb | 10625 (< 11687.5) | knee | 17000 | 12539.1 | 638.98 | 1037.31 | 1214.46 | lg_overload=89203 |  | 0.25 | false |
| kv/updateitem-1kb | 10625 (< 11687.5) | knee | 12750 | 12372.5 | 531.97 | 1012.74 | 1150.97 | lg_overload=7550 |  | 0.26 | false |
| kv/updateitem-1kb | 10625 (< 11687.5) | knee | 10625 | 10624.8 | 18.45 | 63.23 | 83.2 |  |  | 0.27 | true |
| kv/updateitem-1kb | 10625 (< 11687.5) | knee | 11687.5 | 11686.7 | 23.54 | 203.52 | 344.32 |  |  | 0.26 | false |
| txn/twi-hotset | 712.5 (< 750) | fixed | 300 | 300 | 5.48 | 9.47 | 22.13 |  |  | 1.07 | true |
| txn/twi-hotset | 712.5 (< 750) | fixed | 600 | 600 | 13.59 | 66.62 | 102.91 |  |  | 1.15 | true |
| txn/twi-hotset | 712.5 (< 750) | fixed | 900 | 900 | 25.57 | 128.38 | 186.88 |  |  | 1.19 | false |
| txn/twi-hotset | 712.5 (< 750) | knee | 750 | 749.95 | 15.45 | 104.13 | 160 |  |  | 1.17 | false |
| txn/twi-hotset | 712.5 (< 750) | knee | 675 | 675 | 14.01 | 80.45 | 122.62 |  |  | 1.13 | true |
| txn/twi-hotset | 712.5 (< 750) | knee | 712.5 | 712.5 | 14.36 | 87.68 | 128.7 |  |  | 1.13 | true |
