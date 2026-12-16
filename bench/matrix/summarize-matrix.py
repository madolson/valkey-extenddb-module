#!/usr/bin/env python3
# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
"""summarize-matrix.py <matrix dir>  -> markdown tables on stdout.

Reads <dir>/<backend>/<label>/{*.json,setup.json,meta.json,window.json} and
<dir>/noise.jsonl. Sections: per-workload tables, noise per run, drift.
"""
import glob, json, os, sys

D = sys.argv[1]
WL = ["kv/putitem-1kb", "kv/getitem-1kb", "kv/updateitem-1kb", "kv/mixed-rw", "cond/put-contention",
      "query/pk-range", "scan/full", "gsi/query", "txn/twi-hotset"]
ORDER = ["postgres", "sqlite", "json", "pathhash", "search", "rust-module", "hash-functions", "wasm"]


def load(p):
    try:
        with open(p) as f:
            return json.load(f)
    except (OSError, ValueError):
        return None


runs = []
for w in sorted(glob.glob(f"{D}/*/*/window.json")):
    d = os.path.dirname(w)
    b, label = d.split("/")[-2], d.split("/")[-1]
    runs.append((b, label, d))
runs.sort(key=lambda r: (ORDER.index(r[0]) if r[0] in ORDER else 99, r[1]))


def fmt(x, n=2):
    if x is None:
        return "-"
    if isinstance(x, float):
        r = f"{x:.{n}f}"
        return r.rstrip("0").rstrip(".") if "." in r else r
    return str(x)


def knee(j):
    if not j or j.get("knee_rps") is None:
        return "none"
    k = fmt(j["knee_rps"], 1)
    if j.get("knee_is_lower_bound"):
        return f">= {k}"
    ub = j.get("knee_upper_bound_rps")
    return f"{k} (< {fmt(ub, 1)})" if ub else k


def dur(meta):
    if not meta:
        return "-"
    a = meta.get("durability") or {}
    for k in ("appendfsync", "valkey_appendfsync"):
        if k in a:
            return f"AOF {a[k]}"
    if "postgres_synchronous_commit" in a:
        return f"sync_commit={a['postgres_synchronous_commit']}"
    if "sqlite_synchronous" in a or "synchronous" in a:
        return f"WAL sync={a.get('sqlite_synchronous', a.get('synchronous'))}"
    return json.dumps(a)[:60]


def errs(step):
    e = step.get("errors") or {}
    return ",".join(f"{k}={v}" for k, v in sorted(e.items())) or "0"


out = []
P = out.append
for w in WL:
    rows = []
    for b, label, d in runs:
        j = load(f"{d}/{w.replace('/', '-')}.json")
        if j is None:
            continue
        meta, setup = load(f"{d}/meta.json"), load(f"{d}/setup.json") or {}
        fixed = [s for s in j.get("steps", []) if s.get("phase") == "fixed"]
        kn = [s for s in j.get("steps", []) if s.get("phase") == "knee"]
        lat = " / ".join(f"{fmt(s.get('p50_ms'))}, {fmt(s.get('p99_ms'))}, {fmt(s.get('p999_ms'))}" +
                         ("" if s.get("pass") else " FAIL") for s in fixed)
        mid = fixed[1] if len(fixed) > 1 else (fixed[0] if fixed else {})
        e = "; ".join(f"{fmt(s.get('offered_rps'),0)}: {errs(s)}" for s in fixed + kn if errs(s) != "0") or "0"
        knee_steps = ", ".join(f"{fmt(s.get('offered_rps'),1)} {'pass' if s.get('pass') else 'fail'}" for s in kn)
        bpi = setup.get("storage_bytes_per_kv_item")
        rows.append(f"| {b} | {label} | {knee(j)} | {knee_steps or '-'} | {lat or '-'} | {e} | "
                    f"{fmt(mid.get('cpu_secs_per_1k_ops'))} | {fmt(bpi, 0) if bpi else '-'} | {dur(meta)} |")
    if not rows:
        continue
    j0 = None
    for b, label, d in runs:
        j0 = j0 or load(f"{d}/{w.replace('/', '-')}.json")
    fr = ""
    P(f"### {w}\n")
    P("| Backend | Run | Knee (ops/s) | Knee steps | p50, p99, p999 ms at 25% / 50% / 75% of PG knee | Errors by class (rate: errors) | CPU s / 1k ops at 50% | Bytes / kv item | Durability |")
    P("|---|---|---|---|---|---|---|---|---|")
    out.extend(rows)
    P("")

# Noise per run.
samples = []
if os.path.exists(f"{D}/noise.jsonl"):
    with open(f"{D}/noise.jsonl") as f:
        samples = [json.loads(l) for l in f if l.strip()]
P("### Noise per run\n")
P("Foreign = CPU of processes that are not this stage's (other users and sessions), cores, 5 s samples. "
  "Flag: a 30 s window (6 samples) averaging over 2 foreign cores.\n")
P("| Backend | Run | Start UTC | Wall s | rc | Mean foreign | Max 30 s foreign | Mean mine | Flag | Top foreign process in worst window |")
P("|---|---|---|---|---|---|---|---|---|---|")
for b, label, d in runs:
    win = load(f"{d}/window.json")
    s = [x for x in samples if win["start"] <= x["t"] <= win["end"]]
    if not s:
        P(f"| {b} | {label} | - | - | {win['rc']} | - | - | - | - | - |")
        continue
    fo = [x["foreign"] for x in s]
    best, bi = -1, 0
    for i in range(0, max(1, len(s) - 5)):
        m = sum(fo[i:i + 6]) / len(fo[i:i + 6])
        if m > best:
            best, bi = m, i
    tops = {}
    for x in s[bi:bi + 6]:
        for t in x["top_foreign"]:
            k = f"{t['user']}:{t['comm']}"
            tops[k] = tops.get(k, 0) + t["cores"] / 6
    top = max(tops.items(), key=lambda kv: kv[1]) if tops else ("-", 0)
    import time
    P(f"| {b} | {label} | {time.strftime('%H:%M:%S', time.gmtime(win['start']))} | {win['end'] - win['start']} | {win['rc']} | "
      f"{sum(fo) / len(fo):.2f} | {best:.2f} | {sum(x['mine'] for x in s) / len(s):.2f} | {'RERUN' if best > 2 else 'ok'} | {top[0]} {top[1]:.2f} |")
P("")
print("\n".join(out))
