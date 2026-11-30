#!/usr/bin/env python3
"""Check every quotation marker in a Markdown file against the file it cites.

A marker is a line of the form

    <!-- quote: PATH:START-END -->

and the block it marks is the run of `>`-prefixed lines that follows it.
The checker strips the blockquote prefix, joins the block with newlines, and
compares it with lines START to END of PATH, both sides stripped of trailing
whitespace. A block whose quoted lines are fewer or more than END - START + 1
is a mismatch.

Exit status 0 when every quotation matches, 1 otherwise.
"""

import re
import sys

MARKER = re.compile(r"^<!-- quote: (?P<path>[^:]+):(?P<start>\d+)-(?P<end>\d+) -->$")
BLOCK_MARKER = re.compile(
    r"^<!-- quote-block: (?P<path>[^:]+):(?P<start>\d+)-(?P<end>\d+) -->$"
)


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
    return block


def main(argv):
    if len(argv) != 2:
        print("usage: check-the-quotations.py <markdown file>")
        return 2
    with open(argv[1], encoding="utf-8") as handle:
        lines = handle.read().splitlines()
    failures = 0
    checked = 0
    for number, line in enumerate(lines):
        fenced = BLOCK_MARKER.match(line)
        match = MARKER.match(line)
        if fenced is not None:
            path = fenced.group("path")
            start = int(fenced.group("start"))
            end = int(fenced.group("end"))
            block = fenced_block(lines, number + 1)
            if block is None:
                failures += 1
                print(f"NO FENCE after {argv[1]}:{number + 1}")
                continue
        elif match is not None:
            path = match.group("path")
            start = int(match.group("start"))
            end = int(match.group("end"))
            block = quoted_block(lines, number + 1)
        else:
            continue
        with open(path, encoding="utf-8") as handle:
            source = handle.read().splitlines()
        wanted = [row.rstrip() for row in source[start - 1:end]]
        checked += 1
        if block != wanted:
            failures += 1
            print(f"MISMATCH at {argv[1]}:{number + 1} -> {path}:{start}-{end}")
            for offset in range(max(len(block), len(wanted))):
                got = block[offset] if offset < len(block) else "<nothing>"
                want = wanted[offset] if offset < len(wanted) else "<nothing>"
                if got != want:
                    print(f"  line {start + offset}")
                    print(f"    quoted: {got!r}")
                    print(f"    source: {want!r}")
                    break
    print(f"quotations checked: {checked}, mismatched: {failures}")
    return 0 if failures == 0 else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
