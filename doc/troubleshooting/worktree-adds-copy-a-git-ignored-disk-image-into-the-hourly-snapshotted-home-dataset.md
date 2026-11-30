# OpenZFS 2.4.4 with sanoid 2.3.0 keeps 25 hourlies of `/home`, and a worktree's ignored-state copy put a git-ignored 3.97 GB disk image into them: one evening's snapshots caught 101 image files, 95 of them at full size, and a copy cannot be a clone between these datasets because their master keys differ

Status:
unapproved and non-final.
The owner declares completion.

The title states what was measured.
Two superseded forms of it are given in
`Why this page exists, and the earlier reasons it withdrew` below,
with why each does not hold:
"every `git worktree add` copied" is false for 20 of the peak hour's 51 round-named entries
and for 3 of the 25 worktrees older than the move,
and "sanoid frees their space a day later" was a time nobody observed,
false for the copies that still stand under live worktrees.

Written 2026-11-30 by a Pi run,
from measurements taken on this machine between 02:10 and 02:49
(`date --iso-8601=seconds`;
the last commit that wrote the first version is `94dbfc4ca4`,
whose `git log --format=%cI` is 2026-11-30T02:49:19-05:00).
Revised twice the same day.
The first revision answered this page's first gate read,
sixteen findings,
in the section `The gate read of 2026-11-30, finding by finding` below.
The second revision,
by a third Pi run,
answers the second gate read of 2026-11-30,
twenty-seven findings,
in `The second gate read of 2026-11-30, finding by finding` below,
corrects every figure that revision showed did not reproduce,
and re-reads what the machine says now,
recorded in `What changed since this page was written` below
and in `zfs-readings-of-2026-11-30.txt` in the evidence folder,
which is where the new readings of the second revision come from.
Every reading in this page is dated where it is used.
The second revision is unapproved and non-final as well,
and the reader should not take it as a second pass over its own work:
its figures are recomputed by `recompute-every-figure-the-pages-state.py`
in the evidence folder,
which prints the rows of the files each one comes from.

Conventions this page keeps:

- a time written here is a clock's (`date --iso-8601=seconds`) or a commit's (`git log --format=%cI`),
  never a round figure;
- a count here was measured by the command named beside it;
- every quotation of a manual,
  a source file or a program's output is copied from the file it names,
  and `check-the-quotations.ts` in the evidence folder beside this page compares each of them with that file;
- a sentence that states a cause,
  an amount of real space,
  or a time something comes free,
  names the measurement or the source behind it beside it,
  and where the evidence never existed the sentence says so.

Nothing here is another project's defect (`Upstream` below).

## The symptom, as a person meets it

- `df` on `/home` falls by hundreds of gibibytes in one evening.
  On 2026-11-29 the coordinating session read 1,524.10 GiB available at 18:49:52
  and 1,236.87 GiB at 23:49:53,
  287.23 GiB less.
  Those are two readings of one program,
  and they are in no measurement file of this run
  (`What cannot be attributed` below).
  No per-hour reading was kept,
  so how the fall was spread over the evening,
  and whether it rose at all in any hour,
  is not measured here.
- Deleting the files does not move `df` while a snapshot still holds them.
  A completed round's scratch is cleared to its `keep/` folder,
  and a finished round's worktree is removed,
  and the pool's allocation does not fall by what they held
  (`A deleted file's space is still held` below measures one such folder).
- The numbers do not agree with each other.
  The four hourly snapshots taken between 19:00 and 23:00 that evening record 646.10 GiB written
  (`zfs list -t snapshot -o name,creation,written,used -s creation zpcachyos/ROOT/cos/home`),
  while the pool lost 287.23 GiB.
  The first figure is the dataset's own accounting,
  which counts a cloned block at full size
  (the section on what `written` and `used` count,
  below).
- A folder another program has since deleted is still there,
  byte for byte,
  under `/home/.zfs/snapshot/<snapshot>/`,
  and reading it costs nothing.
- Space comes back when a snapshot is pruned,
  not when the file is deleted.
  Measured in the journal of `sanoid-prune.service`,
  five hourlies of home were pruned inside the window of the fall of 18:49:52 to 23:49:53,
  at 19:15:37,
  20:00:32,
  21:00:02,
  22:00:01 and 23:00:04 on 2026-11-29;
  and at 02:15:00 on 2026-11-30 one more pruning took `autosnap_2026-11-29_06:00:00_hourly`.
  What each pruning gave back is not recorded anywhere
  (`When the space held that night comes free` below).

## What decides the space

### One dataset, snapshotted whole

`/home` is one ZFS dataset,
`zpcachyos/ROOT/cos/home`.
A ZFS snapshot is of a dataset,
and it holds every block the dataset referenced at that moment.
There is no way to leave a folder out of a snapshot of its dataset:
a folder is in the snapshot because it is in the dataset.
Leaving a folder out means giving it a dataset of its own and leaving that dataset out of the snapshot configuration.
The datasets without snapshots are exactly that,
and there are seven of them
(`zfs list -r -o name,used,mounted zpcachyos` beside
`zfs list -t snapshot -H -o name -r <dataset> | wc --lines` for each,
read 2026-11-30T06:47:11-05:00,
both in `zfs-readings-of-2026-11-30.txt` in the evidence folder):
`zpcachyos/ROOT/cos/varcache`,
the unmounted container `zpcachyos/nosnap`,
and its children `zpcachyos/nosnap/cargo-build`,
`zpcachyos/nosnap/cargo-registry`,
`zpcachyos/nosnap/npm`,
`zpcachyos/nosnap/user-cache`
and `zpcachyos/nosnap/libvirt-images`.
Four of the seven are mounted under `/home`
(`cargo-build`,
`cargo-registry`,
`npm` and `user-cache`),
one is a cache at `/var/cache`,
one is at `/var/lib/libvirt/images`,
and one is a container with no mount point at all.
An earlier version of this page said "six datasets,
five of them mounted under `/home`";
it was right about the six it named,
and it left out two of the seven:
`zpcachyos/ROOT/cos/varcache`, which has no snapshots either,
and the unmounted container `zpcachyos/nosnap`.
The owner destroyed `zpcachyos/nosnap/vm-builder-output`
at 2026-11-30T05:24:32-05:00,
which was one of those six,
so the pool holds no dataset mounted under the checkout
(`What changed since this page was written` below).
The builder's dataset held no image from 2026-11-30T02:54:48-05:00 until it was destroyed
(`What changed since this page was written` below).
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

That comment is dated with the file it stands in:
`stat --format=%y /etc/sanoid/sanoid.conf` answers
`2026-11-17 13:43:33.198175795 -0500`,
the day the owner answered which folders get a dataset without snapshots.
The size it gives is not today's:
the scratch place held 30.01 GiB when this revision measured it
(`What `~/temp/agent` holds on 2026-11-30` below),
not the terabyte range the comment was written against,
and that change of scale is what makes the proposal's first question worth asking again
(`doc/planning/where-round-worktrees-and-round-scratch-should-keep-their-bulk-data-so-home-s-hourly-snapshots-do-not-hold-it.md`,
its first question).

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
Measured in the journal of the unit that prunes,
`sanoid-prune.service`,
with the thirteen pruning lines of 2026-11-29T18:00:01 to 2026-11-30T06:00:07
in `prunings-of-home-2026-11-30.txt` in the evidence folder,
read with
`journalctl --no-pager --no-hostname --unit=sanoid-prune.service --since '2026-11-29 18:00' --until '2026-11-30 06:30' --lines 400`:

- `Nov 30 01:00:02 ... INFO: pruning zpcachyos/ROOT/cos/home@autosnap_2026-11-29_05:00:01_hourly ...`,
  25 hours and one second after that snapshot was created at 00:00:01 on 2026-11-29;
- `Nov 30 02:15:00 ... INFO: pruning zpcachyos/ROOT/cos/home@autosnap_2026-11-29_06:00:00_hourly ...`,
  25 hours and 15 minutes after it was created at 01:00:00;
- `Nov 29 19:15:37 ... INFO: pruning zpcachyos/ROOT/cos/home@autosnap_2026-11-28_23:00:00_hourly ...`,
  25 hours, 15 minutes and 37 seconds after it was created at 18:00:00 on 2026-11-28,
  which is the longest lag among the thirteen.

So the lag is 25 hours and one second at the shortest and 25 hours, 15 minutes and 37 seconds at the longest,
over those thirteen readings.

The snapshot names carry UTC while the journal and `zfs list` print local time,
which is why the name `autosnap_2026-11-29_06:00:00_hourly` is the snapshot created at 01:00:00 local.
`journalctl --unit=sanoid.service` shows the snapshots being taken and holds no pruning line,
so it is the wrong unit for these two readings.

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
Sanoid pruned five of home's hourlies inside the window of the fall,
and the guard freed nothing:
the two are different programs with different units
(`Sanoid's configuration` above;
finding 3 of `The gate read of 2026-11-30, finding by finding` below).
The guard does not touch the datasets without snapshots at all,
whose deletions do free space at once.

