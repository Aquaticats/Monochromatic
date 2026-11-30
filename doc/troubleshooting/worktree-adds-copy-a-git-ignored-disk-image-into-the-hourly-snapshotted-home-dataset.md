# OpenZFS 2.4.4 with sanoid 2.3.0 keeps 25 hourlies of `/home`, and every `git worktree add` writes a git-ignored 3.9 GB disk image into it, so an evening of agent rounds holds hundreds of gibibytes and deleting them frees nothing for a day

Status:
unapproved and non-final.
Every quotation of a manual on this page is copied from the installed page's text
with its line justification collapsed to single spaces,
and a script compared each of the twenty quotations on this page with the file it names before the
commit that added the page.
A time written here is the clock's (`date --iso-8601=seconds`),
and a count here was measured by the command named beside it.
Written 2026-11-30 by a Pi run,
from measurements taken on this machine between 02:10 and 03:10
(`date --iso-8601=seconds`).
Nothing here is another project's defect (`Upstream` below).
The owner declares completion.

## The symptom, as a person meets it

- `df` on `/home` falls by hundreds of gibibytes in one evening and climbs back the next evening.
  On 2026-11-29 the coordinating session read 1,524.10 GiB available at 18:49:52
  and 1,236.87 GiB at 23:49:53,
  287.23 GiB less.
- Deleting the files does nothing.
  A completed round's scratch is cleared to its `keep/` folder,
  and a finished round's worktree is removed,
  and `df` does not move.
- The numbers do not agree with each other.
  The four hourly snapshots taken between 19:00 and 23:00 that evening record 646.10 GiB written
  (`zfs list -t snapshot -o name,creation,written,used -s creation zpcachyos/ROOT/cos/home`),
  while the pool lost 287.23 GiB.
- A folder another program has since deleted is still there,
  byte for byte,
  under `/home/.zfs/snapshot/<snapshot>/`,
  and reading it costs nothing.
- Space comes back in the evening,
  not when it is freed:
  at 02:15:00 on 2026-11-30 sanoid destroyed one snapshot and the pool gained what only that snapshot had held.

## What decides the space

### One dataset, snapshotted whole

`/home` is one ZFS dataset,
`zpcachyos/ROOT/cos/home`.
A ZFS snapshot is of a dataset,
and it holds every block the dataset referenced at that moment.
There is no way to leave a folder out of a snapshot of its dataset:
a folder is in the snapshot because it is in the dataset.
Leaving a folder out means giving it a dataset of its own and leaving that dataset out of the snapshot configuration.
The five mounted caches under home are exactly that (`zfs list -o name,mountpoint,used -r zpcachyos`):
`zpcachyos/nosnap/cargo-build` at `~/.cargo/build`,
`zpcachyos/nosnap/cargo-registry`,
`zpcachyos/nosnap/npm`,
`zpcachyos/nosnap/user-cache` at `~/.cache`,
`zpcachyos/nosnap/vm-builder-output` at `~/Monochromatic/package/vm-builder/cli/output`,
and `zpcachyos/nosnap/libvirt-images` at `/var/lib/libvirt/images`.
Everything else under `/home` is in the home dataset and therefore in each hourly snapshot:
`~/temp/agent` (the rule `ATH` scratch place),
`~/Monochromatic/.claude/worktrees` (the rule `WTU` worktree place),
and the other folders of the home folder.

### Sanoid's configuration

`/etc/sanoid/sanoid.conf` snapshots the home dataset with a template that keeps 25 hourlies:

```ini
# /etc/sanoid/sanoid.conf:12-15
# /home holds ~/temp/agent (1.5-2.5 TB, high churn). It keeps up to 25 hourlies;
# zfs-space-guard deletes the oldest whenever the pool goes over 85% full.
[zpcachyos/ROOT/cos/home]
  use_template = home
```

```ini
# /etc/sanoid/sanoid.conf:27-35
[template_home]
  frequently = 0
  hourly = 25
  daily = 0
  weekly = 0
  monthly = 0
  yearly = 0
  autosnap = yes
  autoprune = yes
```

