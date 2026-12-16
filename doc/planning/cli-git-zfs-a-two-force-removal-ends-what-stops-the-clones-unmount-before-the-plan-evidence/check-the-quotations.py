#!/usr/bin/env python3
"""Check every quotation marker in a Markdown file against the file it cites.

A marker is a line of one of these forms:

    <!-- quote: PATH:START-END -->
    <!-- quote-block: PATH:START-END -->
    <!-- quote: PATH:LINE -->
    <!-- quote-block: PATH:LINE -->

A `quote` marker marks the run of `>`-prefixed lines that follows it, and a
`quote-block` marker marks the fenced block that follows it.
The block's lines are stripped of the blockquote prefix and of trailing
whitespace, and compared with lines START to END (or with the single line LINE)
of PATH, both sides stripped of trailing whitespace.
A block whose quoted lines are fewer or more than the lines it cites is a
mismatch.

Every marker found is compared, and each comparison is printed with the marker's
own line, so a run shows that no marker was skipped: the mending of 2026-11-30
made a `path:LINE` marker a compared marker, where the earlier checker silently
passed over it, and made a marker with no block after it a failure rather than a
silent skip.

Usage: check-the-quotations.py <markdown file> [<markdown file> ...]

Exit status 0 when every quotation matches, 1 otherwise, and 2 when a marker
cites a file that cannot be read.
"""

import re
import sys

CITED = r"(?P<path>[^:]+):(?P<start>\d+)(?:-(?P<end>\d+))?"
MARKER = re.compile(r"^<!-- quote: " + CITED + r" -->$")
BLOCK_MARKER = re.compile(r"^<!-- quote-block: " + CITED + r" -->$")


def quoted_block(lines, after):
    block = []
    index = after
    while index < len(lines) and lines[index].startswith(">"):
        raw = lines[index]
        if raw.startswith("> "):
            block.append(raw[2:].rstrip())
        elif raw == ">":
            block.append("")
        else:
            block.append(raw[1:].rstrip())
        index += 1
    return block


def fenced_block(lines, after):
    """The fenced block that follows a marker: its content lines, fences dropped."""
    block = []
    index = after
    if index >= len(lines) or not lines[index].startswith("```"):
        return None
    index += 1
    while index < len(lines) and not lines[index].startswith("```"):
        block.append(lines[index].rstrip())
        index += 1
    if index >= len(lines):
        return None
    return block


def one_file(path, failures):
    try:
        with open(path, encoding="utf-8") as handle:
            lines = handle.read().splitlines()
    except OSError as unreadable:
        print(f"CANNOT READ {path}: {unreadable!r}")
        return 0, 1
    checked = 0
    markers = 0
    for number, line in enumerate(lines):
        fenced = BLOCK_MARKER.match(line)
        match = MARKER.match(line)
        if fenced is None and match is None:
            continue
        markers += 1
        found = fenced if fenced is not None else match
        cited = found.group("path")
        start = int(found.group("start"))
        end = int(found.group("end")) if found.group("end") is not None else start
        if fenced is not None:
            block = fenced_block(lines, number + 1)
            if block is None:
                failures += 1
                print(f"NO FENCE after {path}:{number + 1}")
                continue
        else:
            block = quoted_block(lines, number + 1)
            if not block:
                failures += 1
                print(f"NO QUOTED BLOCK after {path}:{number + 1}")
                continue
        try:
            with open(cited, encoding="utf-8") as handle:
                source = handle.read().splitlines()
        except OSError as unreadable:
            failures += 1
            print(f"CANNOT READ the citation at {path}:{number + 1} -> {cited}: {unreadable!r}")
            continue
        wanted = [row.rstrip() for row in source[start - 1:end]]
        checked += 1
        if block != wanted:
            failures += 1
            print(f"MISMATCH at {path}:{number + 1} -> {cited}:{start}-{end}")
            for offset in range(max(len(block), len(wanted))):
                got = block[offset] if offset < len(block) else "<nothing>"
                want = wanted[offset] if offset < len(wanted) else "<nothing>"
                if got != want:
                    print(f"  line {start + offset}")
                    print(f"    quoted: {got!r}")
                    print(f"    source: {want!r}")
                    break
        else:
            print(f"checked {path}:{number + 1} -> {cited}:{start}-{end}")
    if markers != checked:
        print(f"MARKERS NOT COMPARED in {path}: found {markers}, compared {checked}")
        failures += markers - checked
    return checked, failures


def main(argv):
    if len(argv) < 2:
        print("usage: check-the-quotations.py <markdown file> [<markdown file> ...]")
        return 2
    total = 0
    failures = 0
    for path in argv[1:]:
        checked, failures = one_file(path, failures)
        total += checked
    print(f"quotations checked: {total}, mismatched: {failures}")
    return 0 if failures == 0 else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
