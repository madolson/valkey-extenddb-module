# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
"""digest.py <port> <password>: one line per key, `<key hex> <sha1 of DUMP>`,
sorted (binary-safe: keys hold encoded partition keys with NUL bytes)."""
import hashlib, socket, sys

def cmd(s, f, *args):
    out = b"*%d\r\n" % len(args)
    for a in args:
        a = a if isinstance(a, bytes) else str(a).encode()
        out += b"$%d\r\n%s\r\n" % (len(a), a)
    s.sendall(out)
    return read(f)

def read(f):
    line = f.readline()
    t, rest = line[:1], line[1:-2]
    if t in (b"+", b":"):
        return rest
    if t == b"-":
        raise RuntimeError(rest.decode())
    if t == b"$":
        n = int(rest)
        if n < 0:
            return None
        data = f.read(n + 2)
        return data[:-2]
    if t == b"*":
        return [read(f) for _ in range(int(rest))]
    raise RuntimeError(f"reply {line!r}")

s = socket.create_connection(("127.0.0.1", int(sys.argv[1])))
f = s.makefile("rb")
cmd(s, f, "AUTH", sys.argv[2])
keys, cur = [], b"0"
while True:
    cur, ks = cmd(s, f, "SCAN", cur, "COUNT", 1000)
    keys += ks
    if cur == b"0":
        break
for k in sorted(set(keys)):
    d = cmd(s, f, "DUMP", k)
    print(k.hex(), hashlib.sha1(d or b"").hexdigest()[:16])
