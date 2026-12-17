# A second-pass read, unapproved and not final: the free-space record and its proposal

Note 2026-12-16T23:25:58-05:00:
the files under `package/git-policy/cli/src/native` are now under `package/git-policy/cli/src`,
moved 2026-12-08 in `0438c730a8`.
`package/git-policy/cli/src/native/health/sanoid_coverage/decided_coverage.rs` is now `package/git-policy/cli/src/the_doctor_report_of_your_setup/what_the_coverage_check_compares_and_the_corrections_it_writes/decided_coverage.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `d34e934254`.

This is a second-pass read of two pages by a reader who did not write them.
It is unapproved and not final.
The owner declares completion of the pages and decides the questions.
Nothing in the repository and nothing on the pool was changed by this read.
The one write on the machine was a single 3,966,238,720-byte copy under this read's scratch folder,
removed again (finding 5).

Pages read,
whole,
as merged in `b0dcc80a57` (unchanged at `HEAD`,
`git diff --stat b0dcc80a57 HEAD` on both paths is empty):

- the record:
  `doc/troubleshooting/worktree-adds-copy-a-git-ignored-disk-image-into-the-hourly-snapshotted-home-dataset.md`
- the proposal:
  `doc/planning/where-round-worktrees-and-round-scratch-should-keep-their-bulk-data-so-home-s-hourly-snapshots-do-not-hold-it.md`

The round's report and measurement files were read from
`/home/user/temp/agent/troubleshooting-homes-hourly-snapshots-hold-what-rounds-write-and-delete-so-one-evening-took-287-gib-of-free-space-scratch/keep/`
(called `keep/` of the round below).
This read's own files are in `/home/user/temp/agent/gate-read-of-the-free-space-record-and-proposal-2026-11-30/keep/`
(called `review keep/` below).
Times are `-05:00` on 2026-11-30 unless a date is given.

## Summary

Findings by seriousness:
4 block asking the owner,
8 should be fixed before asking,
4 minor,
16 in all.

The central claim,
split in three:

- That a copy of the image from its own dataset into home takes real blocks and is not a clone:
  **measured**,
  once by the round (control,
  record 656 to 686),
  corroborated by the round's own sampler rows,
  and once by this read.
  The record presents that control as the control for the hold and cites it for this claim only in passing (line 351),
  and its stated reason for the claim is wrong (finding 5).
- That 48 copies appeared:
  **not what was measured**.
  48 is a difference of two counts.
  Counted by file in the snapshots,
  101 distinct image files were caught that the 19:00 snapshot did not hold (finding 4).
- That the copies are 61.7 percent of what the pool lost:
  **no such ratio exists** on the figures taken (finding 4).

This read's own measurement (finding 5),
`zpool get -Hp allocated,bcloneused,bclonesaved zpcachyos`,
copy of the image from `~/.cache/monochromatic-dev/vm-builder/output/qcow2/disk.qcow2` into a folder in the home dataset,
with the wrapper's sequence of calls (`FICLONE`,
then a `copy_file_range` loop):

- before the copy,
  03:37:59 (after 15 seconds of nothing,
  to show drift):
  `allocated` 2,400,124,026,880,
  `bcloneused` 23,802,175,488,
  `bclonesaved` 3,495,197,544,448;
- after the copy and a 15-second settle,
  03:38:31:
  `allocated` 2,403,868,180,480 (plus 3,744,153,600),
  `bcloneused` unchanged,
  `bclonesaved` unchanged;
- after the copy and a 30-second settle,
  03:38:46 (the last reading before removal):
  `allocated` 2,404,218,568,704,
  `bcloneused` unchanged,
  `bclonesaved` 3,495,168,462,848;
- after removing the copy and a 15-second settle,
  03:39:01:
  `allocated` 2,400,279,224,320 (minus 3,939,344,384 from the 03:38:46 reading),
  `bcloneused` unchanged,
  `bclonesaved` 3,495,141,195,776.

The questions cannot go to the owner as they stand (findings 1,
2 and 3).

## Findings that block asking the owner

### Finding 1: the image was moved at 02:54:48, and neither page says so; question 1 is answered by events

Seriousness:
blocks asking the owner.

Where:
the record,
lines 204 to 239 ("Each worktree carries a copy of a git-ignored disk image") and 587 to 633 ("How to see it again");
the proposal,
lines 45 to 88 (Option 1),
272 to 296 (Option 6),
391 to 396 (ranking reason for 1 above 2) and 430 to 432 (question 1).

What is wrong:
the record says in the present tense that `~/Monochromatic/package/vm-builder/cli/output` is a mounted dataset "holding `qcow2/disk.qcow2`,
3,966,238,720 bytes" and that a worktree's copy "puts the image into the worktree".
Question 1 asks whether the image "is read from the checkout's mount or the cache folder",
so that the folder "is an empty folder in a worktree".
None of that describes the machine since 02:54:48.
The pages were written before the move (last commit `94bdbc4ca4` at 02:49:19) and merged after it (03:04:20),
and a search of both pages for the move finds nothing:
`rg -n -i 'moved|02:54|no longer|now empty'` on the record gives only unrelated hits,
and the proposal names the cache folder only as the place the owner's 2026-11-29 answer sends the builder's output (lines 65 to 69),
not as a thing done.

Evidence:

- `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md` lines 2122 to 2190
  (commit `2056829186`,
  02:57:15,
  before the merge) records the move:
  copy at 02:53:16,
  originals removed at 02:54:48,
  "The dataset and its mount point stay,
  empty but for the folder `qcow2`",
  the session's pick with veto open.
  Its "What is open" says the wrapper "still copies whatever large ignored file or mounted file system a checkout holds",
  and that the round `git-policy-cli-an-ignored-state-copy-that-cannot-finish-stops-costing-and-never-takes-what-another-file-system-holds`,
  started 02:55,
  "mends that".
  The same section says of the 177.3 GiB and 61.7 percent:
  "The measurement behind calling those copies real space and not shared blocks is to be checked when the round is merged."
- Read now (03:45):
  `zfs list` shows `zpcachyos/nosnap/vm-builder-output` at 200K,
  mounted at the checkout's `package/vm-builder/cli/output`;
  the folder holds one empty `qcow2/`;
  the image (3,966,238,720 bytes,
  modified 2026-03-31) stands at `~/.cache/monochromatic-dev/vm-builder/output/qcow2/disk.qcow2` on `zpcachyos/nosnap/user-cache`.
- Four worktrees were made after the move (directory change times 02:56:31,
  02:57:29,
  02:57:49,
  03:28:47);
  none carries the image,
  each has an empty `output/qcow2/`.
  One of them is the round the decision record names as mending the wrapper.
  Of the 28 older ones,
  24 carry it.
- Open question about the empty dataset already waits in `doc/handover/questions-for-the-owner.md` (line 25 onward,
  "The two datasets once the builder writes to the cache folder").

What it changes in the pages:

- Option 1's saving (177.3 GiB "never written") has been realised for the image by moving a file,
  not by the rule Option 1 proposes.
  What remains of Option 1 is the general rule for any other mounted dataset or oversized ignored file,
  which a started round is already building.
- Question 1's example is false (the checkout's mount holds no image),
  and its subject is already under way under the owner's standing instruction recorded in the decision record ("make any non-destructive options ... yourself").
- Option 6 mounts "the builder's output" into each worktree;
  the mount holds nothing now.
- Ranking reason "Option 1 above Option 2 because Option 1 removes 177.3 GiB of writes for one rule" needs a new basis.
- The record's commands that count images (620 to 622) now return the live count,
  not the night's.

What would mend it:
a dated section in each page,
"What changed at 2026-11-30T02:54:48-05:00",
saying the image is in the cache folder,
the checkout's mount is empty,
and a round is making the wrapper leave out what another file system holds;
Option 1 reduced to what that round does not cover,
or removed;
question 1 dropped from the owner's list and given as a note with the veto open;
the ranking redone on the machine as it now stands.

### Finding 2: question 3 bundles two separable decisions, neither of which is the owner's to settle as put, and cannot be answered from the question

Seriousness:
blocks asking the owner.

Where:
the proposal,
lines 436 to 439 (question 3);
lines 90 to 158 (Option 2);
lines 366 to 415 (ranking).

What is wrong:

- It asks two separable things in one:
  "which do you want built first,
  the wrapper's rule of question 1 or the worktrees dataset of Option 2" and,
  joined by "and",
  "in Option 2 do you want the clone container left out of the snapshot configuration or the design's per-clone snapshots kept with destroy-at-once".
  The proposal's ranking says "Both,
  in this order" is reachable (lines 412 to 415);
  one answer to this question cannot carry an order and a snapshot-policy choice,
  and an owner who wants the order but has no view on the policy has no way to say so.
- A person who has not read the page cannot answer it:
  "the wrapper's rule of question 1",
  "Option 2",
  "the clone container",
  "destroy-at-once" and "per-clone snapshots" are defined only on the page.
- The first half is not the owner's:
  the order of the ZFS worktree route is its implementation plan (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`),
  the route was accepted on 2026-11-19 (`doc/decision/cli-git-zfs-worktree-design.md` lines 3 to 14 and 38 to 46),
  and the owner answered on 2026-11-26 that the agent applies its host setup,
  `sanoid.conf` and snapshot properties included,
  "You apply,
  logged" (`doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md` lines 25 to 27).
  Question 1's rule is,
  by finding 1,
  already being built.
  The page presents Option 2 as "the project's own ZFS worktree design,
  narrowed" and never says it is an accepted route with an implementation plan.
