# Recomputes the record's and the proposal's figures from the round's measurement files, read only.
import collections
import glob
import os
import re
import sys

KEEP = "/home/user/temp/agent/troubleshooting-homes-hourly-snapshots-hold-what-rounds-write-and-delete-so-one-evening-took-287-gib-of-free-space-scratch/keep"
GIB = 1073741824
IMAGE = 3966238720


def gib(value: float) -> str:
    return f"{value / GIB:.2f}"


def du_lines(name: str):
    rows = []
    with open(os.path.join(KEEP, name), encoding="utf-8", errors="replace") as handle:
        for line in handle:
            size, _, path = line.rstrip("\n").partition("\t")
            if size.isdigit():
                rows.append((int(size), path))
    return rows


print("== worktrees place, total line of each du (bytes, GiB)")
for label, name in [("19:00", "du-worktrees-at-autosnap_2026-11-30_00:00:00_hourly.tsv"),
                    ("20:00", "du-worktrees-at-autosnap_2026-11-30_01:00:30_hourly.tsv"),
                    ("23:00", "du-worktrees-at-autosnap_2026-11-30_04:00:03_hourly.tsv"),
                    ("live", "du-worktrees-live.tsv")]:
    rows = du_lines(name)
    total = [r for r in rows if r[1].endswith("/worktrees")]
    print(label, total[0][0], gib(total[0][0]), "entries", len(rows) - 1, "sum of entries", gib(sum(r[0] for r in rows if not r[1].endswith('/worktrees'))))

print("== temp/agent total line at each hour")
for label, stem in [("19:00", "00:00:00"), ("20:00", "01:00:30"), ("21:00", "02:00:01"), ("22:00", "03:00:00"),
                    ("23:00", "04:00:03"), ("00:00", "05:00:07"), ("01:00", "06:00:02")]:
    rows = du_lines(f"du-temp-agent-at-autosnap_2026-11-30_{stem}_hourly.tsv")
    total = [r for r in rows if r[1].endswith("/user/temp/agent")]
    print(label, total[0][0], gib(total[0][0]))

print("== whole home du depth 3")
for label, stem in [("20:00", "01:00:30"), ("00:00", "05:00:07")]:
    rows = du_lines(f"du-whole-home-depth3-at-autosnap_2026-11-30_{stem}_hourly.tsv")
    by = {r[1].replace(f"/home/.zfs/snapshot/autosnap_2026-11-30_{stem}_hourly", ""): r[0] for r in rows}
    total = by.get("/") or by.get("")
    user = by.get("/user")
    mono = by.get("/user/Monochromatic")
    temp = by.get("/user/temp")
    work = by.get("/user/Monochromatic/.claude/worktrees")
    others = user - mono - temp
    print(label, "root", gib(total), "user", gib(user), "mono", gib(mono), "worktrees", gib(work) if work else None,
          "temp", gib(temp), "user minus mono minus temp", gib(others), "root minus user", gib(total - user))

print("== the 68 entrants at 19:00 to 20:00")
sizes = {}
with open(os.path.join(KEEP, "names-2000.tsv"), encoding="utf-8") as handle:
    for line in handle:
        name, _, size = line.rstrip("\n").partition("\t")
        if size.isdigit():
            sizes[name] = int(size)
entrants = [line.rstrip("\n") for line in open(os.path.join(KEEP, "entrants-1900-to-2000.tsv"), encoding="utf-8")]
staging = [n for n in entrants if n.startswith(".cli-git-worktree-copy-")]
others = [n for n in entrants if not n.startswith(".cli-git-worktree-copy-")]
missing = [n for n in entrants if n not in sizes]
print("entrants", len(entrants), "staging", len(staging), "others", len(others), "without a size in names-2000", len(missing))
total_e = sum(sizes[n] for n in entrants if n in sizes)
total_s = sum(sizes[n] for n in staging if n in sizes)
total_o = sum(sizes[n] for n in others if n in sizes)
print("entrants total", gib(total_e), "staging", gib(total_s), "mean", gib(total_s / max(1, len(staging))),
      "others", gib(total_o), "mean", gib(total_o / max(1, len(others))))
ranked = sorted(((sizes[n], n) for n in others if n in sizes), reverse=True)[:3]
for size, name in ranked:
    print("largest", gib(size), name[:60])
