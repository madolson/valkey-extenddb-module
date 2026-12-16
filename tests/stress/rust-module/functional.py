# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
"""Functional checks of the rust-module layout through the DynamoDB API.

Run: tests/stress/rust-module/demo.sh ~/ext-valkey/venv/bin/python -I tests/stress/rust-module/functional.py
"""
import os, sys, time
import boto3
from botocore.config import Config
from botocore.exceptions import ClientError

ddb = boto3.client("dynamodb", endpoint_url=os.environ["XV_ENDPOINT"], verify=os.environ["XV_CA"],
                   region_name=os.environ["XV_REGION"], config=Config(retries={"max_attempts": 0}))
fails = 0

def check(name, cond, detail=""):
    global fails
    print(("PASS " if cond else "FAIL ") + name + ("" if cond else f"  {detail}"))
    fails += 0 if cond else 1

def err(fn, **kw):
    try:
        fn(**kw)
        return None
    except ClientError as e:
        return e.response["Error"]["Code"] + ": " + e.response["Error"]["Message"]

def wait(t):
    ddb.get_waiter("table_exists").wait(TableName=t, WaiterConfig={"Delay": 0.2, "MaxAttempts": 100})

ddb.create_table(TableName="xvt", AttributeDefinitions=[{"AttributeName": a, "AttributeType": t} for a, t in
                 [("pk", "S"), ("sk", "N"), ("g", "S"), ("l", "S")]],
                 KeySchema=[{"AttributeName": "pk", "KeyType": "HASH"}, {"AttributeName": "sk", "KeyType": "RANGE"}],
                 GlobalSecondaryIndexes=[{"IndexName": "by_g", "KeySchema": [{"AttributeName": "g", "KeyType": "HASH"}],
                                          "Projection": {"ProjectionType": "KEYS_ONLY"}}],
                 LocalSecondaryIndexes=[{"IndexName": "by_l", "KeySchema": [{"AttributeName": "pk", "KeyType": "HASH"},
                                         {"AttributeName": "l", "KeyType": "RANGE"}], "Projection": {"ProjectionType": "ALL"}}],
                 BillingMode="PAY_PER_REQUEST")
wait("xvt")

ddb.put_item(TableName="xvt", Item={"pk": {"S": "u#1"}, "sk": {"N": "42"}, "a": {"S": "x"}, "g": {"S": "G1"}, "l": {"S": "m"}})
r = ddb.get_item(TableName="xvt", Key={"pk": {"S": "u#1"}, "sk": {"N": "42"}}, ConsistentRead=True)
check("put/get", r.get("Item", {}).get("a") == {"S": "x"}, r)

e = err(ddb.put_item, TableName="xvt", Item={"pk": {"S": "u#1"}, "sk": {"N": "42"}}, ConditionExpression="attribute_not_exists(pk)")
check("condition fails", e and e.startswith("ConditionalCheckFailedException"), e)
e = err(ddb.put_item, TableName="xvt", Item={"pk": {"S": "u#1"}, "sk": {"N": "42"}}, ConditionExpression="attribute_not_exists(pk)",
        ReturnValuesOnConditionCheckFailure="ALL_OLD")
check("condition fails w/ item", e and "ConditionalCheckFailed" in e, e)

r = ddb.update_item(TableName="xvt", Key={"pk": {"S": "u#1"}, "sk": {"N": "42"}}, UpdateExpression="SET b = :b ADD cnt :one",
                    ExpressionAttributeValues={":b": {"S": "y"}, ":one": {"N": "1"}}, ReturnValues="ALL_NEW")
check("update ALL_NEW", r["Attributes"].get("cnt") == {"N": "1"} and r["Attributes"]["b"] == {"S": "y"}, r)
r = ddb.update_item(TableName="xvt", Key={"pk": {"S": "u#1"}, "sk": {"N": "42"}}, UpdateExpression="ADD cnt :one",
                    ExpressionAttributeValues={":one": {"N": "1"}}, ReturnValues="UPDATED_OLD")
