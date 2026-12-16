# hash-functions full

Started 2026-11-20T19:48:44Z, wall 2045 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"everysec","valkey_appendonly":"yes","valkey_appendfsync":"everysec","valkey_version":"255.255.255","layout":"hash-functions"}

Uptime before:  19:48:44 up 5 days, 17:25,  0 users,  load average: 3.82, 5.69, 3.41
Uptime after:  20:22:49 up 5 days, 18:00,  0 users,  load average: 7.25, 5.27, 5.77

Storage per kv item (1 KB value): 1436 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | 42000 (< 48000) | fixed | 1500 | 1499.93 | 1.26 | 2.57 | 2.95 |  | ccf=33981 | 0.24 | true |
| cond/put-contention | 42000 (< 48000) | fixed | 3000 | 3000 | 1.33 | 2.3 | 2.93 |  | ccf=67865 | 0.24 | true |
| cond/put-contention | 42000 (< 48000) | fixed | 4500 | 4500 | 1.42 | 2.53 | 2.89 |  | ccf=101831 | 0.23 | true |
| cond/put-contention | 42000 (< 48000) | knee | 6000 | 5999.9 | 1.52 | 2.74 | 3.04 |  | ccf=90486 | 0.22 | true |
| cond/put-contention | 42000 (< 48000) | knee | 12000 | 11999.5 | 1.69 | 3.12 | 3.65 |  | ccf=180958 | 0.19 | true |
| cond/put-contention | 42000 (< 48000) | knee | 24000 | 23997.9 | 1.66 | 4.05 | 11.29 |  | ccf=361915 | 0.18 | true |
| cond/put-contention | 42000 (< 48000) | knee | 48000 | 42675.85 | 142.59 | 780.8 | 1397.76 | lg_overload=106439 | ccf=620413 | 0.18 | false |
| cond/put-contention | 42000 (< 48000) | knee | 36000 | 35999.9 | 2.1 | 95.81 | 153.47 |  | ccf=542876 | 0.19 | true |
| cond/put-contention | 42000 (< 48000) | knee | 42000 | 41998.25 | 2.38 | 7.58 | 15.93 |  | ccf=633297 | 0.17 | true |
| gsi/query | 6400 (< 12800) | fixed | 100 | 100 | 2.61 | 3.94 | 4.29 |  |  | 1.51 | true |
| gsi/query | 6400 (< 12800) | fixed | 200 | 200 | 2.31 | 3.01 | 3.35 |  |  | 1.38 | true |
| gsi/query | 6400 (< 12800) | fixed | 300 | 300 | 2.34 | 3.63 | 4.1 |  |  | 1.27 | true |
| gsi/query | 6400 (< 12800) | knee | 400 | 400 | 2.05 | 2.74 | 3.6 |  |  | 1.17 | true |
| gsi/query | 6400 (< 12800) | knee | 800 | 799.95 | 1.76 | 3.18 | 3.81 |  |  | 1.12 | true |
| gsi/query | 6400 (< 12800) | knee | 1600 | 1599.95 | 2.04 | 2.68 | 2.88 |  |  | 1.12 | true |
| gsi/query | 6400 (< 12800) | knee | 3200 | 3199.85 | 2.36 | 8.49 | 13.62 |  |  | 1.04 | true |
| gsi/query | 6400 (< 12800) | knee | 6400 | 6400 | 3.61 | 12.15 | 14.94 |  |  | 0.86 | true |
| gsi/query | 6400 (< 12800) | knee | 12800 | 9679.6 | 839.68 | 1003.01 | 1088.51 | lg_overload=62401 |  | 0.73 | false |
| kv/getitem-1kb | 60000 (< 64000) | fixed | 4000 | 3999.97 | 1.33 | 2.39 | 3.05 |  |  | 0.21 | true |
| kv/getitem-1kb | 60000 (< 64000) | fixed | 8000 | 7999.93 | 1.47 | 2.46 | 7.83 |  |  | 0.18 | true |
| kv/getitem-1kb | 60000 (< 64000) | fixed | 12000 | 11999.6 | 1.66 | 2.81 | 2.97 |  |  | 0.16 | true |
| kv/getitem-1kb | 60000 (< 64000) | knee | 16000 | 15999.65 | 1.81 | 3.08 | 3.34 |  |  | 0.15 | true |
| kv/getitem-1kb | 60000 (< 64000) | knee | 32000 | 32000 | 1.74 | 3.77 | 7.65 |  |  | 0.15 | true |
| kv/getitem-1kb | 60000 (< 64000) | knee | 64000 | 55502.85 | 135.68 | 280.83 | 329.47 | lg_overload=169911 |  | 0.14 | false |
| kv/getitem-1kb | 60000 (< 64000) | knee | 48000 | 47998.7 | 1.93 | 4.28 | 10.78 |  |  | 0.15 | true |
| kv/getitem-1kb | 60000 (< 64000) | knee | 56000 | 55997.5 | 2.53 | 4.7 | 7.81 |  |  | 0.13 | true |
| kv/getitem-1kb | 60000 (< 64000) | knee | 60000 | 59998.45 | 5.7 | 11.58 | 14.7 |  |  | 0.12 | true |
| kv/mixed-rw | 44000 (< 48000) | fixed | 4000 | 4000 | 1.35 | 2.28 | 3.02 |  |  | 0.22 | true |
| kv/mixed-rw | 44000 (< 48000) | fixed | 8000 | 7999.93 | 1.56 | 2.69 | 3.3 |  |  | 0.2 | true |
| kv/mixed-rw | 44000 (< 48000) | fixed | 12000 | 11999.47 | 1.78 | 3.13 | 3.44 |  |  | 0.18 | true |
| kv/mixed-rw | 44000 (< 48000) | knee | 16000 | 15999.3 | 1.73 | 3.27 | 3.54 |  |  | 0.17 | true |
| kv/mixed-rw | 44000 (< 48000) | knee | 32000 | 31999.7 | 1.71 | 4.71 | 15.14 |  |  | 0.16 | true |
| kv/mixed-rw | 44000 (< 48000) | knee | 64000 | 48022.4 | 163.58 | 336.64 | 402.94 | lg_overload=319518 |  | 0.15 | false |
| kv/mixed-rw | 44000 (< 48000) | knee | 48000 | 47460.5 | 138.75 | 318.98 | 397.57 | lg_overload=10763 |  | 0.16 | false |
| kv/mixed-rw | 44000 (< 48000) | knee | 40000 | 39999.95 | 1.86 | 91.33 | 158.46 |  |  | 0.16 | true |
| kv/mixed-rw | 44000 (< 48000) | knee | 44000 | 43999.1 | 1.96 | 5.48 | 16.42 |  |  | 0.15 | true |
| kv/putitem-1kb | 35000 (< 42000) | fixed | 1750 | 1749.97 | 1.25 | 2.57 | 3.07 |  |  | 0.24 | true |
| kv/putitem-1kb | 35000 (< 42000) | fixed | 3500 | 3499.9 | 1.34 | 2.24 | 3.15 |  |  | 0.23 | true |
| kv/putitem-1kb | 35000 (< 42000) | fixed | 5250 | 5250 | 1.51 | 2.66 | 9.55 |  |  | 0.23 | true |
| kv/putitem-1kb | 35000 (< 42000) | knee | 7000 | 6999.7 | 1.85 | 2.91 | 7.12 |  |  | 0.21 | true |
| kv/putitem-1kb | 35000 (< 42000) | knee | 14000 | 13999.7 | 1.69 | 3.59 | 15.58 |  |  | 0.2 | true |
| kv/putitem-1kb | 35000 (< 42000) | knee | 28000 | 27999.2 | 1.77 | 14.1 | 23.22 |  |  | 0.18 | true |
| kv/putitem-1kb | 35000 (< 42000) | knee | 56000 | 41554.95 | 181.89 | 607.74 | 1679.36 | lg_overload=288838 |  | 0.17 | false |
| kv/putitem-1kb | 35000 (< 42000) | knee | 42000 | 39512.35 | 194.56 | 617.47 | 1815.55 | lg_overload=49724 |  | 0.18 | false |
| kv/putitem-1kb | 35000 (< 42000) | knee | 35000 | 34998.85 | 2.01 | 22.82 | 50.08 |  |  | 0.18 | true |
| kv/updateitem-1kb | 29750 (< 34000) | fixed | 1062.5 | 1062.5 | 1.29 | 2.11 | 3.03 |  |  | 0.34 | true |
| kv/updateitem-1kb | 29750 (< 34000) | fixed | 2125 | 2125 | 1.34 | 2.21 | 3.03 |  |  | 0.32 | true |
| kv/updateitem-1kb | 29750 (< 34000) | fixed | 3187.5 | 3187.5 | 1.42 | 2.43 | 3.39 |  |  | 0.32 | true |
| kv/updateitem-1kb | 29750 (< 34000) | knee | 4250 | 4249.65 | 1.77 | 2.87 | 6.84 |  |  | 0.31 | true |
| kv/updateitem-1kb | 29750 (< 34000) | knee | 8500 | 8499.8 | 1.69 | 3.41 | 72.51 |  |  | 0.28 | true |
| kv/updateitem-1kb | 29750 (< 34000) | knee | 17000 | 16999.6 | 1.72 | 7.97 | 18 |  |  | 0.26 | true |
| kv/updateitem-1kb | 29750 (< 34000) | knee | 34000 | 29349.85 | 242.05 | 897.54 | 2271.23 | lg_overload=92961 timeout=18 transport=12 |  | 0.25 | false |
| kv/updateitem-1kb | 29750 (< 34000) | knee | 25500 | 25498.95 | 2.46 | 46.37 | 76.93 |  |  | 0.26 | true |
| kv/updateitem-1kb | 29750 (< 34000) | knee | 29750 | 29748.7 | 2.74 | 37.7 | 62.62 |  |  | 0.24 | true |
| query/pk-range | 1600 (< 1700) | fixed | 400 | 400 | 5.23 | 6.52 | 6.84 |  |  | 2.75 | true |
| query/pk-range | 1600 (< 1700) | fixed | 800 | 800 | 5.14 | 7.37 | 185.73 |  |  | 2.9 | true |
| query/pk-range | 1600 (< 1700) | fixed | 1200 | 1200 | 5.14 | 6.8 | 7.45 |  |  | 2.94 | true |
| query/pk-range | 1600 (< 1700) | knee | 1600 | 1600 | 5.7 | 8.03 | 10.67 |  |  | 3.09 | true |
| query/pk-range | 1600 (< 1700) | knee | 3200 | 2014.45 | 4288.51 | 4997.12 | 5177.34 | lg_overload=23710 |  | 3.7 | false |
| query/pk-range | 1600 (< 1700) | knee | 2400 | 2031.1 | 4059.14 | 5419.01 | 5840.9 | lg_overload=7377 |  | 3.66 | false |
| query/pk-range | 1600 (< 1700) | knee | 2000 | 1999.95 | 2527.23 | 3934.21 | 4071.42 |  |  | 3.72 | false |
| query/pk-range | 1600 (< 1700) | knee | 1800 | 1799.95 | 1259.52 | 2392.06 | 2719.74 |  |  | 4.12 | false |
| query/pk-range | 1600 (< 1700) | knee | 1700 | 1700 | 1022.98 | 1678.34 | 1859.58 |  |  | 4.37 | false |
| scan/full | 2.67 (< 2.82) | fixed | 2.38 | 2.37 | 955.39 | 1051.65 | 1051.65 |  |  | 644.79 | true |
| scan/full | 2.67 (< 2.82) | fixed | 4.75 | 4.73 | 1075.2 | 1179.65 | 1184.77 |  |  | 863.73 | false |
| scan/full | 2.67 (< 2.82) | fixed | 7.13 | 7.1 | 2568.19 | 3305.47 | 3424.26 |  |  | 972.58 | false |
| scan/full | 2.67 (< 2.82) | knee | 3.56 | 3.55 | 1033.73 | 1122.3 | 1122.3 |  |  | 804.65 | false |
| scan/full | 2.67 (< 2.82) | knee | 2.97 | 3 | 1008.64 | 1107.97 | 1107.97 |  |  | 740.33 | false |
| scan/full | 2.67 (< 2.82) | knee | 2.67 | 2.65 | 989.7 | 1094.66 | 1094.66 |  |  | 721.51 | true |
| scan/full | 2.67 (< 2.82) | knee | 2.82 | 2.85 | 1005.06 | 1136.64 | 1136.64 |  |  | 719.82 | false |
| txn/twi-hotset | 4800 (< 6000) | fixed | 300 | 300 | 1.85 | 3.18 | 3.28 |  |  | 1.08 | true |
| txn/twi-hotset | 4800 (< 6000) | fixed | 600 | 600 | 1.71 | 3.19 | 4.24 |  |  | 1.04 | true |
| txn/twi-hotset | 4800 (< 6000) | fixed | 900 | 900 | 1.64 | 3.03 | 3.33 |  |  | 0.96 | true |
| txn/twi-hotset | 4800 (< 6000) | knee | 1200 | 1199.95 | 1.62 | 3.23 | 3.48 |  |  | 0.91 | true |
| txn/twi-hotset | 4800 (< 6000) | knee | 2400 | 2399.95 | 1.63 | 3.38 | 3.96 |  |  | 0.87 | true |
| txn/twi-hotset | 4800 (< 6000) | knee | 4800 | 4799.95 | 2.17 | 13.24 | 29.87 |  |  | 0.81 | true |
| txn/twi-hotset | 4800 (< 6000) | knee | 9600 | 5526.75 | 834.56 | 4898.81 | 4993.02 | lg_overload=66667 timeout=7201 transport=7592 |  | 0.81 | false |
| txn/twi-hotset | 4800 (< 6000) | knee | 7200 | 5700.6 | 803.33 | 4923.39 | 4997.12 | lg_overload=15586 timeout=7266 transport=7134 |  | 0.78 | false |
| txn/twi-hotset | 4800 (< 6000) | knee | 6000 | 5928.3 | 6 | 4993.02 | 5001.22 | timeout=932 transport=500 |  | 0.74 | false |
