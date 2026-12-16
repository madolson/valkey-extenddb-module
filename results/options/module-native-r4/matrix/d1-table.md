| Workload | module-native | postgres |
|---|---|---|
| kv/putitem-1kb | 13125 (< 14000) | 4812.5 (< 5250) |
| kv/getitem-1kb | 13000 (< 14000) | 11000 (< 12000) |
| kv/updateitem-1kb | 8500 (< 9562.5) | >= 3187.5 |
| kv/mixed-rw | 11000 (< 12000) | 12000 (< 13000) |
| cond/put-contention | 11250 (< 12000) | 6000 (< 6375) |
| query/pk-range | 1300 (< 1400) | 2600 (< 2800) |
| scan/full | 21.375 (< 23.75) | 13.0625 (< 14.25) |
| gsi/query | 325 (< 350) | 400 (< 425) |
| txn/twi-hotset | 6000 (< 7200) | 1275 (< 1350) |

- kv/putitem-1kb module-native: drv 3.2/16, srv 2.6; p99 354.0ms > 100ms
- kv/putitem-1kb postgres: drv 1.4/16, srv 2.9; p99 806.4ms > 100ms
- kv/getitem-1kb module-native: drv 2.9/16, srv 2.2; p99 125.7ms > 100ms
- kv/getitem-1kb postgres: drv 2.4/16, srv 3.1; p99 330.8ms > 100ms
- kv/updateitem-1kb module-native: drv 2.4/16, srv 1.9; p99 1682.4ms > 100ms
- kv/mixed-rw module-native: drv 2.6/16, srv 1.9; p99 112.1ms > 100ms
- kv/mixed-rw postgres: drv 2.6/16, srv 4.0; p99 214.7ms > 100ms
- cond/put-contention module-native: drv 2.7/16, srv 1.9; p99 888.3ms > 100ms
- cond/put-contention postgres: drv 1.4/16, srv 3.4; p99 329.0ms > 100ms
- query/pk-range module-native: drv 1.6/16, srv 2.0; p99 146.0ms > 100ms
- query/pk-range postgres: drv 3.6/16, srv 6.6; p99 3549.2ms > 100ms
- scan/full module-native: drv 1.8/16, srv 6.8; p99 2068.5ms > 2000ms
- scan/full postgres: drv 1.0/16, srv 7.2; p99 3369.0ms > 2000ms
- gsi/query module-native: drv 0.3/16, srv 0.3; p50 26.6ms > 20ms
- gsi/query postgres: drv 1.5/16, srv 4.1; p99 2357.2ms > 100ms
- txn/twi-hotset module-native: drv 1.6/16, srv 2.3; p50 21.0ms > 20ms
- txn/twi-hotset postgres: drv 0.4/16, srv 3.0; p99 3153.9ms > 100ms
