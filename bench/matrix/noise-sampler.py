#!/usr/bin/env python3
# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
"""noise-sampler.py <root-pid> <container-name-prefix> <out.jsonl> [interval]

Every interval (5 s) writes one JSON line: CPU cores used since the last
sample, split into
  mine    descendants of <root-pid>, and processes in a docker container whose
          name starts with <container-name-prefix>
  infra   dockerd, containerd*, docker-proxy (they carry our container traffic)
  kernel  kernel threads (children of kthreadd)
  foreign everything else (other users' and other sessions' work)
plus the top 5 foreign processes. Reads /proc only.
"""
import json, os, subprocess, sys, time

HZ = os.sysconf("SC_CLK_TCK")
root, prefix, out = int(sys.argv[1]), sys.argv[2], sys.argv[3]
interval = float(sys.argv[4]) if len(sys.argv) > 4 else 5.0
INFRA = {"dockerd", "containerd", "containerd-shim", "containerd-shim-runc-v2", "docker-proxy"}


def procs():
    d = {}
    for p in os.listdir("/proc"):
        if not p.isdigit():
            continue
        try:
            with open(f"/proc/{p}/stat") as f:
                s = f.read()
            comm = s[s.index("(") + 1:s.rindex(")")]
            rest = s[s.rindex(")") + 2:].split()
            ppid, ut, st = int(rest[1]), int(rest[11]), int(rest[12])
            uid = os.stat(f"/proc/{p}").st_uid
            d[int(p)] = (ppid, comm, ut + st, uid)
        except (OSError, ValueError, IndexError):
            pass
    return d


def my_container_ids():
    try:
        r = subprocess.run(["docker", "ps", "-q", "--no-trunc", "--filter", f"name=^{prefix}"],
                           capture_output=True, text=True, timeout=10)
        return [x for x in r.stdout.split() if x]
    except Exception:
        return []


def in_containers(pid, ids):
    if not ids:
        return False
    try:
        with open(f"/proc/{pid}/cgroup") as f:
            c = f.read()
        return any(i in c for i in ids)
    except OSError:
        return False


users = {}
def user(uid):
    if uid not in users:
        try:
            import pwd
            users[uid] = pwd.getpwuid(uid).pw_name
        except KeyError:
            users[uid] = str(uid)
    return users[uid]


prev, tprev = procs(), time.time()
ids, ids_t = my_container_ids(), time.time()
with open(out, "a", buffering=1) as fo:
    while True:
        time.sleep(interval)
        if not os.path.exists(f"/proc/{root}"):
            break
        if time.time() - ids_t > 30:
            ids, ids_t = my_container_ids(), time.time()
        cur, t = procs(), time.time()
        dt = t - tprev
        mine_set, stack = set(), [root]
        children = {}
        for p, v in cur.items():
            children.setdefault(v[0], []).append(p)
        while stack:
            p = stack.pop()
            mine_set.add(p)
            stack.extend(children.get(p, []))
        cls = {"mine": 0.0, "infra": 0.0, "kernel": 0.0, "foreign": 0.0}
        top = []
        for p, v in cur.items():
            d = v[2] - (prev[p][2] if p in prev and prev[p][1] == v[1] else 0)
            if d <= 0:
                continue
            cores = d / HZ / dt
            if p in mine_set or in_containers(p, ids):
                k = "mine"
            elif v[1] in INFRA:
                k = "infra"
            elif v[0] == 2 or p == 2:
                k = "kernel"
            else:
                k = "foreign"
                top.append((cores, p, user(v[3]), v[1]))
            cls[k] += cores
        top.sort(reverse=True)
        fo.write(json.dumps({"t": round(t, 1), **{k: round(v, 3) for k, v in cls.items()},
                             "top_foreign": [{"pid": p, "user": u, "comm": c, "cores": round(x, 3)} for x, p, u, c in top[:5]]}) + "\n")
        prev, tprev = cur, t
