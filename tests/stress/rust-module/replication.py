# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
"""Replica convergence, RDB round trip and AOF rewrite round trip of the xvddb type.

Run: tests/stress/rust-module/demo.sh ~/ext-valkey/venv/bin/python -I tests/stress/rust-module/replication.py

Loads data through ExtendDB (tables with a GSI, an LSI and a stream), starts a
replica of the harness's valkey-server while writes continue, then compares
DUMP of every key (DUMP serializes through the type's rdb_save, so equal bytes
mean equal partitions). Then: SAVE and load the RDB into a fresh server; BGREWRITEAOF
and load the rewritten AOF (DDB.LOADRAW lines) into a fresh server. Every
server binds loopback with the run's password.
"""
import os, socket, subprocess, sys, tempfile, threading, time
import boto3
from botocore.config import Config

VALKEY = os.path.expanduser("~/ext-valkey/deps/valkey/src/valkey-server")
MODULE = os.path.join(os.path.dirname(__file__), "../../../target/release/libxv_ddb_module.so")
PW = os.environ["XV_STORE_PASSWORD"]
PRIMARY = int(os.environ["XV_STORE_PORT"])
BASE = int(os.environ.get("XV_PORT_BASE", "20420"))
fails = 0

def check(name, cond, detail=""):
    global fails
    print(("PASS " if cond else "FAIL ") + name + ("" if cond else f"  {detail}"), flush=True)
    fails += 0 if cond else 1

class Resp:
    def __init__(self, port):
        self.s = socket.create_connection(("127.0.0.1", port))
        self.f = self.s.makefile("rb")
        self.cmd("AUTH", PW)
    def cmd(self, *a):
        out = b"*%d\r\n" % len(a)
        for x in a:
            x = x if isinstance(x, bytes) else str(x).encode()
            out += b"$%d\r\n%s\r\n" % (len(x), x)
        self.s.sendall(out)
        return self.read()
    def read(self):
        line = self.f.readline()
        t, rest = line[:1], line[1:-2]
        if t in (b"+", b":"):
            return int(rest) if t == b":" else rest.decode()
        if t == b"-":
            raise RuntimeError(rest.decode())
        if t == b"$":
            n = int(rest)
            if n < 0:
                return None
            d = self.f.read(n + 2)
            return d[:-2]
        if t == b"*":
            n = int(rest)
            return None if n < 0 else [self.read() for _ in range(n)]
        raise RuntimeError(f"bad reply {line!r}")

def keys(c):
    cur, out = b"0", []
    while True:
        cur, ks = c.cmd("SCAN", cur, "COUNT", 1000)
        out += ks
        if cur in (b"0", 0):
            return sorted(out)

def dumps(c):
    return {k: c.cmd("DUMP", k) for k in keys(c)}

def start(port, d, extra=()):
    conf = os.path.join(d, "valkey.conf")
    with open(conf, "w") as f:
        f.write(f"bind 127.0.0.1 -::1\nprotected-mode yes\nport {port}\nrequirepass {PW}\nmasterauth {PW}\n"
                f"dir {d}\nloadmodule {os.path.abspath(MODULE)}\nlogfile {d}/valkey.log\n" + "".join(x + "\n" for x in extra))
    os.chmod(conf, 0o600)
    p = subprocess.Popen(["taskset", "-c", os.environ.get("XV_SERVER_CPUS", "8-11"), VALKEY, conf])
    for _ in range(100):
        try:
            c = Resp(port)
            for _ in range(200):
                try:
                    c.cmd("PING")
                    return p, c
                except RuntimeError as e:  # LOADING
                    time.sleep(0.05)
        except OSError:
            time.sleep(0.05)
    raise RuntimeError(f"valkey on {port} did not start: {open(d + '/valkey.log').read()[-500:]}")

ddb = boto3.client("dynamodb", endpoint_url=os.environ["XV_ENDPOINT"], verify=os.environ["XV_CA"],
                   region_name=os.environ["XV_REGION"], config=Config(retries={"max_attempts": 0}, max_pool_connections=16))
ddb.create_table(TableName="xvr", AttributeDefinitions=[{"AttributeName": a, "AttributeType": t} for a, t in [("pk", "S"), ("sk", "N"), ("g", "S"), ("l", "N")]],
                 KeySchema=[{"AttributeName": "pk", "KeyType": "HASH"}, {"AttributeName": "sk", "KeyType": "RANGE"}],
                 GlobalSecondaryIndexes=[{"IndexName": "gsi_g", "KeySchema": [{"AttributeName": "g", "KeyType": "HASH"}], "Projection": {"ProjectionType": "ALL"}}],
                 LocalSecondaryIndexes=[{"IndexName": "lsi_l", "KeySchema": [{"AttributeName": "pk", "KeyType": "HASH"}, {"AttributeName": "l", "KeyType": "RANGE"}], "Projection": {"ProjectionType": "KEYS_ONLY"}}],
                 StreamSpecification={"StreamEnabled": True, "StreamViewType": "NEW_AND_OLD_IMAGES"}, BillingMode="PAY_PER_REQUEST")
