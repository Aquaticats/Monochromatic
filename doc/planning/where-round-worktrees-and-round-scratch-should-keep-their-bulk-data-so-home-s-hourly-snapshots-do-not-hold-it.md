# Where round worktrees and round scratch should keep their bulk data, and the answer that stands without a question

Status:
unapproved and non-final.
A proposal,
not a decision,
and it changes nothing on this machine.
The owner declares completion.

Written 2026-11-30 by a Pi run,
from the measurements in
`doc/troubleshooting/worktree-adds-copy-a-git-ignored-disk-image-into-the-hourly-snapshotted-home-dataset.md`,
whose numbers this page reuses without repeating their commands.
Revised three times the same day.
The first revision answered that page's first gate read;
the second answered the second,
twenty-seven findings,
in the record's section `The second gate read of 2026-11-30, finding by finding`,
and every figure here is one the record states after that answer.
This revision answers a third read of this page,
twenty-five findings,
begun at 2026-11-30T14:23:09-05:00 and written at 14:44:52:
it is a second pass by a reader of the same vendor,
never an independent review,
and the section `The third gate read of 2026-11-30, finding by finding` below says which of its findings held.
The measurement files both pages rest on are in
`doc/troubleshooting/worktree-adds-copy-a-git-ignored-disk-image-into-the-hourly-snapshotted-home-dataset-evidence/`.
This page ends on no question.
Both it asked are withdrawn.
The second was answered by the owner on 2026-11-18 and the design accepted the next day carries that answer,
so a note with the record's path and lines stands in its place,
open to a veto.
The first is not asked:
the answer recorded on 2026-11-17 stands,
and the quantity that would justify asking again was measured by the third read and is small.
The section `The recorded answer, and why no question replaces it` below gives both answers,
keeps the record's own words apart from a session's gloss of them,
and sets out what a later design of the move would have to settle.

## What has to be decided, and why now

`/home` is one ZFS dataset,
`zpcachyos/ROOT/cos/home`,
snapshotted every hour by sanoid with 25 hourlies kept
(`/etc/sanoid/sanoid.conf`,
`[template_home]`).
A snapshot holds every block the dataset referenced when it was taken,
so what a round writes and then deletes stays allocated until the snapshot holding it is pruned.
A snapshot lives 25 hours and one second to 25 hours,
15 minutes and 37 seconds,
measured over thirteen prunings in the journal of `sanoid-prune.service`
(`prunings-of-home-2026-11-30.txt` in the evidence folder).

What that cost on 2026-11-29 is three things,
and this page states each separately because one of them was never measured:

- **the copies of one git-ignored disk image,
  which are measured.**
  The checkout held a 3,966,238,720-byte image on a dataset of its own mounted inside it,
  and a worktree's ignored-state copy put that image into the worktree as an ordinary file of the home dataset.
  The four hourly snapshots taken between 20:00 and 23:00 caught **101 distinct image files** that the 19:00 snapshot did not hold,
  **95 of them at full size**,
  and 31 of the peak hour's 51 round-named entries carried it,
  so "every add" is not what the counts show.
  **The two copies measured each cost the pool about 3.74 gigabytes** of real allocation,
  one 3,740,114,944 bytes and the other 3,744,153,600,
  because the two datasets have different master keys and a clone between them is refused
  (the record shows that reason against OpenZFS 2.4.4's source,
  and `zfs get keyguid` on this machine).
  At the smaller of the two,
  95 copies are 330.91 GiB,
  which is more than the whole net fall of the evening,
  and no share of the fall is computable from these figures.
  The move described below has already stopped this cause for this image.
- **the hold of deleted bytes by the hourly snapshots,
  which has figures that are not a part of the fall.**
  The four snapshots created at 20:00:30,
  21:00:01,
  22:00:01 and 23:00:03 record 646.10 GiB written for the hours from 19:00 to 23:00.
  That is the dataset's own accounting,
  which counts a cloned block at full size,
  so it is a ceiling on real writes and not a measurement.
  The hold has figures of its own and none of them divides the fall:
  the four snapshots' `used` is 243.73 GiB together,
  which is space each references exclusively,
  and home's `usedbysnapshots` was 843,965,632,512 bytes at 02:12:19 and 1,074,087,153,664 bytes at 06:47:11.
  What no figure does is divide the evening's 287.23 GiB into hold and other,
  and "What would have to be measured" names what would.
- **a remainder that nothing attributes.**
  The pool's net fall was 287.23 GiB between 18:49:52 and 23:49:53,
  from two readings of one program that prints `statfs` availability.
  Five of home's hourlies were pruned inside that window,
  and what each gave back is in no record.

The workload this must serve is the one the machine actually runs:
dozens of rounds at once,
each with a worktree and a scratch folder,
some carrying gibibytes of build output,
over a home dataset that is the owner's protection against loss.

## What changed on 2026-11-30, before this page was merged

Four things happened after the first version of this page was written,
and each changes what an option below would buy.

- **The image moved out of the checkout at 02:54:48.**
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  section "The old VM image is moved out of the checkout into the builder's cache folder:
  the session's pick,
  veto open",
  records the copy at 02:53:16 and the removal of the originals at 02:54:48.
  It says in its own words,
  under the heading `The old VM image is moved out of the checkout into the builder's cache folder`,
  "The owner did not decide this" (line 2287 as read on 2026-11-30):
  it rests on the owner's standing instruction that the session make non-destructive choices itself,
  with the veto open.
  Measured at 2026-11-30T04:08:15-05:00:
  31 worktree directories stand,
  6 were born after 02:54:48 and **none of them carries the image**,
  and 22 of the 25 older ones carry it.
- **The dataset the image was mounted from was destroyed at 05:24:32.**
  The owner's answer of 2026-11-30 chose "Destroy it",
  and `zpcachyos/nosnap/vm-builder-output` no longer exists
  (its "Four answers of 2026-11-30 at about 05:22",
  the subsection on that dataset).
  `package/vm-builder/cli/output` is an ordinary Git-ignored folder of the checkout now,
  so no file system is mounted inside the checkout anywhere.
  Read at 2026-11-30T06:47:11-05:00:
  the pool holds seven datasets without snapshots and none of them is mounted under the checkout.
- **A round mended the wrapper,
  and its work is in a release.**
  The same record says at its "What is open" that the wrapper "still copies whatever large ignored file or mounted file system a checkout holds",
  and that the round `git-policy-cli-an-ignored-state-copy-that-cannot-finish-stops-costing-and-never-takes-what-another-file-system-holds`,
  started at 02:55,
  mends that.
  That branch was merged into `origin/main` at `059db1f982`,
  whose `git log --format=%cI` is 2026-11-30T04:21:27-05:00,
  and its module makes a copy stay on "the checkout's own file system",
  so "a mount point inside a checkout is left out whole and said in one line".
  The rule first rides in the release `0.6.1-alpha.58`
  (`3d083152cc`,
  2026-11-30T09:45:54Z),
  and the wrapper installed here,
  `0.6.1-alpha.57`,
  cannot hold it:
  the rule's commit `b7b0a0e627` is not an ancestor of `0.6.1-alpha.57`'s release commit `f7c23421e9`.
  That is Option 1 below,
  on `main` and in a release.
  What this page's figures rest on is the measurement,
  not the wrapper.
- **Two stage folders that still stand hold the whole image.**
  At 06:41:45 three folders named `.cli-git-worktree-copy-<id>` stand under `.claude/worktrees`,
  and two of them hold the image at 3,966,238,720 bytes each.
  The owner's answer of 2026-11-29 is that a later stage folder whose maker is gone is deleted whole,
  and the record's section on the fourteen leftover folders says the round above takes up the three that stand.
  The rule that removes one has been released since `0.6.1-alpha.56`,
  so these three are not a missing release but a case of the rule's own conditions,
  which the record states and this page does not re-derive.

