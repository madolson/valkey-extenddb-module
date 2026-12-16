# module-native full

Started 2026-11-30T13:37:57Z, wall 1791 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"always","valkey_appendonly":"yes","valkey_appendfsync":"always","valkey_version":"255.255.255","layout":"module-native"}

Uptime before:  13:37:57 up 15 days, 11:15,  0 users,  load average: 2.33, 4.53, 6.61
Uptime after:  14:07:48 up 15 days, 11:45,  0 users,  load average: 5.53, 6.11, 7.14

Storage per kv item (1 KB value): 1201 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | 11250 (< 12000) | fixed | 1500 | 1500 | 3.34 | 48.93 | 65.98 |  | ccf=33982 | 0.23 | true |
| cond/put-contention | 11250 (< 12000) | fixed | 3000 | 2999.87 | 4.41 | 9.18 | 19.41 |  | ccf=67862 | 0.21 | true |
| cond/put-contention | 11250 (< 12000) | fixed | 4500 | 4499.97 | 4.9 | 9.34 | 13.08 |  | ccf=101831 | 0.19 | true |
| cond/put-contention | 11250 (< 12000) | knee | 6000 | 5999.6 | 5.42 | 10.33 | 17.33 |  | ccf=90480 | 0.18 | true |
| cond/put-contention | 11250 (< 12000) | knee | 12000 | 11699.4 | 7.16 | 888.32 | 997.89 | lg_overload=4099 server_5xx=1901 | ccf=176269 | 0.16 | false |
| cond/put-contention | 11250 (< 12000) | knee | 9000 | 8999.7 | 6.65 | 13.08 | 18.27 |  | ccf=135707 | 0.17 | true |
| cond/put-contention | 11250 (< 12000) | knee | 10500 | 10499.5 | 6.39 | 11.94 | 17.87 |  | ccf=158330 | 0.16 | true |
| cond/put-contention | 11250 (< 12000) | knee | 11250 | 11249.4 | 6.35 | 10.84 | 14.34 |  | ccf=169645 | 0.16 | true |
| gsi/query | 325 (< 350) | fixed | 100 | 100 | 5.27 | 50.62 | 100.48 |  |  | 1.09 | true |
| gsi/query | 325 (< 350) | fixed | 200 | 200 | 4.92 | 80.83 | 156.8 |  |  | 0.96 | true |
| gsi/query | 325 (< 350) | fixed | 300 | 300 | 10.1 | 24.8 | 33.92 |  |  | 0.88 | true |
| gsi/query | 325 (< 350) | knee | 400 | 400 | 27.42 | 32.8 | 42.08 |  |  | 0.86 | false |
| gsi/query | 325 (< 350) | knee | 350 | 350 | 26.59 | 46.94 | 76.35 |  |  | 0.88 | false |
| gsi/query | 325 (< 350) | knee | 325 | 325 | 13.32 | 30.08 | 39.14 |  |  | 0.9 | true |
| kv/getitem-1kb | 13000 (< 14000) | fixed | 4000 | 4000 | 1.4 | 20.77 | 50.4 |  |  | 0.2 | true |
| kv/getitem-1kb | 13000 (< 14000) | fixed | 8000 | 7999.8 | 1.53 | 4.44 | 16.02 |  |  | 0.18 | true |
| kv/getitem-1kb | 13000 (< 14000) | fixed | 12000 | 12000 | 1.77 | 3.11 | 5.74 |  |  | 0.16 | true |
| kv/getitem-1kb | 13000 (< 14000) | knee | 16000 | 14544.95 | 2.66 | 1060.86 | 1325.06 | lg_overload=18612 transport=10488 |  | 0.15 | false |
| kv/getitem-1kb | 13000 (< 14000) | knee | 14000 | 13999.65 | 2.03 | 125.7 | 200.83 |  |  | 0.16 | false |
| kv/getitem-1kb | 13000 (< 14000) | knee | 13000 | 12999.55 | 1.82 | 3.06 | 5.85 |  |  | 0.16 | true |
| kv/mixed-rw | 11000 (< 12000) | fixed | 4000 | 3999.93 | 6.23 | 40.58 | 71.1 |  |  | 0.21 | true |
| kv/mixed-rw | 11000 (< 12000) | fixed | 8000 | 7999.7 | 6.8 | 70.66 | 185.73 |  |  | 0.17 | true |
| kv/mixed-rw | 11000 (< 12000) | fixed | 12000 | 11999.7 | 6.93 | 112.06 | 224.9 |  |  | 0.16 | false |
| kv/mixed-rw | 11000 (< 12000) | knee | 10000 | 10000 | 6.42 | 13.94 | 24.77 |  |  | 0.17 | true |
| kv/mixed-rw | 11000 (< 12000) | knee | 11000 | 10998.95 | 6.47 | 9.65 | 15.51 |  |  | 0.16 | true |
| kv/putitem-1kb | 13125 (< 14000) | fixed | 1750 | 1749.97 | 6.11 | 9.74 | 18.37 |  |  | 0.25 | true |
| kv/putitem-1kb | 13125 (< 14000) | fixed | 3500 | 3499.87 | 6.52 | 10.15 | 14.68 |  |  | 0.23 | true |
| kv/putitem-1kb | 13125 (< 14000) | fixed | 5250 | 5249.93 | 6.96 | 10.88 | 16.98 |  |  | 0.21 | true |
| kv/putitem-1kb | 13125 (< 14000) | knee | 7000 | 7000 | 7.43 | 11.5 | 18.56 |  |  | 0.2 | true |
| kv/putitem-1kb | 13125 (< 14000) | knee | 14000 | 13999.95 | 140.29 | 354.05 | 435.46 |  |  | 0.19 | false |
| kv/putitem-1kb | 13125 (< 14000) | knee | 10500 | 10499.1 | 8.42 | 29.02 | 58.5 |  |  | 0.19 | true |
| kv/putitem-1kb | 13125 (< 14000) | knee | 12250 | 12249.25 | 9.14 | 19.45 | 24.32 |  |  | 0.18 | true |
| kv/putitem-1kb | 13125 (< 14000) | knee | 13125 | 13124.7 | 9.95 | 92.99 | 97.66 |  |  | 0.18 | true |
| kv/updateitem-1kb | 8500 (< 9562.5) | fixed | 1062.5 | 1062.5 | 5.96 | 10.46 | 49.54 |  |  | 0.3 | true |
| kv/updateitem-1kb | 8500 (< 9562.5) | fixed | 2125 | 2125 | 6.48 | 11.7 | 18.34 |  |  | 0.28 | true |
| kv/updateitem-1kb | 8500 (< 9562.5) | fixed | 3187.5 | 3187.5 | 6.77 | 11.26 | 16.91 |  |  | 0.26 | true |
| kv/updateitem-1kb | 8500 (< 9562.5) | knee | 4250 | 4249.85 | 7.13 | 11.07 | 17.12 |  |  | 0.25 | true |
| kv/updateitem-1kb | 8500 (< 9562.5) | knee | 8500 | 8500 | 8.32 | 14.02 | 19.6 |  |  | 0.22 | true |
| kv/updateitem-1kb | 8500 (< 9562.5) | knee | 17000 | 11497.25 | 699.39 | 821.25 | 829.95 | lg_overload=110042 |  | 0.22 | false |
| kv/updateitem-1kb | 8500 (< 9562.5) | knee | 12750 | 11867.65 | 685.06 | 825.34 | 831.49 | lg_overload=17646 |  | 0.22 | false |
| kv/updateitem-1kb | 8500 (< 9562.5) | knee | 10625 | 10624.25 | 10.07 | 126.85 | 139.01 |  |  | 0.21 | false |
| kv/updateitem-1kb | 8500 (< 9562.5) | knee | 9562.5 | 8764.15 | 61.28 | 1682.43 | 1719.3 | lg_overload=15949 |  | 0.22 | false |
| query/pk-range | 1300 (< 1400) | fixed | 400 | 400 | 3.19 | 4.51 | 6.52 |  |  | 1.45 | true |
| query/pk-range | 1300 (< 1400) | fixed | 800 | 800 | 3.2 | 4.16 | 6.87 |  |  | 1.41 | true |
| query/pk-range | 1300 (< 1400) | fixed | 1200 | 1199.97 | 3.29 | 4.58 | 8.12 |  |  | 1.44 | true |
| query/pk-range | 1300 (< 1400) | knee | 1600 | 1599.95 | 3.88 | 1486.85 | 1643.52 |  |  | 1.49 | false |
| query/pk-range | 1300 (< 1400) | knee | 1400 | 1399.95 | 3.33 | 146.05 | 317.7 |  |  | 1.44 | false |
| query/pk-range | 1300 (< 1400) | knee | 1300 | 1300 | 3.36 | 94.59 | 142.98 |  |  | 1.44 | true |
| scan/full | 21.38 (< 23.75) | fixed | 2.38 | 2.37 | 208.13 | 223.74 | 223.74 |  |  | 153.1 | true |
| scan/full | 21.38 (< 23.75) | fixed | 4.75 | 4.73 | 211.33 | 784.38 | 808.45 |  |  | 161.76 | true |
| scan/full | 21.38 (< 23.75) | fixed | 7.13 | 7.1 | 306.18 | 344.06 | 348.42 |  |  | 171.6 | true |
| scan/full | 21.38 (< 23.75) | knee | 9.5 | 9.5 | 366.34 | 417.54 | 420.61 |  |  | 216.11 | true |
| scan/full | 21.38 (< 23.75) | knee | 19 | 19 | 396.8 | 440.83 | 448.77 |  |  | 270.76 | true |
| scan/full | 21.38 (< 23.75) | knee | 38 | 15.9 | 14548.99 | 21348.35 | 22429.7 | server_5xx=442 |  | 437.04 | false |
| scan/full | 21.38 (< 23.75) | knee | 28.5 | 24.1 | 8757.25 | 15253.5 | 15851.52 | server_5xx=88 |  | 285.33 | false |
| scan/full | 21.38 (< 23.75) | knee | 23.75 | 23.75 | 568.83 | 2068.48 | 2170.88 |  |  | 286.11 | false |
| scan/full | 21.38 (< 23.75) | knee | 21.38 | 21.4 | 415.23 | 503.55 | 511.74 |  |  | 284.44 | true |
| txn/twi-hotset | 6000 (< 7200) | fixed | 300 | 300 | 4.62 | 14.43 | 28.66 |  |  | 0.51 | true |
| txn/twi-hotset | 6000 (< 7200) | fixed | 600 | 600 | 10.83 | 18.53 | 41.89 |  |  | 0.47 | true |
| txn/twi-hotset | 6000 (< 7200) | fixed | 900 | 900 | 12.58 | 25.79 | 66.88 |  |  | 0.46 | true |
| txn/twi-hotset | 6000 (< 7200) | knee | 1200 | 1199.95 | 13.02 | 57.31 | 100.61 |  |  | 0.46 | true |
| txn/twi-hotset | 6000 (< 7200) | knee | 2400 | 2400 | 14.01 | 20.38 | 31.14 |  |  | 0.37 | true |
| txn/twi-hotset | 6000 (< 7200) | knee | 4800 | 4799.9 | 16.78 | 23.04 | 30.24 |  |  | 0.32 | true |
| txn/twi-hotset | 6000 (< 7200) | knee | 9600 | 9072.85 | 888.32 | 1063.94 | 1099.78 | lg_overload=10543 |  | 0.38 | false |
| txn/twi-hotset | 6000 (< 7200) | knee | 7200 | 7199.55 | 20.96 | 49.92 | 60.93 |  |  | 0.32 | false |
| txn/twi-hotset | 6000 (< 7200) | knee | 6000 | 5999.7 | 18.54 | 36.48 | 54.5 |  |  | 0.32 | true |