check("update UPDATED_OLD", r["Attributes"] == {"cnt": {"N": "1"}}, r)
e = err(ddb.update_item, TableName="xvt", Key={"pk": {"S": "u#1"}, "sk": {"N": "42"}}, UpdateExpression="SET cnt = cnt + :s",
        ExpressionAttributeValues={":s": {"S": "x"}})
check("update type error is ValidationException", e and e.startswith("ValidationException"), e)

for i in range(10):
    ddb.put_item(TableName="xvt", Item={"pk": {"S": "p"}, "sk": {"N": str(i * 10 - 30)}, "l": {"S": chr(ord('z') - i)}})
q = lambda **kw: ddb.query(TableName="xvt", ConsistentRead=True, **kw)
r = q(KeyConditionExpression="pk = :p", ExpressionAttributeValues={":p": {"S": "p"}})
check("query order", [int(i["sk"]["N"]) for i in r["Items"]] == [i * 10 - 30 for i in range(10)], r)
r = q(KeyConditionExpression="pk = :p AND sk BETWEEN :a AND :b", ExpressionAttributeValues={":p": {"S": "p"}, ":a": {"N": "-10"}, ":b": {"N": "20"}}, ScanIndexForward=False)
check("query between reverse", [int(i["sk"]["N"]) for i in r["Items"]] == [20, 10, 0, -10], r)
for op, v, want in [("<", "0", [-30, -20, -10]), ("<=", "0", [-30, -20, -10, 0]), (">", "50", [60]), (">=", "50", [50, 60])]:
    r = q(KeyConditionExpression=f"pk = :p AND sk {op} :v", ExpressionAttributeValues={":p": {"S": "p"}, ":v": {"N": v}})
    check(f"query sk {op} {v}", [int(i["sk"]["N"]) for i in r["Items"]] == want, r)
seen, esk = [], None
while True:
    kw = {"ExclusiveStartKey": esk} if esk else {}
    r = q(KeyConditionExpression="pk = :p", ExpressionAttributeValues={":p": {"S": "p"}}, Limit=3, ScanIndexForward=False, **kw)
    seen += [int(i["sk"]["N"]) for i in r["Items"]]
    esk = r.get("LastEvaluatedKey")
    if not esk:
        break
check("query paginate reverse", seen == [i * 10 - 30 for i in range(9, -1, -1)], seen)
r = q(IndexName="by_l", KeyConditionExpression="pk = :p AND begins_with(l, :x)", ExpressionAttributeValues={":p": {"S": "p"}, ":x": {"S": "z"}})
check("lsi begins_with", [i["l"]["S"] for i in r["Items"]] == ["z"], r)
r = q(IndexName="by_l", KeyConditionExpression="pk = :p", ExpressionAttributeValues={":p": {"S": "p"}})
check("lsi order", [i["l"]["S"] for i in r["Items"]] == sorted(chr(ord('z') - i) for i in range(10)), r)
r = ddb.query(TableName="xvt", IndexName="by_g", KeyConditionExpression="g = :g", ExpressionAttributeValues={":g": {"S": "G1"}})
check("gsi query sync", r["Items"] == [{"pk": {"S": "u#1"}, "sk": {"N": "42"}, "g": {"S": "G1"}}], r)
ddb.update_item(TableName="xvt", Key={"pk": {"S": "u#1"}, "sk": {"N": "42"}}, UpdateExpression="SET g = :g", ExpressionAttributeValues={":g": {"S": "G2"}})
r1 = ddb.query(TableName="xvt", IndexName="by_g", KeyConditionExpression="g = :g", ExpressionAttributeValues={":g": {"S": "G1"}})
r2 = ddb.query(TableName="xvt", IndexName="by_g", KeyConditionExpression="g = :g", ExpressionAttributeValues={":g": {"S": "G2"}})
check("gsi moved atomically", r1["Items"] == [] and len(r2["Items"]) == 1, (r1, r2))

# Scan, with and without segments.
for i in range(50):
    ddb.put_item(TableName="xvt", Item={"pk": {"S": f"s{i}"}, "sk": {"N": "1"}})
