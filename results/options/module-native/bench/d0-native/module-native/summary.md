# module-native full

Started 2026-11-26T03:20:26Z, wall 3149 s, server CPUs 16-23, loadgen CPUs 24-31.
Durability: {"requested":"everysec","valkey_appendonly":"yes","valkey_appendfsync":"everysec","valkey_version":"255.255.255","layout":"module-native"}

Uptime before:  03:20:26 up 11 days, 57 min,  0 users,  load average: 12.54, 7.13, 4.99
Uptime after:  04:12:55 up 11 days,  1:50,  0 users,  load average: 9.61, 4.86, 4.72

Storage per kv item (1 KB value): 1201 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | 48000 (< 96000) | fixed | 1500 | 1499.97 | 1.25 | 2.5 | 2.92 |  | ccf=67874 | 0.23 | true |
| cond/put-contention | 48000 (< 96000) | fixed | 3000 | 2999.98 | 1.27 | 2.34 | 2.86 |  | ccf=135729 | 0.22 | true |
| cond/put-contention | 48000 (< 96000) | fixed | 4500 | 4499.9 | 1.35 | 2.3 | 3.08 |  | ccf=203580 | 0.21 | true |
| cond/put-contention | 48000 (< 96000) | knee | 6000 | 5999.97 | 1.43 | 2.46 | 2.71 |  | ccf=135726 | 0.2 | true |
| cond/put-contention | 48000 (< 96000) | knee | 12000 | 11999.4 | 1.77 | 3.11 | 3.48 |  | ccf=271439 | 0.17 | true |
| cond/put-contention | 48000 (< 96000) | knee | 24000 | 23999.07 | 1.78 | 4.19 | 14.92 |  | ccf=542849 | 0.16 | true |
| cond/put-contention | 48000 (< 96000) | knee | 48000 | 47998.2 | 2.55 | 38.66 | 89.54 |  | ccf=1085715 | 0.15 | true |
| cond/put-contention | 48000 (< 96000) | knee | 96000 | 47600 | 156.16 | 323.33 | 390.91 | lg_overload=1451843 | ccf=811581 | 0.13 | false |
| gsi/query | >= 6400 | fixed | 100 | 100 | 2.53 | 3.74 | 4.14 |  |  | 1.05 | true |
| gsi/query | >= 6400 | fixed | 200 | 200 | 1.94 | 3.58 | 4 |  |  | 0.97 | true |
| gsi/query | >= 6400 | fixed | 300 | 300 | 2.19 | 3.43 | 3.69 |  |  | 0.94 | true |
| gsi/query | >= 6400 | knee | 400 | 400 | 1.81 | 3.44 | 3.66 |  |  | 0.92 | true |
| gsi/query | >= 6400 | knee | 800 | 800 | 1.88 | 3.9 | 4.1 |  |  | 0.88 | true |
| gsi/query | >= 6400 | knee | 1600 | 1600 | 1.88 | 2.73 | 3.38 |  |  | 0.85 | true |
| gsi/query | >= 6400 | knee | 3200 | 3199.9 | 2.07 | 3 | 8.08 |  |  | 0.84 | true |
| gsi/query | >= 6400 | knee | 6400 | 6399.9 | 3.03 | 11.6 | 13.82 |  |  | 0.71 | true |
| kv/getitem-1kb | 56000 (< 64000) | fixed | 4000 | 3999.97 | 1.28 | 2.76 | 3.15 |  |  | 0.21 | true |
| kv/getitem-1kb | 56000 (< 64000) | fixed | 8000 | 7999.82 | 1.42 | 2.42 | 2.71 |  |  | 0.18 | true |
| kv/getitem-1kb | 56000 (< 64000) | fixed | 12000 | 11999.75 | 1.56 | 2.75 | 3.45 |  |  | 0.16 | true |
| kv/getitem-1kb | 56000 (< 64000) | knee | 16000 | 15999.87 | 1.77 | 3.1 | 4.68 |  |  | 0.15 | true |
| kv/getitem-1kb | 56000 (< 64000) | knee | 32000 | 31999.7 | 1.71 | 4.4 | 9.77 |  |  | 0.14 | true |
| kv/getitem-1kb | 56000 (< 64000) | knee | 64000 | 25511.47 | 124.1 | 343.04 | 460.29 | lg_overload=564836 transport=589785 |  | 0.16 | false |
| kv/getitem-1kb | 56000 (< 64000) | knee | 48000 | 48000 | 2.1 | 5.86 | 11.38 |  |  | 0.14 | true |
| kv/getitem-1kb | 56000 (< 64000) | knee | 56000 | 56000 | 2.95 | 10.66 | 18.46 |  |  | 0.13 | true |
| kv/mixed-rw | 48000 (< 56000) | fixed | 4000 | 3999.92 | 1.29 | 2.48 | 3.13 |  |  | 0.22 | true |
| kv/mixed-rw | 48000 (< 56000) | fixed | 8000 | 7999.98 | 1.47 | 2.65 | 3.2 |  |  | 0.2 | true |
| kv/mixed-rw | 48000 (< 56000) | fixed | 12000 | 11999.8 | 1.76 | 3.13 | 4.71 |  |  | 0.18 | true |
| kv/mixed-rw | 48000 (< 56000) | knee | 16000 | 15999.53 | 1.71 | 3.35 | 7.92 |  |  | 0.17 | true |
| kv/mixed-rw | 48000 (< 56000) | knee | 32000 | 31999.37 | 1.74 | 6.79 | 14.86 |  |  | 0.16 | true |
| kv/mixed-rw | 48000 (< 56000) | knee | 64000 | 44065.6 | 185.47 | 341.5 | 392.96 | lg_overload=597992 |  | 0.12 | false |
| kv/mixed-rw | 48000 (< 56000) | knee | 48000 | 47999 | 2.43 | 9.3 | 20.56 |  |  | 0.15 | true |
| kv/mixed-rw | 48000 (< 56000) | knee | 56000 | 44841.3 | 176.64 | 335.1 | 395.78 | lg_overload=334745 |  | 0.12 | false |
| kv/putitem-1kb | 42000 (< 56000) | fixed | 1750 | 1749.98 | 1.26 | 2.54 | 3.18 |  |  | 0.25 | true |
| kv/putitem-1kb | 42000 (< 56000) | fixed | 3500 | 3499.97 | 1.37 | 2.29 | 4.24 |  |  | 0.24 | true |
| kv/putitem-1kb | 42000 (< 56000) | fixed | 5250 | 5249.93 | 1.46 | 2.7 | 5.32 |  |  | 0.23 | true |
| kv/putitem-1kb | 42000 (< 56000) | knee | 7000 | 6999.63 | 1.82 | 2.99 | 9.78 |  |  | 0.22 | true |
| kv/putitem-1kb | 42000 (< 56000) | knee | 14000 | 13999.57 | 1.67 | 3.6 | 14.03 |  |  | 0.2 | true |
| kv/putitem-1kb | 42000 (< 56000) | knee | 28000 | 27998.67 | 1.89 | 10.34 | 18.93 |  |  | 0.18 | true |
| kv/putitem-1kb | 42000 (< 56000) | knee | 56000 | 39984.83 | 199.42 | 405.76 | 484.35 | lg_overload=480353 |  | 0.15 | false |
| kv/putitem-1kb | 42000 (< 56000) | knee | 42000 | 41999.4 | 2.82 | 26.05 | 45.66 |  |  | 0.16 | true |
| kv/updateitem-1kb | 34000 (< 68000) | fixed | 1062.5 | 1062.48 | 1.27 | 2.52 | 3.09 |  |  | 0.3 | true |
| kv/updateitem-1kb | 34000 (< 68000) | fixed | 2125 | 2124.98 | 1.34 | 2.23 | 2.7 |  |  | 0.28 | true |
| kv/updateitem-1kb | 34000 (< 68000) | fixed | 3187.5 | 3187.5 | 1.42 | 2.41 | 4.12 |  |  | 0.27 | true |
| kv/updateitem-1kb | 34000 (< 68000) | knee | 4250 | 4250 | 1.52 | 2.76 | 9.72 |  |  | 0.27 | true |
| kv/updateitem-1kb | 34000 (< 68000) | knee | 8500 | 8499.87 | 1.62 | 3.29 | 10.62 |  |  | 0.24 | true |
| kv/updateitem-1kb | 34000 (< 68000) | knee | 17000 | 16999.73 | 1.68 | 5.66 | 17.09 |  |  | 0.22 | true |
| kv/updateitem-1kb | 34000 (< 68000) | knee | 34000 | 33999.7 | 2.78 | 20.7 | 25.79 |  |  | 0.19 | true |
| kv/updateitem-1kb | 34000 (< 68000) | knee | 68000 | 38098.47 | 213.76 | 351.23 | 404.74 | lg_overload=896984 |  | 0.19 | false |
| query/pk-range | 4800 (< 5600) | fixed | 400 | 400 | 3.15 | 4.41 | 4.62 |  |  | 1.43 | true |
| query/pk-range | 4800 (< 5600) | fixed | 800 | 800 | 3.15 | 3.89 | 4.17 |  |  | 1.37 | true |
| query/pk-range | 4800 (< 5600) | fixed | 1200 | 1200 | 3.12 | 4.17 | 4.36 |  |  | 1.4 | true |
| query/pk-range | 4800 (< 5600) | knee | 1600 | 1599.97 | 3.23 | 4.26 | 4.57 |  |  | 1.42 | true |
| query/pk-range | 4800 (< 5600) | knee | 3200 | 3200 | 3.6 | 5.49 | 10.82 |  |  | 1.48 | true |
| query/pk-range | 4800 (< 5600) | knee | 6400 | 3982.2 | 2052.09 | 2560 | 2705.41 | lg_overload=72534 |  | 1.69 | false |
| query/pk-range | 4800 (< 5600) | knee | 4800 | 4799.93 | 5.7 | 12.37 | 18.86 |  |  | 1.5 | true |
| query/pk-range | 4800 (< 5600) | knee | 5600 | 4013.57 | 2053.12 | 2842.62 | 3008.51 | lg_overload=47593 |  | 1.68 | false |
| scan/full | 23.75 (< 28.5) | fixed | 2.38 | 2.38 | 216.83 | 227.33 | 230.4 |  |  | 160.14 | true |
| scan/full | 23.75 (< 28.5) | fixed | 4.75 | 4.75 | 213.25 | 242.05 | 247.42 |  |  | 154.77 | true |
| scan/full | 23.75 (< 28.5) | fixed | 7.13 | 7.12 | 308.48 | 351.74 | 374.27 |  |  | 174.22 | true |
| scan/full | 23.75 (< 28.5) | knee | 9.5 | 9.5 | 363.52 | 413.7 | 421.63 |  |  | 212.18 | true |
| scan/full | 23.75 (< 28.5) | knee | 19 | 19 | 388.86 | 442.62 | 457.22 |  |  | 259.86 | true |
| scan/full | 23.75 (< 28.5) | knee | 38 | 13.5 | 11649.02 | 19038.21 | 22183.94 | server_5xx=735 |  | 506.67 | false |
| scan/full | 23.75 (< 28.5) | knee | 28.5 | 20.93 | 9486.33 | 17711.1 | 20168.7 | server_5xx=227 |  | 333.71 | false |
| scan/full | 23.75 (< 28.5) | knee | 23.75 | 23.73 | 449.79 | 500.99 | 517.12 |  |  | 282.47 | true |
| txn/twi-hotset | >= 19200 | fixed | 300 | 300 | 1.46 | 2.71 | 2.86 |  |  | 0.49 | true |
| txn/twi-hotset | >= 19200 | fixed | 600 | 600 | 1.05 | 2.25 | 2.82 |  |  | 0.45 | true |
| txn/twi-hotset | >= 19200 | fixed | 900 | 900 | 1.44 | 2.37 | 2.9 |  |  | 0.42 | true |
| txn/twi-hotset | >= 19200 | knee | 1200 | 1199.97 | 1.38 | 2.42 | 2.62 |  |  | 0.41 | true |
| txn/twi-hotset | >= 19200 | knee | 2400 | 2400 | 1.59 | 2.8 | 3.25 |  |  | 0.4 | true |
| txn/twi-hotset | >= 19200 | knee | 4800 | 4799.8 | 1.64 | 3.17 | 3.46 |  |  | 0.38 | true |
| txn/twi-hotset | >= 19200 | knee | 9600 | 9599.87 | 1.65 | 4.43 | 16.59 |  |  | 0.37 | true |
| txn/twi-hotset | >= 19200 | knee | 19200 | 19199.43 | 5.12 | 76.48 | 89.79 |  |  | 0.29 | true |