## What the measurements show

Everything below was measured on 2026-11-30 after 02:10,
on the live pool and inside the snapshots
that already exist.
No snapshot was created or destroyed by any of the three runs,
and nothing on the pool was changed.
Each `du` ran once per tree,
in its own capped scope
(`systemd-run --user --scope --slice=agent-work.slice --expand-environment=no
--property=CPUQuota=200% --property=MemoryMax=2G --property=TasksMax=64 --property=IOWeight=1 du ...`).
The files those commands wrote are in the folder `worktree-adds-copy-a-git-ignored-disk-image-into-the-hourly-snapshotted-home-dataset-evidence/`
beside this page,
and each figure below names the file it comes from.
The second revision re-read the files and recomputed every figure on this page
with `recompute-every-figure-the-pages-state.py`,
which prints the row or the list each one comes from;
its output is `recompute-every-figure-the-pages-state-output.txt`,
and where a figure had been stated wrongly the old form and the rows both come from are given here.

### The home dataset's own content, hour by hour

`du --one-file-system` inside each hourly snapshot of home,
`/home/.zfs/snapshot/<snapshot>/`:

- snapshot created 2026-11-29 20:00:30,
  `/home` held 646.58 GiB:
  `~/Monochromatic` 370.59 GiB,
  of which `~/Monochromatic/.claude/worktrees` 361.35 GiB;
  `~/temp` 28.19 GiB;
  the other folders of the home folder 247.80 GiB
  (`du-whole-home-depth3-at-autosnap_2026-11-30_01:00:30_hourly.tsv` in the evidence folder);
- `~/Monochromatic/.claude/worktrees` alone:
  90.36 GiB at 19:00,
  361.35 GiB at 20:00,
  429.08 GiB at 23:00,
  and 206.57 GiB in the live tree at 02:35:56
  (the `du-worktrees-*.tsv` files,
  whose own file times are 02:27,
  02:30,
  02:34 and 02:35:56);
- `~/temp/agent` alone:
  25.53 GiB at 19:00,
  28.17 GiB at 20:00,
  27.92 GiB at 21:00,
  32.66 GiB at 22:00,
  29.90 GiB at 23:00,
  and 33.90 GiB at 00:00
  (the `scratch-<snapshot>.tsv` files,
  which are the per-folder listings of the five hours of the window;
  the 00:00 figure is the `temp/agent` row of
  `du-whole-home-depth3-at-autosnap_2026-11-30_05:00:07_hourly.tsv`).
  An earlier version of this list gave 39.30 GiB at 01:00 as well;
  no file in the evidence folder holds that reading,
  so it is withdrawn rather than repeated,
  and the second revision did not take a `du` of its own inside a snapshot
  (a read under `/home/.zfs/snapshot` makes the kernel mount that snapshot,
  which this round was told not to do).
  The claim the list supports is about the window,
  and the five hours of the window are the five it now gives.

So the worktrees place is what moved,
and the scratch place is not:
the worktrees grew by 270.99 GiB in the hour from 19:00 to 20:00
(388,001,075,200 bytes less 97,025,334,784),
and round scratch stayed between 25.53 and 32.66 GiB across the window,
and stood at 33.90 GiB at the snapshot taken at 00:00.

The count of entries in that place,
from `ls -A /home/.zfs/snapshot/<snapshot>/user/Monochromatic/.claude/worktrees | wc --lines`,
the count of worktrees carrying a copy of the disk image,
from
`ls -d /home/.zfs/snapshot/<snapshot>/user/Monochromatic/.claude/worktrees/*/package/vm-builder/cli/output/qcow2/disk.qcow2 | wc --lines`,
and the count of distinct image files by inode,
which is the count a difference of two directory counts is not
(finding 4 of `The gate read of 2026-11-30, finding by finding` below):

- 19:00:
  25 entries,
  11 worktree images,
  5 stage folders holding an image,
  16 distinct image files;
- 20:00:
  93 entries,
  42 worktree images,
  22 stage folders with an image,
  64 distinct image files;
- 21:00:
  88 entries,
  56 worktree images,
  17 stage folders with an image,
  71 distinct image files;
- 22:00:
  85 entries,
  53 worktree images,
  17 stage folders with an image,
  68 distinct image files;
- 23:00:
  97 entries,
  59 worktree images,
  15 stage folders with an image,
  72 distinct image files;
- 00:00:
  64 entries,
  42 worktree images,
  7 stage folders with an image,
  47 distinct image files;
- 01:00:
  59 entries,
  37 worktree images,
  7 stage folders with an image,
  42 distinct image files;
- 02:00:
  42 entries,
  35 worktree images,
  2 stage folders with an image,
  35 distinct image files;
- 03:00:
  43 entries,
  33 worktree images,
  2 stage folders with an image,
  33 distinct image files;
- live at 02:38:22:
  41 entries,
  33 worktree images.

Those entry counts and worktree image counts reproduce by direct `stat` of each path
(the gate read's recount script and its output,
copied into the evidence folder).
The distinct-inode column and the stage-folder column are that same recount's,
because the glob in the command above matches only names that do not begin with a dot,
so it never sees the wrapper's own stage folders,
named `.cli-git-worktree-copy-<id>`.

### Each worktree carried a copy of a git-ignored disk image, and each copy is real

Until 2026-11-30T02:54:48-05:00
`~/Monochromatic/package/vm-builder/cli/output` was a mounted dataset in the main checkout
(`zpcachyos/nosnap/vm-builder-output`) holding `qcow2/disk.qcow2`,
3,966,238,720 bytes.
The path is git-ignored:

```console
$ git check-ignore -v package/vm-builder/cli/output/qcow2/disk.qcow2
.gitignore:146:output/	package/vm-builder/cli/output/qcow2/disk.qcow2
```

A worktree has no mount there,
so the wrapper's ignored-state copy wrote the image into the worktree
as an ordinary file of the home dataset.
Measured on the worktrees standing at 02:38:22,
33 of the 38 visible worktree directories carried that file at exactly 3,966,238,720 bytes.
Since the move the checkout's mount holds no image and a worktree made from it receives none
(`What changed since this page was written` below).

The count by file is the one this page states:
the 20:00,
21:00,
22:00 and 23:00 snapshots caught **101 distinct image files by inode**
that the 19:00 snapshot did not hold.
Of those,
**95 were seen at full size** in at least one snapshot and 6 only as a partial file in a stage folder.
By where they stood:
69 in a worktree only,
22 in a stage folder only,
and 10 in a stage folder first and then in a worktree;
79 of the 101 stand in a worktree in some snapshot.
Two images the 19:00 snapshot held were gone by 23:00.

The difference between two directory counts is 48 there (59 at 23:00 less 11 at 19:00),
and 48 is what an earlier version of this page called "48 copies appeared".
That is not a count of copies:
it leaves out worktrees made and removed between two snapshots,
and it leaves out the stage folders.
The count of files that appeared in the same four snapshots is 101,
of which 95 at full size,
and 48 of those were first seen in the 20:00 snapshot.

#### Why a copy is real, measured twice

Two copies from a dataset without snapshots into the home dataset were measured with the pool's own counters,
`zpool get -Hpo value allocated,bcloneused,bclonesaved zpcachyos`:

