# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
"""UpdateTable adds a GSI to N items (hash-only table, 100 items per GSI value); once ACTIVE,
every value's GSI Query count must be 100. Run under tests/stress/module-native/up.sh."""
import os, sys, time
import boto3
from botocore.config import Config
N = int(sys.argv[1]) if len(sys.argv) > 1 else 20000
d = boto3.client("dynamodb", endpoint_url=os.environ["XV_ENDPOINT"], verify=os.environ["XV_CA"], region_name=os.environ["XV_REGION"], config=Config(retries={"max_attempts": 10}))
T = "xv_bf"
d.create_table(TableName=T, AttributeDefinitions=[{"AttributeName": "pk", "AttributeType": "S"}], KeySchema=[{"AttributeName": "pk", "KeyType": "HASH"}], BillingMode="PAY_PER_REQUEST")
d.get_waiter("table_exists").wait(TableName=T, WaiterConfig={"Delay": 0.2})
for i in range(0, N, 25):
    d.batch_write_item(RequestItems={T: [{"PutRequest": {"Item": {"pk": {"S": f"k{j}"}, "g": {"S": f"g{j % (N // 100)}"}, "pad": {"S": "x" * 150}}}} for j in range(i, min(i + 25, N))]})
t0 = time.time()
d.update_table(TableName=T, AttributeDefinitions=[{"AttributeName": "g", "AttributeType": "S"}],
               GlobalSecondaryIndexUpdates=[{"Create": {"IndexName": "by_g", "KeySchema": [{"AttributeName": "g", "KeyType": "HASH"}], "Projection": {"ProjectionType": "KEYS_ONLY"}}}])
while d.describe_table(TableName=T)["Table"]["GlobalSecondaryIndexes"][0]["IndexStatus"] != "ACTIVE":
    time.sleep(0.2)
counts = {}
for v in range(N // 100):
    c, start = 0, None
    while True:
        kw = dict(TableName=T, IndexName="by_g", KeyConditionExpression="g = :g", ExpressionAttributeValues={":g": {"S": f"g{v}"}}, Select="COUNT")
        if start:
            kw["ExclusiveStartKey"] = start
        r = d.query(**kw); c += r["Count"]; start = r.get("LastEvaluatedKey")
        if not start:
            break
    counts[c] = counts.get(c, 0) + 1
print(f"{N} items, backfill {time.time() - t0:.1f} s; GSI count per value -> number of values: {counts} (expect {{100: {N // 100}}})")
