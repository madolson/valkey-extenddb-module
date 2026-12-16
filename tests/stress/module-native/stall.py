# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
"""Criterion 5: no O(table) operation stalls the Valkey main thread.

Loads XV_STALL_ITEMS (default 1,000,000) items of about 200 B into table `big` through ExtendDB,
then runs three phases against it while two probes run:
  * PING every 1 ms on a raw connection: its latency is the main-thread stall seen by any client;
  * GetItem through ExtendDB from extenddb-bench's open-loop loadgen on table `bench` (stall.sh).
Phases: UpdateTable adding a GSI (until ACTIVE), CreateBackup (until AVAILABLE), DeleteTable
(until every key of the table is gone). Per phase: PING p50/p99/max, GetItem p50/p99, the
Valkey LATENCY LATEST events (latency-monitor-threshold 1 ms) and SLOWLOG entries over 1 ms.
Run under up.sh.
"""
import concurrent.futures as cf, os, sys, time
import boto3
from botocore.config import Config

sys.path.insert(0, os.path.dirname(__file__))
from resp import C, pct

N = int(os.environ.get("XV_STALL_ITEMS", "1000000"))
cfg = Config(retries={"max_attempts": 3}, max_pool_connections=64, connect_timeout=2, read_timeout=30)
mk = lambda: boto3.client("dynamodb", endpoint_url=os.environ["XV_ENDPOINT"], verify=os.environ["XV_CA"], region_name=os.environ["XV_REGION"], config=cfg)
ddb = mk()
port, pw = int(os.environ["XV_STORE_PORT"]), os.environ["XV_STORE_PASSWORD"]
v = C(port, pw)


def table(name, **kw):
    ddb.create_table(TableName=name, AttributeDefinitions=[{"AttributeName": "pk", "AttributeType": "S"}],
                     KeySchema=[{"AttributeName": "pk", "KeyType": "HASH"}], BillingMode="PAY_PER_REQUEST", **kw)
    ddb.get_waiter("table_exists").wait(TableName=name, WaiterConfig={"Delay": 0.2, "MaxAttempts": 300})


table("big")
t0 = time.time()
def load(lo):
    c = mk()
    for b in range(lo, min(lo + 10000, N), 25):
        reqs = [{"PutRequest": {"Item": {"pk": {"S": f"k{i:09d}"}, "g": {"S": f"g{i % 1000:04d}"}, "v": {"S": "y" * 150}}}} for i in range(b, min(b + 25, N))]
        while reqs:
            r = c.batch_write_item(RequestItems={"big": reqs})
            reqs = r.get("UnprocessedItems", {}).get("big", [])
with cf.ThreadPoolExecutor(48) as ex:
    list(ex.map(load, range(0, N, 10000)))
d = ddb.describe_table(TableName="big")["Table"]
print(f"loaded {N} items in {time.time() - t0:.0f} s; DescribeTable ItemCount={d.get('ItemCount')} TableSizeBytes={d.get('TableSizeBytes')}; "
      f"used_memory={v.cmd('INFO', 'memory').decode().split('used_memory:')[1].split(chr(13))[0]}", flush=True)

PROBE = r"""
import sys, time
sys.path.insert(0, sys.argv[3])
from resp import C
c = C(int(sys.argv[1]), sys.argv[2]); out = []
end = time.time() + 3600
while time.time() < end:
    t = time.perf_counter_ns(); c.cmd("PING"); out.append((time.perf_counter_ns() - t) / 1e6)
    time.sleep(0.001)
    if len(out) % 100 == 0:
        try:
            open(sys.argv[4]).close(); break
        except OSError:
            pass
print(" ".join(f"{x:.3f}" for x in out))
"""
phases = []


def phase(name, start, done):
    import subprocess, tempfile
    v.cmd("CONFIG", "SET", "latency-monitor-threshold", "1"); v.cmd("LATENCY", "RESET")
    v.cmd("CONFIG", "SET", "slowlog-log-slower-than", "1000"); v.cmd("SLOWLOG", "RESET")
    flag = tempfile.mktemp()
    pr = subprocess.Popen([sys.executable, "-I", "-c", PROBE, str(port), pw, os.path.dirname(os.path.abspath(__file__)), flag],
                          stdout=subprocess.PIPE, text=True)
    time.sleep(2)
    t = time.time(); start()
    while not done():
        time.sleep(0.2)
    t1 = time.time()
    time.sleep(1)
    open(flag, "w").close()
    pings = [float(x) for x in pr.communicate()[0].split()]
    os.unlink(flag)
    lat = v.cmd("LATENCY", "LATEST")
    slow = v.cmd("SLOWLOG", "GET", "128")
    smax = max((e[2] for e in slow), default=0)
    cmds = sorted({e[3][0].decode() for e in slow})
    phases.append({"phase": name, "start": t, "end": t1})
    print(f"{name:12} took {t1 - t:7.1f} s | PING (separate process, every 1 ms) n={len(pings)} p50={pct(pings, .5):.3f} p99={pct(pings, .99):.3f} "
          f"max={max(pings):.3f} ms", flush=True)
    print(f"{'':12} LATENCY LATEST (event, time, latest ms, max ms, ...) {[[x.decode() if isinstance(x, bytes) else x for x in e] for e in lat]}", flush=True)
    print(f"{'':12} SLOWLOG entries over 1 ms: {len(slow)}, max {smax} us, commands {cmds}", flush=True)


def gsi_active():
    t = ddb.describe_table(TableName="big")["Table"]
    return all(g["IndexStatus"] == "ACTIVE" for g in t.get("GlobalSecondaryIndexes", [])) and t.get("GlobalSecondaryIndexes")
phase("gsi-backfill", lambda: ddb.update_table(TableName="big", AttributeDefinitions=[{"AttributeName": "g", "AttributeType": "S"}],
      GlobalSecondaryIndexUpdates=[{"Create": {"IndexName": "byg", "KeySchema": [{"AttributeName": "g", "KeyType": "HASH"}], "Projection": {"ProjectionType": "KEYS_ONLY"}}}]), gsi_active)
q = ddb.query(TableName="big", IndexName="byg", KeyConditionExpression="g = :g", ExpressionAttributeValues={":g": {"S": "g0007"}}, Select="COUNT")
print(f"{'':12} GSI query g=g0007 Count={q['Count']} (expect {N // 1000})", flush=True)
arn = {}
phase("backup", lambda: arn.update(a=ddb.create_backup(TableName="big", BackupName="stall")["BackupDetails"]["BackupArn"]),
      lambda: ddb.describe_backup(BackupArn=arn["a"])["BackupDescription"]["BackupDetails"]["BackupStatus"] == "AVAILABLE")
def gone():
    try:
        ddb.describe_table(TableName="big")
        return False
    except ddb.exceptions.ResourceNotFoundException:
        return int(v.cmd("DBSIZE")) < 13000  # `bench` (10,000 partitions) plus catalog keys
phase("delete-table", lambda: ddb.delete_table(TableName="big"), gone)
print(f"after delete DBSIZE={v.cmd('DBSIZE')}", flush=True)
import json
json.dump(phases, open(os.environ["XV_STALL_PHASES"], "w"))
