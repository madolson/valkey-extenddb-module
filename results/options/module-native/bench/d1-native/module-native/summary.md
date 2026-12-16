# module-native full

Started 2026-11-26T04:15:45Z, wall 3121 s, server CPUs 16-23, loadgen CPUs 24-31.
Durability: {"requested":"always","valkey_appendonly":"yes","valkey_appendfsync":"always","valkey_version":"255.255.255","layout":"module-native"}

Uptime before:  04:15:45 up 11 days,  1:53,  0 users,  load average: 12.66, 8.98, 6.38
Uptime after:  05:07:46 up 11 days,  2:45,  0 users,  load average: 5.89, 4.25, 4.89

Storage per kv item (1 KB value): 1201 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | 36000 (< 48000) | fixed | 1500 | 1499.98 | 2.63 | 7.96 | 10.4 |  | ccf=67875 | 0.23 | true |
| cond/put-contention | 36000 (< 48000) | fixed | 3000 | 2999.98 | 4.25 | 8.56 | 13.55 |  | ccf=135729 | 0.21 | true |
| cond/put-contention | 36000 (< 48000) | fixed | 4500 | 4499.87 | 4.84 | 8.94 | 12.19 |  | ccf=203578 | 0.19 | true |
| cond/put-contention | 36000 (< 48000) | knee | 6000 | 5999.9 | 5.2 | 8.87 | 11.65 |  | ccf=135724 | 0.18 | true |
| cond/put-contention | 36000 (< 48000) | knee | 12000 | 11999.53 | 6.26 | 10.3 | 13.29 |  | ccf=271443 | 0.15 | true |
| cond/put-contention | 36000 (< 48000) | knee | 24000 | 23999.57 | 7.57 | 12.51 | 19.86 |  | ccf=542864 | 0.14 | true |
| cond/put-contention | 36000 (< 48000) | knee | 48000 | 47998.73 | 17.17 | 196.86 | 253.82 |  | ccf=1085730 | 0.13 | false |
| cond/put-contention | 36000 (< 48000) | knee | 36000 | 35998.83 | 9.47 | 14.64 | 19.76 |  | ccf=814283 | 0.14 | true |
| gsi/query | 325 (< 350) | fixed | 100 | 100 | 5.02 | 7.24 | 14.26 |  |  | 1.1 | true |
| gsi/query | 325 (< 350) | fixed | 200 | 200 | 4.92 | 10.79 | 64.77 |  |  | 1.01 | true |
| gsi/query | 325 (< 350) | fixed | 300 | 300 | 10.24 | 23.94 | 60.42 |  |  | 0.96 | true |
| gsi/query | 325 (< 350) | knee | 400 | 400 | 33.53 | 44.19 | 73.47 |  |  | 0.87 | false |
| gsi/query | 325 (< 350) | knee | 350 | 350 | 35.68 | 43.39 | 64.42 |  |  | 0.9 | false |
| gsi/query | 325 (< 350) | knee | 325 | 325 | 13.14 | 35.39 | 55.1 |  |  | 0.95 | true |
| kv/getitem-1kb | 56000 (< 64000) | fixed | 4000 | 3999.97 | 1.28 | 2.78 | 3.22 |  |  | 0.21 | true |
| kv/getitem-1kb | 56000 (< 64000) | fixed | 8000 | 7999.8 | 1.43 | 2.42 | 3.13 |  |  | 0.18 | true |
| kv/getitem-1kb | 56000 (< 64000) | fixed | 12000 | 11999.97 | 1.56 | 2.75 | 3.94 |  |  | 0.17 | true |
| kv/getitem-1kb | 56000 (< 64000) | knee | 16000 | 15999.6 | 1.77 | 3.12 | 4.97 |  |  | 0.15 | true |
| kv/getitem-1kb | 56000 (< 64000) | knee | 32000 | 31999.03 | 1.72 | 5.42 | 10.54 |  |  | 0.15 | true |
| kv/getitem-1kb | 56000 (< 64000) | knee | 64000 | 26604.47 | 122.43 | 322.82 | 420.35 | lg_overload=526780 transport=595042 |  | 0.16 | false |
| kv/getitem-1kb | 56000 (< 64000) | knee | 48000 | 47999.07 | 2.12 | 7.44 | 13.22 |  |  | 0.14 | true |
| kv/getitem-1kb | 56000 (< 64000) | knee | 56000 | 55992.53 | 2.97 | 8.87 | 14.58 | transport=152 |  | 0.13 | true |
| kv/mixed-rw | 40000 (< 48000) | fixed | 4000 | 3999.98 | 5.7 | 9.14 | 13.63 |  |  | 0.2 | true |
| kv/mixed-rw | 40000 (< 48000) | fixed | 8000 | 7999.97 | 6.16 | 9.29 | 14.33 |  |  | 0.17 | true |
| kv/mixed-rw | 40000 (< 48000) | fixed | 12000 | 12000 | 6.62 | 9.78 | 16.46 |  |  | 0.16 | true |
| kv/mixed-rw | 40000 (< 48000) | knee | 16000 | 15999.5 | 7.12 | 10.53 | 15.95 |  |  | 0.15 | true |
| kv/mixed-rw | 40000 (< 48000) | knee | 32000 | 31999.17 | 8.57 | 15.05 | 22.59 |  |  | 0.14 | true |
| kv/mixed-rw | 40000 (< 48000) | knee | 64000 | 43426.57 | 189.31 | 335.1 | 383.74 | lg_overload=617132 |  | 0.12 | false |
| kv/mixed-rw | 40000 (< 48000) | knee | 48000 | 45141.6 | 125.7 | 318.21 | 374.78 | lg_overload=85736 |  | 0.13 | false |
| kv/mixed-rw | 40000 (< 48000) | knee | 40000 | 39998.97 | 10.46 | 21.6 | 34.37 |  |  | 0.14 | true |
| kv/putitem-1kb | 13125 (< 14000) | fixed | 1750 | 1749.98 | 6.05 | 9.07 | 13.04 |  |  | 0.25 | true |
| kv/putitem-1kb | 13125 (< 14000) | fixed | 3500 | 3499.97 | 6.48 | 9.91 | 15.65 |  |  | 0.22 | true |
| kv/putitem-1kb | 13125 (< 14000) | fixed | 5250 | 5249.98 | 6.95 | 10.69 | 16.96 |  |  | 0.21 | true |
| kv/putitem-1kb | 13125 (< 14000) | knee | 7000 | 6999.77 | 7.5 | 11.48 | 18.02 |  |  | 0.2 | true |
| kv/putitem-1kb | 13125 (< 14000) | knee | 14000 | 13999.93 | 10.47 | 158.34 | 169.6 |  |  | 0.18 | false |
| kv/putitem-1kb | 13125 (< 14000) | knee | 10500 | 10499.83 | 8.37 | 13.69 | 20.8 |  |  | 0.19 | true |
| kv/putitem-1kb | 13125 (< 14000) | knee | 12250 | 12249.13 | 9.06 | 18.74 | 33.09 |  |  | 0.18 | true |
| kv/putitem-1kb | 13125 (< 14000) | knee | 13125 | 13124.27 | 9.49 | 64.99 | 74.37 |  |  | 0.18 | true |
| kv/updateitem-1kb | 10625 (< 12750) | fixed | 1062.5 | 1062.5 | 5.95 | 9.61 | 16.59 |  |  | 0.3 | true |
| kv/updateitem-1kb | 10625 (< 12750) | fixed | 2125 | 2124.97 | 6.25 | 9.7 | 15.09 |  |  | 0.27 | true |
| kv/updateitem-1kb | 10625 (< 12750) | fixed | 3187.5 | 3187.47 | 6.6 | 10.22 | 15.7 |  |  | 0.25 | true |
| kv/updateitem-1kb | 10625 (< 12750) | knee | 4250 | 4249.9 | 6.92 | 10.74 | 18.34 |  |  | 0.24 | true |
| kv/updateitem-1kb | 10625 (< 12750) | knee | 8500 | 8499.67 | 8.36 | 16.11 | 32.99 |  |  | 0.21 | true |
| kv/updateitem-1kb | 10625 (< 12750) | knee | 17000 | 11819.87 | 678.4 | 808.45 | 816.13 | lg_overload=155394 |  | 0.22 | false |
| kv/updateitem-1kb | 10625 (< 12750) | knee | 12750 | 11993.97 | 673.28 | 807.94 | 817.66 | lg_overload=22677 |  | 0.21 | false |
| kv/updateitem-1kb | 10625 (< 12750) | knee | 10625 | 10624.73 | 9.48 | 81.54 | 93.25 |  |  | 0.21 | true |
| query/pk-range | 4800 (< 5600) | fixed | 400 | 400 | 3.15 | 4.43 | 6.44 |  |  | 1.44 | true |
| query/pk-range | 4800 (< 5600) | fixed | 800 | 800 | 3.16 | 3.91 | 6.03 |  |  | 1.38 | true |
| query/pk-range | 4800 (< 5600) | fixed | 1200 | 1200 | 3.16 | 4.24 | 6.91 |  |  | 1.41 | true |
| query/pk-range | 4800 (< 5600) | knee | 1600 | 1600 | 3.27 | 4.32 | 7.29 |  |  | 1.43 | true |
| query/pk-range | 4800 (< 5600) | knee | 3200 | 3200 | 3.62 | 6.55 | 12.77 |  |  | 1.49 | true |
| query/pk-range | 4800 (< 5600) | knee | 6400 | 3986.83 | 2030.59 | 2916.35 | 3057.66 | lg_overload=72386 |  | 1.7 | false |
| query/pk-range | 4800 (< 5600) | knee | 4800 | 4799.97 | 6.82 | 13.34 | 17.54 |  |  | 1.52 | true |
| query/pk-range | 4800 (< 5600) | knee | 5600 | 4006.33 | 2072.57 | 2816 | 3028.99 | lg_overload=47807 |  | 1.67 | false |
| scan/full | 23.75 (< 28.5) | fixed | 2.38 | 2.38 | 220.03 | 232.58 | 237.95 |  |  | 162.94 | true |
| scan/full | 23.75 (< 28.5) | fixed | 4.75 | 4.75 | 216.96 | 243.84 | 267.01 |  |  | 156.04 | true |
| scan/full | 23.75 (< 28.5) | fixed | 7.13 | 7.12 | 320.26 | 361.22 | 364.8 |  |  | 178.22 | true |
| scan/full | 23.75 (< 28.5) | knee | 9.5 | 9.5 | 364.29 | 420.86 | 435.46 |  |  | 214.77 | true |
| scan/full | 23.75 (< 28.5) | knee | 19 | 19 | 385.54 | 431.36 | 440.83 |  |  | 261.35 | true |
| scan/full | 23.75 (< 28.5) | knee | 38 | 13.8 | 12369.92 | 19857.41 | 23068.67 | server_5xx=726 |  | 501.96 | false |
| scan/full | 23.75 (< 28.5) | knee | 28.5 | 21.1 | 8634.37 | 18546.69 | 19349.5 | server_5xx=221 timeout=1 |  | 332.13 | false |
| scan/full | 23.75 (< 28.5) | knee | 23.75 | 23.73 | 457.22 | 510.98 | 533.5 |  |  | 286.36 | true |
| txn/twi-hotset | 4800 (< 7200) | fixed | 300 | 300 | 4.59 | 7.27 | 16.17 |  |  | 0.51 | true |
| txn/twi-hotset | 4800 (< 7200) | fixed | 600 | 600 | 10.74 | 15.36 | 24.06 |  |  | 0.46 | true |
| txn/twi-hotset | 4800 (< 7200) | fixed | 900 | 900 | 12.25 | 16.3 | 19.84 |  |  | 0.42 | true |
| txn/twi-hotset | 4800 (< 7200) | knee | 1200 | 1199.97 | 12.61 | 15.78 | 28.85 |  |  | 0.41 | true |
| txn/twi-hotset | 4800 (< 7200) | knee | 2400 | 2400 | 13.82 | 19.12 | 25.09 |  |  | 0.36 | true |
| txn/twi-hotset | 4800 (< 7200) | knee | 4800 | 4800 | 16.54 | 22.46 | 30.05 |  |  | 0.33 | true |
| txn/twi-hotset | 4800 (< 7200) | knee | 9600 | 8944 | 873.98 | 1233.92 | 1347.58 | lg_overload=19673 |  | 0.38 | false |
| txn/twi-hotset | 4800 (< 7200) | knee | 7200 | 7199.87 | 20.72 | 52.9 | 67.39 |  |  | 0.32 | false |
