# postgres full

Started 2026-11-26T02:19:27Z, wall 2251 s, server CPUs 16-23, loadgen CPUs 24-31.
Durability: {"requested":"always","postgres_synchronous_commit":"on","postgres_fsync":"on","image":"public.ecr.aws/docker/library/postgres:16.10-bookworm@sha256:38471f330eb885e04de130b768d6db4e10469e2311879c7e5c699f6d2d8a1c74"}

Uptime before:  02:19:27 up 10 days, 23:56,  0 users,  load average: 3.11, 3.30, 4.34
Uptime after:  02:56:58 up 11 days, 34 min,  0 users,  load average: 7.62, 7.08, 6.87

Storage per kv item (1 KB value): 1215 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | 6000 (< 12000) | fixed | 1500 | 1500 | 1.95 | 4.39 | 5.84 |  | ccf=67875 | 0.64 | true |
| cond/put-contention | 6000 (< 12000) | fixed | 3000 | 2999.93 | 1.99 | 4.88 | 8.49 |  | ccf=135726 | 0.61 | true |
| cond/put-contention | 6000 (< 12000) | fixed | 4500 | 4499.95 | 2.09 | 6.16 | 17.26 |  | ccf=203582 | 0.57 | true |
| cond/put-contention | 6000 (< 12000) | knee | 6000 | 6000 | 4.1 | 28.06 | 43.07 |  | ccf=135726 | 0.53 | true |
| cond/put-contention | 6000 (< 12000) | knee | 12000 | 5855.27 | 1400.83 | 1466.37 | 1472.51 | lg_overload=184337 | ccf=98712 | 0.64 | false |
| gsi/query | 400 (< 800) | fixed | 100 | 100 | 17.68 | 20.27 | 24.37 |  |  | 6.22 | true |
| gsi/query | 400 (< 800) | fixed | 200 | 200 | 17.44 | 20.4 | 23.98 |  |  | 5.98 | true |
| gsi/query | 400 (< 800) | fixed | 300 | 300 | 17.86 | 20.45 | 33.18 |  |  | 5.99 | true |
| gsi/query | 400 (< 800) | knee | 400 | 400 | 17.9 | 21.23 | 42.94 |  |  | 5.76 | true |
| gsi/query | 400 (< 800) | knee | 800 | 1.73 | 1867.78 | 3037.18 | 3037.18 | gsi_not_visible=23948 |  | 2639.72 | false |
| kv/getitem-1kb | 16000 (< 32000) | fixed | 4000 | 3999.9 | 1.41 | 3.84 | 16.28 |  |  | 0.31 | true |
| kv/getitem-1kb | 16000 (< 32000) | fixed | 8000 | 7999.98 | 1.73 | 3 | 5.74 |  |  | 0.27 | true |
| kv/getitem-1kb | 16000 (< 32000) | fixed | 12000 | 11999.83 | 1.66 | 5.46 | 8.23 |  |  | 0.26 | true |
| kv/getitem-1kb | 16000 (< 32000) | knee | 16000 | 15999.3 | 1.8 | 9.7 | 14.26 |  |  | 0.25 | true |
| kv/getitem-1kb | 16000 (< 32000) | knee | 32000 | 22062.6 | 368.64 | 431.1 | 438.27 | lg_overload=298094 |  | 0.27 | false |
| kv/mixed-rw | 3000 (< 4000) | fixed | 4000 | 3999.93 | 1.52 | 115.58 | 254.08 |  |  | 0.37 | false |
| kv/mixed-rw | 3000 (< 4000) | fixed | 8000 | 8000 | 1.88 | 354.56 | 404.22 |  |  | 0.33 | false |
| kv/mixed-rw | 3000 (< 4000) | fixed | 12000 | 11878.18 | 2.7 | 1139.71 | 1291.26 | lg_overload=7306 |  | 0.32 | false |
| kv/mixed-rw | 3000 (< 4000) | knee | 2000 | 1999.97 | 1.46 | 3.75 | 4.84 |  |  | 0.39 | true |
| kv/mixed-rw | 3000 (< 4000) | knee | 3000 | 3000 | 1.48 | 4.04 | 6.38 |  |  | 0.38 | true |
| kv/putitem-1kb | 7000 (< 14000) | fixed | 1750 | 1750 | 2.73 | 6.58 | 28.98 |  |  | 0.99 | true |
| kv/putitem-1kb | 7000 (< 14000) | fixed | 3500 | 3499.97 | 2.73 | 13.7 | 32.7 |  |  | 0.55 | true |
| kv/putitem-1kb | 7000 (< 14000) | fixed | 5250 | 5249.92 | 2.97 | 30.06 | 69.63 |  |  | 0.52 | true |
| kv/putitem-1kb | 7000 (< 14000) | knee | 7000 | 6999.6 | 14.49 | 87.55 | 95.81 |  |  | 0.49 | true |
| kv/putitem-1kb | 7000 (< 14000) | knee | 14000 | 7155.57 | 1122.3 | 1453.06 | 1508.35 | lg_overload=205311 |  | 0.52 | false |
| kv/updateitem-1kb | 4250 (< 8500) | fixed | 1062.5 | 1062.5 | 2.71 | 4.76 | 21.14 |  |  | 0.78 | true |
| kv/updateitem-1kb | 4250 (< 8500) | fixed | 2125 | 2125 | 3.45 | 5.28 | 29.65 |  |  | 0.76 | true |
| kv/updateitem-1kb | 4250 (< 8500) | fixed | 3187.5 | 3187.5 | 3.3 | 16.46 | 31.81 |  |  | 0.73 | true |
| kv/updateitem-1kb | 4250 (< 8500) | knee | 4250 | 4249.97 | 4.03 | 34.08 | 47.23 |  |  | 0.69 | true |
| kv/updateitem-1kb | 4250 (< 8500) | knee | 8500 | 4903.7 | 1681.41 | 1754.11 | 1764.35 | lg_overload=107886 |  | 0.7 | false |
| query/pk-range | 1600 (< 3200) | fixed | 400 | 400 | 3.43 | 5.27 | 5.53 |  |  | 2.46 | true |
| query/pk-range | 1600 (< 3200) | fixed | 800 | 800 | 3.99 | 5.28 | 7.41 |  |  | 2.48 | true |
| query/pk-range | 1600 (< 3200) | fixed | 1200 | 1200 | 3.97 | 7.74 | 9.98 |  |  | 2.51 | true |
| query/pk-range | 1600 (< 3200) | knee | 1600 | 1600 | 4.17 | 9.22 | 11.82 |  |  | 2.51 | true |
| query/pk-range | 1600 (< 3200) | knee | 3200 | 2502.93 | 3479.55 | 3512.32 | 3516.42 | lg_overload=20911 |  | 2.65 | false |
| scan/full | 9.5 (< 19) | fixed | 2.38 | 2.38 | 310.53 | 320 | 321.02 |  |  | 319.73 | true |
| scan/full | 9.5 (< 19) | fixed | 4.75 | 4.75 | 349.18 | 384.77 | 391.94 |  |  | 336.4 | true |
| scan/full | 9.5 (< 19) | fixed | 7.13 | 7.12 | 410.88 | 444.42 | 472.32 |  |  | 375.02 | true |
| scan/full | 9.5 (< 19) | knee | 9.5 | 9.5 | 453.89 | 488.96 | 511.49 |  |  | 412.98 | true |
| scan/full | 9.5 (< 19) | knee | 19 | 12.5 | 26230.78 | 32292.86 | 32391.17 | timeout=195 |  | 561.63 | false |
| txn/twi-hotset | 900 (< 300) | fixed | 300 | 300 | 5.52 | 885.25 | 1034.75 |  |  | 11.61 | false |
| txn/twi-hotset | 900 (< 300) | fixed | 600 | 600 | 5.42 | 11.31 | 35.17 |  |  | 4.24 | true |
| txn/twi-hotset | 900 (< 300) | fixed | 900 | 900 | 6.24 | 22.02 | 39.36 |  |  | 3.46 | true |
