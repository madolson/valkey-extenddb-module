# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
"""Cluster layout: CreateBackup of a table with a GSI, RestoreTableFromBackup into a new table
(another slot, so usually another shard), then item count, GSI count and DescribeTable counters.
Run under tests/stress/module-native/up.sh with XV_BACKEND_NAME=module-native-cluster."""
import os, time
import boto3
d = boto3.client("dynamodb", endpoint_url=os.environ["XV_ENDPOINT"], verify=os.environ["XV_CA"], region_name=os.environ["XV_REGION"])
T, R, N = "xv_bk_src", "xv_bk_dst", 3000
d.create_table(TableName=T, AttributeDefinitions=[{"AttributeName": "pk", "AttributeType": "S"}, {"AttributeName": "g", "AttributeType": "S"}],
               KeySchema=[{"AttributeName": "pk", "KeyType": "HASH"}], BillingMode="PAY_PER_REQUEST",
               GlobalSecondaryIndexes=[{"IndexName": "by_g", "KeySchema": [{"AttributeName": "g", "KeyType": "HASH"}], "Projection": {"ProjectionType": "ALL"}}])
d.get_waiter("table_exists").wait(TableName=T, WaiterConfig={"Delay": 0.2})
for i in range(0, N, 25):
    d.batch_write_item(RequestItems={T: [{"PutRequest": {"Item": {"pk": {"S": f"k{j}"}, "g": {"S": f"g{j % 30}"}}}} for j in range(i, i + 25)]})
arn = d.create_backup(TableName=T, BackupName="bk1")["BackupDetails"]["BackupArn"]
while d.describe_backup(BackupArn=arn)["BackupDescription"]["BackupDetails"]["BackupStatus"] != "AVAILABLE":
    time.sleep(0.5)
d.put_item(TableName=T, Item={"pk": {"S": "after-backup"}, "g": {"S": "g0"}})
t0 = time.time()
d.restore_table_from_backup(TargetTableName=R, BackupArn=arn)
while d.describe_table(TableName=R)["Table"]["TableStatus"] != "ACTIVE":
    time.sleep(0.5)
def scan_count(t):
    n, start = 0, None
    while True:
        kw = {"TableName": t, "Select": "COUNT"}
        if start: kw["ExclusiveStartKey"] = start
        r = d.scan(**kw); n += r["Count"]; start = r.get("LastEvaluatedKey")
        if not start: return n
g0 = d.query(TableName=R, IndexName="by_g", KeyConditionExpression="g = :g", ExpressionAttributeValues={":g": {"S": "g0"}}, Select="COUNT")["Count"]
desc = d.describe_table(TableName=R)["Table"]
print(f"backup of {N} items AVAILABLE; restore ACTIVE in {time.time() - t0:.1f} s; restored scan {scan_count(R)} (expect {N}), GSI g0 {g0} (expect {N // 30}), "
      f"ItemCount {desc['ItemCount']}; source scan {scan_count(T)} (expect {N + 1})")