- the first run deleted one worktree's copy of the image at 02:25:45 on 2026-11-30,
  and `allocated` fell 3,740,114,944 bytes within 25 seconds
  while `bclonesaved` stayed at 3,461,553,848,320 to the byte
  (this page's `The control` section below);
- the gate read of 2026-11-30 made one copy itself,
  from `zpcachyos/nosnap/user-cache` into the home dataset,
  with the wrapper's own sequence of calls,
  and read at `03:37:59`,
  `03:38:31` and `03:38:46`:
  before the copy `allocated` was 2,400,124,026,880,
  after it 2,403,868,180,480 and then 2,404,218,568,704,
  so the copy took 3,744,153,600 bytes of `allocated` in 15 seconds,
  with `bcloneused` at 23,802,175,488 and `bclonesaved` at 3,495,197,544,448 unchanged.
  That read's own file is `gate-read-measurement-of-one-copy-output.txt` in the evidence folder,
  and its three readings are quoted in `gate-read-of-2026-11-30-a-second-pass-read.md` there.

The two measurements are 0.11 percent apart (3,744,153,600 against 3,740,114,944 bytes),
and neither moved `bclonesaved`:
a clone of this file would have raised `bclonesaved` by about 3.97 gigabytes,
which is over 140 times the drift that read measured in it over the same interval.
The two copies cost the pool about 3.74 gigabytes each;
the file's apparent size is 3,966,238,720 bytes,
which is 3.69 GiB and 3.97 GB.

#### Why a copy between these two datasets cannot be a clone

The wrapper asks for a clone first and copies the bytes only when that is refused,
in the fallback at `worktree_copy_stage_file_copying.rs:263-270`:

```rust
    if !clone(&input, &output) {
        std::io::copy(&mut input, &mut output)?;
        return Ok(None);
    }
```

The clone call is `ioctl(FICLONE)`
(`package/git-policy/cli/src/native/subvolume/fs_clone_exchange.rs:54-58`),
and it refuses when the two files are on different mounts:
that is Linux's own rule,
and the gate read measured the refusal as `EXDEV` before its copy started.
That refusal is not where the wrapper stops,
because Rust's `std::io::copy` on Linux asks `copy_file_range(2)` for two files first
(`library/std/src/sys/io/kernel_copy/linux.rs:18` and `:31`,
at the toolchain's commit `2be539647`,
read from the installed source of `rustc 1.102.0-nightly`),
and that call does reach two datasets of one pool.

OpenZFS 2.4.4,
at tag `zfs-2.4.4` (`71a9f95`),
refuses such a clone for one reason only here.
`module/zfs/zfs_vnops.c:1613-1618` requires one pool,
`:1633-1639` refuses an encrypted and an unencrypted dataset,
and `:1642-1649` is the rule that decides this machine:

```text
	/*
	 * Cloning across encrypted datasets is possible only if they
	 * share the same master key.
	 */
	if (inos != outos && inos->os_encrypted &&
	    !dmu_objset_crypto_key_equal(inos, outos)) {
		zfs_exit_two(inzfsvfs, outzfsvfs, FTAG);
		return (SET_ERROR(EXDEV));
	}
```

`dmu_objset_crypto_key_equal` compares the two keys' guids
(`module/zfs/dsl_crypt.c:275-297`,
the comparison at `:296`),
and `module/os/linux/zfs/zpl_file_range.c:103-112` turns that `EXDEV` into a byte copy.
Every dataset here has its own master key,
read 2026-11-30T06:47:11-05:00
(`zfs get -Hpo value keyguid`,
the rows in `zfs-readings-of-2026-11-30.txt` in the evidence folder):
10,106,188,370,578,227,706 for `zpcachyos/ROOT/cos/home`,
16,824,159,053,655,465,352 for `zpcachyos/nosnap/user-cache`,
and 6,214,031,945,240,693,122 for `zpcachyos/nosnap/cargo-build`,
all three encrypted `aes-256-gcm`.
That read covers three datasets;
it answered for `zpcachyos/nosnap/vm-builder-output` until the owner destroyed that dataset
at 2026-11-30T05:24:32-05:00,
and its guid then was 14,827,386,641,139,437,075.
So a copy from any of them into home takes real blocks because their master keys differ,
not because `FICLONE` refuses across datasets.
The word "only", which an earlier version of this page used, is a reading of the source and not a measurement:
no clone between two datasets that share a master key was attempted here,
and the second gate read's own reading of the path past the key check is
`The path past the key check, as the second read read it` below.

The installed `zpool-features(7)` says the same,
and the sentence after the one an earlier version of this page quoted is the one that matters here:

```text
Block cloning allows to create multiple references to a single block.  It is
much faster than copying the data (as the actual data is neither read nor
written) and takes no additional space.  Blocks can be cloned across datasets
under some conditions (like equal recordsize, the same master encryption key,
etc.).  ZFS tries its best to clone across datasets including encrypted ones.
This is limited for various (nontrivial) reasons depending on the OS and/or
ZFS internals.
```

The text above is `man zpool-features` on this machine with its line breaks kept
and its justification collapsed to single spaces;
the last two sentences are the ones an earlier version of this page left out.

The project's own accepted design states the rule this page states,
and an earlier version of this page wrote the wrong reason beside a quotation of that manual:
`doc/planning/cli-git-zfs-worktree-design-proposal.md:2376-2379`,
"`FICLONE` returns `EXDEV` across datasets,
but a successful `copy_file_range` can share blocks across datasets with the same data key.
An encryption root alone is not the same key".

### What the copies cost, and what cannot be computed as a share

Measured,
and stated only as what was measured:

- **95 full copies of the image were caught by the evening's four snapshots**
  and the 19:00 snapshot held none of them;
  six more image files appeared only as partial files in a stage folder.
- **the two copies measured each cost the pool about 3.74 gigabytes** of `allocated`,
  one 3,740,114,944 bytes and the other 3,744,153,600
  (`Why a copy is real, measured twice` above).
  That is a measurement of two copies;
  what it says about the other 93 full-size files is an extension of it and not a measurement of each.
  At 3,740,114,944 bytes apiece,
  95 of them are 330.91 GiB
  (`recompute-every-figure-the-pages-state.py`),
  which is more than the 287.23 GiB the pool lost in the window,
  and that is possible only because the window also freed space.
- **the pool's net fall was 287.23 GiB** between 18:49:52 and 23:49:53 on 2026-11-29,
  from two readings of one program.
- **five hourlies of home were pruned inside that window**,
  at 19:15:37,
  20:00:32,
  21:00:02,
  22:00:01 and 23:00:04
  (`prunings-of-home-2026-11-30.txt` in the evidence folder),
  and what each gave back is in no record
  (`When the space held that night comes free` below).

So the images cannot be stated as a share of the fall.
A gross count of files in a four-hour window over a net change in five hours
that also contains prunings is not a division of the fall into parts.
An earlier version of this page said "48 copies,
177.3 GiB,
61.7 percent of what the pool lost";
a later one said "48 times 3,966,238,720 bytes is 177.30 GiB,
27.4 percent of the 646.10 GiB".
Neither form survives these figures.
48 is the difference of two directory counts
(the paragraph of `Each worktree carried a copy of a git-ignored disk image` above),
not a count of files and not the 95 this page counts;
the later form multiplied that difference by the image's apparent size,
which is not what the pool paid;
and 48 times the smaller measured cost (3,740,114,944 bytes) is 167.20 GiB,
58.2 percent of 287.23,
which is what the same bad division gives with a better multiplier.
The figures that do stand are the 101 files,
the 95 at full size,
the two measured costs of one copy,
the 287.23 GiB net fall,
and the five prunings.

What the window's accounting does support is a comparison of magnitudes inside the dataset,
and each is given as a gross figure with its denominator named beside it, never as a ratio of unlike quantities:

- the hour from 19:00 to 20:00 wrote 281.96 GiB by the snapshot's own accounting,
  of which the worktrees place grew 270.99 GiB,
  96.1 percent;
- in that same hour 31 worktree image copies appeared,
  122.95 GB
  (122,953,400,320 bytes),
  114.51 GiB by apparent size,
  so the rest of that hour's growth is 156.5 GiB,
  and it is not all checkout content.
  Of it,
  86.48 GiB is worktree content besides the image
  (the 51 round-named entries' 200.99 GiB less the 31 images' 114.51 GiB),
  and 70.24 GiB is the wrapper's 17 staging folders that appeared in the same hour.
  An earlier version of this page called all 156.5 GiB "the worktrees' own checkout content",
  which misnamed the staging folders' 70.24 GiB.
  How much of either part was really written cannot be separated here,
  because a clone of a block inside one dataset is counted at full size too.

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
(`zpool get feature@block_cloning zpcachyos`),
and the last two sentences are the ones that decide this page's case:

```text
Block cloning allows to create multiple references to a single block.  It is
much faster than copying the data (as the actual data is neither read nor
written) and takes no additional space.  Blocks can be cloned across datasets
under some conditions (like equal recordsize, the same master encryption key,
etc.).  ZFS tries its best to clone across datasets including encrypted ones.
This is limited for various (nontrivial) reasons depending on the OS and/or
ZFS internals.
```

That text is `man zpool-features` on this machine with its line breaks kept
and its justification collapsed to single spaces.
The two sentences after the one an earlier version of this page quoted are the
ones that say a cross-dataset clone is possible at all.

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
- deleting one of the two files:
  `bclonesaved` -536,870,912,
  `bcloneused` -536,870,912.

The probe's own readings were not written into the evidence folder,
and this revision could not recover which of the two files was deleted first.
An earlier version of this page said the copy was deleted and then that
"deleting the source afterwards freed no space at all",
which contradicts the same run's report that both files' space came back;
that sentence is withdrawn.
What the sampler file does hold is `allocated` falling 2.76 GiB between 02:24:42 and 02:26:42
while `bclonesaved` rose 0.03 GiB,
which is a reflink's deletion releasing no more than the drift
(`dataset-and-pool-samples.tsv` in the evidence folder).
The probe's conclusion stands and its per-file order is not recorded here.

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
  summed over the leaf datasets the sampler read at 02:12:19
  (`dataset-and-pool-samples.tsv` in the evidence folder):
  5,819,470,192,640.
  Summed over all fourteen datasets,
  as an earlier version of this page worded it,
  the same reading gives 18,996,732,518,400,
  because each parent is counted with its children;
  the leaf sum is the one that belongs in this identity;
- 5,819,470,192,640 minus `bclonesaved` 3,455,929,126,912,
  both at 02:12:19,
  is 2,363,541,065,728,
  which is `allocated` 2,367,100,440,576 to within 0.15 percent.

That identity is how a reader tells real growth from accounted growth without `zdb`:
physical growth of the pool is the accounted growth of all datasets minus the growth of `bclonesaved`.
An earlier reading of this run was that `du` does not count a reflink copy;
that was wrong.
The mechanism an earlier version of this page gave for the error
(`st_blocks` reading 1 for the first seconds after `FICLONE`)
is a reading of ZFS's transaction-group behaviour that no measurement here holds,
so this page keeps only what was measured:
that same `du` counts the reflink copy at its full size (`The control` below).
The wrong reading is recorded here so the next investigator does not re-derive it.

The same accounting inflates `written` in the `~/Monochromatic/.claude/worktrees` place.
The wrapper fills a worktree through `package/git-policy/cli/src/native/worktree_copying/`,
whose own module note says it issues "the clone request that copies its bytes when the filesystem can",
and `package/git-policy/cli/src/native/subvolume/fs_kind.rs:209-212` answers that a
`FilesystemKind::Zfs` path may clone.
So the checkout files a worktree receives may be references rather than writes,
which is why the accounted figures below are a ceiling on real space and not a measurement of it.
Whether they are references on this machine was not measured for a standing worktree;
the one file in a worktree whose source is a different dataset is the disk image,
and that one is measured as a real copy (`The control` below).

## Where the 646.10 GiB of 19:00 to 23:00 went, as far as the files show

The four snapshots created at 20:00:30,
21:00:01,
22:00:01 and 23:00:03 record what was written in the hour before each of them,
281.96 GiB,
151.19 GiB,
76.61 GiB and 136.34 GiB,
646.10 GiB together
(the four `creation` values are read, in the rows of
`zfs-readings-of-2026-11-30.txt` in the evidence folder,
as 1796000430, 1796004001, 1796007601 and 1796011203,
which `date --date=@<value> --iso-8601=seconds` prints as the times above;
an earlier version of this page gave the third one as 22:00:00).
Against that:

- `~/Monochromatic/.claude/worktrees`:
  90.36 GiB at 19:00 to 429.08 GiB at 23:00,
  a growth of 338.71 GiB,
  and 270.99 GiB of the peak hour's 281.96 GiB of `written`;
- `~/temp/agent`:
  25.53 GiB to 29.90 GiB,
  a growth of 4.37 GiB;
- the other folders of the home folder:
  247.80 GiB at 20:00 and 254.25 GiB at 00:00;
- the whole home dataset's own content,
  measured by the same `du`:
  646.58 GiB at 20:00 and 576.52 GiB at 00:00,
  so the dataset's content fell 70.06 GiB over those four hours,
  while in the different window of 18:49:52 to 23:49:53 the pool lost 287.23 GiB,
  and over the four hours 19:00 to 23:00 its snapshots recorded 646.10 GiB of writes.
  No whole-home figure exists for 19:00 or for 23:00,
  and the worktrees place itself grew 338.71 GiB between those two hours,
  so this page does not state a window in which the dataset's live content shrank
  while the pool's allocation grew;
  the section on which dataset grew below gives what the sampler measured instead.
- the disk image files:
  101 distinct ones caught by the four snapshots and not held by the 19:00 one,
  95 of them at full size,
  whose space is stated as measured and not as a share
  (`What the copies cost, and what cannot be computed as a share` above).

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
  at 6.20 GiB,
  and `pi-git-policy-cli-the-commit-from-a-pid-namespace-control-runs-in-the-gates-container` at 6.17 GiB;
- the other 17 are the wrapper's own staging folders,
  `.cli-git-worktree-copy-<uuid>`,
  70.24 GiB,
  a mean of 4.13 GiB each;
  they are left behind by a worktree add and removed later,
  and by file they hold images:
  2 to 22 of them per snapshot held one,
  17 of those 37 stood in two or more snapshots,
  and three stood in all seven from 19:00 to 01:00
  (the gate read's recount,
  in the evidence folder);
- 31 of the 51 rounds' worktrees carry the disk image at 20:00,
  which is the 31 new copies the counts above record,
  114.5 GiB by apparent size in that hour.
  Those 31 average 6.10 GiB,
  and it is those,
  not all 51,
  that the 6.1 GiB below is a mean of.

Which rounds wrote into scratch,
and how much,
from the five `scratch-<snapshot>.tsv` files and the consecutive differences between them
(`recompute-every-figure-the-pages-state.py` prints each hour's three largest):

- the largest growth of one folder in one hour of the window is 2.69 GiB,
  in the hour to 20:00:
  `monochromatic-lint-measured-whether-dylint-built-from-upstreams-merged-fix-runs-the-closure-rule-on-the-locks-nightly`,
  and the second largest of that hour is `pi-runs` at 0.23 GiB;
- the hour to 21:00 has 1.16 GiB
  (`troubleshooting-openzfs-relatime-records-a-read-at-most-once-a-day-so-unread-for-a-day-needs-an-access-time-two-days-old`)
  and 0.59 GiB;
- the hour to 22:00 has 2.07 GiB
  (`guest-build-measurement-the-sanoid-coverage-drivers-round-with-its-build-inside-outside-and-on-a-bigger-size`,
  which is the hour its four `container-out-*` folders appear in),
  and then 0.87 and 0.77 GiB;
- the hour to 23:00 has 0.66 GiB,
  then `guest-build-measurement-the-doctor-zfs-route-drivers-round-with-its-build-inside-outside-and-on-a-bigger-size`
  at 0.23 GiB;
- the whole scratch place grew 4.37 GiB over the four hours
  (27,411,723,776 bytes at 19:00 to 32,103,989,248 at 23:00),
  spread over 3,237 to 3,335 folders.
  That is a net change of a place and not a measure of what the change would give back;
  the measure of that is in the proposal's first question,
  where the per-folder reading gives a floor of 9.16 GiB
  and the gross folder-hour growth is 13.53 GiB.
  An earlier version of this page, and the first gate read which repeated it,
  said "one round's scratch grew 2.07 GiB in an hour,
  and no other round passed 0.23 GiB",
  which the hour to 20:00 contradicts at 2.69 GiB;
- the largest standing scratch folders are rounds of earlier days
  (`monochromatic-lint-alpha-16-release-review-2026-11-26` at 4.26 GiB,
  `fence-size-read-beside-source-check-2026-11-21` at 1.64 GiB),
  which changed not at all.

What a round's steps wrote,
in the terms the machine keeps:

- `git worktree add`:
  6.10 GiB of worktree on the 31 of the peak hour's 51 round-named entries that carried the disk image,
  of which 3.69 GiB is the image and the rest the checkout and the ignored state besides it;
  over all 51 the mean was 3.94 GiB,
  so 6.1 GiB is the cost of an add that receives the image,
  not of every add.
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
That sampler was started at 02:12:19 on 2026-11-30 and this page quotes one six-minute window
that holds none of this run's own writes,
and a second one only for its arithmetic,
with that said where it is quoted.
An earlier version of this page said both windows "fall outside this run's own probes",
which the second one does not:
it contains the control's deletion at 02:25:45 (the second gate read's finding 16,
and `The second gate read of 2026-11-30, finding by finding` below).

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
  This window is **not** clean of this run's own work:
  it holds the control's deletion of the image copy at 02:25:45,
  which is why `allocated` fell 2.76 GiB inside it between 02:24:42 and 02:26:42.
  It is quoted here only for its arithmetic,
  and no claim rests on it alone.

Four things follow,
and they are the answer to "which dataset grew":

- at this hour both grew,
  the build dataset by 1.49 to 2.61 GiB and home by 1.93 to 3.29 GiB in six minutes,
  and the identity above closes within 6 percent in both windows,
  which is what says the reading is measuring what it claims;
- home's `used` grew while its `referenced` fell,
  and the two are consistent to the byte:
  in the clean window `used` changed by 1.93 GiB,
  `referenced` by -4.39 GiB and `usedbysnapshots` by 6.33 GiB.
  A deletion moves bytes from `referenced` into `usedbysnapshots` and leaves `used` where it was;
  what grew `used` was new writes,
  and what the hold did was stop `used` falling by the size of the deletion.
  Stated as the counterfactual it is:
  without snapshots home's `used` would have fallen about 4.39 GiB in that window,
  instead of growing 1.93 GiB;
- clone references are part,
  not half,
  of what the two datasets account for:
  `bclonesaved` grew 1.49 and 1.85 GiB against 3.23 and 2.95 GiB of pool allocation growth,
  which is 46 and 63 percent,
  and against the two datasets' own 4.54 and 4.78 GiB it is 33 and 39 percent.
  An earlier version of this page said "about half",
  which fits neither pair;
- the window's `usedbysnapshots` growth is larger than the fall `referenced` records,
  which is what a hold looks like in the counters:
  bytes deleted inside the window are still referenced by a snapshot.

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
  at 18:49:52 and 23:49:53,
  and they are in no measurement file of this run:
  they were given to the round in its own brief,
  by the coordinating session that read them.
  No other reading bounds the fall.
- What the five prunings inside the loss window gave back:
  a destroyed snapshot keeps no record,
  so the amount is not recoverable
  (`When the space held that night comes free` below).

### The two gross figures this page can set beside the window's accounting

Of the 646.10 GiB the four snapshots recorded,
this page can set two parts beside it,
each by the `du` of both ends of the window,
and each is a gross figure with the denominator named,
not a share of the pool's growth:

- the worktrees place's growth,
  338.71 GiB
  (460,716,622,848 bytes at 23:00 less 97,025,334,784 at 19:00),
  which is 52.4 percent of the 646.10 GiB;
- `~/temp/agent`'s growth,
  4.37 GiB
  (32,103,989,248 less 27,411,723,776),
  which is 0.68 percent of the 646.10 GiB.

Those two ratios are ratios of two gross sums of the same accounting over the same window,
and even so they overstate or understate what a reader may want from them:
a file rewritten in three hours counts in three snapshots' `written` and once in `du`,
so `du` growth over a window is not the `written` sum of the same window.
They are given because they compare like with like,
and no reader should take either as a part of the pool's growth.

This page states no part of the 646.10 GiB as image copies.
An earlier version did,
by multiplying 48, the difference of two directory counts,
by the image's apparent size:
"177.30 GiB, 27.4 percent of the 646.10 GiB".
That is withdrawn here for three reasons,
any one of which is enough:
48 is a difference of counts per `du` of one place at two instants and not a count of files made;
apparent size is not what the pool paid, since the two measured copies cost 3.74 gigabytes each;
and the paragraph it stood in contradicted the count of files in
`Each worktree carried a copy of a git-ignored disk image` above.
The counts that stand are 101 files, 95 of them at full size,
and the gross they imply at the smaller measured cost is 330.91 GiB,
which is larger than the whole net fall and therefore cannot be part of it
(`What the copies cost, and what cannot be computed as a share` above).

The rest of the 646.10 GiB is home's remaining folders,
which this page measures only as one total per hour,
and two things no record separates:
the clone-shared fraction of everything above,
and rewrites of bytes already counted once.
So each figure above is of the dataset's own accounting,
not of the pool's real growth.

Of the 287.23 GiB the pool lost,
this page cannot state any part as image copies:
that would divide a gross count of files over four hours by a net change over five
that contains five prunings of unrecorded size.
What it states is the measured gross:
95 full image files caught by the evening's snapshots,
the two copies measured at 3,740,114,944 and 3,744,153,600 bytes of `allocated` each,
which at the smaller of the two is 330.91 GiB for 95,
against a net fall of 287.23 GiB,
which is possible only because the window also freed space.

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
journalctl --no-pager --unit=sanoid-prune.service | grep 'pruning zpcachyos/ROOT/cos/home@'
systemctl list-timers --all sanoid.timer
```

`sanoid.service` takes the snapshots and `sanoid-prune.service` prunes them;
the pruning lines are in the second only.

Find the copies,
without walking a large tree,
where the worktrees are:

```sh
ls -d /home/user/Monochromatic/.claude/worktrees/*/package/vm-builder/cli/output/qcow2/disk.qcow2 \
  | wc --lines
```

That command counts what stands now,
not what the night held:
since 2026-11-30T02:54:48-05:00 new worktrees receive no image,
so the number falls as rounds remove the older worktrees
(`What changed since this page was written` below).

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
Those two readings are the first round's report's text and not a capture:
the raw output was never written into an evidence folder
(finding 15 of `The gate read of 2026-11-30, finding by finding` below),
which is why the sampler's own reading below is quoted beside them.

The sampler's own reading of the same two minutes shows the same deletion
(`dataset-and-pool-samples.tsv` in the evidence folder):
`allocated` fell 2.76 GiB between 02:24:42 and 02:26:42
while `bclonesaved` rose 0.03 GiB.
It is a second instrument watching the same `rm`,
and an earlier version of this page called that window free of this run's `rm`,
which it is not:
the window holds 02:25:45.
The two probe files that were written and deleted in the same minutes are what that fall is made of;
which of the two was deleted first was not written down.

## When the space held that night comes free

From the snapshots' own times (`zfs list -t snapshot -o name,creation`)
and the measured lag of 25 hours and one second to 25 hours, 15 minutes and 37 seconds
between a snapshot's creation and its pruning
(`Sanoid's configuration` above):

- data written 19:00 to 20:00 on 2026-11-29,
  held by the snapshot created 20:00:30,
  is freed between 21:00:31 and 21:16:07 on 2026-11-30;
- data written 20:00 to 21:00,
  held by the snapshot created 21:00:01,
  between 22:00:02 and 22:15:38 on 2026-11-30;
- data written 21:00 to 22:00,
  held by the snapshot created 22:00:01,
  between 23:00:02 and 23:15:38 on 2026-11-30;
- data written 22:00 to 23:00,
  held by the snapshot created 23:00:03,
  between 00:00:04 and 00:15:40 on 2026-12-01;
- data written 23:00 to 00:00,
  held by the snapshot created 00:00:07 on 2026-11-30,
  between 01:00:08 and 01:15:44 on 2026-12-01.

An earlier version of this page gave each of those an hour too early;
the lag is added to the creation time and not to the hour's end,
which is what made it a mistake.
None of those times had been observed when this revision was written:
the last reading of this page's own is at 2026-11-30T06:49:43-05:00
(`prunings-of-home-2026-11-30.txt` in the evidence folder),
before the first of them.
The next one,
21:00:31 to 21:16:07 on 2026-11-30,
can be read then,
from `journalctl --no-pager --unit=sanoid-prune.service` and from `zpool get allocated` either side of it.

What a snapshot's `used` is, and is not,
is decided by `zfsprops(7)` at the installed version:

```text
			   The	used  space  of a snapshot (see the “Snapshots”
			   section of zfsconcepts(7)) is space that  is	 refer‐
			   enced  exclusively  by this snapshot.  If this snap‐
			   shot is destroyed, the amount of used space will  be
			   freed.   Space  that is shared by multiple snapshots
			   isn't accounted for in this metric.	When a snapshot
			   is destroyed, space that was previously shared  with
			   this	 snapshot  can become unique to snapshots adja‐
			   cent to it, thus changing the used  space  of  those
			   snapshots.
```

So the four snapshots' `used` values,
76.07 GiB,
29.00 GiB,
30.72 GiB and 107.95 GiB,
243.73 GiB together,
read 2026-11-30T06:47:11-05:00
(`zfs list -t snapshot -Hp -o name,creation,written,used -s creation zpcachyos/ROOT/cos/home`,
in `zfs-readings-of-2026-11-30.txt` in the evidence folder),
are each the space that snapshot alone references,
and destroying it frees that much.
Their sum is therefore a floor on what the four hold
and not the amount the window's prunings freed:
space two neighbouring snapshots share is in neither one's `used`,
and joins the surviving one when the other is destroyed.
An earlier version of this page said the opposite of the manual's first sentence,
that a snapshot's `used` "counts a block shared with another snapshot or with a live file at full size,
so destroying the snapshot frees less than the column says";
that is withdrawn.
A block-clone reference could still make `used` overstate what a pruning frees,
and whether it does here needs a reading either side of a pruning,
which is the measurement this page names as the next one.

What a pruning freed is therefore not stated here,
and cannot be:
a destroyed snapshot keeps no record of its `used` at the moment of destruction,
and `zpool history` is refused to this account.
Home's `usedbysnapshots` is the one figure for what all of its snapshots hold together,
and it was 843,965,632,512 bytes at 02:12:19 on 2026-11-30
(`dataset-and-pool-samples.tsv` in the evidence folder)
and 1,074,087,153,664 bytes at 06:47:11
(`zfs-readings-of-2026-11-30.txt`).
Neither is a part of the 287.23 GiB the pool lost:
they hold twenty-five snapshots and the fall is five hours.
An earlier version of this page said no figure for the hold existed anywhere,
which was too strong;
what is true is that no figure divides the fall.

At 02:15:00 on 2026-11-30 sanoid pruned `autosnap_2026-11-29_06:00:00_hourly`,
the snapshot created at 01:00:00 on 2026-11-29,
25 hours and 15 minutes after its creation;
that is not one of the five inside the evening's window,
and an earlier version of this page called it the first of them.

Sooner than its pruning time,
only the guard can free what a snapshot holds,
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
  1,524.10 GiB and 1,236.87 GiB came from one program that prints `statfs` availability,
  so they are the same quantity at two times and subtracting them is sound.
  A `zpool get free` reading is a different quantity from a `df` reading:
  measured at 2026-11-30T04:09:06-05:00,
  `df` reported 1,293,484,425,216 bytes available on `/home`
  and `zfs get available` 1,293,484,449,792,
  which agree to within 24,576 bytes,
  while `zpool get free` reported 1,422,890,450,944,
  larger by 129,406,001,152 bytes.
  ZFS withholds a slop of one thirty-second of the pool
  (`spa_slop_shift` = 5,
  read from `/sys/module/zfs/parameters/spa_slop_shift`;
  `spa_get_slop_space` in `module/zfs/spa_misc.c:1959-1997` of zfs-2.4.4 computes it),
  which is 119,722,213,376 bytes of this pool,
  and it accounts for most of that gap and not all of it.
  So a `df` reading and a `zpool` reading of the same minute differ,
  and mixing them invents a rise or a fall that did not happen.
- Moving the data after the fact.
  Copying the worktrees elsewhere and deleting them here frees nothing while the snapshots live.

## Upstream

Nothing here is a defect of OpenZFS or of sanoid:
both do what they document,
and every number above follows from those documents.

## What changed since this page was written

The first version of this page was written from measurements taken between 02:10 and 02:49
on 2026-11-30 and merged at `b0dcc80a57`,
whose `git log --format=%cI` is 2026-11-30T03:04:20-05:00.
Three things changed on the machine after it was written,
and this section states them so that no sentence above reads as a description of a machine that no longer exists.

### The disk image moved out of the checkout at 02:54:48

`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`
lines 2122 to 2195,
section "The old VM image is moved out of the checkout into the builder's cache folder:
the session's pick,
veto open",
records it:
the image and the two small files beside it were copied to `~/.cache/monochromatic-dev/vm-builder/output/` at 02:53:16,
compared byte for byte,
and the originals were removed at 02:54:48 (lines 2166 to 2170).
That record says at line 2127,
"The owner did not decide this":
it rests on the owner's standing instruction that the session make non-destructive choices itself,
with the veto open.
The dataset `zpcachyos/nosnap/vm-builder-output` and its mount point stay,
"empty but for the folder `qcow2`" (lines 2171 to 2172).
The owner destroyed that dataset at 2026-11-30T05:24:32-05:00,
and `package/vm-builder/cli/output` is an ordinary Git-ignored folder of the checkout since then
(`What changed since this page was written` below).

Read at 2026-11-30T04:02:43-05:00:

- `zfs list -o name,mountpoint,used -r zpcachyos` gives that dataset 200K at the checkout's `package/vm-builder/cli/output`,
  and `ls -la` of the folder shows one empty `qcow2/`;
- the image is at `~/.cache/monochromatic-dev/vm-builder/output/qcow2/disk.qcow2`,
  3,966,238,720 bytes,
  modified 2026-03-31 13:35:09,
  on `zpcachyos/nosnap/user-cache`.

A worktree made from the checkout after 02:54:48 therefore receives no copy of the image,
because the mount it would be copied from holds nothing.
Measured with one `find` under `.claude/worktrees`,
limited to that path
(`find /home/user/Monochromatic/.claude/worktrees -maxdepth 7 -path '*/package/vm-builder/cli/output/qcow2/disk.qcow2'`),
and with each worktree directory's birth time (`stat --format=%w`),
at 2026-11-30T04:08:15-05:00,
with the `find` eight seconds later:

- 31 worktree directories stand,
  and 3 stage folders;
- 6 worktrees were born after 2026-11-30T02:54:48-05:00
  (02:57:22,
  02:57:42,
  04:01:38,
  04:04:48,
  04:05:10 and 04:05:28),
  and **none of them carries a copy of the image**;
- of the 25 older ones,
  22 carry it at 3,966,238,720 bytes each,
  and 3 never received it because their ignored-state copy did not finish
  (the wrapper says so on every command in this repository:
  the copy "ended before it finished" for those three worktrees);
- `find` returned 22 copies of the image under the worktrees,
  all of 3,966,238,720 bytes.

The count rises and falls as rounds start and are removed,
so it is given with the moment it was read.
The night's figures above are the snapshots',
and the move does not change them.

### The dataset was destroyed at 05:24:32, once the image was out

The owner's answer of 2026-11-30 chose "Destroy it",
`sudo zfs destroy zpcachyos/nosnap/vm-builder-output`,
after checking it still holds no image,
and a round then takes the dataset out of the wrapper's list of datasets left out of snapshots.
That answer is the decision record,
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Four answers of 2026-11-30 at about 05:22",
its subsection on `zpcachyos/nosnap/vm-builder-output`.
Before the destroy the record reads:
no regular file inside,
one empty folder (`qcow2`),
no snapshot,
no child,
no clone,
204,800 bytes used,
no process with a file open under it,
no unit file,
and no line of `/etc/fstab` or `/etc/sanoid/sanoid.conf` naming it.
`zfs destroy` answered 0 at 05:24:32,
`zfs list` says the dataset does not exist,
no mount stands at the folder,
and `package/vm-builder/cli/output` is an empty folder on the home dataset.

Read on this machine at 2026-11-30T05:47:54-05:00,
`zfs list -r -o name,mountpoint,mounted zpcachyos/nosnap` lists the container
and five children,
which are `cargo-build`,
`cargo-registry`,
`libvirt-images`,
`npm` and `user-cache`.
The sibling dataset the same answer keeps,
`zpcachyos/nosnap/libvirt-images`,
is unchanged.

The way back is in that record:
`sudo zfs create -o mountpoint=<the main checkout>/package/vm-builder/cli/output zpcachyos/nosnap/vm-builder-output`,
with `canmount` at its default,
a local `mountpoint`,
and `aes-256-gcm` inherited from `zpcachyos/nosnap`.

Two places held that name until this round removed it,
`package/git-policy/cli/src/native/health/sanoid_coverage/decided_coverage.rs`,
and the runbook,
`doc/runbook/zfs-sanoid-coverage-and-the-space-guard.md`.
`doctor` reads that list,
and its comparison reports a decided exclusion the measured tree does not hold
as an `exclusion-dataset` finding,
so the list would have reported a drift no INI line or property could end.

### A round mended the wrapper's copy, and its work is on `main`

The same decision record says at lines 2191 to 2194 that the wrapper "still copies whatever large ignored file or mounted file system a checkout holds",
and that the round `git-policy-cli-an-ignored-state-copy-that-cannot-finish-stops-costing-and-never-takes-what-another-file-system-holds`,
started at 02:55,
mends that.
That round's branch was merged into `origin/main` at `059db1f982`,
whose `git log --format=%cI` is 2026-11-30T04:21:27-05:00
(the tip read at 04:05:40 was `a292431790`).
Its new module says what it does:
a copy "stays on the checkout's own file system",
so "a mount point inside a checkout is left out whole and said in one line"
(`package/git-policy/cli/src/native/worktree_copying/worktree_copy_other_file_systems.rs`,
its module note).
It reads each entry's device number with a `stat`,
so the wrapper runs no `findmnt` to learn a mount point.

The wrapper installed on this machine reports `0.6.1-alpha.57`
(`monochromatic-git-policy-cli --version`)
and prints that round's line about an ignored-state copy that ended before it finished,
so its copy code is at least that round's;
whether the binary that shadows `git` here also refuses a file system other than the checkout's was not established,
and nothing on this page rests on it.
The measured fact stands without the wrapper:
worktrees made after 02:54:48 carry no image because the mount they would be copied from holds nothing.

What remains for the owner is in the proposal beside this record.

### Three stage folders still stand

At 2026-11-30T04:08:15-05:00 three folders named `.cli-git-worktree-copy-<id>` stand under `.claude/worktrees`,
born 2026-11-29 at 20:02:08,
20:18:23 and 20:18:23,
and two of them hold the whole image at 3,966,238,720 bytes each.
The owner's answer of 2026-11-29 is that a later stage folder whose maker is gone is deleted whole
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "A later stage folder whose maker is gone is deleted whole"),
and the same record's section on the fourteen leftover folders says the round on the ignored-state copy takes up the three that stand.
So these are a known cause with a decided remedy,
merged on `main` and not yet established in the wrapper installed here,
and not an open question.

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
- What the five prunings inside the evening's window gave back,
  and what the pruning at 21:00:30 on 2026-11-30 will give back;
  the first cannot be recovered and the second had not happened when this page was revised.
