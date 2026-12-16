# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
"""Per workload: the lowest failing step's offered rate, driver cores busy (of available), server CPU
cores (cpu_secs / measure_secs) and fail reasons. usage: bench-bounds.py <run dir>..."""
import glob, json, sys
for d in sys.argv[1:]:
    print(f"## {d}")
    for f in sorted(glob.glob(f"{d}/*-*.json")):
        try:
            j = json.load(open(f))
        except Exception:
            continue
        steps = [s for s in j.get("steps", []) if isinstance(s, dict)]
        fails = sorted([s for s in steps if not s.get("pass")], key=lambda s: s.get("offered_rps", 0))
        if not fails:
            print(f"  {f.split('/')[-1][:-5]:22} no failing step"); continue
        s = fails[0]; drv = s.get("driver", {})
        srv = s.get("cpu_secs", 0) / max(s.get("measure_secs", 1), 1)
        print(f"  {f.split('/')[-1][:-5]:22} fails at {s.get('offered_rps')}: driver {drv.get('cores_busy', 0):.1f}/{drv.get('cores_available', 0):.0f} cores, "
              f"send lag p50 {drv.get('send_lag_ms', {}).get('p50')} ms, server {srv:.1f} cores, p99 {s.get('p99_ms')} ms, reasons {s.get('fail_reasons')}")
