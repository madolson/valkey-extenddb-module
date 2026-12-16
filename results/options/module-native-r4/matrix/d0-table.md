| Workload | module-native | hash-functions-eval | rust-module | postgres | sqlite |
|---|---|---|---|---|---|
| kv/putitem-1kb | 42000 (< 49000) | 28000 (< 35000) | 13125 (< 14000) | 8312.5 (< 8750) | 3718.75 (< 3937.5) |
| kv/getitem-1kb | 26000 (< 28000) | 44000 (< 48000) | 60000 (< 64000) | 18000 (< 19000) | 7500 (< 8000) |
| kv/updateitem-1kb | 34000 (< 51000) | 11687.5 (< 12750) | 21250 (< 25500) | 5046.88 (< 5312.5) | 1992.19 (< 2125) |
| kv/mixed-rw | 48000 (< 52000) | 10500 (< 11000) | 36000 (< 40000) | 14000 (< 15000) | 11000 (< 12000) |
| cond/put-contention | 48000 (< 72000) | 22500 (< 24000) | 36000 (< 42000) | 6375 (< 6750) | 4125 (< 4500) |
| query/pk-range | 4800 (< 5200) | 1500 (< 1600) | 1200 (< 1300) | 2200 (< 2400) | 1700 (< 1800) |
| scan/full | 23.75 (< 26.125) | 9.5 (< 10.0938) | 13.0625 (< 14.25) | 13.0625 (< 14.25) | 8.90625 (< 9.5) |
| gsi/query | >= 12800 | 2400 (< 2800) | 2800 (< 3200) | 400 (< 425) | 800 (< 900) |
| txn/twi-hotset | 19200 (< 38400) | >= 900 | 1125 (< 1200) | 825 (< 900) | none |

- kv/putitem-1kb module-native: drv 10.0/16, srv 7.2; p99 377.9ms > 100ms
- kv/putitem-1kb hash-functions-eval: drv 8.2/16, srv 7.2; p99 517.6ms > 100ms
- kv/putitem-1kb rust-module: drv 3.0/16, srv 2.4; p99 110.5ms > 100ms
- kv/putitem-1kb postgres: drv 1.7/16, srv 4.0; p99 120.4ms > 100ms
- kv/putitem-1kb sqlite: drv 1.1/16, srv 1.6; p99 4333.6ms > 100ms
- kv/getitem-1kb module-native: drv 5.5/16, srv 3.9; p99 577.5ms > 100ms
- kv/getitem-1kb hash-functions-eval: drv 10.6/16, srv 7.5; p99 323.8ms > 100ms
- kv/getitem-1kb rust-module: drv 11.4/16, srv 4.9; p99 436.0ms > 100ms
- kv/getitem-1kb postgres: drv 3.5/16, srv 4.7; p99 115.1ms > 100ms
- kv/getitem-1kb sqlite: drv 1.7/16, srv 1.5; p99 320.8ms > 100ms
- kv/updateitem-1kb module-native: drv 8.4/16, srv 7.2; p99 366.3ms > 100ms
- kv/updateitem-1kb hash-functions-eval: drv 2.9/16, srv 3.7; p99 252.0ms > 100ms
- kv/updateitem-1kb rust-module: drv 5.3/16, srv 5.2; p99 273.4ms > 100ms
- kv/updateitem-1kb postgres: drv 1.5/16, srv 3.9; p99 719.9ms > 100ms
- kv/updateitem-1kb sqlite: drv 0.7/16, srv 1.4; p99 3637.2ms > 100ms
- kv/mixed-rw module-native: drv 11.0/16, srv 7.4; p99 240.1ms > 100ms
- kv/mixed-rw hash-functions-eval: drv 2.4/16, srv 2.0; p99 251.1ms > 100ms
- kv/mixed-rw rust-module: drv 7.9/16, srv 6.0; p99 342.5ms > 100ms
- kv/mixed-rw postgres: drv 3.0/16, srv 4.8; p99 147.8ms > 100ms
- kv/mixed-rw sqlite: drv 3.3/16, srv 3.3; p99 2648.1ms > 100ms
- cond/put-contention module-native: drv 10.0/16, srv 7.3; p99 566.3ms > 100ms
- cond/put-contention hash-functions-eval: drv 4.7/16, srv 4.4; p99 163.3ms > 100ms
- cond/put-contention rust-module: drv 9.0/16, srv 7.1; p99 326.1ms > 100ms
- cond/put-contention postgres: drv 1.5/16, srv 3.7; p99 143.2ms > 100ms
- cond/put-contention sqlite: drv 1.0/16, srv 2.2; p99 132.4ms > 100ms
- query/pk-range module-native: drv 5.8/16, srv 6.8; p99 2592.8ms > 100ms
- query/pk-range hash-functions-eval: drv 1.8/16, srv 4.7; p99 102.2ms > 100ms
- query/pk-range rust-module: drv 1.5/16, srv 2.3; p99 221.1ms > 100ms
- query/pk-range postgres: drv 2.8/16, srv 6.2; p99 489.2ms > 100ms
- query/pk-range sqlite: drv 2.1/16, srv 6.3; p99 416.3ms > 100ms
- scan/full module-native: drv 1.7/16, srv 7.1; p99 7303.2ms > 2000ms
- scan/full hash-functions-eval: drv 0.6/16, srv 6.4; p99 11640.8ms > 2000ms
- scan/full rust-module: drv 1.1/16, srv 5.9; p99 3442.7ms > 2000ms
- scan/full postgres: drv 1.0/16, srv 7.1; p99 3717.1ms > 2000ms
- scan/full sqlite: drv 0.4/16, srv 4.2; p99 20955.1ms > 2000ms
- gsi/query hash-functions-eval: drv 1.8/16, srv 2.8; p99 364.5ms > 100ms
- gsi/query rust-module: drv 2.1/16, srv 2.8; p99 103.2ms > 100ms
- gsi/query postgres: drv 1.5/16, srv 4.1; p99 2336.8ms > 100ms
- gsi/query sqlite: drv 0.5/16, srv 0.2; p99 NaNms > 100ms
- txn/twi-hotset module-native: drv 5.3/16, srv 7.2; p99 581.6ms > 100ms
- txn/twi-hotset rust-module: drv 0.3/16, srv 0.8; p99 164.4ms > 100ms
- txn/twi-hotset postgres: drv 0.2/16, srv 5.5; p99 130.4ms > 100ms
- txn/twi-hotset sqlite: drv 0.0/16, srv 0.0; p99 NaNms > 100ms
