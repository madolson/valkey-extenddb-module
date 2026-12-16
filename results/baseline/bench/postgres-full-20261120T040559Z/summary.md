# postgres full

Started 2026-11-20T04:05:59Z, wall 1997 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"default","postgres_synchronous_commit":"on","postgres_fsync":"on","image":"public.ecr.aws/docker/library/postgres:16.10-bookworm@sha256:38471f330eb885e04de130b768d6db4e10469e2311879c7e5c699f6d2d8a1c74"}

Uptime before:  04:05:59 up 5 days,  1:43,  0 users,  load average: 1.96, 2.90, 4.48
Uptime after:  04:39:16 up 5 days,  2:16,  0 users,  load average: 7.87, 6.48, 6.13

Storage per kv item (1 KB value): 1216 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| cond/put-contention | >= 6000 | fixed | 1500 | 1499.97 | 1.96 | 4.34 | 4.84 |  | ccf=67874 | 0.64 | true |
| cond/put-contention | >= 6000 | fixed | 3000 | 2999.92 | 1.99 | 4.84 | 6.68 |  | ccf=135725 | 0.62 | true |
| cond/put-contention | >= 6000 | fixed | 4500 | 4500 | 2.06 | 6.42 | 17.02 |  | ccf=203585 | 0.58 | true |
| cond/put-contention | >= 6000 | knee | 6000 | 5999.87 | 3.34 | 14.32 | 29.9 |  | ccf=135723 | 0.55 | true |
| gsi/query | >= 400 | fixed | 100 | 100 | 17.82 | 20.46 | 22.67 |  |  | 7.41 | true |
| gsi/query | >= 400 | fixed | 200 | 200 | 17.57 | 20.05 | 21.7 |  |  | 6.94 | true |
| gsi/query | >= 400 | fixed | 300 | 300 | 17.92 | 20.26 | 25.74 |  |  | 6.67 | true |
| gsi/query | >= 400 | knee | 400 | 400 | 18.02 | 20.77 | 29.34 |  |  | 6.32 | true |
| kv/getitem-1kb | >= 16000 | fixed | 4000 | 3999.98 | 1.38 | 2.26 | 2.45 |  |  | 0.31 | true |
| kv/getitem-1kb | >= 16000 | fixed | 8000 | 7999.85 | 1.76 | 2.96 | 3.22 |  |  | 0.27 | true |
| kv/getitem-1kb | >= 16000 | fixed | 12000 | 12000 | 1.66 | 4.34 | 7.34 |  |  | 0.26 | true |
| kv/getitem-1kb | >= 16000 | knee | 16000 | 16000 | 1.69 | 8.23 | 13.43 |  |  | 0.26 | true |
| kv/mixed-rw | >= 16000 | fixed | 4000 | 3999.92 | 1.5 | 4.11 | 5.03 |  |  | 0.37 | true |
| kv/mixed-rw | >= 16000 | fixed | 8000 | 7999.97 | 1.81 | 4.98 | 15.49 |  |  | 0.34 | true |
| kv/mixed-rw | >= 16000 | fixed | 12000 | 11999.93 | 1.87 | 15.48 | 27.86 |  |  | 0.32 | true |
| kv/mixed-rw | >= 16000 | knee | 16000 | 15999.77 | 8.84 | 76.29 | 91.58 |  |  | 0.32 | true |
| kv/putitem-1kb | >= 7000 | fixed | 1750 | 1750 | 2.74 | 7.53 | 27.87 |  |  | 1 | true |
| kv/putitem-1kb | >= 7000 | fixed | 3500 | 3499.95 | 2.73 | 8.26 | 29.71 |  |  | 0.55 | true |
| kv/putitem-1kb | >= 7000 | fixed | 5250 | 5249.83 | 3.07 | 26 | 31.54 |  |  | 0.52 | true |
| kv/putitem-1kb | >= 7000 | knee | 7000 | 6999.8 | 6.3 | 42.4 | 46.37 |  |  | 0.5 | true |
| kv/updateitem-1kb | >= 4250 | fixed | 1062.5 | 1062.5 | 2.7 | 4.65 | 19.68 |  |  | 0.78 | true |
| kv/updateitem-1kb | >= 4250 | fixed | 2125 | 2124.98 | 3.47 | 5.24 | 25.7 |  |  | 0.76 | true |
| kv/updateitem-1kb | >= 4250 | fixed | 3187.5 | 3187.45 | 3.42 | 13.02 | 29.26 |  |  | 0.73 | true |
| kv/updateitem-1kb | >= 4250 | knee | 4250 | 4249.87 | 4.35 | 29.41 | 42.85 |  |  | 0.69 | true |
| query/pk-range | >= 1600 | fixed | 400 | 400 | 3.73 | 5.34 | 5.73 |  |  | 2.56 | true |
| query/pk-range | >= 1600 | fixed | 800 | 800 | 4.12 | 5.67 | 10.74 |  |  | 2.63 | true |
| query/pk-range | >= 1600 | fixed | 1200 | 1200 | 4.14 | 7.45 | 10.13 |  |  | 2.68 | true |
| query/pk-range | >= 1600 | knee | 1600 | 1600 | 4.47 | 9.09 | 12.16 |  |  | 2.71 | true |
| scan/full | >= 9.5 | fixed | 2.38 | 2.38 | 311.55 | 320.77 | 321.79 |  |  | 321.41 | true |
| scan/full | >= 9.5 | fixed | 4.75 | 4.75 | 359.17 | 399.36 | 406.27 |  |  | 354.03 | true |
| scan/full | >= 9.5 | fixed | 7.13 | 7.12 | 446.72 | 494.34 | 504.58 |  |  | 418.29 | true |
| scan/full | >= 9.5 | knee | 9.5 | 9.5 | 537.09 | 585.73 | 590.34 |  |  | 481.25 | true |
| txn/twi-hotset | >= 1200 | fixed | 300 | 300 | 4.96 | 8.46 | 32.54 |  |  | 6.41 | true |
| txn/twi-hotset | >= 1200 | fixed | 600 | 600 | 5.46 | 10.87 | 31.89 |  |  | 4.31 | true |
| txn/twi-hotset | >= 1200 | fixed | 900 | 900 | 6.26 | 18.53 | 36.06 |  |  | 3.48 | true |
| txn/twi-hotset | >= 1200 | knee | 1200 | 1199.97 | 10.46 | 37.53 | 56.22 |  |  | 2.71 | true |
