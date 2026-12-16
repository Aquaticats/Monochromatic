#!/usr/bin/env python3
"""Reads one arm's daemon log and reports, per try of the probe, which path the
daemon stored for the exec that became the child, and what it judged the
child's connection as.

The daemon prints, for every exec event it turns into a process:

    [eBPF exec event] type: 1, ppid: N, pid: N, uid: N, <stored path> -> [<args>]

and for every verdict:

    ✔ <path> -> <srcport>:<srcip> => <dst>:<dstport>, mark: N (<rule>)

Usage: analyse-arm.py <plain-log>
"""
import re
import sys

exec_re = re.compile(
    r"\[eBPF exec event\] type: \d+, ppid: \d+, pid: (\d+), uid: \d+, (.*) -> \[(.*)\]"
)
verdict_re = re.compile(r"[✔✘] (.*) -> (\d+):.*\((.*)\)")

path = sys.argv[1]
stored = []  # (lineno, pid, stored_path, args)
verdicts = []  # (lineno, path, srcport, rule)
with open(path, errors="replace") as handle:
    for lineno, line in enumerate(handle, 1):
        match = exec_re.search(line)
        if match:
            stored.append((lineno, int(match.group(1)), match.group(2), match.group(3)))
            continue
        match = verdict_re.search(line)
        if match:
            verdicts.append((lineno, match.group(1), int(match.group(2)), match.group(3)))

child_args = "/root/osprobe/bin/child"
last_for_pid = {}
for lineno, pid, stored_path, args in stored:
    last_for_pid[pid] = (lineno, stored_path, args)

child_execs = [
    (lineno, pid, stored_path, args)
    for lineno, pid, stored_path, args in stored
    if args.startswith(child_args)
]
as_parent = [row for row in child_execs if row[2].rstrip("/").endswith("/parent")]
as_child = [row for row in child_execs if row[2].rstrip("/").endswith("/child")]
other = [row for row in child_execs if row not in as_parent and row not in as_child]

print(f"log: {path}")
print(f"exec events of the child's own execve: {len(child_execs)}")
print(f"  stored as /root/osprobe/bin/parent (the fault): {len(as_parent)}")
print(f"  stored as /root/osprobe/bin/child (right): {len(as_child)}")
print(f"  stored as something else: {len(other)}")
for row in other[:5]:
    print("   ", row)

child_verdicts = [v for v in verdicts if v[1].rstrip("/").endswith("/child")]
parent_verdicts = [v for v in verdicts if v[1].rstrip("/").endswith("/parent")]
print(f"verdicts: {len(verdicts)} total, {len(child_verdicts)} as the child, {len(parent_verdicts)} as the parent")
rules = {}
for verdict in verdicts:
    rules[verdict[3]] = rules.get(verdict[3], 0) + 1
print("by rule:", rules)
ports = {}
for verdict in parent_verdicts:
    ports[verdict[2]] = ports.get(verdict[2], 0) + 1
print("source ports judged as the parent:", sorted(ports.items())[:10])
