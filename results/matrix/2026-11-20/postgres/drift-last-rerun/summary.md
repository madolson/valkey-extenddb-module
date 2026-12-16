# postgres full

Started 2026-11-20T13:28:04Z, wall 197 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"default","postgres_synchronous_commit":"on","postgres_fsync":"on","image":"public.ecr.aws/docker/library/postgres:16.10-bookworm@sha256:38471f330eb885e04de130b768d6db4e10469e2311879c7e5c699f6d2d8a1c74"}

Uptime before:  13:28:04 up 5 days, 11:05,  0 users,  load average: 0.78, 2.39, 3.92
Uptime after:  13:31:21 up 5 days, 11:08,  0 users,  load average: 7.66, 4.88, 4.61

Storage per kv item (1 KB value): 1212 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| txn/twi-hotset | 1200 (< 2400) | fixed | 300 | 300 | 4.8 | 15.02 | 29.74 |  |  | 9.73 | true |
| txn/twi-hotset | 1200 (< 2400) | fixed | 600 | 600 | 5.5 | 10.78 | 33.73 |  |  | 4.57 | true |
| txn/twi-hotset | 1200 (< 2400) | fixed | 900 | 900 | 6.23 | 22.98 | 39.87 |  |  | 3.63 | true |
| txn/twi-hotset | 1200 (< 2400) | knee | 1200 | 1199.97 | 10.17 | 39.14 | 54.85 |  |  | 2.78 | true |
| txn/twi-hotset | 1200 (< 2400) | knee | 2400 | 1485.93 | 4227.07 | 5001.22 | 5005.31 | lg_overload=12066 timeout=7920 transport=7435 |  | 2.47 | false |
