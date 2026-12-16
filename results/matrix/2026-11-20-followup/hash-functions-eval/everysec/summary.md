# hash-functions-eval full

Started 2026-11-20T20:23:04Z, wall 2047 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"everysec","valkey_appendonly":"yes","valkey_appendfsync":"everysec","appendfsync_source":"valkey.conf (CONFIG renamed)","valkey_version":"255.255.255","layout":"hash-functions-eval","serverless_emulation":true}

Uptime before:  20:23:04 up 5 days, 18:00,  0 users,  load average: 5.85, 5.06, 5.70
Uptime after:  20:57:11 up 5 days, 18:34,  0 users,  load average: 5.95, 4.62, 5.74

Storage per kv item (1 KB value): 1436 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | 42000 (< 48000) | fixed | 1500 | 1499.97 | 1.26 | 2.53 | 2.94 |  | ccf=33982 | 0.23 | true |
| cond/put-contention | 42000 (< 48000) | fixed | 3000 | 2999.97 | 1.32 | 2.31 | 3 |  | ccf=67865 | 0.24 | true |
| cond/put-contention | 42000 (< 48000) | fixed | 4500 | 4500 | 1.43 | 2.56 | 2.91 |  | ccf=101831 | 0.23 | true |
| cond/put-contention | 42000 (< 48000) | knee | 6000 | 5999.6 | 1.52 | 2.78 | 6.12 |  | ccf=90480 | 0.22 | true |
| cond/put-contention | 42000 (< 48000) | knee | 12000 | 11999.3 | 1.7 | 3.12 | 3.59 |  | ccf=180954 | 0.19 | true |
| cond/put-contention | 42000 (< 48000) | knee | 24000 | 23999.35 | 1.68 | 4.45 | 14.58 |  | ccf=361942 | 0.18 | true |
| cond/put-contention | 42000 (< 48000) | knee | 48000 | 42052.85 | 129.79 | 926.72 | 1816.58 | lg_overload=118900 | ccf=608636 | 0.18 | false |
| cond/put-contention | 42000 (< 48000) | knee | 36000 | 35999.95 | 2.04 | 70.4 | 124.86 |  | ccf=542876 | 0.19 | true |
| cond/put-contention | 42000 (< 48000) | knee | 42000 | 41998.65 | 2.96 | 97.66 | 170.62 |  | ccf=633305 | 0.17 | true |
| gsi/query | 6400 (< 12800) | fixed | 100 | 100 | 2.61 | 3.94 | 4.31 |  |  | 1.51 | true |
| gsi/query | 6400 (< 12800) | fixed | 200 | 200 | 2.25 | 3.85 | 4.18 |  |  | 1.41 | true |
| gsi/query | 6400 (< 12800) | fixed | 300 | 300 | 2.33 | 3.61 | 4.05 |  |  | 1.25 | true |
| gsi/query | 6400 (< 12800) | knee | 400 | 400 | 2.04 | 2.98 | 3.57 |  |  | 1.17 | true |
| gsi/query | 6400 (< 12800) | knee | 800 | 800 | 1.78 | 4.03 | 4.22 |  |  | 1.14 | true |
| gsi/query | 6400 (< 12800) | knee | 1600 | 1600 | 2.07 | 2.76 | 3.47 |  |  | 1.14 | true |
| gsi/query | 6400 (< 12800) | knee | 3200 | 3199.85 | 2.33 | 6.88 | 9.22 |  |  | 1.05 | true |
| gsi/query | 6400 (< 12800) | knee | 6400 | 6399.95 | 3.58 | 12.26 | 14.98 |  |  | 0.86 | true |
| gsi/query | 6400 (< 12800) | knee | 12800 | 9479.3 | 849.92 | 1012.74 | 1093.63 | lg_overload=66408 |  | 0.74 | false |
| kv/getitem-1kb | 60000 (< 64000) | fixed | 4000 | 3999.8 | 1.32 | 2.19 | 2.93 |  |  | 0.2 | true |
| kv/getitem-1kb | 60000 (< 64000) | fixed | 8000 | 7999.73 | 1.46 | 2.46 | 12.71 |  |  | 0.18 | true |
| kv/getitem-1kb | 60000 (< 64000) | fixed | 12000 | 11999.6 | 1.65 | 2.8 | 2.97 |  |  | 0.16 | true |
| kv/getitem-1kb | 60000 (< 64000) | knee | 16000 | 15998.95 | 1.82 | 3.08 | 3.39 |  |  | 0.15 | true |
| kv/getitem-1kb | 60000 (< 64000) | knee | 32000 | 31999.8 | 1.71 | 3.72 | 9.14 |  |  | 0.15 | true |
| kv/getitem-1kb | 60000 (< 64000) | knee | 64000 | 52750.8 | 152.83 | 257.66 | 284.67 | lg_overload=224894 |  | 0.14 | false |
| kv/getitem-1kb | 60000 (< 64000) | knee | 48000 | 47998.2 | 1.94 | 13.31 | 28.93 |  |  | 0.15 | true |
| kv/getitem-1kb | 60000 (< 64000) | knee | 56000 | 56000 | 2.42 | 4.44 | 6 |  |  | 0.13 | true |
| kv/getitem-1kb | 60000 (< 64000) | knee | 60000 | 59998.35 | 5.58 | 11.85 | 18.74 |  |  | 0.12 | true |
| kv/mixed-rw | 44000 (< 48000) | fixed | 4000 | 3999.9 | 1.34 | 2.24 | 2.84 |  |  | 0.22 | true |
| kv/mixed-rw | 44000 (< 48000) | fixed | 8000 | 7999.83 | 1.55 | 2.69 | 2.91 |  |  | 0.2 | true |
| kv/mixed-rw | 44000 (< 48000) | fixed | 12000 | 11999.83 | 1.77 | 3.15 | 5.69 |  |  | 0.18 | true |
| kv/mixed-rw | 44000 (< 48000) | knee | 16000 | 15999.4 | 1.73 | 3.31 | 8.49 |  |  | 0.17 | true |
| kv/mixed-rw | 44000 (< 48000) | knee | 32000 | 31999.9 | 1.72 | 4.3 | 12.48 |  |  | 0.16 | true |
| kv/mixed-rw | 44000 (< 48000) | knee | 64000 | 46607.75 | 169.86 | 343.81 | 404.48 | lg_overload=347790 |  | 0.16 | false |
| kv/mixed-rw | 44000 (< 48000) | knee | 48000 | 45671.5 | 173.06 | 347.14 | 401.92 | lg_overload=46562 |  | 0.16 | false |
| kv/mixed-rw | 44000 (< 48000) | knee | 40000 | 39998.7 | 1.88 | 97.73 | 164.99 |  |  | 0.16 | true |
| kv/mixed-rw | 44000 (< 48000) | knee | 44000 | 44000 | 1.99 | 4.52 | 15.33 |  |  | 0.16 | true |
| kv/putitem-1kb | 35000 (< 42000) | fixed | 1750 | 1749.93 | 1.24 | 2.58 | 3.04 |  |  | 0.24 | true |
| kv/putitem-1kb | 35000 (< 42000) | fixed | 3500 | 3499.93 | 1.36 | 2.28 | 3.58 |  |  | 0.23 | true |
| kv/putitem-1kb | 35000 (< 42000) | fixed | 5250 | 5249.9 | 1.55 | 2.69 | 9.23 |  |  | 0.23 | true |
| kv/putitem-1kb | 35000 (< 42000) | knee | 7000 | 6999.85 | 1.84 | 2.95 | 8.74 |  |  | 0.22 | true |
| kv/putitem-1kb | 35000 (< 42000) | knee | 14000 | 13999 | 1.68 | 3.56 | 15.95 |  |  | 0.2 | true |
| kv/putitem-1kb | 35000 (< 42000) | knee | 28000 | 27998.8 | 1.82 | 14.37 | 21.01 |  |  | 0.18 | true |
| kv/putitem-1kb | 35000 (< 42000) | knee | 56000 | 39759.8 | 186.62 | 594.94 | 1251.33 | lg_overload=324767 |  | 0.18 | false |
| kv/putitem-1kb | 35000 (< 42000) | knee | 42000 | 37520.5 | 208.9 | 615.42 | 1338.37 | lg_overload=89587 |  | 0.19 | false |
| kv/putitem-1kb | 35000 (< 42000) | knee | 35000 | 34999.15 | 2.06 | 22.69 | 37.63 |  |  | 0.18 | true |
| kv/updateitem-1kb | 21250 (< 25500) | fixed | 1062.5 | 1062.5 | 1.29 | 2.1 | 2.99 |  |  | 0.34 | true |
| kv/updateitem-1kb | 21250 (< 25500) | fixed | 2125 | 2124.97 | 1.35 | 2.22 | 2.37 |  |  | 0.32 | true |
| kv/updateitem-1kb | 21250 (< 25500) | fixed | 3187.5 | 3187.37 | 1.42 | 2.44 | 3.23 |  |  | 0.32 | true |
| kv/updateitem-1kb | 21250 (< 25500) | knee | 4250 | 4249.6 | 1.79 | 2.91 | 12.45 |  |  | 0.31 | true |
| kv/updateitem-1kb | 21250 (< 25500) | knee | 8500 | 8499.75 | 1.68 | 3.55 | 81.6 |  |  | 0.28 | true |
| kv/updateitem-1kb | 21250 (< 25500) | knee | 17000 | 16999.45 | 1.72 | 7.71 | 21.92 |  |  | 0.26 | true |
| kv/updateitem-1kb | 21250 (< 25500) | knee | 34000 | 28368.35 | 252.93 | 955.39 | 1753.09 | lg_overload=112615 |  | 0.25 | false |
| kv/updateitem-1kb | 21250 (< 25500) | knee | 25500 | 25500 | 3.29 | 187.39 | 386.05 |  |  | 0.27 | false |
| kv/updateitem-1kb | 21250 (< 25500) | knee | 21250 | 21249.5 | 2.09 | 13.26 | 24.7 |  |  | 0.27 | true |
| query/pk-range | 1600 (< 1700) | fixed | 400 | 400 | 5.41 | 6.73 | 7.06 |  |  | 2.79 | true |
| query/pk-range | 1600 (< 1700) | fixed | 800 | 800 | 5.2 | 7.68 | 197.12 |  |  | 2.94 | true |
| query/pk-range | 1600 (< 1700) | fixed | 1200 | 1200 | 5.22 | 6.92 | 7.62 |  |  | 3.01 | true |
| query/pk-range | 1600 (< 1700) | knee | 1600 | 1600 | 5.88 | 8.29 | 9.34 |  |  | 3.19 | true |
| query/pk-range | 1600 (< 1700) | knee | 3200 | 1920.3 | 4452.35 | 5554.18 | 5959.68 | lg_overload=25591 |  | 3.88 | false |
| query/pk-range | 1600 (< 1700) | knee | 2400 | 1948.8 | 4182.02 | 6184.96 | 6778.88 | lg_overload=9024 |  | 3.81 | false |
| query/pk-range | 1600 (< 1700) | knee | 2000 | 1943.55 | 3348.48 | 5038.08 | 5251.07 | lg_overload=1128 |  | 3.84 | false |
| query/pk-range | 1600 (< 1700) | knee | 1800 | 1800 | 1833.98 | 3217.41 | 3549.18 |  |  | 4.13 | false |
| query/pk-range | 1600 (< 1700) | knee | 1700 | 1699.95 | 1393.66 | 2299.9 | 2502.66 |  |  | 4.36 | false |
| scan/full | 2.38 (< 2.52) | fixed | 2.38 | 2.37 | 998.4 | 1148.93 | 1148.93 |  |  | 677.46 | true |
| scan/full | 2.38 (< 2.52) | fixed | 4.75 | 4.73 | 1106.94 | 1213.44 | 1223.68 |  |  | 895.99 | false |
| scan/full | 2.38 (< 2.52) | fixed | 7.13 | 7.1 | 3405.82 | 4599.81 | 4677.63 |  |  | 982.02 | false |
| scan/full | 2.38 (< 2.52) | knee | 3.56 | 3.55 | 1076.22 | 1230.85 | 1230.85 |  |  | 840.56 | false |
| scan/full | 2.38 (< 2.52) | knee | 2.97 | 3 | 1039.36 | 1155.07 | 1155.07 |  |  | 761.83 | false |
| scan/full | 2.38 (< 2.52) | knee | 2.67 | 2.65 | 1047.04 | 1149.95 | 1149.95 |  |  | 751.13 | false |
| scan/full | 2.38 (< 2.52) | knee | 2.52 | 2.5 | 1013.25 | 1116.16 | 1116.16 |  |  | 732.4 | false |
| txn/twi-hotset | 4800 (< 6000) | fixed | 300 | 300 | 1.88 | 3.19 | 3.34 |  |  | 1.07 | true |
| txn/twi-hotset | 4800 (< 6000) | fixed | 600 | 600 | 1.74 | 3.19 | 3.48 |  |  | 1.03 | true |
| txn/twi-hotset | 4800 (< 6000) | fixed | 900 | 900 | 1.66 | 3.1 | 3.4 |  |  | 0.95 | true |
| txn/twi-hotset | 4800 (< 6000) | knee | 1200 | 1200 | 1.64 | 3.26 | 3.55 |  |  | 0.9 | true |
| txn/twi-hotset | 4800 (< 6000) | knee | 2400 | 2399.9 | 1.63 | 3.38 | 11.42 |  |  | 0.86 | true |
| txn/twi-hotset | 4800 (< 6000) | knee | 4800 | 4800 | 2.15 | 11.59 | 37.06 |  |  | 0.81 | true |
| txn/twi-hotset | 4800 (< 6000) | knee | 9600 | 5805 | 794.62 | 4935.68 | 4997.12 | lg_overload=61893 timeout=6887 transport=7113 |  | 0.79 | false |
| txn/twi-hotset | 4800 (< 6000) | knee | 7200 | 5879.3 | 811.52 | 4923.39 | 4997.12 | lg_overload=12308 timeout=7026 transport=7078 |  | 0.76 | false |
| txn/twi-hotset | 4800 (< 6000) | knee | 6000 | 5845.9 | 8.01 | 4984.83 | 5001.22 | timeout=2203 transport=879 |  | 0.76 | false |
