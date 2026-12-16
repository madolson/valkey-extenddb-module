#!/usr/bin/env python3
# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
"""parity-diff.py <baseline parity.json> <option parity.json> [-v]: tests that fail
or skip in the option but not the baseline, grouped by file."""
import collections, json, sys
def load(p):
    out = {}
    for f in json.load(open(p))["testResults"]:
        for a in f["assertionResults"]:
            out[f["name"].split("tests/")[-1] + "::" + a["fullName"]] = (a["status"], (a.get("failureMessages") or [""])[0])
    return out
a, b = load(sys.argv[1]), load(sys.argv[2])
for label, st in (("newly failing", "failed"), ("newly skipped", "skipped")):
    new = [k for k in b if b[k][0] in (st, "pending" if st == "skipped" else st) and a.get(k, ("",))[0] != b[k][0]]
    print(f"## {label}: {len(new)}")
    for f, n in collections.Counter(k.split("::")[0] for k in new).most_common():
        print(f"{n:4d}  {f}")
    if "-v" in sys.argv and st == "failed":
        for k in new:
            print("  -", k, "|", b[k][1][:200].replace("\n", " "))
fixed = [k for k in b if b[k][0] == "passed" and a.get(k, ("",))[0] == "failed"]
print(f"## passing here, failing in baseline: {len(fixed)}")
