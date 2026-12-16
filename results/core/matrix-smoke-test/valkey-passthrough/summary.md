# valkey-passthrough smoke

Started 2026-11-20T02:46:18Z, wall 231 s, server CPUs 8-15, loadgen CPUs 8-15.
Durability: {"requested":"default","valkey_appendonly":"yes","valkey_appendfsync":"everysec","valkey_version":"255.255.255","layout":"passthrough"}

Uptime before:  02:46:18 up 5 days, 23 min,  0 users,  load average: 14.74, 11.80, 9.13
Uptime after:  02:50:09 up 5 days, 27 min,  0 users,  load average: 9.88, 11.84, 9.79

Storage per kv item (1 KB value): 2 bytes (10000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | >= 200 | fixed | 100 | 100 | 1.53 | 2.88 | 14.78 |  | ccf=792 | 0.7 | true |
| cond/put-contention | >= 200 | knee | 200 | 200 | 1 | 2.54 | 4.97 |  | ccf=1509 | 0.64 | true |
| gsi/query | >= 40 | fixed | 20 | 20 | 16.4 | 17.74 | 21.3 |  |  | 4.25 | true |
| gsi/query | >= 40 | knee | 40 | 40 | 16.35 | 21.04 | 29.3 |  |  | 4.25 | true |
| kv/getitem-1kb | >= 200 | fixed | 100 | 100 | 1.11 | 2.25 | 2.44 |  |  | 0.42 | true |
| kv/getitem-1kb | >= 200 | knee | 200 | 200 | 1.32 | 2.33 | 2.42 |  |  | 0.37 | true |
| kv/mixed-rw | >= 200 | fixed | 100 | 100 | 1.35 | 2.49 | 2.6 |  |  | 0.5 | true |
| kv/mixed-rw | >= 200 | knee | 200 | 200 | 1.36 | 2.42 | 2.52 |  |  | 0.43 | true |
| kv/putitem-1kb | >= 200 | fixed | 100 | 100 | 1.51 | 2.49 | 25.95 |  |  | 0.73 | true |
| kv/putitem-1kb | >= 200 | knee | 200 | 200 | 1.07 | 2.63 | 20.9 |  |  | 0.63 | true |
| kv/updateitem-1kb | >= 200 | fixed | 100 | 100 | 1.69 | 2.61 | 24.69 |  |  | 0.81 | true |
| kv/updateitem-1kb | >= 200 | knee | 200 | 200 | 1.8 | 2.89 | 32.17 |  |  | 0.74 | true |
| query/pk-range | >= 40 | fixed | 20 | 20 | 4.73 | 5.85 | 5.92 |  |  | 3.8 | true |
| query/pk-range | >= 40 | knee | 40 | 40 | 4.08 | 5.66 | 6.1 |  |  | 3.35 | true |
| scan/full | >= 0.4 | fixed | 0.2 | 0.2 | 89.6 | 96.32 | 96.32 |  |  | 105 | true |
| scan/full | >= 0.4 | knee | 0.4 | 0.4 | 80 | 92.61 | 92.61 |  |  | 100 | true |
| txn/twi-hotset | >= 40 | fixed | 20 | 20 | 2.72 | 4.87 | 6.28 |  |  | 4.3 | true |
| txn/twi-hotset | >= 40 | knee | 40 | 40 | 2.46 | 5.81 | 14.01 |  |  | 4.1 | true |
