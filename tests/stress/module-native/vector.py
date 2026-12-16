# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
"""Vector search on module-native: exact results against a brute force in Python, the
partition pre-filter (a scoped search reads only its partition), the DDB.VSCAN bound per
call, and an UpdateTable-added index walking CREATING -> ACTIVE over a populated table.
Run under up.sh: tests/stress/module-native/up.sh ~/ext-valkey/venv/bin/python -I tests/stress/module-native/vector.py"""
import math, os, random, struct, sys, time
import boto3
sys.path.insert(0, os.path.dirname(__file__))
from resp import C

N, D, TENANTS, K = int(os.environ.get("XV_VEC_N", 4000)), int(os.environ.get("XV_VEC_D", 1024)), 4, 10
ddb = boto3.client("dynamodb", endpoint_url=os.environ["XV_ENDPOINT"], verify=os.environ["XV_CA"], region_name=os.environ["XV_REGION"])
v = C(int(os.environ["XV_STORE_PORT"]), os.environ["XV_STORE_PASSWORD"])
rnd = random.Random(7)
f32 = lambda x: struct.unpack("f", struct.pack("f", x))[0]


def vix(name, fn, scoped):
    d = {"IndexName": name, "VectorAttribute": {"AttributeName": "emb"}, "Dimensions": D, "DistanceFunction": fn, "Projection": {"ProjectionType": "KEYS_ONLY"}}
    if scoped:
        d["SearchSchema"] = [{"AttributeName": "tenant", "SearchSchemaElementType": "HASH"}]
    return d


def score(fn, q, c):
    dot = sum(a * b for a, b in zip(q, c))
    if fn == "DOT_PRODUCT":
        return dot
    if fn == "EUCLIDEAN":
        return math.sqrt(sum((a - b) ** 2 for a, b in zip(q, c)))
    return 1 - max(-1.0, min(1.0, dot / (math.sqrt(sum(a * a for a in q)) * math.sqrt(sum(b * b for b in c)))))


def brute(fn, q, tenant=None):
    rows = [(score(fn, q, e), pk) for pk, (t, e) in items.items() if tenant in (None, t)]
    rows.sort(key=lambda r: -r[0] if fn == "DOT_PRODUCT" else r[0])
    return [pk for _, pk in rows[:K]]


def vscan_stats():
    s = v.cmd("INFO", "commandstats").decode()
    for line in s.splitlines():
        if line.startswith("cmdstat_ddb.vscan:") or line.startswith("cmdstat_DDB.VSCAN:"):
            kv = dict(x.split("=") for x in line.split(":", 1)[1].split(","))
            return int(kv["calls"]), float(kv["usec"])
    return 0, 0.0


def max_vscan_us():
    worst = 0
    for e in v.cmd("SLOWLOG", "GET", "100000"):
        if e[3] and e[3][0].lower() == b"ddb.vscan":
            worst = max(worst, e[2])
    return worst


def search(index, q, tenant=None):
    req = {"TableName": "xv_vec", "IndexName": index, "SearchVector": [{"N": str(x)} for x in q], "TopK": K}
    if tenant:
        req.update(SearchConditionExpression="tenant = :t", ExpressionAttributeValues={":t": {"S": tenant}})
    v.cmd("SLOWLOG", "RESET")
    c0, u0 = vscan_stats()
    t = time.perf_counter()
    r = ddb.search_vectors(**req)
    ms = (time.perf_counter() - t) * 1000
    c1, u1 = vscan_stats()
    return [h["Item"]["pk"]["S"] for h in r["SearchResults"]], c1 - c0, (u1 - u0) / max(1, c1 - c0), max_vscan_us(), ms


ddb.create_table(TableName="xv_vec", BillingMode="PAY_PER_REQUEST", KeySchema=[{"AttributeName": "pk", "KeyType": "HASH"}],
                 AttributeDefinitions=[{"AttributeName": "pk", "AttributeType": "S"}, {"AttributeName": "tenant", "AttributeType": "S"}],
                 VectorIndexes=[vix("scoped", "COSINE", True), vix("whole", "DOT_PRODUCT", False)])
ddb.get_waiter("table_exists").wait(TableName="xv_vec", WaiterConfig={"Delay": 0.2, "MaxAttempts": 100})
items = {}
t = time.perf_counter()
for b in range(0, N, 25):
    reqs = []
    for i in range(b, min(N, b + 25)):
        e = [round(rnd.uniform(-1, 1), 4) for _ in range(D)]
        items[f"k{i:05d}"] = (f"t{i % TENANTS}", [f32(x) for x in e])
        reqs.append({"PutRequest": {"Item": {"pk": {"S": f"k{i:05d}"}, "tenant": {"S": f"t{i % TENANTS}"}, "emb": {"L": [{"N": str(x)} for x in e]}}}})
    left = {"xv_vec": reqs}
    while left:
        left = ddb.batch_write_item(RequestItems=left).get("UnprocessedItems") or None
print(f"loaded {N} items, {D} dimensions, {TENANTS} tenants in {time.perf_counter() - t:.1f}s")
v.cmd("CONFIG", "SET", "slowlog-log-slower-than", "0")
v.cmd("CONFIG", "SET", "slowlog-max-len", "100000")
q = [f32(rnd.uniform(-1, 1)) for _ in range(D)]
ok = True
for index, fn, tenant in (("scoped", "COSINE", "t1"), ("whole", "DOT_PRODUCT", None)):
    got, calls, avg, worst, ms = search(index, q, tenant)
    want = brute(fn, q, tenant)
    ok &= got == want
    print(f"{index:7s} {fn:11s} tenant={tenant or '-':3s} partition={N // TENANTS if tenant else N:5d} items: "
          f"top{K} equals brute force: {got == want}; DDB.VSCAN calls {calls}, avg {avg:.0f} us, max {worst} us; SearchVectors {ms:.1f} ms")

# UpdateTable on the populated table: CREATING (Backfilling false, then true) until the bounded backfill ends.
v.cmd("CONFIG", "RESETSTAT")
ddb.update_table(TableName="xv_vec", VectorIndexUpdates=[{"Create": vix("late", "EUCLIDEAN", False)}])
seen, t = [], time.perf_counter()
while True:
    ix = next(i for i in ddb.describe_table(TableName="xv_vec")["Table"]["VectorIndexes"] if i["IndexName"] == "late")
    st = (ix["IndexStatus"], ix.get("Backfilling"))
    if not seen or seen[-1] != st:
        seen.append(st)
    if st[0] == "ACTIVE":
        break
    time.sleep(0.05)
bf = [l for l in v.cmd("INFO", "commandstats").decode().splitlines() if "bfstep" in l.lower()]
print(f"late    UpdateTable add: statuses {seen} in {time.perf_counter() - t:.2f}s; {bf[0] if bf else 'no DDB.BFSTEP'}")
got, calls, avg, worst, ms = search("late", q)
want = brute("EUCLIDEAN", q)
ok &= got == want
print(f"late    EUCLIDEAN   tenant=-   partition={N:5d} items: top{K} equals brute force: {got == want}; DDB.VSCAN calls {calls}, avg {avg:.0f} us, max {worst} us; SearchVectors {ms:.1f} ms")
print("PASS" if ok else "FAIL")
sys.exit(0 if ok else 1)
