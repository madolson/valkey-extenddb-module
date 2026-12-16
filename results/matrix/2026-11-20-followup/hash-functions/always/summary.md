# hash-functions full

Started 2026-11-20T22:40:17Z, wall 656 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"always","valkey_appendonly":"yes","valkey_appendfsync":"always","valkey_version":"255.255.255","layout":"hash-functions"}

Uptime before:  22:40:17 up 5 days, 20:17,  0 users,  load average: 8.95, 5.91, 6.01
Uptime after:  22:51:13 up 5 days, 20:28,  0 users,  load average: 2.42, 3.60, 4.73

Storage per kv item (1 KB value): 1435 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| kv/putitem-1kb | 10500 (< 11375) | fixed | 1750 | 1749.97 | 5.95 | 9.52 | 16.99 |  |  | 0.24 | true |
| kv/putitem-1kb | 10500 (< 11375) | fixed | 3500 | 3499.97 | 6.39 | 10.01 | 17.06 |  |  | 0.22 | true |
| kv/putitem-1kb | 10500 (< 11375) | fixed | 5250 | 5249.67 | 6.84 | 11.06 | 18.67 |  |  | 0.21 | true |
| kv/putitem-1kb | 10500 (< 11375) | knee | 7000 | 6999.25 | 7.44 | 12.42 | 20.35 |  |  | 0.2 | true |
| kv/putitem-1kb | 10500 (< 11375) | knee | 14000 | 12492.15 | 575.49 | 2055.17 | 3659.78 | lg_overload=30131 timeout=3 transport=2 |  | 0.19 | false |
| kv/putitem-1kb | 10500 (< 11375) | knee | 10500 | 10499.35 | 8.74 | 80.83 | 132.86 |  |  | 0.2 | true |
| kv/putitem-1kb | 10500 (< 11375) | knee | 12250 | 12249.75 | 180.99 | 1188.86 | 2402.3 |  |  | 0.2 | false |
| kv/putitem-1kb | 10500 (< 11375) | knee | 11375 | 11374.65 | 9.57 | 234.24 | 409.6 |  |  | 0.2 | false |
| kv/updateitem-1kb | 8500 (< 9562.5) | fixed | 1062.5 | 1062.5 | 11.74 | 14.4 | 20.46 |  |  | 0.36 | true |
| kv/updateitem-1kb | 8500 (< 9562.5) | fixed | 2125 | 2124.97 | 12.22 | 15.62 | 23.86 |  |  | 0.31 | true |
| kv/updateitem-1kb | 8500 (< 9562.5) | fixed | 3187.5 | 3187.47 | 12.82 | 18.46 | 25.36 |  |  | 0.29 | true |
| kv/updateitem-1kb | 8500 (< 9562.5) | knee | 4250 | 4249.9 | 13.43 | 19.86 | 26.67 |  |  | 0.28 | true |
| kv/updateitem-1kb | 8500 (< 9562.5) | knee | 8500 | 8499.5 | 16.54 | 41.7 | 61.15 |  |  | 0.25 | true |
| kv/updateitem-1kb | 8500 (< 9562.5) | knee | 17000 | 11139.5 | 676.35 | 2217.98 | 3543.04 | lg_overload=117190 |  | 0.27 | false |
| kv/updateitem-1kb | 8500 (< 9562.5) | knee | 12750 | 11453.25 | 649.22 | 2162.69 | 3872.77 | lg_overload=25923 timeout=1 |  | 0.27 | false |
| kv/updateitem-1kb | 8500 (< 9562.5) | knee | 10625 | 10624.75 | 29.65 | 397.06 | 668.16 |  |  | 0.3 | false |
| kv/updateitem-1kb | 8500 (< 9562.5) | knee | 9562.5 | 9562 | 20.91 | 100.35 | 171.26 |  |  | 0.28 | false |
| txn/twi-hotset | 487.5 (< 525) | fixed | 300 | 300 | 5.24 | 6.92 | 14.95 |  |  | 1 | true |
| txn/twi-hotset | 487.5 (< 525) | fixed | 600 | 561.83 | 45.25 | 4988.93 | 5001.22 | timeout=1145 |  | 0.97 | false |
| txn/twi-hotset | 487.5 (< 525) | fixed | 900 | 591.4 | 138.5 | 5001.22 | 5005.31 | timeout=9257 transport=1 |  | 1.15 | false |
| txn/twi-hotset | 487.5 (< 525) | knee | 450 | 450 | 10.69 | 33.44 | 48.06 |  |  | 1.03 | true |
| txn/twi-hotset | 487.5 (< 525) | knee | 525 | 525 | 18.13 | 729.09 | 1380.35 |  |  | 1.01 | false |
| txn/twi-hotset | 487.5 (< 525) | knee | 487.5 | 487.5 | 12.7 | 44.29 | 75.71 |  |  | 1 | true |
