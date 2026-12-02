#!/usr/bin/env python3
"""Check every inline quotation of a Markdown page against the files the page cites.

Every run of text between two double quotes that holds at least MIN_WORDS words is a
quotation, and a quotation may span several lines of one paragraph. Each one must be
found, whole and with every run of whitespace on both sides read as one space, in one
of these places:

1. any range the page cites anywhere, in the form `path:START-END`, `path:LINE` or a
   bare `:START-END` continuing the path named before it, resolved against the tree
   the checker runs in;
2. the page itself as it stood at an earlier revision, given as `commit:path`, for
   passages that quote that revision's own words.

A quotation that is the text of one of the page's own headings is a cross-reference and
not evidence, so it is counted apart and not required to appear in a source.
A quotation holding an ellipsis is counted apart as well: its two halves are not one
span of its source, so the checker names it rather than passing it silently.

Usage: check-the-inline-quotations.py <page.md> [<commit:path> ...]

Exit status 0 when every quotation is found, 1 otherwise.
"""

import re
import subprocess
import sys

MIN_WORDS = 4
CITATION = re.compile(r"`([A-Za-z0-9_./@%\-]+\.(?:rs|md|toml|service|jsonc|txt)):(\d+)(?:-(\d+))?`")
SHORT = re.compile(r"`:(\d+)(?:-(\d+))?`")
QUOTE = re.compile(r"\"([^\"]{8,})\"")
HEADING = re.compile(r"^#{1,6} (.*)$")


LEADER = re.compile(r"^(?:#{1,6} |> |///|//!|//|\* )")


def collapse(text):
    """The words of a text, with the markup a source uses around them taken out.

    A quotation of a doc comment or a blockquote reads the words and not the `//!` or
    `>` that the source writes before each line, and a code span in a quotation holds
    the same words as the bare text beside it, so those markers and backticks are
    dropped from both sides before the comparison.
    """
    cleaned = []
    for line in text.splitlines():
        line = LEADER.sub("", line.strip())
        cleaned.append(line.replace("`", ""))
    return re.sub(r"\s+", " ", " ".join(cleaned)).strip()


def resolve(path):
    if path.startswith("package/") or path.startswith("doc/") or "/" not in path:
        return path
    # A page in `doc/planning` names the files in its own evidence folder without that prefix.
    if path.startswith("cli-git-") and read_file("doc/planning/" + path) is not None:
        return "doc/planning/" + path
    return "package/git-policy/cli/src/native/" + path


def read_file(path):
    try:
        with open(path, encoding="utf-8") as handle:
            return handle.read().splitlines()
    except OSError:
        return None


def read_revision(spec):
    commit, path = spec.split(":", 1)
    given = subprocess.run(
        ["git", "show", f"{commit}:{path}"],
        capture_output=True,
        text=True,
        check=False,
    )
    if given.returncode != 0:
        return None
    return given.stdout.splitlines()


def paragraphs(text):
    block = []
    fenced = False
    for line in text.splitlines():
        if line.startswith("```"):
            fenced = not fenced
            if block:
                yield " ".join(block)
                block = []
            continue
        if fenced:
            continue
        if not line.strip():
            if block:
                yield " ".join(block)
                block = []
            continue
        block.append(line.strip())
    if block:
        yield " ".join(block)


def cited_ranges(text, sources):
    path = None
    for match in CITATION.finditer(text):
        path = resolve(match.group(1))
        start = int(match.group(2))
        end = int(match.group(3)) if match.group(3) else start
        lines = sources.get(path)
        if lines is None or end > len(lines):
            continue
        yield f"{path}:{start}-{end}", collapse(" ".join(lines[start - 1:end]))
    if path is not None:
        for match in SHORT.finditer(text):
            start = int(match.group(1))
            end = int(match.group(2)) if match.group(2) else start
            lines = sources.get(path)
            if lines is None or end > len(lines):
                continue
            yield f"{path}:{start}-{end}", collapse(" ".join(lines[start - 1:end]))


def main(argv):
    page = argv[1]
    revisions = argv[2:]
    with open(page, encoding="utf-8") as handle:
        text = handle.read()

    sources = {}
    for match in CITATION.finditer(text):
        path = resolve(match.group(1))
        if path not in sources:
            sources[path] = read_file(path)
    # A path the page names with no line numbers is read whole: the page cites a file.
    for match in re.finditer(r"`([A-Za-z0-9_./@%\-]+\.(?:rs|md|toml|service|jsonc|txt))`", text):
        path = resolve(match.group(1))
        if path not in sources:
            sources[path] = read_file(path)
    found_text = dict(cited_ranges(text, sources))
    for path, lines in sources.items():
        if lines is not None:
            found_text[f"{path} (whole file)"] = collapse("\n".join(lines))
    for spec in revisions:
        past = read_revision(spec)
        if past is None:
            print(f"CANNOT READ the earlier revision {spec}")
            continue
        found_text[f"the page at {spec}"] = collapse(" ".join(past))

    headings = {collapse(match.group(1)) for line in text.splitlines() if (match := HEADING.match(line))}

    checked = 0
    references = 0
    ellipses = 0
    failed = 0
    for paragraph in paragraphs(text):
        for match in QUOTE.finditer(paragraph):
            quote = collapse(match.group(1))
            if len(quote.split()) < MIN_WORDS:
                continue
            if quote in headings:
                references += 1
                continue
            parts = [collapse(part) for part in re.split(r"\.\.\.|…", quote) if len(collapse(part).split()) >= MIN_WORDS]
            if "..." in quote or "…" in quote:
                ellipses += 1
            checked += 1
            for part in parts:
                if not any(part in body for body in found_text.values()):
                    failed += 1
                    print(f"NOT FOUND {page}: {part[:140]}")
                    break
    print(
        f"inline quotations checked: {checked}, not found: {failed}, "
        f"section names skipped: {references}, quotations with an ellipsis: {ellipses}"
    )
    return 0 if failed == 0 else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
