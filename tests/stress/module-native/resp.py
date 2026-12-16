# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
"""Minimal RESP2 client (no redis-py in the venv) and a valkey-server launcher."""
import os, socket, subprocess, time

VALKEY = os.path.expanduser("~/ext-valkey/deps/valkey/src/valkey-server")
MODULE = os.path.join(os.path.dirname(__file__), "../../../target/release/libxv_ddb_module.so")


def enc(*a):
    out = [b"*%d\r\n" % len(a)]
    for x in a:
        x = x if isinstance(x, bytes) else str(x).encode()
        out.append(b"$%d\r\n%s\r\n" % (len(x), x))
    return b"".join(out)


class RespError(Exception):
    pass


class C:
    def __init__(s, port, password=None, timeout=30):
        s.s = socket.create_connection(("127.0.0.1", port), timeout=timeout)
        s.s.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
        s.f = s.s.makefile("rb")
        if password:
            s.cmd("AUTH", password)

    def rd(s):
        l = s.f.readline()
        if not l:
            raise ConnectionError("closed")
        t, r = l[:1], l[1:-2]
        if t == b"+":
            return r
        if t == b":":
            return int(r)
        if t == b"-":
            return RespError(r.decode())
        if t == b"$":
            n = int(r)
            if n < 0:
                return None
            return s.f.read(n + 2)[:-2]
        if t == b"*":
            n = int(r)
            return None if n < 0 else [s.rd() for _ in range(n)]
        raise Exception(l)

    def cmd(s, *a):
        s.s.sendall(enc(*a))
        r = s.rd()
        if isinstance(r, RespError):
            raise r
        return r

    def pipe(s, *cmds):
        s.s.sendall(b"".join(enc(*c) for c in cmds))
        return [s.rd() for _ in cmds]


def start(port, dirpath, password, fsync="everysec", server=VALKEY, extra=(), module_args=()):
    os.makedirs(dirpath, exist_ok=True)
    conf = os.path.join(dirpath, "valkey.conf")
    lines = ["bind 127.0.0.1 -::1", "protected-mode yes", f"port {port}", f"requirepass {password}", f"masterauth {password}",
             f"dir {dirpath}", "appendonly yes", f"appendfsync {fsync}", 'save ""', "maxmemory-policy noeviction",
             f"logfile {dirpath}/valkey.log", f"loadmodule {os.path.abspath(MODULE)} {' '.join(module_args)}".rstrip(), *extra]
    with open(conf, "w") as f:
        f.write("\n".join(lines) + "\n")
    os.chmod(conf, 0o600)
    p = subprocess.Popen([server, conf])
    with open(os.path.expanduser(os.environ.get("XV_STRESS_STATE", "~/ext-valkey/state/module-native") + "/pids.log"), "a") as f:
        f.write(f"{p.pid} valkey {port}\n")
    for _ in range(100):
        try:
            c = C(port, password)
            c.cmd("PING")
            return p, c
        except (OSError, RespError):
            time.sleep(0.1)
    raise RuntimeError(f"valkey on {port} did not start")


def stop(p):
    p.terminate()
    try:
        p.wait(10)
    except subprocess.TimeoutExpired:
        p.kill()


def pct(xs, q):
    xs = sorted(xs)
    return xs[min(len(xs) - 1, int(q * len(xs)))]
WIRE = 3  # crates/xv-ddb-module/src/cat.rs WIRE
