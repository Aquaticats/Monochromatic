# Recounts the disk-image copies in every hourly snapshot of the home dataset that still exists:
# worktree entries and the wrapper's staging folders, by inode and size. Metadata reads only (stat), no du.
import os

ROOT = "/home/.zfs/snapshot"
PLACE = "user/Monochromatic/.claude/worktrees"
IMAGE_IN_WORKTREE = "package/vm-builder/cli/output/qcow2/disk.qcow2"
IMAGE_IN_STAGE = "payload/" + IMAGE_IN_WORKTREE
FULL = 3966238720
SNAPSHOTS = [
    ("19:00", "autosnap_2026-11-30_00:00:00_hourly"),
    ("20:00", "autosnap_2026-11-30_01:00:30_hourly"),
    ("21:00", "autosnap_2026-11-30_02:00:01_hourly"),
    ("22:00", "autosnap_2026-11-30_03:00:00_hourly"),
    ("23:00", "autosnap_2026-11-30_04:00:03_hourly"),
    ("00:00", "autosnap_2026-11-30_05:00:07_hourly"),
    ("01:00", "autosnap_2026-11-30_06:00:02_hourly"),
    ("02:00", "autosnap_2026-11-30_07:00:00_hourly"),
    ("03:00", "autosnap_2026-11-30_08:00:04_hourly"),
]
seen = {}
per_snapshot = {}
for label, snapshot in SNAPSHOTS:
    place = os.path.join(ROOT, snapshot, PLACE)
    entries = sorted(os.listdir(place))
    worktrees = {}
    stages = {}
    for entry in entries:
        staged = entry.startswith(".cli-git-worktree-copy-")
        path = os.path.join(place, entry, IMAGE_IN_STAGE if staged else IMAGE_IN_WORKTREE)
        try:
            status = os.stat(path)
        except OSError:
            continue
        (stages if staged else worktrees)[entry] = (status.st_ino, status.st_size, status.st_nlink)
    per_snapshot[label] = (len(entries), worktrees, stages)
    for table in (worktrees, stages):
        for entry, (inode, size, links) in table.items():
            seen.setdefault(inode, []).append((label, entry, size))
    full_w = sum(1 for v in worktrees.values() if v[1] == FULL)
    part_s = sum(1 for v in stages.values() if v[1] != FULL)
    full_s = sum(1 for v in stages.values() if v[1] == FULL)
    sizes_w = sorted({v[1] for v in worktrees.values()})
    print(f"{label} entries {len(entries)} worktree images {len(worktrees)} (full size {full_w}; sizes seen {sizes_w}) "
          f"staging folders with an image {len(stages)} (full {full_s}, partial {part_s}) distinct inodes {len({v[0] for v in list(worktrees.values()) + list(stages.values())})}")

first = {}
for inode, rows in seen.items():
    first[inode] = rows[0][0]
labels = [label for label, _ in SNAPSHOTS]
at_1900 = {inode for inode, rows in seen.items() if any(r[0] == "19:00" for r in rows)}
window = {inode for inode, rows in seen.items() if any(r[0] in ("20:00", "21:00", "22:00", "23:00") for r in rows)}
new_in_window = window - at_1900
print("distinct image files (by inode) caught by the 20:00 to 23:00 snapshots and not in the 19:00 snapshot:", len(new_in_window))
new_full = [i for i in new_in_window if any(r[2] == FULL for r in seen[i])]
print("   of them seen at full size in at least one snapshot:", len(new_full))
print("   of them seen only in a staging folder and only partial:", len(new_in_window) - len(new_full))
gone_by_2300 = [i for i in at_1900 if not any(r[0] == "23:00" for r in seen[i])]
print("images in the 19:00 snapshot and absent at 23:00:", len(gone_by_2300))
print("net at 23:00 minus 19:00, worktrees only:", len(per_snapshot['23:00'][1]) - len(per_snapshot['19:00'][1]))
by_first = {}
for inode in new_in_window:
    by_first.setdefault(first[inode], []).append(inode)
print("first seen at", {k: len(v) for k, v in sorted(by_first.items())})
survivors_after_2300 = [i for i in new_in_window if any(r[0] in ("00:00", "01:00", "02:00", "03:00") for r in seen[i])]
print("of the new ones, still standing at some snapshot after 23:00:", len(survivors_after_2300))
# images that appear in a snapshot after 23:00 that were in no snapshot before: created after 23:00 or in flight at 23:00
after = {inode for inode, rows in seen.items() if any(r[0] in ("00:00", "01:00", "02:00", "03:00") for r in rows)} - window - at_1900
print("images first seen in a snapshot after 23:00 (created after the 23:00 snapshot):", len(after))

print("== breakdown of the new image files (by inode)")
kinds = {"worktree only": 0, "staging only": 0, "staging then worktree (same inode)": 0}
stage_labels = {}
for inode in new_in_window:
    in_worktree = any(r[1].startswith(".cli-git-worktree-copy-") is False for r in seen[inode])
    in_stage = any(r[1].startswith(".cli-git-worktree-copy-") for r in seen[inode])
    key = "staging then worktree (same inode)" if in_worktree and in_stage else ("worktree only" if in_worktree else "staging only")
    kinds[key] += 1
print(kinds)
only_stage_full = [i for i in new_in_window if all(r[1].startswith('.cli-git-worktree-copy-') for r in seen[i]) and any(r[2] == FULL for r in seen[i])]
print("staging-only files seen at full size:", len(only_stage_full))
only_stage_part = [i for i in new_in_window if all(r[1].startswith('.cli-git-worktree-copy-') for r in seen[i]) and all(r[2] != FULL for r in seen[i])]
print("staging-only files seen only partial:", len(only_stage_part))
worktree_new = [i for i in new_in_window if any(not r[1].startswith('.cli-git-worktree-copy-') for r in seen[i])]
print("new files that stand in a worktree in some snapshot:", len(worktree_new))
# distinct worktree names, whichever inode
names = {}
for label, (count, worktrees, stages) in per_snapshot.items():
    for entry in worktrees:
        names.setdefault(entry, []).append(label)
names_1900 = {e for e, ls in names.items() if "19:00" in ls}
names_window = {e for e, ls in names.items() if any(l in ("20:00", "21:00", "22:00", "23:00") for l in ls)}
print("distinct worktree names with an image in the 20:00 to 23:00 snapshots and not in the 19:00 one:", len(names_window - names_1900))
print("distinct worktree names with an image in the 19:00 snapshot:", len(names_1900))
# staging entries that stood in more than one snapshot (left behind)
stage_names = {}
for label, (count, worktrees, stages) in per_snapshot.items():
    for entry in stages:
        stage_names.setdefault(entry, []).append(label)
multi = {e: ls for e, ls in stage_names.items() if len(ls) > 1}
print("staging folders with an image that stood in two or more snapshots:", len(multi), "of", len(stage_names))
longest = sorted(multi.items(), key=lambda kv: -len(kv[1]))[:3]
print([(e[-12:], ls) for e, ls in longest])