- The second half amends a recorded coverage.
  The design says "Home's sanoid recursion reaches both siblings and the clones" and "Each clone needs its own snapshots" (`doc/planning/cli-git-zfs-worktree-design-proposal.md` line 612 to 617),
  and the wrapper's decided coverage lists exactly nine exclusions (`package/git-policy/cli/src/native/health/sanoid_coverage/decided_coverage.rs` lines 120 to 140,
  and the runbook `doc/runbook/zfs-sanoid-coverage-and-the-space-guard.md` "What this page does not cover":
  the policy for clone snapshots "is measured in plan step 22").
  Leaving the clone container out would,
  as I read the decided coverage,
  be a tenth exclusion and a change to that decision,
  and the question does not say so.
- The proposal's Option 2 text at line 99 says home's sanoid recursion reaches both siblings and each clone,
  as if it were so.
  The live `/etc/sanoid/sanoid.conf` has no `recursive = yes` (record line 99 says so;
  I read the file:
  the home section is `use_template = home` alone).
  The sentence describes the decided design,
  not this machine,
  and does not say that.

What would mend it:
split it;
drop the order question;
put the snapshot choice alone,
with the accepted design named,
the amendment to the nine exclusions named,
and the note that plan step 22 measures it,
so the owner may answer now or leave it to the measurement.
See "The questions as I would put them".

### Finding 3: the first reading survives in the proposal's opening and the record's title and symptoms

Seriousness:
blocks asking the owner.

Where:
the proposal lines 1 and 19 to 22;
the record lines 1,
19 to 22,
35 to 37 and 121 to 127.

What is wrong:

- Proposal 19 to 22:
  "Every byte a round writes under `/home` and then deletes stays allocated for about 25 hours.
  On 2026-11-29 that cost the pool 287.23 GiB of available space in five hours."
  "That" is the hold.
  The brief's first reading was that the home snapshots held the space.
  The record's own finding is that 177.3 GiB of the fall (61.7 percent,
  as it claims) is real writes and 110.0 GiB cannot be attributed (record 581 to 585),
  and nowhere does it measure how much of the fall was held deleted bytes.
  The only figures for the hold are the snapshots' `used` values (243.74 GiB for four of them) and home's `usedbysnapshots` (843,965,632,512 bytes at 02:12:19,
  `dataset-and-pool-samples.tsv` first sample);
  both count cloned blocks at full size and so overstate what would come free,
  and `used` read now understates it for the oldest snapshot (finding 6),
  so neither is a bound on it in either direction,
  and neither is set against the fall.
  The first sentence of the page the owner reads therefore carries the cause nobody measured.
- The proposal's own title says the aim is that "the hourly snapshots of `/home` do not hold it".
  By the record's own account,
  the largest measured part of the night is not hold.
- "Every byte a round writes ... and then deletes stays allocated for about 25 hours" is false for a byte written and deleted between two hourly snapshots.
  The record's own control (656 to 686) shows such a file giving its space back within 25 seconds.
- Record 125 to 127:
  "So between 19:00 and 23:00 on 2026-11-29 nothing could free a block that a snapshot held."
  False.
  The journal of `sanoid-prune.service` shows prunings of home snapshots at 19:15:37,
  20:00:32,
  21:00:02 and 22:00:01 on 2026-11-29,
  four inside 19:00 to 23:00,
  and a fifth at 23:00:04,
  so five inside the loss window of 18:49:52 to 23:49:53
  (`journalctl --no-pager --unit=sanoid-prune.service --since '2026-11-29 12:00' | rg 'pruning zpcachyos/ROOT/cos/home@'`).
  The guard destroyed nothing;
  sanoid did,
  five times in the loss window.
  Record 35 to 37 itself says sanoid destroyed one snapshot at 02:15:00 and "the pool gained what only that snapshot had held",
  so the page knows prunings free space.
- Record title:
  "an evening of agent rounds holds hundreds of gibibytes and deleting them frees nothing for a day".
  "Frees nothing for a day" contradicts the control and the hourly prunings.
  "Holds hundreds of gibibytes" is supported only by figures that are not a bound on what is held (finding 6).
- Record 19 to 22 gives "climbs back the next evening" as something a person meets.
  Record 549 to 552 says no per-hour free-space reading was kept;
  only two readings of the evening exist.
  The climb is not measured.

What would mend it:
the proposal's opening states three things separately,
each with its basis:
image copies caught in the snapshots (finding 4),
the hold (from `usedbysnapshots` or the snapshots' `used`,
named as an overstated figure that is not a bound),
and the unattributed remainder;
it says the share of the fall that was hold is not measured and says what would measure it.
The title and symptom lines drop "frees nothing for a day" and "climbs back the next evening" or give a measurement.
Record 125 to 127 is replaced by the five prunings.

### Finding 4: "48 copies, 177.3 GiB, 61.7 percent of what the pool lost" does not hold as stated

