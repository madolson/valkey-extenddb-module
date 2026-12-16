# rust-module full

Started 2026-11-20T12:45:26Z, wall 522 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"always","valkey_appendonly":"yes","valkey_appendfsync":"always","valkey_version":"255.255.255","layout":"rust-module"}

Uptime before:  12:45:26 up 5 days, 10:22,  0 users,  load average: 3.45, 3.31, 3.24
Uptime after:  12:54:08 up 5 days, 10:31,  0 users,  load average: 2.55, 3.28, 3.33

Storage per kv item (1 KB value): 1576 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| kv/putitem-1kb | >= 14000 | fixed | 1750 | 1749.97 | 5.67 | 8.62 | 12.02 |  |  | 0.22 | true |
| kv/putitem-1kb | >= 14000 | fixed | 3500 | 3500 | 6.01 | 9.09 | 17.41 |  |  | 0.2 | true |
| kv/putitem-1kb | >= 14000 | fixed | 5250 | 5249.73 | 6.28 | 9.35 | 12.26 |  |  | 0.19 | true |
| kv/putitem-1kb | >= 14000 | knee | 7000 | 6999.83 | 6.56 | 10.62 | 19.23 |  |  | 0.18 | true |
| kv/putitem-1kb | >= 14000 | knee | 14000 | 13999.57 | 8.15 | 93.7 | 101.31 |  |  | 0.16 | true |
| kv/updateitem-1kb | >= 8500 | fixed | 1062.5 | 1062.47 | 5.47 | 7.83 | 10.18 |  |  | 0.27 | true |
| kv/updateitem-1kb | >= 8500 | fixed | 2125 | 2124.93 | 5.85 | 8.85 | 14.5 |  |  | 0.25 | true |
| kv/updateitem-1kb | >= 8500 | fixed | 3187.5 | 3187.5 | 6.05 | 9.17 | 14.64 |  |  | 0.23 | true |
| kv/updateitem-1kb | >= 8500 | knee | 4250 | 4249.97 | 6.24 | 10.23 | 21.02 |  |  | 0.23 | true |
| kv/updateitem-1kb | >= 8500 | knee | 8500 | 8499.93 | 7.24 | 11.45 | 18.29 |  |  | 0.2 | true |
| txn/twi-hotset | >= 2400 | fixed | 300 | 300 | 4.3 | 5.89 | 8.23 |  |  | 0.74 | true |
| txn/twi-hotset | >= 2400 | fixed | 600 | 600 | 5.62 | 8.22 | 12.73 |  |  | 0.66 | true |
| txn/twi-hotset | >= 2400 | fixed | 900 | 899.97 | 5.74 | 8.16 | 10.68 |  |  | 0.63 | true |
| txn/twi-hotset | >= 2400 | knee | 1200 | 1200 | 6.16 | 10.01 | 17.77 |  |  | 0.62 | true |
| txn/twi-hotset | >= 2400 | knee | 2400 | 2399.87 | 6.52 | 9.09 | 13.41 |  |  | 0.57 | true |
