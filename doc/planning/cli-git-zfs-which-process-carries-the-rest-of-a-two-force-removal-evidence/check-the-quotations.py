#!/usr/bin/env python3
"""Check every quotation of a Markdown page against the file and lines it cites.

A marker is a line of one of these forms, written directly above the quotation:

    <!-- quote: PATH:START-END -->
    <!-- quote-block: PATH:START-END -->

A `quote` marker stands above a run of `>`-prefixed lines; a `quote-block` marker
stands above a fenced block. The lines of the quotation are joined with one space,
the cited range of PATH is joined the same way, and every run of whitespace on
both sides becomes one space, so a quotation wrapped differently at its source is
still found. The quotation must be found whole inside the cited range.

Every marker found is compared, and each comparison prints the marker's own line,
so a run shows that no marker was skipped; a marker with no quotation after it and
a citation that cannot be read are failures, never silent skips.

Usage: check-the-quotations.py <markdown file> [<markdown file> ...]

Exit status 0 when every quotation is found, 1 otherwise.
"""

import re
import sys

CITED = r"(?P<path>[^:\s]+):(?P<start>\d+)(?:-(?P<end>\d+))?"
QUOTE = re.compile(r"^<!-- quote: " + CITED + r" -->$")
BLOCK = re.compile(r"^<!-- quote-block: " + CITED + r" -->$")


def collapse(lines):
    return re.sub(r"\s+", " ", " ".join(lines)).strip()


def quoted_lines(lines, after):
    block = []
    index = after
    while index < len(lines) and lines[index].startswith(">"):
        raw = lines[index]
        block.append(raw[2:] if raw.startswith("> ") else raw[1:])
        index += 1
    return block


def fenced_lines(lines, after):
    if after >= len(lines) or not lines[after].startswith("```"):
        return None
    block = []
    index = after + 1
    while index < len(lines) and not lines[index].startswith("```"):
        block.append(lines[index])
        index += 1
    if index >= len(lines):
        return None
    return block


def check(page, lines, number, found, failures, checked):
    path = found.group("path")
    start = int(found.group("start"))
    end = int(found.group("end")) if found.group("end") else start
    if found.re is BLOCK:
        block = fenced_lines(lines, number + 1)
    else:
        block = quoted_lines(lines, number + 1)
    if not block:
        print(f"NO QUOTATION after {page}:{number + 1}")
        return checked, failures + 1
    try:
        with open(path, encoding="utf-8") as handle:
            source = handle.read().splitlines()
    except OSError as unreadable:
        print(f"CANNOT READ {path} cited at {page}:{number + 1}: {unreadable!r}")
        return checked, failures + 1
    if end > len(source):
        print(f"PAST THE END {path}:{start}-{end} has {len(source)} lines, cited at {page}:{number + 1}")
        return checked, failures + 1
    wanted = collapse(source[start - 1:end])
    quoted = collapse(block)
    if not quoted:
        print(f"EMPTY QUOTATION at {page}:{number + 1} -> {path}:{start}-{end}")
        return checked, failures + 1
    if quoted not in wanted:
        print(f"NOT FOUND at {page}:{number + 1} -> {path}:{start}-{end}")
        print(f"  quoted: {quoted[:200]}")
        print(f"  source: {wanted[:200]}")
        return checked, failures + 1
    print(f"checked {page}:{number + 1} -> {path}:{start}-{end}")
    return checked + 1, failures


def main(argv):
    if len(argv) < 2:
        print("usage: check-the-quotations.py <markdown file> [<markdown file> ...]")
        return 2
    checked = 0
    markers = 0
    failures = 0
    for page in argv[1:]:
        with open(page, encoding="utf-8") as handle:
            lines = handle.read().splitlines()
        for number, line in enumerate(lines):
            found = BLOCK.match(line) or QUOTE.match(line)
            if found is None:
                continue
            markers += 1
            checked, failures = check(page, lines, number, found, failures, checked)
    if markers != checked + failures:
        print(f"MARKERS NOT ACCOUNTED FOR: found {markers}, checked {checked}, failed {failures}")
        failures += markers - checked - failures
    print(f"quotations checked: {checked}, failed: {failures}")
    return 0 if failures == 0 else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