Seriousness:
blocks asking the owner (it is the figure Option 1 and the ranking rest on,
and the proposal's first paragraph gives it to the owner).

Where:
the record lines 226 to 261,
380 to 382 and 567 to 585;
the proposal lines 24 to 28,
73 to 76,
289 and 392.

What is wrong,
in three parts.

Part a,
the count.
"48 copies appeared between 19:00 and 23:00" is the difference of two counts,
59 at 23:00 minus 11 at 19:00 (the hourly differences are plus 31,
plus 14,
minus 3,
plus 6).
A difference of counts is not a count of copies made.
It leaves out worktrees made and removed between snapshots,
and it leaves out the wrapper's staging folders,
because the glob in the record's command (`worktrees/*/package/...`,
record line 174) does not match names that begin with a dot.
Counted by file,
with `stat` of the image path in each worktree and in each `.cli-git-worktree-copy-<id>/payload/...` folder in every home snapshot that still exists
(`review keep/recount-the-image-copies-in-each-snapshot.py`,
output `review keep/recount-the-image-copies-output.txt`):

- the per-snapshot worktree counts reproduce the record exactly:
  11,
  42,
  56,
  53,
  59,
  42,
  37,
  35 (and 33 at 03:00);
- every worktree image is 3,966,238,720 bytes in all nine snapshots,
  and has one link in the 20:00 snapshot (the only one in which I read link counts);
- staging folders that hold an image stood at 5,
  22,
  17,
  17,
  15,
  7,
  7,
  2,
  2 in the same snapshots (19:00 to 03:00),
  some of them partial (a staged file of 3,085,565,952 bytes at 20:00);
- distinct image files,
  by inode,
  caught by the 20:00,
  21:00,
  22:00 and 23:00 snapshots and not held by the 19:00 one:
  **101**,
  of which 95 were seen at full size and 6 only partial;
  79 of them stand in a worktree in some snapshot (78 distinct worktree names),
  and 22 only in a staging folder;
- 17 of the 37 staging folders that held an image stood in two or more snapshots,
  the longest in all seven from 19:00 to 01:00,
  that is left-behind folders that keep a whole image for hours.
  The decision record already knows this (lines 2138 to 2160:
  "three of the wrapper's stage folders ... made at 20:29 and 20:30 the evening before,
  each holding the whole image" still standing at 02:50),
  and `doc/handover/questions-for-the-owner.md` lines 1199 to 1260 holds the owner's answers about such stage folders.
  The record calls them "left behind by a worktree add and removed later" (line 419) and does not count what they hold.

Part b,
the ratio.
177.3 GiB is a gross count of image files in a four-hour window (19:00 to 23:00,
by snapshots).
287.23 GiB is a net change in available space over five hours (18:49:52 to 23:49:53,
from two readings of the coordinating session that are in no measurement file).
The net change includes whatever the five prunings of the previous evening's snapshots inside that window freed (finding 3),
and what the removals freed.
A gross figure over a net figure is not a share of it.
If each of the 95 full-size files took what the two measured copies took (3.74 gigabytes,
finding 5),
the gross is about 330.9 GiB,
more than the net fall,
which is possible only because frees offset it;
so the net fall cannot be divided into "images" and "other" without the frees,
which no file records.

Part c,
the size.
The multiplier is 3,966,238,720 bytes,
the file's apparent size.
The pool's cost of one copy,
measured twice,
is smaller:
the record's control gives `allocated` minus 3,740,114,944 (record 679),
and this read's copy gave plus 3,744,153,600 (0.11 percent apart).
48 times 3,740,114,944 bytes is 167.20 GiB,
58.2 percent of 287.23,
not 177.3 and 61.7.
Home's `used` moved by a larger figure (minus 3,962,818,560 in the control,
plus 4,002,406,400 in this read's copy:
6.0 and 6.9 percent more than the `allocated` change);
I could not explain that gap and background writes move both by hundreds of megabytes per 15 seconds,
so I give both and do not choose.

Other arithmetic that follows from the same inputs:
287.23 minus 177.30 is 109.93,
not "110.0" (record 585,
proposal 87);
25 times 3,966,238,720 bytes is 92.35 GiB,
not "92.4" (proposal 145).

What would mend it:
state a count of distinct files by inode from the snapshots,
say how many were in staging only,
and say that the pool's net fall over 18:49:52 to 23:49:53 is not divided by it;
use the measured allocated size per copy beside the apparent size;
drop "61.7 percent of what the pool lost" everywhere (record 244 to 246,
569 to 585;
proposal 24 to 28,
75,
289).
A defensible sentence is:
"at least 95 full copies of the image were caught by the evening's snapshots;
each costs the pool about 3.74 gigabytes if it is a copy;
the evening's net fall is 287.23 GiB and the frees inside it were not measured."

## Findings that should be fixed before asking

### Finding 5: the stated reason the copies are real is wrong; the claim itself is measured, once, and the page does not cite the measurement for it

Seriousness:
should be fixed before asking.

Where:
the record lines 220 to 224,
341 to 351 and 283 to 293;
the proposal lines 27 to 28 and 345 to 347.

The sentences:
record 222 to 224,
"each of them is a real copy,
not a shared one,
because the source is on another dataset and `FICLONE` refuses across datasets";
proposal 27 to 28,
"each a real copy because the image's own dataset ... is not the home dataset and `FICLONE` refuses across datasets";
record 349 to 351,
"the one file in a worktree that cannot be a reference is the disk image ... measured as a real copy (`The control` below)".