def scan_all(**kw):
    out, esk = [], None
    while True:
        r = ddb.scan(TableName="xvt", Limit=7, **({"ExclusiveStartKey": esk} if esk else {}), **kw)
        out += r["Items"]
        esk = r.get("LastEvaluatedKey")
        if not esk:
            return out
all_items = scan_all()
check("scan all", len(all_items) == 61, len(all_items))
seg = [scan_all(Segment=s, TotalSegments=4) for s in range(4)]
keys = sorted((i["pk"]["S"], i["sk"]["N"]) for s in seg for i in s)
check("scan segments partition the table", keys == sorted((i["pk"]["S"], i["sk"]["N"]) for i in all_items) and all(seg), [len(s) for s in seg])

# Batch.
r = ddb.batch_write_item(RequestItems={"xvt": [{"PutRequest": {"Item": {"pk": {"S": f"b{i}"}, "sk": {"N": "0"}}}} for i in range(5)]})
r = ddb.batch_get_item(RequestItems={"xvt": {"Keys": [{"pk": {"S": f"b{i}"}, "sk": {"N": "0"}} for i in range(5)], "ConsistentRead": True}})
check("batch", len(r["Responses"]["xvt"]) == 5, r)

# Transactions.
ddb.transact_write_items(TransactItems=[
    {"Put": {"TableName": "xvt", "Item": {"pk": {"S": "x1"}, "sk": {"N": "1"}, "v": {"N": "1"}}}},
    {"Update": {"TableName": "xvt", "Key": {"pk": {"S": "x2"}, "sk": {"N": "1"}}, "UpdateExpression": "SET v = :v", "ExpressionAttributeValues": {":v": {"N": "2"}}}},
], ClientRequestToken="tok-1")
r = ddb.transact_get_items(TransactItems=[{"Get": {"TableName": "xvt", "Key": {"pk": {"S": k}, "sk": {"N": "1"}}}} for k in ("x1", "x2")])
check("twi + tgi", [x["Item"]["v"]["N"] for x in r["Responses"]] == ["1", "2"], r)
e = err(ddb.transact_write_items, TransactItems=[
    {"Put": {"TableName": "xvt", "Item": {"pk": {"S": "x3"}, "sk": {"N": "1"}}}},
    {"ConditionCheck": {"TableName": "xvt", "Key": {"pk": {"S": "x1"}, "sk": {"N": "1"}}, "ConditionExpression": "v = :z", "ExpressionAttributeValues": {":z": {"N": "9"}}, "ReturnValuesOnConditionCheckFailure": "ALL_OLD"}},
])
r = ddb.get_item(TableName="xvt", Key={"pk": {"S": "x3"}, "sk": {"N": "1"}}, ConsistentRead=True)
check("twi cancel is all-or-nothing", e and e.startswith("TransactionCanceledException") and "Item" not in r, (e, r))
ddb.transact_write_items(TransactItems=[
    {"Put": {"TableName": "xvt", "Item": {"pk": {"S": "x1"}, "sk": {"N": "1"}, "v": {"N": "1"}}}},
    {"Update": {"TableName": "xvt", "Key": {"pk": {"S": "x2"}, "sk": {"N": "1"}}, "UpdateExpression": "SET v = :v", "ExpressionAttributeValues": {":v": {"N": "2"}}}},
], ClientRequestToken="tok-1")
check("twi idempotent replay", True)
e = err(ddb.transact_write_items, TransactItems=[{"Put": {"TableName": "xvt", "Item": {"pk": {"S": "x9"}, "sk": {"N": "1"}}}}], ClientRequestToken="tok-1")
check("twi token mismatch", e and "IdempotentParameterMismatch" in e, e)

