# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
"""Disk check: append 4 KB + fdatasync, N times, in the state dir's filesystem; prints p50/p99/max ms."""
import os, sys, tempfile, time
n = int(sys.argv[1]) if len(sys.argv) > 1 else 200
d = os.path.expanduser(sys.argv[2] if len(sys.argv) > 2 else "~/ext-valkey/state")
fd, path = tempfile.mkstemp(dir=d)
lat = []
try:
    for _ in range(n):
        t = time.perf_counter()
        os.write(fd, b"x" * 4096)
        os.fdatasync(fd)
        lat.append((time.perf_counter() - t) * 1000)
finally:
    os.close(fd); os.unlink(path)
lat.sort()
print(f"fdatasync of a 4 KB append, n={n}: p50 {lat[n // 2]:.2f} ms p99 {lat[int(n * 0.99)]:.2f} ms max {lat[-1]:.2f} ms ({time.strftime('%H:%M:%S')})")