- Whether the wrapper round on `origin` lands,
  and what its copy costs after it does.
- Whether a standing worktree's checkout files are references or copies:
  the wrapper asks for a clone and `fs_kind.rs:209-212` allows one for ZFS,
  but no standing worktree's blocks were counted here.

## Why this page exists, and the earlier reasons it withdrew

This page is a record of what was measured,
not a proposal.
An earlier version stated four things that its own figures did not carry,
and this revision withdraws them so that a reader who met them elsewhere knows:

- "48 copies appeared",
  "177.3 GiB",
  "61.7 percent of what the pool lost":
  48 was a difference of two directory counts and 61.7 percent divided a gross count by a net fall
  that contains five unrecorded prunings
  (`What the copies cost, and what cannot be computed as a share` above);
- "`FICLONE` refuses across datasets" as the reason a copy is real:
  the reason is that the two datasets have different master keys
  (`Why a copy between these two datasets cannot be a clone` above);
- "nothing could free a block that a snapshot held" between 19:00 and 23:00:
  sanoid pruned five hourlies inside that window (`The symptom, as a person meets it` above);
- the "comes free" times,
  each an hour early,
  and "deleting the source afterwards freed no space at all"
  (`When the space held that night comes free` and the section on what `written` and `used` count,
  above).


## The gate read of 2026-11-30, finding by finding

