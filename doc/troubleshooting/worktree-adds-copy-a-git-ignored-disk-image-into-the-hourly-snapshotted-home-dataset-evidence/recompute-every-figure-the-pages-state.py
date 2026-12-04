# Recompute every figure the record and the proposal state, from this folder alone,
# printing for each figure the rows of the files it comes from.
# Nothing here reads a snapshot folder: the per-snapshot rows below are files taken earlier.
# Run: python3 recompute-every-figure-the-pages-state.py
import os

EVID = os.path.dirname(os.path.abspath(__file__))
GIB = 1073741824
GB = 1000000000
IMAGE = 3966238720           # the disk image's apparent size, bytes
COST_CONTROL = 3740114944    # `allocated` given back by the control's deletion
COST_GATE_READ = 3744153600  # `allocated` taken by the gate read's own copy

WORKTREES = [
    ("19:00", "du-worktrees-at-autosnap_2026-11-30_00-00-00_hourly.tsv"),
    ("20:00", "du-worktrees-at-autosnap_2026-11-30_01-00-30_hourly.tsv"),
    ("23:00", "du-worktrees-at-autosnap_2026-11-30_04-00-03_hourly.tsv"),
    ("live 02:35:56", "du-worktrees-live.tsv"),
]
SCRATCH = ["00:00:00", "01:00:30", "02:00:01", "03:00:00", "04:00:03"]
SCRATCH_LOCAL = ["19:00", "20:00", "21:00", "22:00", "23:00"]


def gib(v):
    return f"{v / GIB:.2f}"


def rows(name):
    out = []
    with open(os.path.join(EVID, name), encoding="utf-8", errors="replace") as h:
        for line in h:
            size, _, path = line.rstrip("\n").partition("\t")
            if size.isdigit():
                out.append((int(size), path))
    return out


def table(name):
    out = {}
    with open(os.path.join(EVID, name), encoding="utf-8", errors="replace") as h:
        for line in h:
            key, _, size = line.rstrip("\n").partition("\t")
            if size.strip().isdigit():
                out[key] = int(size)
    return out


print("== the worktrees place, from the du files (row ending /worktrees, and its entries)")
place = {}
for label, name in WORKTREES:
    rs = rows(name)
    total = [r for r in rs if r[1].endswith("/worktrees")][0][0]
    place[label] = total
    print(f"   {label:14s} total {total} = {gib(total)} GiB; entries {len(rs) - 1}")
print(f"   growth 19:00 to 23:00: {place['23:00'] - place['19:00']} = "
      f"{gib(place['23:00'] - place['19:00'])} GiB")
print(f"   net change 23:00 to the live du: {place['23:00'] - place['live 02:35:56']} = "
      f"{gib(place['23:00'] - place['live 02:35:56'])} GiB")

print("== the whole of home, from the two reduced whole-home du files")
whole = {}
for label, stem in [("20:00", "01:00:30"), ("00:00", "05:00:07")]:
    rs = rows(f"du-whole-home-depth3-at-autosnap_2026-11-30_{stem.replace(':', '-')}_hourly.tsv")
    by = {r[1].replace(f"/home/.zfs/snapshot/autosnap_2026-11-30_{stem}_hourly", ""): r[0] for r in rs}
    whole[label] = by
    other = by["/user"] - by["/user/Monochromatic"] - by["/user/temp"]
    print(f"   {label}: home folder {by['/user']} = {gib(by['/user'])} GiB;"
          f" Monochromatic {gib(by['/user/Monochromatic'])};"
          f" temp {gib(by['/user/temp'])}; temp/agent {gib(by['/user/temp/agent'])};"
          f" other folders {other} = {gib(other)} GiB")
print(f"   the home folder's own content fell {whole['00:00']['/user'] - whole['20:00']['/user']} = "
      f"{gib(whole['00:00']['/user'] - whole['20:00']['/user'])} GiB between 20:00 and 00:00")

print("== the scratch place, summed per folder from the five scratch files")
scratch = {}
for label, stem in zip(SCRATCH_LOCAL, SCRATCH):
    t = table(f"scratch-{stem.replace(':', '-')}.tsv")
    scratch[label] = t
    print(f"   {label}: {sum(t.values())} = {gib(sum(t.values()))} GiB over {len(t)} folders")
print(f"   growth 19:00 to 23:00: {sum(scratch['23:00'].values()) - sum(scratch['19:00'].values())} = "
      f"{gib(sum(scratch['23:00'].values()) - sum(scratch['19:00'].values()))} GiB")
print(f"   at 00:00, from the whole-home file's temp/agent row: "
      f"{gib(whole['00:00']['/user/temp/agent'])} GiB")

