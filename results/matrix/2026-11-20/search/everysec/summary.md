# search full

Started 2026-11-20T10:49:57Z, wall 1512 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"everysec","valkey_appendonly":"yes","valkey_appendfsync":"everysec","valkey_version":"255.255.255","layout":"search"}

Uptime before:  10:49:57 up 5 days,  8:27,  0 users,  load average: 2.08, 2.47, 3.28
Uptime after:  11:15:09 up 5 days,  8:52,  0 users,  load average: 2.14, 2.10, 3.02

Storage per kv item (1 KB value): 1433 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | >= 12000 | fixed | 1500 | 1499.97 | 1.32 | 2.35 | 2.96 |  | ccf=33982 | 0.25 | true |
| cond/put-contention | >= 12000 | fixed | 3000 | 2999.97 | 1.39 | 2.47 | 2.87 |  | ccf=67865 | 0.24 | true |
| cond/put-contention | >= 12000 | fixed | 4500 | 4499.97 | 1.53 | 2.76 | 3.18 |  | ccf=101831 | 0.24 | true |
| cond/put-contention | >= 12000 | knee | 6000 | 5999.93 | 1.62 | 2.91 | 3.28 |  | ccf=135725 | 0.22 | true |
| cond/put-contention | >= 12000 | knee | 12000 | 11999.7 | 1.62 | 3.32 | 5.99 |  | ccf=271447 | 0.2 | true |
| gsi/query | >= 800 | fixed | 100 | 100 | 2.92 | 4.68 | 34.17 |  |  | 1.73 | true |
| gsi/query | >= 800 | fixed | 200 | 200 | 2.71 | 4.11 | 4.6 |  |  | 1.46 | true |
| gsi/query | >= 800 | fixed | 300 | 300 | 2.52 | 4.34 | 4.71 |  |  | 1.37 | true |
| gsi/query | >= 800 | knee | 400 | 400 | 2.61 | 3.97 | 4.51 |  |  | 1.33 | true |
| gsi/query | >= 800 | knee | 800 | 800 | 2.62 | 4.33 | 4.79 |  |  | 1.27 | true |
| kv/getitem-1kb | >= 32000 | fixed | 4000 | 3999.9 | 1.37 | 2.26 | 2.78 |  |  | 0.21 | true |
| kv/getitem-1kb | >= 32000 | fixed | 8000 | 7999.93 | 1.47 | 2.57 | 2.88 |  |  | 0.18 | true |
| kv/getitem-1kb | >= 32000 | fixed | 12000 | 11999.53 | 1.79 | 2.97 | 3.34 |  |  | 0.16 | true |
| kv/getitem-1kb | >= 32000 | knee | 16000 | 15998.87 | 1.72 | 3.26 | 8.01 |  |  | 0.16 | true |
| kv/getitem-1kb | >= 32000 | knee | 32000 | 31999.77 | 1.69 | 8.48 | 12.92 |  |  | 0.15 | true |
| kv/mixed-rw | >= 32000 | fixed | 4000 | 4000 | 1.38 | 2.38 | 3.46 |  |  | 0.24 | true |
| kv/mixed-rw | >= 32000 | fixed | 8000 | 7999.7 | 1.78 | 2.92 | 3.23 |  |  | 0.19 | true |
| kv/mixed-rw | >= 32000 | fixed | 12000 | 11999.43 | 1.64 | 3.21 | 7.23 |  |  | 0.19 | true |
| kv/mixed-rw | >= 32000 | knee | 16000 | 15999.13 | 1.64 | 3.92 | 26.99 |  |  | 0.18 | true |
| kv/mixed-rw | >= 32000 | knee | 32000 | 31999.97 | 1.95 | 10.94 | 17.02 |  |  | 0.16 | true |
| kv/putitem-1kb | >= 14000 | fixed | 1750 | 1749.97 | 1.33 | 2.36 | 3.76 |  |  | 0.3 | true |
| kv/putitem-1kb | >= 14000 | fixed | 3500 | 3499.9 | 1.41 | 2.48 | 5.13 |  |  | 0.26 | true |
| kv/putitem-1kb | >= 14000 | fixed | 5250 | 5250 | 1.77 | 2.9 | 6.48 |  |  | 0.24 | true |
| kv/putitem-1kb | >= 14000 | knee | 7000 | 6999.8 | 1.65 | 3.05 | 11.4 |  |  | 0.23 | true |
| kv/putitem-1kb | >= 14000 | knee | 14000 | 13999.93 | 1.56 | 5.58 | 16.99 |  |  | 0.22 | true |
| kv/updateitem-1kb | >= 8500 | fixed | 1062.5 | 1062.47 | 1.37 | 2.24 | 2.72 |  |  | 0.35 | true |
| kv/updateitem-1kb | >= 8500 | fixed | 2125 | 2125 | 1.43 | 2.54 | 5.06 |  |  | 0.37 | true |
| kv/updateitem-1kb | >= 8500 | fixed | 3187.5 | 3187.37 | 1.66 | 2.82 | 4.44 |  |  | 0.35 | true |
| kv/updateitem-1kb | >= 8500 | knee | 4250 | 4250 | 1.72 | 3.03 | 4.1 |  |  | 0.33 | true |
| kv/updateitem-1kb | >= 8500 | knee | 8500 | 8499.83 | 1.55 | 4.66 | 15.15 |  |  | 0.31 | true |
| query/pk-range | 600 (< 700) | fixed | 400 | 400 | 6.41 | 8.78 | 9.23 |  |  | 3.56 | true |
| query/pk-range | 600 (< 700) | fixed | 800 | 306.77 | 2924.54 | 2996.22 | 3002.37 | server_5xx=14797 |  | 7.28 | false |
| query/pk-range | 600 (< 700) | fixed | 1200 | 12.23 | 1235.97 | 1913.86 | 1927.17 | server_5xx=35633 |  | 147.86 | false |
| query/pk-range | 600 (< 700) | knee | 600 | 600 | 8.65 | 12.28 | 13.8 |  |  | 3.92 | true |
| query/pk-range | 600 (< 700) | knee | 700 | 466.33 | 2674.69 | 2930.69 | 2973.7 | server_5xx=7010 |  | 4.99 | false |
| scan/full | 0.59 (< 1.19) | fixed | 2.38 | 2.37 | 1659.9 | 1917.95 | 1917.95 |  |  | 791.13 | false |
| scan/full | 0.59 (< 1.19) | fixed | 4.75 | 4.73 | 25673.73 | 30244.86 | 30490.62 |  |  | 586.4 | false |
| scan/full | 0.59 (< 1.19) | fixed | 7.13 | 1.87 | 42303.49 | 44072.96 | 44072.96 | lost=77 timeout=80 |  | 1476.1 | false |
| scan/full | 0.59 (< 1.19) | knee | 1.19 | 1.17 | 735.23 | 3588.1 | 3588.1 |  |  | 962.87 | false |
| scan/full | 0.59 (< 1.19) | knee | 0.59 | 0.57 | 731.14 | 739.33 | 739.33 |  |  | 708.24 | true |
| txn/twi-hotset | >= 2400 | fixed | 300 | 300 | 1.94 | 3.31 | 4.02 |  |  | 1.66 | true |
| txn/twi-hotset | >= 2400 | fixed | 600 | 600 | 1.96 | 3.55 | 4.03 |  |  | 1.21 | true |
| txn/twi-hotset | >= 2400 | fixed | 900 | 900 | 1.7 | 3.58 | 4.13 |  |  | 1.16 | true |
| txn/twi-hotset | >= 2400 | knee | 1200 | 1199.97 | 1.85 | 3.91 | 9.97 |  |  | 1.25 | true |
| txn/twi-hotset | >= 2400 | knee | 2400 | 2399.97 | 2.27 | 7.75 | 97.92 |  |  | 1.16 | true |