ddb.get_waiter("table_exists").wait(TableName="xvr", WaiterConfig={"Delay": 0.2, "MaxAttempts": 100})

def load(lo, hi):
    for i in range(lo, hi):
        ddb.put_item(TableName="xvr", Item={"pk": {"S": f"p{i % 97}"}, "sk": {"N": str(i)}, "g": {"S": f"g{i % 13}"}, "l": {"N": str(-i)}, "v": {"S": "x" * 100}})
        if i % 3 == 0:
            ddb.update_item(TableName="xvr", Key={"pk": {"S": f"p{i % 97}"}, "sk": {"N": str(i)}}, UpdateExpression="ADD c :one SET g = :g",
                            ExpressionAttributeValues={":one": {"N": "1"}, ":g": {"S": f"h{i % 7}"}})
        if i % 5 == 0:
            ddb.delete_item(TableName="xvr", Key={"pk": {"S": f"p{i % 97}"}, "sk": {"N": str(i - 1)}})
        if i % 50 == 0:
            ddb.transact_write_items(TransactItems=[{"Update": {"TableName": "xvr", "Key": {"pk": {"S": f"p{j}"}, "sk": {"N": "0"}},
                                     "UpdateExpression": "ADD t :one", "ExpressionAttributeValues": {":one": {"N": "1"}}}} for j in range(4)])

load(0, 2000)
work = tempfile.mkdtemp(prefix="xvrm-repl-", dir=os.environ["XV_STATE"])
os.makedirs(f"{work}/replica"); os.makedirs(f"{work}/rdb"); os.makedirs(f"{work}/aof")
primary = Resp(PRIMARY)
import atexit
procs = []
atexit.register(lambda: [p.terminate() for p in procs])
rp, replica = start(BASE + 15, f"{work}/replica", [f"replicaof 127.0.0.1 {PRIMARY}", "appendonly no", 'save ""'])
procs.append(rp)
th = threading.Thread(target=load, args=(2000, 4000)); th.start()   # writes during the full sync and after
th.join()
for _ in range(200):
    info = replica.cmd("INFO", "replication").decode()
    off_p = int([l for l in primary.cmd("INFO", "replication").decode().split("\r\n") if l.startswith("master_repl_offset:")][0].split(":")[1])
    off_r = [l for l in info.split("\r\n") if l.startswith("slave_repl_offset:")]
    if "master_link_status:up" in info and off_r and int(off_r[0].split(":")[1]) >= off_p:
        break
    time.sleep(0.1)
dp, dr = dumps(primary), dumps(replica)
types = {}
for k in dp:
    t = primary.cmd("TYPE", k)
    types[t] = types.get(t, 0) + 1
n_items = sum(primary.cmd("DDB.INFO", k)[1] for k in dp if k.startswith(b"xv:p:"))
print(f"primary: {len(dp)} keys {types}, {n_items} entries in partition keys (items + GSI entries)")
check(f"replica converged after full sync + live writes: {len(dr)} keys, DUMP equal for every key", dp == dr,
      [k for k in dp if dp.get(k) != dr.get(k)][:3])

# RDB round trip.
primary.cmd("SAVE")
subprocess.run(["cp", f"{os.environ['XV_STATE']}/valkey/dump.rdb", f"{work}/rdb/dump.rdb"], check=True)
p2, c2 = start(BASE + 16, f"{work}/rdb", ["appendonly no", 'save ""']); procs.append(p2)
check(f"RDB round trip: {len(dp)} keys, DUMP equal for every key", dumps(c2) == dp)

# AOF rewrite round trip (aof_rewrite emits DDB.LOADRAW).
primary.cmd("CONFIG", "SET", "aof-use-rdb-preamble", "no")   # so the base file is commands from aof_rewrite
primary.cmd("BGREWRITEAOF")
for _ in range(200):
    if "aof_rewrite_in_progress:0" in primary.cmd("INFO", "persistence").decode():
        break
    time.sleep(0.1)
time.sleep(0.5)
subprocess.run(f"cp -r {os.environ['XV_STATE']}/valkey/appendonlydir {work}/aof/", shell=True, check=True)
p3, c3 = start(BASE + 17, f"{work}/aof", ["appendonly yes", 'save ""']); procs.append(p3)
check(f"AOF rewrite round trip: DUMP equal for every key", dumps(c3) == dp)
loadraw = subprocess.run(f"cat {work}/aof/appendonlydir/*.base.aof | grep -a -c -i '^DDB.LOADRAW'", shell=True, capture_output=True, text=True).stdout.strip()
check(f"base AOF is aof_rewrite output: {loadraw} DDB.LOADRAW records for {types.get('xvddbpart')} module keys", loadraw == str(types.get("xvddbpart")))
mem = primary.cmd("MEMORY", "USAGE", keys(primary)[0])
print(f"MEMORY USAGE on a module key (mem_usage callback): {mem}")

for p in (rp, p2, p3):
    p.terminate()
    p.wait(10)
ddb.delete_table(TableName="xvr")
print(f"\n{fails} failures")
sys.exit(1 if fails else 0)