`sanoid.timer` runs `sanoid.service` every 15 minutes
(`systemctl list-timers --all sanoid.timer`).
A snapshot is taken on the hour and the oldest is pruned once a quarter hour has gone by,
so a snapshot lives 25 hours to 25 hours and 15 minutes.
Measured in the journal,
with `journalctl --unit=sanoid.service`:

- `Nov 30 01:00:02 ... INFO: pruning zpcachyos/ROOT/cos/home@autosnap_2026-11-29_05:00:01_hourly ...`,
  25 hours and one second after that snapshot was created at 00:00:01 on 2026-11-29;
- `Nov 30 02:15:00 ... INFO: pruning zpcachyos/ROOT/cos/home@autosnap_2026-11-29_06:00:00_hourly ...`,
  25 hours and 15 minutes after it was created at 01:00:00.

The section has no `recursive = yes`,
so what sanoid takes is one `zfs snapshot` of the home dataset,
and its reach stops at the mounted `zpcachyos/nosnap/*` datasets because those are not children of the home dataset.

### The space guard, and the limit of its reach

`/usr/local/sbin/zfs-space-guard` destroys the oldest `autosnap_*` snapshots of one dataset
while the pool is above a percentage,
keeping the newest:

```bash
# /usr/local/sbin/zfs-space-guard:7-9
DATASET=${DATASET:-zpcachyos/ROOT/cos/home}
LIMIT=${LIMIT:-85}         # percent of pool capacity
KEEP=${KEEP:-1}            # newest snapshots that are never deleted
```

```bash
# /usr/local/sbin/zfs-space-guard:50
  if ! zfs destroy "${snaps[0]}"; then
```

It runs every five minutes (`journalctl --unit=zfs-space-guard.service`) and destroyed nothing on the night in question:
at 02:12:19 on 2026-11-30 the pool stood at 61 percent and at 02:40:43 at 62
(`zpool list -Hpo name,capacity zpcachyos`),
and the journal of its unit holds no `destroying` line for the night.
So between 19:00 and 23:00 on 2026-11-29 nothing could free a block that a snapshot held,
and the guard does not touch the mounted cache datasets at all,
whose deletions do free space at once.

## What the measurements show

Everything below was measured on 2026-11-30 after 02:10,
on the live pool and inside the snapshots
that already exist.
No snapshot was created or destroyed by this run,
and nothing on the pool was changed.
Every `du` ran once per tree,
in its own capped scope
(`systemd-run --user --scope --slice=agent-work.slice --expand-environment=no
--property=CPUQuota=200% --property=MemoryMax=2G --property=TasksMax=64 --property=IOWeight=1 du ...`).

### The home dataset's own content, hour by hour

`du --one-file-system` inside each hourly snapshot of home,
`/home/.zfs/snapshot/<snapshot>/`:

- snapshot created 2026-11-29 20:00:30,
  `/home` held 646.58 GiB:
  `~/Monochromatic` 370.59 GiB,
  of which `~/Monochromatic/.claude/worktrees` 361.35 GiB;
  `~/temp` 28.19 GiB;
  the other folders of the home folder 247.80 GiB;
- `~/Monochromatic/.claude/worktrees` alone:
  90.36 GiB at 19:00,
  361.35 GiB at 20:00,
  206.57 GiB in the live tree at 02:41;
- `~/temp/agent` alone:
  25.53 GiB at 19:00,
  28.17 GiB at 20:00,
  27.92 GiB at 21:00,
  32.66 GiB at 22:00,
  29.90 GiB at 23:00,
  33.90 GiB at 00:00,
  39.30 GiB at 01:00.

So the worktrees place is what moved,
and the scratch place is not:
the worktrees grew by 271.0 GiB in the hour from 19:00 to 20:00,
and round scratch stayed between 25 and 39 GiB all evening.

The count of entries in that place,
from `ls -A /home/.zfs/snapshot/<snapshot>/user/Monochromatic/.claude/worktrees | wc --lines`,
and the count of worktrees carrying a copy of the disk image,
from
`ls -d /home/.zfs/snapshot/<snapshot>/user/Monochromatic/.claude/worktrees/*/package/vm-builder/cli/output/qcow2/disk.qcow2 | wc --lines`:

