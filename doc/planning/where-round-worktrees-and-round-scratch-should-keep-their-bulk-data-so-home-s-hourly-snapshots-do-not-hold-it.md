# Where round worktrees and round scratch should keep their bulk data so that the hourly snapshots of `/home` do not hold it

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
It was revised the same day by a second Pi run,
against that page's gate read of 2026-11-30.
The record answers all sixteen findings of that read,
one by one,
in its own section of that name;
this page takes its figures from the record as revised.
The measurement files both pages rest on are in
`doc/troubleshooting/worktree-adds-copy-a-git-ignored-disk-image-into-the-hourly-snapshotted-home-dataset-evidence/`.

## What has to be decided, and why now

`/home` is one ZFS dataset,
`zpcachyos/ROOT/cos/home`,
snapshotted every hour by sanoid with 25 hourlies kept
(`/etc/sanoid/sanoid.conf`,
`[template_home]`).
A snapshot holds every block the dataset referenced when it was taken,
so what a round writes and then deletes stays allocated until the snapshot holding it is pruned.
A snapshot lives 25 hours to 25 hours and 15 minutes,
measured in the journal of `sanoid-prune.service`.

What that cost on 2026-11-29 is three things,
and this page states each separately because one of them was never measured:

- **the copies of one git-ignored disk image,
  which are measured.**
  The checkout held a 3,966,238,720-byte image on a dataset of its own mounted inside it,
  and every `git worktree add` copied that image into the worktree as an ordinary file of the home dataset.
  The four hourly snapshots taken between 20:00 and 23:00 caught **101 distinct image files** that the 19:00 snapshot did not hold,
  **95 of them at full size**.
  **Each copy costs the pool about 3.74 gigabytes** of real allocation,
  measured twice with the pool's own counters,
  because the two datasets have different master keys and a clone between them is refused
  (the record shows that reason against OpenZFS 2.4.4's source,
  and `zfs get keyguid` on this machine).
  If all 95 were full copies that is about 330.9 GiB,
  which is more than the whole net fall of the evening,
  and no share of the fall is computable from these figures.
  The move described below has already stopped this cause for this image.
- **the hold of deleted bytes by the hourly snapshots,
  which is not measured against the fall.**
  The four snapshots created at 20:00:30,
  21:00:01,
  22:00:00 and 23:00:03 record 646.10 GiB written for the hours from 19:00 to 23:00.
  That is the dataset's own accounting,
  which counts a cloned block at full size,
  so it is a ceiling on real writes and not a measurement.
  How much of the evening's fall was hold has no figure anywhere on this machine,
  and this page names what would measure it in "What would have to be measured".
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

Three things happened after the first version of this page was written,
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
  The dataset and its mount point stay,
  empty but for the folder `qcow2`.
  Measured at 2026-11-30T04:08:15-05:00:
  31 worktree directories stand,
  6 were born after 02:54:48 and **none of them carries the image**,
  and 22 of the 25 older ones carry it.
- **A round mended the wrapper,
  and its work is on `main`.**
  The same record says at its "What is open" that the wrapper "still copies whatever large ignored file or mounted file system a checkout holds",
  and that the round `git-policy-cli-an-ignored-state-copy-that-cannot-finish-stops-costing-and-never-takes-what-another-file-system-holds`,
  started at 02:55,
  mends that.
  That branch was merged into `origin/main` at `059db1f982`,
  whose `git log --format=%cI` is 2026-11-30T04:21:27-05:00,
  and its module makes a copy stay on "the checkout's own file system",
  so "a mount point inside a checkout is left out whole and said in one line".
  That is Option 1 below,
  on `main`.
  The wrapper installed here reports `0.6.1-alpha.57`,
  and whether that binary carries the rule was not established;
  what this page's figures rest on is the measurement,
  not the wrapper.
- **Two stage folders that still stand hold the whole image.**
  At 04:08:15 three folders named `.cli-git-worktree-copy-<id>` stand under `.claude/worktrees`,
  and two of them hold the image at 3,966,238,720 bytes each.
  The owner's answer of 2026-11-29 is that a later stage folder whose maker is gone is deleted whole,
  and the record's section on the fourteen leftover folders says the round above takes up the three that stand.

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
For this machine that is one path,
`~/Monochromatic/package/vm-builder/cli/output`,
and it now holds nothing anyway.

What it stores or changes for good.
One rule in the ignored-state selection and its tests.
No dataset,
no mount,
no snapshot changes.