What measurement shows a copy from the image's dataset into home took real blocks and was not a clone.
The record has one:
the section "The control" (656 to 686).
A worktree of the run,
created at 02:10 (the record does not say by what command;
that its image came from the wrapper's ignored-state copy out of the checkout's mount is my inference,
since the wrapper is what fills worktrees),
had its image deleted at 02:25:45;
`allocated` fell 3,740,114,944 bytes within 25 seconds and `bclonesaved` stayed 3,461,553,848,320 to the byte.
A clone would have lowered `bclonesaved` and left `allocated` where it was;
that is the way the record's own 512 MiB probe behaved (record 309 to 311).
It is a sound reading,
n=1,
presented as the control for the hold and cited only in passing at line 351.
The headline claim for 33 or 48 copies (lines 220 to 224) is reasoned from the sentence about `FICLONE`,
not measured per copy.
The raw readings of the probe and the control are in no file of the round's `keep/`
(`rg -F 498937856`,
`57532416`,
`568885248` over `keep/` finds nothing;
the control's `2371692838912` and `2367952723968` appear only in `report.md` and the rendered page),
although the report says "Every number here comes from a command whose output is in `keep/`."
I cross-checked them against the sampler file:
at 02:24:42 `allocated` is 2,371,488,075,776 and at 02:26:42 it is 2,368,527,695,872,
a fall of 2.76 GiB,
while `bclonesaved` rose 0.03 GiB in the same two minutes (3,461,554,204,672 to 3,461,585,862,656).
That is two independent readings showing a real deletion with no clone decrement.

This read's own measurement,
one copy,
the wrapper's calls,
from a different dataset of the same kind
(`review keep/measure-one-copy-of-the-image.py`,
output `review keep/measurement-of-one-copy-output.txt`,
run in a capped scope):

- the call the wrapper makes first,
  `ioctl(FICLONE)`,
  failed with `EXDEV`;
- the `copy_file_range` loop then copied all 3,966,238,720 bytes in two calls;
- `allocated`,
  `bcloneused` and `bclonesaved` read at 03:37:44,
  03:37:59 (drift,
  plus 523,456,512 bytes of `allocated` in 15 seconds of nothing of mine,
  and plus 27,586,560 of `bclonesaved`),
  03:38:31 (after the copy and 15 seconds),
  03:38:46,
  03:39:01 (15 seconds after removal) and 03:39:16,
  with the numbers in the Summary;
- after the copy:
  `allocated` plus 3,744,153,600,
  `bcloneused` plus 0,
  `bclonesaved` plus 0.
  A clone of this file would have raised `bclonesaved` by about 3.97 gigabytes,
  over 140 times the drift in it;
- after removal:
  `allocated` minus 3,939,344,384,
  `bclonesaved` minus 27,267,072 (drift).
- The copy stood from 03:37:59 to 03:38:46;
  the home snapshots are taken on the hour,
  so none held it.

The source here was `zpcachyos/nosnap/user-cache`,
not the night's `zpcachyos/nosnap/vm-builder-output` (now empty),
and the destination was the home dataset;
the record's control used the night's source.
Both datasets,
like home,
are encrypted `aes-256-gcm`.

What is the real reason,
by the sources.
`FICLONE` does refuse:
`fs/remap_range.c:384-385` of Linux v7.3.6 (`vfs_clone_file_range`) returns `-EXDEV` when the two files' superblocks differ,
and I measured `EXDEV`.
But that is not where the wrapper stops.
`worktree_copy_stage_file_copying.rs:267` falls back to `std::io::copy(&mut input, &mut output)`,
and Rust's standard library on Linux tries `copy_file_range(2)` first for two files (`library/std/src/sys/io/kernel_copy/linux.rs:18`,
and line 31,
"`copy_file_range` creates reflink copies on CoW filesystems",
at the toolchain's commit `2be539647`).
Linux v7.3.6 lets that call reach ZFS across datasets of one file system type (`fs/read_write.c:1508-1513`:
it refuses only when the two files' `copy_file_range` functions differ).
ZFS 2.4.4's `zpl_copy_file_range` (`module/os/linux/zfs/zpl_file_range.c:104-124`) tries `zfs_clone_range`,
which allows two datasets of one pool (`module/zfs/zfs_vnops.c:1571`,
and the same-pool check at 1613 to 1618) and refuses them with `EXDEV` only on a mismatch of encryption (1636 to 1639) or of master key (1645 to 1649);
the call then falls back to a byte copy.
The installed manual says the same:
"ZFS will use block cloning for operations like `copy_file_range(2)`" and "Blocks can be cloned across datasets under some conditions (like equal recordsize,
the same master encryption key,
etc.)" (`man zpool-features`,
`block_cloning`).
Every dataset here has its own master key:
`zfs get keyguid` reads 10106188370578227706 for home,
14827386641139437075 for `zpcachyos/nosnap/vm-builder-output`,
16824159053655465352 for `zpcachyos/nosnap/user-cache`,
6214031945240693122 for `zpcachyos/nosnap/cargo-build`;
`dmu_objset_crypto_key_equal` compares exactly that guid (`module/zfs/dsl_crypt.c:275-300`).
So the reason a copy between two of these datasets is real is that their master keys differ,
by the source and the property read.
I did not trace the call inside the kernel,
so the outcome is measured and the reason is a reading of source.
The project's own accepted design states it correctly and the pages do not use it:
`doc/planning/cli-git-zfs-worktree-design-proposal.md` lines 2371 to 2384,
"`FICLONE` returns `EXDEV` across datasets,
but a successful `copy_file_range` can share blocks across datasets with the same data key.
An encryption root alone is not the same key".

The record's own quotation of `zpool-features(7)` (lines 286 to 293) ends at "...the same master encryption key,
etc.)."
and omits the next sentence,
"ZFS tries its best to clone across datasets including encrypted ones.
This is limited for various (nontrivial) reasons depending on the OS and/or ZFS internals."
The quotation check passes because it tests that the quoted words are present in the manual,
not that the quotation is whole.
The record therefore quotes,
a few lines in section `Finding 5: the stated reason the copies are real is wrong; the claim itself is measured, once, and the page does not cite the measurement for it` its own claim,
a sentence that says datasets can clone across,
and then says they cannot.

Consequences of the wrong reason:
"cannot be a reference" is not a property of "another dataset";
a dataset made by `zfs clone` of another shares its master key,
so the sentence would be false for the design's worktree clones of the checkout.
Option 2's "Same-dataset reflinking ... a worktree add then copies files" also leans on the same wording.

What would mend it:
give the control,
the sampler rows and (if the owner wants one more) a repeat from the night's source as the evidence;
give the master-key reason with `zfs get keyguid` and the source lines,
or cite the design lines 2371 to 2384;
remove "`FICLONE` refuses across datasets" as a cause;
put the probe and control outputs into the record's evidence folder.

### Finding 6: the times at which held space "comes free" are an hour early, and the amounts are not what comes free

Seriousness:
should be fixed before asking.

Where:
the record lines 688 to 723;
the report's section "When the space held that night comes free";
the proposal Option 7 lines 318 to 321.

What is wrong:

- The record measures the lag "25 hours to 25 hours and 15 minutes between a snapshot's creation and its pruning" (line 691) and then applies it one hour short.
  It says the snapshot created 20:00:30 frees "between 20:15 and 20:30 on 2026-11-30";
  20:00:30 plus 25 hours is 21:00:30,
  and plus 25 hours 15 minutes is 21:15:30.
  Every one of the five lines (693 to 707) is an hour early.
  The journal confirms the lag:
  `...home@autosnap_2026-11-28_22:00:00_hourly` (created 17:00:00 on 2026-11-28) was pruned at 18:00:01 on 2026-11-29,
  `...2026-11-29_00:00:01` at 20:00:32 on 2026-11-29,
  `...2026-11-28_23:00:00` at 19:15:37.
  The error is the same one hour the correction found in the brief,
  made again on the pruning side.
- Line 717 to 718:
  "A list at 02:33 on 2026-11-30 shows the outcome of the first of those prunings".
  The snapshot named is `autosnap_2026-11-29_06:00:00_hourly`,
  created at 01:00:00 on 2026-11-29 and pruned at 02:15:00 on 2026-11-30 (journal).
  It is not one of the five;
  and on the page's own dates the first of the five would be at 20:15 on 2026-11-30,
  hours after 02:33.
- "Each of those frees the space only that snapshot held,
  which is the `used` column" (709 to 716) is not an amount,
  and not a bound in either direction,
  for two reasons.
  A snapshot's `used` counts a cloned block at full size,
  so destroying it frees less where another file still references the block (record 263 to 282 says this about `written`,
  and it holds for `used`).
  And `used` read now,
  while older snapshots still exist,
  leaves out blocks shared with them;
  when those older ones are pruned first,
  the shared blocks become the next snapshot's own,
  so the oldest snapshot frees more than the `used` read today.
- The report's and the page's dates are stated as if measured;
  none was observed,
  the next such pruning is at 21:00:31 to 21:15:30 today and can be read then.
- Proposal 318 to 320 (Option 7):
  "of the night's 646.10 GiB the part already deleted would have come back the same evening".
  646.10 GiB is the sum of snapshot `written`,
  which is clone-inflated accounting (record 279 to 282);
  the amount that would have come back is not computed anywhere.

What would mend it:
use creation plus 25 hours to plus 25 hours 15 minutes,
fix the 02:33 sentence (or name the right snapshot),
say the `used` values are neither a ceiling nor a floor on what a pruning frees (clone-inflated one way,
understated for the oldest snapshot the other),
and read the next pruning at about 21:00:31 on 2026-11-30 as a measurement to attach.

### Finding 7: the "which dataset grew" windows and the "that is what a hold looks like" check do not show what they are said to show

Seriousness:
should be fixed before asking.