A read of this page and the proposal beside it was made on 2026-11-30 by a reviewer on Claude Sonnet.
It labels itself a second-pass read,
unapproved and not final,
and holds sixteen findings.
It lies in the evidence folder beside this page as `gate-read-of-2026-11-30-a-second-pass-read.md`,
copied there unchanged.
This section answers every finding in the read's own order:
its number,
its claim in one sentence of this page's words,
whether it held,
the lines that decided,
and what changed where.
Where nothing changed,
the reason is given.

### Finding 1: the image was moved at 02:54:48 and neither page said so, so its first question was answered by events

Held.
The lines that decide:
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
lines 2166 to 2172,
where the copy is made at 02:53:16 and the removal is at 02:54:48,
and where it says "The dataset and its mount point stay,
empty but for the folder `qcow2`";
line 2127,
where "The owner did not decide this";
against this page's old lines 204 to 239 and 587 to 633,
which described the mount as holding the image in the present tense.
Read at 04:02:43 the dataset is 200K and the folder holds one empty `qcow2/`,
and the image stands in `~/.cache/monochromatic-dev/vm-builder/output/qcow2/`.
Measured at 04:08:23:
6 worktrees born after 02:54:48 and none carrying the image,
22 of the 25 older ones carrying it.
Changed:
this page's title,
its section on the datasets without snapshots,
its section on the image copies,
its commands for counting copies,
and a new section "What changed since this page was written",
which gives the move and its readings.
The proposal's opening,
Option 1,
Option 6 and its question list were changed with it,
and the question this finding says events answered is no longer asked there.

