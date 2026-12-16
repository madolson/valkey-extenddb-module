# Matrix (full, durability always)

| Workload | module-native | module-native-replica |
|---|---|---|
| cond/put-contention | 36000 | - |
| gsi/query | 325 | - |
| kv/getitem-1kb | 56000 | - |
| kv/mixed-rw | 40000 | - |
| kv/putitem-1kb | 13125 | - |
| kv/updateitem-1kb | 10625 | - |
| query/pk-range | 4800 | - |
| scan/full | 23.8 | - |
| txn/twi-hotset | 4800 | - |

Failed: module-native-replica
