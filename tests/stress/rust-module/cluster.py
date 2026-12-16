# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
"""rust-module layout against a 3-primary cluster (run by cluster.sh)."""
import os, subprocess, sys, threading, time
import boto3
from botocore.config import Config
from botocore.exceptions import ClientError

ddb = boto3.client("dynamodb", endpoint_url=os.environ["XV_ENDPOINT"], verify=os.environ["XV_CA"],
                   region_name=os.environ["XV_REGION"], config=Config(retries={"max_attempts": 0}, max_pool_connections=32))
CLI = [os.environ["XV_VALKEY_CLI"], "--no-auth-warning", "-h", "127.0.0.1"]
ENV = dict(os.environ, REDISCLI_AUTH=os.environ["XV_STORE_PASSWORD"])
fails = 0

def check(name, cond, detail=""):
    global fails
    print(("PASS " if cond else "FAIL ") + name + (f"  {detail}" if detail else ""), flush=True)
    fails += 0 if cond else 1

def cli(port, *a):
    return subprocess.run(CLI + ["-p", str(port)] + [str(x) for x in a], env=ENV, capture_output=True, text=True).stdout.strip()

def err(fn, **kw):
    try:
        fn(**kw)
        return None
    except ClientError as e:
        return e.response["Error"]["Code"] + ": " + e.response["Error"]["Message"]

def mk(name, **kw):
    ddb.create_table(TableName=name, AttributeDefinitions=[{"AttributeName": "pk", "AttributeType": "S"}, {"AttributeName": "sk", "AttributeType": "N"}],
                     KeySchema=[{"AttributeName": "pk", "KeyType": "HASH"}, {"AttributeName": "sk", "KeyType": "RANGE"}], BillingMode="PAY_PER_REQUEST", **kw)
    ddb.get_waiter("table_exists").wait(TableName=name, WaiterConfig={"Delay": 0.2, "MaxAttempts": 100})

mk("xvc")
for i in range(300):
    ddb.put_item(TableName="xvc", Item={"pk": {"S": f"p{i % 30}"}, "sk": {"N": str(i)}, "v": {"N": "0"}})
nodes = {p: int(cli(p, "DBSIZE") or 0) for p in (20490, 20491, 20492)}
check(f"partitions spread over the 3 primaries: DBSIZE {nodes}", all(v > 0 for v in nodes.values()))

e = err(ddb.put_item, TableName="xvc", Item={"pk": {"S": "p1"}, "sk": {"N": "1"}}, ConditionExpression="attribute_not_exists(pk)")
check("conditional put is evaluated in the module (CCF)", e and e.startswith("ConditionalCheckFailed"), e)
r = ddb.update_item(TableName="xvc", Key={"pk": {"S": "p1"}, "sk": {"N": "1"}}, UpdateExpression="ADD v :one", ExpressionAttributeValues={":one": {"N": "1"}}, ReturnValues="ALL_NEW")
check("update ADD", r["Attributes"]["v"] == {"N": "1"})
r = ddb.query(TableName="xvc", KeyConditionExpression="pk = :p AND sk BETWEEN :a AND :b", ExpressionAttributeValues={":p": {"S": "p3"}, ":a": {"N": "0"}, ":b": {"N": "200"}}, ScanIndexForward=False)
check("query reverse BETWEEN on one partition", [int(x["sk"]["N"]) for x in r["Items"]] == list(range(183, -1, -30)), [x["sk"]["N"] for x in r["Items"]])
seen, esk = 0, None
while True:
    r = ddb.scan(TableName="xvc", Limit=41, **({"ExclusiveStartKey": esk} if esk else {}))
    seen += len(r["Items"]); esk = r.get("LastEvaluatedKey")
    if not esk:
        break
check(f"scan across slots (directory + one DDB.QUERY per partition): {seen} items", seen == 300)
segs = sum(len(ddb.scan(TableName="xvc", Segment=s, TotalSegments=3)["Items"]) for s in range(3))
check(f"parallel scan segments: {segs} items", segs == 300)

ok = err(ddb.transact_write_items, TransactItems=[{"Update": {"TableName": "xvc", "Key": {"pk": {"S": "p5"}, "sk": {"N": str(s)}}, "UpdateExpression": "ADD v :one",
         "ExpressionAttributeValues": {":one": {"N": "1"}}}} for s in (5, 35)])
check("TransactWriteItems within one partition (one slot) commits", ok is None, ok)
e = err(ddb.transact_write_items, TransactItems=[{"Update": {"TableName": "xvc", "Key": {"pk": {"S": p}, "sk": {"N": "1"}}, "UpdateExpression": "ADD v :one",
        "ExpressionAttributeValues": {":one": {"N": "1"}}}} for p in ("p1", "p2")])
check("TransactWriteItems across slots fails loudly", e and "not supported" in e, e)
e = err(ddb.transact_get_items, TransactItems=[{"Get": {"TableName": "xvc", "Key": {"pk": {"S": p}, "sk": {"N": "1"}}}} for p in ("p1", "p2")])
check("TransactGetItems across slots fails loudly", e and "not supported" in e, e)
e = err(mk, name="xvg", GlobalSecondaryIndexes=[{"IndexName": "gsi_g", "KeySchema": [{"AttributeName": "sk", "KeyType": "HASH"}], "Projection": {"ProjectionType": "ALL"}}])
check("GSI in cluster mode fails loudly", e and "not supported" in e, e)
e = err(mk, name="xvs", StreamSpecification={"StreamEnabled": True, "StreamViewType": "NEW_IMAGE"})
check("Streams in cluster mode fail loudly", e and "not supported" in e, e)

