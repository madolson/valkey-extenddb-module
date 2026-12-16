#!/usr/bin/env python3
"""Synthesis check: re-derive knees and bytes/item from raw matrix JSON, independent of summarize-matrix.py.
Knee here = highest offered rate among passing steps; also prints the lowest failing rate.
Usage: python3 -I tools/verify_matrix.py results/matrix/2026-11-20"""
import json, sys, os, glob
root = sys.argv[1]
print("backend|run|workload|reported_knee|derived_max_pass|min_fail|agree")
for setup in sorted(glob.glob(os.path.join(root, "*", "*", "setup.json"))):
    d = os.path.dirname(setup); be, run = d.split(os.sep)[-2:]
    s = json.load(open(setup)); sb = s.get("storage_bytes", {})
    if sb and s.get("kv", {}).get("items"):
        b = (sb["after_kv"] - sb["before"]) / s["kv"]["items"]
        print(f"{be}|{run}|bytes/kv-item|{s.get('storage_bytes_per_kv_item')}|{b:.1f}||{abs(b-(s.get('storage_bytes_per_kv_item') or 0))<1}")
    for f in sorted(glob.glob(os.path.join(d, "*.json"))):
        if os.path.basename(f) in ("setup.json", "meta.json", "branch.json", "window.json"): continue
        w = json.load(open(f))
        if "steps" not in w: continue
        p = [x["offered_rps"] for x in w["steps"] if x["pass"]]
        q = [x["offered_rps"] for x in w["steps"] if not x["pass"]]
        mp = max(p) if p else 0; mf = min(q) if q else None
        rk = w.get("knee_rps")
        print(f"{be}|{run}|{w['workload']}|{rk}{' (lb)' if w.get('knee_is_lower_bound') else ''}|{mp}|{mf}|{abs((rk or 0)-mp)<1e-6}")
