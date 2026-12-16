# wasm full

Started 2026-11-20T12:04:17Z, wall 809 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"everysec","valkey_appendonly":"yes","valkey_appendfsync":"everysec","valkey_version":"255.255.255","layout":"wasm","wasm_engine":"wasm"}

Uptime before:  12:04:17 up 5 days,  9:41,  0 users,  load average: 1.84, 2.31, 2.97
Uptime after:  12:17:46 up 5 days,  9:55,  0 users,  load average: 6.72, 4.25, 3.53

Storage per kv item (1 KB value): 1389 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | >= 12000 | fixed | 1500 | 1500 | 1.25 | 2.67 | 3.02 |  | ccf=33982 | 0.23 | true |
| cond/put-contention | >= 12000 | fixed | 3000 | 2999.97 | 1.31 | 2.33 | 3.19 |  | ccf=67865 | 0.22 | true |
| cond/put-contention | >= 12000 | fixed | 4500 | 4499.9 | 1.41 | 2.33 | 2.56 |  | ccf=101829 | 0.22 | true |
| cond/put-contention | >= 12000 | knee | 6000 | 5999.7 | 1.46 | 2.48 | 2.72 |  | ccf=135718 | 0.21 | true |
| cond/put-contention | >= 12000 | knee | 12000 | 11999.9 | 1.78 | 3.16 | 3.41 |  | ccf=271453 | 0.18 | true |
| kv/getitem-1kb | >= 32000 | fixed | 4000 | 3999.83 | 1.31 | 2.21 | 2.89 |  |  | 0.2 | true |
| kv/getitem-1kb | >= 32000 | fixed | 8000 | 7999.67 | 1.45 | 2.42 | 2.6 |  |  | 0.18 | true |
| kv/getitem-1kb | >= 32000 | fixed | 12000 | 11999.77 | 1.57 | 2.72 | 2.88 |  |  | 0.16 | true |
| kv/getitem-1kb | >= 32000 | knee | 16000 | 15999.73 | 1.85 | 3.01 | 3.24 |  |  | 0.14 | true |
| kv/getitem-1kb | >= 32000 | knee | 32000 | 31999 | 1.75 | 3.9 | 13.55 |  |  | 0.14 | true |
| kv/mixed-rw | >= 32000 | fixed | 4000 | 3999.9 | 1.31 | 2.28 | 2.95 |  |  | 0.21 | true |
| kv/mixed-rw | >= 32000 | fixed | 8000 | 7999.6 | 1.45 | 2.5 | 2.68 |  |  | 0.19 | true |
| kv/mixed-rw | >= 32000 | fixed | 12000 | 11999.4 | 1.78 | 2.94 | 4.05 |  |  | 0.16 | true |
| kv/mixed-rw | >= 32000 | knee | 16000 | 15999.97 | 1.78 | 3.24 | 27.31 |  |  | 0.16 | true |
| kv/mixed-rw | >= 32000 | knee | 32000 | 31999.9 | 1.74 | 4.09 | 9.18 |  |  | 0.15 | true |
| kv/putitem-1kb | >= 14000 | fixed | 1750 | 1749.93 | 1.18 | 2.4 | 2.95 |  |  | 0.22 | true |
| kv/putitem-1kb | >= 14000 | fixed | 3500 | 3499.93 | 1.3 | 2.2 | 3.12 |  |  | 0.22 | true |
| kv/putitem-1kb | >= 14000 | fixed | 5250 | 5249.73 | 1.43 | 2.4 | 9.37 |  |  | 0.21 | true |
| kv/putitem-1kb | >= 14000 | knee | 7000 | 6999.67 | 1.45 | 2.51 | 3.41 |  |  | 0.2 | true |
| kv/putitem-1kb | >= 14000 | knee | 14000 | 13999.1 | 1.73 | 3.3 | 12.29 |  |  | 0.18 | true |
| kv/updateitem-1kb | >= 8500 | fixed | 1062.5 | 1062.47 | 1.26 | 2.79 | 3.03 |  |  | 0.29 | true |
| kv/updateitem-1kb | >= 8500 | fixed | 2125 | 2125 | 1.31 | 2.16 | 2.76 |  |  | 0.27 | true |
| kv/updateitem-1kb | >= 8500 | fixed | 3187.5 | 3187.43 | 1.39 | 2.33 | 2.53 |  |  | 0.27 | true |
| kv/updateitem-1kb | >= 8500 | knee | 4250 | 4250 | 1.45 | 2.59 | 7.4 |  |  | 0.27 | true |
| kv/updateitem-1kb | >= 8500 | knee | 8500 | 8499.83 | 1.7 | 3.28 | 11.68 |  |  | 0.24 | true |