### Finding 2: the third question bundled two decisions, and the build order was the plan's

Held.
The lines that decide:
the design was accepted on 2026-11-19
(`doc/decision/cli-git-zfs-worktree-design.md` lines 5 and 27 to 30),
its implementation plan was accepted the same day with an order of steps
(`doc/planning/cli-git-zfs-worktree-implementation-plan.md` lines 1 to 3),
and the owner answered on 2026-11-26 that the agent applies the host setup,
`sanoid.conf` included,
"You apply,
logged (Recommended)" (`doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md` lines 21 to 28).
The wrapper's decided coverage lists nine datasets
(`package/git-policy/cli/src/native/health/sanoid_coverage/decided_coverage.rs` lines 126 to 139),
so leaving the worktrees container out would add a tenth,
and `doc/runbook/zfs-sanoid-coverage-and-the-space-guard.md`,
"What this page does not cover",
says the policy for clone snapshots is measured in plan step 22.
The live `/etc/sanoid/sanoid.conf` has no `recursive = yes`,
which confirms that the design's recursion is the design and not this machine.
Changed:
the proposal's Option 2 and its question list.
The order is no longer asked;
the snapshot choice stands alone,
names the accepted design and the tenth exclusion,
and says plan step 22 measures it.

### Finding 3: the first reading survived in the proposal's opening and in this page's title and symptoms

