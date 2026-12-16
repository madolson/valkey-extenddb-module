# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
"""Criteria 4b and 4c on the catalog substrate (DDB.CX), primary + async replica.

4b: a version read on the old primary inside the lag window must not match anything the new
    primary mints after failover (epoch in every version), so a stale CAS is rejected.
4c: a revoked access key comes back after a lagged failover with the async default; with the
    replica barrier (WAITAOF 1 1, what catalog_sync = "replica" sends) the revoke is never
    acknowledged unless the replica has it. Cost of each barrier measured with a healthy replica.

Lag is made with SIGSTOP on the replica (replication stream stops being applied); failover is
kill -9 of the primary, SIGCONT and REPLICAOF NO ONE on the replica.

usage: failover.py <valkey-server> <everysec|always> <port_primary> <port_replica>
"""
import atexit, os, secrets, signal, subprocess, sys, time
sys.path.insert(0, os.path.dirname(__file__))
from resp import C, RespError, start, stop, pct, WIRE

server, fsync, pp, pr = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
pw = secrets.token_hex(16)
base = os.path.expanduser(os.environ.get("XV_STRESS_STATE", "~/ext-valkey/state/module-native") + "/failover")
REC = "xv:c:{c}:iam:key:AKIAEXAMPLE0001"


LIVE = []
atexit.register(lambda: [stop(p) for p in LIVE if p.poll() is None])


def pair():
    subprocess.run(["rm", "-rf", base])
    P, pc = start(pp, f"{base}/p", pw, fsync=fsync, server=server)
    R, rc = start(pr, f"{base}/r", pw, fsync=fsync, server=server, extra=[f"replicaof 127.0.0.1 {pp}"])
    LIVE.extend([P, R])
    for _ in range(100):
        if b"master_link_status:up" in rc.cmd("INFO", "replication"):
            break
        time.sleep(0.1)
    return P, pc, R, rc


def put(c, ver=None, status="Active"):
    conds = [] if ver is None else ["=" + ver, 3, "HGET", REC, "v"]
    a = ["DDB.CX", WIRE, 0 if ver is None else 1, *conds, 1, 6, "HSET", REC, "d", '{"status":"%s"}' % status, "v", "$VER"]
    return c.cmd(*a)[0].decode()


def lagged_failover(P, pc, R, rc, during):
    """SIGSTOP the replica (it applies nothing more), run `during` on the primary, kill -9 both,
    restart the replica from its own AOF as a primary. SIGCONT would let it drain the stream already
    in its socket buffer, which is not lag; restarting from its AOF is exactly what it had applied."""
    os.kill(R.pid, signal.SIGSTOP)
    out = during(pc)
    os.kill(P.pid, signal.SIGKILL)
    P.wait()
    os.kill(R.pid, signal.SIGKILL)
    R.wait()
    R2, rc2 = start(pr, f"{base}/r", pw, fsync=fsync, server=server)
    LIVE.append(R2)
    return out, R2, rc2


def synced(pc):
    pc.cmd("WAIT", 1, 2000)
    pc.cmd("WAITAOF", 0, 1, 2000)


print(f"== {fsync}, valkey {os.path.basename(os.path.dirname(os.path.dirname(server)))}")
# ---- 4b
P, pc, R, rc = pair()
v1 = put(pc)
synced(pc)
v2, R, rc = lagged_failover(P, pc, R, rc, lambda c: put(c, v1))      # acked on the old primary, lost
print(f"4b old primary: v1={v1} (replicated), stale client read v2={v2} (acked, never replicated)")
v2b = put(rc, v1)                                              # another client on the new primary
print(f"4b new primary: a writer CAS from v1 mints {v2b}; epoch {rc.cmd('GET', 'xvddb:epoch').decode()}")
same_seq = v2.split(".")[1] == v2b.split(".")[1]
print(f"4b same sequence part as the lost version: {same_seq} (without the epoch the versions would be equal: ABA)")
try:
    put(rc, v2, status="Inactive")
    print("4b FAIL stale CAS with v2 accepted")
    ok4b = False
except RespError as e:
    print(f"4b stale CAS with v2 rejected: {e}")
    ok4b = True
stop(R)

# ---- 4b, promotion path: REPLICAOF NO ONE on a live replica bumps the epoch (role-change event)
P, pc, R, rc = pair()
v1 = put(pc)
synced(pc)
e0 = rc.cmd("GET", "xvddb:epoch").decode()
rc.cmd("REPLICAOF", "NO", "ONE")
v3 = put(rc, v1)
print(f"4b promotion: epoch before {e0}, first write on the promoted replica mints {v3}")
stop(P); stop(R)

# ---- 4c without a barrier
P, pc, R, rc = pair()
put(pc)
synced(pc)
r, R, rc = lagged_failover(P, pc, R, rc, lambda c: c.cmd("DDB.CX", WIRE, 0, 1, 2, "DEL", REC))
back = rc.cmd("HGET", REC, "d")
print(f"4c async (catalog_sync none/waitaof): revoke acked {r}; after failover the key is {'BACK: ' + back.decode() if back else 'gone'}")
stop(R)

# ---- 4c with the replica barrier
P, pc, R, rc = pair()
put(pc)
synced(pc)
def revoke_with_barrier(c):
    t = time.time()
    r = c.pipe(["DDB.CX", WIRE, 0, 1, 2, "DEL", REC], ["WAIT", 1, 1000], ["WAITAOF", 1, 0, 1000])
    return r, time.time() - t
(r, dt), R, rc = lagged_failover(P, pc, R, rc, revoke_with_barrier)
back = rc.cmd("HGET", REC, "d")
print(f"4c replica barrier (catalog_sync replica): DDB.CX -> {r[0]}, WAIT 1 1000 -> {r[1]}, WAITAOF 1 0 1000 -> {r[2]} after {dt*1000:.0f} ms "
      f"(WAIT answered 0 < 1: Cat::run returns NotDurable, the revoke is reported failed, ExtendDB answers 503); "
      f"after failover the key is {'present (revoke was never acknowledged)' if back else 'gone'}")
stop(R)

# ---- cost with a healthy replica
P, pc, R, rc = pair()
def cost(name, extra, n):
    lat = []
    for i in range(n):
        t = time.perf_counter_ns()
        rr = pc.pipe(["DDB.CX", WIRE, 0, 1, 6, "HSET", f"{REC}{i}", "d", "{}", "v", "$VER"], *extra)
        assert not any(isinstance(x, RespError) for x in rr), rr
        for cmd, rep in zip(extra, rr[1:]):
            if cmd[0] == "WAITAOF":
                assert rep[0] >= 1 and rep[1] >= cmd[2], rr
            else:
                assert rep >= 1, rr
        lat.append((time.perf_counter_ns() - t) / 1000)
    print(f"cost {fsync:8} {name:16} n={n:4} p50={pct(lat, .5):10.1f}us p99={pct(lat, .99):10.1f}us")
cost("none", [], 1000)
cost("WAIT 1", [["WAIT", 1, 1000]], 1000)
cost("WAITAOF 1 0", [["WAITAOF", 1, 0, 2000]], 1000 if fsync == "always" else 20)
cost("WAITAOF 1 1", [["WAITAOF", 1, 1, 2000]], 20)
cost("WAIT1+WAITAOF10", [["WAIT", 1, 2000], ["WAITAOF", 1, 0, 2000]], 1000 if fsync == "always" else 20)
stop(P); stop(R)
sys.exit(0 if ok4b else 1)
