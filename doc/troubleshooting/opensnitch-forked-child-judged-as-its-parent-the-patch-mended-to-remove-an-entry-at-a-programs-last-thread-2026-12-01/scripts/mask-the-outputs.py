#!/usr/bin/env python3
"""mask-the-outputs: take every address and machine label out of a kept log.

usage: mask-the-outputs.py <label> <folder> [<folder> ...]

The daemon's log is full of addresses: an NTP round trip, an ICMP probe, its own
cached key of a connection.  This folder may hold none of them, and the machine's
own label may not be kept while that machine stands or after it, so this script
replaces every dotted address other than the loopback one with `<address>`, and
the machine's label, which it is given as its first argument and which a kept file
may hold no form of, with `<machine label>`.  It prints how many replacements it
made in each file and never the value it replaced.
"""
import os
import re
import sys

# What: a dotted address, and the loopback one the probe talks to.
# Why: the loopback address is the probe's own listener and names nothing of the
# machine, the provider or another host; every other address is masked.
ADDRESS = re.compile(r"(?<![\d.])(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})(?![\d.])")
LOOPBACK = ("127", "0", "0", "1")
TEXT_SUFFIXES = (".txt", ".plain", ".log", ".out", ".json", ".tsv", ".md", ".sh", ".py")


def mask_line(line, labels):
    replaced = 0

    def address(match):
        nonlocal replaced
        if match.groups() == LOOPBACK:
            return match.group(0)
        replaced += 1
        return "<address>"

    line = ADDRESS.sub(address, line)
    for label in labels:
        if label in line:
            replaced += line.count(label)
            line = line.replace(label, "<machine label>")
    return line, replaced


def main() -> int:
    if len(sys.argv) < 2:
        print("usage: mask-the-outputs.py <label> <folder> [<folder> ...]", file=sys.stderr)
        return 2
    label = sys.argv[1]
    labels = (label, "mvm-" + label) if label else ()
    total = 0
    for root_argument in sys.argv[2:]:
        for folder, _, names in os.walk(root_argument):
            for name in names:
                if not name.endswith(TEXT_SUFFIXES):
                    continue
                path = os.path.join(folder, name)
                with open(path, errors="replace") as handle:
                    lines = handle.read().splitlines(keepends=True)
                changed = 0
                masked = []
                for line in lines:
                    new, count = mask_line(line, labels)
                    changed += count
                    masked.append(new)
                if changed:
                    with open(path, "w") as handle:
                        handle.write("".join(masked))
                    print("  %-70s %d" % (path, changed))
                    total += changed
    print("--- %d replacements in all" % total)
    return 0


if __name__ == "__main__":
    sys.exit(main())
