# postgres full

Started 2026-11-20T09:09:32Z, wall 1490 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"default","postgres_synchronous_commit":"on","postgres_fsync":"on","image":"public.ecr.aws/docker/library/postgres:16.10-bookworm@sha256:38471f330eb885e04de130b768d6db4e10469e2311879c7e5c699f6d2d8a1c74"}

Uptime before:  09:09:32 up 5 days,  6:46,  0 users,  load average: 8.93, 29.92, 17.04
Uptime after:  09:34:22 up 5 days,  7:11,  0 users,  load average: 7.94, 7.30, 9.29

Storage per kv item (1 KB value): 1216 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | 6000 (< 12000) | fixed | 1500 | 1499.93 | 2.06 | 4.54 | 7.97 |  | ccf=33981 | 0.69 | true |
| cond/put-contention | 6000 (< 12000) | fixed | 3000 | 3000 | 1.89 | 4.76 | 5.5 |  | ccf=67865 | 0.64 | true |
| cond/put-contention | 6000 (< 12000) | fixed | 4500 | 4499.93 | 1.98 | 6.47 | 9.23 |  | ccf=101830 | 0.59 | true |
| cond/put-contention | 6000 (< 12000) | knee | 6000 | 5999.97 | 3.5 | 13.57 | 22.99 |  | ccf=135726 | 0.58 | true |
| cond/put-contention | 6000 (< 12000) | knee | 12000 | 6324.57 | 1296.38 | 1337.34 | 1346.56 | lg_overload=170259 | ccf=110749 | 0.67 | false |
| gsi/query | 400 (< 800) | fixed | 100 | 100 | 18 | 20.51 | 20.96 |  |  | 7.68 | true |
| gsi/query | 400 (< 800) | fixed | 200 | 200 | 18.02 | 20.53 | 62.5 |  |  | 7.27 | true |
| gsi/query | 400 (< 800) | fixed | 300 | 300 | 18.21 | 20.5 | 27.25 |  |  | 7 | true |
| gsi/query | 400 (< 800) | knee | 400 | 400 | 18.18 | 21.07 | 26.98 |  |  | 6.5 | true |
| gsi/query | 400 (< 800) | knee | 800 | 2.33 | 1725.44 | 2736.13 | 2736.13 | gsi_not_visible=23930 |  | 2104.65 | false |
| kv/getitem-1kb | 16000 (< 32000) | fixed | 4000 | 3999.97 | 1.43 | 2.35 | 2.53 |  |  | 0.33 | true |
| kv/getitem-1kb | 16000 (< 32000) | fixed | 8000 | 7999.9 | 1.76 | 3 | 3.23 |  |  | 0.28 | true |
| kv/getitem-1kb | 16000 (< 32000) | fixed | 12000 | 11999.5 | 1.64 | 4.18 | 7.12 |  |  | 0.27 | true |
| kv/getitem-1kb | 16000 (< 32000) | knee | 16000 | 15999.47 | 1.7 | 7.84 | 13.34 |  |  | 0.26 | true |
| kv/getitem-1kb | 16000 (< 32000) | knee | 32000 | 21287.73 | 381.95 | 437.76 | 449.28 | lg_overload=321348 |  | 0.28 | false |
| kv/mixed-rw | 16000 (< 32000) | fixed | 4000 | 4000 | 1.55 | 4.31 | 8.97 |  |  | 0.39 | true |
| kv/mixed-rw | 16000 (< 32000) | fixed | 8000 | 7999.9 | 1.83 | 5.05 | 15.73 |  |  | 0.35 | true |
| kv/mixed-rw | 16000 (< 32000) | fixed | 12000 | 11999.77 | 1.8 | 16.74 | 31.62 |  |  | 0.33 | true |
| kv/mixed-rw | 16000 (< 32000) | knee | 16000 | 16000 | 8.58 | 71.61 | 86.53 |  |  | 0.32 | true |
| kv/mixed-rw | 16000 (< 32000) | knee | 32000 | 16518.07 | 495.87 | 538.62 | 546.82 | lg_overload=464456 |  | 0.35 | false |
| kv/putitem-1kb | 7000 (< 14000) | fixed | 1750 | 1749.97 | 2.78 | 8.77 | 28.67 |  |  | 1.43 | true |
| kv/putitem-1kb | 7000 (< 14000) | fixed | 3500 | 3499.9 | 2.74 | 8.99 | 30.29 |  |  | 0.56 | true |
| kv/putitem-1kb | 7000 (< 14000) | fixed | 5250 | 5249.93 | 3.03 | 27.14 | 33.63 |  |  | 0.53 | true |
| kv/putitem-1kb | 7000 (< 14000) | knee | 7000 | 6999.83 | 5.69 | 38.49 | 45.09 |  |  | 0.5 | true |
| kv/putitem-1kb | 7000 (< 14000) | knee | 14000 | 7567.03 | 1082.37 | 1134.59 | 1144.83 | lg_overload=192969 |  | 0.52 | false |
| kv/updateitem-1kb | 4250 (< 8500) | fixed | 1062.5 | 1062.5 | 2.88 | 5.07 | 17.45 |  |  | 0.85 | true |
| kv/updateitem-1kb | 4250 (< 8500) | fixed | 2125 | 2125 | 3.4 | 6.01 | 25.73 |  |  | 0.8 | true |
| kv/updateitem-1kb | 4250 (< 8500) | fixed | 3187.5 | 3187.5 | 3.51 | 9.18 | 29.01 |  |  | 0.77 | true |
| kv/updateitem-1kb | 4250 (< 8500) | knee | 4250 | 4249.9 | 4.63 | 27.95 | 33.41 |  |  | 0.72 | true |
| kv/updateitem-1kb | 4250 (< 8500) | knee | 8500 | 4935.1 | 1667.07 | 1728.51 | 1736.7 | lg_overload=106943 |  | 0.72 | false |
| query/pk-range | 1600 (< 3200) | fixed | 400 | 400 | 4.86 | 6.36 | 7.37 |  |  | 3.2 | true |
| query/pk-range | 1600 (< 3200) | fixed | 800 | 800 | 4.86 | 6.56 | 8.34 |  |  | 3.4 | true |
| query/pk-range | 1600 (< 3200) | fixed | 1200 | 1200 | 5.2 | 7.78 | 11.39 |  |  | 3.53 | true |
| query/pk-range | 1600 (< 3200) | knee | 1600 | 1599.97 | 6.09 | 10.33 | 15.74 |  |  | 3.59 | true |
| query/pk-range | 1600 (< 3200) | knee | 3200 | 2244.7 | 3837.95 | 3919.87 | 3926.02 | lg_overload=28658 |  | 2.92 | false |
| scan/full | 8.31 (< 9.5) | fixed | 2.38 | 2.37 | 475.14 | 501.76 | 501.76 |  |  | 478.98 | true |
| scan/full | 8.31 (< 9.5) | fixed | 4.75 | 4.73 | 610.3 | 672.77 | 710.66 |  |  | 574.7 | true |
| scan/full | 8.31 (< 9.5) | fixed | 7.13 | 7.1 | 755.71 | 827.9 | 841.22 |  |  | 694.86 | true |
| scan/full | 8.31 (< 9.5) | knee | 9.5 | 9.5 | 1060.86 | 1203.2 | 1213.44 |  |  | 747.72 | false |
| scan/full | 8.31 (< 9.5) | knee | 8.31 | 8.3 | 870.91 | 941.57 | 943.1 |  |  | 746.22 | true |
| txn/twi-hotset | 1200 (< 2400) | fixed | 300 | 300 | 5.37 | 8.4 | 28.13 |  |  | 6.98 | true |
| txn/twi-hotset | 1200 (< 2400) | fixed | 600 | 600 | 6.03 | 11.84 | 35.1 |  |  | 4.75 | true |
| txn/twi-hotset | 1200 (< 2400) | fixed | 900 | 900 | 7.21 | 22.3 | 41.92 |  |  | 3.73 | true |
| txn/twi-hotset | 1200 (< 2400) | knee | 1200 | 1199.93 | 15.1 | 52.06 | 73.66 |  |  | 2.86 | true |
| txn/twi-hotset | 1200 (< 2400) | knee | 2400 | 1462.83 | 4202.5 | 5001.22 | 5005.31 | lg_overload=12695 timeout=7813 transport=7605 |  | 2.53 | false |
