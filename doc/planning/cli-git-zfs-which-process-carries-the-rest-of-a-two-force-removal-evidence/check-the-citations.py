#!/usr/bin/env python3
"""Check every `path:line` citation of a Markdown page against the tree it is read in.

A citation is a backticked token ending in one of the extensions below, optionally
followed by `:LINE` or `:START-END`. A path that starts with `package/` or `doc/`
is read from the worktree's root; any other path is tried under the wrapper's
native source folder, which is the short form the page uses.

For each citation the checker does three things:

1. it resolves the path to a file, or reports the citation unresolved;
2. it checks that the last cited line exists in that file;
3. when a base commit is given, it reads the same range at that commit and reports
   a DRIFT when the base range's prose is not the prose at that range now, so a
   reader sees which numbers the tree has moved past.

Usage: check-the-citations.py <page.md> [<base commit>]
"""

import re
import subprocess
import sys

NATIVE = "package/git-policy/cli/src/native/"
EXTENSIONS = r"(?:rs|md|toml|service|jsonc|txt)"
CITATION = re.compile(r"`([A-Za-z0-9_./@%\-]+" + EXTENSIONS + r")(?::(\d+)(?:-(\d+))?)?`")


def read_worktree(path):
    try:
        with open(path, encoding="utf-8") as handle:
            return handle.read().splitlines()
    except OSError:
        return None


def read_base(commit, path):
    given = subprocess.run(
        ["git", "show", f"{commit}:{path}"],
        capture_output=True,
        text=True,
        check=False,
    )
    if given.returncode != 0:
        return None
    return given.stdout.splitlines()


def collapse(text):
    return re.sub(r"\s+", " ", text).strip()


def resolve(path):
    """The worktree path a citation names, or None when nothing holds it."""
    if path.startswith("package/") or path.startswith("doc/"):
        return path if read_worktree(path) is not None else None
    # A file at the worktree's root, such as CLAUDE.md, is read as it stands.
    if "/" not in path and read_worktree(path) is not None:
        return path
    short = NATIVE + path
    return short if read_worktree(short) is not None else None


def main(argv):
    if len(argv) < 2:
        print("usage: check-the-citations.py <page.md> [<base commit>]")
        return 2
    page = argv[1]
    base = argv[2] if len(argv) > 2 else None
    with open(page, encoding="utf-8") as handle:
        text = handle.read()
    checked = 0
    unresolved = 0
    past_the_end = 0
    drifted = 0
    seen = set()
    for match in CITATION.finditer(text):
        path, start, end = match.group(1), match.group(2), match.group(3)
        if start is None:
            continue
        first = int(start)
        last = int(end) if end is not None else first
        resolved = resolve(path)
        if resolved is None:
            print(f"UNRESOLVED {path}:{start}")
            unresolved += 1
            continue
        lines = read_worktree(resolved)
        checked += 1
        if last > len(lines):
            print(f"PAST THE END {path}:{first}-{last} has {len(lines)} lines")
            past_the_end += 1
            continue
        if base is not None and (resolved, first, last) not in seen:
            seen.add((resolved, first, last))
            old = read_base(base, resolved)
            if old is not None and last <= len(old):
                was = collapse(" ".join(old[first - 1:last]))
                now = collapse(" ".join(lines[first - 1:last]))
                if was != now:
                    drifted += 1
                    print(f"DRIFT {resolved}:{first}-{last}")
                    print(f"  at {base}: {was[:150]}")
                    print(f"  now: {now[:150]}")
    print(f"citations checked: {checked}, unresolved: {unresolved}, past the end: {past_the_end}, drifted: {drifted}")
    return 0 if unresolved == 0 and past_the_end == 0 else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