Held.
The lines that decide:
this page's old line 1 ("deleting them frees nothing for a day"),
old lines 19 to 22 ("climbs back the next evening"),
and old lines 125 to 127 ("nothing could free a block that a snapshot held" between 19:00 and 23:00);
against `journalctl --no-pager --unit=sanoid-prune.service --since '2026-11-29 12:00'`,
which holds prunings of home's hourlies at 19:15:37,
20:00:32,
21:00:02,
22:00:01 and 23:00:04 on 2026-11-29,
five inside the loss window of 18:49:52 to 23:49:53.
No per-hour free-space reading was kept,
so no climb is stated.
Changed:
this page's title and its symptom list,
which now give the five prunings and say the climb and the spread of the fall are not measured;
and the proposal's opening,
which gives three things separately:
the image files,
the hold,
and the unattributed remainder.
It says there that the share of the fall that was hold is not measured anywhere on this machine.

### Finding 4: "48 copies, 177.3 GiB, 61.7 percent of what the pool lost" does not hold

Held,
in all three of its parts.
The lines that decide:
the gate read's recount of the image files in each snapshot
(`gate-read-recount-of-the-image-copies-output.txt` in the evidence folder),
which reproduces this page's per-snapshot worktree counts (11,
42,
56,
53,
59,
42,
37,
35, 33) and adds the count by inode:
101 distinct image files in the 20:00 to 23:00 snapshots that the 19:00 one does not hold,
95 of them at full size,
6 only partial,
22 only in a stage folder;
against this page's old lines 226 to 261,
which called the difference of two directory counts 48 copies and multiplied by apparent size.
Two measured copies put the pool's cost of one copy at 3,740,114,944 and 3,744,153,600 bytes,
so 48 times the smaller is 167.20 GiB and 58.2 percent,
and 95 times it is about 330.9 GiB,
which is more than the whole net fall and therefore cannot be a share of it.
Changed:
this page's sections "Each worktree carried a copy of a git-ignored disk image,
and each copy is real",
"What the copies cost,
and what cannot be computed as a share",
"Where the 646.10 GiB of 19:00 to 23:00 went",
"By round" and "The share of the window's accounting this page can state";
and every "61.7 percent" and "177.3 GiB of the fall" in both pages.
The two arithmetic slips this part lists were corrected with it:
107.93 GiB became the measured gross rather than a remainder,
and 25 times the image's apparent size is 92.35 GiB.

### Finding 5: the stated reason the copies are real was wrong, and the measurement behind the claim was cited only in passing

Held.
The lines that decide:
OpenZFS 2.4.4 at tag `zfs-2.4.4` (`71a9f95`),
`module/zfs/zfs_vnops.c:1613-1618` (one pool is required,
and differing pools are the only `EXDEV` there),
`:1633-1639` (mixed encryption refused) and `:1642-1649` (differing master keys refused),
with `dmu_objset_crypto_key_equal` comparing the keys' guids at `module/zfs/dsl_crypt.c:296`,
and `zfs get -Hpo value keyguid` reading four different guids on this machine;
against this page's old lines 222 to 224 and the proposal's old lines 27 to 28.
The wrapper's own fallback to a byte copy is
`package/git-policy/cli/src/native/worktree_copying/worktree_copy_stage_file_copying.rs:263-270`.
Changed:
this page's new subsections "Why a copy is real,
measured twice" and "Why a copy between these two datasets cannot be a clone",
which give the control,
the gate read's own copy with its readings and its file,
the master-key reason with the source lines,
the full `zpool-features(7)` sentence including the two an earlier version left out,
and the project's own statement of the rule at `doc/planning/cli-git-zfs-worktree-design-proposal.md:2376-2379`.
The claim "`FICLONE` refuses across datasets" as a cause is gone from both pages.
The gate read's own file and the two scripts whose numbers this page now quotes are in the evidence folder.

### Finding 6: the times at which held space comes free were an hour early, and the amounts were not what comes free

Held.
The lines that decide:
`journalctl --no-pager --unit=sanoid-prune.service` gives
`autosnap_2026-11-29_05:00:01_hourly` pruned at 01:00:02 on 2026-11-30,
25 hours and one second after its creation,
and `autosnap_2026-11-29_06:00:00_hourly` pruned at 02:15:00,
25 hours and 15 minutes after its creation;
adding that lag to this page's old creation times gives 21:00:30 to 21:15:30 for the 20:00:30 snapshot,
not 20:15 to 20:30.
The snapshot named at old lines 717 to 718 as "the first of those prunings" was created at 01:00:00 on 2026-11-29 and pruned 25 hours later,
so it is not one of the five.
The four `used` values are 76.07,
29.00,
30.72 and 107.95 GiB,
read at 04:02:43,
and neither bounds what a pruning frees,
because `used` counts a shared block at full size
and because it leaves out what the snapshot shares with older snapshots that are pruned first.
Changed:
this page's section "When the space held that night comes free".
It now adds the lag to the creation time,
names the 02:15 pruning as a separate one,
says the `used` column is neither a ceiling nor a floor,
says none of the times was observed,
and names the next one that can be read (21:00:30 to 21:15:30 on 2026-11-30).
The proposal's Option 7 no longer claims a part of the 646.10 GiB would have come back.

### Finding 7: the "which dataset grew" windows and the "that is what a hold looks like" check did not show what they were said to show

