# ZFS ignored-copy memory bound measured against its parent on a guest

Status:
unapproved and non-final.
Written by Claude on 2026-12-25 from a measurement run;
no owner acceptance is cited.
What is done:
the built wrapper of `9d68f9d407f4` and of `156bc4b9e5f` were measured on one rented ZFS guest
over a file-backed pool with `recordsize=32K` and `compression=zstd-3`,
on a tree of about 197,342 ignored files shaped like the incident of 2026-12-25.
What is open:
the change is not worth keeping as measured,
because memory was not lower than its parent's,
the add cost roughly seventy more seconds,
and a 200-file add lost about ten milliseconds.
The raw logs and samples are in the run's keep folder.

## Fixture and proof of route

The guest was a Google Cloud machine of 16 vCPUs and 32 GiB of RAM with the prepared OpenZFS 2.4.4
module and userspace,
kernel release `7.0.0-1022-gcp`.
Both wrappers were built in the guest with all 16 processors,
from the pushed source trees of `9d68f9d407f4f8ffe42d8df6e288bcc6b220ca80` and `156bc4b9e5f`,
each into a target folder of its own.
The pool was `fillzfs` on a 20 GiB file,
`recordsize=32K`,
`compression=zstd-3`,
`atime=off`.
Its ignored tree held 197,342 files of 564,
8,722,
43,308,
385,206 and 9,266,762 bytes in the
incident's counts (133,229,
36,932,
18,099,
6,439 and 2,643),
26.22 GiB logical,
written from a 4 KiB random seed so every 32 KiB block stayed above the embedded limit.
Before the arms,
cloning that tree into a seed folder filled the block reference table.
Every arm ran `git worktree add --detach` with the wrapper from a linked worktree of the fixture
repository (`/mnt/fillzfs/src`),
so the route copied ignored files one by one.
Every arm's wrapper log held the ladder line ending `clone: None` and the stage line
`[worktreeCopyStage] staged 197548 entries (...) in ...`,
and no arm took the snapshot line.
Before each arm the pool was exported and imported,
the previous copy was removed and its rounds
settled;
the pool's caches therefore started each arm at a settled point.

## The BRT counter and its positive control

The table entries were read from `/proc/spl/kstat/zfs/brtstats`,
as the sum of `addref_entry_on_disk` and `addref_entry_not_on_disk`,
sampled every 25 ms with
`/proc/spl/kstat/zfs/fillzfs/txgs`.
Cloning the whole tree into the seed moved the counter from 0 to 163,182,
and every full-tree arm moved it by 1,031,596.
A separate single 8 MiB `FICLONE` after seeding moved `zpool get -H -p -o value bcloneused`
by 8,388,608 bytes,
while that one clone left the addref counter unchanged;
the addref counter is therefore cited only from the whole-tree controls and arms,
and `bcloneused` is the property that moved on the single-clone control.
The txgs record holds the last 100 rounds;
no arm could drop a row through its 100-row window,
and the changed rows form contiguous txg numbers.

## Six full-tree arms

Parent,
change,
parent,
change,
parent,
change,
each with 197,342 ignored files.
Values are add seconds,
write rounds with positive `stime`,
longest round in seconds,
most addref entries added between two rounds,
Slab start/max/delta in KiB,
and ARC start/max/delta in bytes.

- `big-parent-1`:
  21.601 s,
  10 rounds,
  longest 4.277 s,
  690,803 entries,
  Slab 643,964 / 3,378,312 / +2,734,348 KiB,
  ARC 4,570,864 / 1,610,206,096 / +1,605,635,232 B.
- `big-change-1`:
  90.950 s,
  23 rounds,
  longest 1.774 s,
  143,714 entries,
  Slab 766,292 / 3,908,780 / +3,142,488 KiB,
  ARC 6,078,384 / 1,867,766,720 / +1,861,688,336 B.
- `big-parent-2`:
  22.108 s,
  10 rounds,
  longest 4.347 s,
  691,652 entries,
  Slab 863,200 / 3,541,632 / +2,678,432 KiB,
  ARC 7,552,320 / 1,613,230,472 / +1,605,678,152 B.
- `big-change-2`:
  91.345 s,
  23 rounds,
  longest 1.885 s,
  139,069 entries,
  Slab 881,408 / 3,970,920 / +3,089,512 KiB,
  ARC 8,271,648 / 1,866,325,968 / +1,858,054,320 B.
