#!/usr/bin/env python3
"""Counts what the daemon's table of programs holds.

Prints one line:

    table entries=N thread_level_keys=N keys_of_no_live_process=N

`thread_level_keys` counts entries whose key names a thread that is not its
process's leader, which is the shape the kernel program stores when execve is
called from a thread that is not the leader.  `keys_of_no_live_process` counts
entries whose thread-group id no longer has a /proc entry.

The key is one u64 written little-endian: the low four bytes are the thread id,
the high four the thread group id.
"""
import json
import os
import subprocess
import sys

dump = subprocess.run(
    ["bpftool", "--json", "map", "dump", "name", "execMap"],
    capture_output=True,
    text=True,
)
if dump.returncode != 0:
    print("bpftool failed:", dump.stderr.strip(), file=sys.stderr)
    sys.exit(1)


def to_bytes(field):
    if isinstance(field, str):
        return bytes.fromhex(field)
    return bytes(int(item, 16) if isinstance(item, str) else item for item in field)


entries = json.loads(dump.stdout)
thread_level = 0
gone = 0
for entry in entries:
    key = to_bytes(entry["key"])
    lo = int.from_bytes(key[0:4], "little")
    hi = int.from_bytes(key[4:8], "little")
    if lo != hi:
        thread_level += 1
    if not os.path.isdir("/proc/%d" % hi):
        gone += 1
print(
    "table entries=%d thread_level_keys=%d keys_of_no_live_process=%d"
    % (len(entries), thread_level, gone)
)
