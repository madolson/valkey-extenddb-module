#!/usr/bin/env python3
"""Synthesis spot check against a running ExtendDB (env from bench/lib.sh xv_provision).
Usage: python3 -I tools/synthesis_spot.py <probe>   probe: reverse-query | streams | ttl | query | gsi"""
import os, sys, threading, time, collections
import boto3, botocore
from botocore.config import Config
c = boto3.client("dynamodb", endpoint_url=os.environ["XV_ENDPOINT"], verify=os.environ["XV_CA_BUNDLE"],
                 region_name=os.environ["AWS_REGION"], config=Config(retries={"max_attempts": 0}, max_pool_connections=64))
def err(e): return f"{e.response['Error']['Code']} (HTTP {e.response['ResponseMetadata']['HTTPStatusCode']}): {e.response['Error']['Message'][:120]}"
def mk(name, **kw):
    c.create_table(TableName=name, AttributeDefinitions=[{"AttributeName": "pk", "AttributeType": "S"}, {"AttributeName": "sk", "AttributeType": "S"}],
                   KeySchema=[{"AttributeName": "pk", "KeyType": "HASH"}, {"AttributeName": "sk", "KeyType": "RANGE"}], BillingMode="PAY_PER_REQUEST", **kw)
    c.get_waiter("table_exists").wait(TableName=name)
mk("spot")
# 1. ADD counter, 32 clients x 25
out = collections.Counter()
def add():
    for _ in range(25):
        try: c.update_item(TableName="spot", Key={"pk": {"S": "ctr"}, "sk": {"S": "0"}}, UpdateExpression="ADD n :one",
                           ExpressionAttributeValues={":one": {"N": "1"}}); out["ok"] += 1
        except botocore.exceptions.ClientError as e: out[e.response["Error"]["Code"]] += 1
ts = [threading.Thread(target=add) for _ in range(32)]; [t.start() for t in ts]; [t.join() for t in ts]
n = c.get_item(TableName="spot", Key={"pk": {"S": "ctr"}, "sk": {"S": "0"}}, ConsistentRead=True)["Item"]["n"]["N"]
print(f"{'PASS' if n == str(out['ok']) == '800' else 'FAIL'} ADD counter 32x25: final={n} outcomes={dict(out)}")
# 2. conditional put race, 16 racers x 20 keys
bad = 0; tot = collections.Counter()
for k in range(20):
    res = []
    def cp():
        try: c.put_item(TableName="spot", Item={"pk": {"S": f"c{k}"}, "sk": {"S": "0"}}, ConditionExpression="attribute_not_exists(pk)"); res.append("ok")
        except botocore.exceptions.ClientError as e: res.append(e.response["Error"]["Code"])
    ts = [threading.Thread(target=cp) for _ in range(16)]; [t.start() for t in ts]; [t.join() for t in ts]
    tot.update(res); bad += res.count("ok") != 1
print(f"{'PASS' if bad == 0 else 'FAIL'} conditional put race 16x20: keys without exactly one winner={bad} outcomes={dict(tot)}")
probe = sys.argv[1]
try:
    if probe in ("reverse-query", "query"):
        for i in range(50): c.put_item(TableName="spot", Item={"pk": {"S": "r"}, "sk": {"S": f"{i:03d}"}})
        r = c.query(TableName="spot", KeyConditionExpression="pk = :p AND sk BETWEEN :a AND :b", ScanIndexForward=False, Limit=5,
                    ExpressionAttributeValues={":p": {"S": "r"}, ":a": {"S": "010"}, ":b": {"S": "040"}})
        got = [x["sk"]["S"] for x in r["Items"]]
        print(f"{'PASS' if got == ['040','039','038','037','036'] else 'FAIL'} reverse BETWEEN Query Limit 5: {got} LEK={r.get('LastEvaluatedKey',{}).get('sk')}")
    elif probe == "streams":
        mk("spot_s", StreamSpecification={"StreamEnabled": True, "StreamViewType": "NEW_AND_OLD_IMAGES"})
        print("INFO streams table created (streams supported)")
    elif probe == "ttl":
        c.update_time_to_live(TableName="spot", TimeToLiveSpecification={"Enabled": True, "AttributeName": "exp"})
        print("INFO TTL enabled (TTL supported)")
    elif probe == "gsi":
        c.create_table(TableName="spot_g", AttributeDefinitions=[{"AttributeName": "pk", "AttributeType": "S"}, {"AttributeName": "g", "AttributeType": "S"}],
                       KeySchema=[{"AttributeName": "pk", "KeyType": "HASH"}], BillingMode="PAY_PER_REQUEST",
                       GlobalSecondaryIndexes=[{"IndexName": "byg", "KeySchema": [{"AttributeName": "g", "KeyType": "HASH"}], "Projection": {"ProjectionType": "ALL"}}])
        c.get_waiter("table_exists").wait(TableName="spot_g")
        miss = 0
        for i in range(100):
            c.put_item(TableName="spot_g", Item={"pk": {"S": f"p{i}"}, "g": {"S": f"v{i}"}})
            c.update_item(TableName="spot_g", Key={"pk": {"S": f"p{i}"}}, UpdateExpression="SET g = :n", ExpressionAttributeValues={":n": {"S": f"w{i}"}})
            r = c.query(TableName="spot_g", IndexName="byg", KeyConditionExpression="g = :n", ExpressionAttributeValues={":n": {"S": f"w{i}"}})
            old = c.query(TableName="spot_g", IndexName="byg", KeyConditionExpression="g = :n", ExpressionAttributeValues={":n": {"S": f"v{i}"}})
            miss += (r["Count"] != 1) + (old["Count"] != 0)
        print(f"{'PASS' if miss == 0 else 'FAIL'} GSI read-after-update, no wait, 100 rounds: anomalies={miss}")
except botocore.exceptions.ClientError as e:
    print(f"INFO probe {probe}: {err(e)}")
