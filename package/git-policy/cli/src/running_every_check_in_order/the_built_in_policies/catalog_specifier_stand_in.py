#!/usr/bin/env python3
# A stand-in for `chromapm catalog-specifiers` used by the Git policy's tests.
# It compares what it is given with one sample exchange beside it byte for byte
# and prints that sample's answer; it repeats no rule of chromapm.

import os
import sys


def say(reason):
    sys.stderr.write("chromapm catalog-specifiers: " + reason + "\n")
    sys.exit(1)


def read(path):
    with open(path, "rb") as handle:
        return handle.read()


def main():
    try:
        with open(os.path.abspath(__file__) + ".started", "a") as marker:
            marker.write("started\n")
    except OSError:
        pass
    sample = os.path.join(os.path.dirname(os.path.abspath(__file__)), "sample")
    arguments = sys.argv[1:]
    if (
        len(arguments) < 3
        or arguments[0] != "catalog-specifiers"
        or arguments[1] != "--folder"
    ):
        say("invalid arguments")
    rest = arguments[3:]
    given = sys.stdin.buffer.read()
    if rest[:1] == ["--which"]:
        flags = rest[1:]
        changed = read(os.path.join(sample, "changed-paths")).split(b"\0")
        given_paths = given.split(b"\0")
        if sorted(changed) != sorted(given_paths):
            say("standard input differs from the sample changed paths")
        unfinished = os.path.exists(os.path.join(sample, "unfinished"))
        all_tracked_path = os.path.join(sample, "all-tracked")
        if unfinished:
            if flags != ["--unfinished"]:
                say("expected --which --unfinished")
        elif os.path.exists(all_tracked_path):
            if flags == []:
                return 4
            if len(flags) != 2 or flags[0] != "--all-tracked":
                say("expected --which --all-tracked")
            if read(flags[1]) != read(all_tracked_path):
                say("the all-tracked file differs from the sample")
        elif flags:
            say("unexpected flags")
        sys.stdout.buffer.write(read(os.path.join(sample, "wanted-paths")))
        return 0
    if rest:
        say("unexpected arguments")
    if given != read(os.path.join(sample, "frames")):
        say("standard input differs from the sample frames")
    sys.stdout.buffer.write(read(os.path.join(sample, "findings")))
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except SystemExit:
        raise
    except Exception as error:
        say(str(error))
