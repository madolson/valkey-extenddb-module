# Matrix (smoke, durability everysec)

| Workload | module-native |
|---|---|
| cond/put-contention | >= 6000 |
| gsi/query | >= 400 |
| kv/getitem-1kb | >= 16000 |
| kv/mixed-rw | >= 16000 |
| kv/putitem-1kb | >= 7000 |
| kv/updateitem-1kb | >= 4250 |
| query/pk-range | >= 1600 |
| scan/full | >= 9.5 |
| txn/twi-hotset | >= 1200 |