## The options

Each option is worked through to its disqualifying problems.
"What it would have saved that night" names the quantity it is a saving of:
space of the window's accounting never written,
or space of it given back sooner.
No option is ranked by how much work it is,
and an option that saves nothing measurable says so.

### Option 1: stop copying another file system's contents into a worktree

How it works.
The wrapper's ignored-state copy walks the checkout and copies what it finds into a new worktree,
with no notion of a file system boundary.
The round named above reads each entry's device number with a `stat` and leaves out every entry on a file system other than the checkout's own,
so a mount point inside the checkout becomes an empty directory and one line says so.
For this machine the path it named,
`~/Monochromatic/package/vm-builder/cli/output`,
is an ordinary folder of the home dataset since 2026-11-30T05:24:32-05:00,
so the rule now names no path here at all;
what it buys is the next file system mounted inside the checkout.

What it stores or changes for good.
One rule in the ignored-state selection and its tests,
in `0.6.1-alpha.58` and on `main`.
No dataset,
no mount,
no snapshot changes.

What it gives up.
A worktree no longer receives whatever another file system holds,
which is a behaviour change for anything mounted inside the checkout later;
the one line the wrapper prints is what makes it visible.
For this image nothing is given up:
a round that needs it reads it where the builder writes it,
`~/.cache/monochromatic-dev/vm-builder/output/`.
A round that builds an image inside a worktree writes it to the shared cache folder rather than to a private copy,
so two rounds building at once share one output path.
The place a `keep/` folder stands is untouched.

What it would have saved that night.
The measured term is the image copies:
95 full copies caught by the evening's snapshots,
the two measured at 3,740,114,944 and 3,744,153,600 bytes of pool allocation each.
What that was as a share of the evening's fall is not computable,
because the window also freed space whose size is unrecorded.
For this image the rule delivers no space at all:
the 95 copies were saved by a file move on 2026-11-30 and not by the rule,
so what this option delivers from here is the next file system mounted inside a checkout.
This page's ranking places it on the size of the cause it addresses,
which is the only option here that addresses writes,
and not on what its release delivered for this image.

Disqualifying problems.
- None is left that disqualifies the rule.
  The image is out of the checkout and the rule is in a release,
  so this is not an option to weigh but the state of the wrapper.
- It does not touch the hold of bytes already written and deleted,
  or the remainder.
- Whose act the rule was:
  the session's,
  on the owner's standing instruction,
  with the veto open,
  which the decision record says in its own words,
  under the heading `The old VM image is moved out of the checkout into the builder's cache folder`,
  at line 2287 as read on 2026-11-30,
  "The owner did not decide this".

### Option 2: give the worktrees place a dataset of its own, whose snapshots die with it

