# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
"""RFC-0003 "Recommended stress tests" (extenddb@2ef5613:docs/rfcs/0003-backend-acceptance-criteria.md:150-160)
against a running backend.

Run: tests/stress/rust-module/demo.sh ~/ext-valkey/venv/bin/python -I tests/stress/rust-module/stress.py
"""
import os, sys, threading, time, uuid
from concurrent.futures import ThreadPoolExecutor
import boto3
from botocore.config import Config
from botocore.exceptions import ClientError

CLIENTS = int(os.environ.get("XV_STRESS_CLIENTS", "64"))
def client():
    return boto3.client("dynamodb", endpoint_url=os.environ["XV_ENDPOINT"], verify=os.environ["XV_CA"],
                        region_name=os.environ["XV_REGION"],
                        config=Config(retries={"max_attempts": 0}, max_pool_connections=CLIENTS + 8))
ddb = client()
clients = [client() for _ in range(CLIENTS)]
fails = 0

def check(name, cond, detail=""):
    global fails
    print(("PASS " if cond else "FAIL ") + name + (f"  {detail}" if detail else ""), flush=True)
    fails += 0 if cond else 1

def code(e):
    return e.response["Error"]["Code"]

def table(name, gsi=False, rng=False, stream=False):
    defs = [{"AttributeName": "pk", "AttributeType": "S"}]
    ks = [{"AttributeName": "pk", "KeyType": "HASH"}]
    kw = {}
    if rng:
        defs.append({"AttributeName": "sk", "AttributeType": "N"})
        ks.append({"AttributeName": "sk", "KeyType": "RANGE"})
    if gsi:
        defs.append({"AttributeName": "g", "AttributeType": "S"})
        kw["GlobalSecondaryIndexes"] = [{"IndexName": "by_g", "KeySchema": [{"AttributeName": "g", "KeyType": "HASH"}],
                                         "Projection": {"ProjectionType": "ALL"}}]
    if stream:
        kw["StreamSpecification"] = {"StreamEnabled": True, "StreamViewType": "NEW_AND_OLD_IMAGES"}
    ddb.create_table(TableName=name, AttributeDefinitions=defs, KeySchema=ks, BillingMode="PAY_PER_REQUEST", **kw)
    ddb.get_waiter("table_exists").wait(TableName=name, WaiterConfig={"Delay": 0.2, "MaxAttempts": 100})

def race(fn, n):
    """Run fn(i, client) for i in 0..n, all released at once; returns results or exceptions."""
    gate = threading.Barrier(n)
    def run(i):
        gate.wait()
        try:
            return fn(i, clients[i % CLIENTS])
        except Exception as e:  # noqa: BLE001
            return e
    with ThreadPoolExecutor(n) as ex:
        return list(ex.map(run, range(n)))

table("xv_stress", gsi=True)
table("xv_range", rng=True)

# 1. Two concurrent PutItem on the same key: both succeed.
for trial in range(20):
    r = race(lambda i, c: c.put_item(TableName="xv_stress", Item={"pk": {"S": f"same{trial}"}, "v": {"N": str(i)}}), 2)
    if any(isinstance(x, Exception) for x in r):
        break
check("1 two concurrent PutItem on one key both succeed (20 trials)", not any(isinstance(x, Exception) for x in r), "" if not any(isinstance(x, Exception) for x in r) else r)

# 2. Two concurrent conditional PutItem attribute_not_exists: one wins, one CCF.
bad = []
for trial in range(50):
    k = f"cond{trial}"
    r = race(lambda i, c: c.put_item(TableName="xv_stress", Item={"pk": {"S": k}, "w": {"N": str(i)}},
                                      ConditionExpression="attribute_not_exists(pk)"), 2)
    wins = sum(1 for x in r if not isinstance(x, Exception))
    ccf = sum(1 for x in r if isinstance(x, ClientError) and code(x) == "ConditionalCheckFailedException")
    if (wins, ccf) != (1, 1):
        bad.append((trial, r))
check("2 conditional PutItem race: exactly 1 winner + 1 CCF (50 trials)", not bad, bad[:2])