Where:
the record lines 373 to 379,
466 to 516 and the report's "dataset-level sanity check".

What is wrong:

- Record 475 to 476 says the two six-minute windows quoted "fall outside this run's own probes".
  The first,
  02:24:42 to 02:30:42,
  contains the run's probes at 02:25 (record 295) and the control at 02:25:45 to 02:26:10 (record 663 to 673).
  The sampler's own rows show it:
  `allocated` fell 2.76 GiB between 02:24:42 and 02:26:42,
  with home's `referenced` down 9.75 GiB.
  Its figures (home `used` plus 3.29 GiB,
  `referenced` minus 3.02 GiB) are partly the run's own writes and deletions.
  The arithmetic of both windows reproduces from the sampler (allocated 2.95 and 3.23 GiB;
  `bclonesaved` 1.85 and 1.49;
  home `used` 3.29 and 1.93;
  `referenced` minus 3.02 and minus 4.39;
  `usedbysnapshots` plus 6.31 and 6.33;
  cargo-build `used` 1.49 and 2.61),
  but the first window is not clean.
- Record 505 to 509:
  "its `referenced` fell while its `usedbysnapshots` grew by three times as much,
  so nearly all of home's growth is the hold".
  Three times does not reproduce:
  6.31 over 3.02 is 2.1,
  6.33 over 4.39 is 1.4.
  And the inference is the wrong way round.
  A deletion moves bytes from `referenced` to `usedbysnapshots` and leaves `used` and the pool's allocation where they were;
  what grew home's `used` (plus 3.29 and plus 1.93 GiB) was new writes.
  The hold is what stopped it falling by the size of the deletion;
  a counterfactual sentence ("without snapshots the allocation would have fallen by about 3 GiB instead of growing by 3.3") is true and measurable,
  "nearly all of home's growth is the hold" is not.
- Record 510 to 511:
  "about half of what the two datasets account for is clone references".
  Against the denominator the sentence names (home plus build-folder growth,
  4.78 and 4.54 GiB),
  `bclonesaved` growth of 1.85 and 1.49 is 39 and 33 percent.
  Against pool allocation growth (2.95 and 3.23) it is 63 and 46 percent.
  "About half" fits neither named quantity.
- Record 373 to 379 and the report:
  home's content "fell from 646.58 GiB at 20:00 to 576.52 GiB at 00:00 while the pool lost 287.23 GiB and the snapshots recorded 646.10 GiB of writes.
  That is a hold,
  not growth."
  Three windows are mixed in one sentence:
  content 20:00 to 00:00,
  pool loss 18:49:52 to 23:49:53,
  snapshot `written` 19:00 to 23:00.
  Over the loss window the record's own figures show the worktrees place alone growing 338.71 GiB between 19:00 and 23:00 (lines 364 to 367),
  so for the loss window the signature the sentence names (live content shrinking while allocation grows) is not what the record's own figures show.
  No whole-home figure exists for 19:00 or 23:00 (the `du` of the whole of home was taken only inside the 20:00 and 00:00 snapshots).

What would mend it:
use only a window that holds none of the run's own writes (a window after 02:26:42,
such as 02:28:42 to 02:40:43,
holds none of the probes the record lists,
though nothing shows it holds none of the run's other activity),
state the counterfactual and not "the hold is the growth",
drop "three times" and "about half" or restate them against stated quantities,
and take the whole-home content for the window the claim is about,
or drop the sentence.

### Finding 8: the ranking is not by what each option delivers, and several options are not carried to the point where their disqualifying problem shows

Seriousness:
should be fixed before asking.

Where:
the proposal lines 38 to 325 (the options) and 366 to 415 (the ranking).

What is wrong in the ranking (the proposal says,
line 368,
"Ranked by what each delivers for this workload"):

- 1 above 2:
  "Option 1 removes 177.3 GiB of writes for one rule and changes no snapshot semantics".
  "For one rule" is effort;
  and after finding 1 Option 1's 177.3 GiB is already realised by the move.
- 2 above 4:
  reason given is that Option 4 "only says something about it";
  and Option 4's own text says it saves "Nothing" that night.
- 4 above 3:
  both "small",
  and the reason is that Option 3 "spends a `keep/` folder's rollback while Option 4 spends nothing".
  That is risk,
  not delivery.
  By the page's own figures Option 3 delivers something (4.37 GiB written that night,
  and more against a round with large output) and Option 4 delivers nothing.
- 5 above 6:
  "Option 5 risks nothing and Option 6 risks two rounds writing one folder".
  Option 5 "saves nothing measurable" and is "unmeasurable ... so it cannot be ranked against the others on evidence" (lines 262 to 270) and is ranked.
  Option 6 saves "the whole 177.3 GiB" and ranks below it.
  The reason is risk,
  and the ranking inverts the stated criterion.
- 3 above 5:
  "Option 3 is measurable from this machine's records and Option 5 is not":
  a reason about evidence,
  not delivery,
  for a pair the page says cannot be ranked.

Options not carried to a disqualifying problem:

- Option 1's three "disqualifying problems" (79 to 88) are an unmeasured risk,
  a generalisation and a scope note;
  none disqualifies.
  The first is stated as "the first thing to measure",
  which is an open item.
- Option 6 is disqualified by "two rounds building at once would write to one folder";
  a read-only mount of the builder's output,
  or a link to the cache folder,
  is not considered and removes that problem.
  Option 6's saving is also given as the whole 177.3 GiB with no more basis than Option 1's.
- Option 5 is a rule for briefs and is ranked while called unmeasurable.
- Option 7 is stated as what it is and left to the owner,
  which is right,
  but "a hold of 12 hourlies would have freed each hour's bytes after about 12 hours" has no measurement behind it.
- A fifth cause is absent from every option:
  the left-behind staging folders that keep a whole image for hours (finding 4,
  part a).
  The wrapper round already started covers some of it;
  the page does not say what it leaves.

What would mend it:
rank by a stated,
measured delivery,
and say plainly where two options cannot be ranked;
carry Options 5 and 6 to their disqualifying problem or drop them;
add the staging folders.

### Finding 9: Option 2's figures, its description of the design, and its saving

Seriousness:
should be fixed before asking.

Where:
the proposal lines 90 to 158;
the record lines 341 to 351.

What is wrong:

- Lines 144 to 149:
  "between 23:00 and 02:35 the number of disk-image copies fell from 59 to 34,
  so 25 worktrees were removed with 92.4 GiB of real image copies plus about 50 GiB of their own checkouts ... up to 142 GiB of the pool's fall returned early".
  - 59 counts only worktree directories at 23:00 (the 23:00 snapshot also held 15 staging folders with images);
    34 at 02:35 is 33 worktrees plus one staging folder (`du-worktrees-live.tsv`,
    entries over 3 GiB),
    a mixed basis.
    The record's own live count at 02:38:22 is 33.
  - A net fall of 25 is not the number removed;
    removals are at least that,
    as new worktrees were also made after 23:00 (five image files were first caught by snapshots after the 23:00 one).
  - "About 50 GiB" has no derivation:
    by the record's own per-add figure,
    25 times (6.10 minus 3.69) is 60.3 GiB;
    by the `du` fall of the place from 23:00 (429.08 GiB) to 02:35 (206.57 GiB) it is 222.5 GiB less the images.
  - The checkouts' bytes are,
    by the record's own account (341 to 347),
    possibly clone references that free nothing at removal,
    so 50 GiB is a ceiling stated as part of a return.
  - "92.4" is 92.35 (finding 4).
  - The removals ran to 02:35;
    the fall being discussed is the one at 23:49.
    Removals after 23:49 do not return any part of that fall.
