#!/usr/bin/env python3
"""check-the-folders-quotations: every quoted line of this folder's own outputs.

usage: check-the-folders-quotations.py

The README quotes lines of the files under `outputs/`.  Each block of a quoted
file starts with a comment line naming that file, relative to this folder, and
every line after it is a line of that file.  This script reads the README, takes
each such block, and checks that each quoted line stands in the file it names,
so a line that was remembered rather than copied fails here instead of reaching a
reader.

It also checks the two quotations of this repository's own record and patch
folder by their paths, which are quoted as fenced blocks that begin with a
comment naming a file outside this folder.

Exit status 0 when every quoted line stands in its file, 1 when one does not.
"""
import os
import re
import sys

MARKER = re.compile(r"^#\s+(?P<path>\S+)$")


def main() -> int:
    here = os.path.dirname(os.path.abspath(__file__))
    readme = os.path.join(here, "..", "README.md")
    folder = os.path.dirname(os.path.abspath(readme))
    with open(readme, errors="replace") as handle:
        lines = handle.read().splitlines()

    failures = 0
    named = 0
    in_fence = False
    block = []
    for line in lines:
        if line.startswith("```"):
            if in_fence:
                found = check(block, folder)
                if found is not None:
                    named += 1
                    failures += found
                block = []
                in_fence = False
            else:
                in_fence = True
            continue
        if in_fence:
            block.append(line)
    print("--- %d fenced blocks name a file of this folder, %d failed" % (named, failures))
    return 0 if failures == 0 else 1


def check(block, here):
    """Check one fenced block against the file its first line names."""
    if not block:
        return None
    match = MARKER.match(block[0].strip())
    if not match:
        return None
    path = match.group("path")
    full = os.path.normpath(os.path.join(here, path))
    if not os.path.exists(full):
        print("  MISSING FILE %s" % path)
        return 1
    with open(full, errors="replace") as handle:
        contents = handle.read().splitlines()
    stripped = [line.strip() for line in contents]
    failures = 0
    for quoted in block[1:]:
        text = quoted.strip()
        if not text:
            continue
        if text in stripped:
            continue
        print("  NOT IN %s: %s" % (path, text))
        failures += 1
    if not failures:
        print("  holds    %s (%d lines)" % (path, len(block) - 1))
    return failures


if __name__ == "__main__":
    sys.exit(main())
