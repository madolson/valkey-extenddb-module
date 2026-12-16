# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
"""Knee table of a run-all.sh output dir: per workload and run (<backend>/<label>), the knee
(">=" when every step passed, "(< x)" the lowest failing step), and for the lowest failing step
the driver and server cores busy and the first fail reason. usage: r4-matrix-table.py <dir> <label> [backend...]"""
import glob, json, os, sys
d, label = sys.argv[1], sys.argv[2]
backs = sys.argv[3:] or sorted(os.listdir(d))
W = ["kv/putitem-1kb", "kv/getitem-1kb", "kv/updateitem-1kb", "kv/mixed-rw", "cond/put-contention", "query/pk-range", "scan/full", "gsi/query", "txn/twi-hotset"]
def cell(f):
    j = json.load(open(f))
    k = j.get("knee_rps")
    fails = [s for s in j["steps"] if not s["pass"] and (k is None or s["offered_rps"] > k)]
    lo = min(fails, key=lambda s: s["offered_rps"]) if fails else None
    fmt = lambda x: f"{x:g}" if x is not None else "none"
    if k is None:
        txt = "none"
    elif j.get("knee_is_lower_bound") or not lo:
        txt = f">= {fmt(k)}"
    else:
        txt = f"{fmt(k)} (< {fmt(lo['offered_rps'])})"
    why = ""
    if lo:
        dr = lo.get("driver", {})
        srv = sum(x.get("cores_busy", 0) for x in dr.get("server_cpu_by_source", []))
        why = f"drv {dr.get('cores_busy', 0):.1f}/{dr.get('cores_available', 0):.0f}, srv {srv:.1f}; {(lo.get('fail_reasons') or [''])[0]}"
    return txt, why
rows = []
print(f"| Workload | " + " | ".join(backs) + " |")
print("|---|" + "---|" * len(backs))
detail = []
for w in W:
    out = []
    for b in backs:
        f = os.path.join(d, b, label, w.replace("/", "-") + ".json")
        if os.path.exists(f):
            t, why = cell(f); out.append(t)
            if why: detail.append(f"{w} {b}: {why}")
        else:
            out.append("-")
    print(f"| {w} | " + " | ".join(out) + " |")
print()
for x in detail:
    print(f"- {x}")
