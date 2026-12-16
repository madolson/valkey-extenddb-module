# module-native full

Started 2026-11-30T10:58:14Z, wall 2070 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"everysec","valkey_appendonly":"yes","valkey_appendfsync":"everysec","valkey_version":"255.255.255","layout":"module-native"}

Uptime before:  10:58:14 up 15 days,  8:35,  0 users,  load average: 3.83, 2.72, 2.79
Uptime after:  11:32:44 up 15 days,  9:09,  0 users,  load average: 12.39, 8.51, 8.38

Storage per kv item (1 KB value): 1200 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | 48000 (< 72000) | fixed | 1500 | 1499.93 | 1.26 | 2.67 | 3.06 |  | ccf=33981 | 0.22 | true |
| cond/put-contention | 48000 (< 72000) | fixed | 3000 | 2999.83 | 1.31 | 2.37 | 3.03 |  | ccf=67861 | 0.23 | true |
| cond/put-contention | 48000 (< 72000) | fixed | 4500 | 4499.9 | 1.42 | 2.39 | 2.93 |  | ccf=101829 | 0.21 | true |
| cond/put-contention | 48000 (< 72000) | knee | 6000 | 5999.5 | 1.48 | 2.52 | 2.98 |  | ccf=90478 | 0.2 | true |
| cond/put-contention | 48000 (< 72000) | knee | 12000 | 11999.6 | 1.81 | 3.42 | 9.05 |  | ccf=180960 | 0.17 | true |
| cond/put-contention | 48000 (< 72000) | knee | 24000 | 23999.8 | 1.87 | 11.7 | 18.94 |  | ccf=361951 | 0.15 | true |
| cond/put-contention | 48000 (< 72000) | knee | 48000 | 47998.85 | 2.86 | 33.31 | 78.53 |  | ccf=723808 | 0.15 | true |
| cond/put-contention | 48000 (< 72000) | knee | 96000 | 44151.9 | 169.22 | 462.59 | 489.47 | lg_overload=1036920 | ccf=478647 | 0.16 | false |
| cond/put-contention | 48000 (< 72000) | knee | 72000 | 44977.65 | 117.18 | 566.27 | 587.78 | lg_overload=540397 | ccf=569810 | 0.16 | false |
| gsi/query | >= 12800 | fixed | 100 | 100 | 2.28 | 56.67 | 76.8 |  |  | 1 | true |
| gsi/query | >= 12800 | fixed | 200 | 200 | 1.94 | 3.51 | 3.71 |  |  | 0.89 | true |
| gsi/query | >= 12800 | fixed | 300 | 300 | 2.3 | 52.77 | 72.58 |  |  | 1 | true |
| gsi/query | >= 12800 | knee | 400 | 400 | 1.96 | 4.78 | 5.91 |  |  | 0.9 | true |
| gsi/query | >= 12800 | knee | 800 | 800 | 1.95 | 4.64 | 6.29 |  |  | 0.82 | true |
| gsi/query | >= 12800 | knee | 1600 | 1599.95 | 1.9 | 4.31 | 5.69 |  |  | 0.79 | true |
| gsi/query | >= 12800 | knee | 3200 | 3199.95 | 2.12 | 5.15 | 7.95 |  |  | 0.77 | true |
| gsi/query | >= 12800 | knee | 6400 | 6399.95 | 2.68 | 9.9 | 12.08 |  |  | 0.69 | true |
| gsi/query | >= 12800 | knee | 12800 | 12799.8 | 4.67 | 19.02 | 38.53 |  |  | 0.56 | true |
| kv/getitem-1kb | 26000 (< 28000) | fixed | 4000 | 4000 | 1.33 | 2.26 | 3 |  |  | 0.21 | true |
| kv/getitem-1kb | 26000 (< 28000) | fixed | 8000 | 7999.6 | 1.46 | 2.48 | 2.76 |  |  | 0.19 | true |
| kv/getitem-1kb | 26000 (< 28000) | fixed | 12000 | 11999.77 | 1.69 | 2.86 | 3.68 |  |  | 0.16 | true |
| kv/getitem-1kb | 26000 (< 28000) | knee | 16000 | 15999.15 | 1.86 | 14.54 | 31.79 |  |  | 0.15 | true |
| kv/getitem-1kb | 26000 (< 28000) | knee | 32000 | 30093.1 | 1.98 | 433.15 | 556.03 | lg_overload=24960 transport=13149 |  | 0.15 | false |
| kv/getitem-1kb | 26000 (< 28000) | knee | 24000 | 23999.45 | 1.78 | 3.45 | 7.2 |  |  | 0.15 | true |
| kv/getitem-1kb | 26000 (< 28000) | knee | 28000 | 27050.3 | 2.06 | 577.54 | 698.88 | lg_overload=18968 |  | 0.15 | false |
| kv/getitem-1kb | 26000 (< 28000) | knee | 26000 | 25998.95 | 1.89 | 11.24 | 45.66 |  |  | 0.15 | true |
| kv/mixed-rw | 48000 (< 52000) | fixed | 4000 | 4000 | 1.35 | 2.37 | 3.21 |  |  | 0.22 | true |
| kv/mixed-rw | 48000 (< 52000) | fixed | 8000 | 7999.93 | 1.57 | 2.76 | 3.76 |  |  | 0.2 | true |
| kv/mixed-rw | 48000 (< 52000) | fixed | 12000 | 11999.9 | 1.77 | 3.22 | 6.14 |  |  | 0.18 | true |
| kv/mixed-rw | 48000 (< 52000) | knee | 16000 | 15999.55 | 1.73 | 3.32 | 5.2 |  |  | 0.17 | true |
| kv/mixed-rw | 48000 (< 52000) | knee | 32000 | 31999.35 | 1.75 | 5.31 | 12.93 |  |  | 0.16 | true |
| kv/mixed-rw | 48000 (< 52000) | knee | 64000 | 53363.95 | 151.68 | 307.71 | 335.1 | lg_overload=212674 |  | 0.14 | false |
| kv/mixed-rw | 48000 (< 52000) | knee | 48000 | 47999.95 | 2.38 | 11.82 | 20.98 |  |  | 0.15 | true |
| kv/mixed-rw | 48000 (< 52000) | knee | 56000 | 54112.75 | 105.6 | 265.98 | 319.23 | lg_overload=37700 |  | 0.14 | false |
| kv/mixed-rw | 48000 (< 52000) | knee | 52000 | 51087 | 111.17 | 240.13 | 263.94 | lg_overload=18233 |  | 0.14 | false |
| kv/putitem-1kb | 42000 (< 49000) | fixed | 1750 | 1750 | 1.27 | 2.4 | 3.06 |  |  | 0.25 | true |
| kv/putitem-1kb | 42000 (< 49000) | fixed | 3500 | 3499.87 | 1.39 | 2.33 | 2.66 |  |  | 0.24 | true |
| kv/putitem-1kb | 42000 (< 49000) | fixed | 5250 | 5249.93 | 1.61 | 2.75 | 7.97 |  |  | 0.23 | true |
| kv/putitem-1kb | 42000 (< 49000) | knee | 7000 | 6999.5 | 1.85 | 2.96 | 7.25 |  |  | 0.22 | true |
| kv/putitem-1kb | 42000 (< 49000) | knee | 14000 | 13999.4 | 1.7 | 3.56 | 12.02 |  |  | 0.2 | true |
| kv/putitem-1kb | 42000 (< 49000) | knee | 28000 | 27999.4 | 1.93 | 9.35 | 16.83 |  |  | 0.18 | true |
| kv/putitem-1kb | 42000 (< 49000) | knee | 56000 | 47095.1 | 169.34 | 313.86 | 367.1 | lg_overload=178066 |  | 0.15 | false |
| kv/putitem-1kb | 42000 (< 49000) | knee | 42000 | 41999.05 | 2.65 | 17.55 | 27.25 |  |  | 0.16 | true |
| kv/putitem-1kb | 42000 (< 49000) | knee | 49000 | 47145.55 | 159.36 | 377.86 | 437.5 | lg_overload=37055 |  | 0.15 | false |
| kv/updateitem-1kb | 34000 (< 51000) | fixed | 1062.5 | 1062.47 | 1.38 | 3.33 | 4.58 |  |  | 0.32 | true |
| kv/updateitem-1kb | 34000 (< 51000) | fixed | 2125 | 2124.9 | 1.4 | 3.16 | 4.79 |  |  | 0.28 | true |
| kv/updateitem-1kb | 34000 (< 51000) | fixed | 3187.5 | 3187.43 | 1.42 | 2.65 | 4.78 |  |  | 0.27 | true |
| kv/updateitem-1kb | 34000 (< 51000) | knee | 4250 | 4249.75 | 1.63 | 2.79 | 6.34 |  |  | 0.27 | true |
| kv/updateitem-1kb | 34000 (< 51000) | knee | 8500 | 8499.3 | 1.67 | 3.49 | 10.3 |  |  | 0.24 | true |
| kv/updateitem-1kb | 34000 (< 51000) | knee | 17000 | 16999.65 | 1.71 | 5.55 | 15.69 |  |  | 0.22 | true |
| kv/updateitem-1kb | 34000 (< 51000) | knee | 34000 | 33999.75 | 2.63 | 19.79 | 23.58 |  |  | 0.19 | true |
| kv/updateitem-1kb | 34000 (< 51000) | knee | 68000 | 38208.05 | 211.71 | 373.76 | 428.54 | lg_overload=595830 |  | 0.19 | false |
| kv/updateitem-1kb | 34000 (< 51000) | knee | 51000 | 38011.35 | 213.38 | 366.34 | 423.68 | lg_overload=259728 |  | 0.19 | false |
| query/pk-range | 4800 (< 5200) | fixed | 400 | 400 | 3.01 | 4.27 | 4.62 |  |  | 1.47 | true |
| query/pk-range | 4800 (< 5200) | fixed | 800 | 800 | 3.23 | 4.14 | 4.54 |  |  | 1.42 | true |
| query/pk-range | 4800 (< 5200) | fixed | 1200 | 1199.97 | 3.23 | 4.29 | 4.65 |  |  | 1.44 | true |
| query/pk-range | 4800 (< 5200) | knee | 1600 | 1600 | 3.4 | 4.43 | 5.02 |  |  | 1.43 | true |
| query/pk-range | 4800 (< 5200) | knee | 3200 | 3199.95 | 3.74 | 5.42 | 9.46 |  |  | 1.49 | true |
| query/pk-range | 4800 (< 5200) | knee | 6400 | 3920 | 2109.44 | 2877.44 | 3049.47 | lg_overload=49597 |  | 1.69 | false |
| query/pk-range | 4800 (< 5200) | knee | 4800 | 4799.9 | 6.88 | 12.27 | 16.08 |  |  | 1.52 | true |
| query/pk-range | 4800 (< 5200) | knee | 5600 | 4018.9 | 2061.31 | 2836.48 | 3055.62 | lg_overload=31619 |  | 1.68 | false |
| query/pk-range | 4800 (< 5200) | knee | 5200 | 4213 | 1974.27 | 2592.77 | 2707.46 | lg_overload=19738 |  | 1.61 | false |
| scan/full | 23.75 (< 26.13) | fixed | 2.38 | 2.37 | 217.98 | 241.02 | 241.02 |  |  | 166.34 | true |
| scan/full | 23.75 (< 26.13) | fixed | 4.75 | 4.73 | 216.96 | 316.93 | 367.62 |  |  | 160.49 | true |
| scan/full | 23.75 (< 26.13) | fixed | 7.13 | 7.1 | 323.58 | 377.34 | 383.49 |  |  | 183.9 | true |
| scan/full | 23.75 (< 26.13) | knee | 9.5 | 9.5 | 354.05 | 408.83 | 410.88 |  |  | 211.37 | true |
| scan/full | 23.75 (< 26.13) | knee | 19 | 19 | 385.28 | 436.22 | 439.04 |  |  | 262.74 | true |
| scan/full | 23.75 (< 26.13) | knee | 38 | 15.5 | 12787.71 | 20201.47 | 20709.38 | server_5xx=449 timeout=1 |  | 447.03 | false |
| scan/full | 23.75 (< 26.13) | knee | 28.5 | 28.45 | 8396.8 | 14712.83 | 15712.26 | server_5xx=1 |  | 247.52 | false |
| scan/full | 23.75 (< 26.13) | knee | 23.75 | 23.75 | 451.84 | 506.62 | 518.14 |  |  | 285.47 | true |
| scan/full | 23.75 (< 26.13) | knee | 26.13 | 26.1 | 3246.08 | 7303.17 | 7815.17 |  |  | 271.8 | false |
| txn/twi-hotset | 19200 (< 38400) | fixed | 300 | 300 | 1.46 | 2.77 | 3.89 |  |  | 0.51 | true |
| txn/twi-hotset | 19200 (< 38400) | fixed | 600 | 600 | 1.21 | 2.14 | 2.84 |  |  | 0.45 | true |
| txn/twi-hotset | 19200 (< 38400) | fixed | 900 | 900 | 1.43 | 2.38 | 2.66 |  |  | 0.43 | true |
| txn/twi-hotset | 19200 (< 38400) | knee | 1200 | 1199.95 | 1.38 | 2.44 | 2.65 |  |  | 0.41 | true |
| txn/twi-hotset | 19200 (< 38400) | knee | 2400 | 2400 | 1.62 | 2.79 | 3.86 |  |  | 0.4 | true |
| txn/twi-hotset | 19200 (< 38400) | knee | 4800 | 4799.6 | 1.66 | 3.21 | 4.5 |  |  | 0.38 | true |
| txn/twi-hotset | 19200 (< 38400) | knee | 9600 | 9599.75 | 1.69 | 16.8 | 25.04 |  |  | 0.37 | true |
| txn/twi-hotset | 19200 (< 38400) | knee | 19200 | 19199.55 | 4.84 | 55.46 | 62.5 |  |  | 0.29 | true |
| txn/twi-hotset | 19200 (< 38400) | knee | 38400 | 19410.05 | 418.82 | 581.63 | 644.1 | lg_overload=379796 |  | 0.37 | false |