- 19:00:
  25 entries,
  11 disk images;
- 20:00:
  93 entries,
  42 disk images;
- 21:00:
  88 entries,
  56 disk images;
- 22:00:
  85 entries,
  53 disk images;
- 23:00:
  97 entries,
  59 disk images;
- 00:00:
  64 entries,
  42 disk images;
- 01:00:
  59 entries,
  37 disk images;
- 02:00:
  42 entries,
  35 disk images;
- live at 02:38:22:
  41 entries,
  33 disk images.

### Each worktree carries a copy of a git-ignored disk image

`~/Monochromatic/package/vm-builder/cli/output` is a mounted dataset in the main checkout
(`zpcachyos/nosnap/vm-builder-output`,
3.69 GB) holding `qcow2/disk.qcow2`,
3,966,238,720 bytes.
The path is git-ignored:

```console
$ git check-ignore -v package/vm-builder/cli/output/qcow2/disk.qcow2
.gitignore:146:output/	package/vm-builder/cli/output/qcow2/disk.qcow2
```

A worktree has no mount there,
so the wrapper's ignored-state copy puts the image into the worktree
as an ordinary file of the home dataset.
Measured on the worktrees standing at 02:38:22,
33 of the 38 visible worktree directories carry that file at exactly 3,966,238,720 bytes,
and each of them is a real copy,
not a shared one,
because the source is on another dataset and `FICLONE` refuses across datasets.

That is 3,966,238,720 bytes per worktree,
3.69 GiB,
and the eight snapshot counts above are 11,
42,
56,
53,
59,
42,
37,
35:
48 copies appeared between 19:00 and 23:00 on 2026-11-29,
190.4 GB,
177.3 GiB,
of space used once and never shared.

### What that costs against the night's fall

- the pool lost 287.23 GiB between 18:49:52 and 23:49:53;
- the worktree image copies alone account for 177.3 GiB of it,
  61.7 percent,
  over the four hours in which 48 of them were written;
- the hour from 19:00 to 20:00 wrote 281.96 GiB by the snapshot's own accounting,
  of which the worktrees place grew 271.0 GiB,
  96.1 percent;
- in that same hour 31 image copies appeared,
  122.9 GB,
  114.5 GiB,
  so the other 156.5 GiB of that hour is the worktrees' own checkout content:
  tracked files written by the checkout,
  and the ignored state besides the image.
  How much of that 156.5 GiB was really written cannot be separated here.
  The difference between the window's 646.10 GiB of accounted writes and the pool's 287.23 GiB of
  real loss is made of two things that no record separates:
  bytes referenced again rather than written,
  and bytes freed again by a pruned snapshot or by a dataset without snapshots.
  So 177.3 GiB is a measured floor on the real writes of the window and 468.8 GiB is the ceiling.

## What `written` and `used` count, and why the two numbers disagree

`zfsprops(7)` at the installed version says:

```text
     written		   The amount of space referenced by this dataset, that
			   was	written	 since the previous snapshot (i.e. that
			   is not referenced by the previous snapshot).
```

```text
     used		   The amount of space consumed by this dataset and all
			   its descendants.  This is the value that is	checked
			   against  this dataset's quota and reservation.
```

Neither property is a measure of disk the pool gained.
A written byte counts here when the dataset referenced it and the previous snapshot did not,
and that is true of a byte that already existed elsewhere in the pool and was only referenced again.
Block cloning makes exactly that cheap.
`zpool-features(7)` says of the pool feature this pool has active
(`zpool get feature@block_cloning zpcachyos`):

```text
	     Block  cloning allows to create
	     multiple references to a single block.  It	 is  much  faster than
	     copying  the data (as the actual data is neither read nor written)
	     and takes no  additional space.	Blocks	can  be	 cloned	 across
	     datasets  under some conditions (like equal recordsize, the same
	     master encryption key, etc.).
```

Measured on the live pool at 02:25 by this run,
taking each reading twelve seconds after the step
so that the transaction group had committed:

- a real 512 MiB write to home's dataset:
  pool `allocated` +498,937,856 bytes,
  and `bclonesaved` unchanged;
