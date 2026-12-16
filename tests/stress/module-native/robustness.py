# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
"""Criterion 6 through ExtendDB: Valkey errors map to DynamoDB errors, and deletes work on a
full instance. Run under up.sh (module-native backend).

OOM: maxmemory is set just above used_memory, then PutItem must answer an error (not 500),
and DeleteItem, DeleteTable and a key revocation (DeleteAccessKey) must still succeed.
BUSY: a Lua busy loop past busy-reply-threshold makes Valkey answer BUSY; GetItem must answer a
retryable 503 (ServiceUnavailable).
"""
import os, subprocess, sys, threading, time
import boto3
from botocore.config import Config
from botocore.exceptions import ClientError

sys.path.insert(0, os.path.dirname(__file__))
from resp import C

cfg = Config(retries={"max_attempts": 0}, connect_timeout=2, read_timeout=10)
ddb = boto3.client("dynamodb", endpoint_url=os.environ["XV_ENDPOINT"], verify=os.environ["XV_CA"], region_name=os.environ["XV_REGION"], config=cfg)


def manage(*a):
    env = dict(os.environ, HOME=os.environ["XV_STATE"], EXTENDDB_PASSWORD=os.environ["XV_ADMIN_PASSWORD"],
               EXTENDDB__SERVER__PORT=os.environ["XV_EXTENDDB_PORT"])
    return subprocess.run([os.environ["XV_BIN"], "manage", "--user", "admin", "--config", os.environ["XV_CONFIG"], *a],
                          env=env, capture_output=True, text=True)
v = C(int(os.environ["XV_STORE_PORT"]), os.environ["XV_STORE_PASSWORD"])
fails = 0


def check(name, ok, detail):
    global fails
    fails += 0 if ok else 1
    print(f"{'PASS' if ok else 'FAIL'} {name}: {detail}", flush=True)


def err(f):
    try:
        f()
        return "ok"
    except ClientError as e:
        return f"{e.response['ResponseMetadata']['HTTPStatusCode']} {e.response['Error']['Code']}: {e.response['Error']['Message'][:120]}"


for t in ("xv_rob", "xv_rob2"):
    ddb.create_table(TableName=t, AttributeDefinitions=[{"AttributeName": "pk", "AttributeType": "S"}],
                     KeySchema=[{"AttributeName": "pk", "KeyType": "HASH"}], BillingMode="PAY_PER_REQUEST")
    ddb.get_waiter("table_exists").wait(TableName=t, WaiterConfig={"Delay": 0.2, "MaxAttempts": 100})
for i in range(200):
    ddb.put_item(TableName="xv_rob", Item={"pk": {"S": f"k{i}"}, "v": {"S": "x" * 1000}})
import json
acct = os.environ["XV_ACCOUNT_ID"]
ak = json.loads(manage("create-access-key", "--account-id", acct, "--user-name", "bench").stdout)["access_key_id"]

# ---- OOM
used = int([l for l in v.cmd("INFO", "memory").decode().split("\r\n") if l.startswith("used_memory:")][0].split(":")[1])
v.cmd("CONFIG", "SET", "maxmemory", str(used + 200_000))
r = "ok"
n = 0
while r == "ok" and n < 5000:
    r = err(lambda: ddb.put_item(TableName="xv_rob", Item={"pk": {"S": f"fill{n}"}, "v": {"S": "y" * 4000}}))
    n += 1
check("OOM PutItem refused as a client error", r.startswith("400") and "LimitExceeded" in r, f"after {n} puts: {r}")
check("OOM GetItem still served", err(lambda: ddb.get_item(TableName="xv_rob", Key={"pk": {"S": "k1"}})) == "ok", "GetItem")
check("OOM DeleteItem works", (d := err(lambda: ddb.delete_item(TableName="xv_rob", Key={"pk": {"S": "k1"}}))) == "ok", d)
r2 = manage("delete-access-key", "--account-id", acct, "--user-name", "bench", "--access-key-id", ak)
check("OOM delete-access-key (revocation) works", r2.returncode == 0, (r2.stdout + r2.stderr).strip()[:200])
check("OOM DeleteTable works", (d := err(lambda: ddb.delete_table(TableName="xv_rob2"))) == "ok", d)
v.cmd("CONFIG", "SET", "maxmemory", "0")

# ---- BUSY
v.cmd("CONFIG", "SET", "busy-reply-threshold", "200")
busy = C(int(os.environ["XV_STORE_PORT"]), os.environ["XV_STORE_PASSWORD"])
th = threading.Thread(target=lambda: busy.pipe(["EVAL", "local t=redis.call('TIME') while true do local n=redis.call('TIME') if tonumber(n[1])-tonumber(t[1])>=3 then break end end return 1", 0]))
th.start()
time.sleep(0.6)
r = err(lambda: ddb.get_item(TableName="xv_rob", Key={"pk": {"S": "k2"}}))
check("BUSY GetItem answers a retryable 503", r.startswith("503"), r)
th.join()
v.cmd("CONFIG", "SET", "busy-reply-threshold", "5000")
ddb.delete_table(TableName="xv_rob")
print(f"{fails} failures")
sys.exit(1 if fails else 0)
