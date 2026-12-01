#!/usr/bin/env python3
"""read-one-daemon-log: what the daemon's own log says about one shape.

usage: read-one-daemon-log.py <daemon.plain> <process id>

It prints, in the order the daemon wrote them:

    exec events   every `[eBPF exec event]` line, with the path the daemon stored
                  and the arguments it stored with it;
    exit events   every `[eBPF exit event]` line, with its time;
    verdicts      every rule line, with the mark, the path the daemon judged, and
                  the rule that answered;
    store reads   every `[ebpf conn] not in cache` line, which says the daemon
                  found the process in its own store and not in the kernel's
                  table;
    what it comes to  the count of exit events for this process id, whether the
                  connection the shape asks about was judged as the probe or as
                  something else, and whether an exit event came before that
                  verdict.

Each line is matched by its own fields, not by a search of the whole log, so a
probe's own arguments cannot be mistaken for an event.
"""
import re
import sys

EXEC = re.compile(
    r"^\[(?P<time>[^\]]+)\].*\[eBPF exec event\] type: (?P<type>\d+), ppid: (?P<ppid>\d+), "
    r"pid: (?P<pid>\d+), uid: (?P<uid>\d+), (?P<path>.*?) -> (?P<args>.*)$"
)
EXIT = re.compile(r"^\[(?P<time>[^\]]+)\].*\[eBPF exit event\] pid: (?P<pid>\d+), ppid: (?P<ppid>\d+)$")
VERDICT = re.compile(
    r"^\[(?P<time>[^\]]+)\].*(?P<mark>\u2714|\u2718) (?P<path>.*?) -> (?P<srcport>\d+):(?P<src>\S+) => "
    r"(?P<dst>\S+):(?P<dstport>\d+), mark: (?P<marknum>[0-9a-fx]+) \((?P<rule>.*)\)$"
)
STORE = re.compile(r"^\[(?P<time>[^\]]+)\].*\[ebpf conn\] not in cache, but in execEvents, pid: (?P<pid>\d+)")


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: read-one-daemon-log.py <daemon.plain> <process id>", file=sys.stderr)
        return 2
    path = sys.argv[1]
    pid = int(sys.argv[2])
    with open(path, errors="replace") as handle:
        lines = handle.read().splitlines()

    execs, exits, verdicts, stores = [], [], [], []
    for line in lines:
        match = EXEC.match(line)
        if match:
            execs.append(match)
            continue
        match = EXIT.match(line)
        if match:
            exits.append(match)
            continue
        match = VERDICT.match(line)
        if match:
            verdicts.append(match)
            continue
        match = STORE.match(line)
        if match:
            stores.append(match)

    print("=== process %d" % pid)
    print("--- exec events")
    for match in execs:
        print(
            "  %s pid %s stored %s args %s"
            % (match.group("time"), match.group("pid"), match.group("path"), match.group("args"))
        )
    if not execs:
        print("  none")
    print("--- exit events")
    for match in exits:
        print("  %s pid %s ppid %s" % (match.group("time"), match.group("pid"), match.group("ppid")))
    if not exits:
        print("  none")
    print("--- verdicts")
    for match in verdicts:
        print(
            "  %s %s %s (rule %s)"
            % (match.group("time"), match.group("mark"), match.group("path"), match.group("rule"))
        )
    if not verdicts:
        print("  none")
    print("--- the daemon reading its own store")
    for match in stores:
        print("  %s pid %s" % (match.group("time"), match.group("pid")))
    if not stores:
        print("  none")

    mine = [match for match in exits if int(match.group("pid")) == pid]
    last_verdict = verdicts[-1] if verdicts else None
    print("--- what it comes to")
    print("  exit events for this process: %d" % len(mine))
    if last_verdict is not None:
        print(
            "  the last connection was judged as %s, by rule %s, at %s"
            % (last_verdict.group("path"), last_verdict.group("rule"), last_verdict.group("time"))
        )
        before = [match for match in mine if match.group("time") <= last_verdict.group("time")]
        after = [match for match in mine if match.group("time") > last_verdict.group("time")]
        print(
            "  exit events at or before that verdict: %d; after it: %d"
            % (len(before), len(after))
        )
    return 0


if __name__ == "__main__":
    sys.exit(main())
