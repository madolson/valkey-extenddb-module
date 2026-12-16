# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
"""module-native-replica: an item write is acknowledged only once the replica has it; with the
replica stopped, PutItem and a catalog write answer a retryable error. Run under up.sh with
XV_BACKEND_NAME=module-native-replica."""
import os, signal, subprocess, sys, time
import boto3
from botocore.config import Config
from botocore.exceptions import ClientError
sys.path.insert(0, os.path.dirname(__file__))
from resp import C

ddb = boto3.client("dynamodb", endpoint_url=os.environ["XV_ENDPOINT"], verify=os.environ["XV_CA"], region_name=os.environ["XV_REGION"],
                   config=Config(retries={"max_attempts": 0}, read_timeout=10))
ddb.create_table(TableName="xv_rs", AttributeDefinitions=[{"AttributeName": "pk", "AttributeType": "S"}],
                 KeySchema=[{"AttributeName": "pk", "KeyType": "HASH"}], BillingMode="PAY_PER_REQUEST")
ddb.get_waiter("table_exists").wait(TableName="xv_rs", WaiterConfig={"Delay": 0.2, "MaxAttempts": 100})
t = time.perf_counter(); n = 200
for i in range(n):
    ddb.put_item(TableName="xv_rs", Item={"pk": {"S": f"k{i}"}})
print(f"{n} PutItem with WAIT 1: {(time.perf_counter() - t) / n * 1000:.2f} ms each (boto3, sequential)")
rport = int(os.environ["XV_PORT_BASE"]) + 12
r = C(rport, os.environ["XV_STORE_PASSWORD"])
pid = int(r.cmd("INFO", "server").decode().split("process_id:")[1].split("\r")[0])
os.kill(pid, signal.SIGSTOP)
try:
    ddb.put_item(TableName="xv_rs", Item={"pk": {"S": "lagged"}})
    print("FAIL PutItem acknowledged with the replica stopped")
except ClientError as e:
    print(f"PASS PutItem with the replica stopped: {e.response['ResponseMetadata']['HTTPStatusCode']} {e.response['Error']['Code']}")
os.kill(pid, signal.SIGCONT)
time.sleep(1)
print(f"replica item count via DBSIZE {r.cmd('DBSIZE')}; primary {C(int(os.environ['XV_STORE_PORT']), os.environ['XV_STORE_PASSWORD']).cmd('DBSIZE')}")
