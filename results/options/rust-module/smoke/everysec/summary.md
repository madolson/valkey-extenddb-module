# rust-module smoke

Started 2026-11-20T06:09:56Z, wall 226 s, server CPUs 12-15, loadgen CPUs 16-19,28-31.
Durability: {"requested":"everysec","valkey_appendonly":"yes","valkey_appendfsync":"everysec","valkey_version":"255.255.255","layout":"rust-module"}

Uptime before:  06:09:56 up 5 days,  3:47,  0 users,  load average: 17.11, 17.15, 14.06
Uptime after:  06:13:42 up 5 days,  3:50,  0 users,  load average: 10.61, 13.94, 13.43

Storage per kv item (1 KB value): 1581 bytes (10000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | >= 6000 | fixed | 1500 | 1499.8 | 1.68 | 7.34 | 12.67 |  | ccf=11358 | 0.26 | true |
| cond/put-contention | >= 6000 | knee | 6000 | 5999.1 | 1.9 | 4.36 | 8.31 |  | ccf=45238 | 0.19 | true |
| gsi/query | >= 400 | fixed | 100 | 100 | 2.71 | 8.51 | 11.81 |  |  | 1.55 | true |
| gsi/query | >= 400 | knee | 400 | 400 | 2.09 | 4.32 | 10.82 |  |  | 1.14 | true |
| kv/getitem-1kb | >= 16000 | fixed | 4000 | 3999.5 | 1.46 | 2.68 | 3.29 |  |  | 0.19 | true |
| kv/getitem-1kb | >= 16000 | knee | 16000 | 15998.6 | 1.98 | 9.06 | 13.26 |  |  | 0.14 | true |
| kv/mixed-rw | >= 16000 | fixed | 4000 | 3999.8 | 1.7 | 4.24 | 12.21 |  |  | 0.2 | true |
| kv/mixed-rw | >= 16000 | knee | 16000 | 15999.2 | 2.4 | 14.12 | 20.93 |  |  | 0.15 | true |
| kv/putitem-1kb | >= 7000 | fixed | 1750 | 1749.8 | 1.4 | 3.12 | 6.37 |  |  | 0.24 | true |
| kv/putitem-1kb | >= 7000 | knee | 7000 | 6999.4 | 2.09 | 7.66 | 15.82 |  |  | 0.18 | true |
| kv/updateitem-1kb | >= 4250 | fixed | 1062.5 | 1062.5 | 1.31 | 2.92 | 5.11 |  |  | 0.27 | true |
| kv/updateitem-1kb | >= 4250 | knee | 4250 | 4249.8 | 1.9 | 4.21 | 14.14 |  |  | 0.23 | true |
| query/pk-range | >= 1600 | fixed | 400 | 400 | 3.26 | 4.88 | 6.28 |  |  | 1.64 | true |
| query/pk-range | >= 1600 | knee | 1600 | 1600 | 10.72 | 42.08 | 56.48 |  |  | 1.5 | true |
| scan/full | >= 9.5 | fixed | 2.38 | 2.4 | 63.2 | 85.44 | 85.44 |  |  | 49.58 | true |
| scan/full | >= 9.5 | knee | 9.5 | 9.5 | 54.5 | 73.79 | 73.79 |  |  | 43.26 | true |
| txn/twi-hotset | >= 1200 | fixed | 300 | 300 | 1.78 | 5.8 | 13.62 |  |  | 0.91 | true |
| txn/twi-hotset | >= 1200 | knee | 1200 | 1200 | 1.8 | 6.4 | 12.9 |  |  | 0.63 | true |
