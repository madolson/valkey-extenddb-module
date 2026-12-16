# postgres full

Started 2026-11-20T13:09:29Z, wall 618 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"default","postgres_synchronous_commit":"on","postgres_fsync":"on","image":"public.ecr.aws/docker/library/postgres:16.10-bookworm@sha256:38471f330eb885e04de130b768d6db4e10469e2311879c7e5c699f6d2d8a1c74"}

Uptime before:  13:09:29 up 5 days, 10:46,  0 users,  load average: 5.17, 4.25, 3.60
Uptime after:  13:19:47 up 5 days, 10:57,  0 users,  load average: 8.15, 7.84, 5.83

Storage per kv item (1 KB value): 1215 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| kv/getitem-1kb | 16000 (< 32000) | fixed | 4000 | 3999.9 | 1.43 | 2.34 | 2.5 |  |  | 0.33 | true |
| kv/getitem-1kb | 16000 (< 32000) | fixed | 8000 | 7999.67 | 1.75 | 2.99 | 3.25 |  |  | 0.28 | true |
| kv/getitem-1kb | 16000 (< 32000) | fixed | 12000 | 11999.9 | 1.66 | 4.19 | 7.2 |  |  | 0.27 | true |
| kv/getitem-1kb | 16000 (< 32000) | knee | 16000 | 15999.67 | 1.69 | 7.04 | 11.95 |  |  | 0.26 | true |
| kv/getitem-1kb | 16000 (< 32000) | knee | 32000 | 21411.23 | 380.16 | 433.92 | 447.49 | lg_overload=317651 |  | 0.28 | false |
| kv/putitem-1kb | 7000 (< 14000) | fixed | 1750 | 1749.97 | 2.78 | 9.22 | 29.47 |  |  | 1.45 | true |
| kv/putitem-1kb | 7000 (< 14000) | fixed | 3500 | 3499.9 | 2.75 | 6.18 | 29.63 |  |  | 0.55 | true |
| kv/putitem-1kb | 7000 (< 14000) | fixed | 5250 | 5249.63 | 3.02 | 24.4 | 33.15 |  |  | 0.53 | true |
| kv/putitem-1kb | 7000 (< 14000) | knee | 7000 | 6999.87 | 6.16 | 43.49 | 50.69 |  |  | 0.5 | true |
| kv/putitem-1kb | 7000 (< 14000) | knee | 14000 | 7629.7 | 1072.13 | 1136.64 | 1144.83 | lg_overload=191099 |  | 0.52 | false |
| query/pk-range | 1600 (< 3200) | fixed | 400 | 400 | 4.88 | 6.46 | 7.23 |  |  | 3.23 | true |
| query/pk-range | 1600 (< 3200) | fixed | 800 | 800 | 4.76 | 6.45 | 8.18 |  |  | 3.26 | true |
| query/pk-range | 1600 (< 3200) | fixed | 1200 | 1200 | 4.94 | 7.46 | 11.62 |  |  | 3.33 | true |
| query/pk-range | 1600 (< 3200) | knee | 1600 | 1599.97 | 5.62 | 9.95 | 14.79 |  |  | 3.37 | true |
| query/pk-range | 1600 (< 3200) | knee | 3200 | 2311.77 | 3749.89 | 3819.52 | 3823.62 | lg_overload=26647 |  | 2.84 | false |
| txn/twi-hotset | 900 (< 600) | fixed | 300 | 300 | 5.34 | 8.45 | 31.2 |  |  | 6.94 | true |
| txn/twi-hotset | 900 (< 600) | fixed | 600 | 341.4 | 112.9 | 5001.22 | 5005.31 | timeout=7758 |  | 17.68 | false |
| txn/twi-hotset | 900 (< 600) | fixed | 900 | 900 | 7.72 | 25.58 | 40.03 |  |  | 3.68 | true |