# Live slot migration of one partition while a client increments it.
import socket
class Resp:
    def __init__(self, port):
        self.s = socket.create_connection(("127.0.0.1", port)); self.f = self.s.makefile("rb")
        self.cmd("AUTH", os.environ["XV_STORE_PASSWORD"])
    def cmd(self, *a):
        out = b"*%d\r\n" % len(a)
        for x in a:
            x = x if isinstance(x, bytes) else str(x).encode()
            out += b"$%d\r\n%s\r\n" % (len(x), x)
        self.s.sendall(out); return self.read()
    def read(self):
        line = self.f.readline(); t, rest = line[:1], line[1:-2]
        if t == b"+": return rest.decode()
        if t == b":": return int(rest)
        if t == b"-": raise RuntimeError(rest.decode())
        if t == b"$":
            n = int(rest)
            return None if n < 0 else self.f.read(n + 2)[:-2]
        if t == b"*":
            n = int(rest)
            return None if n < 0 else [self.read() for _ in range(n)]
c = {n: Resp(n) for n in (20490, 20491, 20492)}
def exists(n, k):
    try:
        return c[n].cmd("EXISTS", k)
    except RuntimeError:  # MOVED: not this node's slot
        return 0
def fnv(b):
    h = 0xcbf29ce484222325
    for x in b:
        h = ((h ^ x) * 0x100000001b3) & 0xFFFFFFFFFFFFFFFF
    return h
tid = ddb.describe_table(TableName="xvc")["Table"]["TableId"]
enc = b"p0".replace(b"\x00", b"\x00\xff") + b"\x00\x00"
tag = b"{" + tid.encode() + b":" + b"%016x" % fnv(enc) + b"}"
k0 = b"xv:p:" + tag + b":" + enc
slot = c[20490].cmd("CLUSTER", "KEYSLOT", k0)
owner = [n for n in c if exists(n, k0) == 1][0]
target = [n for n in c if n != owner][0]
ids = {n: c[n].cmd("CLUSTER", "MYID") for n in c}
ids = {n: (v.decode() if isinstance(v, bytes) else v) for n, v in ids.items()}
n_before = c[owner].cmd("DDB.INFO", k0)[1]
stop = threading.Event(); incs = [0]; errs = []
def inc():
    while not stop.is_set():
        try:
            ddb.update_item(TableName="xvc", Key={"pk": {"S": "p0"}, "sk": {"N": "0"}}, UpdateExpression="ADD m :one", ExpressionAttributeValues={":one": {"N": "1"}})
            incs[0] += 1
        except ClientError as e:
            errs.append(e.response["Error"]["Code"])
th = threading.Thread(target=inc); th.start()
time.sleep(0.5)
c[target].cmd("CLUSTER", "SETSLOT", slot, "IMPORTING", ids[owner])
c[owner].cmd("CLUSTER", "SETSLOT", slot, "MIGRATING", ids[target])
moved = 0
while True:
    ks = c[owner].cmd("CLUSTER", "GETKEYSINSLOT", slot, 100)
    if not ks:
        break
    c[owner].cmd("MIGRATE", "127.0.0.1", target, "", 0, 5000, "AUTH", os.environ["XV_STORE_PASSWORD"], "KEYS", *ks)
    moved += len(ks)
for n in c:
    c[n].cmd("CLUSTER", "SETSLOT", slot, "NODE", ids[target])
time.sleep(1.0)
stop.set(); th.join()
after = ddb.get_item(TableName="xvc", Key={"pk": {"S": "p0"}, "sk": {"N": "0"}}, ConsistentRead=True)["Item"]
got = int(after.get("m", {"N": "0"})["N"])
check(f"slot {slot} migrated {owner}->{target} ({moved} keys; MIGRATE serializes with the type's rdb_save) under load: "
      f"{incs[0]} acknowledged increments, counter {got}, client errors {dict((e, errs.count(e)) for e in set(errs))}",
      got == incs[0] and c[target].cmd("DDB.INFO", k0)[1] == n_before and exists(owner, k0) == 0)

ddb.delete_table(TableName="xvc")
time.sleep(1)
left = sum(int(cli(n, "DBSIZE") or 0) for n in (20490, 20491, 20492))
rest = [(n, k) for n in c for k in c[n].cmd("SCAN", 0, "COUNT", 1000)[1]]
toks = [(n, k, c[n].cmd("PTTL", k)) for n, k in rest if k.startswith(b"xv:tok:")]
check(f"DeleteTable removes partitions and directory across nodes: {len(rest) - len(toks)} keys left, "
      f"plus {len(toks)} ClientRequestToken keys with PTTL {[t for _, _, t in toks]} ms", len(rest) == len(toks) and all(0 < t <= 600000 for _, _, t in toks), rest)
print(f"\n{fails} failures")
sys.exit(1 if fails else 0)