Held.
The lines that decide:
the sampler (`dataset-and-pool-samples.tsv`),
whose rows from 02:24:42 to 02:26:42 hold `allocated` falling 2.76 GiB and home's `referenced` falling 9.75 GiB,
because this run's own control deleted the image copy at 02:25:45 inside the window the page called free of its own probes.
The arithmetic of the two windows reproduces exactly (2.95 and 3.23 GiB of `allocated`,
1.85 and 1.49 of `bclonesaved`,
3.29 and 1.93 of home's `used`,
-3.02 and -4.39 of `referenced`,
6.31 and 6.33 of `usedbysnapshots`,
1.49 and 2.61 of `cargo-build`'s `used`),
and three of the conclusions drawn from it do not:
"three times" is 2.09 and 1.44,
"about half" is 46 and 63 percent of pool growth and 33 and 39 percent of the two datasets' growth,
and "nearly all of home's growth is the hold" reverses what a deletion does to the counters.
Changed:
this page's section "Which dataset grew".
It now marks the first window as holding the run's own control,
states the counterfactual
(without snapshots home's `used` would have fallen about 4.39 GiB instead of growing 1.93 GiB),
gives the clone share against both stated denominators,
and drops "three times" and "about half".
The sentence mixing three windows in "Where the 646.10 GiB of 19:00 to 23:00 went" was replaced by what each window covers.

### Finding 8: the ranking was not by what each option delivers, and several options were not carried to a disqualifying problem

Held.
The lines that decide:
the proposal's own criterion ("Ranked by what each delivers for this workload") against its reasons,
which were effort ("for one rule"),
risk ("risks nothing",
"spends a `keep/` folder's rollback") and evidence ("measurable from this machine's records"),
and Option 5's own text,
which says it saves nothing measurable and cannot be ranked on evidence,
ranked fifth of seven anyway.
Option 6's disqualifying problem (two rounds writing one folder) is removed by a read-only mount,
which the option never considered.
Changed:
the proposal's ranking,
which is now by one stated quantity per option,
the space of the window's accounting that the option removes,
and whether that figure is measured.
It gives the pairs it cannot order plainly,
carries Options 5 and 6 to their disqualifying problems or drops them,
and adds the stage folders as a cause with the owner's decision on them.

### Finding 9: Option 2's figures, its description of the design and its saving did not hold

Held.
The lines that decide:
`du-worktrees-live.tsv`,
written at 02:35:56,
which holds 42 entries of which 34 worktrees and 1 stage folder exceed 3 GiB,
so "34" mixes two bases and is not a count of image copies (this page's own live count at 02:38:22 was 33);
and `doc/planning/cli-git-zfs-worktree-design-proposal.md:2318`
(rung 1 is a snapshot clone,
which shares blocks without copying) against the option's "a worktree add then copies files" as the result.
The 23:00 example also ignores the 15 stage folders with images in that snapshot,
and 23:49 is the end of the fall being discussed,
so removals that ran to 02:35 return no part of it.
Changed:
the proposal's Option 2,
which now states its saving as a ceiling with its derivation on both ends over the window of the fall,
describes an add as the design's rung 1 describes it,
and separates what is design from what is on this machine.

### Finding 10: the second question could not be answered from the question alone, and Option 3's premise was not the owner's record

Held.
The lines that decide:
no record in `doc/decision/` says scratch is not cache
(`rg -n -i 'scratch is not|not a cache|scratch.*\bcache\b' doc/decision/` finds only an unrelated `ci-caching.md` line),
while the repository's own rules say scratch expires a day after its last change and its lasting reports are written into the repository
(`AGENTS.md` rules `SXD` and `RBT`);
and the page's "9.25 GiB live at 02:35" is in no measurement file,
against the measured largest standing scratch folder of 4.26 GiB and one hour's largest growth of 2.07 GiB.
Changed:
the proposal's Option 3 and its scratch question,
which now state the benefit measured (4.37 GiB over four hours,
0.68 percent,
and one round's 2.07 GiB in an hour),
cite the repository's expiry rule instead of an owner's record that does not exist,
and drop the 9.25 GiB figure.

### Finding 11: statements that gave a cause, an amount of real space or a time with no measurement or cited source

Held,
on every item this section checked,
with these decisions:
the `FICLONE` cause (finding 5),
the "61.7 percent" family (finding 4),
the "measured floor and ceiling" sentence at old line 261
(468.8 GiB is the accounting without the image,
and the two figures bound different quantities),
the hold sentences (findings 3 and 7),
the "comes free" times (finding 6),
"deleting the source afterwards freed no space at all" (the order it gives contradicts the run's own report,
so it is withdrawn),
the repeated clause at old lines 684 to 686,
and the two outside links in the proposal.
One item did not hold as the read stated it:
the `st_blocks` mechanism an earlier version gave for its wrong "`du` does not count a reflink" reading is a reading of ZFS's behaviour and not a measurement,
so the page now says that instead of asserting it;
the read's finding that the mechanism was unsupported is right,
and its implication that the warning itself should go is not.
Changed:
each sentence was either given its measurement or dropped,
in this page's sections on the copies' cost,
on what `written` and `used` count,
on which dataset grew,
and on when space comes free,
and in the proposal's Option 1 (whose mechanism is now the device number of the entry's file system,
not `findmnt`) and its section on other projects.
`rg -l findmnt package/git-policy/cli/src/native` finds it in test code and a merge corpus only,
and the new module the wrapper round adds reads a `stat` device number instead.
The Fedora thread the read could not load was loaded here and does name `/var/cache`,
`/var/lib/containers` and `/var/lib/libvirt`
as sets to leave out of snapshots;
the `unix.stackexchange.com/questions/533040` link resolves to a question about `resolv.conf`
and was wrong,
so it is gone.

### Finding 12: the left-behind stage folders were treated as incidental, and they are a second source of real image copies

Held.
The lines that decide:
the gate read's recount finds 2 to 22 stage folders holding an image in each of the nine snapshots,
17 of 37 standing in two or more snapshots and three in all seven from 19:00 to 01:00,
and 22 of the 101 new image files stood only in a stage folder;
against this page's old line 419,
which called them "left behind by a worktree add and removed later".
The owner's answer of 2026-11-29 is that a later stage folder whose maker is gone is deleted whole
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "A later stage folder whose maker is gone is deleted whole").
Changed:
this page's "By round" and "What changed since this page was written",
which count them by file,
and the proposal,
which now names them as a cause with that decision and with what the wrapper round covers.
Read at 04:08:23,
two of the three folders that still stand hold the whole image.

### Finding 13: the commands that show the prunings named the wrong unit

Held.
The lines that decide:
`journalctl --no-pager --unit=sanoid.service --since '2026-11-30 00:59:50' --until '2026-11-30 01:01:00'` shows a snapshot being taken and no pruning line,
while `--unit=sanoid-prune.service` gives every `pruning zpcachyos/ROOT/cos/home@` line quoted on this page.
Changed:
this page's section on sanoid's configuration and its "How to see it again",
both of which now name `sanoid-prune.service`.

### Finding 14: arithmetic and wording that did not reproduce or contradicted each other

Held,
on every item.
The lines that decide:
`names-2000.tsv`,
whose third largest round-named entry is
`pi-git-policy-cli-the-commit-from-a-pid-namespace-control-runs-in-the-gates-container` at 6,620,753,408 bytes (6.17 GiB);
the same file,
over which the 31 entries that carry the image average 6.10 GiB and all 51 average 3.94 GiB;
`3,966,238,720` bytes,
which is 3.69 GiB and 3.97 GB and not "3.69 GB";
`du-worktrees-live.tsv`,
whose own file time is 02:35:56 and not 02:41;
`dataset-and-pool-samples.tsv` at 02:12:19,
whose leaf sum of `used` is 5,819,470,192,640 and whose sum over all fourteen datasets is 18,996,732,518,400;
and `zfs list -o name,mountpoint,used -r zpcachyos`,
which lists six datasets without snapshots and not five.
Changed:
this page's status block (the measurement window is 02:10 to 02:49,
not to 03:10),
its list of datasets without snapshots,
its third largest worktree,
its two means,
its 3.69 GiB wording,
the time of its live `du`,
and its description of the `used` sum;
and the proposal's "6.5 GiB" for an add,
which is the record's 6.10 GiB in the wrong unit and is now given as 6.10 GiB.

### Finding 15: the first round's report claimed more than its evidence folder held

Held.
The lines that decide:
`rg -F 498937856` and `rg -F 2371692838912` over the first round's `keep/` find nothing,
so the probe's and the control's readings were in the report and the page only.
Changed:
the first round's report is not in the repository and is not revised here;
this page says instead,
wherever it uses those readings,
that the probe's own readings were never written into an evidence folder,
and the control's two readings are quoted on the page as the console session that took them.
The gate read's copy readings,
which are in a file,
are in the evidence folder beside this page.
What the report said about itself is left as the report wrote it;
this page does not rest on that sentence.

### Finding 16: the two evening readings are one program's, and nothing else bounds the fall

Held,
as a finding about what the pages should say.
The lines that decide:
this page's own account of the two readings,
both from one program printing `statfs` availability,
and the measurement at 04:09:06 that `df` availability and `zfs get available` agree to within 24,576 bytes
while `zpool get free` is 129,406,001,152 bytes larger,
of which the pool's slop (`spa_slop_shift` = 5) is 119,722,213,376.
Changed:
this page's "What cannot be attributed",
which now says the two readings came from the coordinating session's brief
and that no other reading bounds the fall,
and its "What does not work",
which now gives the measured gap and the slop instead of calling the difference "about 111 GiB".

### What this section does not settle

Whether the fall of 287.23 GiB was mostly this page's subject is not stated anywhere in it.
What is stated is what was measured:
95 full image files in the evening's snapshots,
about 3.74 gigabytes of pool space per copy from two copies,
a net fall of 287.23 GiB from two readings of one program,
five prunings of unrecorded size inside that window,
and a remainder that nothing on this machine attributes.
