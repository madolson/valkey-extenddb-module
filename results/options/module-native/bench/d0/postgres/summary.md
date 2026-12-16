# postgres full

Started 2026-11-26T01:03:30Z, wall 2242 s, server CPUs 16-23, loadgen CPUs 24-31.
Durability: {"requested":"everysec","postgres_synchronous_commit":"off","postgres_fsync":"on","image":"public.ecr.aws/docker/library/postgres:16.10-bookworm@sha256:38471f330eb885e04de130b768d6db4e10469e2311879c7e5c699f6d2d8a1c74"}

Uptime before:  01:03:30 up 10 days, 22:40,  0 users,  load average: 7.04, 11.56, 10.92
Uptime after:  01:40:52 up 10 days, 23:18,  0 users,  load average: 9.78, 7.87, 7.65

Storage per kv item (1 KB value): 1215 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | 3750 (< 4125) | fixed | 1500 | 1499.98 | 1.78 | 2.95 | 4.59 |  | ccf=67875 | 0.65 | true |
| cond/put-contention | 3750 (< 4125) | fixed | 3000 | 2999.93 | 1.74 | 3.19 | 7.25 |  | ccf=135726 | 0.6 | true |
| cond/put-contention | 3750 (< 4125) | fixed | 4500 | 4499.92 | 1.82 | 396.54 | 452.61 |  | ccf=203581 | 0.57 | false |
| cond/put-contention | 3750 (< 4125) | knee | 3750 | 3749.93 | 1.67 | 3.61 | 8.3 |  | ccf=84850 | 0.6 | true |
| cond/put-contention | 3750 (< 4125) | knee | 4125 | 4124.93 | 1.8 | 472.06 | 503.04 |  | ccf=93342 | 0.58 | false |
| gsi/query | 400 (< 800) | fixed | 100 | 100 | 16.58 | 18.16 | 22.43 |  |  | 6.03 | true |
| gsi/query | 400 (< 800) | fixed | 200 | 200 | 16.64 | 18.56 | 22.75 |  |  | 5.88 | true |
| gsi/query | 400 (< 800) | fixed | 300 | 300 | 16.67 | 19.06 | 22.3 |  |  | 5.8 | true |
| gsi/query | 400 (< 800) | knee | 400 | 400 | 16.64 | 19.01 | 22.1 |  |  | 5.7 | true |
| gsi/query | 400 (< 800) | knee | 800 | 2.3 | 1721.34 | 2725.89 | 2725.89 | gsi_not_visible=23931 |  | 1857.07 | false |
| kv/getitem-1kb | 16000 (< 32000) | fixed | 4000 | 4000 | 1.39 | 2.33 | 4.64 |  |  | 0.31 | true |
| kv/getitem-1kb | 16000 (< 32000) | fixed | 8000 | 8000 | 1.72 | 3.31 | 6.35 |  |  | 0.27 | true |
| kv/getitem-1kb | 16000 (< 32000) | fixed | 12000 | 12000 | 1.7 | 6.76 | 11.21 |  |  | 0.25 | true |
| kv/getitem-1kb | 16000 (< 32000) | knee | 16000 | 15999.77 | 1.91 | 16.5 | 35.62 |  |  | 0.25 | true |
| kv/getitem-1kb | 16000 (< 32000) | knee | 32000 | 21939.3 | 370.43 | 447.23 | 468.99 | lg_overload=301809 |  | 0.26 | false |
| kv/mixed-rw | 6000 (< 7000) | fixed | 4000 | 3999.88 | 1.61 | 42.91 | 115.84 |  |  | 0.37 | true |
| kv/mixed-rw | 6000 (< 7000) | fixed | 8000 | 8000 | 1.59 | 337.15 | 474.62 |  |  | 0.33 | false |
| kv/mixed-rw | 6000 (< 7000) | fixed | 12000 | 11999.83 | 1.71 | 411.39 | 563.71 |  |  | 0.31 | false |
| kv/mixed-rw | 6000 (< 7000) | knee | 6000 | 5999.9 | 1.57 | 3.07 | 5.91 |  |  | 0.35 | true |
| kv/mixed-rw | 6000 (< 7000) | knee | 7000 | 6999.93 | 1.6 | 197.25 | 244.35 |  |  | 0.34 | false |
| kv/putitem-1kb | 7000 (< 14000) | fixed | 1750 | 1749.95 | 1.7 | 5.12 | 8.74 |  |  | 1.13 | true |
| kv/putitem-1kb | 7000 (< 14000) | fixed | 3500 | 3499.92 | 1.82 | 3.06 | 6.51 |  |  | 0.53 | true |
| kv/putitem-1kb | 7000 (< 14000) | fixed | 5250 | 5249.97 | 1.81 | 4.21 | 9.85 |  |  | 0.49 | true |
| kv/putitem-1kb | 7000 (< 14000) | knee | 7000 | 6999.9 | 2.1 | 8.19 | 11.63 |  |  | 0.47 | true |
| kv/putitem-1kb | 7000 (< 14000) | knee | 14000 | 9764.97 | 839.17 | 871.94 | 879.62 | lg_overload=127040 |  | 0.48 | false |
| kv/updateitem-1kb | 2921.88 (< 3187.5) | fixed | 1062.5 | 1062.5 | 1.82 | 3.07 | 3.22 |  |  | 0.76 | true |
| kv/updateitem-1kb | 2921.88 (< 3187.5) | fixed | 2125 | 2124.95 | 1.69 | 3.2 | 3.95 |  |  | 0.74 | true |
| kv/updateitem-1kb | 2921.88 (< 3187.5) | fixed | 3187.5 | 3187.47 | 1.7 | 249.34 | 379.39 |  |  | 0.72 | false |
| kv/updateitem-1kb | 2921.88 (< 3187.5) | knee | 2656.25 | 2656.2 | 1.65 | 3.3 | 5.29 |  |  | 0.72 | true |
| kv/updateitem-1kb | 2921.88 (< 3187.5) | knee | 2921.88 | 2921.83 | 1.63 | 3.28 | 4.18 |  |  | 0.72 | true |
| query/pk-range | 1100 (< 1200) | fixed | 400 | 400 | 3.45 | 5.22 | 5.47 |  |  | 2.46 | true |
| query/pk-range | 1100 (< 1200) | fixed | 800 | 800 | 3.98 | 5.35 | 7.42 |  |  | 2.47 | true |
| query/pk-range | 1100 (< 1200) | fixed | 1200 | 1200 | 4.06 | 343.81 | 444.16 |  |  | 2.52 | false |
| query/pk-range | 1100 (< 1200) | knee | 1000 | 1000 | 3.87 | 6.39 | 9.06 |  |  | 2.49 | true |
| query/pk-range | 1100 (< 1200) | knee | 1100 | 1100 | 3.94 | 7.12 | 9.66 |  |  | 2.51 | true |
| scan/full | 9.5 (< 19) | fixed | 2.38 | 2.38 | 304.64 | 319.49 | 329.98 |  |  | 314.8 | true |
| scan/full | 9.5 (< 19) | fixed | 4.75 | 4.75 | 346.88 | 384.26 | 393.22 |  |  | 333.27 | true |
| scan/full | 9.5 (< 19) | fixed | 7.13 | 7.12 | 400.38 | 438.53 | 445.95 |  |  | 370.5 | true |
| scan/full | 9.5 (< 19) | knee | 9.5 | 9.5 | 451.58 | 991.74 | 1115.14 |  |  | 414.88 | true |
| scan/full | 9.5 (< 19) | knee | 19 | 12.8 | 26132.48 | 32079.87 | 32145.41 | timeout=186 |  | 549.07 | false |
| txn/twi-hotset | 900 (< 600) | fixed | 300 | 300 | 4.24 | 6.83 | 8.04 |  |  | 10.53 | true |
| txn/twi-hotset | 900 (< 600) | fixed | 600 | 538.05 | 5.54 | 4915.2 | 5001.22 | timeout=3717 |  | 8.73 | false |
| txn/twi-hotset | 900 (< 600) | fixed | 900 | 900 | 5.91 | 10.12 | 15.17 |  |  | 3.94 | true |
