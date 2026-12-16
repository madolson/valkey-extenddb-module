# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
"""kill -9 valkey-server under write load, restart it from its AOF, count lost
acknowledged writes. Process crash only: the page cache survives, so this
does not model a host crash (see docs/options/rust-module.md section 7).

Run: XV_DURABILITY=always tests/stress/rust-module/demo.sh ~/ext-valkey/venv/bin/python -I tests/stress/rust-module/durability.py
"""
import os, subprocess, sys, threading, time
import boto3
from botocore.config import Config
from botocore.exceptions import BotoCoreError, ClientError

ddb = boto3.client("dynamodb", endpoint_url=os.environ["XV_ENDPOINT"], verify=os.environ["XV_CA"],
                   region_name=os.environ["XV_REGION"], config=Config(retries={"max_attempts": 0}, max_pool_connections=40,
                                                                      connect_timeout=2, read_timeout=5))
ddb.create_table(TableName="xv_dur", AttributeDefinitions=[{"AttributeName": "pk", "AttributeType": "S"}],
                 KeySchema=[{"AttributeName": "pk", "KeyType": "HASH"}], BillingMode="PAY_PER_REQUEST")
ddb.get_waiter("table_exists").wait(TableName="xv_dur", WaiterConfig={"Delay": 0.2, "MaxAttempts": 100})

acked = {}          # key -> highest acknowledged counter value
lock = threading.Lock()
stop = threading.Event()
def writer(w):
    n = 0
    while not stop.is_set():
        try:
            r = ddb.update_item(TableName="xv_dur", Key={"pk": {"S": f"w{w}"}}, UpdateExpression="ADD n :one",
                                ExpressionAttributeValues={":one": {"N": "1"}}, ReturnValues="UPDATED_NEW")
            with lock:
                acked[f"w{w}"] = max(acked.get(f"w{w}", 0), int(r["Attributes"]["n"]["N"]))
            n += 1
        except (ClientError, BotoCoreError):
            time.sleep(0.01)
ths = [threading.Thread(target=writer, args=(w,)) for w in range(32)]
for t in ths:
    t.start()
time.sleep(3)
port = os.environ["XV_STORE_PORT"]
pid = subprocess.run(["bash", "-c", f"ss -ltnpH 'sport = :{port}' | grep -o 'pid=[0-9]*' | head -1 | cut -d= -f2"], capture_output=True, text=True).stdout.strip()
with lock:
    before = sum(acked.values())
os.kill(int(pid), 9)
t_kill = time.time()
time.sleep(0.5)
conf = os.path.join(os.environ["XV_STATE"], "valkey", "valkey.conf")
p = subprocess.Popen(["taskset", "-c", os.environ.get("XV_SERVER_CPUS", "8-11"), os.path.expanduser("~/ext-valkey/deps/valkey/src/valkey-server"), conf])
time.sleep(3)
stop.set()
for t in ths:
    t.join()
lost = []
for k, v in sorted(acked.items()):
    r = ddb.get_item(TableName="xv_dur", Key={"pk": {"S": k}}, ConsistentRead=True)
    got = int(r.get("Item", {}).get("n", {"N": "0"})["N"])
    if got < v:
        lost.append((k, v, got))
fsync = subprocess.run([os.path.expanduser("~/ext-valkey/deps/valkey/src/valkey-cli"), "--no-auth-warning", "-p", port, "CONFIG", "GET", "appendfsync"],
                       env=dict(os.environ, REDISCLI_AUTH=os.environ["XV_STORE_PASSWORD"]), capture_output=True, text=True).stdout.split()
print(f"appendfsync={fsync[-1]}: {sum(acked.values())} acknowledged increments over 32 keys ({before} before kill -9 of pid {pid}); "
      f"lost acknowledged: {sum(v - g for _, v, g in lost)} on {len(lost)} keys {lost[:3]}")
ddb.delete_table(TableName="xv_dur")
p.terminate()
sys.exit(1 if lost else 0)