What it gives up.
A worktree no longer receives whatever another file system holds.
A round that needs the builder's image reads it where the builder writes it,
`~/.cache/monochromatic-dev/vm-builder/output/`,
which is the place the owner's answer of 2026-11-29 sends the builder's output to.
A round that builds an image inside a worktree writes it to the shared cache folder rather than to a private copy,
so two rounds building at once share one output path.
The place a `keep/` folder stands is untouched.

What it would have saved that night.
The measured term is the image copies:
95 full copies caught by the evening's snapshots at about 3.74 gigabytes of pool allocation each.
What that was as a share of the evening's fall is not computable,
because the window also freed space whose size is unrecorded.
For this image the saving is already realised by the move:
worktrees made after 02:54:48 carry no copy of it.

Disqualifying problems.
- Nothing about it is left that disqualifies the rule for this image;
  the image is out of the checkout and the rule is on `main`.
- The rule generalises:
  any file system mounted inside the checkout stops being copied.
  That is what is wanted for `output/`,
  and it is a behaviour change for anything else mounted there later,
  which the one line the wrapper prints is what makes visible.
- It does not touch the hold of bytes already written and deleted,
  or the remainder.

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
the project's destroy-at-once policy removes a clone's snapshots with the clone,
so a removed worktree's bytes come back at removal instead of at 25 hours later.

What it stores or changes for good.
Two datasets and,
for each clone,
one child dataset and a `mountpoint=legacy` mount;
the snapshot configuration's exclusion list,
its sanoid order,
the marker property,
`doctor`'s `sanoid-coverage` and `space-guard-scope` lines,
and the guard's reported limits.
It is a layout change that every later reader of `~/.claude/worktrees` has to know about.

What it gives up.
- Rollback of a worktree's contents,
  by the answer to the question this page ends on.
  Today the hourly snapshot of home can give back an hour of a round's uncommitted work in a worktree.
  Under this option a worktree lives in a dataset whose snapshots die with it,
  so a worktree removed by mistake takes its uncommitted work with it.
  The round's `keep/` folder is unaffected:
  it is scratch,
  not worktree.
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
Not writes but hold,
and only as a ceiling.
The worktrees place fell from 429.08 GiB at 23:00 to 206.57 GiB at 02:35:56,
222.51 GiB,
while worktrees were removed and new ones were made;
under destroy-at-once the part of that fall that happened inside the evening's window,
before 23:49:53,
would have returned at removal.
Neither that part nor its size is in any file:
a net fall of a place over two hours is not a sum of removals,
and new worktrees were made in the same hours.

Disqualifying problems.
- It changes what a snapshot of home means for a worktree,
  and the design's own guarantee
  ("Each living clone pins its checkout origin") is about the clone's history,
  not about uncommitted work.
- Its reflink cost is real and lands on every future worktree add unless the checkout moves to a dataset of its own,
  which the design's one-time move is what achieves,
  and the sharing is unproven until step 22 measures it.

### Option 3: give round scratch a dataset without snapshots

How it works.
`~/temp/agent` becomes a dataset,
`zpcachyos/nosnap/agent-scratch`,
mounted where the rule `ATH` already puts scratch.
The home section in `/etc/sanoid/sanoid.conf` gains an exclusion section for it placed after home's,
with `autosnap = no`,
plus the marker property (the order and the words are `doc/runbook/zfs-sanoid-coverage-and-the-space-guard.md`'s).
The owner's answer of 2026-11-26 is that the agent applies such a host change and logs it,
"You apply,
logged (Recommended)" (`doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md`,
lines 21 to 28).

What it stores or changes for good.
One dataset,
one mount,
one excluded section,
one marker property,
and a line in the wrapper's coverage list
(`package/git-policy/cli/src/native/health/sanoid_coverage/decided_coverage.rs`,
its nine exclusions at lines 126 to 139) with its tests.

What it gives up.
The hourly copy of scratch,
and with it the restore of a `keep/` folder whose reports and measurements have not yet been copied into the repository.
That protection is already weak by the repository's own rules:
scratch under `~/temp` expires a day after its last change,
the session that started a run writes its lasting reports,
logs and measurements into the repository's records
(`AGENTS.md` rule `SXD`),
and no one is to count on scratch surviving a reboot (rule `RBT`).
What is lost is the last hour before a crash or a mistaken delete,
which is exactly when a report is worth most.