print("== what the evening's snapshots hold in scratch that the 23:00 tree does not, per folder")
names = set().union(*[set(t) for t in scratch.values()])
last = scratch["23:00"]
held = sum(max(t.get(n, 0) for t in scratch.values()) - last.get(n, 0)
           for n in names if max(t.get(n, 0) for t in scratch.values()) > last.get(n, 0))
gross = 0
for i in range(1, len(SCRATCH)):
    prev, cur = scratch[SCRATCH_LOCAL[i - 1]], scratch[SCRATCH_LOCAL[i]]
    for n in cur:
        d = cur[n] - prev.get(n, 0)
        if d > 0:
            gross += d
print(f"   held at the peak of a snapshot and absent or smaller at 23:00: {held} = {gib(held)} GiB"
      " (a floor: churn inside a folder that ends the window the same size is invisible)")
print(f"   gross folder-hour growth 19:00 to 23:00: {gross} = {gib(gross)} GiB,"
      f" {gross / GIB / 646.10 * 100:.2f} percent of the 646.10 GiB")
print("   the five folders that held most:")
for d, n in sorted(((max(t.get(n, 0) for t in scratch.values()) - last.get(n, 0), n) for n in names),
                   reverse=True)[:5]:
    if d > 0:
        print(f"      {gib(d):>7s} GiB  {n}")

print("== the largest growth of one scratch folder in one hour of the window")
for i in range(1, len(SCRATCH)):
    prev, cur = scratch[SCRATCH_LOCAL[i - 1]], scratch[SCRATCH_LOCAL[i]]
    growth = sorted(((cur[n] - prev.get(n, 0), n) for n in cur), reverse=True)[:3]
    print(f"   the hour to {SCRATCH_LOCAL[i]}: " +
          "; ".join(f"{gib(d)} GiB {n[:60]}" for d, n in growth))

print("== the 68 entries that appeared in the worktrees place, 19:00 to 20:00")
sizes = table("names-2000.tsv")
entrants = [l.rstrip("\n") for l in open(os.path.join(EVID, "entrants-1900-to-2000.tsv"),
                                        encoding="utf-8")]
staging = [n for n in entrants if n.startswith(".cli-git-worktree-copy-")]
rounds = [n for n in entrants if not n.startswith(".cli-git-worktree-copy-")]
print(f"   entries {len(entrants)}; staging {len(staging)}; round-named {len(rounds)}")
print(f"   all entrants {sum(sizes[n] for n in entrants)} = {gib(sum(sizes[n] for n in entrants))} GiB")
print(f"   staging {gib(sum(sizes[n] for n in staging))} GiB, mean "
      f"{gib(sum(sizes[n] for n in staging) / len(staging))} GiB over {len(staging)}")
print(f"   round-named {gib(sum(sizes[n] for n in rounds))} GiB, mean "
      f"{gib(sum(sizes[n] for n in rounds) / len(rounds))} GiB over {len(rounds)}")
over_image = [n for n in rounds if sizes[n] > 3 * GIB]
print(f"   round-named entries over 3 GiB (the ones that carry the image): {len(over_image)},"
      f" {gib(sum(sizes[n] for n in over_image))} GiB, mean "
      f"{gib(sum(sizes[n] for n in over_image) / len(over_image))} GiB")
print("   the three largest round-named entries:")
for s, n in sorted(((sizes[n], n) for n in rounds), reverse=True)[:3]:
    print(f"      {gib(s):>7s} GiB  {n[:70]}")
print(f"   31 images by apparent size: {31 * IMAGE} bytes = {31 * IMAGE / GB:.3f} GB = "
      f"{gib(31 * IMAGE)} GiB")
print(f"   round-named entries over 3 GiB less the 31 images: "
      f"{gib(sum(sizes[n] for n in over_image) - 31 * IMAGE)} GiB; staging "
      f"{gib(sum(sizes[n] for n in staging))} GiB; together "
      f"{gib(sum(sizes[n] for n in over_image) - 31 * IMAGE + sum(sizes[n] for n in staging))} GiB")

print("== the hour 19:00 to 20:00, against the snapshot's own written")
written_2000 = 281.96
grew = (place["20:00"] - place["19:00"]) / GIB
print(f"   the place grew {grew:.2f} GiB; {grew / written_2000 * 100:.1f} percent of {written_2000} GiB")

print("== the four evening snapshots' written and used, as the committed zfs read recorded them")
# Values read on this machine at 2026-11-30T04:02:43-05:00 and at 2026-11-30T06:42:09-05:00;
# the two readings are in zfs-readings-of-2026-11-30.txt beside this script.
WRITTEN_0403 = {"20:00:30": 302805205504, "21:00:01": 162355773440, "22:00:00": 82263461888,
                "23:00:03": 146396258304}