# TTL: enable, expire, swept by the layout's worker (XV_RM_TTL_SWEEP_SECS, default 60).
ddb.update_time_to_live(TableName="xvt", TimeToLiveSpecification={"Enabled": True, "AttributeName": "exp"})
now = int(time.time())
ddb.put_item(TableName="xvt", Item={"pk": {"S": "ttl1"}, "sk": {"N": "1"}, "exp": {"N": str(now - 10)}})
ddb.put_item(TableName="xvt", Item={"pk": {"S": "ttl2"}, "sk": {"N": "1"}, "exp": {"N": str(now + 3600)}})
gone = False
for _ in range(int(os.environ.get("XV_TTL_WAIT", "90"))):
    if "Item" not in ddb.get_item(TableName="xvt", Key={"pk": {"S": "ttl1"}, "sk": {"N": "1"}}, ConsistentRead=True):
        gone = True
        break
    time.sleep(1)
kept = "Item" in ddb.get_item(TableName="xvt", Key={"pk": {"S": "ttl2"}, "sk": {"N": "1"}}, ConsistentRead=True)
check("TTL sweep deletes the expired item, keeps the live one", gone and kept, (gone, kept))

# Streams: record appended in the same command as the write.
ddb.create_table(TableName="xvs", AttributeDefinitions=[{"AttributeName": "pk", "AttributeType": "S"}],
                 KeySchema=[{"AttributeName": "pk", "KeyType": "HASH"}], BillingMode="PAY_PER_REQUEST",
                 StreamSpecification={"StreamEnabled": True, "StreamViewType": "NEW_AND_OLD_IMAGES"})
wait("xvs")
arn = ddb.describe_table(TableName="xvs")["Table"]["LatestStreamArn"]
ddb.put_item(TableName="xvs", Item={"pk": {"S": "a"}, "v": {"N": "1"}})
ddb.update_item(TableName="xvs", Key={"pk": {"S": "a"}}, UpdateExpression="SET v = :v", ExpressionAttributeValues={":v": {"N": "2"}})
ddb.delete_item(TableName="xvs", Key={"pk": {"S": "a"}})
e = err(ddb.put_item, TableName="xvs", Item={"pk": {"S": "b"}}, ConditionExpression="attribute_exists(pk)")
ddb.transact_write_items(TransactItems=[{"Put": {"TableName": "xvs", "Item": {"pk": {"S": "c"}}}}, {"Put": {"TableName": "xvs", "Item": {"pk": {"S": "d"}}}}])
sc = boto3.client("dynamodbstreams", endpoint_url=os.environ["XV_ENDPOINT"], verify=os.environ["XV_CA"], region_name=os.environ["XV_REGION"], config=Config(retries={"max_attempts": 0}))
recs = []
for sh in sc.describe_stream(StreamArn=arn)["StreamDescription"]["Shards"]:
    it = sc.get_shard_iterator(StreamArn=arn, ShardId=sh["ShardId"], ShardIteratorType="TRIM_HORIZON")["ShardIterator"]
    for _ in range(5):
        r = sc.get_records(ShardIterator=it)
        recs += r["Records"]
        it = r.get("NextShardIterator")
        if not it or not r["Records"]:
            break
ev = sorted((x["dynamodb"]["Keys"]["pk"]["S"], x["dynamodb"]["SequenceNumber"], x["eventName"]) for x in recs)
names = [(k, n) for k, _, n in ev]
check("stream records: INSERT/MODIFY/REMOVE for a, none for the failed condition, one per TWI put",
      names == [("a", "INSERT"), ("a", "MODIFY"), ("a", "REMOVE"), ("c", "INSERT"), ("d", "INSERT")], names)
mod = [x for x in recs if x["eventName"] == "MODIFY"][0]["dynamodb"]
check("MODIFY carries old and new images", mod["OldImage"]["v"] == {"N": "1"} and mod["NewImage"]["v"] == {"N": "2"}, mod)

e = err(ddb.create_backup, TableName="xvt", BackupName="bk1")
check("CreateBackup succeeds (items snapshotted from Valkey)", e is None, e)

ddb.delete_table(TableName="xvs")
ddb.delete_table(TableName="xvt")
print(f"\n{fails} failures")
sys.exit(1 if fails else 0)