- Lines 131 to 138:
  "Same-dataset reflinking ... A worktree add then copies files instead of sharing them ... That is the design's own rung 3".
  In the design the add is a snapshot clone of the checkout dataset (rung 1,
  `doc/planning/cli-git-zfs-worktree-design-proposal.md` line 2318),
  which shares blocks without copying;
  rung 3 is the fallback when a clone,
  a reflink or a proof is refused (2371 to 2384).
  The sentence describes the fallback as the result.
- Line 99:
  "Home's sanoid recursion reaches both siblings and each clone" is the design's future (finding 2).
- Line 105 to 108 offers "a `nosnap` container,
  or a section after home's with `autosnap = no`" as the owner's pick;
  the choice amends decided coverage and,
  by the 2026-11-26 answer,
  is applied by the agent once the owner decides the policy (finding 2).

What would mend it:
restate the saving as a ceiling with its derivation,
on the same basis at both ends,
over the window of the fall;
describe the design's add as the design does;
label what is design and what is host.

### Finding 10: question 2 cannot be answered from the question alone, and Option 3's premise is not the owner's record

Seriousness:
should be fixed before asking.

Where:
the proposal lines 160 to 203,
433 to 435 (question 2).

What is wrong:

- The question gives what is lost ("a round's `keep/` folder then has no rollback after a power loss or a mistaken delete") and not what is bought.
  The page's own figures:
  scratch grew 4.37 GiB,
  0.68 percent of what the home snapshots recorded written,
  and no round's scratch grew more than 2.07 GiB in an hour (record 424 to 440).
  A person who answers from the question alone is asked to trade a protection for a benefit that is not named,
  and the page ranks the option fourth.
- Line 185 to 186:
  "Scratch is not cache by the owner's own record".
  No record is cited,
  and none found:
  `rg -n -i 'scratch is not|not cache|scratch.*cache' doc/decision/` has no hit about `~/temp/agent`.
  The repository's own rules say the opposite of "the only protection a round's `keep/` folder has":
  scratch under `~/temp` expires a day after its last change and "the session that started a run rewrites its lasting reports,
  logs and measurements into the repository's records" (`AGENTS.md` rule `SXD`),
  and no one is to count on scratch surviving a reboot (rule `RBT`).
  The page must say how those rules sit with "the only rollback a `keep/` folder has".
- Lines 194 to 198:
  "a great deal against a round whose container output grows to tens of gibibytes",
  with "9.25 GiB live at 02:35".
  The figure is in no measurement file and contradicts the record's own largest standing folders (4.26 GiB,
  record 437 to 440) and the 2.07 GiB growth of that round's folder at the 22:00 snapshot;
  "tens of gibibytes" is not a measured quantity.

What would mend it:
put the benefit and the repository's expiry rule into the question;
give the source of 9.25 or drop it.

### Finding 11: statements that give a cause, an amount of real space or a time and have no measurement or cited source behind them

Seriousness:
should be fixed before asking.

Each is a sentence the pages state as fact;
the basis I looked for and did not find,
or found contradicted:

- Record 222 to 224 and proposal 27 to 28:
  `FICLONE` as the reason (finding 5).
- Record 244 to 246,
  380 to 382,
  567 to 570,
  581 to 585;
  proposal 24 to 26,
  73 to 76:
  "measured real",
  "never shared",
  "61.7 percent of what the pool lost" (finding 4).
- Record 261:
  "177.3 GiB is a measured floor on the real writes of the window and 468.8 GiB is the ceiling".
  468.8 is 646.10 minus 177.3,
  the accounted writes without the image;
  it is not a ceiling on real writes (646.10 GiB would be,
  if nothing was shared,
  and the two figures bound different things).
- Record 125 (nothing could free),
  35 to 37,
  378 to 379,
  505 to 511 (findings 3 and 7).
- Record 693 to 716 (times and amounts that come free;
  finding 6).
- Record 332 to 339,
  the account of the earlier wrong reading that `du` does not count a reflink:
  kept as a warning,
  and it is stated with a mechanism ("`st_blocks` ... reads 1,
  and it becomes the full size at the next transaction group,
  five seconds later by `zfs_txg_timeout`'s default") that no measurement file holds.
- Record 312:
  "deleting the source afterwards freed no space at all".
  In the order the page gives,
  the copy was deleted first (309 to 311);
  the source is then the last holder of its blocks,
  and its deletion frees them.
  The report says both probe files' "space is back".
  The sentence is either misordered or wrong,
  and no reading of it is in `keep/`.
- Record 684 to 686 repeats a clause ("and `bclonesaved` unchanged,
  which is what a real copy's deletion looks like") after a sentence that was cut.
- Proposal 185 and 194 to 198 (finding 10).
- Proposal 142 to 149 (finding 9).
- Proposal 318 to 321 (finding 6).
- Proposal 350 to 359,
  "The pattern in the field":
  the Fedora thread loads (HTTP 200) and I did not read it for the sets it is said to list;
  the `unix.stackexchange.com` link answered HTTP 403 to `curl`,
  and I did not read it.
  Neither is a measurement and the page presents both as support.
- Proposal 49 to 53:
  "The ignored-state copy already has a rule against writing through a mount boundary (`worktree_snapshot_source_cheap_refusals.rs`)".
  That file is about whether two paths are one btrfs filesystem (`worktree_snapshot_source_cheap_refusals.rs:41-61`);
  it does not mention a mount boundary of the ignored-state copy.
  The design's words "refuse the clone fill rather than writing through a boundary" are at `doc/planning/cli-git-zfs-worktree-design-proposal.md:2342` and concern rung 1.
  `findmnt --target` is named as how the wrapper "learns the mountpoints";
  no file of the copy code runs `findmnt` (`rg -l findmnt` over `package/git-policy/cli/src/native` finds three files,
  none in `worktree_copying/`).

What would mend finding 11:
for each sentence,
attach the measurement or the source line,
or mark it as a reading;
correct the two that are contradicted (record 125 and 312);
give the citation for Option 1's mechanism as what the code does (the clone-domain refusal of rung 1,
not the ignored-state copy) and drop `findmnt` or show where the wrapper runs it;
read or drop the two outside links;
replace "measured floor ... ceiling" at record 261 with the two quantities it means.

### Finding 12: the left-behind staging folders are treated as incidental, and they are a second source of real image copies

Seriousness:
should be fixed before asking.

Where:
the record line 415 to 419 and 520 to 525;
the proposal's options.

What is wrong:
the record says the staging folders are "left behind by a worktree add and removed later" and counts them only to separate "rounds" from "folders".
By file they hold images (finding 4,
part a):
2 to 22 per snapshot,
17 of 37 standing across two or more snapshots,
the longest across seven.
They are the wrapper's own staging,
with decided removal rules (owner answers of 2026-11-29,
"A later stage folder whose maker is gone is deleted whole",
and the 14 leftover folders),
and the decision record's move section counts three still standing six hours on.
No option addresses what a standing staging folder holds,
and none says which option the started round already covers.

What would mend it:
state the staging folders as a cause with their count by file,
and say which owner decision and which round covers them.

## Minor findings

### Finding 13: the commands that show the prunings name the wrong unit

Seriousness:
minor.
Where:
the record lines 91 to 92 and 611 to 612.
`journalctl --unit=sanoid.service` shows the snapshots being taken and no pruning line.
I ran `journalctl --no-pager --unit=sanoid.service --since '2026-11-30 00:59:50' --until '2026-11-30 01:01:00'` and `... '02:14:50' --until '02:16:00'`:
both show `taking snapshots` and nothing pruned.
The pruning lines are under `sanoid-prune.service` (`--unit=sanoid-prune.service`),
which is the unit the round's own quotation check uses (`keep/check-the-records-quotations.ts`,
the `journalctl` call).
The record quotes the right lines under the wrong command.
Mend:
name `sanoid-prune.service` in both places.