# 3. ADD counter at CLIENTS concurrent clients, every increment counted.
PER = 50
def adder(i, c):
    for _ in range(PER):
        c.update_item(TableName="xv_stress", Key={"pk": {"S": "counter"}}, UpdateExpression="ADD n :one",
                      ExpressionAttributeValues={":one": {"N": "1"}})
    return True
t0 = time.time()
r = race(adder, CLIENTS)
errs = [x for x in r if isinstance(x, Exception)]
got = int(ddb.get_item(TableName="xv_stress", Key={"pk": {"S": "counter"}}, ConsistentRead=True)["Item"]["n"]["N"])
check(f"3 ADD counter: {CLIENTS} clients x {PER} = {CLIENTS * PER}, read {got}, {len(errs)} errors, {time.time() - t0:.1f}s",
      got == CLIENTS * PER and not errs, errs[:2])

# 4. TransactWriteItems racing PutItem on a shared key: no 500s; outcomes from the allowed set.
outcomes = {}
for trial in range(200):
    k = f"tx{trial % 10}"
    def op(i, c):
        if i == 0:
            return c.transact_write_items(TransactItems=[
                {"Update": {"TableName": "xv_stress", "Key": {"pk": {"S": k}}, "UpdateExpression": "ADD t :one",
                            "ExpressionAttributeValues": {":one": {"N": "1"}}}},
                {"Update": {"TableName": "xv_stress", "Key": {"pk": {"S": k + "b"}}, "UpdateExpression": "ADD t :one",
                            "ExpressionAttributeValues": {":one": {"N": "1"}}}}])
        return c.put_item(TableName="xv_stress", Item={"pk": {"S": k}, "p": {"N": str(trial)}})
    for i, x in enumerate(race(op, 2)):
        key = ("txn" if i == 0 else "put") + ":" + (code(x) if isinstance(x, ClientError) else ("ok" if not isinstance(x, Exception) else repr(x)))
        outcomes[key] = outcomes.get(key, 0) + 1
allowed = {"txn:ok", "txn:TransactionCanceledException", "put:ok", "put:TransactionConflictException"}
check(f"4 TWI vs PutItem on a shared key (200 races): {outcomes}", set(outcomes) <= allowed)

# 5. GSI query after updating the GSI key: old value gone, new value present, immediately.
bad = []
for i in range(100):
    k = f"g{i}"
    ddb.put_item(TableName="xv_stress", Item={"pk": {"S": k}, "g": {"S": f"old{i}"}})
    ddb.update_item(TableName="xv_stress", Key={"pk": {"S": k}}, UpdateExpression="SET g = :n", ExpressionAttributeValues={":n": {"S": f"new{i}"}})
    old = ddb.query(TableName="xv_stress", IndexName="by_g", KeyConditionExpression="g = :v", ExpressionAttributeValues={":v": {"S": f"old{i}"}})["Items"]
    new = ddb.query(TableName="xv_stress", IndexName="by_g", KeyConditionExpression="g = :v", ExpressionAttributeValues={":v": {"S": f"new{i}"}})["Items"]
    if old or len(new) != 1:
        bad.append((i, old, new))
check("5 GSI key update: old never visible, new visible on first query (100 trials)", not bad, bad[:2])

# 6. Paginated BETWEEN query over 3+ pages, while writers add items outside the range.
with ThreadPoolExecutor(16) as ex:
    list(ex.map(lambda i: clients[i % CLIENTS].put_item(TableName="xv_range", Item={"pk": {"S": "P"}, "sk": {"N": str(i)}}), range(1000)))
stop = threading.Event()
def writer():
    j = 0
    while not stop.is_set():
        ddb2 = clients[-1]
        ddb2.put_item(TableName="xv_range", Item={"pk": {"S": "P"}, "sk": {"N": str(2000 + j)}})
        j += 1
th = threading.Thread(target=writer); th.start()
pages, seen, esk = 0, [], None
while True:
    kw = {"ExclusiveStartKey": esk} if esk else {}
    r = ddb.query(TableName="xv_range", KeyConditionExpression="pk = :p AND sk BETWEEN :a AND :b", Limit=37, ConsistentRead=True,
                  ExpressionAttributeValues={":p": {"S": "P"}, ":a": {"N": "100"}, ":b": {"N": "349"}}, **kw)
    pages += 1
    seen += [int(i["sk"]["N"]) for i in r["Items"]]
    esk = r.get("LastEvaluatedKey")
    if not esk:
        break
