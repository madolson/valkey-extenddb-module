# postgres full

Started 2026-11-20T02:24:42Z, wall 3672 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"default","postgres_synchronous_commit":"on","postgres_fsync":"on","image":"public.ecr.aws/docker/library/postgres:16.10-bookworm@sha256:38471f330eb885e04de130b768d6db4e10469e2311879c7e5c699f6d2d8a1c74"}

Uptime before:  02:24:42 up 5 days, 1 min,  0 users,  load average: 0.20, 0.59, 1.14
Uptime after:  03:25:54 up 5 days,  1:03,  0 users,  load average: 8.17, 9.17, 9.76

Storage per kv item (1 KB value): 1214 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | 6000 (< 6500) | knee | 2000 | 2000 | 2.09 | 4.59 | 5.14 |  | ccf=45250 | 0.63 | true |
| cond/put-contention | 6000 (< 6500) | knee | 4000 | 4000 | 1.79 | 5.02 | 6.61 |  | ccf=90485 | 0.59 | true |
| cond/put-contention | 6000 (< 6500) | knee | 8000 | 7025.53 | 1188.86 | 1277.95 | 1286.14 | lg_overload=29227 | ccf=152526 | 0.59 | false |
| cond/put-contention | 6000 (< 6500) | knee | 6000 | 5999.83 | 3.56 | 13.58 | 26.42 |  | ccf=135722 | 0.58 | true |
| cond/put-contention | 6000 (< 6500) | knee | 7000 | 7000 | 56.1 | 184.58 | 194.3 |  | ccf=158336 | 0.58 | false |
| cond/put-contention | 6000 (< 6500) | knee | 6500 | 5168.1 | 1367.04 | 3213.31 | 3303.42 | lg_overload=39949 | ccf=110840 | 0.6 | false |
| cond/put-contention | 6000 (< 6500) | fixed | 1500 | 1500 | 2.04 | 5.02 | 109.95 |  | ccf=67875 | 0.67 | true |
| cond/put-contention | 6000 (< 6500) | fixed | 3000 | 3000 | 1.93 | 4.79 | 5.47 |  | ccf=135729 | 0.63 | true |
| cond/put-contention | 6000 (< 6500) | fixed | 4500 | 4499.97 | 2.1 | 6.82 | 9.83 |  | ccf=203583 | 0.58 | true |
| gsi/query | 400 (< 425) | knee | 400 | 400 | 18 | 20.69 | 40.06 |  |  | 5.76 | true |
| gsi/query | 400 (< 425) | knee | 800 | 91.8 | 22.5 | 2494.46 | 2641.92 | gsi_not_visible=21246 |  | 53.14 | false |
| gsi/query | 400 (< 425) | knee | 600 | 2.83 | 1505.28 | 2762.75 | 2762.75 | gsi_not_visible=17915 |  | 1887.36 | false |
| gsi/query | 400 (< 425) | knee | 500 | 2.57 | 1314.82 | 2363.39 | 2363.39 | gsi_not_visible=14923 |  | 1867.69 | false |
| gsi/query | 400 (< 425) | knee | 450 | 2.97 | 1312.77 | 2357.25 | 2357.25 | gsi_not_visible=13411 |  | 1602.76 | false |
| gsi/query | 400 (< 425) | knee | 425 | 16.9 | 1044.99 | 2287.61 | 2304 | gsi_not_visible=12243 |  | 278.81 | false |
| gsi/query | 400 (< 425) | fixed | 100 | 12.25 | 1063.94 | 2055.17 | 2074.62 | gsi_not_visible=5265 |  | 367.12 | false |
| gsi/query | 400 (< 425) | fixed | 200 | 5.1 | 1609.73 | 2099.2 | 2117.63 | gsi_not_visible=11694 |  | 900.09 | false |
| gsi/query | 400 (< 425) | fixed | 300 | 11.38 | 1524.74 | 2166.78 | 2234.37 | gsi_not_visible=17317 |  | 404.18 | false |
| kv/getitem-1kb | 16000 (< 20000) | knee | 2000 | 2000 | 1.31 | 2.22 | 2.8 |  |  | 0.33 | true |
| kv/getitem-1kb | 16000 (< 20000) | knee | 4000 | 4000 | 1.39 | 2.28 | 2.43 |  |  | 0.31 | true |
| kv/getitem-1kb | 16000 (< 20000) | knee | 8000 | 7999.9 | 1.76 | 2.96 | 3.2 |  |  | 0.27 | true |
| kv/getitem-1kb | 16000 (< 20000) | knee | 16000 | 15999.73 | 1.72 | 10.98 | 23.5 |  |  | 0.25 | true |
| kv/getitem-1kb | 16000 (< 20000) | knee | 32000 | 20498.43 | 395.78 | 473.86 | 485.63 | lg_overload=345047 |  | 0.27 | false |
| kv/getitem-1kb | 16000 (< 20000) | knee | 24000 | 19400.87 | 417.28 | 548.86 | 570.37 | lg_overload=137973 |  | 0.27 | false |
| kv/getitem-1kb | 16000 (< 20000) | knee | 20000 | 19999.57 | 180.22 | 245.25 | 268.29 |  |  | 0.27 | false |
| kv/getitem-1kb | 16000 (< 20000) | fixed | 4000 | 4000 | 1.43 | 2.38 | 2.57 |  |  | 0.32 | true |
| kv/getitem-1kb | 16000 (< 20000) | fixed | 8000 | 7999.77 | 1.74 | 3.02 | 3.35 |  |  | 0.28 | true |
| kv/getitem-1kb | 16000 (< 20000) | fixed | 12000 | 11999.87 | 1.67 | 4.59 | 7.63 |  |  | 0.26 | true |
| kv/mixed-rw | 16000 (< 20000) | knee | 2000 | 1999.93 | 1.56 | 12.35 | 34.08 |  |  | 0.41 | true |
| kv/mixed-rw | 16000 (< 20000) | knee | 4000 | 4000 | 1.6 | 4.49 | 7.64 |  |  | 0.38 | true |
| kv/mixed-rw | 16000 (< 20000) | knee | 8000 | 7999.93 | 1.77 | 5.09 | 18.05 |  |  | 0.34 | true |
| kv/mixed-rw | 16000 (< 20000) | knee | 16000 | 15999.63 | 7.96 | 69.18 | 89.54 |  |  | 0.32 | true |
| kv/mixed-rw | 16000 (< 20000) | knee | 32000 | 16799.07 | 486.14 | 538.11 | 552.45 | lg_overload=456025 |  | 0.34 | false |
| kv/mixed-rw | 16000 (< 20000) | knee | 24000 | 16669.3 | 488.45 | 553.47 | 583.17 | lg_overload=219904 |  | 0.35 | false |
| kv/mixed-rw | 16000 (< 20000) | knee | 20000 | 16762.03 | 487.17 | 527.87 | 536.06 | lg_overload=97122 |  | 0.35 | false |
| kv/mixed-rw | 16000 (< 20000) | fixed | 4000 | 3999.97 | 1.51 | 4.22 | 24.64 |  |  | 0.39 | true |
| kv/mixed-rw | 16000 (< 20000) | fixed | 8000 | 7999.82 | 1.89 | 47.3 | 83.01 |  |  | 0.34 | true |
| kv/mixed-rw | 16000 (< 20000) | fixed | 12000 | 11999.98 | 1.86 | 16.82 | 32.35 |  |  | 0.32 | true |
| kv/putitem-1kb | 7000 (< 7500) | knee | 2000 | 1999.97 | 2.76 | 9.28 | 29.7 |  |  | 1.33 | true |
| kv/putitem-1kb | 7000 (< 7500) | knee | 4000 | 3999.9 | 2.79 | 15.51 | 31.44 |  |  | 0.54 | true |
| kv/putitem-1kb | 7000 (< 7500) | knee | 8000 | 7470.83 | 1044.99 | 2174.98 | 2181.12 | lg_overload=15864 |  | 0.49 | false |
| kv/putitem-1kb | 7000 (< 7500) | knee | 6000 | 5999.93 | 3.83 | 31.38 | 38.4 |  |  | 0.51 | true |
| kv/putitem-1kb | 7000 (< 7500) | knee | 7000 | 6999.97 | 6.87 | 59.04 | 68.86 |  |  | 0.49 | true |
| kv/putitem-1kb | 7000 (< 7500) | knee | 7500 | 7499.77 | 456.45 | 702.98 | 709.63 |  |  | 0.49 | false |
| kv/putitem-1kb | 7000 (< 7500) | fixed | 1750 | 1749.98 | 2.69 | 4.6 | 23.39 |  |  | 0.59 | true |
| kv/putitem-1kb | 7000 (< 7500) | fixed | 3500 | 3499.95 | 2.76 | 9.51 | 29.1 |  |  | 0.55 | true |
| kv/putitem-1kb | 7000 (< 7500) | fixed | 5250 | 5249.97 | 3.22 | 22.53 | 31.49 |  |  | 0.51 | true |
| kv/updateitem-1kb | 4250 (< 4500) | knee | 2000 | 2000 | 3.45 | 5.18 | 27.89 |  |  | 0.77 | true |
| kv/updateitem-1kb | 4250 (< 4500) | knee | 4000 | 3999.97 | 3.93 | 25.66 | 33.15 |  |  | 0.71 | true |
| kv/updateitem-1kb | 4250 (< 4500) | knee | 8000 | 4972.1 | 1666.05 | 1719.3 | 1726.46 | lg_overload=90820 |  | 0.7 | false |
| kv/updateitem-1kb | 4250 (< 4500) | knee | 6000 | 5087.17 | 1667.07 | 1712.13 | 1718.27 | lg_overload=27383 |  | 0.69 | false |
| kv/updateitem-1kb | 4250 (< 4500) | knee | 5000 | 5000 | 574.46 | 835.58 | 841.73 |  |  | 0.71 | false |
| kv/updateitem-1kb | 4250 (< 4500) | knee | 4500 | 4500 | 40.26 | 232.96 | 242.05 |  |  | 0.73 | false |
| kv/updateitem-1kb | 4250 (< 4500) | knee | 4250 | 4249.87 | 5.02 | 32.14 | 46.14 |  |  | 0.7 | true |
| kv/updateitem-1kb | 4250 (< 4500) | fixed | 1062.5 | 1062.5 | 2.73 | 4.72 | 15.86 |  |  | 0.79 | true |
| kv/updateitem-1kb | 4250 (< 4500) | fixed | 2125 | 2125 | 3.51 | 366.59 | 514.56 |  |  | 0.78 | false |
| kv/updateitem-1kb | 4250 (< 4500) | fixed | 3187.5 | 3053.47 | 4.15 | 3938.3 | 4030.46 | lg_overload=8015 |  | 0.76 | false |
| query/pk-range | 1600 (< 1800) | knee | 400 | 400 | 4.29 | 5.64 | 6.31 |  |  | 2.83 | true |
| query/pk-range | 1600 (< 1800) | knee | 800 | 800 | 4.49 | 6.16 | 7.57 |  |  | 2.99 | true |
| query/pk-range | 1600 (< 1800) | knee | 1600 | 1600 | 5.15 | 23.97 | 138.88 |  |  | 3.13 | true |
| query/pk-range | 1600 (< 1800) | knee | 3200 | 2305.2 | 3758.08 | 3827.71 | 3833.86 | lg_overload=26843 |  | 2.82 | false |
| query/pk-range | 1600 (< 1800) | knee | 2400 | 2283.9 | 3225.6 | 3876.86 | 3880.96 | lg_overload=3480 |  | 2.85 | false |
| query/pk-range | 1600 (< 1800) | knee | 2000 | 1999.93 | 994.3 | 1131.52 | 1154.05 |  |  | 3.25 | false |
| query/pk-range | 1600 (< 1800) | knee | 1800 | 1799.97 | 545.79 | 602.11 | 604.67 |  |  | 3.63 | false |
| query/pk-range | 1600 (< 1800) | fixed | 400 | 400 | 4.5 | 6.11 | 6.86 |  |  | 3.01 | true |
| query/pk-range | 1600 (< 1800) | fixed | 800 | 800 | 4.51 | 6.24 | 8.09 |  |  | 3.03 | true |
| query/pk-range | 1600 (< 1800) | fixed | 1200 | 1200 | 4.47 | 8.5 | 103.68 |  |  | 2.95 | true |
| scan/full | 9.5 (< 10) | knee | 4 | 4 | 497.41 | 552.96 | 558.08 |  |  | 484.82 | true |
| scan/full | 9.5 (< 10) | knee | 8 | 8 | 699.9 | 754.18 | 769.54 |  |  | 627.32 | true |
| scan/full | 9.5 (< 10) | knee | 16 | 16 | 29229.06 | 33193.98 | 33275.9 |  |  | 437.12 | false |
| scan/full | 9.5 (< 10) | knee | 12 | 12 | 9625.6 | 13590.53 | 13656.06 |  |  | 585.09 | false |
| scan/full | 9.5 (< 10) | knee | 10 | 10 | 1506.3 | 2344.96 | 2385.92 |  |  | 700.57 | false |
| scan/full | 9.5 (< 10) | knee | 9 | 9 | 827.9 | 891.39 | 906.24 |  |  | 690.79 | true |
| scan/full | 9.5 (< 10) | knee | 9.5 | 9.5 | 903.68 | 1008.64 | 1033.21 |  |  | 702.77 | true |
| scan/full | 9.5 (< 10) | fixed | 2.38 | 2.38 | 458.75 | 479.74 | 482.3 |  |  | 460.16 | true |
| scan/full | 9.5 (< 10) | fixed | 4.75 | 4.75 | 572.42 | 625.66 | 655.87 |  |  | 540.58 | true |
| scan/full | 9.5 (< 10) | fixed | 7.13 | 7.12 | 697.86 | 763.9 | 794.11 |  |  | 632.42 | true |
| txn/twi-hotset | 1200 (< 1300) | knee | 400 | 400 | 5.22 | 13.58 | 104.9 |  |  | 5.34 | true |
| txn/twi-hotset | 1200 (< 1300) | knee | 800 | 799.97 | 6.12 | 17.26 | 35.94 |  |  | 3.82 | true |
| txn/twi-hotset | 1200 (< 1300) | knee | 1600 | 1599.93 | 2648.06 | 4296.7 | 4325.38 |  |  | 2.21 | false |
| txn/twi-hotset | 1200 (< 1300) | knee | 1200 | 1200 | 13.13 | 48.16 | 68.42 |  |  | 2.86 | true |
| txn/twi-hotset | 1200 (< 1300) | knee | 1400 | 1399.97 | 39.1 | 98.82 | 123.78 |  |  | 2.6 | false |
| txn/twi-hotset | 1200 (< 1300) | knee | 1300 | 1300 | 21.02 | 80.9 | 101.95 |  |  | 2.83 | false |
| txn/twi-hotset | 1200 (< 1300) | fixed | 300 | 300 | 5.26 | 8.57 | 30.16 |  |  | 6.69 | true |
| txn/twi-hotset | 1200 (< 1300) | fixed | 600 | 600 | 5.73 | 16.98 | 100.48 |  |  | 4.53 | true |
| txn/twi-hotset | 1200 (< 1300) | fixed | 900 | 900 | 6.79 | 20.56 | 39.14 |  |  | 3.65 | true |
