# Readings and two reviews behind the record and its proposal

Every file here was produced by a command run on this machine on 2026-11-30,
and each is named for what it holds.
The record beside this folder is
`../worktree-adds-copy-a-git-ignored-disk-image-into-the-hourly-snapshotted-home-dataset.md`;
the proposal it answers is
`../../planning/where-round-worktrees-and-round-scratch-should-keep-their-bulk-data-so-home-s-hourly-snapshots-do-not-hold-it.md`.

Nothing here is a decision.
The owner declares completion of the pages,
and the one question the proposal ends on is the owner's to answer.

This folder holds no listing of a folder of the home folder that is not this project's.
The whole-home listings were reduced to the rows of `Monochromatic`,
`temp` and `temp/agent`;
the scratch place is here as two totals and a count;
the caches are named by their dataset and not by the folder they mount on;
and no round's scratch folder is named by any file added in the second revision.

## The second gate read, and what the second revision took

- `second-gate-read-of-2026-11-30-a-second-pass-read.md`:
a second read of both pages by a reviewer on Claude Sonnet at 2026-11-30T06:18:19-05:00,
unapproved and not final,
twenty-seven findings.
It is copied here unchanged except for the line breaks this repository's linter asks for;
removing every whitespace character from it and from the file the reviewer wrote gives
identical text of 59,452 characters.
- `recompute-every-figure-the-pages-state.py` and its `-output.txt`:
the second revision's recomputation of every figure both pages state,
reading this folder alone and printing,
  for each figure,
  the row or the list it comes from.
Run it as `python3 recompute-every-figure-the-pages-state.py`;
it takes the folder from its own path and runs from anywhere.
- `zfs-readings-of-2026-11-30.txt`:
the pool,
  dataset and snapshot readings the second revision quotes,
each with the clock time it was taken,
from `zfs list`,
  `zfs get` and `zpool get` only.
The mount point column of the caches is left out of it,
because those are folders of the home folder that are not this project's.
- `prunings-of-home-2026-11-30.txt`:
the journal's pruning lines for the home dataset over 2026-11-29T18:00 to 2026-11-30T06:30,
read with `--since`,
  `--until` and `--lines`,
and the lag each one shows between a snapshot's creation and its pruning.
- `scratch-place-total-of-2026-11-30.txt`:
two totals and a count for the round scratch place at 07:00:45 on 2026-11-30,
with no folder name in it.

## The quotation checker

- `check-the-quotations.ts`:
compares every quotation both pages carry with the file it names,
collapsing each source's line justification to single spaces first.
Run it from the repository root as `node --experimental-strip-types <this folder>/check-the-quotations.ts`;
it reads the journal with `--since`,
  `--until` and `--lines`,
so no read of it is unbounded,
and it runs no `zpool` verb but `get` and `list`.
One quotation comes from OpenZFS's source,
  in a clone of tag `zfs-2.4.4`
that lived under a round's scratch and has expired;
pass that clone's path as the argument to check it,
and the script prints `SKIPPED` for it when it is not passed.

## The first gate read and the measurements it took

- `gate-read-of-2026-11-30-a-second-pass-read.md`:
  a second-pass read of both pages by a reviewer on Claude Sonnet,
  unapproved and not final,
  sixteen findings.
  It is copied here unchanged except for the line breaks this repository's linter asks for;
  removing every whitespace character from both files gives byte-identical text.
- `gate-read-measurement-of-one-copy-output.txt`:
  that read's own copies' readings,
  one 3,966,238,720-byte copy from `zpcachyos/nosnap/user-cache` into the home dataset,
  with `allocated`,
  `bcloneused`,
  `bclonesaved` and home's own counters at six moments.
- `gate-read-measure-one-copy-of-the-image.py`:
  the script that took them.
- `gate-read-recount-of-the-image-copies-output.txt`:
  the count of image files by inode in each home snapshot,
  which is where the record's 101,
  95 and 22 come from.
- `gate-read-recount-the-image-copies-in-each-snapshot.py`:
  the script that took it.
- `gate-read-recompute-output.txt` and `gate-read-recompute-the-records-numbers.py`:
  that read's recomputation of every figure the first version of the record stated,
  including the ones that did not reproduce.
  The script is the first read's own and is kept as it wrote it:
  its input folder is the first round's scratch,
  which has expired and held the unreduced whole-home listings,
  so it does not run here.
  What the pages rest on is `recompute-every-figure-the-pages-state.py` above,
  which reads this folder alone.

## The first round's own measurement files

- `dataset-and-pool-samples.tsv`:
  a two-minute sample from 02:12:19 on 2026-11-30 of five things:
  `zpool get allocated,free,bcloneused,bclonesaved,capacity`,
  of `used`,
  `usedbysnapshots`,
  `referenced` and `written` for every dataset,
  and of every dataset's `nwritten` and `unlinks` from `/proc/spl/kstat/zfs/zpcachyos/objset-*`.
- `du-worktrees-at-autosnap_2026-11-30_00:00:00_hourly.tsv`,
  `du-worktrees-at-autosnap_2026-11-30_01:00:30_hourly.tsv`,
  `du-worktrees-at-autosnap_2026-11-30_04:00:03_hourly.tsv`,
  `du-worktrees-live.tsv`:
  `du --one-file-system --block-size=1 --max-depth=1`,
  run over the worktrees place `~/Monochromatic/.claude/worktrees`,
  at 19:00,
  20:00,
  23:00 and live.
  The snapshot names carry UTC,
  so `00:00:00` is 19:00 local on 2026-11-29.
- `du-whole-home-depth3-at-autosnap_2026-11-30_01:00:30_hourly.tsv` and
  `du-whole-home-depth3-at-autosnap_2026-11-30_05:00:07_hourly.tsv`:
  `/home` at 20:00 and at 00:00:
  the snapshot's root,
  the home folder's total,
  and the rows of `Monochromatic`,
  `temp` and `temp/agent`.
  The two files were first committed as whole listings to depth three;
  on 2026-11-30 the rows of every other folder of the home folder were removed from them,
  because this repository is public and those rows named folders that are not this project's.
  The other folders' total is the home folder's row less the rows of `Monochromatic` and `temp`,
  which is how the record's figure and `gate-read-recompute-the-records-numbers.py` take it.
- `scratch-<snapshot>.tsv`:
  `~/temp/agent`'s folders at each hour of the evening,
  for the five hours 19:00 to 23:00,
  from which the per-round scratch growth and the per-folder hold are computed.
  There is no such file for a later hour:
  an earlier version of the record quoted a 39.30 GiB reading for 01:00,
  no file here holds it,
  and that reading is withdrawn.
- `names-1900.tsv`,
  `names-2000.tsv`,
  `names-2300.tsv`,
  `entrants-1900-to-2000.tsv`:
  the entries of the worktrees place at each hour and the 68 that appeared in the peak hour.
- `find-the-image-copies-in-the-worktrees-2026-11-30T04-12.txt`:
  one `find` under `.claude/worktrees`,
  limited to the image's path,
  at 2026-11-30T04:08:15-05:00,
  the 22 copies that stood then,
  each 3,966,238,720 bytes.

## What the revision of 2026-11-30 took

- `measure-the-move-and-the-worktree-images.ts` and its `-output.txt`:
  every worktree directory's birth time against 2026-11-30T02:54:48-05:00,
  whether it carries a copy of the image,
  and the three stage folders with what they hold.
  That is where the record's "6 worktrees born after the move,
  none carrying the image" comes from.
