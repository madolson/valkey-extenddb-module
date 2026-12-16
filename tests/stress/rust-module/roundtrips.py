# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
"""Client-to-Valkey round trips and Valkey CPU per DynamoDB operation.

Run: tests/stress/rust-module/demo.sh ~/ext-valkey/venv/bin/python -I tests/stress/rust-module/roundtrips.py

For each operation shape: run it N times through ExtendDB, diff
`INFO commandstats` on the store. The layout sends no pipelines for these
operations, so commands per op = round trips per op; usec per op is the
Valkey main-thread time inside those commands (excludes network and parsing).
"""
import os, socket, sys
import boto3
from botocore.config import Config

N = int(os.environ.get("XV_RT_N", "500"))
ddb = boto3.client("dynamodb", endpoint_url=os.environ["XV_ENDPOINT"], verify=os.environ["XV_CA"],
                   region_name=os.environ["XV_REGION"], config=Config(retries={"max_attempts": 0}))

class Resp:
    def __init__(self, port):
        self.s = socket.create_connection(("127.0.0.1", port)); self.f = self.s.makefile("rb")
        self.cmd("AUTH", os.environ["XV_STORE_PASSWORD"])
    def cmd(self, *a):
        out = b"*%d\r\n" % len(a)
        for x in a:
            x = x if isinstance(x, bytes) else str(x).encode()
            out += b"$%d\r\n%s\r\n" % (len(x), x)
        self.s.sendall(out)
        line = self.f.readline()
        if line[:1] == b"$":
            n = int(line[1:-2]); return self.f.read(n + 2)[:-2] if n >= 0 else None
        return line[1:-2]
v = Resp(int(os.environ["XV_STORE_PORT"]))

def stats():
    out = {}
    for line in v.cmd("INFO", "commandstats").decode().split("\r\n"):
        if line.startswith("cmdstat_"):
            name, rest = line.split(":", 1)
            kv = dict(x.split("=") for x in rest.split(","))
            out[name[8:]] = (int(kv["calls"]), int(kv["usec"]))
    return out

def table(name, **kw):
    ddb.create_table(TableName=name, BillingMode="PAY_PER_REQUEST", **kw)
    ddb.get_waiter("table_exists").wait(TableName=name, WaiterConfig={"Delay": 0.2, "MaxAttempts": 100})

table("xv_rt", AttributeDefinitions=[{"AttributeName": "pk", "AttributeType": "S"}, {"AttributeName": "sk", "AttributeType": "N"}],
      KeySchema=[{"AttributeName": "pk", "KeyType": "HASH"}, {"AttributeName": "sk", "KeyType": "RANGE"}])
table("xv_rt_gsi", AttributeDefinitions=[{"AttributeName": "pk", "AttributeType": "S"}, {"AttributeName": "g", "AttributeType": "S"}],
      KeySchema=[{"AttributeName": "pk", "KeyType": "HASH"}],
      GlobalSecondaryIndexes=[{"IndexName": "by_g", "KeySchema": [{"AttributeName": "g", "KeyType": "HASH"}], "Projection": {"ProjectionType": "ALL"}}])
table("xv_rt_s", AttributeDefinitions=[{"AttributeName": "pk", "AttributeType": "S"}], KeySchema=[{"AttributeName": "pk", "KeyType": "HASH"}],
      StreamSpecification={"StreamEnabled": True, "StreamViewType": "NEW_AND_OLD_IMAGES"})
val = "x" * 1000
for i in range(100):
    ddb.put_item(TableName="xv_rt", Item={"pk": {"S": "range"}, "sk": {"N": str(i)}, "v": {"S": "y" * 200}})

shapes = [
    ("PutItem 1 KB", lambda i: ddb.put_item(TableName="xv_rt", Item={"pk": {"S": f"k{i}"}, "sk": {"N": "0"}, "v": {"S": val}})),
    ("GetItem (consistent)", lambda i: ddb.get_item(TableName="xv_rt", Key={"pk": {"S": f"k{i}"}, "sk": {"N": "0"}}, ConsistentRead=True)),
    ("PutItem attribute_not_exists (CCF)", lambda i: _ccf(i)),
    ("UpdateItem SET + ADD", lambda i: ddb.update_item(TableName="xv_rt", Key={"pk": {"S": f"k{i}"}, "sk": {"N": "0"}},
        UpdateExpression="SET v = :v ADD c :one", ExpressionAttributeValues={":v": {"S": val}, ":one": {"N": "1"}})),
    ("DeleteItem", lambda i: ddb.delete_item(TableName="xv_rt", Key={"pk": {"S": f"k{i}"}, "sk": {"N": "0"}})),
    ("Query 25 of 100 (one page)", lambda i: ddb.query(TableName="xv_rt", KeyConditionExpression="pk = :p AND sk BETWEEN :a AND :b",
        ExpressionAttributeValues={":p": {"S": "range"}, ":a": {"N": "10"}, ":b": {"N": "34"}}, ConsistentRead=True)),
    ("PutItem with GSI", lambda i: ddb.put_item(TableName="xv_rt_gsi", Item={"pk": {"S": f"k{i}"}, "g": {"S": f"g{i % 10}"}, "v": {"S": val}})),
    ("PutItem with stream", lambda i: ddb.put_item(TableName="xv_rt_s", Item={"pk": {"S": f"k{i}"}, "v": {"S": val}})),
    ("TransactWriteItems 4 Updates", lambda i: ddb.transact_write_items(TransactItems=[{"Update": {"TableName": "xv_rt", "Key": {"pk": {"S": f"t{i}-{j}"}, "sk": {"N": "0"}},
        "UpdateExpression": "SET v = :v", "ExpressionAttributeValues": {":v": {"N": "1"}}}} for j in range(4)])),
    ("TransactGetItems 4", lambda i: ddb.transact_get_items(TransactItems=[{"Get": {"TableName": "xv_rt", "Key": {"pk": {"S": f"t{i}-{j}"}, "sk": {"N": "0"}}}} for j in range(4)])),
]

def _ccf(i):
    try:
        ddb.put_item(TableName="xv_rt", Item={"pk": {"S": f"k{i}"}, "sk": {"N": "0"}}, ConditionExpression="attribute_not_exists(pk)")
    except ddb.exceptions.ConditionalCheckFailedException:
        pass

print(f"| Operation | Valkey commands per op (= round trips) | Valkey usec per op | Commands |")
print(f"|---|---|---|---|")
for name, fn in shapes:
    a = stats()
    for i in range(N):
        fn(i)
    b = stats()
    d = {k: (b[k][0] - a.get(k, (0, 0))[0], b[k][1] - a.get(k, (0, 0))[1]) for k in b if b[k][0] != a.get(k, (0, 0))[0]}
    d.pop("info", None)
    calls = sum(c for c, _ in d.values()); usec = sum(u for _, u in d.values())
    print(f"| {name} | {calls / N:.2f} | {usec / N:.1f} | {', '.join(f'{k} {c / N:.2f}' for k, (c, _) in sorted(d.items()))} |", flush=True)
for t in ("xv_rt", "xv_rt_gsi", "xv_rt_s"):
    ddb.delete_table(TableName=t)