How it works.
This is the project's own ZFS worktree design,
narrowed.
The design was accepted on 2026-11-19
(`doc/decision/cli-git-zfs-worktree-design.md` lines 5 and 27 to 30),
and its implementation plan the same day,
so the build order is the plan's and not this page's.
`doc/planning/cli-git-zfs-worktree-design-proposal.md` puts the checkout on
`zpcachyos/ROOT/cos/home/monochromatic-git-checkout` and each managed clone in
`.../monochromatic-git-worktree-clone-datasets`,
an unmounted container whose children mount at `~/Monochromatic/.claude/worktrees/<name>`.
The add is a snapshot clone of the checkout dataset (rung 1,
that proposal's line 2318),
which shares blocks without copying them.
The design says home's sanoid recursion reaches both siblings and each clone,
and that each clone needs its own snapshots (lines 612 to 616);
the owner's answer of 2026-11-18 is that worktree clones are snapshotted like the rest of home,
and the project's destroy-at-once policy removes a clone's snapshots with the clone,
so a removed worktree's bytes come back at removal instead of at 25 hours later.
Neither that answer nor the destroy policy is a question on this page;
the note at the end of it gives the record and the lines.

What it stores or changes for good.
Two datasets and,
for each clone,
one child dataset and a `mountpoint=legacy` mount;
the snapshot configuration's exclusion list,
its sanoid order,
the marker property,
`doctor`'s `sanoid-coverage` and `space-guard-scope` lines,
and the guard's reported limits.
It is a layout change that every later reader of `~/Monochromatic/.claude/worktrees` has to know about.

What it gives up.
- Rollback of a worktree's contents.
  Today the hourly snapshot of home can give back an hour of a round's uncommitted work in a worktree.
  Under this option a worktree lives in a dataset whose snapshots die with it,
  so a worktree removed by mistake takes its uncommitted work with it.
  The round's `keep/` folder is unaffected:
  it is scratch,
  not worktree.
  Which snapshots a clone keeps is not a question on this page:
  the owner answered it on 2026-11-18 and the accepted design carries the answer,
  and the note at the end of this page gives the record and the lines.
- Same-dataset reflinking,
  until the checkout moves.
  After this change the checkout and every worktree are different datasets,
  so rung 2's `FICLONE` no longer reaches across them and the add falls to rung 3,
  which the design describes at lines 2371 to 2379:
  "`FICLONE` returns `EXDEV` across datasets,
  but a successful `copy_file_range` can share blocks across datasets with the same data key.
  An encryption root alone is not the same key".
  The design's one-time move puts the checkout on its own dataset under the same parent,
  and whether the copy then shares blocks is what plan step 22 measures,
  whose "retention and performance comparison of clone add against ordinary Git" is where that cost belongs.
- A power loss costs a worktree's uncommitted work,
  where today it may be recovered from the last hourly snapshot.

What it would have saved that night.
Not writes but hold.
The worktrees place's net change from 429.08 GiB at 23:00 to 206.57 GiB in the live `du` at 02:35:56 is 222.50 GiB
(460,716,622,848 bytes less 221,804,242,944),
and that is a net change of one place between two instants of different kinds,
a snapshot's `du` and a live `du`,
and not a bound on anything.
Removals are that fall plus whatever was added in the same hours,
and new worktrees were made in those hours,
so the number is a floor on removals and never a ceiling.
The part of it that happened inside the evening's window,
before 23:49:53,
is in no file either,
and a net fall of a place over two hours is not a sum of removals.
An earlier version of this page called the 222.51 GiB a ceiling;
this page states no ceiling for this option.

Disqualifying problems.
- It changes what a snapshot of home means for a worktree,
  and the design's own guarantee
  ("Each living clone pins its checkout origin") is about the clone's history,
  not about uncommitted work.
- Its reflink cost is real and lands on every future worktree add unless the checkout moves to a dataset of its own,
  which the design's one-time move is what achieves,
  and the sharing is unproven until step 22 measures it.

### Option 3: give round scratch a dataset without snapshots

How it works,
step by step,
because each step costs something.

1. A new encrypted dataset `zpcachyos/nosnap/agent-scratch` is created under the container that
   `zpcachyos/nosnap/cargo-build` already lives in,
   with a key of its own and with properties chosen rather than inherited (see the last paragraph here).
   Every dataset of this pool sits under one encryption root and each carries its own key,
   and `zfs get -Hp -o name,property,value,source keyguid` reads a different value on home,
   on `zpcachyos/nosnap/user-cache` and on `zpcachyos/nosnap/cargo-build`
   (`zfs-readings-of-2026-11-30.txt` in the evidence folder),
   which is why a copy between two of them cannot share a block.
2. The 31.00 GiB the folder holds is copied into it while rounds run.
   That copy is real and cannot share blocks,
   because a copy between two datasets whose keys differ is refused a clone
   (the record's `Why a copy between these two datasets cannot be a clone`).
   It is a floor on the work:
   `du` over the folder could not read one directory inside it,
   so some bytes cannot be read by this account and so cannot be copied by it,
   and an earlier version of this page dropped that limit.
3. It is then mounted at `~/temp/agent`.
   ZFS here mounts a dataset over a folder that already holds files,
   because the `overlay` property is `on`
   (`zfs get -Hp -o name,property,value,source overlay zpcachyos/ROOT/cos/home` reads `on` with source `default`
   at 2026-11-30T15:37:53-05:00;
   `man zfsprops` says `on` is the default for Linux and FreeBSD file systems,
   and OpenZFS 2.4.4's `lib/libzfs/libzfs_mount.c` refuses a populated folder only when the overlay flag is not set).
   So the old files stay in `/home` under the mount,
   hidden from everything that reads the path,
   still allocated and still in every hourly snapshot,
   until someone deletes them.
   An earlier version of this page said the default refuses that mount,
   and quoted `man zfs-mount`'s `-O` for it;
   the quotation stands and the conclusion drawn from it does not.
   A process that holds the folder keeps writing to the old one after a mount swap,
   which is general mount behaviour and was not tried here,
   so the rounds running at the moment of the swap have to be stopped or expected to lose the old folder.
4. An exclusion section for the new dataset is added to `/etc/sanoid/sanoid.conf` below home's,
   with `autosnap = no`,
   plus the marker property
   (the order and the words are `doc/runbook/zfs-sanoid-coverage-and-the-space-guard.md`'s).
   The live file has no `recursive = yes` and no section for any `nosnap` dataset,
   so the section is not needed for the snapshots taken today;
   the design names exclusions now so that a later recursive ancestor cannot pull a dataset in.
5. The wrapper's coverage list gains the dataset,
   and `doctor`'s `sanoid-coverage` line reports it when the tree and the list disagree.

Who applies it.
The agent,
and this page asks no yes for it:
no question stands at the end of it.
A change of this size to this machine is the coordinating session's to make,
not a run's,
and it waits on the owner saying they want the move.
An earlier version of this page said "only on the owner's yes to this question",
and an earlier one still said "as your answer of 2026-11-26 says";
that answer covers the ZFS route's own host setup
(`doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md`,
"Every other change the route makes to this machine"),
and a new dataset for scratch and a 31 GiB migration are not a step of that route.

What it stores or changes for good.
One dataset with a key of its own,
one mount,
one excluded section,
one marker property,
and one entry in the wrapper's coverage list with its tests.
Its `sync` and compression settings are the owner's choice:
home is `standard` and `zstd-3` with a 32768-byte record size,
while the two datasets beside it under `zpcachyos/nosnap` are `disabled` and `on` with 131072,
and `sync=disabled` would add a second exposure on a power loss to the one the change already carries.
Scratch holds reports and is not a cache.
A design of the move would have to state a default
(home's `standard` and `zstd-3`,
say) and leave the veto open,
because a yes to the move as this page first put it settled neither.

What it gives up.
- The hourly copy of scratch,
  and with it the restore of a `keep/` folder
  whose reports and measurements have not yet been copied into the repository,
  after a mistaken delete.
  That protection is already weak by the repository's own rules:
  scratch under `~/temp` expires a day after its last change,
  the session that started a run writes its lasting reports,
  logs and measurements into the repository's records
  (`AGENTS.md` rule `SXD`),
  and no one is to count on scratch surviving a reboot (rule `RBT`).
  What is lost is the last hour before a mistaken delete,
  which is exactly when a report is worth most.
  A power loss is the weaker half of that benefit:
  the hourlies sit in the same pool as the folder they protect,
  so they help nothing if the pool cannot be read (rule `RBT`),
  and home is `sync=standard`,
  where a committed write survives a power loss.
  That last part is reasoning from the setting,
  and no power loss was measured here.
  An earlier version of this page put the power loss first and said nothing of either point.
- About 31 GiB of pool space for a day:
  the copy is written while the old bytes stay held by the twenty-five hourlies,
  so the change costs space before it returns any.
- Cross-dataset sharing in both directions,
  which this page does not measure:
  the pool's `bcloneratio` is 189.42 at 2026-11-30T15:37:53-05:00,
  a ratio for the whole pool and not for scratch,
  and most of what it counts sits in one dataset of the caches:
  `zfs list -r -Hp -o name,used` gives `zpcachyos/nosnap/cargo-build` 5,076,071,317,504 bytes,
  4,727.3 GiB,
  against the pool's whole allocation of 2,608,171,859,968 bytes,
  2,429.0 GiB.
  How much scratch shares with the checkout is in no record;
  a walk of the tree or `zdb` would show it.
  A tree a round copies from the checkout into scratch stops sharing blocks,
  and so does a result it moves into the repository.
  An earlier version of this page said that sharing is "not a small thing" on the strength of that pool ratio,
  which says nothing about scratch.
- Any lever on scratch's growth from the space guard:
  `/usr/local/sbin/zfs-space-guard` destroys the oldest `autosnap_*` snapshots of one dataset,
  `zpcachyos/ROOT/cos/home`,
  and a dataset with no snapshots is not one it can free anything from.

What it would have saved that night.
The measure of the benefit is what a snapshot holds that the live tree no longer has,
because that is what returns at once under the change,
and not the net growth of the place:

- 9.16 GiB of scratch stood at some snapshot's peak of the evening and was absent or smaller in the 23:00 tree,
  counted per folder over the five `scratch-<snapshot>.tsv` files:
  9,832,809,472 bytes,
  from `recompute-every-figure-the-pages-state.py`;
- the gross folder-hour growth over the same four hours is 14,525,074,944 bytes,
  13.53 GiB,
  2.09 percent of the 693,738,405,888 bytes,
  646.09 GiB,
  the four snapshots recorded;
- the largest growth of one folder in one hour of the window is 2.69 GiB,
  in the hour to 20:00;
- the net growth of the place over the window,
  4.37 GiB from 25.53 GiB to 29.90 GiB,
  is not the benefit and an earlier version of this page gave it as one.

The 9.16 GiB is neither a floor nor a ceiling of what the change returns,
and it is biased in both directions:

- low,
  because churn inside a folder that ends the window the same size is invisible to a per-folder `du`;
- high as a figure of pool bytes,
  because `du` counts a block shared with a clone at full size in each place that holds it,
  which the paragraph on Option 4 says of every `du` figure here.

The third read of this page measured what the snapshots hold of scratch over three of the 25 hourlies,
and gives 22.51 GiB with its own limits in each direction;
that figure and those limits are in the section `The recorded answer, and why no question replaces it` below,
and it is the figure a later design of the move would start from.

Against that,
all of home's snapshots held 1,074,087,153,664 bytes at 2026-11-30T06:47:11-05:00,
which is a counter of the dataset and not a `du` of it,
and scratch's part of that was unmeasured until the third read sampled it at about two percent.
A whole night of the per-folder `du` of scratch inside each hourly snapshot,
as the record's own reading did for four hours,
would give a figure for any window rather than for one sample;
it is worth taking whichever answer to the scratch question stands,
and it is not an option.

Disqualifying problems.
- The owner's protection of a round's unlanded reports is the thing traded away,
  and the trade is worst exactly when it matters,
  a mistaken delete in the hour before a round ends.
- It does not remove the evening's largest item,
  which was writes and not scratch.
- It costs a day of double storage before it returns anything.

### Option 4: a warning when one worktree add or one round's scratch passes a measured size

How it works.
The driver already refuses to start a run below a free-space floor
(`package/pi-shared/subagent-driver/src/free-space-floor.ts`).
The same place gains a second measurement:
the bytes a worktree add writes,
and the bytes a run's scratch folder holds,
against a threshold taken from measurement.
The figures that would set it:
a worktree add that receives the image cost 6.10 GiB on the 31 of the peak hour's 51 round-named entries that carried it,
all 51 averaged 3.94 GiB,
round scratch ran from 25.53 to 32.66 GiB across the window and stood at 33.90 GiB at the 00:00 snapshot,
and the largest growth of one round's scratch in one hour was 2.69 GiB.
Those are `du` figures,
which count a clone-shared block at full size,
so a threshold set from them is a threshold on accounted bytes and not on pool bytes.

What it stores or changes for good.
One threshold and its rationale,
in the driver,
and a line in its output.

What it gives up.
Nothing but a line,
unless the threshold is made a refusal,
which ends a round that would otherwise run.

What it would have saved that night.
Nothing:
an add at 6.10 GiB would have tripped a threshold only if it had been set where the image is,
which is Option 1's decision and not this one.
Its value is the next unknown writer.

Disqualifying problems.
- A threshold set from one night's figures is a guess about the next night,
  and nothing in it changes what the pool holds.

### Option 5: hand build output from one rented machine to another without it landing here

How it works.
The `guest-build-measurement-*` rounds already do this:
the build runs in a guest on a rented machine and the test runs in a guest on another,
and what crosses this host is what the round keeps.
The rule would be a brief's rule:
no round stages a gigabyte of build output in `~/temp/agent` when it can be copied between the two rented machines directly.

What it stores or changes for good.
Nothing on this machine.
It is a rule for briefs.

What it gives up.
The host as a staging point,
so a round that must inspect the bytes has to fetch them.

What it would have saved that night.
Nothing measurable:
the guest-build rounds' host scratch stayed small,
and the night's bulk was worktrees,
not carried binaries.

Disqualifying problems.
- It is unmeasurable from this machine's records,
  so it cannot be ranked against the others on evidence.

### Option 6: put the builder's output on a mount inside each worktree instead of a copy

How it works.
`zpcachyos/nosnap/user-cache`,
which holds the image now,
is mounted read-only at each worktree's `package/vm-builder/cli/output` by the descriptor-mount machinery the design builds for clones,
instead of the ignored-state copy filling it with bytes.
Read-only is what answers the shared-folder objection:
no two rounds can write one folder if neither may write it.

What it stores or changes for good.
One mount per worktree,
and the wrapper's mount bookkeeping.

What it gives up.
A round that builds an image inside a worktree cannot write it there,
and a mount under a worktree is the "misplaced attach" hazard the design devotes a section to.

What it would have saved that night.
none that Option 1 does not already deliver.
The two remove the same 95 copies,
and Option 1 removes them without a mount,
so this option's measured effect is a subset of an option above it.

Disqualifying problems.
- The design's own record treats a mount made after a unit starts as invisible to a confined reader,
  and the mount is the hazard rather than the cure once the copy is gone.
- It is ranked below Option 1 on delivery and not on effort:
  it delivers nothing Option 1 does not.

### Option 7: shorten the hourly history, or move the guard's limit

These are the owner's,
named only as what they are:
the snapshots of home are the owner's protection against loss,
and this page does not trade them.
`sanoid.conf`'s `hourly = 25` and `zfs-space-guard`'s `LIMIT=${LIMIT:-85}` both decide how long the hold lasts and when the guard steps in.

How it works.
A smaller `hourly` count frees each hour's bytes sooner;
a lower `LIMIT` makes the guard act earlier.

What it stores or changes for good.
Two numbers,
and less of the owner's history.

What it gives up.
The owner's ability to go back a day.

What it would have saved that night.
No writes.
It shortens the hold for everything written under `/home`,
which is the part of the evening's cost no figure here measures.
A hold of 12 hourlies instead of 25 would halve each hour's wait;
how much space that returns is a property of what was written and not of this page's figures.

Disqualifying problems.
- It spends the owner's protection to buy space,
  and it is the only option here that does.

## What the options miss, and what was looked for

- sanoid itself.
  Version 2.3.0 has no path exclusion:
  with `recursive = yes` it copies the parent's settings onto every child dataset without checking whether the child has a section of its own
  (`/usr/bin/sanoid:1077` to `:1122`),
  so an exclusion is a child dataset whose section stands after the parent's,
  with `autosnap = no`.
  `skip_children = yes` skips all children,
  not some (`/usr/bin/sanoid:1103` to `:1107`),
  and `recursive = zfs` takes one `zfs snapshot -r` that no child can leave (`/usr/bin/sanoid:1080`).
  The live `/etc/sanoid/sanoid.conf` has no `recursive = yes`,
  so what this machine takes today is one `zfs snapshot` of the home dataset.
  There is no configuration that leaves one folder out:
  every option above that excludes anything is a dataset boundary.
- OpenZFS itself.
  A snapshot is of a dataset (`zfs-snapshot(8)`,
  `zfsconcepts(7)`);
  there is no per-path snapshot and no exclusion inside one.
  Block cloning (`zpool-features(7)`,
  `block_cloning`) would make a copy free if the two datasets shared a master key,
  which the datasets here do not:
  measured,
  `zfs get -Hpo value keyguid` reads a different guid for each.
  A quota on a worktrees dataset would bound the place but fail writes when reached.
- The left-behind stage folders.
  They are the wrapper's own staging of the ignored-state copy,
  and by file they held images in 2 to 22 of them per snapshot,
  17 of 37 standing in two or more snapshots and three in all seven from 19:00 to 01:00.
  No option above creates or removes one;
  the owner's answer of 2026-11-29 is that a later one whose maker is gone is deleted whole.
  The rule that removes one has been released since `0.6.1-alpha.56`,
  and three still stood at 2026-11-30T06:41:45-05:00,
  two of them holding the whole image;
  the record gives the rule,
  the clause that decides whether a stage is kept,
  and the reading it could not take.
  So this cause has a decided and released remedy and an unexplained residue,
  and it is not a question for the owner.
- Other projects.
  No usable outside source was found for the pattern,
  and an earlier version of this page cited one that does not carry it:
  <https://discussion.fedoraproject.org/t/zfs-partitioning-layout-recomendations/147199/6>,
  loaded on 2026-11-30T07:06,
  answers 200 and its post 6 is about keeping a Git repository of `/etc` up to date;
  its text holds no `auto-snapshot`,
  no `var/cache`,
  no `var/lib/containers` and no `var/lib/libvirt`.
  So the citation is withdrawn,
  and what remains here is this project's own rule:
the pattern is the one this machine already follows for its caches,
  put the ephemeral subtree on a dataset of its own and leave it out of the snapshot configuration,
  and its statement is `doc/planning/cli-git-zfs-worktree-design-proposal.md` rather than a stranger's thread.
- This project's own design.
  The ZFS worktree design already gives each worktree a dataset,
  and its "Space-pressure pruning" decision keeps the guard's current scope and reports what it cannot free.
  Option 2 is that design with the snapshot choice answered for worktrees,
  and the owner answered that choice on 2026-11-18;
  what the design leaves open is how much a live clone's snapshots retain,
  which plan step 22 sizes.

## Ranking

Ranked by one quantity:
the space of the evening's accounting that the option removes,
and,
where it removes no writes,
the space it gives back sooner,
with the figure and its measurement named beside it.
Effort is a cost and never a reason for a place in the list,
and neither is risk;
both are under each option's "What it gives up".

1.  Option 1,
    stop copying another file system's contents into a worktree.
2.  Option 2,
    give the worktrees place a dataset of its own.
3.  Option 3,
    give scratch a dataset without snapshots.
4.  Option 7,
    shorten the hourly history or move the guard.
5.  Option 4,
    warn on a measured size.
6.  Option 6,
    mount the builder's output into each worktree.
7.  Option 5,
    hand build output between the rented machines.

The reason for every adjacent pair:

- Option 1 above Option 2,
  because Option 1 removes writes:
  95 full image files caught in the evening's snapshots,
  two of them measured at 3.74 gigabytes of allocation each,
  where Option 2 removes no writes at all and can only give bytes back sooner,
  and what it gives back is the 222.50 GiB net change of one place that no file divides into removals.
  Option 1's saving was realised for this image by a file move on 2026-11-30;
  what it delivers from here is the next file system mounted inside the checkout.
- Option 2 above Option 3,
  because Option 2 changes when every byte in the worktrees place comes back,
  and Option 3's measured return is 9.16 GiB of scratch at a snapshot's peak of that window,
  with a gross folder-hour growth of 13.53 GiB beside it,
  against a worktrees place that grew 338.71 GiB over the same window.
- Option 3 above Option 7,
  because Option 7 returns nothing at any dated figure this page has read:
  what a shorter hold gives back depends on what is written after it.
  The figures this page holds that are larger than Option 3's do not order this pair either way:
  the oldest 13 of the twenty-five hourlies carry `used` of 347,333,951,488 bytes,
  323.48 GiB together
  (`zfs list -t snapshot -Hp -o name,used -s creation zpcachyos/ROOT/cos/home`,
  read at 2026-11-30T15:37:53-05:00),
  which is two orders of magnitude above 9.16 GiB,
  and the record leaves open whether `used` overstates what a pruning frees.
  So Option 3 is placed here on what it returns at once for a folder whose bytes this page has measured,
  and not on 9.16 GiB being more than Option 7 returns.
- Option 7 above Option 4,
  because Option 7 shortens the hold for everything written under `/home`,
  while Option 4 gives back none and only says something about it.
- Option 4 above Option 6,
  because Option 6 delivers nothing Option 1 does not already,
  and Option 4's delivery is a warning before a writer nobody has measured;
  that is a smaller delivery than Option 3's,
  which is why it sits below it.
- Option 6 above Option 5,
  because Option 6 names the 95 image copies as its effect,
  and Option 5 names no figure on this machine at all.

Two pairs this page cannot order on evidence:
Option 5 against anything,
because no reading here measures it,
and Option 2 against Option 7,
because neither the part of the 222.50 GiB that fell before 23:49:53
nor what a shorter hold returns was measured.
The order above puts Option 2 above Option 7 on the strength of the pairs it can order,
and that is a chain of two orders and not a measurement of the pair.
Option 3 against Option 7 is a third such pair,
for the reason given beside it:
the one figure of that order of magnitude is a counter this page does not divide into what a pruning frees.

"Both,
in this order" is reachable:
Option 1's rule is already in a release and changes nothing here,
Option 2 covers the hold for worktrees,
and the recorded answer on 2026-11-17 covers it for scratch,
so the two are separable and neither waits on the other.
A later design of the move would sit beside them and not inside any of them.

## What would have to be measured before any of this is built

- The hold itself:
  how much of an evening's fall is bytes a snapshot still holds.
  That needs a night with the sampler this project ran for two hours on 2026-11-30
  (`zpool get allocated,bclonesaved` and the per-dataset `nwritten` counters every few minutes)
  plus a reading of the pool either side of one pruning,
  which is the only moment the figure can be read.
  The pruning of the 20:00:30 snapshot,
  between 21:00:31 and 21:16:07 on 2026-11-30,
  is the first that can be read.
  Whether that pruning has happened is not stated here:
the journal was not read again by this revision.
- Scratch's part of what home's snapshots hold.
  A night of the per-folder `du` of scratch inside each hourly snapshot,
  as the record's own reading did for four hours,
  would give a figure for any window rather than for one evening or for a sample of three hourlies.
  It is worth taking whichever answer stands and is not an option.
  What one sample of three hourlies already gives is in `The recorded answer, and why no question replaces it` below.
- A worktree add's cost after the checkout moves to its own dataset,
  which is plan step 22's,
  whose retention and performance comparison of a clone add against ordinary Git is what sizes it.
- The builder's tests run in a worktree with no copy of the image.
  Nothing measured shows which rounds read `package/vm-builder/cli/output` at all,
  and the folder is an empty folder of the home dataset now,
  so this is a question about a round that expects an image there,
  not about the wrapper.
- What one removed worktree gives back at removal under destroy-at-once,
  which is the quantity Option 2's delivery needs and no file holds.
- Whether a `sync=disabled` dataset for scratch is acceptable to the owner,
  which is their choice and not a measurement.

## The recorded answer, and why no question replaces it

The question this page asked,
whether `~/temp/agent` should stop being snapshotted,
is withdrawn.
The owner's recorded answer stands,
and the quantity that would justify asking again was measured by the third read of this page and is small.

### The recorded answer, with a session's words kept apart from the owner's

On 2026-11-17 the owner answered,
through the question tool,
the option labelled `A: ~/.cargo/build only (Recommended)`
(`doc/decision/cachyos-zfs-desktop.md` lines 320 to 344,
which says the block was "moved verbatim on 2026-11-23" from line 45753 of the old handover at `c84e2f1dbf`).
What the record keeps of that round is the option's label and the recording session's bullet under it,
and the old handover's heading over it says what that round holds:
"Answers through the question tool and words typed in the session".
The bullet's words are the session's:

- "`~/.cargo/build` gets a snapshot-free dataset;
  `~/temp/agent` stays snapshotted."

The owner's act was choosing the label.
The wording of the question put and its other options are recorded nowhere,
so the second clause is a session's gloss of that choice,
and an earlier version of this page called it "the answer's own words".
The decision file's header also says "Superseded on 2026-09-14",
which concerns the install order above that passage and not the passage itself
(the section it stands in is `Moved from the old handover`,
line 318).

On 2026-11-18 the owner answered the snapshot question again:

- "Make home recursive and blocklist dirs and datasets that shouldn't be snapshoted.
  Worktrees are not necessarily throwaway."

That is `doc/planning/cli-git-zfs-worktree.md` lines 667 to 672,
and the owner then chose the explicit list of datasets that are never snapshotted
(lines 838 to 875),
which named eight datasets and no scratch dataset;
one of the eight has since been destroyed,
so the list names seven exclusions now.
Whether the owner was shown the day's count for the scratch place,
32,312 entries in the hour from 12:00 to 13:00 that day (lines 741 to 743),
the record does not say,
and this page does not claim it.

### What the third read measured, and what its figure is not

The third read of this page measured scratch's part of what home's snapshots hold,
read-only,
using `du --block-size=1 --max-depth=1` over the scratch place inside three of the 25 hourly snapshots
and over the live folder,
between 14:37 and 14:44 on 2026-11-30:

- the scratch place held 25.28 GiB in the oldest snapshot it sampled (2026-11-29 14:00),
  45.96 GiB at 2026-11-30 02:00,
  32.11 GiB at 14:00 on 2026-11-30,
  and 29.95 GiB live;
- the larger of the three snapshot sizes less the live size,
  summed over the 27 top-level folders where the difference is positive,
  is 22.51 GiB;
- home's `usedbysnapshots` at 14:44:52 was 1,131,925,692,416 bytes,
  1,054.2 GiB,
  and the pool stood 67 percent full with 1,238,809,620,480 bytes free.

So scratch's part is of the order of two percent of what all of home's snapshots hold:
an order of magnitude below it and not a share of it.
The space guard acts at 85 percent of the pool's capacity,
so two percent of that history is not what moves it.
Reading the same counters while this revision was written,
at 2026-11-30T15:37:53-05:00:
`usedbysnapshots` 1,175,451,979,776 bytes,
1,094.7 GiB;
`available` on home 1,093,350,404,096 bytes,
1,018.3 GiB;
the pool 68 percent full,
allocated 2,608,171,859,968 bytes and free 1,222,938,968,064 bytes;
and the oldest 13 of the 25 hourlies holding `used` of 347,333,951,488 bytes,
323.48 GiB,
together.
No counter was watched across a pruning,
so this page still cannot say what a pruning frees.

The 22.51 GiB is neither a floor nor a ceiling of what a move would return,
and its bias runs both ways:

- low,
  because three of the 25 snapshots were sampled,
  so an unsampled hour may hold more;
- low,
  because the count is per top-level folder,
  so churn inside a folder that ends the sample the same size is invisible;
- high as a figure of pool bytes,
  because `du` counts a block shared with a clone at full size in each place that holds it;
- and it is a `du` of one place against a counter of the dataset,
  not two readings of one instrument.

No folder name stands in this page or in the file beside it:
several of the 27 carry a service or a rented machine's name.
The file is `third-read-of-2026-11-30-scratch-held-by-the-hourlies.txt` in the evidence folder.

### Why the question is not asked again

Four things decide it:

- the recorded answer already says what the question would ask the owner to reverse,
  and the list they chose on 2026-11-18 names no scratch dataset either;
- the quantity that would justify asking is scratch's share of what the snapshots hold,
  and the one measurement of it is about two percent,
  which is an order of magnitude and not a share;
- the trade the move offers,
  an hourly copy of an unlanded report against a few gigabytes,
  is a value choice that the repository's own rules already qualify:
  scratch under `~/temp` expires a day after its last change (`AGENTS.md` rule `SXD`),
  a run writes its lasting reports into the repository,
  and no one is to count on scratch surviving a reboot (rule `RBT`);
- and the read that made the measurement is a second pass by a reader of the same vendor,
  so it is a second reading to weigh and not an independent one.

What would reopen the question is a measurement and not a preference:
if scratch's share of what the snapshots hold proves large,
or if a run's unlanded report is lost in a way the hourlies would have saved,
the question comes back with the new figure beside it.

### If the move is ever asked for, it is a design of its own

A later design of the move would have to settle each of these,
and none of them was settled by this page's question:

- the mount and the old bytes under it:
  with `overlay` `on` the mount succeeds over the populated folder,
  so the 31.00 GiB stay in the home dataset,
  hidden under the mount,
  allocated and in every hourly snapshot,
  until they are deleted;
  the design must say what deletes them,
  when,
  and what a reader of the path sees in between.
  This is the finding that changes the shape of the change:
  the hold the old bytes create is permanent until that deletion,
  not a day.
- the order of the steps:
  a first copy while rounds run,
  then a stop of every round that holds the folder,
  then a second copy of what changed while they stopped,
  then the mount,
  then a checked deletion of the old folder;
  a copy taken while rounds run is stale by the time they are stopped.
- who stops dozens of rounds at once,
  and what that costs them;
- the dataset's properties,
  which are the owner's:
  `sync` (home's `standard`,
  or the caches' `disabled`,
  which adds a second exposure on a power loss),
  `compression` and `recordsize` (`zstd-3` at 32768 as home,
  or `on` at 131072 as the caches),
  and which of the two a default would take.
- a retention of its own,
  which the question never weighed:
  a dataset boundary and having no snapshots at all are two decisions,
  and the dataset can instead carry a shorter `hourly` count,
  which keeps the last hours' restore and cuts the 25-hour hold.
  "Both,
  in this order" was not reachable while those two decisions were bundled.
- the bytes `du` could not read:
  one directory inside the scratch place answers `Permission denied`,
  so a copy by this account is a floor and the design must say what happens to the bytes behind it.
- the sharing it ends,
  which is unmeasured today:
  neither how much scratch shares blocks with the checkout,
  nor what a copy between two datasets with different keys costs,
  is in any record beyond the two measured copies.
- the guard's reach:
  `/usr/local/sbin/zfs-space-guard` prunes only `zpcachyos/ROOT/cos/home`'s own `autosnap_*` snapshots,
  so a dataset with none is one it can free nothing from,
  and the design must say what frees space there instead.
- who applies the change:
  the agent,
  on an owner's saying they want the move,
  because the 2026-11-26 answer covers the ZFS route's own host setup
  and not a new dataset and a 31 GiB migration.

The read also weighed a fourth thing a design must not lose:
stopping a round risks the work it has not committed,
and the copy that follows a stop is the only thing that makes the old folder safe to delete.

### The note that replaces the second question

Worktree clones are snapshotted like the rest of home.
That is the owner's answer of 2026-11-18,
`doc/planning/cli-git-zfs-worktree.md` lines 667 to 672:

- "Make home recursive and blocklist dirs and datasets that shouldn't be snapshoted.
  Worktrees are not necessarily throwaway.",

with the record's own gloss,
"worktree clones are snapshotted like the rest of home,
and whatever should not be snapshotted is excluded by name",
and the same file at lines 873 to 875,
"worktree clones and the pnpm store stay snapshotted".
The design that was accepted on 2026-11-19 carries it
(`doc/planning/cli-git-zfs-worktree-design-proposal.md` lines 2496 to 2507;
`doc/decision/cli-git-zfs-worktree-design.md` lines 5 to 32),
and the destroy-at-once policy you chose on 2026-11-19 removes a clone's own snapshots with the clone.

So there is nothing here to answer.
What is open is how much a live clone's snapshots retain,
which plan step 22 sizes;
and if the evening of 2026-11-29 changes your answer,
say so and this note becomes a question with the measurement behind it.

## The third gate read of 2026-11-30, finding by finding

A third read of this page was made on 2026-11-30,
begun at 14:23:09 and written at 14:44:52.
It is a second pass by a reader of the same vendor,
never an independent review,
unapproved and non-final,
and it holds twenty-five findings:
four that block asking the owner,
ten to fix before asking,
and eleven minor.
It lies in scratch that expires a day after its last change,
so what this page takes from it stands here and in the evidence folder,
not in a citation to that scratch.

This section answers every finding in the read's order:
its number,
its claim in a sentence,
whether it held when this revision opened the file or ran the command it cites,
the source that decided it,
and what this page says now.
Where nothing changed,
the reason is given.

One correction to the read's own framing:
the rule it cites as `QNF` stands in `AGENTS.md` at line 479 as
"A question reworded for the owner adds no fact its source lacks:
check every added who,
where and to-whom against the source before asking",
which is about a question put to the owner;
this page now puts none,
and the same care applies to any wording this page gives of the owner's answers.
The other rules it cites read as it quotes them:
`QF1`,
`QJ1`,
`ASK`,
`QGR`,
`OPT`,
`OHW`,
`QSP`,
`YKZ`,
`QRX` and `YSC` in `AGENTS.md`,
and `WR4` for a numeral,
which is why the hundred a size is compared by is written in words below.

### Finding 1: the premise that the answer came when the folder was fifty to eighty times its size is contradicted

Held.
The rows:
`~/temp/agent` was "measured 3.3 GiB by the last writer run" on 2026-11-19
(`git show c84e2f1dbf:doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md`,
line 45228),
and 31.00 GiB in 3,711 top-level entries at 07:00:45 on 2026-11-30
(`scratch-place-total-of-2026-11-30.txt`),
so the folder grew and did not shrink.
The comment's figure is written in a file whose last modification is 2026-11-17 13:43:33
(`stat --format=%y /etc/sanoid/sanoid.conf`),
which is a last write and not an authoring time,
and no measurement of a terabyte of scratch on this system is on record.
The 255 GiB in the same old handover at line 46139 is the old machine's scratch root,
not this one's.
Changed:
the ratio sentence is gone.
What stands in its place is in `What the third read measured` above:
the folder's growth from 3.3 GiB to 31.00 GiB,
the comment's words with its `stat` date,
and a sentence saying its figure was measured by nothing on record.
The record's own answer to the second gate read's finding 1 is corrected the same way.

### Finding 2: the mount mechanism stated for Answer 2 is false on this machine

Held.
The sources:
`man zfsprops` says of `overlay=on|off`
"Allow mounting on a busy directory or a directory which already contains files or directories.
This is the default mount behavior for Linux and FreeBSD file systems.
On these platforms the property is on by default."
`zfs get -Hp -o name,property,value,source overlay` reads the value `on`,
with source `default`,
on home,
`zpcachyos/nosnap/user-cache` and `zpcachyos/nosnap/npm`
(read at 2026-11-30T15:37:53-05:00);
and OpenZFS 2.4.4's `lib/libzfs/libzfs_mount.c`,
fetched from that tag on 2026-11-30,
says at lines 518 to 524 that overlay mounts are enabled by default and that `-O` remains for compatibility,
and reaches its "directory is not empty" refusal only when the overlay flag is not set.
What the read could not show,
and this page does not claim:
no mount over a populated folder was made here or by the read,
and this revision made no mount.
Changed:
Option 3's step 3 and the design section above now say the mount succeeds,
that the old files stay hidden under it,
allocated and in every hourly snapshot until they are deleted,
and that the quotation of `man zfs-mount`'s `-O` was right while the conclusion drawn from it was not.
The record's answer to the second gate read's finding 14 is corrected the same way.

### Finding 3: the question is not the owner's, since its answer is the record's and the number is measurable

Held.
The sources:
the recorded answer of 2026-11-17 is in `doc/decision/cachyos-zfs-desktop.md` lines 340 to 344,
the list chosen on 2026-11-18 names no scratch dataset
(`doc/planning/cli-git-zfs-worktree.md` lines 838 to 875),
and the quantity is measurable read-only today:
the read's own measurement is 22.51 GiB against 1,054.2 GiB of `usedbysnapshots`,
which is the section `What the third read measured` above.
Changed:
the question is withdrawn.
The recorded answer stands,
and the measurement with its limits in each direction stands in its place.
The figure was not measured again here:
this revision ran no `du` over any `.zfs/snapshot` folder,
and read only `zfs list`,
`zfs get`,
`zpool get` and home's `available` counter.

### Finding 4: the question adds facts its source lacks

Held,
on each of the five it lists.
The rows:
`doc/decision/cachyos-zfs-desktop.md` lines 340 to 344 are a session's bullet,
"moved verbatim on 2026-11-23" from the old handover at `c84e2f1dbf` line 45753,
whose heading at line 45742 says the round holds "Answers through the question tool and words typed in the session";
the wording of the 2026-11-17 question and its other options are recorded nowhere
(`rg -n 'cargo/build only|snapshot-free dataset' doc/`);
`/etc/sanoid/sanoid.conf`'s modification time is 2026-11-17 13:43:33 and is not an authoring time;
and the page's own sentence about stopping the rounds had no one who stops them.
Changed:
The section above,
`The recorded answer, with a session's words kept apart from the owner's`,
keeps the owner's act apart from the label,
and apart from the session's bullet,
and labels the clause as a session's gloss;
it gives the `stat` date as a last-write time;
and the design section says who must stop the rounds and as a cost.
The sentence that called a session's gloss "the answer's own words" is gone.

### Finding 5: the owner's second answer on the same subject, 2026-11-18, is not named

Held.
The source:
`doc/planning/cli-git-zfs-worktree.md` lines 667 to 672 is the owner's answer of 2026-11-18,
and the list they chose at lines 838 to 875 names no scratch dataset;
lines 741 to 743 are that day's count of 32,312 entries under the scratch place,
and whether the owner saw it the record does not say.
Changed:
the recorded-answer section above names both answers,
with their lines,
and says what the record does not.

### Finding 6: the revision dropped the evidence that cuts against Keep, and the power-loss benefit is doubtful

Held in part.
What holds:
the repository's own rules that qualify the restore are `SXD` and `RBT` in `AGENTS.md`,
and home is `sync=standard`
(`zfs-readings-of-2026-11-30.txt`);
the hourlies sit in the same pool as the folder they protect,
so a pool that cannot be read takes them with it.
What the read gives as reasoning and not as measurement,
and this page now labels the same way:
that a committed write survives a power loss on `sync=standard` was not measured here,
nor by the read.
Changed:
Option 3's give-up now leads with a mistaken delete,
gives `SXD` and `RBT` in the same paragraph,
and says the power-loss half is the weaker one and reasoning from a setting.
The withdrawn question's version of this is gone with it.

### Finding 7: the question's ranking reads the wrong way round, ranks by the incumbent, and asserts "small"

Held,
about the question's text,
which is withdrawn.
The page's own ranking uses one criterion and is not the question's:
it ranks by the space of the evening's accounting an option removes,
and by what it gives back sooner where it removes no writes (the section `Ranking` above).
Changed:
nothing in the page's ranking,
which the finding does not reach;
the paragraph it cites no longer exists.

### Finding 8: "cross-dataset sharing is not small" rests on a pool-wide ratio that says nothing about scratch

Held.
The rows:
It reads,
from `zpool get -Hp -o value allocated,bclonesaved,bcloneratio,capacity zpcachyos`,
2,608,171,859,968 bytes allocated,
4,279,171,362,816 `bclonesaved`,
189.42 `bcloneratio`
and 68 percent at 2026-11-30T15:37:53-05:00;
`zfs list -r -Hp -o name,used` gives `zpcachyos/nosnap/cargo-build` 5,076,071,317,504 bytes,
4,727.3 GiB,
more than the pool's whole allocation,
so most of what `bclonesaved` counts sits in that one dataset.
How much scratch shares is in no record.
Changed:
Option 3's give-up now says this page does not measure it,
gives the pool ratio with those two readings so a reader can see it is pool-wide,
and names the walk of the tree or `zdb` as what would show it.

### Finding 9: the 9.16 GiB "floor" is a floor in one direction only

Held.
The rows:
`recompute-every-figure-the-pages-state.py` prints 9,832,809,472 bytes over the five `scratch-<snapshot>.tsv` files,
and its own output says why that number is low:
churn inside a folder that ends the window the same size is invisible.
It is high as pool bytes because `du` counts a clone-shared block at full size,
which the page's own Option 4 says.
Changed:
Option 3 gives the figure with both directions and the bytes,
and sets the third read's 22.51 GiB beside it with its own limits.
The word "floor" is gone from the page's statement of it.

### Finding 10: Answer 2 is not a complete decision for the owner to say yes to

Held,
about the question,
which is withdrawn.
The page's own mechanism text keeps what it kept:
the unreadable directory is Step 2,
the `sync` and compression settings are the owner's choice,
and who applies the change is stated.
What the question left unsettled is now on the design's list:
`sync`,
compression and record size,
the second copy after the stop,
who stops the rounds,
and who applies the change.
Changed:
nothing is left for an owner's yes to cover,
because there is no yes.

### Finding 11: a separable alternative is missing, so "keep" and "move" bundle two decisions

Held.
The sources:
the page's own sentence that leaving a folder out needs a dataset boundary (the section `What the options miss`),
and `/etc/sanoid/sanoid.conf`'s `[template_home]` `hourly = 25`,
which is the larger lever on this pool.
Changed:
the design section names a shorter `hourly` count on the new dataset as a decision of its own,
and says that "both,
in this order" was unreachable while the move bundled the boundary with having no snapshots.
The page does not adopt it and does not offer it to the owner:
it is one of the things the design would settle.

### Finding 12: the question does not stand alone

Held,
about the question,
which is withdrawn.
The page's own names and pointers are unchanged by this revision,
except for the ones this finding and finding 16 name:
the section `What the options miss` gives `zfs-space-guard`'s path and prune scope,
and this revision adds the pool's fullness and its free space where a reader weighs the figure.
Changed:
nothing to carry over:
no question is put,
and the replacement section names each thing it uses where it uses it.

### Finding 13: the question contradicts itself on the cache folder's path

Held,
about the question's text.
The rows:
question line 29 printed the label `A: ~/.cargo/build only (Recommended)`
and question line 37 said the page does not repeat that path.
Changed:
the sentence is gone with the question.
The label is printed once above,
and no sentence denies printing it.

### Finding 14: the page ranking, Option 3 above Option 7, contradicts the page's own figures

Held.
The rows:
the page held the four evening snapshots' `used` at 243.73 GiB together and home's `usedbysnapshots`,
and the read read 300.60 GiB for the oldest 13 of the 25 hourlies at 14:41:51;
this revision reads 347,333,951,488 bytes,
323.48 GiB,
for those 13 at 2026-11-30T15:37:53-05:00.
The record still leaves open whether `used` overstates what a pruning frees.
Changed:
the pair's reason now says Option 7 returns nothing at any dated figure the page has read,
gives the 323.48 GiB figure and the caveat,
and adds the pair to the ones the page says it cannot order.
What Option 7 returns is still not stated.

### Finding 15: Option 1 is ranked first for a saving another act realised, and the two rankings differ

Held.
The rows:
the page's Option 1 already said "the 95 copies were saved by a file move on 2026-11-30 and not by the rule",
and the question recommended the opposite of the page's third place for the move.
Changed:
Option 1's paragraph says the rule delivers no space for this image,
and the adjacent-pair reason places it on the size of the cause it addresses and not on its delivery.
The second half of the finding is gone with the question:
there is one ranking on this page and no second one for an owner to weigh against it.

### Finding 16: line citations on the page have drifted again

Held.
The rows:
`doc/planning/cli-git-zfs-worktree.md` has "worktree clones and the" at line 874 and the sentence at 873 to 875,
not 868 to 869;
and `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`
has "The owner did not decide this" at line 2287 under the heading
`The old VM image is moved out of the checkout into the builder's cache folder: the session's pick, veto open`.
Changed:
the page cites 873 to 875 and the heading,
with line 2287 as read on 2026-11-30 at `b2a3330e14`;
the record's three uses of line 2127 are corrected the same way.

### Finding 17: the record keeps the 52.4 and 0.68 percent ratios and calls them gross figures

Held.
The rows:
record lines 1010 to 1032 divide 338.71 GiB and 4.37 GiB,
two `du` growths of one place,
by 646.10 GiB,
the sum of four snapshots' `written`,
while the next paragraph says `du` growth is not the `written` sum.
Changed:
the record's section now states no ratio at all.
The two gross figures and their bytes stay,
with the denominator named and a sentence that the sums are of unlike quantities,
and the paragraph that withdraws the 177.30 GiB bullet is unchanged.
The second gate read's finding 4 had asked for this and got a relabelling;
this revision drops the two percentages.

### Finding 18: the withdrawn figures stand in the decision record the page cites, and in two handover passages

The read's premise holds,
and the files are out of this round's reach.
The rows:
`doc/decision/owner-answers-of-2026-11-29-...md` lines 2314 to 2319 state the 48 copies,
177.3 GiB and 61.7 percent "as it reported them";
`doc/handover/cli-git-rust-implementation.md` lines 3783 to 3786 state the same;
and the handover `what-the-merge-owners-of-2026-11-29-and-30-left-to-hand-on.md` in `doc/handover/`,
at lines 649 to 662,
still lists the page's three old questions.
Changed:
nothing there.
This round's brief puts `doc/decision/` and `doc/handover/` out of its reach,
so it names them here and in the record,
with their lines,
for whoever holds them.

### Finding 19: the privacy decision has no owner

The read's premise holds;
nothing was changed.
The rows:
the record's answer to the second read's finding 20 says
"whether what already stands should be reduced is the owner's decision",
and `rg -n 'evidence folder|folder names|service name' doc/handover/questions-for-the-owner.md`
returns no line carrying it.
Changed:
nothing,
for the reason given under finding 18:
the questions file is under `doc/handover/`.
It stays an open owner decision this page records and cannot carry.

### Finding 20: the concrete case has three small errors

Held.
The rows:
`scratch-01:00:30.tsv` gives 2,885,000,192 bytes for the folder whose name ends `-scratch`;
`scratch-02:00:01.tsv` gives 69,632 bytes for it,
so the folder still stands and 2.69 GiB of its content is gone;
and five snapshots span four hours.
Changed:
nothing:
all three stand in the question,
which is withdrawn.
The page's own sentence gives the largest growth of one folder in one hour as 2.69 GiB,
which reproduces,
and names no folder.

### Finding 21: the pruning sentence goes stale

Held,
and the arithmetic reproduces.
The rows:
`prunings-of-home-2026-11-30.txt` gives the lags of thirteen prunings,
1 day and 1:00:01 at the shortest and 1 day and 1:15:37 at the longest,
so the 20:00:30 snapshot's pruning falls between 21:00:31 and 21:16:07 on 2026-11-30.
As read at 15:37:53 that pruning had not happened yet.
Changed:
nothing about the sentence,
which stands in the question only.
The page's `What would have to be measured` now says the journal was not read again by this revision,
and neither side of that pruning was read.

### Finding 22: "encrypted" and "master key" are labels

Held.
The rows:
the record's section `Why a copy between these two datasets cannot be a clone` gives the reason,
and `zfs-readings-of-2026-11-30.txt` reads three different `keyguid` values.
Changed:
Option 3's Step 1 now says once that every dataset of this pool sits under one encryption root,
and that each has a key of its own,
with the `keyguid` reading named,
and Step 2 says why that makes the copy unable to share a block.

### Finding 23: the concrete example sits in the shared text, not under each answer

Held,
about the question's text.
Changed:
nothing:
the example was in the question,
which is withdrawn.

### Finding 24: 646.10 against 646.09

Held.
The row:
`zfs-readings-of-2026-11-30.txt` gives the four `written` values summing to 693,738,405,888 bytes,
and prints 646.09 GiB for them,
while 646.10 is the sum of the four rounded figures.
Changed:
the page now gives 693,738,405,888 bytes with 646.09 GiB where it states the sum,
and the 2.09 percent is computed on that denominator.
The record keeps 646.10 GiB in its dated uses as the sum of the rounded figures,
and this line says so.

### Finding 25: the decision file the question cites opens "Superseded on 2026-09-14"

Held.
The rows:
`doc/decision/cachyos-zfs-desktop.md` lines 3 to 5 say the document is superseded,
and the 2026-11-17 note stands under `Moved from the old handover` at line 318,
which says the block was moved verbatim from the old handover.
Changed:
the recorded-answer section above says which passage the header concerns and which section the note stands in.