- `cp --reflink=always` of that file inside the same dataset:
  `allocated` +57,532,416 bytes,
  `bcloneused` +536,870,912,
  `bclonesaved` +568,885,248,
  and home's `written`,
  `used` and `referenced` each +0.6 GB,
  the full size of the copy;
- deleting the copy:
  `bclonesaved` -536,870,912,
  `bcloneused` -536,870,912;
- deleting the source afterwards freed no space at all.

So a reflink copy is counted in `written` and in the dataset's `used` at its full size
while costing the pool nothing.
The pool keeps the sum of that difference,
and it is large here:

- `zpool get allocated,bcloneused,bclonesaved,bcloneratio zpcachyos`:
  `allocated` 2,367,952,723,968,
  `bcloneused` 25,778,405,376,
  `bclonesaved` 3,461,553,848,320,
  `bcloneratio` 146.40;
- the datasets' `used`,
  summed over `zfs get -Hpo name,property,value used -r zpcachyos`:
  5,819,803,975,680;
- 5,819,803,975,680 minus `bclonesaved` 3,461,553,848,320 is 2,358,250,127,360,
  which is `allocated` to within 0.4 percent.

That identity is how a reader tells real growth from accounted growth without `zdb`:
physical growth of the pool is the accounted growth of all datasets minus the growth of `bclonesaved`.
An earlier reading of this run was that `du` does not count a reflink copy;
that was wrong,
and the error is in the transient:
for the first seconds after `FICLONE`,
the `st_blocks` a `stat` reports for the destination reads 1,
and it becomes the full size at the next transaction group,
five seconds later by `zfs_txg_timeout`'s default.
The wrong reading is recorded here so the next investigator does not re-derive it.

The same accounting inflates `written` in the `~/Monochromatic/.claude/worktrees` place.
The wrapper fills a worktree through `package/git-policy/cli/src/native/worktree_copying/`,
whose own module note says it issues "the clone request that copies its bytes when the filesystem can",
and `package/git-policy/cli/src/native/subvolume/fs_kind.rs:209-212` answers that a
`FilesystemKind::Zfs` path may clone.
So the checkout files a worktree receives may be references rather than writes,
which is why the accounted figures below are a ceiling on real space and not a measurement of it.
Whether they are references on this machine was not measured for a standing worktree;
the one file in a worktree that cannot be a reference is the disk image,
whose source is a different dataset,
and that one is measured as a real copy (`The control` below).

## Where the 646.10 GiB of 19:00 to 23:00 went, as far as the files show

The four snapshots created at 20:00:30,
21:00:01,
22:00:00 and 23:00:03 record what was written in the hour before each of them,
281.96 GiB,
151.19 GiB,
76.61 GiB and 136.34 GiB,
646.10 GiB together.
Against that:

- `~/Monochromatic/.claude/worktrees`:
  90.36 GiB at 19:00 to 429.08 GiB at 23:00,
  a growth of 338.71 GiB,
  and 271.0 GiB of the peak hour's 281.96 GiB of `written`;
- `~/temp/agent`:
  25.53 GiB to 29.90 GiB,
  a growth of 4.37 GiB;
- the other folders of the home folder:
  247.80 GiB at 20:00 and 254.25 GiB at 00:00;
- the whole home dataset's own content,
  measured by the same `du`:
  646.58 GiB at 20:00 and 576.52 GiB at 00:00,
  so the dataset's content fell 70.06 GiB
  over the four hours in which the pool lost 287.23 GiB and its snapshots recorded 646.10 GiB.
  That is what a hold looks like:
  the dataset's live content shrinks while the pool's allocation grows.
- the disk image copies:
  48 new ones,
  177.3 GiB of space that is used once and shared with nothing.

### By round