What it would have saved that night.
4.37 GiB of writes,
0.68 percent of the 646.10 GiB the snapshots recorded,
and whatever rounds cleared before they ended.
No round's scratch grew more than 2.07 GiB in any hour of the window,
and the largest scratch folder standing at any hour of it was 4.26 GiB,
a round of an earlier day's that did not change.
It is small against this night and it is the cheapest of the options that changes anything.

Disqualifying problems.
- The owner's protection of a round's unlanded reports is the thing traded away,
  and the trade is worst exactly when it matters,
  a crash in the hour before a round ends.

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
round scratch held between 25 and 39 GiB for the whole evening,
and the largest single round's growth in one hour was 2.07 GiB.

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
The same 95 copies as Option 1,
about 3.74 gigabytes of allocation each,
without losing read access in a worktree.
Option 1 achieves that without a mount at all,
which is why this ranks below it.

Disqualifying problems.
- The design's own record treats a mount made after a unit starts as invisible to a confined reader,
  and the mount is the hazard rather than the cure once the copy is gone.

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
  not some (`/usr/bin/sanoid:1099` to `:1103`),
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
  the owner's answer of 2026-11-29 is that a later one whose maker is gone is deleted whole,
  and the round named under Option 1 is what removes the three that stand.
  So this cause has a decided remedy,
  merged on `main` and not yet established in the wrapper installed here,
  and is not a question for the owner.
- Other projects.
  The pattern is the one this machine already follows for its caches:
  put the ephemeral subtree on a dataset of its own and leave it out of the snapshot configuration.
  A Fedora discussion thread on ZFS layouts,
  read on 2026-11-30,
  lists `/var/cache`,
  `/var/lib/containers` and `/var/lib/libvirt` among the sets one writer leaves out with `com.sun:auto-snapshot=false`:
  <https://discussion.fedoraproject.org/t/zfs-partitioning-layout-recomendations/147199/6>.
  It names no worktree and no round scratch,
  so it supports the pattern and not any figure on this page.
- This project's own design.
  The ZFS worktree design already gives each worktree a dataset,
  and its "Space-pressure pruning" decision keeps the guard's current scope and reports what it cannot free.
  Option 2 is that design with the snapshot question answered for worktrees,
  and the answer is the part the design leaves open.

## Ranking

Ranked by one quantity:
the space of the evening's accounting that the option removes,
or,
where it removes no writes,
the space it gives back sooner.
Effort is a cost and never a reason for a place in the list.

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
  because Option 1 removes writes measured at about 3.74 gigabytes per copy,
  95 times that evening,
  while Option 2 removes no writes at all and can only give the same bytes back sooner,
  and its ceiling of 222.51 GiB is a fall of the place over a later window,
  not a measurement of the evening.
- Option 2 above Option 3,
  because Option 2 changes when every byte in the worktrees place comes back,
  and Option 3 changes 4.37 GiB of the 646.10 GiB the snapshots recorded.
- Option 3 above Option 7,
  because both leave the measured term alone where Option 3 removes 4.37 GiB,
  while Option 7 saves no writes at all and spends the owner's day of history,
  and Option 3 spends only the hourly copy of scratch.
- Option 7 above Option 4,
  because Option 7 gives space back sooner for everything written under `/home`,
  and Option 4 gives back none and only says something about it.
- Option 4 above Option 6,
  because Option 6 removes the same writes as Option 1 does without a mount,
  so its measured effect is already covered by an option above it,
  while Option 4 costs nothing and cannot make anything worse.
- Option 6 above Option 5,
  because Option 6 has the image copies behind it as a measured effect and a stated hazard,
  and Option 5 has no measurable effect on this machine at all.

Two pairs this page cannot order on evidence:
Option 5 against anything,
because it is unmeasurable here,
and Option 2's timing against Option 7's,
because neither the part of the 222.51 GiB that fell before 23:49:53 nor what a shorter hold returns was measured.

"Both,
in this order" is reachable:
Option 1 then Option 2 covers the writes and the hold,
and Option 3 can follow either.

## What would have to be measured before any of this is built

- The hold itself:
  how much of an evening's fall is bytes a snapshot still holds.
  That needs a night with the sampler this project ran for two hours on 2026-11-30
  (`zpool get allocated,bclonesaved` and the per-dataset `nwritten` counters every few minutes)
  plus a reading of the pool either side of one pruning,
  which is the only moment the figure can be read.
  The pruning at 21:00:30 on 2026-11-30 is the first that can be read.
