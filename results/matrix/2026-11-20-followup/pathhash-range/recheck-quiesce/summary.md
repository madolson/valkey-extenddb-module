# pathhash-range full

Started 2026-11-21T00:06:46Z, wall 502 s, server CPUs 0-7, loadgen CPUs 16-31.
Durability: {"requested":"everysec","valkey_appendonly":"yes","valkey_appendfsync":"everysec","valkey_version":"255.255.255","layout":"pathhash"}

Uptime before:  00:06:46 up 5 days, 21:44,  0 users,  load average: 4.10, 5.74, 5.68
Uptime after:  00:15:08 up 5 days, 21:52,  0 users,  load average: 6.10, 5.04, 5.30

Storage per kv item (1 KB value): 1328 bytes (100000 items).

| Workload | Knee (ops/s) | Step | Offered | Achieved | p50 ms | p99 ms | p999 ms | Errors | Expected | CPU s / 1k ops | Pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| query/pk-range | 1600 (< 1700) | fixed | 400 | 400 | 4.16 | 5.47 | 6.13 |  |  | 2.27 | true |
| query/pk-range | 1600 (< 1700) | fixed | 800 | 800 | 4.42 | 6.2 | 6.9 |  |  | 2.34 | true |
| query/pk-range | 1600 (< 1700) | fixed | 1200 | 1200 | 4.36 | 6.02 | 6.9 |  |  | 2.35 | true |
| query/pk-range | 1600 (< 1700) | knee | 1600 | 1599.95 | 4.55 | 6.37 | 7.27 |  |  | 2.39 | true |
| query/pk-range | 1600 (< 1700) | knee | 3200 | 1519.15 | 5554.18 | 6000.64 | 6078.46 | lg_overload=33609 |  | 2.97 | false |
| query/pk-range | 1600 (< 1700) | knee | 2400 | 914.1 | 5427.2 | 6561.79 | 6623.23 | lg_overload=11948 server_5xx=17769 |  | 4.69 | false |
| query/pk-range | 1600 (< 1700) | knee | 2000 | 1215.4 | 4337.66 | 6369.28 | 6463.49 | lg_overload=6941 server_5xx=8749 |  | 3.7 | false |
| query/pk-range | 1600 (< 1700) | knee | 1800 | 1012.9 | 2945.02 | 5042.18 | 5251.07 | server_5xx=15742 |  | 4.44 | false |
| query/pk-range | 1600 (< 1700) | knee | 1700 | 1090.45 | 2089.98 | 3760.13 | 4005.89 | server_5xx=12190 |  | 4.29 | false |
| txn/twi-hotset | 4200 (< 4500) | fixed | 300 | 300 | 1.81 | 3.14 | 3.27 |  |  | 1.02 | true |
| txn/twi-hotset | 4200 (< 4500) | fixed | 600 | 600 | 1.72 | 3.21 | 5.39 |  |  | 1.02 | true |
| txn/twi-hotset | 4200 (< 4500) | fixed | 900 | 900 | 1.68 | 3.07 | 3.73 |  |  | 0.96 | true |
| txn/twi-hotset | 4200 (< 4500) | knee | 1200 | 1199.95 | 1.68 | 3.32 | 3.6 |  |  | 0.91 | true |
| txn/twi-hotset | 4200 (< 4500) | knee | 2400 | 2399.9 | 1.63 | 3.5 | 15.28 |  |  | 0.89 | true |
| txn/twi-hotset | 4200 (< 4500) | knee | 4800 | 446.15 | 2961.41 | 4956.16 | 4997.12 | lg_overload=52479 timeout=14586 transport=20006 |  | 14.59 | false |
| txn/twi-hotset | 4200 (< 4500) | knee | 3600 | 3599.9 | 1.83 | 5.7 | 20.98 |  |  | 0.9 | true |
| txn/twi-hotset | 4200 (< 4500) | knee | 4200 | 4199.95 | 1.99 | 7.88 | 26.05 |  |  | 0.88 | true |
| txn/twi-hotset | 4200 (< 4500) | knee | 4500 | 459.05 | 3131.39 | 4960.26 | 5001.22 | lg_overload=45575 timeout=15048 transport=20194 |  | 13.91 | false |
