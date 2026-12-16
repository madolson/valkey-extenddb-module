# pathhash full

Started 2026-11-20T12:26:59Z, wall 529 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"always","valkey_appendonly":"yes","valkey_appendfsync":"always","valkey_version":"255.255.255","layout":"pathhash"}

Uptime before:  12:26:59 up 5 days, 10:04,  0 users,  load average: 2.44, 3.26, 3.35
Uptime after:  12:35:48 up 5 days, 10:13,  0 users,  load average: 2.21, 2.89, 3.18

Storage per kv item (1 KB value): 1328 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| kv/putitem-1kb | 7000 (< 14000) | fixed | 1750 | 1749.9 | 5.96 | 9.02 | 13.97 |  |  | 0.25 | true |
| kv/putitem-1kb | 7000 (< 14000) | fixed | 3500 | 3499.83 | 6.5 | 9.7 | 19.09 |  |  | 0.22 | true |
| kv/putitem-1kb | 7000 (< 14000) | fixed | 5250 | 5249.77 | 7.16 | 13.17 | 21.2 |  |  | 0.21 | true |
| kv/putitem-1kb | 7000 (< 14000) | knee | 7000 | 6999.77 | 7.54 | 15.76 | 25.84 |  |  | 0.2 | true |
| kv/putitem-1kb | 7000 (< 14000) | knee | 14000 | 12251.87 | 655.36 | 800.77 | 817.15 | lg_overload=52442 |  | 0.19 | false |
| kv/updateitem-1kb | >= 8500 | fixed | 1062.5 | 1062.43 | 11.56 | 14.1 | 17.04 |  |  | 0.41 | true |
| kv/updateitem-1kb | >= 8500 | fixed | 2125 | 2124.97 | 11.92 | 14.66 | 25.6 |  |  | 0.32 | true |
| kv/updateitem-1kb | >= 8500 | fixed | 3187.5 | 3187.4 | 12.56 | 18 | 27.02 |  |  | 0.29 | true |
| kv/updateitem-1kb | >= 8500 | knee | 4250 | 4249.87 | 13.14 | 18.1 | 24.94 |  |  | 0.28 | true |
| kv/updateitem-1kb | >= 8500 | knee | 8500 | 8499.97 | 15.72 | 28.86 | 48.51 |  |  | 0.25 | true |
| txn/twi-hotset | 675 (< 750) | fixed | 300 | 300 | 5.33 | 9.8 | 28.91 |  |  | 0.98 | true |
| txn/twi-hotset | 675 (< 750) | fixed | 600 | 600 | 13.44 | 66.24 | 100.29 |  |  | 1.06 | true |
| txn/twi-hotset | 675 (< 750) | fixed | 900 | 900 | 26.22 | 140.54 | 215.17 |  |  | 1.14 | false |
| txn/twi-hotset | 675 (< 750) | knee | 750 | 750 | 15.12 | 101.76 | 160.64 |  |  | 1.11 | false |
| txn/twi-hotset | 675 (< 750) | knee | 675 | 675 | 13.98 | 79.74 | 117.5 |  |  | 1.08 | true |
