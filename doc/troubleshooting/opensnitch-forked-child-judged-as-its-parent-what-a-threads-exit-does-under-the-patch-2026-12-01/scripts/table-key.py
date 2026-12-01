#!/usr/bin/env python3
"""Reads the daemon's table of programs for one process id.

usage: table-key.py <present|absent|show> <process id>

The key is one u64 written little-endian.  The kernel program as upstream
writes it stores `bpf_get_current_pid_tgid()`, which is the thread group's id in
the high half and the running thread's id in the low half, so a process's leader
is stored under (id, id).  The record's patch stores the process id alone, so
the entry is (id, 0).

A short line says what the table holds for that id under either shape:

    entries=N key=(id,id) key=(id,0)
    present (id,id) entries=N
    absent entries=N
    ...

The whole dump is written to <present|absent|show>.<id>.json beside this script
only with `show`; the other two modes keep no copy.
"""
import json
import os
import subprocess
import sys


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: table-key.py <present|absent|show> <process id>", file=sys.stderr)
        return 2
    mode = sys.argv[1]
    pid = int(sys.argv[2])
    here = os.path.dirname(os.path.abspath(__file__))
    dump = subprocess.run(
        ["bpftool", "--json", "map", "dump", "name", "execMap"],
        capture_output=True,
        text=True,
    )
    if dump.returncode != 0:
        print("bpftool failed: %s" % dump.stderr.strip(), file=sys.stderr)
        return 2
    entries = json.loads(dump.stdout)

    def to_bytes(field):
        if isinstance(field, str):
            return bytes.fromhex(field)
        return bytes(int(item, 16) if isinstance(item, str) else item for item in field)

    leader = None
    alone = None
    for entry in entries:
        key = to_bytes(entry["key"])
        lo = int.from_bytes(key[0:4], "little")
        hi = int.from_bytes(key[4:8], "little")
        if lo == pid and hi == pid:
            leader = (lo, hi)
        if lo == pid and hi == 0:
            alone = (lo, hi)

    if mode == "show":
        with open(os.path.join(here, "show.%d.json" % pid), "w") as out:
            out.write(dump.stdout)
        print(
            "entries=%d key=(%d,%d) key=(%d,0)"
            % (len(entries), pid, pid, pid)
        )
        return 0

    present = []
    if leader is not None:
        present.append("(%d,%d)" % leader)
    if alone is not None:
        present.append("(%d,0)" % alone[0])
    if mode == "present":
        if not present:
            print("absent entries=%d" % len(entries))
            return 1
        print("present %s entries=%d" % (" ".join(present), len(entries)))
        return 0
    if mode == "absent":
        if present:
            print("present %s entries=%d" % (" ".join(present), len(entries)))
            return 1
        print("absent entries=%d" % len(entries))
        return 0
    print("table-key: no such mode %s" % mode, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main())
