# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
"""Criterion 4a: what a durable catalog write costs, and whether WAITAOF is a barrier.

A catalog-shaped write (create access key: record, user's key index, access key id index; one
DDB.CX, 3 ops + the module's version INCR) runs alone and with `WAITAOF 1 0 2000` pipelined in
the same round trip (what extenddb-storage-valkey's Cat::run sends). perf counts fdatasync calls of
the server during each phase: a barrier that acknowledged N writes with far fewer than N/1s-worth
of fsyncs under everysec acknowledged unsynced data.

usage: catalog_barrier.py <label> <valkey-server> <everysec|always> <port>
"""
import os, secrets, subprocess, sys, time
sys.path.insert(0, os.path.dirname(__file__))
from resp import C, start, stop, pct, WIRE

label, server, fsync, port = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4])
pw = secrets.token_hex(16)
d = os.path.expanduser(os.environ.get("XV_STRESS_STATE", "~/ext-valkey/state/module-native")) + (f"/barrier-{label}-{fsync}")
subprocess.run(["rm", "-rf", d])
p, c = start(port, d, pw, fsync=fsync, server=server)


def cx(i):
    k = f"xv:c:{{c}}:iam:key:AKIA{i:012d}"
    return ["DDB.CX", WIRE, 1, "0", 2, "EXISTS", k, 3,
            6, "HSET", k, "d", '{"user":"alice","secret_enc":"' + "x" * 120 + '","status":"Active"}', "v", "$VER",
            4, "ZADD", "xv:c:{c}:iam:userkeys:alice", 0, f"AKIA{i:012d}",
            4, "HSET", "xv:c:{c}:iam:akid", f"AKIA{i:012d}", "alice"]


def phase(name, n, off, barrier):
    perf = subprocess.Popen(["sudo", "-n", "perf", "stat", "-x,", "-e", "syscalls:sys_enter_fdatasync,syscalls:sys_enter_fsync",
                             "-p", str(p.pid)], stderr=subprocess.PIPE, text=True)
    time.sleep(0.3)
    lat, acks = [], []
    t0 = time.time()
    for i in range(n):
        t = time.perf_counter_ns()
        if barrier:
            r = c.pipe(cx(off + i), ["WAITAOF", 1, 0, 2000])
            assert not isinstance(r[0], Exception), r
            acks.append(r[1][0])
        else:
            r = c.cmd(*cx(off + i))
        lat.append((time.perf_counter_ns() - t) / 1000)
    wall = time.time() - t0
    time.sleep(0.2)
    kids = subprocess.run(["pgrep", "-P", str(perf.pid)], capture_output=True, text=True).stdout.split()
    subprocess.run(["sudo", "-n", "kill", "-INT", *kids])
    _, err = perf.communicate()
    counts = {l.split(",")[2].split(":")[-1]: l.split(",")[0] for l in err.strip().splitlines() if "syscalls" in l}
    ok = sum(1 for a in acks if a >= 1)
    print(f"{label:9} {fsync:8} {name:12} n={n:5} p50={pct(lat, .5):9.1f}us p99={pct(lat, .99):9.1f}us max={max(lat):9.1f}us "
          f"wall={wall:6.2f}s acked_numlocal>=1={ok if barrier else '-'} fdatasync={counts.get('sys_enter_fdatasync')} "
          f"fsync={counts.get('sys_enter_fsync')}", flush=True)


phase("cx", 2000, 0, False)
phase("cx+waitaof", 300 if fsync == "everysec" else 1000, 100000, True)
stop(p)
