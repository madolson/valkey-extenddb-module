#!/usr/bin/env python3
# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
"""summarize-followup.py <followup dir> <reference matrix dir>  -> markdown on stdout.

Like summarize-matrix.py, plus: a reference column from the first matrix's
PostgreSQL run (and the first matrix's knee for backends it also ran), and a
bound attribution for every knee: which side failed first (driver or server)
and, on the server, which process was busy. Rules are in bench/README.md
("Driver saturation").
"""
import glob, json, os, sys, time

D, REF = sys.argv[1], sys.argv[2]
WL = ["kv/putitem-1kb", "kv/getitem-1kb", "kv/updateitem-1kb", "kv/mixed-rw", "cond/put-contention",
      "query/pk-range", "scan/full", "gsi/query", "txn/twi-hotset"]
ORDER = ["hash-functions", "hash-functions-eval", "pathhash", "pathhash-range", "rust-module"]
SERVER_CORES = 8  # XV_SERVER_CPUS=0-7
SRC_NAMES = ["extenddb", "valkey"]  # order of --cpu-source in run.sh: ExtendDB pid, then backend_cpu_sources


def load(p):
    try:
        with open(p) as f:
            return json.load(f)
    except (OSError, ValueError):
        return None


def fmt(x, n=2):
    if x is None:
        return "-"
    if isinstance(x, float):
        r = f"{x:.{n}f}"
        return r.rstrip("0").rstrip(".") if "." in r else r
    return str(x)


def wfile(d, w):
    return load(f"{d}/{w.replace('/', '-')}.json")


runs = []
for w in sorted(glob.glob(f"{D}/*/*/window.json")):
    d = os.path.dirname(w)
    runs.append((d.split("/")[-2], d.split("/")[-1], d))
runs.sort(key=lambda r: (ORDER.index(r[0]) if r[0] in ORDER else 99, {"everysec": 0, "always": 1}.get(r[1], 2), r[1]))


def knee(j):
    if not j or j.get("knee_rps") is None:
        return "none"
    k = fmt(j["knee_rps"], 1)
    if j.get("knee_is_lower_bound"):
        return f">= {k}"
    ub = j.get("knee_upper_bound_rps")
    return f"{k} (< {fmt(ub, 1)})" if ub else k


def bound(j):
    """Attribute the knee: look at the lowest failing step, or the highest step if none failed."""
    if not j or not j.get("steps"):
        return "-", None
    steps = j["steps"]
    fails = [s for s in steps if not s.get("pass")]
    s = min(fails, key=lambda s: s["offered_rps"]) if fails else max(steps, key=lambda s: s["offered_rps"])
    dr = s.get("driver") or {}
    util = dr.get("utilization") or 0
    lag = (dr.get("send_lag_ms") or {}).get("p99") or 0
    src = {}
    for i, x in enumerate(dr.get("server_cpu_by_source") or []):
        src[SRC_NAMES[i] if i < len(SRC_NAMES) else x["source"]] = x.get("cores_busy") or 0
    tot = sum(src.values())
    svc99 = (dr.get("service_ms") or {}).get("p99") or 0
    # Send lag counts only when it is material next to the request's own time
    # (scan/full ops take ~1 s, so 5 ms of lag there is not saturation).
    if util > 0.8 or (lag > 5 and lag > 0.1 * svc99):
        tag = "driver"
    elif not fails:
        tag = "not reached"
    elif src.get("valkey", 0) >= 0.9:
        tag = "valkey thread"
    elif tot >= 0.85 * SERVER_CORES:
        tag = "server CPU"
    else:
        tag = "server latency"
    return tag, {"rate": s["offered_rps"], "util": util, "lag": lag, "src": src, "tot": tot,
                 "svc99": (dr.get("service_ms") or {}).get("p99"), "peak": dr.get("peak_inflight"),
                 "reasons": s.get("fail_reasons") or []}


def dur(meta):
    a = (meta or {}).get("durability") or {}
    for k in ("appendfsync", "valkey_appendfsync"):
        if k in a:
            return f"AOF {a[k]}"
    if "postgres_synchronous_commit" in a:
        return f"sync_commit={a['postgres_synchronous_commit']}"
    return "-"


def errs(step):
    e = step.get("errors") or {}
    return ",".join(f"{k}={v}" for k, v in sorted(e.items())) or "0"


PG = f"{REF}/postgres/default"
out = []
P = out.append

