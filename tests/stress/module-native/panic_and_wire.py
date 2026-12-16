# Copyright 2026 valkey-extenddb-storage contributors
# SPDX-License-Identifier: Apache-2.0
"""Criterion 6: an injected panic in a module command is an error reply, not a server abort;
the wire handshake refuses versions outside the module's range."""
import os, secrets, sys
sys.path.insert(0, os.path.dirname(__file__))
from resp import start, stop

pw = secrets.token_hex(16)
d = os.path.expanduser("~/ext-valkey/state/module-native/panic")
for args in ((), ("debug-panic", "yes")):
    p, c = start(21005, d, pw, fsync="everysec", module_args=args)
    pid = c.cmd("INFO", "server").decode().split("process_id:")[1].split("\r")[0]
    for _ in range(3):
        print(f"module args {list(args)}: DDB.DEBUGPANIC -> {c.pipe(['DDB.DEBUGPANIC'])[0]}")
    print(f"  then PING -> {c.cmd('PING').decode()}, same process_id {pid} -> "
          f"{c.cmd('INFO', 'server').decode().split('process_id:')[1].split(chr(13))[0] == pid}")
    for w in (2, 3, 4):
        print(f"  DDB.HELLO {w} -> {c.pipe(['DDB.HELLO', w])[0]}")
    stop(p)
