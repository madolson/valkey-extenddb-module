# Matrix (full, durability everysec)

| Workload | postgres | sqlite |
|---|---|---|
| cond/put-contention | 3750 | 4125 |
| gsi/query | 400 | >= 800 |
| kv/getitem-1kb | 16000 | >= 32000 |
| kv/mixed-rw | 6000 | 11000 |
| kv/putitem-1kb | 7000 | 3937.5 |
| kv/updateitem-1kb | 2921.9 | 3187.5 |
| query/pk-range | 1100 | 1600 |
| scan/full | 9.5 | 8.3 |
| txn/twi-hotset | 900 | 675 |
