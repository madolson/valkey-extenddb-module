| Operation | Valkey commands per op (= round trips) | Valkey usec per op | Commands |
|---|---|---|---|
| PutItem 1 KB | 1.00 | 13.0 | ddb.write 1.00 |
| GetItem (consistent) | 1.00 | 1.5 | ddb.get 1.00 |
| PutItem attribute_not_exists (CCF) | 1.00 | 6.2 | ddb.write 1.00 |
| UpdateItem SET + ADD | 1.00 | 14.5 | ddb.write 1.00 |
| DeleteItem | 1.00 | 9.2 | ddb.write 1.00 |
| Query 25 of 100 (one page) | 1.00 | 4.2 | ddb.query 1.00 |
| PutItem with GSI | 1.00 | 13.5 | ddb.write 1.00 |
| PutItem with stream | 1.00 | 22.6 | ddb.write 1.00 |
| TransactWriteItems 4 Updates | 1.00 | 37.2 | ddb.txn 1.00 |
| TransactGetItems 4 | 1.00 | 3.2 | ddb.mget 1.00 |
