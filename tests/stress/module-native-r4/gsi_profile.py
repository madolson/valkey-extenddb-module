# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
"""Profile gsi/query (UpdateItem, then Query the GSI for the new and the old value) at fixed
rates: xvbench p50/p99, and from Valkey per op: commands by name, event-loop cycles, time in
the AOF write+fsync per cycle (INFO debug eventloop_duration_aof_sum), AOF bytes.
Run under tests/stress/module-native/up.sh. argv: rates (default 100 200 300 400 500)."""
import json, os, subprocess, sys, tempfile
sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "module-native"))
from resp import C

v = C(int(os.environ["XV_STORE_PORT"]), os.environ["XV_STORE_PASSWORD"])
drv = os.environ.get("XV_DRIVER") or os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../bench/driver/target/release/xvbench")
cpus = os.environ.get("XV_LOADGEN_CPUS", "24-31")
secs = int(os.environ.get("XV_PROFILE_SECS", "20"))
conn = ["--endpoint", os.environ["XV_ENDPOINT"], "--ca-bundle", os.environ["XV_CA"], "--region", os.environ["XV_REGION"]]
ds = ["--gsi-items", "10000"]


def info(sec):
    out = {}
    for line in v.cmd("INFO", sec).decode().splitlines():
        if ":" in line and not line.startswith("#"):
            k, _, val = line.partition(":")
            out[k] = val.strip()
    return out


def snap():
    cs = {k[len("cmdstat_"):]: int(val.split("calls=")[1].split(",")[0]) for k, val in info("commandstats").items() if k.startswith("cmdstat_")}
    s, d, p = info("stats"), info("debug"), info("persistence")
    return cs, int(s["eventloop_cycles"]), int(d["eventloop_duration_aof_sum"]), int(s["eventloop_duration_sum"]), int(p["aof_current_size"])


subprocess.run(["taskset", "-c", cpus, drv, "setup", *conn, "--group", "gsi", *ds], check=True, stdout=subprocess.DEVNULL)
print(f"appendfsync {v.cmd('CONFIG', 'GET', 'appendfsync')[1].decode()}; {secs} s per rate")
print("rate | errors | p50 / p99 ms | first Query lag p50 | cmds per op | cycles per op | AOF write+fsync per cycle | event loop per cycle | AOF bytes per op")
if os.environ.get("XV_PROFILE_MONITOR"):
    # One op's Valkey commands, from MONITOR on a side connection.
    import socket, threading
    mon = C(int(os.environ["XV_STORE_PORT"]), os.environ["XV_STORE_PASSWORD"])
    mon.s.sendall(b"*1\r\n$7\r\nMONITOR\r\n")
    lines, done = [], threading.Event()
    def rd():
        mon.s.settimeout(0.2)
        while not done.is_set():
            try:
                lines.append(mon.s.recv(65536))
            except Exception:
                pass
    t = threading.Thread(target=rd); t.start()
    subprocess.run(["taskset", "-c", cpus, drv, "sweep", *conn, "--workload", "gsi/query", *ds, "--fixed-rates", "1", "--fixed-secs", "1",
                    "--knee-max-steps", "0", "--warmup-secs", "0", "--out", "/dev/null"], stdout=subprocess.DEVNULL)
    done.set()
    t.join()
    print("## MONITOR during one second at 1 op/s")
    for l in b"".join(lines).decode(errors="replace").splitlines():
        print(l[:220])
for rate in (sys.argv[1:] or ["100", "200", "300", "400", "500"]):
    out = os.path.join(os.environ.get("XV_PROFILE_OUT") or tempfile.mkdtemp(), f"gsi-query-{rate}.json")
    a = snap()
    subprocess.run(["taskset", "-c", cpus, drv, "sweep", *conn, "--workload", "gsi/query", *ds, "--fixed-rates", rate, "--fixed-secs", str(secs),
                    "--knee-max-steps", "0", "--warmup-secs", "2", "--out", out], stdout=subprocess.DEVNULL)
    b = snap()
    j = json.load(open(out))
    st = j["steps"][0]
    ops = max(st["completed"], 1) * (secs + 2) / secs  # warmup ops hit Valkey too
    cmds = {k: round((b[0].get(k, 0) - a[0].get(k, 0)) / ops, 2) for k in b[0] if b[0].get(k, 0) - a[0].get(k, 0) > 0}
    cyc = b[1] - a[1]
    print(f"{rate} | {st['errors']} | {st['p50_ms']:.2f} / {st['p99_ms']:.2f} | {st['extra']['visibility_lag_ms']['p50']} | {cmds} | {cyc / ops:.2f} | {(b[2] - a[2]) / max(cyc, 1):.0f} us | {(b[3] - a[3]) / max(cyc, 1):.0f} us | {(b[4] - a[4]) / ops:.0f}")
