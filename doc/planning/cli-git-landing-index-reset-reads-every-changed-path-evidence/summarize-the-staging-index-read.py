#!/usr/bin/env python3
"""What: the summary of one run of the staging-index measurement, read from its own printed lines.

Why: a timing is reported as a ratio to a control arm run interleaved in the same round, with its range
(`AGENTS.md` rule `TVC`), and a run-to-run spread on unchanged input is read before any arm difference is believed.

How: `python3 summarize.py <the run's stdout>`: per shape and arm the readings, their spread, the paired differences,
the ratios, and the figure at which the carry's own read pays for itself.

Unapproved and non-final: the owner declares completion.
"""

import statistics
import sys

# The changed paths of the many shape, as the harness names them.
MANY = 4096


def numbers(line):
    """The `key=value` fields of one printed line, as text."""
    words = line.strip().split()
    return dict(word.split("=", 1) for word in words if "=" in word)


def main():
    """Read every printed line of one run and print its figures."""
    path = sys.argv[1]
    landings = {}
    reads = {}
    shape_lines = []
    with open(path, encoding="utf-8", errors="replace") as handle:
        for line in handle:
            if "SCRATCH-SHAPE " in line:
                shape_lines.append(line.strip())
            elif "SCRATCH-LANDING " in line:
                fields = numbers(line[line.index("SCRATCH-LANDING "):])
                shape = fields["shape"]
                landings.setdefault(shape, []).append({
                    "pass": int(fields["pass"]),
                    "order": fields["order"],
                    "carried_us": int(fields["carried_us"]),
                    "carried_files": int(fields["carried_files_read"]),
                    "carried_bytes": int(fields["carried_bytes_read"]),
                    "proved_us": int(fields["proved_us"]),
                    "proved_files": int(fields["proved_files_read"]),
                    "proved_bytes": int(fields["proved_bytes_read"]),
                })
            elif "SCRATCH-READ " in line:
                fields = numbers(line[line.index("SCRATCH-READ "):])
                shape = fields["shape"]
                reads.setdefault(shape, []).append({
                    "pass": int(fields["pass"]),
                    "staged_bytes": int(fields["staged_bytes"]),
                    "staged_entries": int(fields["staged_entries"]),
                    "read_us": int(fields["read_us"]),
                })
    for one in shape_lines:
        print(one)
    for shape in landings:
        rows = sorted(landings[shape], key=lambda row: row["pass"])
        carried = sorted(row["carried_us"] for row in rows)
        proved = sorted(row["proved_us"] for row in rows)
        differences = [row["carried_us"] - row["proved_us"] for row in rows]
        ratios = [row["carried_us"] / row["proved_us"] for row in rows]
        print()
        print("shape={}".format(shape))
        print("  carried_us={}".format(carried))
        print("  proved_us={}".format(proved))
        print("  carried_spread={} to {} of a median of {} ({:.1f} percent)".format(
            carried[0], carried[-1], statistics.median(carried),
            100.0 * (carried[-1] - carried[0]) / statistics.median(carried)))
        print("  proved_spread={} to {} of a median of {} ({:.1f} percent)".format(
            proved[0], proved[-1], statistics.median(proved),
            100.0 * (proved[-1] - proved[0]) / statistics.median(proved)))
        print("  paired_difference_us={} median={}".format(
            sorted(differences), statistics.median(differences)))
        print("  ratio={:.3f} to {:.3f} median={:.3f}".format(
            min(ratios), max(ratios), statistics.median(ratios)))
        print("  carried_files_read={} carried_bytes_read={}".format(
            sorted({row["carried_files"] for row in rows}),
            sorted({row["carried_bytes"] for row in rows})))
        print("  proved_files_read={} proved_bytes_read={}".format(
            sorted({row["proved_files"] for row in rows}),
            sorted({row["proved_bytes"] for row in rows})))
        if shape in reads:
            read_rows = sorted(reads[shape], key=lambda row: row["pass"])
            read_us = sorted(row["read_us"] for row in read_rows)
            print("  staging_index_bytes={} entries={}".format(
                read_rows[0]["staged_bytes"], read_rows[0]["staged_entries"]))
            print("  read_us={} median={}".format(read_us, statistics.median(read_us)))
    if "one" in landings and "many" in landings:
        one = landings["one"]
        many = landings["many"]
        one_difference = statistics.median(row["carried_us"] - row["proved_us"] for row in one)
        many_difference = statistics.median(row["carried_us"] - row["proved_us"] for row in many)
        saving = one_difference - many_difference
        per_path = saving / MANY
        print()
        print("the carry's own cost, the one-path difference's median: {:.0f} us".format(one_difference))
        print("the proof's saving on {} paths: {:.0f} us, {:.2f} us a path".format(MANY, saving, per_path))
        print("the figure at which the carry pays for itself: {:.0f} paths".format(one_difference / per_path))


if __name__ == "__main__":
    main()
