# sqlite full

Started 2026-11-30T13:08:31Z, wall 1751 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"default","sqlite_journal_mode":"WAL","sqlite_synchronous":"NORMAL","source":"extenddb@2ef5613:crates/storage-sqlite/src/sqlite_util.rs:24,27 (hard-coded)"}

Uptime before:  13:08:31 up 15 days, 10:45,  0 users,  load average: 7.25, 7.58, 8.45
Uptime after:  13:37:42 up 15 days, 11:14,  0 users,  load average: 2.33, 4.64, 6.68

Storage per kv item (1 KB value): 1427 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | 4125 (< 4500) | fixed | 1500 | 1500 | 1.54 | 7.1 | 13.82 |  | ccf=33982 | 0.49 | true |
| cond/put-contention | 4125 (< 4500) | fixed | 3000 | 3000 | 1.72 | 17.17 | 20.46 |  | ccf=67865 | 0.49 | true |
| cond/put-contention | 4125 (< 4500) | fixed | 4500 | 4499.93 | 4.28 | 132.35 | 137.6 |  | ccf=101830 | 0.49 | false |
| cond/put-contention | 4125 (< 4500) | knee | 3750 | 3749.9 | 1.81 | 20.18 | 22.88 |  | ccf=56529 | 0.49 | true |
| cond/put-contention | 4125 (< 4500) | knee | 4125 | 4125 | 2.08 | 21.87 | 26.19 |  | ccf=62231 | 0.48 | true |
| gsi/query | 800 (< 900) | fixed | 100 | 100 | 15.58 | 19.42 | 27.82 |  |  | 3.75 | true |
| gsi/query | 800 (< 900) | fixed | 200 | 200 | 15.54 | 23.71 | 29.9 |  |  | 3.69 | true |
| gsi/query | 800 (< 900) | fixed | 300 | 300 | 15.47 | 26.38 | 29.66 |  |  | 3.35 | true |
| gsi/query | 800 (< 900) | knee | 400 | 400 | 15.17 | 27.58 | 30 |  |  | 3.25 | true |
| gsi/query | 800 (< 900) | knee | 800 | 800 | 15.68 | 31.94 | 48.29 |  |  | 2.9 | true |
| gsi/query | 800 (< 900) | knee | 1600 | 0 | - | - | - | gsi_not_visible=26514 lg_overload=2767 server_5xx=8 timeout=2711 |  | - | false |
| gsi/query | 800 (< 900) | knee | 1200 | 0 | - | - | - | gsi_not_visible=19604 lg_overload=492 server_5xx=1206 timeout=2684 transport=14 |  | - | false |
| gsi/query | 800 (< 900) | knee | 1000 | 0 | - | - | - | gsi_not_visible=1619 server_5xx=10251 timeout=5767 transport=2362 |  | - | false |
| gsi/query | 800 (< 900) | knee | 900 | 0 | - | - | - | timeout=12752 transport=5248 |  | - | false |
| kv/getitem-1kb | 7500 (< 8000) | fixed | 4000 | 3999.93 | 1.33 | 2.69 | 3.49 |  |  | 0.24 | true |
| kv/getitem-1kb | 7500 (< 8000) | fixed | 8000 | 7999.97 | 1.77 | 320.77 | 352.77 |  |  | 0.19 | false |
| kv/getitem-1kb | 7500 (< 8000) | fixed | 12000 | 11999.27 | 1.74 | 349.95 | 426.24 |  |  | 0.18 | false |
| kv/getitem-1kb | 7500 (< 8000) | knee | 6000 | 5999.8 | 1.41 | 2.53 | 3.63 |  |  | 0.21 | true |
| kv/getitem-1kb | 7500 (< 8000) | knee | 7000 | 6999.9 | 1.43 | 3.33 | 75.97 |  |  | 0.2 | true |
| kv/getitem-1kb | 7500 (< 8000) | knee | 7500 | 7499.9 | 1.44 | 2.61 | 24.26 |  |  | 0.2 | true |
| kv/mixed-rw | 11000 (< 12000) | fixed | 4000 | 3999.93 | 1.6 | 3.71 | 39.04 |  |  | 0.35 | true |
| kv/mixed-rw | 11000 (< 12000) | fixed | 8000 | 7999.83 | 1.48 | 93.89 | 430.85 |  |  | 0.29 | true |
| kv/mixed-rw | 11000 (< 12000) | fixed | 12000 | 10736.53 | 375.81 | 2648.06 | 3411.97 | lg_overload=37900 |  | 0.31 | false |
| kv/mixed-rw | 11000 (< 12000) | knee | 10000 | 9999.65 | 1.47 | 34.69 | 42.98 |  |  | 0.29 | true |
| kv/mixed-rw | 11000 (< 12000) | knee | 11000 | 10999.95 | 1.47 | 47.84 | 95.3 |  |  | 0.28 | true |
| kv/putitem-1kb | 3718.75 (< 3937.5) | fixed | 1750 | 1749.9 | 1.77 | 39.52 | 44.83 |  |  | 0.5 | true |
| kv/putitem-1kb | 3718.75 (< 3937.5) | fixed | 3500 | 3499.87 | 1.91 | 43.04 | 57.15 |  |  | 0.49 | true |
| kv/putitem-1kb | 3718.75 (< 3937.5) | fixed | 5250 | 4658.17 | 1754.11 | 2109.44 | 2142.21 | lg_overload=17755 |  | 0.5 | false |
| kv/putitem-1kb | 3718.75 (< 3937.5) | knee | 4375 | 4374.6 | 783.87 | 1020.42 | 1030.66 |  |  | 0.5 | false |
| kv/putitem-1kb | 3718.75 (< 3937.5) | knee | 3937.5 | 3489.95 | 27.17 | 4333.57 | 4354.05 | lg_overload=8950 |  | 0.47 | false |
| kv/putitem-1kb | 3718.75 (< 3937.5) | knee | 3718.75 | 3718.7 | 1.79 | 40.61 | 43.33 |  |  | 0.48 | true |
| kv/updateitem-1kb | 1992.19 (< 2125) | fixed | 1062.5 | 1062.5 | 1.81 | 36.38 | 42.4 |  |  | 0.64 | true |
| kv/updateitem-1kb | 1992.19 (< 2125) | fixed | 2125 | 2125 | 28.51 | 3637.25 | 3700.74 |  |  | 0.65 | false |
| kv/updateitem-1kb | 1992.19 (< 2125) | fixed | 3187.5 | 3187.43 | 1218.56 | 1497.09 | 1506.3 |  |  | 0.65 | false |
| kv/updateitem-1kb | 1992.19 (< 2125) | knee | 1593.75 | 1593.6 | 1.74 | 39.9 | 44.45 |  |  | 0.64 | true |
| kv/updateitem-1kb | 1992.19 (< 2125) | knee | 1859.38 | 1859.3 | 1.77 | 40.61 | 45.15 |  |  | 0.63 | true |
| kv/updateitem-1kb | 1992.19 (< 2125) | knee | 1992.19 | 1992.05 | 1.76 | 40.54 | 43.71 |  |  | 0.64 | true |
| query/pk-range | 1700 (< 1800) | fixed | 400 | 400 | 3.3 | 4.94 | 5.65 |  |  | 2.71 | true |
| query/pk-range | 1700 (< 1800) | fixed | 800 | 800 | 3.65 | 4.42 | 6.16 |  |  | 2.86 | true |
| query/pk-range | 1700 (< 1800) | fixed | 1200 | 1200 | 3.95 | 5.93 | 12.64 |  |  | 3.15 | true |
| query/pk-range | 1700 (< 1800) | knee | 1600 | 1600 | 4.89 | 7.31 | 9.5 |  |  | 3.33 | true |
| query/pk-range | 1700 (< 1800) | knee | 3200 | 1878.45 | 4554.75 | 5042.18 | 5046.27 | lg_overload=26431 |  | 3.72 | false |
| query/pk-range | 1700 (< 1800) | knee | 2400 | 1977.15 | 4542.46 | 4583.42 | 4587.52 | lg_overload=8457 |  | 3.54 | false |
| query/pk-range | 1700 (< 1800) | knee | 2000 | 1999.95 | 1957.89 | 3497.98 | 3520.51 |  |  | 3.58 | false |
| query/pk-range | 1700 (< 1800) | knee | 1800 | 1800 | 6.1 | 416.26 | 434.18 |  |  | 3.48 | false |
| query/pk-range | 1700 (< 1800) | knee | 1700 | 1699.95 | 5.37 | 11.01 | 17.92 |  |  | 3.37 | true |
| scan/full | 8.91 (< 9.5) | fixed | 2.38 | 2.37 | 346.62 | 360.96 | 360.96 |  |  | 387.89 | true |
| scan/full | 8.91 (< 9.5) | fixed | 4.75 | 4.73 | 439.3 | 496.38 | 498.69 |  |  | 486.62 | true |
| scan/full | 8.91 (< 9.5) | fixed | 7.13 | 7.1 | 558.59 | 909.31 | 929.79 |  |  | 615.92 | true |
| scan/full | 8.91 (< 9.5) | knee | 9.5 | 9.5 | 18219.01 | 20955.13 | 21102.59 |  |  | 441.21 | false |
| scan/full | 8.91 (< 9.5) | knee | 8.31 | 8.3 | 673.79 | 782.85 | 786.94 |  |  | 671.39 | true |
| scan/full | 8.91 (< 9.5) | knee | 8.91 | 8.9 | 783.36 | 849.41 | 893.44 |  |  | 687.53 | true |
| txn/twi-hotset | none passed | fixed | 300 | 0 | - | - | - | timeout=9000 |  | - | false |
| txn/twi-hotset | none passed | fixed | 600 | 0 | - | - | - | timeout=18000 |  | - | false |
| txn/twi-hotset | none passed | fixed | 900 | 0 | - | - | - | timeout=19127 transport=7872 |  | - | false |
| txn/twi-hotset | none passed | knee | 150 | 0 | - | - | - | server_5xx=1496 timeout=1504 |  | - | false |
| txn/twi-hotset | none passed | knee | 75 | 0 | - | - | - | server_5xx=1115 timeout=385 |  | - | false |
| txn/twi-hotset | none passed | knee | 37.5 | 0 | - | - | - | server_5xx=408 timeout=342 |  | - | false |
| txn/twi-hotset | none passed | knee | 18.75 | 0 | - | - | - | timeout=375 |  | - | false |
| txn/twi-hotset | none passed | knee | 9.38 | 0 | - | - | - | timeout=188 |  | - | false |
| txn/twi-hotset | none passed | knee | 4.69 | 0 | - | - | - | timeout=94 |  | - | false |
