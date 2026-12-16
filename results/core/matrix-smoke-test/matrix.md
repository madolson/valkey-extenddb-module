# Matrix (smoke, durability default)

| Workload | valkey-passthrough | sqlite |
|---|---|---|
| cond/put-contention | >= 200 | >= 200 |
| gsi/query | >= 40 | >= 40 |
| kv/getitem-1kb | >= 200 | >= 200 |
| kv/mixed-rw | >= 200 | >= 200 |
| kv/putitem-1kb | >= 200 | >= 200 |
| kv/updateitem-1kb | >= 200 | >= 200 |
| query/pk-range | >= 40 | >= 40 |
| scan/full | >= 0 | >= 0 |
| txn/twi-hotset | >= 40 | >= 40 |
