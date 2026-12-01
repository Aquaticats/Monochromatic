#!/usr/bin/env python3
"""Reads one arm's saved probe output and daemon logs by their own fields.

usage: analyze.py <outdir>

It prints, for each of the two shapes:
  - the probe's own words, from probe-<shape>.out;
  - every exec event the daemon logged for the probe's process id, with the
    path the daemon stored;
  - every exit event the daemon logged for that process id, with its time;
  - every verdict line, with the path the daemon judged and the rule that
    answered;
  - whether an exit event came before the second connection's verdict, which
    is the question of whether the daemon heard the process's exit while it was
    alive.
No line is found by text search over the whole log: each is matched by its own
fields, so a command's own arguments cannot be mistaken for an event.
"""
import os
import re
import sys

EXEC = re.compile(
    r"^\[(?P<time>[^\]]+)\].*\[eBPF exec event\] type: (?P<type>\d+), ppid: (?P<ppid>\d+), "
    r"pid: (?P<pid>\d+), uid: (?P<uid>\d+), (?P<path>.*?) -> (?P<args>.*)$"
)
EXIT = re.compile(r"^\[(?P<time>[^\]]+)\].*\[eBPF exit event\] pid: (?P<pid>\d+), ppid: (?P<ppid>\d+)$")
VERDICT = re.compile(
    r"^\[(?P<time>[^\]]+)\].*(?P<mark>[✔✘]) (?P<path>.*?) -> (?P<srcport>\d+):(?P<src>\S+) => "
    r"(?P<dst>\S+):(?P<dstport>\d+), mark: (?P<m>[0-9a-fx]+) \((?P<rule>.*)\)$"
)


def read(path):
    with open(path, "r", errors="replace") as handle:
        return handle.read().splitlines()


def probe_words(outdir, shape):
    lines = read(os.path.join(outdir, "probe-%s.out" % shape))
    pid = None
    words = []
    for line in lines:
        if line.startswith("probe pid "):
            pid = int(line.split()[2])
        elif line.startswith("connect-1 ") or line.startswith("connect-2 "):
            words.append(line)
        elif line.startswith("second-thread "):
            words.append(line)
    return pid, words


def analyze(outdir):
    for shape in ("thread", "single"):
        pid, words = probe_words(outdir, shape)
        print("=== shape %s, process %s" % (shape, pid))
        for word in words:
            print("  probe: %s" % word)
        log = read(os.path.join(outdir, "daemon-%s.plain" % shape))
        execs = []
        exits = []
        verdicts = []
        for line in log:
            match = EXEC.match(line)
            if match and int(match.group("pid")) == pid:
                execs.append(match)
                continue
            match = EXIT.match(line)
            if match and int(match.group("pid")) == pid:
                exits.append(match)
                continue
            match = VERDICT.match(line)
            if match:
                verdicts.append(match)
        for match in execs:
            print("  exec event %s: stored %s" % (match.group("time"), match.group("path")))
        for match in exits:
            print("  exit event %s: pid %s ppid %s" % (match.group("time"), match.group("pid"), match.group("ppid")))
        second = None
        on_probe = []
        for match in verdicts:
            print(
                "  verdict %s: %s %s (rule %s)"
                % (match.group("time"), match.group("mark"), match.group("path"), match.group("rule"))
            )
            if match.group("path").endswith("a-thread-exits"):
                on_probe.append(match)
        if len(on_probe) >= 2:
            second = on_probe[1]
        if second is not None:
            at = second.group("time")
            before = [match for match in exits if match.group("time") <= at]
            print(
                "  exit events at or before the first verdict on the probe: %d of %d"
                % (len(before), len(exits))
            )
        print()


def main() -> int:
    if len(sys.argv) != 2:
        print("usage: analyze.py <outdir>", file=sys.stderr)
        return 2
    analyze(sys.argv[1])
    return 0


if __name__ == "__main__":
    sys.exit(main())
