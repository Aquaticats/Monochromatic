#!/usr/bin/env python3
"""summarize-the-arms: one line per arm and shape, from what the arms wrote.

usage: summarize-the-arms.py <folder holding the arms' output>

    <folder>  the folder the arms wrote, one folder per arm and inside it one
              per shape: master-stock/thread/measurements.txt and so on

For each arm and shape it prints the table's type, the entry the run kept its
eye on at each reading, the path the daemon judged the shape's connection as,
and how many exit events the daemon logged for the process, so a reader can
check a table in the README against the files the arms wrote without opening
every file.
"""
import os
import re
import sys

ARMS = (
    "master-stock",
    "master-old-patch",
    "master-mended",
    "v1.8.0-stock",
    "v1.8.0-old-patch",
    "v1.8.0-mended",
)
SHAPES = ("thread", "leader", "single", "exec-thread")
READING = re.compile(r"^table (?P<step>[^:]+): (?P<text>.*)$")
JUDGED = re.compile(r"^  the last connection was judged as (?P<path>\S+), by rule (?P<rule>\S+), at (?P<time>.+)$")
EXITS = re.compile(r"^  exit events for this process: (?P<count>\d+)$")
BEFORE = re.compile(r"^  exit events at or before that verdict: (?P<before>\d+); after it: (?P<after>\d+)$")


def read(path):
    if not os.path.exists(path):
        return []
    with open(path, errors="replace") as handle:
        return handle.read().splitlines()


def main() -> int:
    if len(sys.argv) != 2:
        print("usage: summarize-the-arms.py <folder holding the arms' output>", file=sys.stderr)
        return 2
    root = sys.argv[1]
    print(
        "arm\tshape\ttable\tkey before\tkey after the shape's exit\tkey after the process ended"
        "\tjudged as\texit events for the process\tat or before the verdict"
    )
    for arm in ARMS:
        for shape in SHAPES:
            folder = os.path.join(root, arm, shape)
            lines = read(os.path.join(folder, "measurements.txt"))
            back = read(os.path.join(folder, "read-back.txt"))
            table = "?"
            keys = {}
            for line in lines:
                if line.startswith("table: "):
                    table = line[len("table: "):].split()[0]
                    continue
                match = READING.match(line)
                if match and match.group("text").startswith("entries="):
                    keys[match.group("step")] = match.group("text")
            before = keys.get("before go-1", "?")
            if shape == "leader":
                after = keys.get("after the leader ended", "?")
            elif shape == "exec-thread":
                after = keys.get("after the exec from a thread", "?")
            else:
                after = keys.get("after the thread stage", "?")
            ended = keys.get("after the process ended", "?")
            judged, exits, at = "?", "?", "?"
            for line in back:
                match = JUDGED.match(line)
                if match:
                    judged = match.group("path")
                match = EXITS.match(line)
                if match:
                    exits = match.group("count")
                match = BEFORE.match(line)
                if match:
                    at = match.group("before")
            print("\t".join([arm, shape, table, before, after, ended, judged, exits, at]))
    return 0


if __name__ == "__main__":
    sys.exit(main())