### Finding 14: arithmetic and wording that do not reproduce or contradict each other

Seriousness:
minor.
Each is small;
together they are why the pages cannot go out unread a second time.

- Record 408 to 414 names the three largest round worktrees as 6.31,
  6.20 and 6.10 GiB.
  From `names-2000.tsv` the third is `pi-git-policy-cli-the-commit-from-a-pid-namespace-control-runs-in-the-gates-container` at 6.17 GiB,
  and the doctor-zfs-route round is not third.
- Record 446 to 447 gives "about 6.1 GiB of worktree per round-named entry" and 417 to 418 a mean of 3.94 GiB for the same 51;
  the first is the mean of the 31 that carry the image (6.10,
  reproduced),
  the second of all 51,
  and the page does not say so.
- Proposal 215 and 236 give a worktree add "about 6.5 GiB";
  the record says 6.1 GiB.
  6.10 GiB is 6.55 decimal gigabytes:
  the proposal's number is the record's in the wrong unit.
- Record 207 to 208 gives the dataset's content as "3.69 GB";
  3,966,238,720 bytes is 3.69 GiB and 3.97 GB.
- Record 155 gives the live worktrees at "02:41";
  the `du` that holds 206.57 GiB ran at about 02:34 to 02:35 (file times;
  the proposal says 02:35).
- Record 325 to 328 says the datasets' `used` summed "over `zfs get -Hpo name,property,value used -r zpcachyos`" is 5,819,803,975,680.
  Run as written over the sampler's 14 datasets that sum is 18,996,732,518,400 (parents and the root counted with their children).
  The number matches the sum over the leaf datasets (5,819,470,192,640 at 02:12:19) or the root's own `used`,
  so the identity (within 0.4 percent) holds with the method described wrongly.
- Record 12 says the measurements were taken "between 02:10 and 03:10";
  the last commit is at 02:49:19 and the merge at 03:04:20.
- Record 50 to 56 says "the five mounted caches under home are exactly that" and lists six datasets (the sixth,
  `libvirt-images`,
  is mounted at `/var/lib/libvirt/images`,
  not under home).
- Record 685 to 686 (a repeated clause,
  finding 11).

What would mend finding 14:
recompute each figure from the file named and correct the text:
the third largest round is 6.17 GiB;
say which mean is meant;
use 6.1 GiB (or 6.55 GB) in the proposal;
write 3.69 GiB;
give the time of the live `du` as 02:35;
describe the sum as over the leaf datasets or as the root's `used`;
correct the time range of the measurements;
say six datasets.
Option 1's citations (a file about btrfs clone domains and a command the copy code does not run) are in finding 11 and are listed there so they are not lost when the option is rewritten after finding 1.

### Finding 15: the report claims more than `keep/` holds

Seriousness:
minor.
The report (not one of the two pages) says "Every number here comes from a command whose output is in `keep/`."
The probe and control readings (finding 5) are not in `keep/`,
and the readings of the coordinating session (1,524.10 and 1,236.87 GiB,
from two readings of one program) are in no file.
The subtraction (287.23) reproduces;
the two readings cannot be re-read.
Mend:
copy the probe and control outputs into the evidence folder the record cites;
say the two df readings come from the session's brief.

### Finding 16: the two evening readings are one program's, and nothing else bounds the fall

Seriousness:
minor.
Record 549 to 552 says so.
It is kept as a finding because every ratio in the pages divides by 287.23.
The record's account of why `df` and `zpool get free` differ by the pool's slop (about 111 GiB;
111.5 GiB from `allocated` plus `free` today divided by 32) is right and is why a loss of availability and a loss of free space are the same number here;
the page should say that this is the reason the two readings can be subtracted.
Mend:
state the two readings' source (the coordinating session's brief),
say no other reading bounds the fall,
and give the slop as the reason availability and free space move together.

## What the image's move at 02:54:48 changes (item 6 of the brief)

Statements about a machine that no longer exists in that form,
and whether they say so (none does):

