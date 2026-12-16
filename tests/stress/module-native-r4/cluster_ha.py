# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
"""module-native on a 3-shard cluster (bench/backends/module-native-cluster.sh, one replica per
primary): writers run PutItem (new keys, GSI attribute, stream on) through ExtendDB while the
table's slot is moved with atomic slot migration (CLUSTER MIGRATESLOTS), then while the primary
holding it is killed (kill -9; its replica is promoted by the cluster). After each event: every
acknowledged write is read back, the GSI holds exactly the base items, ItemCount equals a Scan,
and every stream record minted after the event sorts after every record minted before it.
Run under tests/stress/module-native/up.sh with XV_BACKEND_NAME=module-native-cluster.
argv[1]: migrate | failover | both (default)."""
import os, signal, sys, threading, time
import boto3
from botocore.config import Config
from botocore.exceptions import ClientError, BotoCoreError
sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "module-native"))
from resp import C

PW = os.environ["XV_STORE_PASSWORD"]
BASE = int(os.environ["XV_STORE_PORT"])
PORTS = list(range(BASE, BASE + 6))
T = "xv_ha"
mode = sys.argv[1] if len(sys.argv) > 1 else "both"


def client():
    return boto3.client("dynamodb", endpoint_url=os.environ["XV_ENDPOINT"], verify=os.environ["XV_CA"], region_name=os.environ["XV_REGION"],
                        config=Config(retries={"max_attempts": 0}, read_timeout=10, connect_timeout=5))


def streams():
    return boto3.client("dynamodbstreams", endpoint_url=os.environ["XV_ENDPOINT"], verify=os.environ["XV_CA"], region_name=os.environ["XV_REGION"],
                        config=Config(retries={"max_attempts": 3}))


def crc16(b):
    c = 0
    for x in b:
        c ^= x << 8
        for _ in range(8):
            c = ((c << 1) ^ 0x1021) if c & 0x8000 else (c << 1)
            c &= 0xFFFF
    return c


def node(port):
    try:
        return C(port, PW)
    except OSError:
        return None


def nodes_table():
    """{node id: (port, role, slots set)} from the first live node's CLUSTER NODES."""
    for p in PORTS:
        n = node(p)
        if not n:
            continue
        try:
            txt = n.cmd("CLUSTER", "NODES").decode()
        except Exception:
            continue
        out = {}
        for line in txt.strip().splitlines():
            f = line.split()
            port = int(f[1].split(":")[1].split("@")[0])
            role = "primary" if "master" in f[2] else "replica"
            if "fail" in f[2] and "fail?" not in f[2]:
                role += "(failed)"
            slots = set()
            for r in f[8:]:
                if r.startswith("["):
                    continue
                a, _, b = r.partition("-")
                slots.update(range(int(a), int(b or a) + 1))
            out[f[0]] = (port, role, slots)
        return out
    raise SystemExit("no live node")


def owner(slot):
    for nid, (port, role, slots) in nodes_table().items():
        if role == "primary" and slot in slots:
            return nid, port
    return None, None


ddb = client()
ddb.create_table(TableName=T, AttributeDefinitions=[{"AttributeName": "pk", "AttributeType": "S"}, {"AttributeName": "g", "AttributeType": "S"}],
                 KeySchema=[{"AttributeName": "pk", "KeyType": "HASH"}], BillingMode="PAY_PER_REQUEST",
                 GlobalSecondaryIndexes=[{"IndexName": "by_g", "KeySchema": [{"AttributeName": "g", "KeyType": "HASH"}], "Projection": {"ProjectionType": "ALL"}}],
                 StreamSpecification={"StreamEnabled": True, "StreamViewType": "NEW_IMAGE"})
ddb.get_waiter("table_exists").wait(TableName=T, WaiterConfig={"Delay": 0.2, "MaxAttempts": 100})
desc = ddb.describe_table(TableName=T)["Table"]
tid = desc["TableId"]
slot = crc16(tid.encode()) % 16384
print(f"table {T} id {tid} slot {slot}; owner {owner(slot)}")

acked, errors, lock, stop = {}, {}, threading.Lock(), threading.Event()
phase = ["before"]


def writer(w):
    c, i = client(), 0
    while not stop.is_set():
        pk = f"{phase[0].split('-', 1)[1]}-w{w}-{i}"
        i += 1
        t0 = time.time()
        try:
            c.put_item(TableName=T, Item={"pk": {"S": pk}, "g": {"S": f"g{i % 50}"}, "ph": {"S": phase[0]}})
            with lock:
                acked[pk] = (phase[0], t0)
        except (ClientError, BotoCoreError) as e:
            code = e.response["Error"]["Code"] if isinstance(e, ClientError) else type(e).__name__
            with lock:
                errors.setdefault((phase[0], code), []).append(t0)


