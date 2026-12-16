# pathhash-range full

Started 2026-11-20T21:31:48Z, wall 2048 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"everysec","valkey_appendonly":"yes","valkey_appendfsync":"everysec","valkey_version":"255.255.255","layout":"pathhash"}

Uptime before:  21:31:48 up 5 days, 19:09,  0 users,  load average: 3.85, 4.20, 5.30
Uptime after:  22:05:56 up 5 days, 19:43,  0 users,  load average: 4.91, 4.77, 5.30

Storage per kv item (1 KB value): 1327 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | 24000 (< 30000) | fixed | 1500 | 1499.93 | 1.3 | 2.22 | 2.96 |  | ccf=33981 | 0.26 | true |
| cond/put-contention | 24000 (< 30000) | fixed | 3000 | 3000 | 1.38 | 2.24 | 2.49 |  | ccf=67865 | 0.27 | true |
| cond/put-contention | 24000 (< 30000) | fixed | 4500 | 4499.83 | 1.5 | 2.59 | 2.78 |  | ccf=101827 | 0.26 | true |
| cond/put-contention | 24000 (< 30000) | knee | 6000 | 5999.75 | 1.8 | 2.89 | 3.07 |  | ccf=90483 | 0.24 | true |
| cond/put-contention | 24000 (< 30000) | knee | 12000 | 11999.75 | 1.74 | 3.37 | 9.18 |  | ccf=180962 | 0.21 | true |
| cond/put-contention | 24000 (< 30000) | knee | 24000 | 23999.05 | 1.72 | 7.76 | 14.39 |  | ccf=361936 | 0.2 | true |
| cond/put-contention | 24000 (< 30000) | knee | 48000 | 37148.65 | 248.96 | 335.62 | 375.04 | lg_overload=216997 | ccf=513674 | 0.2 | false |
| cond/put-contention | 24000 (< 30000) | knee | 36000 | 34293.95 | 259.58 | 375.04 | 413.18 | lg_overload=34088 | ccf=509497 | 0.21 | false |
| cond/put-contention | 24000 (< 30000) | knee | 30000 | 29999.9 | 2.25 | 253.82 | 340.48 |  | ccf=452400 | 0.22 | false |
| gsi/query | 6400 (< 12800) | fixed | 100 | 100 | 2.62 | 3.91 | 4.3 |  |  | 1.44 | true |
| gsi/query | 6400 (< 12800) | fixed | 200 | 200 | 2.24 | 3.59 | 4.02 |  |  | 1.31 | true |
| gsi/query | 6400 (< 12800) | fixed | 300 | 300 | 2.27 | 3.56 | 3.98 |  |  | 1.18 | true |
| gsi/query | 6400 (< 12800) | knee | 400 | 400 | 1.9 | 3.48 | 3.59 |  |  | 1.11 | true |
| gsi/query | 6400 (< 12800) | knee | 800 | 799.95 | 1.87 | 4.07 | 4.28 |  |  | 1.09 | true |
| gsi/query | 6400 (< 12800) | knee | 1600 | 1599.95 | 2 | 2.7 | 2.96 |  |  | 1.06 | true |
| gsi/query | 6400 (< 12800) | knee | 3200 | 3200 | 2.26 | 7 | 10.66 |  |  | 1 | true |
| gsi/query | 6400 (< 12800) | knee | 6400 | 6400 | 3.49 | 12.35 | 18.27 |  |  | 0.83 | true |
| gsi/query | 6400 (< 12800) | knee | 12800 | 9380.4 | 866.82 | 1042.43 | 1059.84 | lg_overload=68383 |  | 0.74 | false |
| kv/getitem-1kb | 56000 (< 60000) | fixed | 4000 | 3999.97 | 1.33 | 2.2 | 2.96 |  |  | 0.21 | true |
| kv/getitem-1kb | 56000 (< 60000) | fixed | 8000 | 7999.67 | 1.47 | 2.5 | 12.28 |  |  | 0.19 | true |
| kv/getitem-1kb | 56000 (< 60000) | fixed | 12000 | 12000 | 1.78 | 2.93 | 3.08 |  |  | 0.16 | true |
| kv/getitem-1kb | 56000 (< 60000) | knee | 16000 | 15998.65 | 1.8 | 3.19 | 3.48 |  |  | 0.15 | true |
| kv/getitem-1kb | 56000 (< 60000) | knee | 32000 | 31999.35 | 1.74 | 4.02 | 10.91 |  |  | 0.15 | true |
| kv/getitem-1kb | 56000 (< 60000) | knee | 64000 | 48250.9 | 150.14 | 261.63 | 299.26 | lg_overload=216722 transport=98223 |  | 0.15 | false |
| kv/getitem-1kb | 56000 (< 60000) | knee | 48000 | 47998.5 | 2.15 | 64.64 | 93.63 |  |  | 0.15 | true |
| kv/getitem-1kb | 56000 (< 60000) | knee | 56000 | 55997.95 | 3.25 | 7.33 | 11.55 |  |  | 0.13 | true |
| kv/getitem-1kb | 56000 (< 60000) | knee | 60000 | 53138.55 | 128.9 | 275.46 | 337.15 | lg_overload=137206 |  | 0.14 | false |
| kv/mixed-rw | 36000 (< 40000) | fixed | 4000 | 3999.87 | 1.36 | 2.28 | 3.16 |  |  | 0.22 | true |
| kv/mixed-rw | 36000 (< 40000) | fixed | 8000 | 7999.7 | 1.67 | 2.81 | 3.01 |  |  | 0.2 | true |
| kv/mixed-rw | 36000 (< 40000) | fixed | 12000 | 11999.43 | 1.74 | 3.24 | 4.7 |  |  | 0.18 | true |
| kv/mixed-rw | 36000 (< 40000) | knee | 16000 | 15998.8 | 1.7 | 3.33 | 8.46 |  |  | 0.17 | true |
| kv/mixed-rw | 36000 (< 40000) | knee | 32000 | 31999.8 | 1.69 | 4.18 | 12.98 |  |  | 0.16 | true |
| kv/mixed-rw | 36000 (< 40000) | knee | 64000 | 46609.85 | 170.75 | 320.26 | 358.14 | lg_overload=347748 |  | 0.16 | false |
| kv/mixed-rw | 36000 (< 40000) | knee | 48000 | 45698.05 | 168.32 | 343.3 | 411.14 | lg_overload=45994 |  | 0.16 | false |
| kv/mixed-rw | 36000 (< 40000) | knee | 40000 | 39998.85 | 1.92 | 101.95 | 169.73 |  |  | 0.16 | false |
| kv/mixed-rw | 36000 (< 40000) | knee | 36000 | 35999.7 | 1.75 | 6.31 | 14.95 |  |  | 0.16 | true |
| kv/putitem-1kb | 35000 (< 42000) | fixed | 1750 | 1749.93 | 1.27 | 2.51 | 3.19 |  |  | 0.25 | true |
| kv/putitem-1kb | 35000 (< 42000) | fixed | 3500 | 3499.93 | 1.39 | 2.34 | 3.6 |  |  | 0.24 | true |
| kv/putitem-1kb | 35000 (< 42000) | fixed | 5250 | 5249.67 | 1.67 | 2.76 | 6.61 |  |  | 0.23 | true |
| kv/putitem-1kb | 35000 (< 42000) | knee | 7000 | 6999.9 | 1.81 | 3.1 | 15.75 |  |  | 0.22 | true |
| kv/putitem-1kb | 35000 (< 42000) | knee | 14000 | 13999.4 | 1.65 | 3.63 | 15.22 |  |  | 0.2 | true |
| kv/putitem-1kb | 35000 (< 42000) | knee | 28000 | 27999.65 | 1.93 | 17.63 | 23.66 |  |  | 0.18 | true |
| kv/putitem-1kb | 35000 (< 42000) | knee | 56000 | 40027.6 | 199.3 | 352.26 | 395.52 | lg_overload=319446 |  | 0.18 | false |
| kv/putitem-1kb | 35000 (< 42000) | knee | 42000 | 37878.85 | 212.61 | 372.22 | 414.72 | lg_overload=82374 |  | 0.19 | false |
| kv/putitem-1kb | 35000 (< 42000) | knee | 35000 | 34999.1 | 2.21 | 35.81 | 50.88 |  |  | 0.18 | true |
| kv/updateitem-1kb | 29750 (< 34000) | fixed | 1062.5 | 1062.47 | 1.34 | 2.21 | 2.51 |  |  | 0.38 | true |
| kv/updateitem-1kb | 29750 (< 34000) | fixed | 2125 | 2125 | 1.35 | 2.22 | 2.38 |  |  | 0.33 | true |
| kv/updateitem-1kb | 29750 (< 34000) | fixed | 3187.5 | 3187.5 | 1.43 | 2.4 | 2.9 |  |  | 0.33 | true |
| kv/updateitem-1kb | 29750 (< 34000) | knee | 4250 | 4249.85 | 1.68 | 2.82 | 6.75 |  |  | 0.31 | true |
| kv/updateitem-1kb | 29750 (< 34000) | knee | 8500 | 8499.35 | 1.72 | 3.37 | 79.61 |  |  | 0.28 | true |
| kv/updateitem-1kb | 29750 (< 34000) | knee | 17000 | 16999.5 | 1.67 | 7.34 | 15.62 |  |  | 0.25 | true |
| kv/updateitem-1kb | 29750 (< 34000) | knee | 34000 | 28816.1 | 281.6 | 479.74 | 562.69 | lg_overload=103676 |  | 0.25 | false |
| kv/updateitem-1kb | 29750 (< 34000) | knee | 25500 | 25499.8 | 2.35 | 36.51 | 64.93 |  |  | 0.26 | true |
| kv/updateitem-1kb | 29750 (< 34000) | knee | 29750 | 29749.7 | 2.6 | 21.52 | 35.58 |  |  | 0.23 | true |
| query/pk-range | 1600 (< 1700) | fixed | 400 | 400 | 4.88 | 6.06 | 6.7 |  |  | 2.66 | true |
| query/pk-range | 1600 (< 1700) | fixed | 800 | 800 | 4.79 | 9.79 | 224.13 |  |  | 2.75 | true |
| query/pk-range | 1600 (< 1700) | fixed | 1200 | 1200 | 4.78 | 6.54 | 7.42 |  |  | 2.73 | true |
| query/pk-range | 1600 (< 1700) | knee | 1600 | 1599.95 | 4.91 | 7.12 | 8.46 |  |  | 2.73 | true |
| query/pk-range | 1600 (< 1700) | knee | 3200 | 1484.05 | 5664.77 | 6094.85 | 6144 | lg_overload=34317 |  | 3.05 | false |
| query/pk-range | 1600 (< 1700) | knee | 2400 | 719.25 | 5754.88 | 6705.15 | 6774.78 | lg_overload=11764 server_5xx=21849 |  | 6.03 | false |
| query/pk-range | 1600 (< 1700) | knee | 2000 | 712.35 | 3172.35 | 5931.01 | 6021.12 | lg_overload=2210 server_5xx=23542 |  | 6.11 | false |
| query/pk-range | 1600 (< 1700) | knee | 1800 | 1288.4 | 4874.24 | 6684.67 | 6774.78 | lg_overload=5349 server_5xx=4882 |  | 3.63 | false |
| query/pk-range | 1600 (< 1700) | knee | 1700 | 894.85 | 2598.91 | 4104.19 | 4358.14 | server_5xx=16102 |  | 4.92 | false |
| scan/full | 2.97 (< 3.12) | fixed | 2.38 | 2.37 | 967.17 | 1108.99 | 1108.99 |  |  | 583.94 | true |
| scan/full | 2.97 (< 3.12) | fixed | 4.75 | 4.73 | 1100.8 | 1191.94 | 1192.96 |  |  | 755.14 | false |
| scan/full | 2.97 (< 3.12) | fixed | 7.13 | 7.1 | 1729.54 | 1890.3 | 1916.93 |  |  | 855.82 | false |
| scan/full | 2.97 (< 3.12) | knee | 3.56 | 3.55 | 1052.67 | 1190.91 | 1190.91 |  |  | 701.27 | false |
| scan/full | 2.97 (< 3.12) | knee | 2.97 | 3 | 997.38 | 1108.99 | 1108.99 |  |  | 643.17 | true |
| scan/full | 2.97 (< 3.12) | knee | 3.27 | 3.25 | 1031.17 | 1143.81 | 1143.81 |  |  | 676.92 | false |
| scan/full | 2.97 (< 3.12) | knee | 3.12 | 3.1 | 1006.08 | 1141.76 | 1141.76 |  |  | 662.9 | false |
| txn/twi-hotset | 3900 (< 4200) | fixed | 300 | 300 | 1.86 | 3.16 | 3.29 |  |  | 1.11 | true |
| txn/twi-hotset | 3900 (< 4200) | fixed | 600 | 600 | 1.74 | 3.21 | 3.46 |  |  | 1.04 | true |
| txn/twi-hotset | 3900 (< 4200) | fixed | 900 | 900 | 1.67 | 3.06 | 3.33 |  |  | 0.95 | true |
| txn/twi-hotset | 3900 (< 4200) | knee | 1200 | 1200 | 1.64 | 3.28 | 9.27 |  |  | 0.91 | true |
| txn/twi-hotset | 3900 (< 4200) | knee | 2400 | 2399.95 | 1.63 | 3.45 | 14.02 |  |  | 0.89 | true |
| txn/twi-hotset | 3900 (< 4200) | knee | 4800 | 3026 | 2.53 | 4788.22 | 4984.83 | lg_overload=20472 timeout=8686 transport=6317 |  | 1.69 | false |
| txn/twi-hotset | 3900 (< 4200) | knee | 3600 | 3599.9 | 1.85 | 6.62 | 20.3 |  |  | 0.88 | true |
| txn/twi-hotset | 3900 (< 4200) | knee | 4200 | 3113.65 | 2.06 | 4702.21 | 4964.35 | lg_overload=10660 timeout=6150 transport=4914 |  | 1.43 | false |
| txn/twi-hotset | 3900 (< 4200) | knee | 3900 | 3900 | 1.94 | 8.53 | 23.15 |  |  | 0.86 | true |