- Record 206 to 209 and 217 to 221 (the mount holds the image;
  a worktree "has no mount there,
  so the wrapper's ignored-state copy puts the image into the worktree").
  The worktrees made since carry no image.
- Record 33 of 38 worktrees "standing at 02:38:22" carry it:
  dated,
  true when written,
  now 24 of the 28 older ones.
- Record 620 to 622 and 587 to 633:
  commands that count images now count the old ones left in older worktrees.
- Proposal 55,
  64 to 69 (Option 1's "What it gives up"),
  73 to 76 (the saving),
  272 to 296 (Option 6),
  430 to 432 (question 1),
  391 to 396 (ranking reason).
- Record and proposal lead sentences naming `zpcachyos/nosnap/vm-builder-output` as holding the image (record 55 to 56 and 206 to 208;
  proposal 27 to 28).
- The proposal's "owner's answer of 2026-11-29 already sends the builder's output" to the cache folder (65 to 69):
  now done,
  by the session's pick,
  veto open.

What the move does not change:
the 48-versus-101 finding,
the staging folders,
the pruning times,
the first-reading survivors,
questions 2 and 3's substance.

## The questions as I would put them

No question about the wrapper's rule:
it goes to the owner as a note,
with the veto open,
because the image is already in the cache folder and a round that makes the wrapper leave out whatever another file system holds is started.

Note for the owner (not a question):
"Since 2026-11-30 02:54:48 the builder's disk image is in the account's cache folder and the checkout's mount holds nothing;
worktrees made after that carry no copy of it.
The round `git-policy-cli-an-ignored-state-copy-that-cannot-finish-stops-costing-and-never-takes-what-another-file-system-holds`,
started 02:55,
makes the wrapper leave out whatever another file system holds.
On 2026-11-29 between 19:00 and 23:00,
at least 95 full copies of that image were caught by the hourly snapshots,
each costing the pool about 3.74 GB if it is a real copy,
as the two copies measured were;
the cause of the evening's fall of 287.23 GiB in available space is only partly measured (image copies,
a hold of deleted bytes by the hourly snapshots that was not measured against the fall,
and a remainder nobody could attribute),
and the frees inside the evening were not measured.
Say if you want any of this undone."

Question 1 (scratch):
"A round's scratch folder,
`~/temp/agent`,
is part of the `/home` dataset,
which is snapshotted every hour and the last 25 kept.
On the evening of 2026-11-29 scratch grew 4.37 GiB (25.53 GiB at 19:00 to 29.90 GiB at 23:00),
about 0.7 percent of what the home snapshots recorded written in those hours.
By the repository's rule,
scratch expires a day after its last change and a round's lasting reports are copied into the repository.
Do you want `~/temp/agent` moved to a dataset that has no snapshots?
If yes,
space freed in scratch comes back at once,
and a folder of a round whose reports are not yet in the repository has no hourly copy to restore from after a power loss or a mistaken delete.
If no,
nothing changes.
Answers:
yes,
no,
or ask me again after a night of the sampler."

Question 2 (worktree snapshots,
only the snapshot choice):
"The ZFS worktree design you accepted on 2026-11-19 gives each worktree its own dataset,
and removing a worktree destroys that worktree's own snapshots with it.
Do you want the hourly snapshots of `/home` to cover each worktree while it lives?
If yes,
an hour of a worktree's uncommitted work can be restored,
and deleted or rewritten files in a live worktree stay allocated up to 25 hours.
If no,
a worktree's uncommitted work has no restore,
and space returns as soon as a file is deleted.
Choosing no would,
as I read the wrapper's decided coverage (nine datasets left out of the snapshots),
add the worktrees' container as a tenth and change that coverage;
by your answer of 2026-11-26 the agent applies such a change and logs it.
Plan step 22 measures this;
you may answer now or leave it to that measurement."

The order of work is not asked:
it is the accepted plan's.
Option 7 (the history and the guard's limit) stays with the owner as the proposal says,
and is not put as a question.

## A limit this read breached

Two `systemctl` calls were made without `--user`:
`systemctl --no-ask-password list-timers --all` and `systemctl --no-ask-password list-unit-files`,
both read-only listings of the system manager.
No other limit was crossed:
every `systemd-run` carried `--user`,
no `sudo`,
no command that changes a pool,
a dataset or a snapshot,
no environment printed,
Git run as plain `git`.
The timer intervals under "What is sound" (sanoid every 15 minutes,
the guard every five) rest on that read;
the journal's own timestamps for `sanoid.service` and `zfs-space-guard.service` (every 15 and every five minutes) agree with it.
Reading `/home/.zfs/snapshot/...` makes the kernel mount those snapshots read-only,
as the round's own reads did.

## What is sound

- The four snapshot `written` figures (281.96,
  151.19,
  76.61,
  136.34 GiB,
  646.10 together) and `used` figures (76.07,
  29.00,
  30.72,
  107.95,
  243.74) reproduce from `zfs list -t snapshot -Hp -o name,creation,written,used -s creation zpcachyos/ROOT/cos/home` read today.
  Each snapshot's `creation` confirms the correction that a snapshot's `written` covers the hour before it;
  the pages use 19:00 to 23:00 correctly.
- Every `du` total in the pages reproduces from the round's files:
  worktrees 90.36,
  361.35,
  429.08 and live 206.57 GiB;
  scratch 25.53,
  28.17,
  27.92,
  32.66,
  29.90,
  33.90,
  39.30 GiB;
  whole of home 646.58 and 576.52 GiB;
  the entrants 68 = 17 staging plus 51,
  271.23,
  70.24 (mean 4.13) and 200.99 (mean 3.94) GiB;
  31 of the 51 carry the image and average 6.10 GiB (`review keep/recompute-the-records-numbers.py`,
  output `review keep/recompute-output.txt`).
  Hour attribution of the snapshot-directory names (`autosnap_2026-11-30_01:00:30_hourly` as 20:00:30 local) is right throughout.
- The per-snapshot worktree image counts (11,
  42,
  56,
  53,
  59,
  42,
  37, 35) reproduce by direct `stat`.
- The sampler windows and the pool identity reproduce arithmetically (finding 7,
  finding 14 for the method).
- The control's readings are corroborated by the sampler rows and by this read's own copy.
- The quoted `sanoid.conf` and guard lines match the live files;
  `sanoid.timer` every 15 minutes and `zfs-space-guard.timer` every five minutes are as stated;
  the guard's journal is non-empty and holds no `destroying` line for the evening;
  the sanoid source lines cited (`/usr/bin/sanoid:1077`,
  1099 to 1103) are `skip_children` and recursion as described.
- The slop figure:
  about 111 GiB,
  as stated.
- Nothing in either page changes a dataset,
  a snapshot policy or the guard as if decided.
  The proposal says "A proposal,
  not a decision" (line 5),
  leaves Option 7 to the owner (300 to 303),
  and says the owner picks the narrowing in Option 2 (103 to 108).
  The record says it created and destroyed no snapshot.
- The record keeps its own earlier wrong reading ("`du` does not count a reflink copy") as a warning rather than deleting it,
  and lists what it could not attribute (the 110.0 GiB,
  the clone-shared fraction,
  the datasets without snapshots).

## What I did not check, and why

- The two evening availability readings (1,524.10 and 1,236.87 GiB):
  they are the coordinating session's,
  in no file;
  the past cannot be re-read.
- The night's wrapper binary against the source I read.
  The decision record says `0.6.1-alpha.57` was installed at 02:50;
  I read the repository's current `worktree_copy_stage_file_copying.rs`.
  The record's control (made by a wrapper at 02:10) and this read's copy agree with that source's outcome.
- The refusal itself inside the kernel (`EXDEV` from `zfs_clone_range`):
  no tracing was run.
  The reason in finding 5 is a reading of source plus `zfs get keyguid`;
  the outcome is measured.
- A copy from the night's own source dataset:
  `zpcachyos/nosnap/vm-builder-output` is empty now,
  and the file is in `zpcachyos/nosnap/user-cache`.
  The two datasets are alike in the properties that bear on the call (both encrypted,
  own master key,
  128K record size),
  and the record's control used the night's source.
- No `du` was run by this read (the round's files suffice);
  all sizes come from the round's `du` files,
  and the recount used `stat` of single paths in snapshots.
- The sizes of home's other folders,
  which are named in the `du` output of the whole of home:
  not read,
  not named here ("other folders of the home folder").
- `zdb`,
  `zpool history`,
  `zfs diff`:
  need a privilege I do not have.
- The Fedora thread's content and the `unix.stackexchange.com` page (403 to `curl`).
- The pnpm study the design cites ("When a copy still shares blocks").
- The accuracy of the `used` of snapshots that no longer exist (the previous evening's prunings):
  destroyed,
  no record kept,
  so the amount the five prunings freed is not known.
- Whether the staging folders' images are all real copies:
  I measured only two copies (the record's control,
  mine),
  and both were real;
  the 95 and 101 are counts of files,
  and their cost per file is an extension of those two.
- Whether question 2's `keep/` loss is as bad as the page says;
  I read the repository's rules,
  not the owner's mind.
- The pages' rendering and lint:
  the round ran them;
  I did not.

## Scratch folders made

- `/home/user/temp/agent/gate-read-of-the-free-space-record-and-proposal-2026-11-30/` (parent of everything below,
  mode 700)
- `/home/user/temp/agent/gate-read-of-the-free-space-record-and-proposal-2026-11-30/keep/` (this review,
  the three scripts,
  their three outputs)
- `/home/user/temp/agent/gate-read-of-the-free-space-record-and-proposal-2026-11-30/copy-of-the-image-for-the-one-measurement/` (empty;
  the copy is removed)
- `/home/user/temp/agent/gate-read-of-the-free-space-record-and-proposal-2026-11-30/openzfs-source-at-zfs-2.4.4/` (shallow clone of tag `zfs-2.4.4`)
- `/home/user/temp/agent/gate-read-of-the-free-space-record-and-proposal-2026-11-30/kernel-source-files-at-v7.3.6/` (two files)
- `/home/user/temp/agent/gate-read-of-the-free-space-record-and-proposal-2026-11-30/rust-std-source-files/` (std source files at the toolchain's commit and master)

Nothing of this read is left running:
the three scripts ended;
the one capped scope ended with its script.
