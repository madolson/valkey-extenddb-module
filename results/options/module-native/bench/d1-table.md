| Workload | d1/postgres | d1-native/module-native |
|---|---|---|
| cond/put-contention | 6000; 1.95 / 4.39 ms at 1500 | 36000; 2.63 / 7.96 ms at 1500 |
| gsi/query | 400; 17.68 / 20.27 ms at 100 | 325; 5.02 / 7.24 ms at 100 |
| kv/getitem-1kb | 16000; 1.41 / 3.84 ms at 4000 | 56000; 1.28 / 2.78 ms at 4000 |
| kv/mixed-rw | 3000; 1.52 / 115.58 ms at 4000 | 40000; 5.7 / 9.14 ms at 4000 |
| kv/putitem-1kb | 7000; 2.73 / 6.58 ms at 1750 | 13125; 6.05 / 9.07 ms at 1750 |
| kv/updateitem-1kb | 4250; 2.71 / 4.76 ms at 1062.5 | 10625; 5.95 / 9.61 ms at 1062.5 |
| query/pk-range | 1600; 3.43 / 5.27 ms at 400 | 4800; 3.15 / 4.43 ms at 400 |
| scan/full | 9.5; 310.53 / 320 ms at 2.38 | 23.75; 220.03 / 232.58 ms at 2.38 |
| txn/twi-hotset | 900; 5.52 / 885.25 ms at 300 | 4800; 4.59 / 7.27 ms at 300 |
