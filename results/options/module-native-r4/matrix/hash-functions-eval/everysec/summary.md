# hash-functions-eval full

Started 2026-11-30T12:05:16Z, wall 1874 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"everysec","valkey_appendonly":"yes","valkey_appendfsync":"everysec","appendfsync_source":"valkey.conf (CONFIG renamed)","valkey_version":"255.255.255","layout":"hash-functions-eval","serverless_emulation":true}

Uptime before:  12:05:16 up 15 days,  9:42,  0 users,  load average: 11.26, 11.19, 10.95
Uptime after:  12:36:30 up 15 days, 10:13,  0 users,  load average: 7.57, 8.46, 8.97

Storage per kv item (1 KB value): 1436 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | 22500 (< 24000) | fixed | 1500 | 1500 | 1.29 | 12.31 | 46.78 |  | ccf=33982 | 0.24 | true |
| cond/put-contention | 22500 (< 24000) | fixed | 3000 | 2999.97 | 1.35 | 21.42 | 91.46 |  | ccf=67865 | 0.24 | true |
| cond/put-contention | 22500 (< 24000) | fixed | 4500 | 4499.93 | 1.44 | 11.56 | 28.83 |  | ccf=101830 | 0.23 | true |
| cond/put-contention | 22500 (< 24000) | knee | 6000 | 6000 | 1.54 | 40.9 | 126.46 |  | ccf=90487 | 0.22 | true |
| cond/put-contention | 22500 (< 24000) | knee | 12000 | 11999.5 | 1.71 | 22.18 | 55.17 |  | ccf=180958 | 0.19 | true |
| cond/put-contention | 22500 (< 24000) | knee | 24000 | 23999.55 | 1.76 | 163.33 | 321.28 |  | ccf=361946 | 0.18 | false |
| cond/put-contention | 22500 (< 24000) | knee | 18000 | 17999.65 | 1.67 | 14.14 | 55.74 |  | ccf=271454 | 0.19 | true |
| cond/put-contention | 22500 (< 24000) | knee | 21000 | 20999.5 | 1.82 | 68.29 | 118.59 |  | ccf=316689 | 0.19 | true |
| cond/put-contention | 22500 (< 24000) | knee | 22500 | 22499.5 | 1.68 | 13.22 | 46.53 |  | ccf=339317 | 0.18 | true |
| gsi/query | 2400 (< 2800) | fixed | 100 | 100 | 2.63 | 22.3 | 56 |  |  | 1.42 | true |
| gsi/query | 2400 (< 2800) | fixed | 200 | 200 | 2.1 | 5.22 | 44.26 |  |  | 1.24 | true |
| gsi/query | 2400 (< 2800) | fixed | 300 | 300 | 2.36 | 6.22 | 67.78 |  |  | 1.22 | true |
| gsi/query | 2400 (< 2800) | knee | 400 | 400 | 2.06 | 7.44 | 67.65 |  |  | 1.2 | true |
| gsi/query | 2400 (< 2800) | knee | 800 | 800 | 1.75 | 3.65 | 4.83 |  |  | 1.09 | true |
| gsi/query | 2400 (< 2800) | knee | 1600 | 1600 | 2.03 | 3.45 | 6.11 |  |  | 1.08 | true |
| gsi/query | 2400 (< 2800) | knee | 3200 | 3199.85 | 2.36 | 147.07 | 244.74 |  |  | 1 | false |
| gsi/query | 2400 (< 2800) | knee | 2400 | 2399.95 | 2.15 | 13.51 | 54.69 |  |  | 1.04 | true |
| gsi/query | 2400 (< 2800) | knee | 2800 | 2800 | 2.27 | 364.54 | 493.31 |  |  | 1.01 | false |
| kv/getitem-1kb | 44000 (< 48000) | fixed | 4000 | 3999.9 | 1.38 | 2.29 | 2.85 |  |  | 0.23 | true |
| kv/getitem-1kb | 44000 (< 48000) | fixed | 8000 | 7999.77 | 1.49 | 2.57 | 14.94 |  |  | 0.19 | true |
| kv/getitem-1kb | 44000 (< 48000) | fixed | 12000 | 11999.43 | 1.73 | 2.91 | 3.35 |  |  | 0.17 | true |
| kv/getitem-1kb | 44000 (< 48000) | knee | 16000 | 15998.9 | 1.77 | 3.37 | 9 |  |  | 0.16 | true |
| kv/getitem-1kb | 44000 (< 48000) | knee | 32000 | 31998.65 | 1.71 | 6.37 | 12.29 |  |  | 0.15 | true |
| kv/getitem-1kb | 44000 (< 48000) | knee | 64000 | 46915.05 | 171.39 | 312.83 | 354.05 | lg_overload=341674 |  | 0.16 | false |
| kv/getitem-1kb | 44000 (< 48000) | knee | 48000 | 46071.55 | 168.45 | 323.84 | 357.12 | lg_overload=38485 |  | 0.16 | false |
| kv/getitem-1kb | 44000 (< 48000) | knee | 40000 | 39998.85 | 1.83 | 5.64 | 12.29 |  |  | 0.16 | true |
| kv/getitem-1kb | 44000 (< 48000) | knee | 44000 | 43997.9 | 1.96 | 7.48 | 15.96 |  |  | 0.15 | true |
| kv/mixed-rw | 10500 (< 11000) | fixed | 4000 | 3999.97 | 1.43 | 26.58 | 56.99 |  |  | 0.22 | true |
| kv/mixed-rw | 10500 (< 11000) | fixed | 8000 | 7999.77 | 1.72 | 27.09 | 88.83 |  |  | 0.2 | true |
| kv/mixed-rw | 10500 (< 11000) | fixed | 12000 | 11999.57 | 1.86 | 110.78 | 318.46 |  |  | 0.18 | false |
| kv/mixed-rw | 10500 (< 11000) | knee | 10000 | 9999.65 | 1.9 | 27.36 | 77.25 |  |  | 0.19 | true |
| kv/mixed-rw | 10500 (< 11000) | knee | 11000 | 10999.9 | 2.31 | 251.14 | 341.5 |  |  | 0.18 | false |
| kv/mixed-rw | 10500 (< 11000) | knee | 10500 | 10499.55 | 1.82 | 33.85 | 71.23 |  |  | 0.19 | true |
| kv/putitem-1kb | 28000 (< 35000) | fixed | 1750 | 1749.93 | 1.28 | 2.57 | 3.2 |  |  | 0.24 | true |
| kv/putitem-1kb | 28000 (< 35000) | fixed | 3500 | 3499.9 | 1.4 | 2.36 | 3.21 |  |  | 0.24 | true |
| kv/putitem-1kb | 28000 (< 35000) | fixed | 5250 | 5249.9 | 1.63 | 2.81 | 9.87 |  |  | 0.23 | true |
| kv/putitem-1kb | 28000 (< 35000) | knee | 7000 | 6999.8 | 1.84 | 2.98 | 7.8 |  |  | 0.22 | true |
| kv/putitem-1kb | 28000 (< 35000) | knee | 14000 | 13999 | 1.7 | 4.6 | 15.72 |  |  | 0.2 | true |
| kv/putitem-1kb | 28000 (< 35000) | knee | 28000 | 27999.75 | 1.98 | 19.14 | 29.5 |  |  | 0.19 | true |
| kv/putitem-1kb | 28000 (< 35000) | knee | 56000 | 37232.6 | 208.64 | 606.21 | 1427.46 | lg_overload=375271 |  | 0.19 | false |
| kv/putitem-1kb | 28000 (< 35000) | knee | 42000 | 34661.15 | 222.08 | 662.02 | 1356.8 | lg_overload=146763 |  | 0.21 | false |
| kv/putitem-1kb | 28000 (< 35000) | knee | 35000 | 34944.3 | 143.36 | 517.63 | 1412.1 | lg_overload=1108 |  | 0.2 | false |
| kv/updateitem-1kb | 11687.5 (< 12750) | fixed | 1062.5 | 1062.5 | 1.31 | 2.18 | 3.01 |  |  | 0.35 | true |
| kv/updateitem-1kb | 11687.5 (< 12750) | fixed | 2125 | 2125 | 1.38 | 2.5 | 57.76 |  |  | 0.32 | true |
| kv/updateitem-1kb | 11687.5 (< 12750) | fixed | 3187.5 | 3187.4 | 1.46 | 2.64 | 4 |  |  | 0.33 | true |
| kv/updateitem-1kb | 11687.5 (< 12750) | knee | 4250 | 4249.95 | 1.84 | 3.32 | 4.87 |  |  | 0.32 | true |
| kv/updateitem-1kb | 11687.5 (< 12750) | knee | 8500 | 8500 | 1.69 | 4.61 | 81.54 |  |  | 0.3 | true |
| kv/updateitem-1kb | 11687.5 (< 12750) | knee | 17000 | 16202.95 | 1.99 | 1085.44 | 1292.29 | lg_overload=13789 server_5xx=2136 |  | 0.29 | false |
| kv/updateitem-1kb | 11687.5 (< 12750) | knee | 12750 | 12749.5 | 1.68 | 252.03 | 372.99 |  |  | 0.29 | false |
| kv/updateitem-1kb | 11687.5 (< 12750) | knee | 10625 | 10624.65 | 1.81 | 74.11 | 119.94 |  |  | 0.3 | true |
| kv/updateitem-1kb | 11687.5 (< 12750) | knee | 11687.5 | 11687.35 | 1.67 | 98.24 | 208 |  |  | 0.29 | true |
| query/pk-range | 1500 (< 1600) | fixed | 400 | 400 | 4.99 | 6.32 | 6.71 |  |  | 2.64 | true |
| query/pk-range | 1500 (< 1600) | fixed | 800 | 800 | 5.01 | 6.69 | 7.25 |  |  | 2.76 | true |
| query/pk-range | 1500 (< 1600) | fixed | 1200 | 1200 | 5.06 | 6.8 | 7.77 |  |  | 2.81 | true |
| query/pk-range | 1500 (< 1600) | knee | 1600 | 1600 | 5.52 | 102.21 | 226.3 |  |  | 2.94 | false |
| query/pk-range | 1500 (< 1600) | knee | 1400 | 1400 | 5.26 | 16.59 | 25.46 |  |  | 2.9 | true |
| query/pk-range | 1500 (< 1600) | knee | 1500 | 1499.95 | 5.24 | 7.19 | 9.18 |  |  | 2.89 | true |
| scan/full | 9.5 (< 10.09) | fixed | 2.38 | 2.37 | 401.15 | 697.86 | 697.86 |  |  | 386.34 | true |
| scan/full | 9.5 (< 10.09) | fixed | 4.75 | 4.73 | 661.5 | 902.14 | 947.2 |  |  | 477.18 | true |
| scan/full | 9.5 (< 10.09) | fixed | 7.13 | 7.1 | 741.38 | 1751.04 | 1878.02 |  |  | 570.05 | true |
| scan/full | 9.5 (< 10.09) | knee | 9.5 | 9.5 | 915.46 | 1076.22 | 1090.56 |  |  | 617.16 | true |
| scan/full | 9.5 (< 10.09) | knee | 19 | 10.5 | 24674.3 | 30769.15 | 31309.82 | timeout=170 |  | 684.43 | false |
| scan/full | 9.5 (< 10.09) | knee | 14.25 | 13.8 | 21053.44 | 25591.81 | 26705.92 | timeout=9 |  | 519.38 | false |
| scan/full | 9.5 (< 10.09) | knee | 11.88 | 11.9 | 13516.8 | 17350.66 | 18137.09 |  |  | 560.08 | false |
| scan/full | 9.5 (< 10.09) | knee | 10.69 | 10.7 | 10788.86 | 14123.01 | 14262.27 |  |  | 610.89 | false |
| scan/full | 9.5 (< 10.09) | knee | 10.09 | 10.1 | 7086.08 | 11640.83 | 11837.44 |  |  | 628.91 | false |
| txn/twi-hotset | 900 (< 300) | fixed | 300 | 300 | 2.24 | 364.03 | 602.62 |  |  | 1.04 | false |
| txn/twi-hotset | 900 (< 300) | fixed | 600 | 600 | 1.84 | 28.24 | 86.78 |  |  | 0.88 | true |
| txn/twi-hotset | 900 (< 300) | fixed | 900 | 900 | 1.75 | 3.08 | 16.18 |  |  | 0.82 | true |