- A worktree add's cost after the checkout moves to its own dataset,
  which is plan step 22's,
  whose retention and performance comparison of a clone add against ordinary Git is what sizes it.
- The builder's tests run in a worktree with no copy of the image.
  Nothing measured shows which rounds read `package/vm-builder/cli/output` at all,
  and since the move the worktree's folder is empty,
  so this is now a question about a round that expects an image there,
  not about the wrapper.
- What one removed worktree gives back at removal under destroy-at-once,
  which is the quantity Option 2's ceiling needs and no file holds.

## Questions for the owner

Two questions.
Each says what it changes,
what that gives up,
and what the evening's own figures say it is worth.
The order the work is built in is not asked:
it is the accepted plan's.
Option 1's rule is not asked:
the image is out of the checkout and the rule is on `main`.
A question you would rather leave to a measurement says so.

### Question 1: should round scratch stop being snapshotted?

A round's scratch folder is `~/temp/agent`,
and it is part of `/home`.
`/home` is one ZFS dataset that sanoid snapshots every hour and keeps 25 of.
A snapshot holds whatever the dataset held when it was taken,
so a file written and then deleted stays allocated until the snapshot holding it is pruned,
25 hours to 25 hours and 15 minutes later.
On the evening of 2026-11-29,
from 19:00 to 23:00,
the scratch place grew 4.37 GiB,
from 25.53 GiB to 29.90 GiB,
which is 0.68 percent of the 646.10 GiB the four hourly snapshots recorded written in those hours.
The repository's own rules already treat scratch as short-lived:
it expires a day after its last change,
a run's lasting reports are written into the repository,
and nobody is to count on scratch surviving a reboot.

Options:

1.  **Yes (recommended):**
    `~/temp/agent` becomes a dataset of its own,
    `zpcachyos/nosnap/agent-scratch`,
    with a section after home's in `/etc/sanoid/sanoid.conf` that says `autosnap = no`,
    the marker property that page describes,
    and a tenth line in the wrapper's list of datasets left out of the snapshots.
    It is applied by the agent and logged,
    as your answer of 2026-11-26 says.
    Space freed in scratch then comes back the moment the file is deleted.
    What that gives up:
    a `keep/` folder whose reports have not yet been copied into the repository loses its hourly restore after a power loss or a mistaken delete,
    and no round's scratch folder is in any snapshot at all.
    What the evening says it is worth:
    4.37 GiB of the 646.10 GiB,
    and the largest single round's growth in one hour was 2.07 GiB.
    It ranks third of the seven options,
    above shortening the history because it spends only the hourly copy of scratch and not your day of history.
2.  **No:**
    nothing changes.
    Scratch keeps its hourly copy and its 25-hour hold,
    and the 4.37 GiB of that evening stays allocated for 25 hours after it was written.

### Question 2: should each worktree get hourly snapshots of its own?

The ZFS worktree design you accepted on 2026-11-19 gives each worktree its own dataset,
a clone of a snapshot of the checkout,
mounted at `~/Monochromatic/.claude/worktrees/<name>`.
Removing a worktree destroys that clone and its own snapshots with it ("destroy at once",
your answer of 2026-11-19),
so a removed worktree's bytes come back at once under either answer below.
The design also says each clone needs its own snapshots,
and the wrapper's decided coverage leaves nine datasets out of home's hourly snapshots.
Answering "no" below would make the worktrees' container a tenth.

Options:

1.  **Yes (recommended):**
    each clone keeps hourly snapshots of its own,
    pruned with it.
    An hour of a worktree's uncommitted work can then be restored,
    which is the only copy such work has.
    What that gives up:
    bytes a round deletes or rewrites inside a live worktree stay allocated until that worktree's own snapshots are pruned,
    so a live worktree's deletions cost space for as long as its snapshots live.
    What the evening says:
    the disk images that cost the evening about 3.74 gigabytes each lived in worktrees,
    and the worktrees place fell 222.51 GiB between 23:00 and 02:35:56 as worktrees were removed.
    Under destroy-at-once that fall returns at removal under either answer,
    so this question is about live worktrees and not about that fall.
2.  **No:**
    the worktrees' container is left out of the snapshots,
    as a tenth exclusion with its tests.
    A worktree's uncommitted work then has no hourly restore,
    and a worktree removed by mistake takes it with it.
    What that buys:
    space returns as soon as a file is deleted inside a live worktree.
    Plan step 22 measures this policy either way,
    so this answer can also be left to that measurement.