- `big-parent-3`:
  20.710 s,
  10 rounds,
  longest 4.045 s,
  691,935 entries,
  Slab 944,820 / 3,605,668 / +2,660,848 KiB,
  ARC 9,707,184 / 1,617,408,712 / +1,607,701,528 B.
- `big-change-3`:
  90.975 s,
  23 rounds,
  longest 1.794 s,
  142,908 entries,
  Slab 961,512 / 3,998,188 / +3,036,676 KiB,
  ARC 10,958,656 / 1,874,039,944 / +1,863,081,288 B.

The change's log prints a line for a skipped pause only and no line for a waited pause;
none of the six arms printed a skipped-pause line.
Its pauses were therefore measured outside the log,
from the 100 ms `hrtimer_nanosleep` states of
the main thread and the 5 s gaps in BRT addref increments,
which agreed on thirteen pauses per arm:
the three change arms paused 64.51 s,
64.45 s and 64.44 s in total,
with longest pauses 5.81 s,
5.83 s and 5.70 s.
The log's own `copy by 8 workers` figure was about 73.8 s of the roughly 87 s staging time.

### The threshold did not reduce BRT entries on the built wrapper

Every full-tree arm,
parent or change,
added exactly 1,031,596 BRT entries.
The parent's stage line reports `197342 cloned under a stamp`;
the change's reports `27181 cloned under a stamp`,
so the 170,161 files filled by their bytes still added their table entries.
That matches Linux `std::io::copy` using `copy_file_range`,
which ZFS answers through
`zfs_clone_range`;
this cause is inferred from the matching totals and is not traced.
The portion pause did bound entries per round,
from 690,803 to 691,935 on the parent to 139,069 to 143,714 on the change,
because the first portion containing those byte-filled files spread over several rounds.

## Two hundred ignored files, five turns per arm

Times in seconds:
parent:
0.046,
0.045,
0.045,
0.046,
0.044 (spread 0.002);
change:
0.055,
0.053,
0.056,
0.054,
0.056 (spread 0.003).
No arm paused,
and every arm cloned 200 files on the parent and 40 on the change.
The change was 8 to 12 ms slower on every turn,
beyond both spreads,
so a small copy did not stay free.

## The change alone at three bound sizes

Each once on the same 197,342-file tree,
all three with the change binary.
The present size is `ZFS_CLONE_PORTION_BLOCK_BOUND = 65536`.

- Quarter bound,
  16384:
  290.483 s,
  60 rounds,
  longest 1.984 s,
  178,855 entries,
  Slab delta +3,111,432 KiB,
  ARC delta +1,862,210,936 B,
  53 pauses in about 269.4 s (about 5.07 s each,
  longest 5.2 s).
- Present bound,
  65536:
  89.922 s,
  22 rounds,
  longest 1.799 s,
  143,711 entries,
  Slab delta +3,024,484 KiB,
  ARC delta +1,862,346,480 B,
  13 pauses in 64.67 s (longest 5.81 s).
- Four times bound,
  262144:
  42.745 s,
  14 rounds,
  longest 1.967 s,
  262,058 entries,
  Slab delta +3,050,076 KiB,
  ARC delta +1,856,949,080 B,
  3 pauses in 14.23 s (longest 5.41 s).

## Verdict

The longest write round is shorter beyond the spread:
the change's longest rounds were 1.774 to 1.885 s against the parent's 4.045 to 4.347 s,
with non-overlapping ranges.
The memory is not lower beyond the spread;
it is higher:
the change's Slab growth was +3,036,676 to +3,142,488 KiB
against the parent's +2,660,848 to +2,734,348 KiB,
and its ARC growth was +1,858,054,320 to +1,863,081,288 B
against the parent's +1,605,635,232 to +1,607,701,528 B,
again with non-overlapping ranges.
The change costs 69.3 to 70.6 more seconds per full-tree add (about 91 s against about 21.5 s)
at the present bound,
and 21 to 22 more seconds even at four times the bound.
A small copy loses time:
about 10 ms more on a 200-file add (0.053 to 0.056 s against 0.044 to 0.046 s).
The change is therefore not worth keeping as measured:
its purpose was lower memory,
memory rose,
it added about a minute to a full copy,
and it slowed a small copy.
The numbers do ask for a larger bound if the change were kept:
four times the bound kept the longest round near 2 s while cutting the pauses from 13 to 3
and the full add from about 91 s to 42.7 s.
No table was added to the module comment because the change is not worth keeping.