stop.set(); th.join()
check(f"6 BETWEEN 100..349, Limit 37: {pages} pages, {len(seen)} items, in order, in bounds", pages >= 3 and seen == list(range(100, 350)))

# 7. Stream consumer reading during concurrent writes: no gaps, right event types, no cross-table leakage.
table("xv_stream", stream=True)
table("xv_stream2", stream=True)
sc = boto3.client("dynamodbstreams", endpoint_url=os.environ["XV_ENDPOINT"], verify=os.environ["XV_CA"],
                  region_name=os.environ["XV_REGION"], config=Config(retries={"max_attempts": 0}))
arn = ddb.describe_table(TableName="xv_stream")["Table"]["LatestStreamArn"]
KEYS, ROUNDS = 32, 20
def stream_writer(i, c):
    # Each key: INSERT, then ROUNDS-2 MODIFY, then REMOVE; the other table gets noise.
    k = f"k{i}"
    c.put_item(TableName="xv_stream", Item={"pk": {"S": k}, "n": {"N": "0"}})
    for r in range(1, ROUNDS - 1):
        c.update_item(TableName="xv_stream", Key={"pk": {"S": k}}, UpdateExpression="SET n = :n", ExpressionAttributeValues={":n": {"N": str(r)}})
        c.put_item(TableName="xv_stream2", Item={"pk": {"S": k}, "n": {"N": str(r)}})
    c.delete_item(TableName="xv_stream", Key={"pk": {"S": k}})
    return True
got = []
done = threading.Event()
def consumer():
    shards = sc.describe_stream(StreamArn=arn)["StreamDescription"]["Shards"]
    its = {sh["ShardId"]: sc.get_shard_iterator(StreamArn=arn, ShardId=sh["ShardId"], ShardIteratorType="TRIM_HORIZON")["ShardIterator"] for sh in shards}
    idle = 0
    while idle < 5:
        n = 0
        for sid, it in list(its.items()):
            r = sc.get_records(ShardIterator=it, Limit=100)
            got.extend((sid, x) for x in r["Records"])
            n += len(r["Records"])
            its[sid] = r["NextShardIterator"]
        idle = idle + 1 if (n == 0 and done.is_set()) else 0
        time.sleep(0.05)
th = threading.Thread(target=consumer); th.start()
r = race(stream_writer, KEYS)
done.set(); th.join()
errs = [x for x in r if isinstance(x, Exception)]
by_key = {}
for sid, x in got:
    by_key.setdefault(x["dynamodb"]["Keys"]["pk"]["S"], []).append((sid, x))
bad = []
for i in range(KEYS):
    seq = by_key.get(f"k{i}", [])
    names = [x["eventName"] for _, x in seq]
    want = ["INSERT"] + ["MODIFY"] * (ROUNDS - 2) + ["REMOVE"]
    ns = [int(x["dynamodb"]["NewImage"]["n"]["N"]) for _, x in seq if "NewImage" in x["dynamodb"]]
    seqs = [int(x["dynamodb"]["SequenceNumber"]) for _, x in seq]
    if names != want or ns != list(range(ROUNDS - 1)) or seqs != sorted(seqs) or len({s for s, _ in seq}) != 1:
        bad.append((i, names[:4], ns[:4]))
leak = [x for _, x in got if x["eventSourceARN"] != arn] if got and "eventSourceARN" in got[0][1] else []
check(f"7 stream consumer during {KEYS} concurrent writers: {len(got)} records, every key complete and in order, one shard per key, no leakage",
      not errs and not bad and not leak and len(got) == KEYS * ROUNDS, (errs[:1], bad[:3], len(leak)))
for t in ("xv_stream", "xv_stream2"):
    ddb.delete_table(TableName=t)

for t in ("xv_stress", "xv_range"):
    ddb.delete_table(TableName=t)
print(f"\n{fails} failures")
sys.exit(1 if fails else 0)
