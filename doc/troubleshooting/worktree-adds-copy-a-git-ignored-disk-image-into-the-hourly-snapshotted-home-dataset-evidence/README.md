# Readings and one review behind the record and its proposal

Every file here was produced by a command run on this machine on 2026-11-30,
and each is named for what it holds.
The record beside this folder is
`../worktree-adds-copy-a-git-ignored-disk-image-into-the-hourly-snapshotted-home-dataset.md`;
the proposal it answers is
`../../planning/where-round-worktrees-and-round-scratch-should-keep-their-bulk-data-so-home-s-hourly-snapshots-do-not-hold-it.md`.

Nothing here is a decision.
The owner declares completion of the pages,
and the questions the proposal ends on are the owner's to answer.

## The gate read and the measurements it took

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
  `~/temp/agent`'s folders at each hour,
  from which the per-round scratch growth is computed.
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
