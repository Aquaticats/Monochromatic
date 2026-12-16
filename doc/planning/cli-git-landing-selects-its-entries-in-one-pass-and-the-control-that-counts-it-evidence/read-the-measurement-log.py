#!/usr/bin/env python3
"""What: read one measurement log and print the scan's figures and their ratios, shape by shape.

Why: the page's report has to state every timing as a ratio to the control arm of the same round, with its range, and
the spread of one build against itself first. Typing those numbers out by hand from a 3,000-line log is how a
transcript error reaches a page, so this reads the log's own printed lines.

How: `python3 read-the-measurement-log.py <log>` — the log is the machine's `/mnt/shared/measurement.log`, and the
printed lines are `measure shape=<s> arm=<a> pass=<n> scan_ms=... entries=... names=... questions=...`.

Unapproved and non-final: the owner declares completion.
"""

import collections
import re
import sys

# One printed line of a landing's own counters.
LINE = re.compile(
    r"measure shape=(?P<shape>\w+) arm=(?P<arm>[\w-]+) pass=(?P<pass>\d+) "
    r"scan_ms=(?P<scan>[\d.]+) entries=(?P<entries>\d+) names=(?P<names>\d+) questions=(?P<questions>\d+)"
)
# The line that separates the two runs: the spread's label, then the two builds' label.
LABEL = re.compile(r"measure label=(?P<label>\S+)")


def rows_of(text):
    """Every landing's counters, with the run's label it belongs to."""
    label = "none"
    rows = []
    for line in text.split("\n"):
        labelled = LABEL.search(line)
        if labelled:
            label = labelled.group("label")
            continue
        found = LINE.search(line)
        if found:
            rows.append(
                {
                    "run": label,
                    "shape": found.group("shape"),
                    "arm": found.group("arm"),
                    "pass": int(found.group("pass")),
                    "scan_ms": float(found.group("scan")),
                    "entries": int(found.group("entries")),
                    "names": int(found.group("names")),
                    "questions": int(found.group("questions")),
                }
            )
    return rows


def per_landing_questions(rows):
    """Each landing's own questions, from the running total one service process prints.

    The counter is the process's, so a landing's own figure is the difference from the landing before it: the service
    the measurement starts answers every pass of its arm, so the printed value on pass n is the sum of passes 0 to n.
    """
    grouped = collections.defaultdict(list)
    for row in rows:
        grouped[(row["run"], row["shape"], row["arm"])].append(row)
    for key in grouped:
        group = sorted(grouped[key], key=lambda row: row["pass"])
        before = 0
        for row in group:
            row["questions_here"] = row["questions"] - before
            before = row["questions"]
    return rows


def summarise(rows):
    """One line a shape and a run, with each arm's scan range and the questions it asked."""
    grouped = collections.defaultdict(list)
    for row in rows:
        grouped[(row["run"], row["shape"], row["arm"])].append(row)
    for key in sorted(grouped):
        run, shape, arm = key
        group = sorted(grouped[key], key=lambda row: row["pass"])
        scans = [row["scan_ms"] for row in group]
        questions = sorted({row["questions_here"] for row in group})
        entries = sorted({row["entries"] for row in group})
        names = sorted({row["names"] for row in group})
        print(
            "run={} shape={} arm={} passes={} entries={} names={} scan_ms={} scan_range={:.3f}..{:.3f} "
            "questions={} questions_per_pair={:.2f}".format(
                run,
                shape,
                arm,
                len(group),
                entries,
                names,
                ["{:.3f}".format(scan) for scan in scans],
                min(scans),
                max(scans),
                questions,
                sum(questions) / len(questions) / (entries[0] * names[0]) if entries[0] and names[0] else 0.0,
            )
        )


def ratios(rows):
    """Each shape's paired ratio of the one-pass arm's scan to the every-entry arm's, pass by pass."""
    by_run_shape = collections.defaultdict(dict)
    for row in rows:
        by_run_shape[(row["run"], row["shape"])].setdefault(row["arm"], {})[row["pass"]] = row
    for key in sorted(by_run_shape):
        run, shape = key
        arms = by_run_shape[key]
        if len(arms) < 2:
            continue
        passes = sorted(set(arms["one-pass"]) & set(arms["every-entry"]))
        pairs = []
        for numbering in passes:
            one = arms["one-pass"][numbering]["scan_ms"]
            every = arms["every-entry"][numbering]["scan_ms"]
            pairs.append((numbering, one, every, one / every if every else float("inf")))
        print("\nrun={} shape={}".format(run, shape))
        for numbering, one, every, ratio in pairs:
            print("  pass={} one-pass={:.3f} every-entry={:.3f} ratio={:.4f}".format(numbering, one, every, ratio))
        ratios_only = [pair[3] for pair in pairs]
        print("  ratio range={:.4f}..{:.4f}".format(min(ratios_only), max(ratios_only)))


def spread_of_one_build(rows):
    """The two arms of the spread run hold the same build, so their difference is the machine's own spread."""
    by_run_shape = collections.defaultdict(dict)
    for row in rows:
        by_run_shape[(row["run"], row["shape"])].setdefault(row["arm"], {})[row["pass"]] = row
    for key in sorted(by_run_shape):
        run, shape = key
        arms = by_run_shape[key]
        if "one-pass" not in arms or "every-entry" not in arms:
            continue
        if "twice" not in run:
            continue
        passes = sorted(set(arms["one-pass"]) & set(arms["every-entry"]))
        ratios = []
        for numbering in passes:
            one = arms["one-pass"][numbering]["scan_ms"]
            every = arms["every-entry"][numbering]["scan_ms"]
            ratios.append(one / every if every else float("inf"))
        print("\nspread run={} shape={} ratio range={:.4f}..{:.4f}".format(run, shape, min(ratios), max(ratios)))
        scans = [arms["one-pass"][numbering]["scan_ms"] for numbering in passes] + [
            arms["every-entry"][numbering]["scan_ms"] for numbering in passes
        ]
        print("  every scan of the one build: {}".format(["{:.3f}".format(scan) for scan in sorted(scans)]))


def main():
    """Print the summary, the spread, and the paired ratios of one log."""
    text = open(sys.argv[1], encoding="utf-8", errors="replace").read()
    rows = per_landing_questions(rows_of(text))
    summarise(rows)
    spread_of_one_build(rows)
    ratios(rows)


if __name__ == "__main__":
    main()