print("   see zfs-readings-of-2026-11-30.txt; this script does not read zfs itself")

print("== the fall, and what is not divided into it")
print(f"   {1524.10} - {1236.87} = {1524.10 - 1236.87:.2f} GiB")
print(f"   one copy measured twice: control {COST_CONTROL} bytes, gate read {COST_GATE_READ} bytes;"
      f" {abs(COST_GATE_READ - COST_CONTROL) / COST_CONTROL * 100:.2f} percent apart")
print(f"   the apparent size {IMAGE} bytes = {gib(IMAGE)} GiB = {IMAGE / GB:.2f} GB")
for n in (48, 95, 101):
    print(f"   {n} x the smaller measured cost = {n * COST_CONTROL} = {gib(n * COST_CONTROL)} GiB")
print(f"   95 x the larger measured cost = {95 * COST_GATE_READ} = {gib(95 * COST_GATE_READ)} GiB")
print(f"   48 x the apparent size = {48 * IMAGE} = {gib(48 * IMAGE)} GiB,"
      f" {48 * IMAGE / GIB / 646.10 * 100:.1f} percent of 646.10")

print("== the two shares this page can state, each gross against gross")
print(f"   worktrees place growth / 646.10 = {338.71 / 646.10 * 100:.1f} percent")
print(f"   scratch place growth / 646.10 = {4.37 / 646.10 * 100:.3f} percent")
print(f"   held scratch / 646.10 = {gib(held)} / 646.10 = "
      f"{float(gib(held)) / 646.10 * 100:.2f} percent")

print("== the pool identity, from the sampler's 02:12:19 row")
sample = os.path.join(EVID, "dataset-and-pool-samples.tsv")
samples = {}
with open(sample, encoding="utf-8", errors="replace") as h:
    for line in h:
        fields = line.rstrip("\n").split("\t")
        if len(fields) == 4:
            when, place, prop, value = fields
        else:
            continue
        if value.isdigit():
            samples.setdefault(when, {})[(place, prop)] = int(value)
first = min(samples)
row = samples[first]
leaves = [d for (d, p) in row if p == "used" and
          d not in ("zpcachyos", "zpcachyos/ROOT", "zpcachyos/ROOT/cos", "zpcachyos/nosnap")]
all_sets = [d for (d, p) in row if p == "used"]
leaf_sum = sum(row[(d, "used")] for d in leaves)
all_sum = sum(row[(d, "used")] for d in all_sets)
allocated = row[("POOL", "allocated")]
saved = row[("POOL", "bclonesaved")]
print(f"   the first sample is {first}; it holds {len(all_sets)} datasets, {len(leaves)} of them leaves")
print(f"   leaf sum of used {leaf_sum}; sum over all {len(all_sets)} datasets {all_sum}")
print(f"   allocated {allocated}; bclonesaved {saved}")
print(f"   leaf sum minus bclonesaved = {leaf_sum - saved};"
      f" against allocated {allocated} that is"
      f" {abs(leaf_sum - saved - allocated) / allocated * 100:.2f} percent apart")

print("== the two six-minute windows the record quotes, from the same file")
for a, b in (("2026-11-30T02:34:42-05:00", "2026-11-30T02:40:43-05:00"),
             ("2026-11-30T02:24:42-05:00", "2026-11-30T02:30:42-05:00"),
             ("2026-11-30T02:24:42-05:00", "2026-11-30T02:26:42-05:00")):
    x, y = samples[a], samples[b]
    delta = {k: y[k] - x[k] for k in x if k in y}
    print(f"   {a[11:19]} to {b[11:19]}")
    print(f"      allocated {delta[('POOL', 'allocated')]} = {gib(delta[('POOL', 'allocated')])} GiB;"
          f" bclonesaved {delta[('POOL', 'bclonesaved')]} = {gib(delta[('POOL', 'bclonesaved')])} GiB")
    for prop in ("used", "referenced", "usedbysnapshots"):
        d = delta.get(("zpcachyos/ROOT/cos/home", prop))
        print(f"      home {prop} {d} = {gib(d)} GiB")
    d = delta.get(("zpcachyos/nosnap/cargo-build", "used"))
    print(f"      cargo-build used {d} = {gib(d)} GiB")
    pair = delta[("zpcachyos/ROOT/cos/home", "used")] + d - delta[("POOL", "bclonesaved")]
    print(f"      the two datasets' growth less bclonesaved growth = {gib(pair)} GiB")

print("== the image files caught by the evening's snapshots, from the gate read's recount")
with open(os.path.join(EVID, "gate-read-recount-of-the-image-copies-output.txt"),
          encoding="utf-8") as h:
    for line in h:
        print("   " + line.rstrip("\n"))
