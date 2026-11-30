# Where round worktrees and round scratch should keep their bulk data, and the one question left for the owner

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
Revised twice the same day.
The first revision answered that page's first gate read;
this one answers the second,
twenty-seven findings,
in the record's section `The second gate read of 2026-11-30, finding by finding`,
and every figure here is one the record states after that answer.
The measurement files both pages rest on are in
`doc/troubleshooting/worktree-adds-copy-a-git-ignored-disk-image-into-the-hourly-snapshotted-home-dataset-evidence/`.
This page ends on **one** question for the owner,
not two.
The second is withdrawn as a question:
the owner answered it on 2026-11-18 and the design that was accepted the next day carries the answer,
so what replaces the question is a note with the record's path and lines,
open to a veto.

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
  It says at line 2127,
  "The owner did not decide this":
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
For this image the saving is already realised by the move,
so what this option delivers from here is the next mount,
not this one;
the 95 copies were saved by a file move on 2026-11-30 and not by the rule.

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
  which the decision record says at line 2127,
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
   with its own master key and with properties chosen rather than inherited (see the last paragraph here).
2. The 31.00 GiB the folder holds is copied into it while rounds run.
   That copy is real and cannot share blocks,
   because a copy between two datasets with different master keys is refused a clone
   (the record's `Why a copy between these two datasets cannot be a clone`).
   It is a floor on the work:
   `du` over the folder could not read one directory inside it,
   so some bytes cannot be read by this account and so cannot be copied by it.
3. It is then mounted at `~/temp/agent`.
   `man zfs-mount` documents `-O` as "Perform an overlay mount.
   Allows mounting in non-empty mountpoint",
   so by default ZFS will not mount over a folder that holds anything;
   either the folder is emptied first or the mount is asked for with `-O`.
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
only on the owner's yes to this question.
An earlier version of this page said "as your answer of 2026-11-26 says";
that answer covers the ZFS route's own host setup
(`doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md`,
"Every other change the route makes to this machine"),
and a new dataset for scratch and a 31 GiB migration are not a step of that route.

What it stores or changes for good.
One dataset with its own master key,
one mount,
one excluded section,
one marker property,
and one entry in the wrapper's coverage list with its tests.
Its `sync` and compression settings are the owner's choice:
home is `standard` and `zstd-3` with a 32768-byte record size,
while the two datasets beside it under `zpcachyos/nosnap` are `disabled` and `on` with 131072,
and `sync=disabled` would add a second exposure on a power loss to the one the change already carries.
Scratch holds reports and is not a cache.

What it gives up.
- The hourly copy of scratch,
  and with it the restore of a `keep/` folder whose reports and measurements have not yet been copied into the repository,
  after a power loss or a mistaken delete.
  That protection is already weak by the repository's own rules:
  scratch under `~/temp` expires a day after its last change,
  the session that started a run writes its lasting reports,
  logs and measurements into the repository's records
  (`AGENTS.md` rule `SXD`),
  and no one is to count on scratch surviving a reboot (rule `RBT`).
  What is lost is the last hour before a crash or a mistaken delete,
  which is exactly when a report is worth most.
- About 31 GiB of pool space for a day:
  the copy is written while the old bytes stay held by the twenty-five hourlies,
  so the change costs space before it returns any.
- Cross-dataset sharing in both directions,
  which is not a small thing on this machine:
  the pool's `bcloneratio` is 157.00 at 2026-11-30T06:47:11-05:00,
  so most of what it stores is references rather than bytes written twice.
  A tree a round copies from the checkout into scratch stops sharing blocks,
  and so does a result it moves into the repository.
- Any lever on scratch's growth from the space guard:
  `/usr/local/sbin/zfs-space-guard` destroys the oldest `autosnap_*` snapshots of one dataset,
  `zpcachyos/ROOT/cos/home`,
  and a dataset with no snapshots is not one it can free anything from.

What it would have saved that night.
The measure of the benefit is what a snapshot holds that the live tree no longer has,
because that is what returns at once under the change,
and not the net growth of the place:

- a floor of 9.16 GiB of scratch stood in some snapshot of the evening and was absent or smaller in the 23:00 tree,
  counted per folder over the five `scratch-<snapshot>.tsv` files;
  it is a floor because churn inside a folder that ends the window the same size is invisible to a per-folder `du`;
- the gross folder-hour growth over the same four hours is 13.53 GiB,
  2.09 percent of the 646.10 GiB the snapshots recorded;
- the largest growth of one folder in one hour of the window is 2.69 GiB,
  in the hour to 20:00;
- the net growth of the place over the window,
  4.37 GiB from 25.53 GiB to 29.90 GiB,
  is not the benefit and an earlier version of this page gave it as one.

Against that,
all of home's snapshots hold 1,074,087,153,664 bytes at 06:47:11,
and scratch's part of that is unmeasured;
that scratch is a small part is plausible and not shown.
What would show it is a night of the per-folder `du` of scratch inside the hourly snapshots,
as the record's own reading did for four hours;
that measurement is worth taking under either answer and is not an option.

Disqualifying problems.
- The owner's protection of a round's unlanded reports is the thing traded away,
  and the trade is worst exactly when it matters,
  a crash in the hour before a round ends.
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
  and Option 3's measured return is a floor of 9.16 GiB of scratch,
  with a gross folder-hour growth of 13.53 GiB beside it,
  against a worktrees place that grew 338.71 GiB over the same window.
- Option 3 above Option 7,
  because Option 3 returns 9.16 GiB of that evening's scratch at once,
  and Option 7 returns nothing sooner for any specific figure this page holds:
  what a shorter hold gives back depends on what is written after it,
  and no reading here measures it.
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

"Both,
in this order" is reachable:
Option 1's rule is already in a release and changes nothing here,
Option 2 covers the hold for worktrees,
and the one question's answer covers it for scratch,
so the two are separable and neither waits on the other.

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
- Scratch's part of what home's snapshots hold.
  A night of the per-folder `du` of scratch inside each hourly snapshot,
  as the record's own reading did for four hours,
  would give a floor and a gross for any window rather than for that one evening.
  That measurement is worth taking under either answer to the question below and is not an option.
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

## The one question for the owner, and the note that replaces the second

One question.
It says how the change works,
what it stores or changes for good,
what it gives up,
and what the evening's own figures say it is worth;
it ranks its two answers by what each delivers;
and it can be answered without reading any other page,
because the recorded answer it would change is quoted in it.

The order the work is built in is not asked:
it is the accepted plan's.
Option 1's rule is not asked:
it is in release `0.6.1-alpha.58` and on `main`,
and whether a wrapper that carries it is installed here is the session's act.

### The question: should round scratch stop being snapshotted, changing the answer of 2026-11-17?

`~/temp/agent` is where each round keeps its working files and its `keep/` folder of reports.
It is part of the `/home` dataset,
which sanoid snapshots every hour and keeps 25 of.
A snapshot keeps every file that existed when it was taken,
so a file deleted afterwards stays allocated until that snapshot is pruned,
25 hours and one second to 25 hours,
15 minutes and 37 seconds after it was taken.

On 2026-11-17 you were asked which folders get a dataset without snapshots,
and you chose,
in `doc/decision/cachyos-zfs-desktop.md` lines 340 to 344:

- "A:
  the cache folder the caches dataset mounts on,
  and that folder only (Recommended)":
  `~/temp/agent` stays snapshotted.

The option's label as the record prints it is `A: ~/.cargo/build only (Recommended)`;
the folder it names is the one the caches dataset mounts on,
and this page does not repeat that path because it is not this project's.

Nothing recorded since then changes that answer,
and two things measured since are new to it:

- the size.
  The comment in `/etc/sanoid/sanoid.conf` was written on 2026-11-17 13:43
  and says scratch is "1.5-2.5 TB,
  high churn";
  it is 31.00 GiB in 3,711 top-level entries at 07:00:45 on 2026-11-30
  (`scratch-place-total-of-2026-11-30.txt` in the evidence folder),
  so the answer was given when the folder was fifty to eighty times its size.
- what the snapshots hold of it.
  A floor of 9.16 GiB of scratch stood in some snapshot of the evening of 2026-11-29
  and was absent or smaller in the 23:00 tree,
  counted per folder over the five hours of that window;
  the gross folder-hour growth over the same hours was 13.53 GiB.
  Both are floors,
  because churn inside a folder that ends the window the same size is invisible to a per-folder `du`.
  A concrete case:
  the folder `monochromatic-lint-measured-whether-dylint-built-from-upstreams-merged-fix-runs-the-closure-rule-on-the-locks-nightly`
  held 2.69 GiB at the snapshot taken at 20:00:30 and was gone by the snapshot taken at 21:00:01,
  so the 20:00:30 snapshot alone holds those 2.69 GiB until it is pruned between 21:00:31 and 21:16:07 on 2026-11-30.

All of home's snapshots hold 1,074,087,153,664 bytes at 2026-11-30T06:47:11-05:00,
and scratch's part of that is not measured;
that it is a small part is plausible and not shown.

#### Answer 1: keep scratch snapshotted (recommended)

How it works.
Nothing changes.
`~/temp/agent` stays a folder of the `/home` dataset,
and every hourly snapshot of home holds whatever was in it at that moment.

What it stores or changes for good.
Nothing.

What it gives up.
The space of a deleted scratch file returns when the snapshot holding it is pruned,
25 hours and one second to 25 hours,
15 minutes and 37 seconds later,
which held at least 9.16 GiB of that evening.
In exchange the folder keeps an hourly restore for a `keep/` folder whose reports are not yet in the repository,
which is the hour before a crash or a mistaken delete,
and the answer you gave on 2026-11-17.

#### Answer 2: move scratch to a dataset without snapshots

How it works.
A new encrypted dataset `zpcachyos/nosnap/agent-scratch` with its own master key is created,
the 31.00 GiB folder is copied into it while rounds run,
and it is then mounted at `~/temp/agent`.
ZFS does not mount over a non-empty folder unless asked with `-O`
(`man zfs-mount`),
and a process that holds the folder keeps writing to the old one after a mount swap,
so the rounds running at that moment are stopped first.
A section for the new dataset goes into `/etc/sanoid/sanoid.conf` below home's with `autosnap = no`,
with the marker property,
and the wrapper's list of datasets left out of the snapshots gains an entry with its tests.
Its `sync` setting is your choice;
home is `standard`.

What it stores or changes for good.
One dataset with its own master key,
one mount,
one sanoid section,
one marker property,
and one entry in the wrapper's coverage list.
Deleted scratch bytes come back the moment the file is deleted,
and the space guard cannot free anything there because it prunes only home's own snapshots.

What it gives up.
- The hourly restore of a `keep/` folder whose reports are not yet in the repository,
after a power loss or a mistaken delete.
- About 31 GiB of pool space for a day:
the copy is real and cannot share blocks,
because a copy between datasets with different master keys is refused a clone,
and the old bytes stay held by the twenty-five hourlies until they are pruned.
- Cross-dataset sharing in both directions,
which is not small on this machine:
the pool's `bcloneratio` is 157.00 at 2026-11-30T06:47:11-05:00,
so most of what it stores is references rather than bytes written twice.

#### The ranking

Keep above Move,
because Move returns at least 9.16 GiB of that evening's deleted scratch sooner,
and that is a four-hour floor for scratch only,
with a gross folder-hour growth of 13.53 GiB beside it,
while scratch's share of the 1,074,087,153,664 bytes all of home's snapshots hold today is not measured;
and in exchange Move removes the only hourly copy of a report not yet in the repository,
takes about 31 GiB of pool space for a day,
stops scratch sharing blocks with the checkout,
and reverses an answer you gave when the question was first put.
Keep gives that copy,
that sharing and your standing answer,
and pays for them with the 9.16 GiB floor of the evening's scratch,
which is a small part of what the evening cost and an unmeasured part of the whole.
A night of the per-folder `du` of scratch inside the hourly snapshots,
as the record's own reading did for four hours,
measures scratch's part of the whole,
and it is worth taking under either answer;
if it proves large,
ask again.
That measurement is made under either answer and is not an option here.

### The note that replaces the second question

Worktree clones are snapshotted like the rest of home.
That is the owner's answer of 2026-11-18,
`doc/planning/cli-git-zfs-worktree.md` lines 667 to 672:

- "Make home recursive and blocklist dirs and datasets that shouldn't be snapshoted.
  Worktrees are not necessarily throwaway.",

with the record's own gloss,
"worktree clones are snapshotted like the rest of home,
and whatever should not be snapshotted is excluded by name",
and the same file at lines 868 to 869,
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
