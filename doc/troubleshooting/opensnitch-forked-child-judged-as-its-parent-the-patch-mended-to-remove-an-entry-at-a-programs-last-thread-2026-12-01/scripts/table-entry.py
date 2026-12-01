#!/usr/bin/env python3
"""table-entry: the kernel program's table of programs, read for one process id.

usage: table-entry.py <present|absent|show> <process id>
       table-entry.py --reduce <dump.json> [<dump.json> ...]

The table's key is one u64 written little-endian.  The stock program stores
`bpf_get_current_pid_tgid()`, whose high half is the thread group's id and whose
low half is the running thread's id, so a program's leader is stored under
(id, id).  The patch stores the group id alone, which little-endian puts in the
low half, so its entry reads `group 0, thread <id>`.  A program that called
`execve` from a thread that is not its leader is stored under the group and that
thread, which is a third shape.

So this script reports every entry either half of whose key is the id given, and
not one key shape: which of the three shapes an arm holds is part of the reading.
Both halves are named, because a bare pair of numbers cannot say which is which.
A key that is the group id alone, as the patch writes it, has no high half: the
little-endian bytes of that one number put it in the low half.

    present key=(group 12269, thread 12269) entries=3
    present key=(group 12269, thread 12287) entries=3
    present key=(group 0, thread 13273) entries=3
    absent entries=2

`--reduce` reads saved `bpftool --json map dump name execMap` files and prints
one line per entry as
`<file> entries=N key=(group <high>, thread <low>) comm=<comm> filename=<filename>`.
The 9264-byte value is reduced to those two fields, because they are the ones a
reader of this measurement needs; `struct data_t` is in the upstream
`ebpf_prog/common.h` at the commit the arm was built from: `type` 0, `pid` 8,
`uid` 12, `ppid` 16, `ret_code` 20, `_pad` 24, `args_count` 26,
`args_partial` 27, `filename` 28 (4096 bytes), `args` 4124 (20 x 256 bytes),
`comm` 9244 (16 bytes).
"""
import json
import os
import subprocess
import sys

FILENAME_OFFSET = 28
FILENAME_LENGTH = 4096
COMM_OFFSET = 9244
COMM_LENGTH = 16


def to_bytes(field):
    """The entry's bytes, whatever shape this bpftool's JSON uses."""
    if isinstance(field, str):
        return bytes.fromhex(field)
    return bytes(int(item, 16) if isinstance(item, str) else item for item in field)


def dump_table():
    dump = subprocess.run(
        ["bpftool", "--json", "map", "dump", "name", "execMap"],
        capture_output=True,
        text=True,
    )
    if dump.returncode != 0:
        raise SystemExit("bpftool failed: %s" % dump.stderr.strip())
    return json.loads(dump.stdout)


def key_of(entry):
    """The key's two halves, as (group, thread): the u64's high half first."""
    key = to_bytes(entry["key"])
    return int.from_bytes(key[4:8], "little"), int.from_bytes(key[0:4], "little")


def key_text(key):
    return "key=(group %d, thread %d)" % key


def cut(raw, offset, length):
    text = raw[offset:offset + length]
    end = text.find(b"\x00")
    if end >= 0:
        text = text[:end]
    return text.decode("utf-8", "replace")


def reduce_dump(path):
    with open(path) as handle:
        entries = json.load(handle)
    print("# %s holds %d entries" % (os.path.basename(path), len(entries)))
    for entry in entries:
        high, low = key_of(entry)
        value = to_bytes(entry["value"])
        print(
            "%s entries=%d %s comm=%s filename=%s"
            % (
                os.path.basename(path),
                len(entries),
                key_text((high, low)),
                cut(value, COMM_OFFSET, COMM_LENGTH),
                cut(value, FILENAME_OFFSET, FILENAME_LENGTH),
            )
        )


def main() -> int:
    if len(sys.argv) >= 2 and sys.argv[1] == "--reduce":
        if len(sys.argv) < 3:
            print("usage: table-entry.py --reduce <dump.json> [...]", file=sys.stderr)
            return 2
        for path in sys.argv[2:]:
            reduce_dump(path)
        return 0
    if len(sys.argv) != 3:
        print("usage: table-entry.py <present|absent|show> <process id>", file=sys.stderr)
        return 2
    mode = sys.argv[1]
    pid = int(sys.argv[2])
    entries = dump_table()
    keys = [key for key in (key_of(entry) for entry in entries) if pid in key]
    if mode == "show":
        print("entries=%d %s" % (len(entries), " ".join(key_text(key) for key in keys)))
    elif keys:
        print(
            "present %s entries=%d"
            % (" ".join(key_text(key) for key in keys), len(entries))
        )
    else:
        print("absent entries=%d" % len(entries))
    if mode == "present":
        return 0 if keys else 1
    if mode == "absent":
        return 0 if not keys else 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