Rounds are named here as the project names them.
Each round of the night wrote in three places:
its worktree,
its scratch,
and the shared build folder.
The window is 19:00 to 23:00 local on 2026-11-29:
that is the span whose four snapshots carry the 646.10 GiB,
because a snapshot's `written` covers the hour before its creation
(the brief for this run said 20:00 to 00:00,
one hour late,
and each snapshot's own `creation` shows the correction).

Which rounds wrote into the worktrees place,
and how much,
from the `du` of the place inside the 19:00 and 20:00 snapshots and the names of the entries:

- 68 entries appeared in the hour from 19:00 to 20:00,
  271.23 GiB together;
- 51 of them are the day's rounds,
  named `pi-<round>` or `<round>`,
  200.99 GiB,
  a mean of 3.94 GiB each;
  the largest were
  `pi-git-policy-cli-the-nested-namespace-lock-control-runs-in-the-gates-container-on-the-restricted-procfs`
  at 6.31 GiB,
  `pi-monochromatic-lint-the-test-image-names-its-base-through-the-cachyos-build-argument-and-not-by-an-image-id`
  at 6.20 GiB and
  `pi-guest-build-measurement-the-doctor-zfs-route-drivers-round-with-its-build-inside-outside-and-on-a-bigger-size`
  at 6.10 GiB;
- the other 17 are the wrapper's own staging folders,
  `.cli-git-worktree-copy-<uuid>`,
  70.24 GiB,
  a mean of 4.13 GiB each;
  they are left behind by a worktree add and removed later;
- 31 of the 51 rounds' worktrees carry the disk image at 20:00,
  which is the 31 new copies the counts above record,
  114.5 GiB of real bytes in that hour.

Which rounds wrote into scratch,
and how much:

- one round's scratch grew 2.07 GiB in an hour,
  and no other round passed 0.23 GiB:
  `guest-build-measurement-the-sanoid-coverage-drivers-round-with-its-build-inside-outside-and-on-a-bigger-size`
  grew 2.07 GiB from 21:00 to 22:00,
  and that is the hour its four `container-out-*` folders appear in;
  next are `pi-runs` and
  `guest-build-measurement-the-doctor-zfs-route-drivers-round-with-its-build-inside-outside-and-on-a-bigger-size`
  at 0.23 GiB each;
- the whole scratch place grew 4.37 GiB over the four hours,
  spread over 3,237 to 3,335 folders;
- the largest standing scratch folders are rounds of earlier days
  (`monochromatic-lint-alpha-16-release-review-2026-11-26` at 4.26 GiB,
  `fence-size-read-beside-source-check-2026-11-21` at 1.64 GiB),
  which changed not at all.

What a round's steps wrote,
in the terms the machine keeps:

- `git worktree add`:
  about 6.1 GiB of worktree per round-named entry,
  of which 3.69 GiB is the disk image and the rest the checkout and the ignored state besides it;
- a container build whose output lands in scratch writes one `container-out-*` folder of about 2 GiB:
  the round for the sanoid coverage driver kept four of them,
  written between 00:00 and 01:02,
  and its `steps.tsv` names the steps that produced them;
- the guest-build rounds' builds ran inside guests on rented machines and wrote nothing to home;
  their `steps.tsv` (`create`,
  `shared-folder`,
  `prepare`,
  `guest-facts`,
  `sampler-push`,
  `snapshot`,
  `source-push`,
  `build`,
  `arms`,
  `pull`,
  `destroy`) is the record of that,
  and none of those steps writes more than a few hundred megabytes here.

### Which dataset grew, measured now because the night left no record

The night left no per-dataset record of its own growth.
What replaces it is the same reading taken while rounds run,
every two minutes,
into one file:
`zpool get allocated,free,bcloneused,bclonesaved,capacity`,
`zfs get used,usedbysnapshots,referenced,written` for every dataset,
and every dataset's `nwritten` and `unlinks` from `/proc/spl/kstat/zfs/zpcachyos/objset-*`.
That sampler was started at 02:12:19 on 2026-11-30 and this page quotes the two six-minute windows
it holds that fall outside this run's own probes.

- 02:34:42 to 02:40:43:
  the pool's `allocated` grew 3,463,454,720 bytes,
  3.23 GiB,
  of which `bclonesaved` grew 1,598,054,400 bytes,
  1.49 GiB;
  the home dataset's `used` grew 1.93 GiB,
  its `referenced` fell 4.39 GiB,
  and its `usedbysnapshots` grew 6.33 GiB;
  `zpcachyos/nosnap/cargo-build`'s `used` grew 2.61 GiB;
  the two datasets' growth minus the pool's `bclonesaved` growth is 3.05 GiB,
  against 3.23 GiB of real growth,
  and the 0.18 GiB left is the smaller datasets'.
- 02:24:42 to 02:30:42:
  `allocated` grew 2.95 GiB,
  `bclonesaved` 1.85 GiB,
  home's `used` 3.29 GiB
  (its `referenced` fell 3.02 GiB while `usedbysnapshots` grew 6.31 GiB),
  and `cargo-build`'s `used` 1.49 GiB;
  the same sum is 2.93 GiB against 2.95 GiB.

Two things follow,
and they are the answer to "which dataset grew":

- at this hour both grew,
  the build dataset by 1.49 to 2.61 GiB and home by 1.93 to 3.29 GiB in six minutes,
  and the identity above closes within 6 percent in both windows,
  which is what says the reading is measuring what it claims;
- home's growth is not its live content:
  its `referenced` fell while its `usedbysnapshots` grew by three times as much,
  so nearly all of home's growth is the hold,
  the deleted bytes of rounds
  that ended inside the window;
- about half of what the two datasets account for is clone references rather than writes,
  `bclonesaved` growing by 1.49 to 1.85 GiB against 3.23 and 2.95 GiB of real growth.

What this cannot do is go back:
the counters are cumulative since the module loaded at 05:18:57 on 2026-11-29,
and nothing keeps their history,
so the night's own split between home and the datasets without snapshots is not recoverable from them.

### What cannot be attributed

- Which round created which worktree:
  the worktrees are named for the round,
  but 17 of the 68 entries that appeared in the peak hour are the wrapper's own staging folders,
  named `.cli-git-worktree-copy-<uuid>`,
  so the count of worktrees is not the count of rounds,
  and a round's own commits are the only record of what its worktree held.
- How much of the accounted growth was clone-shared:
  the pool keeps `bclonesaved` as one figure,
  not one per dataset,
  and nothing keeps its history,
  so the share of the night's 646.10 GiB
  that was references rather than writes cannot be read for a past interval.
  The `zdb` that would answer it needs a privilege this account does not have.
- How much of the night went into the datasets without snapshots,
  `zpcachyos/nosnap/cargo-build` above all.
  That dataset kept 1.13 TB of writes since the last boot
  (`/proc/spl/kstat/zfs/zpcachyos/objset-*/nwritten`,
  `zpcachyos/nosnap/cargo-build` 1,132,009,086,669 bytes against home's 1,479,925,181,004),
  and its 16 shard folders under `~/.cargo/build` were each written during 19:00 to 23:00
  (`ls -l --directory ~/.cargo/build/*/`,
  times such as 19:07:05,
  20:33:14,
  21:08:50,
  22:39:36).
  That dataset has no snapshots,
  so it has no per-hour record,
  and walking it is forbidden
  (`AGENTS.md`;
  the rules every Pi brief carries).
- The per-hour free-space readings themselves:
  none were kept.
  The two readings of the evening come from one program,
  at 18:49:52 and 23:49:53.

### The share this page accounts for

Of the 646.10 GiB the four snapshots recorded,
this page accounts for:

- the worktrees place's growth,
  338.71 GiB,
  52.4 percent,
  measured by `du` inside the snapshots at both ends of the window;
- `~/temp/agent`'s growth,
  4.37 GiB,
  0.68 percent,
  measured the same way;
- and the part of both that is the disk image:
  177.3 GiB of the 646.10 GiB,
  27.4 percent,
  is measured real rather than accounted.

The rest of the 646.10 GiB is home's remaining folders,
which this page measures only as one total per hour,
and two things no record separates:
the clone-shared fraction of everything above,
and rewrites of bytes already counted once (a file rewritten in three hours counts in three snapshots'
`written` and once in `du`).
So each share above is a floor on what that place accounts for,
not an exact division.

Of the 287.23 GiB that the pool actually lost,
the same page accounts for 177.3 GiB,
61.7 percent,
as image copies,
and cannot split the other 110.0 GiB between home's other writes and the datasets without snapshots.

## How to see it again

Read what the dataset and the pool say,
in one pass:

```sh
zfs list -t snapshot -o name,creation,written,used -s creation zpcachyos/ROOT/cos/home
zfs get used,usedbysnapshots,referenced,written zpcachyos/ROOT/cos/home
zpool get allocated,free,bcloneused,bclonesaved,bcloneratio,capacity zpcachyos
```

Read what each dataset has been writing since the module loaded,
which no snapshot can give:

```sh
for f in /proc/spl/kstat/zfs/zpcachyos/objset-*; do
  awk '$1=="dataset_name"{n=$3} $1=="nwritten"{print n, $3}' "$f"
done
```

Read what sanoid took and pruned,
and when:

```sh
journalctl --unit=sanoid.service | grep 'pruning zpcachyos/ROOT/cos/home@'
systemctl list-timers --all sanoid.timer
```

Find the copies,
without walking a large tree,
where the worktrees are:

```sh
ls -d /home/user/Monochromatic/.claude/worktrees/*/package/vm-builder/cli/output/qcow2/disk.qcow2 \
  | wc --lines
```

Measure one folder inside a snapshot,
once,
capped:

```sh
systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
  --property=CPUQuota=200% --property=MemoryMax=2G --property=TasksMax=64 --property=IOWeight=1 \
  du --one-file-system --block-size=1 --max-depth=1 \
  /home/.zfs/snapshot/autosnap_2026-11-30_02:00:01_hourly/user/Monochromatic/.claude/worktrees
```

### A deleted file's space is still held, shown with the snapshots that exist

The round `troubleshooting-openzfs-relatime-records-a-read-at-most-once-a-day-so-unread-for-a-day-needs-an-access-time-two-days-old`
kept a shallow clone of the Linux source in its scratch and cleared it when it ended.
Its `keep/` folder is all that stands now.
The 21:00 snapshot still holds the clone:

```console
$ du --one-file-system --block-size=1 --summarize \
    /home/.zfs/snapshot/autosnap_2026-11-30_02:00:01_hourly/user/temp/agent/troubleshooting-openzfs-relatime-records-a-read-at-most-once-a-day-so-unread-for-a-day-needs-an-access-time-two-days-old-scratch/source-clone-of-linux-stable-at-v7.3.6
1148548096	/home/.zfs/snapshot/autosnap_2026-11-30_02:00:01_hourly/user/temp/agent/troubleshooting-openzfs-relatime-records-a-read-at-most-once-a-day-so-unread-for-a-day-needs-an-access-time-two-days-old-scratch/source-clone-of-linux-stable-at-v7.3.6
$ head -3 /home/.zfs/snapshot/autosnap_2026-11-30_02:00:01_hourly/user/temp/agent/troubleshooting-openzfs-relatime-records-a-read-at-most-once-a-day-so-unread-for-a-day-needs-an-access-time-two-days-old-scratch/source-clone-of-linux-stable-at-v7.3.6/README
Linux kernel
============
$ ls /home/user/temp/agent/troubleshooting-openzfs-relatime-records-a-read-at-most-once-a-day-so-unread-for-a-day-needs-an-access-time-two-days-old-scratch/
keep
```

1.07 GiB that nothing on the live filesystem can free,
readable only because a snapshot holds it.

### The control: a file no snapshot saw gives its space back at once

The same measurement must be able to show space returning,
or it proves nothing.
A worktree of this run was created at 02:10 on 2026-11-30,
after the 02:00 snapshot,
so no snapshot holds anything in it.
Its copy of the disk image was deleted at 02:25:45:

```console
$ date --iso-8601=seconds; zpool get -Hpo value allocated,free,bclonesaved zpcachyos
2026-11-30T02:25:45-05:00
2371692838912
1459417989120
3461553848320
$ rm -rf /home/user/Monochromatic/.claude/worktrees/<this run's worktree>/package/vm-builder/cli/output/qcow2
$ sync; sleep 13; date --iso-8601=seconds; zpool get -Hpo value allocated,free,bclonesaved zpcachyos
2026-11-30T02:26:10-05:00
2367952723968
1463158104064
3461553848320
```

3,740,114,944 bytes of `allocated` given back within 25 seconds,
and `bclonesaved` unchanged to the byte,
which is what the deletion of a real copy looks like;
home's `used` fell 3,962,818,560 bytes at the same moment,
the file's own size,
and its `referenced` fell by the same amount.
and `bclonesaved` unchanged,
which is what a real copy's deletion looks like.

## When the space held that night comes free

From the snapshots' own times (`zfs list -t snapshot -o name,creation`),
and the measured lag of 25 hours to 25 hours and 15 minutes between a snapshot's creation and its pruning:

- data written 19:00 to 20:00 on 2026-11-29,
  held by the snapshot created 20:00:30,
  is freed between 20:15 and 20:30 on 2026-11-30;
- data written 20:00 to 21:00,
  held by the snapshot created 21:00:01,
  between 21:15 and 21:30 on 2026-11-30;
- data written 21:00 to 22:00,
  held by the snapshot created 22:00:00,
  between 22:15 and 22:30 on 2026-11-30;
- data written 22:00 to 23:00,
  held by the snapshot created 23:00:03,
  between 23:15 and 23:30 on 2026-11-30;
- data written 23:00 to 00:00,
  held by the snapshot created 00:00:07 on 2026-11-30,
  between 00:15 and 00:30 on 2026-12-01.

Each of those frees the space only that snapshot held,
which is the `used` column and not the `written` column:
the four snapshots' `used` values are 76.07 GiB,
29.00 GiB,
30.72 GiB and 107.95 GiB,
243.74 GiB together,
because a block shared with a neighbouring snapshot is freed only
when the last snapshot holding it goes.
A list at 02:33 on 2026-11-30 shows the outcome of the first of those prunings:
`zfs list -t snapshot zpcachyos/ROOT/cos/home` no longer lists `autosnap_2026-11-29_06:00:00_hourly`.

Sooner than that,
only the guard can free it,
at 85 percent of the pool,
and it would free the owner's hourly history to do it.

## What does not work

- Deleting the files.
  Measured above:
  the space stays held by the snapshot that saw them.
- Deleting a worktree.
  Same,
  and the worktree's ignored-state copy of the image is the largest part of it.
- Waiting for the wrapper's own cleanup,
  or the build folder's.
  The wrapper removes the worktree and the round's launcher clears the scratch;
  neither can free a block a snapshot holds.
- `zfs diff` between two snapshots,
  to see what grew.
  It needs a privilege this account does not have;
  the run was told not to ask for it.
- `zpool history`,
  to see what was destroyed and when.
  It answered `cannot show history for pool 'zpcachyos': permission denied`.
- Reading a per-dataset physical size.
  ZFS has none:
  `used`,
  `referenced` and `logicalused` all count each reference,
  as the probe above shows,
  and the pool's `bcloneused` and `bclonesaved` are one figure for the whole pool.
- Checking the two evening readings against each other.
  1,524.10 GiB and 1,236.87 GiB came from a program that prints `statfs` availability,
  which is the pool's free space less `spa_slop_shift`'s one thirty-second,
  about 111 GiB of this pool.
  A `zpool get free` reading and a `df` reading of the same minute differ by that much,
  and mixing them invents a rise or a fall that did not happen.
- Moving the data after the fact.
  Copying the worktrees elsewhere and deleting them here frees nothing while the snapshots live.

## Upstream

Nothing here is a defect of OpenZFS or of sanoid:
both do what they document,
and every number above follows from those documents.

## What this page does not cover

- How much of the night's writes went to the datasets without snapshots,
  and which of them.
  That needs a sampler of `zpool get allocated,bclonesaved` and of the per-dataset `nwritten`
  counters run through such an evening,
  which this run started at 02:12 on 2026-11-30 and can only report for its own two hours,
  not for the night.
- The other folders of the home folder.
  They are measured here only as one total per hour.
- A changed dataset,
  a snapshot or the guard:
  this run was authorised to read and not to change,
  so what a separate dataset for worktrees would give was worked out from the existing figures and not tried.
