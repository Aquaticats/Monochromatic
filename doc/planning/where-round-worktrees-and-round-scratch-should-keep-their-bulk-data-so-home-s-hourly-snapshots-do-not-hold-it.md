# Where round worktrees and round scratch should keep their bulk data so that the hourly snapshots of `/home` do not hold it

Status:
unapproved and non-final.
A proposal,
not a decision.
Written 2026-11-30 by a Pi run,
from the measurements in
`doc/troubleshooting/worktree-adds-copy-a-git-ignored-disk-image-into-the-hourly-snapshotted-home-dataset.md`,
whose numbers this page reuses without repeating their commands.
The owner declares completion.

## What has to be decided, and why now

`/home` is one ZFS dataset,
snapshotted hourly by sanoid with 25 snapshots kept
(`/etc/sanoid/sanoid.conf`,
`template_home`).
Every byte a round writes under `/home` and then deletes stays allocated for about 25 hours.
On 2026-11-29 that cost the pool 287.23 GiB of available space in five hours,
and the four hourly snapshots created between 20:00 and 23:00 record 646.10 GiB written for
the hours from 19:00 to 23:00.
Of that,
one measured term is 177.3 GiB:
48 fresh copies of a 3,966,238,720 byte disk image,
one per worktree created that evening,
each a real copy because the image's own dataset
(`zpcachyos/nosnap/vm-builder-output`) is not the home dataset and `FICLONE` refuses across datasets.
The other large term is the worktrees place itself,
which grew 271.0 GiB in the hour from 19:00 to 20:00 while 51 worktrees were created.

The workload this must serve is the one the machine actually runs:
dozens of rounds at once,
each with a worktree and a scratch folder,
some carrying gibibytes of build output,
over a home dataset that is the owner's protection against loss.

## The options

Each option is worked through to its disqualifying problems.
"What it would have saved that night" is worked from the measurements above and says which quantity it is a saving of:
pool space never written,
or pool space given back sooner.

### Option 1: stop copying a mounted dataset's contents into a worktree

