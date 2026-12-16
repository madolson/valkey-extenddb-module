# postgres full

Started 2026-11-30T11:32:53Z, wall 1932 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"everysec","postgres_synchronous_commit":"off","postgres_fsync":"on","image":"public.ecr.aws/docker/library/postgres:16.10-bookworm@sha256:38471f330eb885e04de130b768d6db4e10469e2311879c7e5c699f6d2d8a1c74"}

Uptime before:  11:32:53 up 15 days,  9:10,  0 users,  load average: 10.79, 8.30, 8.31
Uptime after:  12:05:05 up 15 days,  9:42,  0 users,  load average: 12.51, 11.42, 11.03

Storage per kv item (1 KB value): 1213 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | 6375 (< 6750) | fixed | 1500 | 1499.97 | 1.78 | 2.93 | 4.01 |  | ccf=33982 | 0.65 | true |
| cond/put-contention | 6375 (< 6750) | fixed | 3000 | 2999.93 | 1.54 | 3.09 | 6.1 |  | ccf=67864 | 0.65 | true |
| cond/put-contention | 6375 (< 6750) | fixed | 4500 | 4499.9 | 1.82 | 5.38 | 7.67 |  | ccf=101829 | 0.59 | true |
| cond/put-contention | 6375 (< 6750) | knee | 6000 | 5999.6 | 3.03 | 13.98 | 18.38 |  | ccf=90480 | 0.53 | true |
| cond/put-contention | 6375 (< 6750) | knee | 12000 | 5798.5 | 1400.83 | 1475.58 | 1483.78 | lg_overload=124028 | ccf=64951 | 0.66 | false |
| cond/put-contention | 6375 (< 6750) | knee | 9000 | 6161.65 | 1331.2 | 1396.74 | 1409.02 | lg_overload=56763 | ccf=81129 | 0.63 | false |
| cond/put-contention | 6375 (< 6750) | knee | 7500 | 6576.25 | 1282.05 | 1348.61 | 1355.78 | lg_overload=18473 | ccf=95131 | 0.59 | false |
| cond/put-contention | 6375 (< 6750) | knee | 6750 | 6749.8 | 28.91 | 143.23 | 148.74 |  | ccf=101779 | 0.55 | false |
| cond/put-contention | 6375 (< 6750) | knee | 6375 | 6374.95 | 4.66 | 22.67 | 30.13 |  | ccf=96125 | 0.54 | true |
| gsi/query | 400 (< 425) | fixed | 100 | 100 | 16.98 | 19.41 | 22.3 |  |  | 7.41 | true |
| gsi/query | 400 (< 425) | fixed | 200 | 200 | 16.8 | 19.45 | 28.46 |  |  | 7.18 | true |
| gsi/query | 400 (< 425) | fixed | 300 | 300 | 16.86 | 19.3 | 22.82 |  |  | 6.77 | true |
| gsi/query | 400 (< 425) | knee | 400 | 400 | 16.86 | 19.36 | 22.8 |  |  | 6.59 | true |
| gsi/query | 400 (< 425) | knee | 800 | 598.65 | 21.54 | 219.39 | 1944.58 | gsi_not_visible=4027 |  | 5.86 | false |
| gsi/query | 400 (< 425) | knee | 600 | 2.3 | 1569.79 | 2551.81 | 2551.81 | gsi_not_visible=11954 |  | 1933.64 | false |
| gsi/query | 400 (< 425) | knee | 500 | 3.6 | 1386.5 | 2406.4 | 2406.4 | gsi_not_visible=9928 |  | 1203.99 | false |
| gsi/query | 400 (< 425) | knee | 450 | 0 | - | - | - | gsi_not_visible=9000 |  | - | false |
| gsi/query | 400 (< 425) | knee | 425 | 4.35 | 1388.54 | 2336.77 | 2336.77 | gsi_not_visible=8413 |  | 936.05 | false |
| kv/getitem-1kb | 18000 (< 19000) | fixed | 4000 | 3999.83 | 1.44 | 2.55 | 6.44 |  |  | 0.32 | true |
| kv/getitem-1kb | 18000 (< 19000) | fixed | 8000 | 7999.6 | 1.7 | 3.47 | 6.96 |  |  | 0.27 | true |
| kv/getitem-1kb | 18000 (< 19000) | fixed | 12000 | 11999.77 | 1.73 | 7.71 | 11.18 |  |  | 0.26 | true |
| kv/getitem-1kb | 18000 (< 19000) | knee | 16000 | 15998.65 | 2.38 | 33.89 | 39.84 |  |  | 0.25 | true |
| kv/getitem-1kb | 18000 (< 19000) | knee | 32000 | 19025.2 | 430.85 | 502.02 | 518.91 | lg_overload=259457 |  | 0.26 | false |
| kv/getitem-1kb | 18000 (< 19000) | knee | 24000 | 19240.75 | 421.38 | 517.38 | 541.7 | lg_overload=95170 |  | 0.26 | false |
| kv/getitem-1kb | 18000 (< 19000) | knee | 20000 | 19148.6 | 376.58 | 517.89 | 534.02 | lg_overload=17010 |  | 0.26 | false |
| kv/getitem-1kb | 18000 (< 19000) | knee | 18000 | 17999.6 | 4.04 | 71.17 | 83.9 |  |  | 0.25 | true |
| kv/getitem-1kb | 18000 (< 19000) | knee | 19000 | 18999.95 | 6.68 | 115.07 | 132.22 |  |  | 0.25 | false |
| kv/mixed-rw | 14000 (< 15000) | fixed | 4000 | 3999.83 | 1.63 | 3.13 | 7.45 |  |  | 0.38 | true |
| kv/mixed-rw | 14000 (< 15000) | fixed | 8000 | 7999.8 | 1.54 | 6.35 | 9.99 |  |  | 0.34 | true |
| kv/mixed-rw | 14000 (< 15000) | fixed | 12000 | 12000 | 2.22 | 61.5 | 86.85 |  |  | 0.32 | true |
| kv/mixed-rw | 14000 (< 15000) | knee | 16000 | 14387.85 | 568.83 | 632.32 | 643.58 | lg_overload=32236 |  | 0.34 | false |
| kv/mixed-rw | 14000 (< 15000) | knee | 14000 | 14000 | 3.53 | 67.65 | 79.1 |  |  | 0.32 | true |
| kv/mixed-rw | 14000 (< 15000) | knee | 15000 | 14999.95 | 5.12 | 147.84 | 156.54 |  |  | 0.32 | false |
| kv/putitem-1kb | 8312.5 (< 8750) | fixed | 1750 | 1749.93 | 1.77 | 6.08 | 9.49 |  |  | 1.69 | true |
| kv/putitem-1kb | 8312.5 (< 8750) | fixed | 3500 | 3499.93 | 1.72 | 3.16 | 6.97 |  |  | 0.55 | true |
| kv/putitem-1kb | 8312.5 (< 8750) | fixed | 5250 | 5249.93 | 1.82 | 4.6 | 7.82 |  |  | 0.49 | true |
| kv/putitem-1kb | 8312.5 (< 8750) | knee | 7000 | 6999.85 | 2.18 | 11.9 | 21.23 |  |  | 0.48 | true |
| kv/putitem-1kb | 8312.5 (< 8750) | knee | 14000 | 9632.55 | 848.9 | 899.58 | 911.36 | lg_overload=87338 |  | 0.48 | false |
| kv/putitem-1kb | 8312.5 (< 8750) | knee | 10500 | 9670.6 | 856.58 | 934.4 | 947.71 | lg_overload=16580 |  | 0.47 | false |
| kv/putitem-1kb | 8312.5 (< 8750) | knee | 8750 | 8749.95 | 7.06 | 120.38 | 129.02 |  |  | 0.46 | false |
| kv/putitem-1kb | 8312.5 (< 8750) | knee | 7875 | 7874.85 | 3.02 | 32.99 | 43.9 |  |  | 0.47 | true |
| kv/putitem-1kb | 8312.5 (< 8750) | knee | 8312.5 | 8312.25 | 8.06 | 59.84 | 65.18 |  |  | 0.47 | true |
| kv/updateitem-1kb | 5046.88 (< 5312.5) | fixed | 1062.5 | 1062.47 | 1.79 | 3.09 | 3.71 |  |  | 0.76 | true |
| kv/updateitem-1kb | 5046.88 (< 5312.5) | fixed | 2125 | 2125 | 1.67 | 3.21 | 3.84 |  |  | 0.75 | true |
| kv/updateitem-1kb | 5046.88 (< 5312.5) | fixed | 3187.5 | 3187.37 | 1.64 | 3.41 | 4.5 |  |  | 0.73 | true |
| kv/updateitem-1kb | 5046.88 (< 5312.5) | knee | 4250 | 4249.8 | 2.49 | 9.39 | 13.06 |  |  | 0.68 | true |
| kv/updateitem-1kb | 5046.88 (< 5312.5) | knee | 8500 | 5705 | 1430.53 | 1661.95 | 1689.6 | lg_overload=55892 |  | 0.7 | false |
| kv/updateitem-1kb | 5046.88 (< 5312.5) | knee | 6375 | 5800.35 | 1425.41 | 1790.98 | 1818.62 | lg_overload=11488 |  | 0.69 | false |
| kv/updateitem-1kb | 5046.88 (< 5312.5) | knee | 5312.5 | 5312.45 | 569.34 | 719.87 | 724.99 |  |  | 0.73 | false |
| kv/updateitem-1kb | 5046.88 (< 5312.5) | knee | 4781.25 | 4781.05 | 4.28 | 23.15 | 35.55 |  |  | 0.67 | true |
| kv/updateitem-1kb | 5046.88 (< 5312.5) | knee | 5046.88 | 5046.9 | 6.94 | 41.5 | 48.03 |  |  | 0.67 | true |
| query/pk-range | 2200 (< 2400) | fixed | 400 | 400 | 3.51 | 5.04 | 5.34 |  |  | 2.47 | true |
| query/pk-range | 2200 (< 2400) | fixed | 800 | 800 | 4.01 | 5.34 | 7.74 |  |  | 2.47 | true |
| query/pk-range | 2200 (< 2400) | fixed | 1200 | 1200 | 4.03 | 8.09 | 10.62 |  |  | 2.53 | true |
| query/pk-range | 2200 (< 2400) | knee | 1600 | 1600 | 4.3 | 9.14 | 12.02 |  |  | 2.53 | true |
| query/pk-range | 2200 (< 2400) | knee | 3200 | 2481.15 | 3553.28 | 3670.02 | 3676.16 | lg_overload=14374 |  | 2.66 | false |
| query/pk-range | 2200 (< 2400) | knee | 2400 | 2399.9 | 6.78 | 489.22 | 507.9 |  |  | 2.58 | false |
| query/pk-range | 2200 (< 2400) | knee | 2000 | 1999.9 | 4.98 | 11.84 | 15.48 |  |  | 2.55 | true |
| query/pk-range | 2200 (< 2400) | knee | 2200 | 2200 | 5.4 | 12.62 | 16.22 |  |  | 2.59 | true |
| scan/full | 13.06 (< 14.25) | fixed | 2.38 | 2.37 | 310.53 | 326.4 | 326.4 |  |  | 323.9 | true |
| scan/full | 13.06 (< 14.25) | fixed | 4.75 | 4.73 | 347.9 | 377.86 | 393.47 |  |  | 337.35 | true |
| scan/full | 13.06 (< 14.25) | fixed | 7.13 | 7.1 | 410.62 | 612.35 | 648.19 |  |  | 382.28 | true |
| scan/full | 13.06 (< 14.25) | knee | 9.5 | 9.5 | 458.75 | 630.27 | 666.11 |  |  | 418.16 | true |
| scan/full | 13.06 (< 14.25) | knee | 19 | 19 | 24920.06 | 27721.73 | 27803.65 |  |  | 370.11 | false |
| scan/full | 13.06 (< 14.25) | knee | 14.25 | 14.25 | 1494.02 | 3717.12 | 3735.55 |  |  | 499.23 | false |
| scan/full | 13.06 (< 14.25) | knee | 11.88 | 11.9 | 525.31 | 573.44 | 596.48 |  |  | 455.05 | true |
| scan/full | 13.06 (< 14.25) | knee | 13.06 | 13.05 | 598.02 | 658.43 | 675.33 |  |  | 477.27 | true |
| txn/twi-hotset | 825 (< 900) | fixed | 300 | 300 | 3.91 | 6.43 | 17.14 |  |  | 10.89 | true |
| txn/twi-hotset | 825 (< 900) | fixed | 600 | 600 | 4.38 | 6.37 | 9.02 |  |  | 5.7 | true |
| txn/twi-hotset | 825 (< 900) | fixed | 900 | 900 | 6.48 | 130.43 | 195.71 |  |  | 6.08 | false |
| txn/twi-hotset | 825 (< 900) | knee | 750 | 750 | 4.82 | 16.62 | 26.08 |  |  | 7.35 | true |
| txn/twi-hotset | 825 (< 900) | knee | 825 | 825 | 5.35 | 8.45 | 11.78 |  |  | 4.1 | true |
