#!/usr/bin/env python3
"""Synthesis check: recount paritysuite results from raw parity.json (assertionResults), per backend,
and diff each against SQLite. Inputs are file paths (extract branch files with git show first).
Usage: python3 -I tools/verify_conformance.py sqlite=path postgres=path name=path ..."""
import json, sys, collections
def load(p):
    d = json.load(open(p)); r = {}
    for tr in d["testResults"]:
        f = tr["name"].split("/tests/")[-1]
        for a in tr["assertionResults"]:
            r[(f, a["fullName"])] = a["status"]
    return d, r
runs = dict(a.split("=", 1) for a in sys.argv[1:])
base = load(runs["sqlite"])[1]
print("backend|passed|failed|skipped|total|header_agrees|pass_pct|regress_vs_sqlite(fail/skip)|fixed_vs_sqlite|regress_by_area")
for name, p in runs.items():
    d, r = load(p); c = collections.Counter(r.values())
    pend = c.get("pending", 0) + c.get("skipped", 0) + c.get("todo", 0)
    agree = (c["passed"], c["failed"], pend) == (d["numPassedTests"], d["numFailedTests"], d["numPendingTests"] + d.get("numTodoTests", 0))
    reg = [(k, v) for k, v in r.items() if base.get(k) == "passed" and v != "passed"]
    fixed = sum(1 for k, v in r.items() if v == "passed" and base.get(k) not in (None, "passed"))
    areas = collections.Counter("/".join(k[0].split("/")[:2]).replace(".test.ts", "") for k, _ in reg)
    rf = sum(1 for _, v in reg if v == "failed")
    print(f"{name}|{c['passed']}|{c['failed']}|{pend}|{len(r)}|{agree}|{100*c['passed']/len(r):.1f}|{len(reg)} ({rf}/{len(reg)-rf})|{fixed}|"
          + ", ".join(f"{a} {n}" for a, n in areas.most_common(6)))
