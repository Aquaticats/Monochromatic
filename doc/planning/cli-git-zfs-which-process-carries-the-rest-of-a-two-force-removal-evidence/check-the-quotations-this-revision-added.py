#!/usr/bin/env python3
"""Check the quotations this revision of the page added, against the file each rests on.

Each row is one span the page holds in double quotes and the file it was copied from.
The span is found in that file with every run of whitespace on both sides read as one
space, and a row that is not found fails the run. The line the file holds it at is
printed beside it, so a reader can open the file there.

Two of the rows are the page's own earlier words, read from `<commit>:<path>`,
which is how the page quotes the sentence it removed.

Usage: check-the-quotations-this-revision-added.py [<page.md>]
Exit status 0 when every row is found, 1 otherwise.
"""

from __future__ import annotations

import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]
EVIDENCE = "doc/planning/cli-git-zfs-which-process-carries-the-rest-of-a-two-force-removal-evidence"
PAGE = "doc/planning/cli-git-zfs-which-process-carries-the-rest-of-a-two-force-removal.md"
OWNER = "doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md"
THREADS = f"{EVIDENCE}/measured-2026-12-01T23-05-00-the-threads-at-the-hand-over-fork.md"
SERVICE = f"{EVIDENCE}/measured-2026-12-01T23-49-03-a-removal-carried-by-the-commit-service.md"
GATE = f"{EVIDENCE}/gate-read-of-2026-12-01-a-second-pass-read.md"
MANUALS = f"{EVIDENCE}/the-manual-sentences-this-page-quotes-2026-12-01.txt"
CLAIM = "package/git-policy/cli/src/native/lock/single_owner_claim_liveness.rs"
EARLIER = "328036081b"

ROWS = [
    # The owner's own words, quoted where the page weighs the service.
    ("Don't we already have the service?", OWNER, None),
    # The thread record's headings, named in each way that rests on it.
    ("The count at the fork", THREADS, None),
    ("Does the path to the hand-over need a runtime before the fork", THREADS, None),
    ("The ways to move the fork ahead of the runtime", THREADS, None),
    ("What the child calls between the fork and its end", THREADS, None),
    ("What this record did not measure", THREADS, None),
    ("The count at the fork", THREADS, None),
    # The service record's headings, named in each way that rests on it.
    ("Measurement 1: the session and the control group a started service sits in", SERVICE, None),
    ("Measurement 2: whether the service's own Git children hold the clone", SERVICE, None),
    (
        "Measurement 3: a whole removal beside the service's own stop and its worktree check",
        SERVICE,
        None,
    ),
    ("Measurement 4: whether the rest runs in a process that is not the command's child", SERVICE, None),
    (
        "Measurement 5: the account's last login session ending, with lingering off and with it on",
        SERVICE,
        None,
    ),
    ("The window in which only the service's Git holds the clone was not isolated", SERVICE, None),
    ("The stand-in, and what it does not show", SERVICE, None),
    ("What was not measured, and why", SERVICE, None),
    # The gate read's own order and reasons, quoted where the page answers them.
    ("It is built", GATE, None),
    ("part of its survival is measured", GATE, None),
    ("the owner chose its mechanism", GATE, None),
    ("and it asks for no change to a rule or a decision", GATE, None),
    ("recorded and unobserved", GATE, None),
    ("delivers what D delivers with a fresh image", GATE, None),
    ("It is the only way with a cgroup of its own", GATE, None),
    ("the way the owner pointed at", GATE, None),
    ("six unmeasured facts that touch only it", GATE, None),
    ("Its order against B and C is not settled by anything read or measured", GATE, None),
    ("Positions 3 to 5 are my best order", GATE, None),
    # The claim's record, the manual render, and the page's own earlier words.
    ("names the wait rather than with", CLAIM, None),
    ("the service manager will consider the unit started immediately after the", MANUALS, None),
    ("reassociating with specific namespace types", MANUALS, None),
    ("For an agent it is no way at all", PAGE, EARLIER),
]


def collapse(text: str) -> str:
    return re.sub(r"\s+", " ", text).strip()


def read_lines(path: str, commit: str | None) -> list[str]:
    if commit is None:
        return (ROOT / path).read_text(encoding="utf-8").splitlines()
    done = subprocess.run(
        ["git", "show", f"{commit}:{path}"], cwd=ROOT, capture_output=True, text=True, check=True
    )
    return done.stdout.splitlines()


def where(quotation: str, lines: list[str]) -> int | None:
    """The first line whose run of lines holds the quotation, or None."""
    wanted = collapse(quotation)
    for start in range(len(lines)):
        held = ""
        for end in range(start, min(start + 12, len(lines))):
            held = collapse(" ".join([held, lines[end]])) if held else collapse(lines[end])
            if wanted in held:
                return start + 1
    return None


def main(argv: list[str]) -> int:
    page_path = argv[1] if len(argv) > 1 else PAGE
    page = collapse((ROOT / page_path).read_text(encoding="utf-8"))
    failed = []
    for quotation, path, commit in ROWS:
        found = where(quotation, read_lines(path, commit))
        named = f"{commit}:{path}" if commit else path
        if collapse(quotation) not in page:
            failed.append((quotation, "not in the page"))
        if found is None:
            failed.append((quotation, f"not in {named}"))
        else:
            print(f"{named}:{found} holds {quotation!r}")
    print(f"quotations this revision added: {len(ROWS)}")
    print(f"not found: {len(failed)}")
    for quotation, why in failed:
        print(f"  NOT FOUND {quotation!r}: {why}")
    return 0 if not failed else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
