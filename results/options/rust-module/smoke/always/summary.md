# rust-module smoke

Started 2026-11-20T06:13:42Z, wall 231 s, server CPUs 12-15, loadgen CPUs 16-19,28-31.
Durability: {"requested":"always","valkey_appendonly":"yes","valkey_appendfsync":"always","valkey_version":"255.255.255","layout":"rust-module"}

Uptime before:  06:13:42 up 5 days,  3:50,  0 users,  load average: 10.61, 13.94, 13.43
Uptime after:  06:17:33 up 5 days,  3:54,  0 users,  load average: 19.22, 14.25, 13.47

Storage per kv item (1 KB value): 1572 bytes (10000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | >= 6000 | fixed | 1500 | 1500 | 2.57 | 8.62 | 14.44 |  | ccf=11359 | 0.23 | true |
| cond/put-contention | >= 6000 | knee | 6000 | 5999.7 | 5.49 | 12.3 | 20.86 |  | ccf=45244 | 0.16 | true |
| gsi/query | >= 400 | fixed | 100 | 100 | 5.34 | 10.98 | 19.07 |  |  | 1.4 | true |
| gsi/query | >= 400 | knee | 400 | 400 | 19.23 | 68.8 | 85.12 |  |  | 1.03 | true |
| kv/getitem-1kb | >= 16000 | fixed | 4000 | 3999.8 | 1.48 | 2.7 | 9.42 |  |  | 0.18 | true |
| kv/getitem-1kb | >= 16000 | knee | 16000 | 15998.7 | 2.01 | 11.71 | 22.5 |  |  | 0.14 | true |
| kv/mixed-rw | >= 16000 | fixed | 4000 | 3999.9 | 6.08 | 16.4 | 23.1 |  |  | 0.17 | true |
| kv/mixed-rw | >= 16000 | knee | 16000 | 15998.4 | 7.21 | 16.98 | 26.14 |  |  | 0.13 | true |
| kv/putitem-1kb | >= 7000 | fixed | 1750 | 1750 | 6.11 | 10.25 | 13.58 |  |  | 0.22 | true |
| kv/putitem-1kb | >= 7000 | knee | 7000 | 6999.6 | 7.4 | 19.44 | 34.62 |  |  | 0.16 | true |
| kv/updateitem-1kb | >= 4250 | fixed | 1062.5 | 1062.5 | 6.42 | 10.4 | 11.98 |  |  | 0.3 | true |
| kv/updateitem-1kb | >= 4250 | knee | 4250 | 4250 | 6.51 | 13.58 | 19.74 |  |  | 0.2 | true |
| query/pk-range | >= 1600 | fixed | 400 | 400 | 3.13 | 4.53 | 5.03 |  |  | 1.56 | true |
| query/pk-range | >= 1600 | knee | 1600 | 1599.9 | 3.83 | 11.98 | 20.34 |  |  | 1.52 | true |
| scan/full | >= 9.5 | fixed | 2.38 | 2.4 | 52 | 63.46 | 63.46 |  |  | 42.08 | true |
| scan/full | >= 9.5 | knee | 9.5 | 9.5 | 56.93 | 83.46 | 83.46 |  |  | 44.84 | true |
| txn/twi-hotset | >= 1200 | fixed | 300 | 300 | 7.37 | 36.22 | 53.02 |  |  | 0.86 | true |
| txn/twi-hotset | >= 1200 | knee | 1200 | 1199.9 | 8.27 | 25.86 | 35.14 |  |  | 0.63 | true |
