# pathhash full

Started 2026-11-20T20:57:26Z, wall 2048 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"everysec","valkey_appendonly":"yes","valkey_appendfsync":"everysec","valkey_version":"255.255.255","layout":"pathhash"}

Uptime before:  20:57:26 up 5 days, 18:34,  0 users,  load average: 4.70, 4.41, 5.66
Uptime after:  21:31:34 up 5 days, 19:08,  0 users,  load average: 4.57, 4.35, 5.37

Storage per kv item (1 KB value): 1327 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | 24000 (< 30000) | fixed | 1500 | 1500 | 1.31 | 2.2 | 2.94 |  | ccf=33982 | 0.26 | true |
| cond/put-contention | 24000 (< 30000) | fixed | 3000 | 2999.9 | 1.36 | 2.25 | 2.52 |  | ccf=67863 | 0.27 | true |
| cond/put-contention | 24000 (< 30000) | fixed | 4500 | 4499.93 | 1.5 | 2.6 | 2.78 |  | ccf=101830 | 0.26 | true |
| cond/put-contention | 24000 (< 30000) | knee | 6000 | 5999.5 | 1.8 | 2.89 | 3.08 |  | ccf=90478 | 0.24 | true |
| cond/put-contention | 24000 (< 30000) | knee | 12000 | 11999.75 | 1.75 | 3.33 | 6.64 |  | ccf=180962 | 0.21 | true |
| cond/put-contention | 24000 (< 30000) | knee | 24000 | 23999.95 | 1.73 | 7.89 | 17.82 |  | ccf=361954 | 0.2 | true |
| cond/put-contention | 24000 (< 30000) | knee | 48000 | 36762.4 | 250.24 | 343.3 | 390.4 | lg_overload=224707 | ccf=506250 | 0.2 | false |
| cond/put-contention | 24000 (< 30000) | knee | 36000 | 33607.2 | 268.03 | 402.43 | 528.9 | lg_overload=47823 | ccf=496289 | 0.22 | false |
| cond/put-contention | 24000 (< 30000) | knee | 30000 | 29999.9 | 2.11 | 120.38 | 147.71 |  | ccf=452399 | 0.22 | false |
| gsi/query | 6400 (< 12800) | fixed | 100 | 100 | 2.65 | 3.95 | 4.22 |  |  | 1.53 | true |
| gsi/query | 6400 (< 12800) | fixed | 200 | 200 | 2.2 | 3.55 | 3.69 |  |  | 1.38 | true |
| gsi/query | 6400 (< 12800) | fixed | 300 | 300 | 2.35 | 3.62 | 4.11 |  |  | 1.24 | true |
| gsi/query | 6400 (< 12800) | knee | 400 | 400 | 2.05 | 2.71 | 3.05 |  |  | 1.2 | true |
| gsi/query | 6400 (< 12800) | knee | 800 | 800 | 1.71 | 3.15 | 3.59 |  |  | 1.13 | true |
| gsi/query | 6400 (< 12800) | knee | 1600 | 1600 | 2.07 | 2.7 | 2.98 |  |  | 1.15 | true |
| gsi/query | 6400 (< 12800) | knee | 3200 | 3200 | 2.38 | 8.74 | 13.15 |  |  | 1.06 | true |
| gsi/query | 6400 (< 12800) | knee | 6400 | 6399.95 | 3.69 | 12.08 | 15.12 |  |  | 0.87 | true |
| gsi/query | 6400 (< 12800) | knee | 12800 | 9295.8 | 863.74 | 1041.41 | 1073.15 | lg_overload=70076 |  | 0.75 | false |
| kv/getitem-1kb | 56000 (< 60000) | fixed | 4000 | 3999.9 | 1.34 | 2.24 | 3.01 |  |  | 0.21 | true |
| kv/getitem-1kb | 56000 (< 60000) | fixed | 8000 | 7999.9 | 1.46 | 2.51 | 11.5 |  |  | 0.19 | true |
| kv/getitem-1kb | 56000 (< 60000) | fixed | 12000 | 11999.33 | 1.78 | 2.93 | 3.1 |  |  | 0.16 | true |
| kv/getitem-1kb | 56000 (< 60000) | knee | 16000 | 15999.7 | 1.79 | 3.2 | 3.74 |  |  | 0.15 | true |
| kv/getitem-1kb | 56000 (< 60000) | knee | 32000 | 31998.45 | 1.74 | 3.88 | 8.72 |  |  | 0.15 | true |
| kv/getitem-1kb | 56000 (< 60000) | knee | 64000 | 52388.3 | 142.59 | 320.26 | 370.69 | lg_overload=232208 |  | 0.14 | false |
| kv/getitem-1kb | 56000 (< 60000) | knee | 48000 | 47999.95 | 1.96 | 3.64 | 8.03 |  |  | 0.15 | true |
| kv/getitem-1kb | 56000 (< 60000) | knee | 56000 | 55999.3 | 2.67 | 4.93 | 13.57 |  |  | 0.13 | true |
| kv/getitem-1kb | 56000 (< 60000) | knee | 60000 | 57602.35 | 13.05 | 228.35 | 257.92 | lg_overload=47894 |  | 0.13 | false |
| kv/mixed-rw | 36000 (< 40000) | fixed | 4000 | 3999.9 | 1.36 | 2.24 | 2.62 |  |  | 0.22 | true |
| kv/mixed-rw | 36000 (< 40000) | fixed | 8000 | 7999.87 | 1.69 | 2.82 | 3.04 |  |  | 0.2 | true |
| kv/mixed-rw | 36000 (< 40000) | fixed | 12000 | 11999.3 | 1.73 | 3.26 | 4.34 |  |  | 0.18 | true |
| kv/mixed-rw | 36000 (< 40000) | knee | 16000 | 15999.9 | 1.7 | 3.35 | 9.02 |  |  | 0.17 | true |
| kv/mixed-rw | 36000 (< 40000) | knee | 32000 | 31998.15 | 1.7 | 4.73 | 13.97 |  |  | 0.16 | true |
| kv/mixed-rw | 36000 (< 40000) | knee | 64000 | 46576.7 | 161.15 | 356.1 | 397.31 | lg_overload=348446 |  | 0.16 | false |
| kv/mixed-rw | 36000 (< 40000) | knee | 48000 | 44756.4 | 175.87 | 331.26 | 371.2 | lg_overload=64851 |  | 0.16 | false |
| kv/mixed-rw | 36000 (< 40000) | knee | 40000 | 39999.4 | 1.92 | 105.02 | 163.58 |  |  | 0.16 | false |
| kv/mixed-rw | 36000 (< 40000) | knee | 36000 | 35998.7 | 1.75 | 4.58 | 14.82 |  |  | 0.16 | true |
| kv/putitem-1kb | 35000 (< 42000) | fixed | 1750 | 1749.97 | 1.25 | 2.57 | 3.63 |  |  | 0.25 | true |
| kv/putitem-1kb | 35000 (< 42000) | fixed | 3500 | 3499.9 | 1.39 | 2.33 | 2.96 |  |  | 0.24 | true |
| kv/putitem-1kb | 35000 (< 42000) | fixed | 5250 | 5249.7 | 1.69 | 2.78 | 4.16 |  |  | 0.23 | true |
| kv/putitem-1kb | 35000 (< 42000) | knee | 7000 | 6999.6 | 1.77 | 3.13 | 14.46 |  |  | 0.23 | true |
| kv/putitem-1kb | 35000 (< 42000) | knee | 14000 | 13999.7 | 1.62 | 3.59 | 15.34 |  |  | 0.2 | true |
| kv/putitem-1kb | 35000 (< 42000) | knee | 28000 | 27999.45 | 1.98 | 21.66 | 28.11 |  |  | 0.18 | true |
| kv/putitem-1kb | 35000 (< 42000) | knee | 56000 | 39080.1 | 203.01 | 368.13 | 422.4 | lg_overload=338346 |  | 0.18 | false |
| kv/putitem-1kb | 35000 (< 42000) | knee | 42000 | 36959.85 | 218.75 | 386.82 | 430.85 | lg_overload=100769 |  | 0.19 | false |
| kv/putitem-1kb | 35000 (< 42000) | knee | 35000 | 34999.6 | 2.19 | 32.61 | 48.83 |  |  | 0.18 | true |
| kv/updateitem-1kb | 29750 (< 34000) | fixed | 1062.5 | 1062.47 | 1.33 | 2.16 | 2.46 |  |  | 0.38 | true |
| kv/updateitem-1kb | 29750 (< 34000) | fixed | 2125 | 2124.9 | 1.36 | 2.23 | 2.44 |  |  | 0.33 | true |
| kv/updateitem-1kb | 29750 (< 34000) | fixed | 3187.5 | 3187.47 | 1.42 | 2.41 | 3.22 |  |  | 0.33 | true |
| kv/updateitem-1kb | 29750 (< 34000) | knee | 4250 | 4249.65 | 1.65 | 2.78 | 3.04 |  |  | 0.31 | true |
| kv/updateitem-1kb | 29750 (< 34000) | knee | 8500 | 8499.75 | 1.72 | 3.36 | 79.87 |  |  | 0.28 | true |
| kv/updateitem-1kb | 29750 (< 34000) | knee | 17000 | 16999.55 | 1.68 | 8.12 | 15.26 |  |  | 0.25 | true |
| kv/updateitem-1kb | 29750 (< 34000) | knee | 34000 | 29961.95 | 267.26 | 452.35 | 545.28 | lg_overload=80753 |  | 0.24 | false |
| kv/updateitem-1kb | 29750 (< 34000) | knee | 25500 | 25498.8 | 2.43 | 73.98 | 105.02 |  |  | 0.26 | true |
| kv/updateitem-1kb | 29750 (< 34000) | knee | 29750 | 29749.7 | 2.62 | 32.46 | 51.65 |  |  | 0.23 | true |
| query/pk-range | 1600 (< 1700) | fixed | 400 | 400 | 5.54 | 7.12 | 7.87 |  |  | 2.98 | true |
| query/pk-range | 1600 (< 1700) | fixed | 800 | 800 | 5.82 | 9.49 | 213.63 |  |  | 3.26 | true |
| query/pk-range | 1600 (< 1700) | fixed | 1200 | 1199.97 | 5.92 | 7.97 | 8.78 |  |  | 3.3 | true |
| query/pk-range | 1600 (< 1700) | knee | 1600 | 1599.95 | 8.3 | 12.34 | 16.27 |  |  | 3.48 | true |
| query/pk-range | 1600 (< 1700) | knee | 3200 | 1802.2 | 4751.36 | 5206.02 | 5386.24 | lg_overload=27953 |  | 3.69 | false |
| query/pk-range | 1600 (< 1700) | knee | 2400 | 1902.45 | 4694.02 | 4947.97 | 5017.6 | lg_overload=9949 |  | 3.52 | false |
| query/pk-range | 1600 (< 1700) | knee | 2000 | 1921.3 | 3543.04 | 4972.54 | 5083.14 | lg_overload=1574 |  | 3.51 | false |
| query/pk-range | 1600 (< 1700) | knee | 1800 | 1799.95 | 1468.42 | 2572.29 | 2725.89 |  |  | 3.84 | false |
| query/pk-range | 1600 (< 1700) | knee | 1700 | 1700 | 807.94 | 1681.41 | 1955.84 |  |  | 4.33 | false |
| scan/full | 2.52 (< 2.67) | fixed | 2.38 | 2.37 | 932.86 | 1092.61 | 1092.61 |  |  | 623.24 | true |
| scan/full | 2.52 (< 2.67) | fixed | 4.75 | 4.73 | 1130.49 | 1197.06 | 1217.54 |  |  | 854.58 | false |
| scan/full | 2.52 (< 2.67) | fixed | 7.13 | 7.1 | 3047.42 | 3489.79 | 3567.62 |  |  | 950.33 | false |
| scan/full | 2.52 (< 2.67) | knee | 3.56 | 3.55 | 1061.89 | 1190.91 | 1190.91 |  |  | 790.99 | false |
| scan/full | 2.52 (< 2.67) | knee | 2.97 | 3 | 1006.59 | 1126.4 | 1126.4 |  |  | 725.67 | false |
| scan/full | 2.52 (< 2.67) | knee | 2.67 | 2.65 | 1004.54 | 1091.58 | 1091.58 |  |  | 700.19 | false |
| scan/full | 2.52 (< 2.67) | knee | 2.52 | 2.5 | 972.29 | 1057.79 | 1057.79 |  |  | 674.8 | true |
| txn/twi-hotset | 4200 (< 4500) | fixed | 300 | 300 | 1.86 | 3.17 | 3.28 |  |  | 1.09 | true |
| txn/twi-hotset | 4200 (< 4500) | fixed | 600 | 600 | 1.74 | 3.21 | 3.42 |  |  | 1.04 | true |
| txn/twi-hotset | 4200 (< 4500) | fixed | 900 | 899.97 | 1.67 | 3.05 | 4.06 |  |  | 0.96 | true |
| txn/twi-hotset | 4200 (< 4500) | knee | 1200 | 1199.9 | 1.62 | 3.26 | 3.54 |  |  | 0.92 | true |
| txn/twi-hotset | 4200 (< 4500) | knee | 2400 | 2399.9 | 1.62 | 3.39 | 13.33 |  |  | 0.89 | true |
| txn/twi-hotset | 4200 (< 4500) | knee | 4800 | 2301.35 | 2.51 | 4886.53 | 4993.02 | lg_overload=26912 timeout=12694 transport=10363 |  | 2.4 | false |
| txn/twi-hotset | 4200 (< 4500) | knee | 3600 | 3599.9 | 1.83 | 4.99 | 18.99 |  |  | 0.89 | true |
| txn/twi-hotset | 4200 (< 4500) | knee | 4200 | 4199.95 | 2 | 11.64 | 43.23 |  |  | 0.88 | true |
| txn/twi-hotset | 4200 (< 4500) | knee | 4500 | 2737.75 | 2.16 | 4386.81 | 4943.87 | lg_overload=18996 timeout=6673 transport=9574 |  | 1.79 | false |
