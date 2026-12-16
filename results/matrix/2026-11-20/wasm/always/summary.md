# wasm full

Started 2026-11-20T13:03:23Z, wall 358 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"always","valkey_appendonly":"yes","valkey_appendfsync":"always","valkey_version":"255.255.255","layout":"wasm","wasm_engine":"wasm"}

Uptime before:  13:03:23 up 5 days, 10:40,  0 users,  load average: 2.29, 2.67, 3.01
Uptime after:  13:09:21 up 5 days, 10:46,  0 users,  load average: 5.62, 4.32, 3.62

Storage per kv item (1 KB value): 1389 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| kv/putitem-1kb | 7000 (< 14000) | fixed | 1750 | 1749.97 | 5.71 | 9.66 | 20.98 |  |  | 0.22 | true |
| kv/putitem-1kb | 7000 (< 14000) | fixed | 3500 | 3499.93 | 5.99 | 9.1 | 16.2 |  |  | 0.2 | true |
| kv/putitem-1kb | 7000 (< 14000) | fixed | 5250 | 5249.9 | 6.24 | 9.89 | 16.37 |  |  | 0.19 | true |
| kv/putitem-1kb | 7000 (< 14000) | knee | 7000 | 6999.63 | 6.54 | 10.68 | 19.02 |  |  | 0.18 | true |
| kv/putitem-1kb | 7000 (< 14000) | knee | 14000 | 13999.1 | 8.22 | 134.91 | 144 |  |  | 0.16 | false |
| kv/updateitem-1kb | >= 8500 | fixed | 1062.5 | 1062.5 | 5.65 | 8.92 | 15.96 |  |  | 0.3 | true |
| kv/updateitem-1kb | >= 8500 | fixed | 2125 | 2124.97 | 5.98 | 8.47 | 14.83 |  |  | 0.27 | true |
| kv/updateitem-1kb | >= 8500 | fixed | 3187.5 | 3187.43 | 6.31 | 9.38 | 15.06 |  |  | 0.25 | true |
| kv/updateitem-1kb | >= 8500 | knee | 4250 | 4250 | 6.58 | 11.09 | 19.68 |  |  | 0.24 | true |
| kv/updateitem-1kb | >= 8500 | knee | 8500 | 8499.6 | 7.72 | 13.17 | 20.56 |  |  | 0.22 | true |