with_image = [n for n in others if sizes.get(n, 0) > 3.0 * GIB]
print("others over 3 GiB (carry the image, by size)", len(with_image), "mean of those", gib(sum(sizes[n] for n in with_image) / max(1, len(with_image))))
print("others under 3 GiB", len([n for n in others if sizes.get(n, 0) <= 3.0 * GIB]), "their sum", gib(sum(sizes[n] for n in others if sizes.get(n, 0) <= 3.0 * GIB)))
staging_with_image = [n for n in staging if sizes.get(n, 0) > 3.0 * GIB]
print("staging folders over 3 GiB", len(staging_with_image), "their sum", gib(sum(sizes[n] for n in staging_with_image)))
print("staging folders under 3 GiB", len(staging) - len(staging_with_image), "their sum", gib(sum(sizes[n] for n in staging if sizes.get(n, 0) <= 3.0 * GIB)))

print("== scratch folders, growth per top-level folder per hour")
series = []
for stem in ["00:00:00", "01:00:30", "02:00:01", "03:00:00", "04:00:03"]:
    table = {}
    with open(os.path.join(KEEP, f"scratch-{stem}.tsv"), encoding="utf-8", errors="replace") as handle:
        for line in handle:
            name, _, size = line.rstrip("\n").partition("\t")
            if size.strip().isdigit():
                table[name] = int(size)
    series.append(table)
    print(stem, "folders", len(table), "sum", gib(sum(table.values())))
for index in range(1, len(series)):
    grew = sorted(((series[index].get(n, 0) - series[index - 1].get(n, 0), n) for n in series[index]), reverse=True)[:3]
    print("hour", index, [(gib(g), n[:40]) for g, n in grew])
    shrank = sorted(((series[index].get(n, 0) - series[index - 1].get(n, 0), n) for n in series[index - 1]))[:1]
    print("   largest shrink", [(gib(g), n[:40]) for g, n in shrank])
biggest = sorted(((v, n) for n, v in series[-1].items()), reverse=True)[:3]
print("largest scratch folders at 00:00 snapshot", [(gib(v), n[:50]) for v, n in biggest])

print("== arithmetic of the documents")
copies = 48
print("48 x image bytes", copies * IMAGE, "GiB", f"{copies * IMAGE / GIB:.4f}", "GB", f"{copies * IMAGE / 1e9:.2f}")
print("31 x image GiB", f"{31 * IMAGE / GIB:.3f}", "GB", f"{31 * IMAGE / 1e9:.3f}")
print("25 x image GiB", f"{25 * IMAGE / GIB:.4f}")
print("287.23 - 177.3 =", f"{287.23 - 177.3:.2f}", " 287.23 - 177.2986 =", f"{287.23 - copies * IMAGE / GIB:.2f}")
print("1524.10 - 1236.87 =", f"{1524.10 - 1236.87:.2f}")
print("177.3 / 287.23 =", f"{177.3 / 287.23 * 100:.2f}", " 177.3 / 646.10 =", f"{177.3 / 646.10 * 100:.2f}")
print("written sum", f"{281.96 + 151.19 + 76.61 + 136.34:.2f}", " used sum", f"{76.07 + 29.00 + 30.72 + 107.95:.2f}")
print("338.71 / 646.10 =", f"{338.71 / 646.10 * 100:.2f}", " 4.37 / 646.10 =", f"{4.37 / 646.10 * 100:.3f}", " 271.0 / 281.96 =", f"{271.0 / 281.96 * 100:.2f}")
print("646.10 - 177.3 =", f"{646.10 - 177.3:.2f}")
measured_allocated_per_copy = 3740114944
print("48 x measured allocated per copy (record control)", f"{copies * measured_allocated_per_copy / GIB:.2f} GiB", f"{copies * measured_allocated_per_copy / GIB / 287.23 * 100:.1f} percent of 287.23")
print("my measurement allocated +3744153600 x 48", f"{copies * 3744153600 / GIB:.2f} GiB", f"{copies * 3744153600 / GIB / 287.23 * 100:.1f} percent")
print("difference 1 - 59 - 11 :", 59 - 11, "; hourly deltas", [42 - 11, 56 - 42, 53 - 56, 59 - 53])
print("pool identity: 5819803975680 - 3461553848320 =", 5819803975680 - 3461553848320, " vs allocated 2367952723968 ratio", f"{(5819803975680 - 3461553848320) / 2367952723968:.5f}")
