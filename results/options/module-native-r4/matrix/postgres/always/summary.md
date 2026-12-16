# postgres full

Started 2026-11-30T14:07:56Z, wall 1733 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"always","postgres_synchronous_commit":"on","postgres_fsync":"on","image":"public.ecr.aws/docker/library/postgres:16.10-bookworm@sha256:38471f330eb885e04de130b768d6db4e10469e2311879c7e5c699f6d2d8a1c74"}

Uptime before:  14:07:56 up 15 days, 11:45,  0 users,  load average: 5.17, 6.02, 7.10
Uptime after:  14:36:49 up 15 days, 12:14,  0 users,  load average: 11.24, 12.27, 11.87

Storage per kv item (1 KB value): 1215 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | 6000 (< 6375) | fixed | 1500 | 1499.93 | 2 | 6.57 | 29.04 |  | ccf=33981 | 0.74 | true |
| cond/put-contention | 6000 (< 6375) | fixed | 3000 | 3000 | 1.92 | 5.08 | 11.16 |  | ccf=67865 | 0.62 | true |
| cond/put-contention | 6000 (< 6375) | fixed | 4500 | 4500 | 2.07 | 8.11 | 21.52 |  | ccf=101831 | 0.57 | true |
| cond/put-contention | 6000 (< 6375) | knee | 6000 | 5999.9 | 4.37 | 37.15 | 44 |  | ccf=90486 | 0.53 | true |
| cond/put-contention | 6000 (< 6375) | knee | 12000 | 5665.2 | 1439.74 | 1649.66 | 1657.86 | lg_overload=126682 | ccf=62561 | 0.64 | false |
| cond/put-contention | 6000 (< 6375) | knee | 9000 | 5257.45 | 1538.05 | 1823.74 | 1832.96 | lg_overload=74846 | ccf=64646 | 0.61 | false |
| cond/put-contention | 6000 (< 6375) | knee | 7500 | 6029.65 | 1346.56 | 1538.05 | 1543.17 | lg_overload=29405 | ccf=84625 | 0.59 | false |
| cond/put-contention | 6000 (< 6375) | knee | 6750 | 4969.4 | 1692.67 | 2166.78 | 2183.17 | lg_overload=35610 | ccf=68142 | 0.62 | false |
| cond/put-contention | 6000 (< 6375) | knee | 6375 | 6375 | 9.05 | 328.96 | 348.42 |  | ccf=96126 | 0.54 | false |
| gsi/query | 400 (< 425) | fixed | 100 | 100 | 19.28 | 84.1 | 132.74 |  |  | 9.14 | true |
| gsi/query | 400 (< 425) | fixed | 200 | 200 | 17.92 | 22.59 | 29.6 |  |  | 7.46 | true |
| gsi/query | 400 (< 425) | fixed | 300 | 300 | 18.43 | 22.91 | 32.22 |  |  | 7.03 | true |
| gsi/query | 400 (< 425) | knee | 400 | 400 | 18.8 | 24.45 | 46.11 |  |  | 6.41 | true |
| gsi/query | 400 (< 425) | knee | 800 | 1.2 | 1716.22 | 2789.38 | 2789.38 | gsi_not_visible=15976 |  | 3413.46 | false |
| gsi/query | 400 (< 425) | knee | 600 | 1.35 | 1661.95 | 2918.4 | 2918.4 | gsi_not_visible=11973 |  | 3236.08 | false |
| gsi/query | 400 (< 425) | knee | 500 | 1.25 | 1795.07 | 2826.24 | 2826.24 | gsi_not_visible=9975 |  | 2994.07 | false |
| gsi/query | 400 (< 425) | knee | 450 | 3.95 | 1387.52 | 2361.34 | 2361.34 | gsi_not_visible=8921 |  | 982.66 | false |
| gsi/query | 400 (< 425) | knee | 425 | 4.6 | 1321.98 | 2357.25 | 2357.25 | gsi_not_visible=8408 |  | 897.62 | false |
| kv/getitem-1kb | 11000 (< 12000) | fixed | 4000 | 4000 | 1.44 | 2.44 | 5.48 |  |  | 0.31 | true |
| kv/getitem-1kb | 11000 (< 12000) | fixed | 8000 | 7999.67 | 1.75 | 63.62 | 95.49 |  |  | 0.27 | true |
| kv/getitem-1kb | 11000 (< 12000) | fixed | 12000 | 11999.63 | 1.85 | 330.75 | 368.38 |  |  | 0.25 | false |
| kv/getitem-1kb | 11000 (< 12000) | knee | 10000 | 9999.75 | 1.7 | 4.21 | 7.37 |  |  | 0.26 | true |
| kv/getitem-1kb | 11000 (< 12000) | knee | 11000 | 10999.25 | 1.73 | 8.15 | 19.36 |  |  | 0.26 | true |
| kv/mixed-rw | 12000 (< 13000) | fixed | 4000 | 3999.87 | 1.54 | 4.41 | 8.9 |  |  | 0.37 | true |
| kv/mixed-rw | 12000 (< 13000) | fixed | 8000 | 8000 | 1.82 | 5.96 | 21.34 |  |  | 0.33 | true |
| kv/mixed-rw | 12000 (< 13000) | fixed | 12000 | 11999.97 | 2.23 | 24.27 | 35.65 |  |  | 0.31 | true |
| kv/mixed-rw | 12000 (< 13000) | knee | 16000 | 15854.2 | 460.54 | 578.05 | 590.85 | lg_overload=2915 |  | 0.33 | false |
| kv/mixed-rw | 12000 (< 13000) | knee | 14000 | 13999.95 | 4.5 | 152.83 | 171.65 |  |  | 0.31 | false |
| kv/mixed-rw | 12000 (< 13000) | knee | 13000 | 12999.7 | 3.12 | 214.66 | 240.77 |  |  | 0.31 | false |
| kv/putitem-1kb | 4812.5 (< 5250) | fixed | 1750 | 1750 | 2.82 | 9.15 | 30.46 |  |  | 1.43 | true |
| kv/putitem-1kb | 4812.5 (< 5250) | fixed | 3500 | 3499.93 | 2.85 | 12.96 | 32.99 |  |  | 0.57 | true |
| kv/putitem-1kb | 4812.5 (< 5250) | fixed | 5250 | 5249.83 | 6.66 | 806.4 | 827.39 |  |  | 0.56 | false |
| kv/putitem-1kb | 4812.5 (< 5250) | knee | 4375 | 4375 | 2.84 | 21.46 | 34.24 |  |  | 0.54 | true |
| kv/putitem-1kb | 4812.5 (< 5250) | knee | 4812.5 | 4812.45 | 2.94 | 22.11 | 34.34 |  |  | 0.53 | true |
| kv/updateitem-1kb | 3187.5 (< 2125) | fixed | 1062.5 | 1062.5 | 3.14 | 56.13 | 100.42 |  |  | 0.82 | true |
| kv/updateitem-1kb | 3187.5 (< 2125) | fixed | 2125 | 2124.97 | 3.6 | 137.98 | 157.06 |  |  | 0.79 | false |
| kv/updateitem-1kb | 3187.5 (< 2125) | fixed | 3187.5 | 3187.47 | 3.51 | 12.42 | 31.92 |  |  | 0.75 | true |
| query/pk-range | 2600 (< 2800) | fixed | 400 | 400 | 3.48 | 5.28 | 5.76 |  |  | 2.49 | true |
| query/pk-range | 2600 (< 2800) | fixed | 800 | 800 | 4.13 | 94.85 | 123.58 |  |  | 2.53 | true |
| query/pk-range | 2600 (< 2800) | fixed | 1200 | 1200 | 4.11 | 15.21 | 56.9 |  |  | 2.56 | true |
| query/pk-range | 2600 (< 2800) | knee | 1600 | 1600 | 4.3 | 9.77 | 12.81 |  |  | 2.53 | true |
| query/pk-range | 2600 (< 2800) | knee | 3200 | 2553.3 | 3500.03 | 3536.9 | 3545.09 | lg_overload=12934 |  | 2.6 | false |
| query/pk-range | 2600 (< 2800) | knee | 2400 | 2399.95 | 5.56 | 14.72 | 19.39 |  |  | 2.51 | true |
| query/pk-range | 2600 (< 2800) | knee | 2800 | 2625.95 | 2594.82 | 3549.18 | 3555.33 | lg_overload=3476 |  | 2.53 | false |
| query/pk-range | 2600 (< 2800) | knee | 2600 | 2599.95 | 7.11 | 32.4 | 34.98 |  |  | 2.53 | true |
| scan/full | 13.06 (< 14.25) | fixed | 2.38 | 2.37 | 307.97 | 1686.53 | 1686.53 |  |  | 355.9 | true |
| scan/full | 13.06 (< 14.25) | fixed | 4.75 | 4.73 | 349.95 | 382.98 | 385.02 |  |  | 338 | true |
| scan/full | 13.06 (< 14.25) | fixed | 7.13 | 7.1 | 411.9 | 944.64 | 1027.07 |  |  | 381.98 | true |
| scan/full | 13.06 (< 14.25) | knee | 9.5 | 9.5 | 706.56 | 980.99 | 1003.01 |  |  | 513.38 | true |
| scan/full | 13.06 (< 14.25) | knee | 19 | 19 | 28934.14 | 31965.18 | 31981.57 |  |  | 349.23 | false |
| scan/full | 13.06 (< 14.25) | knee | 14.25 | 14.25 | 1235.97 | 3368.96 | 3405.82 |  |  | 504.93 | false |
| scan/full | 13.06 (< 14.25) | knee | 11.88 | 11.9 | 537.6 | 592.38 | 614.91 |  |  | 460.5 | true |
| scan/full | 13.06 (< 14.25) | knee | 13.06 | 13.05 | 616.96 | 680.45 | 681.98 |  |  | 483.06 | true |
| txn/twi-hotset | 1275 (< 1350) | fixed | 300 | 300 | 4.94 | 7.12 | 33.41 |  |  | 6.71 | true |
| txn/twi-hotset | 1275 (< 1350) | fixed | 600 | 600 | 5.55 | 11.85 | 37.06 |  |  | 4.53 | true |
| txn/twi-hotset | 1275 (< 1350) | fixed | 900 | 900 | 6.37 | 23.63 | 41.12 |  |  | 3.59 | true |
| txn/twi-hotset | 1275 (< 1350) | knee | 1200 | 1200 | 10.58 | 40.64 | 57.06 |  |  | 2.8 | true |
| txn/twi-hotset | 1275 (< 1350) | knee | 2400 | 1380.85 | 4065.28 | 5001.22 | 5005.31 | lg_overload=7514 timeout=6881 transport=5987 |  | 2.44 | false |
| txn/twi-hotset | 1275 (< 1350) | knee | 1800 | 1519.2 | 4130.81 | 5001.22 | 5005.31 | lg_overload=787 timeout=2609 transport=2220 |  | 2.17 | false |
| txn/twi-hotset | 1275 (< 1350) | knee | 1500 | 1499.95 | 2213.89 | 3018.75 | 3045.38 |  |  | 2.18 | false |
| txn/twi-hotset | 1275 (< 1350) | knee | 1350 | 1350 | 1755.14 | 3153.92 | 3182.59 |  |  | 2.25 | false |
| txn/twi-hotset | 1275 (< 1350) | knee | 1275 | 1275 | 15.14 | 51.39 | 69.76 |  |  | 2.57 | true |
