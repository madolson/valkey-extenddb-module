# module-native smoke

Started 2026-11-26T01:00:07Z, wall 223 s, server CPUs 0-3, loadgen CPUs 12-15.
Durability: {"requested":"everysec","valkey_appendonly":"yes","valkey_appendfsync":"everysec","valkey_version":"255.255.255","layout":"module-native"}

Uptime before:  01:00:07 up 10 days, 22:37,  0 users,  load average: 17.49, 15.77, 11.81
Uptime after:  01:03:50 up 10 days, 22:41,  0 users,  load average: 8.23, 11.53, 10.92

Storage per kv item (1 KB value): 1202 bytes (10000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | >= 6000 | fixed | 1500 | 1499.8 | 1.27 | 2.76 | 5.38 |  | ccf=11358 | 0.22 | true |
| cond/put-contention | >= 6000 | knee | 6000 | 5999.2 | 1.79 | 3.27 | 14.49 |  | ccf=45239 | 0.18 | true |
| gsi/query | >= 400 | fixed | 100 | 100 | 2.22 | 3.42 | 4.54 |  |  | 1.12 | true |
| gsi/query | >= 400 | knee | 400 | 400 | 1.8 | 3.6 | 4.1 |  |  | 0.91 | true |
| kv/getitem-1kb | >= 16000 | fixed | 4000 | 3999.9 | 1.39 | 2.37 | 3.43 |  |  | 0.19 | true |
| kv/getitem-1kb | >= 16000 | knee | 16000 | 15999.4 | 1.87 | 8.49 | 12.3 |  |  | 0.15 | true |
| kv/mixed-rw | >= 16000 | fixed | 4000 | 3999.5 | 1.46 | 2.65 | 6.94 |  |  | 0.2 | true |
| kv/mixed-rw | >= 16000 | knee | 16000 | 15998.1 | 1.98 | 9.27 | 17.92 |  |  | 0.17 | true |
| kv/putitem-1kb | >= 7000 | fixed | 1750 | 1750 | 1.29 | 2.88 | 5.21 |  |  | 0.25 | true |
| kv/putitem-1kb | >= 7000 | knee | 7000 | 6998.9 | 1.78 | 3.95 | 13.27 |  |  | 0.21 | true |
| kv/updateitem-1kb | >= 4250 | fixed | 1062.5 | 1062.4 | 1.29 | 3 | 12.54 |  |  | 0.3 | true |
| kv/updateitem-1kb | >= 4250 | knee | 4250 | 4249.6 | 1.79 | 3.46 | 14.83 |  |  | 0.25 | true |
| query/pk-range | >= 1600 | fixed | 400 | 400 | 3.01 | 4.2 | 5.44 |  |  | 1.41 | true |
| query/pk-range | >= 1600 | knee | 1600 | 1600 | 3.53 | 7.69 | 12.94 |  |  | 1.43 | true |
| scan/full | >= 9.5 | fixed | 2.38 | 2.4 | 46.3 | 50.37 | 50.37 |  |  | 35 | true |
| scan/full | >= 9.5 | knee | 9.5 | 9.5 | 44.38 | 49.41 | 49.41 |  |  | 32.53 | true |
| txn/twi-hotset | >= 1200 | fixed | 300 | 300 | 1.46 | 2.88 | 5.46 |  |  | 0.47 | true |
| txn/twi-hotset | >= 1200 | knee | 1200 | 1200 | 1.52 | 2.98 | 5.96 |  |  | 0.4 | true |