How it works.
The ignored-state copy already has a rule against writing through a mount boundary
(`package/git-policy/cli/src/native/worktree/worktree_snapshot_source_cheap_refusals.rs`
and the design's "refuse the clone fill rather than writing through a boundary").
The wrapper learns the mountpoints of the datasets mounted inside the checkout
(`findmnt --target`,
the same fact `doctor` already reads for the nested-mount inventory) and leaves their contents out of the copy,
placing an empty directory or a note in their place.
For `~/Monochromatic/package/vm-builder/cli/output` that is one path.

What it stores or changes for good.
One rule in the ignored-state selection and its tests.
No dataset,
no mount,
no snapshot changes.

What it gives up.
A worktree no longer has the builder's disk image in it.
A round that needs the image reads it from the main checkout's mount or from the cache folder the
owner's answer of 2026-11-29 already sends the builder's output to
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Where mvm's images and the VM builder's output live:
the account's cache folder").
The place a `keep/` folder stands is untouched,
so a power loss or a mistaken delete costs what it costs today.

What it would have saved that night.
177.3 GiB of pool space never written,
61.7 percent of the 287.23 GiB the pool lost,
and 114.5 GiB of it in the single hour from 19:00 to 20:00.

Disqualifying problems.
- A test that builds an image inside a worktree may expect the image to be there.
  Nothing measured here shows which rounds read `package/vm-builder/cli/output` from a worktree,
  so that is the first thing to measure before building this,
  together with one run of the builder's tests in a worktree without the copy.
- The rule generalises:
  any dataset mounted inside the checkout stops being copied.
  That is what is wanted for `output/`,
  and it is a behaviour change for anything else mounted there later.
- It does not touch the other 110.0 GiB of that night's fall,
  which this page cannot attribute.

### Option 2: give the worktrees place a dataset of its own, whose snapshots die with it

How it works.
This is the project's own ZFS worktree design,
narrowed.
`doc/planning/cli-git-zfs-worktree-design-proposal.md` puts the checkout on
`zpcachyos/ROOT/cos/home/monochromatic-git-checkout` and each managed clone in
`.../monochromatic-git-worktree-clone-datasets`,
an unmounted container whose children mount at `~/Monochromatic/.claude/worktrees/<name>`.
Home's sanoid recursion reaches both siblings and each clone,
and the design gives each clone its own snapshots.
The project's destroy-at-once policy removes a clone's snapshots with the clone,
so a removed worktree's bytes come back at removal instead of 25 hours later.
The narrowing this proposal adds is one of two,
and the owner picks:
leave the clone container out of the snapshot configuration (a `nosnap` container,
or a section
after home's with `autosnap = no`),
or keep the design's per-clone snapshots and rely on destroy-at-once.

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
- Rollback of a worktree's contents.
  Today the hourly snapshot of home can give back an hour of a round's uncommitted work in a worktree.
  Under this option the worktree lives in a dataset whose snapshots,
  if kept at all,
  die with the worktree,
  so a worktree removed by mistake takes its uncommitted work with it.
  The round's `keep/` folder is unaffected:
  it is scratch,
  not worktree.
- Same-dataset reflinking.
  The wrapper's rung 2 refuses across datasets,
  and after this change the checkout and every worktree are different datasets.
  A worktree add then copies files instead of sharing them,
  so it writes more than it does today.
  That is the design's own rung 3,
  and it is the opposite of what this proposal is for unless the checkout moves too,
  which the design's one-time move does.
- A power loss costs a worktree's uncommitted work,
  where today it may be recovered from the last hourly snapshot.

What it would have saved that night.
Not writes but hold:
between 23:00 and 02:35 the number of disk-image copies fell from 59 to 34,
so 25 worktrees were removed with 92.4 GiB of real image copies plus about 50 GiB of their own checkouts inside them,
all of it freed at removal instead of at 25 hours.
Worked from the same figures,
that is up to 142 GiB of the pool's fall returned early,
and the pool would have stood higher through the evening by the part of it the night had already deleted.

Disqualifying problems.
- It changes what a snapshot of home means for a worktree,
  and the design's own guarantee
  ("each living clone pins its checkout origin") is about the clone's history,
  not about uncommitted work.
- Its reflink cost is real and lands on every future worktree add unless the checkout and the
  worktrees share one dataset,
  which the design's one-time move is what achieves.

### Option 3: give round scratch a dataset without snapshots

How it works.
`~/temp/agent` becomes a dataset,
`zpcachyos/nosnap/agent-scratch`,
mounted where the rule `ATH` already puts scratch.
The home section in `/etc/sanoid/sanoid.conf` gains an exclusion section for it placed after home's,
with `autosnap = no`,
plus the marker property (the order and the words are `doc/runbook/zfs-sanoid-coverage-and-the-space-guard.md`'s).

What it stores or changes for good.
One dataset,
one mount,
one excluded section,
one marker property,
and a line in the wrapper's
coverage list (`package/git-policy/cli/src/native/health/sanoid_coverage/decided_coverage.rs`) with its tests.

What it gives up.
Rollback of scratch,
and with it the only protection a round's `keep/` folder has today.
On a power loss,
a `keep/` folder whose reports and measurements have not yet been copied into the repository is gone,
and no snapshot can give it back;
the same is true after a mistaken delete.
Scratch is not cache by the owner's own record,
which is why this is written as a choice and not as the same thing as `~/.cache`.

What it would have saved that night.
4.37 GiB of writes,
0.68 percent of the 646.10 GiB,
and the part of it that rounds cleared
before they ended,
which is the difference between what each round wrote into scratch and the `keep/` folder that stands now.
It buys little against this night and a great deal against a round
whose container output grows to tens of gibibytes,
which is a thing one of the night's rounds did
(9.25 GiB live at 02:35,
four `container-out-*` folders of about 2 GiB each).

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
The measurement that would set the threshold is in this run's figures:
a worktree add that receives the image writes about 6.5 GiB,
of which 3.69 GiB is the image,
and the mean over the 51 worktrees that appeared in the peak hour was 3.94 GiB;
round scratch held between 25 and 39 GiB for all of the evening,
and the largest single round's folder was 9.25 GiB.

What it stores or changes for good.
One threshold and its rationale,
in the driver,
and a line in its output.

What it gives up.
Nothing but a line,
unless the threshold is made a refusal,
which ends a round that would otherwise run.
The place a `keep/` folder stands is untouched.

What it would have saved that night.
Nothing,
because scratch was never the problem;
and nothing for the worktree side,
because a worktree add at 6.5 GiB would have tripped the threshold only if it had been set where the image is,
which is Option 1's decision,
not this one.
Its value is the next unknown writer.

Disqualifying problems.
- A threshold set from one night's figures is a guess about the next night.

### Option 5: hand build output from one rented machine to another without it landing here

How it works.
The `guest-build-measurement-*` rounds already do this:
the build runs in a guest on a rented machine and the test runs in a guest on another,
and what crosses this host is what the round keeps.
The rule would be a brief's rule:
no round stages a gigabyte of build output in `~/temp/agent` when it
can be copied between the two rented machines directly.

What it stores or changes for good.
Nothing on this machine.
It is a rule for briefs.

What it gives up.
The host can no longer serve as a staging point for a round that has no other route between the two machines,
and a round that must inspect the bytes has to fetch them.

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
`zpcachyos/nosnap/vm-builder-output` is mounted at each worktree's
`package/vm-builder/cli/output` by the same descriptor-mount machinery the design already builds for clones,
instead of the ignored-state copy filling it with bytes.

What it stores or changes for good.
One mount per worktree,
and the wrapper's mount bookkeeping.

What it gives up.
Two rounds building at once would write to one folder,
and a mount under a worktree is the "misplaced attach" hazard the design devotes a section to.
A power loss leaves the mount dangling.

What it would have saved that night.
The whole 177.3 GiB,
as Option 1 does,
without losing the image's availability in a worktree.

Disqualifying problems.
- Shared output between concurrent rounds is a correctness problem,
  not a space problem,
  and the design's own record treats a mount made after a unit starts as invisible to a confined reader.

### Option 7: shorten the hourly history, or move the guard's limit

These are the owner's,
named only as what they are:
the snapshots of home are the owner's protection against loss,
and this page does not trade them.
`sanoid.conf`'s `hourly = 25` and `zfs-space-guard`'s `LIMIT=${LIMIT:-85}` both decide how long the
hold lasts and when the guard steps in.

How it works.
A smaller `hourly` count frees each hour's bytes sooner;
a lower `LIMIT` makes the guard act earlier.

What it stores or changes for good.
Two numbers,
and less of the owner's history.

What it gives up.
The owner's ability to go back a day.

What it would have saved that night.
A hold of 12 hourlies instead of 25 would have freed each hour's bytes after about 12 hours instead of 25,
so of the night's 646.10 GiB the part already deleted would have come back the same evening instead of the next one.
It saves no writes.

Disqualifying problems.
- It spends the owner's protection to buy space,
  and it is the only option here that does.

## What the options miss, and what was looked for

- sanoid itself.
  Version 2.3.0 has no path exclusion:
  with `recursive = yes` it copies the parent's
  settings onto every child dataset without checking whether the child has a section of its own
  (`/usr/bin/sanoid:1077` to `:1122`),
  so an exclusion is a child dataset whose section stands after the parent's,
  with `autosnap = no`.
  `skip_children = yes` skips all children,
  not some (`/usr/bin/sanoid:1099` to `:1103`),
  and `recursive = zfs` takes one `zfs snapshot -r` that no child can leave (`/usr/bin/sanoid:1080`).
  So every option above that excludes anything is a dataset boundary,
  and there is no configuration that leaves one folder out.
- OpenZFS itself.
  A snapshot is of a dataset (`zfs-snapshot(8)`,
  `zfsconcepts(7)`);
  there is no per-path snapshot and no exclusion inside one.
  Block cloning (`zpool-features(7)`,
  `block_cloning`) would make a copy free if the source were on the same dataset,
  which the image's source is not.
  A quota on a worktrees dataset would bound the place but fail writes when reached.
- Other projects.
  The pattern in the field is the same one this machine already follows for its caches:
  put the ephemeral subtree on a dataset of its own and leave it out of the snapshot configuration,
  keeping the snapshot for the data a person would want back
  (a Fedora discussion thread on ZFS layouts,
  which lists `/var/cache`,
  `/var/lib/containers` and `/var/lib/libvirt` as sets to keep out of snapshots:
  <https://discussion.fedoraproject.org/t/zfs-partitioning-layout-recomendations/147199/6>).
  The recorded limit is the one this record found:
  a block is freed only when no snapshot references it any more
  (<https://unix.stackexchange.com/questions/533040>).
- This project's own design.
  The ZFS worktree design already gives each worktree a dataset,
  and its "Space-pressure pruning" decision keeps the guard's current scope and reports what it cannot free.
  Option 2 is that design with the snapshot question answered for worktrees,
  and the answer is the part the design leaves open.

## Ranking

Ranked by what each delivers for this workload:
dozens of rounds at once,
each with a worktree and scratch,
some carrying gibibytes of build output,
on a home dataset that is the owner's.

1.  Option 1,
   stop copying a mounted dataset's contents into a worktree.
2.  Option 2,
   give the worktrees place a dataset of its own.
3.  Option 4,
   warn on a measured size.
4.  Option 3,
   give scratch a dataset without snapshots.
5.  Option 5,
   hand build output between the rented machines.
6.  Option 6,
   mount the builder's output into each worktree.
7.  Option 7,
   shorten the hourly history or move the guard.

The reason for every adjacent pair:

- Option 1 above Option 2,
  because Option 1 removes 177.3 GiB of writes for one rule and changes no snapshot semantics,
  while Option 2 only gives back,
  and later,
  the bytes the night had already deleted,
  and costs the worktree its same-dataset reflink.
- Option 2 above Option 4,
  because Option 2 changes what the pool holds and Option 4 only says something about it;
  against this night a warning saves nothing at all.
- Option 4 above Option 3,
  because both are small against this night,
  and Option 3 spends a `keep/` folder's rollback while Option 4 spends nothing.
- Option 3 above Option 5,
  because Option 3 is measurable from this machine's records and Option 5 is not.
- Option 5 above Option 6,
  because Option 5 risks nothing and Option 6 risks two rounds writing one folder.
- Option 6 above Option 7,
  because Option 7 spends the owner's history,
  which no other option does,
  and buys only an earlier release of bytes that Option 1 stops writing and Option 2 gives back at removal.

"Both,
in this order" is reachable:
Option 1 then Option 2 covers both the writes and the hold,
and Option 3 can follow either.

## What would have to be measured before any of this is built

- The builder's tests run in a worktree with no copy of the image (Option 1's first risk).
- The number of rounds that read `package/vm-builder/cli/output` at all,
  from the rounds' own logs.
- A worktree add's cost after the checkout moves to its own dataset (Option 2's reflink cost),
  which the design's step 20 and its guest arms are the right place for.
- A night with the sampler this run started (`zpool get allocated,bclonesaved` and the per-dataset
  `nwritten` counters every few minutes),
  which is what would attribute the next fall to a dataset rather than to the pool.

## Questions for the owner

1.  May the wrapper stop copying the contents of a dataset mounted inside the checkout into a worktree,
   so that `package/vm-builder/cli/output` is an empty folder in a worktree and the image
   is read from the checkout's mount or the cache folder?
2.  May `~/temp/agent` become a dataset without snapshots,
   accepting that a round's `keep/` folder
   then has no rollback after a power loss or a mistaken delete?
3.  Which do you want built first,
   the wrapper's rule of question 1 or the worktrees dataset of Option 2,
   and in Option 2 do you want the clone container left out of the snapshot configuration
   or the design's per-clone snapshots kept with destroy-at-once?