def run_event(name, fn):
    phase[0] = "before-" + name
    stop.clear()
    ths = [threading.Thread(target=writer, args=(w,), daemon=True) for w in range(8)]
    for t in ths:
        t.start()
    time.sleep(3)
    phase[0] = "during-" + name
    t0 = time.time()
    try:
        fn()
    except Exception:
        stop.set()
        raise
    took = time.time() - t0
    phase[0] = "after-" + name
    time.sleep(3)
    stop.set()
    for t in ths:
        t.join()
    with lock:
        n = {p: sum(1 for v in acked.values() if v[0] == p) for p in ("before-" + name, "during-" + name, "after-" + name)}
        errs = {f"{p}/{c}": len(v) for (p, c), v in errors.items() if p.endswith(name)}
        window = [t for (p, c), v in errors.items() if p.endswith(name) for t in v]
    span = f"{max(window) - min(window):.2f} s" if window else "none"
    print(f"## {name}: took {took:.2f} s; acknowledged {n}; errors {errs}; error span {span}")


def migrate():
    nid, port = owner(slot)
    targets = [k for k, (p, r, s) in nodes_table().items() if r == "primary" and k != nid]
    tgt = targets[0]
    src = node(port)
    print(f"MIGRATESLOTS {slot} from {port} to {nodes_table()[tgt][0]}: {src.cmd('CLUSTER', 'MIGRATESLOTS', 'SLOTSRANGE', str(slot), str(slot), 'NODE', tgt)}")
    for _ in range(600):
        time.sleep(0.1)
        if owner(slot)[0] == tgt:
            break
    print(f"owner after: {owner(slot)}")


def failover():
    nid, port = owner(slot)
    pid = int(node(port).cmd("INFO", "server").decode().split("process_id:")[1].split("\r")[0])
    os.kill(pid, signal.SIGKILL)
    print(f"kill -9 primary {port} pid {pid}")
    for _ in range(300):
        time.sleep(0.1)
        o = owner(slot)
        if o[0] and o[1] != port:
            break
    print(f"owner after: {owner(slot)}")


def check(name):
    c = client()
    for _ in range(50):
        try:
            c.describe_table(TableName=T)
            break
        except Exception:
            time.sleep(0.2)
    missing = []
    keys = list(acked)
    for i in range(0, len(keys), 100):
        req = {T: {"Keys": [{"pk": {"S": k}} for k in keys[i:i + 100]], "ConsistentRead": True}}
        while req:
            r = c.batch_get_item(RequestItems=req)
            got = {it["pk"]["S"] for it in r["Responses"].get(T, [])}
            missing += [k for k in keys[i:i + 100] if k not in got and not r.get("UnprocessedKeys")]
            req = r.get("UnprocessedKeys") or None
    items, start = [], None
    while True:
        kw = {"TableName": T, "ConsistentRead": True}
        if start:
            kw["ExclusiveStartKey"] = start
        r = c.scan(**kw)
        items += r["Items"]
        start = r.get("LastEvaluatedKey")
        if not start:
            break
    gsi = 0
    for g in range(50):
        start = None
        while True:
            kw = {"TableName": T, "IndexName": "by_g", "KeyConditionExpression": "g = :g", "ExpressionAttributeValues": {":g": {"S": f"g{g}"}}, "Select": "COUNT"}
            if start:
                kw["ExclusiveStartKey"] = start
            r = c.query(**kw)
            gsi += r["Count"]
            start = r.get("LastEvaluatedKey")
            if not start:
                break
    ic = c.describe_table(TableName=T)["Table"]["ItemCount"]
    lost = [k for k in missing]
    by_phase = {}
    for k in lost:
        by_phase[acked[k][0]] = by_phase.get(acked[k][0], 0) + 1
    print(f"   acknowledged {len(acked)}, missing {len(lost)} {by_phase}; scan {len(items)}; GSI entries {gsi}; ItemCount {ic}")
    # Stream: max sequence number of records written before the event vs min of those after.
    s = streams()
    arn = c.describe_table(TableName=T)["Table"]["LatestStreamArn"]
    recs = []
    for sh in s.describe_stream(StreamArn=arn)["StreamDescription"]["Shards"]:
        it = s.get_shard_iterator(StreamArn=arn, ShardId=sh["ShardId"], ShardIteratorType="TRIM_HORIZON")["ShardIterator"]
        while it:
            r = s.get_records(ShardIterator=it, Limit=1000)
            for x in r["Records"]:
                recs.append((sh["ShardId"], int(x["dynamodb"]["SequenceNumber"]), x["dynamodb"]["NewImage"]["ph"]["S"]))
            it = r.get("NextShardIterator") if r["Records"] else None
    ok = True
    for shard in {r[0] for r in recs}:
        before = [r[1] for r in recs if r[0] == shard and r[2] in ("before-" + name, "during-" + name)]
        after = [r[1] for r in recs if r[0] == shard and r[2] == "after-" + name]
        if before and after and min(after) <= max(before):
            ok = False
    dup = len(recs) - len({(r[0], r[1]) for r in recs})
    print(f"   stream records {len(recs)} (duplicate sequence numbers {dup}); every after-{name} record sorts after the earlier ones in its shard: {ok}")
    print(f"   epoch of the table's tag on the owner: {node(owner(slot)[1]).cmd('GET', 'xvddb:{' + tid + '}:epoch')}")


if mode in ("migrate", "both"):
    run_event("migrate", migrate)
    check("migrate")
if mode in ("failover", "both"):
    run_event("failover", failover)
    check("failover")