# ---- knee overview ----
names = [b for b in ORDER if any(r[0] == b for r in runs)]
for label, title in (("everysec", "AOF everysec"), ("always", "AOF always")):
    rows = []
    for w in WL:
        cells = []
        for b in names:
            d = f"{D}/{b}/{label}"
            j = wfile(d, w)
            if j is None:
                cells.append("not run")
                continue
            tag, _ = bound(j)
            cells.append(f"{knee(j)} {tag}")
        if all(c == "not run" for c in cells):
            continue
        pg = wfile(PG, w)
        firsts = []
        for b in ("hash-functions", "pathhash", "rust-module"):
            j = wfile(f"{REF}/{b}/{label}", w)
            firsts.append(knee(j) if j else "-")
        rows.append(f"| {w} | {knee(pg) if label == 'everysec' else '-'} | " + " | ".join(cells) + " | " + " | ".join(firsts) + " |")
    if rows:
        P(f"### Knees, {title}\n")
        P("| Workload | PG (first matrix) | " + " | ".join(names) + " | first matrix: hash-functions | pathhash | rust-module |")
        P("|---|---|" + "---|" * (len(names) + 3))
        out.extend(rows)
        P("")

# ---- per-workload tables ----
for w in WL:
    rows = []
    pg = wfile(PG, w)
    cand = [("postgres (first matrix)", "default", PG)] + [r for r in runs]
    for b, label, d in cand:
        j = wfile(d, w)
        if j is None:
            continue
        meta, setup = load(f"{d}/meta.json"), load(f"{d}/setup.json") or {}
        fixed = [s for s in j.get("steps", []) if s.get("phase") == "fixed"]
        kn = [s for s in j.get("steps", []) if s.get("phase") == "knee"]
        lat = " / ".join(f"{fmt(s.get('p50_ms'))}, {fmt(s.get('p99_ms'))}, {fmt(s.get('p999_ms'))}" +
                         ("" if s.get("pass") else " FAIL") for s in fixed)
        mid = fixed[1] if len(fixed) > 1 else (fixed[0] if fixed else {})
        e = "; ".join(f"{fmt(s.get('offered_rps'), 0)}: {errs(s)}" for s in fixed + kn if errs(s) != "0") or "0"
        ks = ", ".join(f"{fmt(s.get('offered_rps'), 1)} {'pass' if s.get('pass') else 'fail'}" for s in kn)
        tag, bd = bound(j)
        if bd and any("driver" in s for s in fixed + kn):
            bnd = (f"{tag}: at {fmt(bd['rate'], 1)}/s driver {bd['util'] * 100:.0f}%, lag p99 {fmt(bd['lag'])} ms, "
                   f"service p99 {fmt(bd['svc99'])} ms, ExtendDB {fmt(bd['src'].get('extenddb'))} / Valkey {fmt(bd['src'].get('valkey'))} cores")
        else:
            bnd = "not recorded (first-matrix driver)"
        bpi = setup.get("storage_bytes_per_kv_item")
        rows.append(f"| {b} | {label} | {knee(j)} | {ks or '-'} | {lat or '-'} | {e} | "
                    f"{fmt(mid.get('cpu_secs_per_1k_ops'))} | {fmt(bpi, 0) if bpi else '-'} | {dur(meta)} | {bnd} |")
    if len(rows) <= 1:
        continue
    P(f"### {w}\n")
    P("| Backend | Run | Knee (ops/s) | Knee steps | p50, p99, p999 ms at 25% / 50% / 75% of PG knee | Errors by class (rate: errors) "
      "| CPU s / 1k ops at 50% | Bytes / kv item | Durability | Bound (lowest failing step, or highest step) |")
    P("|---|---|---|---|---|---|---|---|---|---|")
    out.extend(rows)
    P("")

# ---- noise ----
samples = []
if os.path.exists(f"{D}/noise.jsonl"):
    with open(f"{D}/noise.jsonl") as f:
        samples = [json.loads(l) for l in f if l.strip()]
P("### Noise per run\n")
P("Foreign = CPU of processes that are not this stage's, cores, 5 s samples. Flag: a 30 s window (6 samples) averaging over 2 foreign cores.\n")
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
    P(f"| {b} | {label} | {time.strftime('%H:%M:%S', time.gmtime(win['start']))} | {win['end'] - win['start']} | {win['rc']} | "
      f"{sum(fo) / len(fo):.2f} | {best:.2f} | {sum(x['mine'] for x in s) / len(s):.2f} | {'RERUN' if best > 2 else 'ok'} | {top[0]} {top[1]:.2f} |")
P("")
print("\n".join(out))
