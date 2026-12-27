import collections
import re
import sys

totals = collections.defaultdict(int)
programs = []
for line in sys.stdin:
    text = line.strip()
    if text.startswith("programs started: "):
        rest = text[len("programs started: "):].strip()
        programs = [] if rest == "none" else rest.split(", ")
        continue
    if ": " not in text:
        continue
    path, counts = text.split(": ", 1)
    if not path.startswith("/"):
        continue
    for pair in counts.split(", "):
        kind, number = pair.split(" ", 1)
        if number.isdigit():
            totals[kind] += int(number)
print(
    "opens={opens} stats={stats} syncs={syncs} listings={listings} programs={programs}".format(
        opens=totals["opens"],
        stats=totals["stats"],
        syncs=totals["syncs"],
        listings=totals["listings"],
        programs=len(programs),
    )
)
