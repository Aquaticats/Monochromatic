# OpenZFS 2.4.4 with sanoid 2.3.0 keeps 25 hourlies of `/home`, and a worktree's ignored-state copy put a git-ignored 3.97 GB disk image into them: one evening's snapshots caught 101 image files, 95 of them at full size, and a copy cannot be a clone between these datasets because their master keys differ

Note 2026-12-16T23:25:58-05:00:
`package/git-policy/cli/src/native/health/sanoid_coverage/decided_coverage.rs` is now `package/git-policy/cli/src/the_doctor_report_of_your_setup/what_the_coverage_check_compares_and_the_corrections_it_writes/decided_coverage.rs`,
moved 2026-12-08 in `0438c730a8`,
then 2026-12-10 in `d34e934254`.
`package/git-policy/cli/src/native/subvolume/fs_clone_exchange.rs` is now `package/git-policy/cli/src/linux_file_and_disk_calls/fast_copies_and_swaps_on_linux/cloning_file_data_and_swapping_paths.rs`,
moved 2026-12-08 in `0438c730a8`,
then 2026-12-10 in `d675b8ba5f`.
`package/git-policy/cli/src/native/subvolume/fs_kind.rs` is now `package/git-policy/cli/src/linux_file_and_disk_calls/which_disk_a_folder_is_on/which_kind_of_disk_a_folder_is_on.rs`,
moved 2026-12-08 in `0438c730a8`,
then 2026-12-10 in `d675b8ba5f`.
the files under `package/git-policy/cli/src/native/worktree_copying` are now under `package/git-policy/cli/src/worktree_copying`,
moved 2026-12-08 in `0438c730a8`.
`package/git-policy/cli/src/native/worktree_copying/worktree_copy_other_file_systems.rs` is now `package/git-policy/cli/src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_other_file_systems.rs`,
moved 2026-12-08 in `0438c730a8`,
then 2026-12-10 in `9cc7df8f05`.
`package/git-policy/cli/src/native/worktree_copying/worktree_copy_stage_file_copying.rs` is now `package/git-policy/cli/src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_stage_file_copying.rs`,
moved 2026-12-08 in `0438c730a8`,
then 2026-12-10 in `9cc7df8f05`.

Status:
unapproved and non-final.
The owner declares completion.

The title states what was measured.
Two superseded forms of it are given in `Why this page exists, and the earlier reasons it withdrew` below,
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
Revised three times the same day.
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
its figures are recomputed by `recompute-every-figure-the-pages-state.py` in the evidence folder,
which prints the rows of the files each one comes from.
The third revision,
by a fourth Pi run,
answers a third read of the proposal beside this page,
twenty-five findings,
begun at 2026-11-30T14:23:09-05:00 and written at 14:44:52,
and records here only what bears on this page,
in `The third gate read of 2026-11-30 and what it changed here` below;
the finding-by-finding answer to all twenty-five stands on the proposal,
which is where a reader should look for them.
Both questions the proposal once asked are withdrawn by that read,
so the proposal now ends on no question,
and the record's own account of a question at the end of the proposal is history.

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
  and where the evidence never existed the sentence says so;
- ZFS dataset names are masked to a two-letter prefix per path component followed by `…`,
  key GUIDs are replaced by `<key GUID n>` placeholders,
  `/home/<name>` paths are written `~` or `@{HOME}`,
  and provider names in scratch TSVs are written `<provider>`.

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
  The four hourly snapshots taken between 19:00 and 23:00 that evening record 693,738,405,888 bytes written,
  646.09 GiB,
  (`zfs list -t snapshot -o name,creation,written,used -s creation zp…/RO…/co…/ho…`),
  while the pool lost 287.23 GiB.
  The first figure is the dataset's own accounting,
  which counts a cloned block at full size
  (the section on what `written` and `used` count,
  below).
- A folder another program has since deleted is still there,
  byte for byte,
  under `~/.zfs/snapshot/<snapshot>/`,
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
`zp…/RO…/co…/ho…`.
A ZFS snapshot is of a dataset,
and it holds every block the dataset referenced at that moment.
There is no way to leave a folder out of a snapshot of its dataset:
a folder is in the snapshot because it is in the dataset.
Leaving a folder out means giving it a dataset of its own and leaving that dataset out of the snapshot configuration.
The datasets without snapshots are exactly that,
and there are seven of them
(`zfs list -r -o name,used,mounted zp…` beside `zfs list -t snapshot -H -o name -r <dataset> | wc --lines` for each,
read 2026-11-30T06:47:11-05:00,
both in `zfs-readings-of-2026-11-30.txt` in the evidence folder):
`zp…/RO…/co…/vc…`,
the unmounted container `zp…/no…`,
and its children `zp…/no…/cb…`,
`zp…/no…/cr…`,
`zp…/no…/np…`,
`zp…/no…/uc…`
and `zp…/no…/li…`.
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
`zp…/RO…/co…/vc…`,
which has no snapshots either,
and the unmounted container `zp…/no…`.
The owner destroyed `zp…/no…/vb…` at 2026-11-30T05:24:32-05:00,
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
# /etc/sanoid/sanoid.conf:12-16
# /home holds ~/temp/agent (1.5-2.5 TB, high churn). It keeps up to 25 hourlies;
# zfs-space-guard deletes the oldest whenever the pool goes over 85% full.
[zp…/RO…/co…/ho…]
  use_template = home
  recursive = yes
```

At the second revision this comment was dated with the file it stood in:
`stat --format=%y /etc/sanoid/sanoid.conf` answered `2026-11-17 13:43:33.198175795 -0500`,
the day the owner answered which folders get a dataset without snapshots.
Read on 2026-12-19 the file's modification time is `2026-12-13 17:15:53.521250608 -0500`,
when the checkout cutover installed `recursive = yes` and the exclusion sections
(`doc/runbook/zfs-sanoid-coverage-and-the-space-guard.md` lines 384 to 390).
The size the comment gives is not today's:
the scratch place held 30.01 GiB when this revision measured it
(`What the pool and the worktrees hold at 06:41 to 06:49 on 2026-11-30` below),
not the terabyte range the comment was written against;
that change of scale once made the proposal's first question worth asking,
but that question is withdrawn (`da37ec18fb6`),
the owner's recorded answer of 2026-11-17 stands,
and the proposal's section `The recorded answer, and why no question replaces it` gives both the answer and what the third read measured.

```ini
# /etc/sanoid/sanoid.conf:52-59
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

- `Nov 30 01:00:02 ... INFO: pruning zp…/RO…/co…/ho…@autosnap_2026-11-29_05:00:01_hourly ...`,
  25 hours and one second after that snapshot was created at 00:00:01 on 2026-11-29;
- `Nov 30 02:15:00 ... INFO: pruning zp…/RO…/co…/ho…@autosnap_2026-11-29_06:00:00_hourly ...`,
  25 hours and 15 minutes after it was created at 01:00:00;
- `Nov 29 19:15:37 ... INFO: pruning zp…/RO…/co…/ho…@autosnap_2026-11-28_23:00:00_hourly ...`,
  25 hours,
  15 minutes and 37 seconds after it was created at 18:00:00 on 2026-11-28,
  which is the longest lag among the thirteen.

So the lag is 25 hours and one second at the shortest and 25 hours,
15 minutes and 37 seconds at the longest,
over those thirteen readings.

The snapshot names carry UTC while the journal and `zfs list` print local time,
which is why the name `autosnap_2026-11-29_06:00:00_hourly` is the snapshot created at 01:00:00 local.
`journalctl --unit=sanoid.service` shows the snapshots being taken and holds no pruning line,
so it is the wrong unit for these two readings.

When this page was written the section had no `recursive = yes`,
so what sanoid took then was one `zfs snapshot` of the home dataset,
and its reach stopped at the mounted `zp…/no…/*` datasets because those are not children of the home dataset.
Read on 2026-12-19,
`/etc/sanoid/sanoid.conf:16` has `recursive = yes`,
and the exclusion sections stand below it at lines 18 to 40.

### The space guard, and the limit of its reach

`/usr/local/sbin/zfs-space-guard` destroys the oldest `autosnap_*` snapshots of one dataset
while the pool is above a percentage,
keeping the newest:

```bash
# /usr/local/sbin/zfs-space-guard:7-9
DATASET=${DATASET:-zp…/RO…/co…/ho…}
LIMIT=${LIMIT:-85}         # percent of pool capacity
KEEP=${KEEP:-1}            # newest snapshots that are never deleted
```

```bash
# /usr/local/sbin/zfs-space-guard:50
  if ! zfs destroy "${snaps[0]}"; then
```

It runs every five minutes (`journalctl --unit=zfs-space-guard.service`) and destroyed nothing on the night in question:
at 02:12:19 on 2026-11-30 the pool stood at 61 percent and at 02:40:43 at 62
(`zpool list -Hpo name,capacity zp…`),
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
(`systemd-run --user --scope --slice=agent-work.slice --expand-environment=no --property=CPUQuota=200% --property=MemoryMax=2G --property=TasksMax=64 --property=IOWeight=1 du ...`).
The files those commands wrote are in the folder `worktree-adds-copy-a-git-ignored-disk-image-into-the-hourly-snapshotted-home-dataset-evidence/`
beside this page,
and each figure in section `What the measurements show` names the file it comes from.
The second revision re-read the files and recomputed every figure on this page
with `recompute-every-figure-the-pages-state.py`,
which prints the row or the list each one comes from;
its output is `recompute-every-figure-the-pages-state-output.txt`,
and where a figure had been stated wrongly the old form and the rows both come from are given here.

### The home dataset's own content, hour by hour

`du --one-file-system` inside each hourly snapshot of home,
`~/.zfs/snapshot/<snapshot>/`:

- snapshot created 2026-11-29 20:00:30,
  `/home` held 646.58 GiB:
  `~/Monochromatic` 370.59 GiB,
  of which `~/Monochromatic/.claude/worktrees` 361.35 GiB;
  `~/temp` 28.19 GiB;
  the other folders of the home folder 247.80 GiB
  (`du-whole-home-depth3-at-autosnap_2026-11-30_01-00-30_hourly.tsv` in the evidence folder);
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
  the 00:00 figure is the `temp/agent` row of `du-whole-home-depth3-at-autosnap_2026-11-30_05-00-07_hourly.tsv`).
  An earlier version of this list gave 39.30 GiB at 01:00 as well;
  no file in the evidence folder holds that reading,
  so it is withdrawn rather than repeated,
  and the second revision did not take a `du` of its own inside a snapshot
  (a read under `~/.zfs/snapshot` makes the kernel mount that snapshot,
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
from `ls -A ~/.zfs/snapshot/<snapshot>/@{HOME}/Monochromatic/.claude/worktrees | wc --lines`,
the count of worktrees carrying a copy of the disk image,
from
`ls -d ~/.zfs/snapshot/<snapshot>/@{HOME}/Monochromatic/.claude/worktrees/*/package/vm-builder/cli/output/qcow2/disk.qcow2 | wc --lines`,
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
  The live reading is in no file in the evidence folder;
  `du-worktrees-live.tsv`,
  the latest file,
  was written at 02:35:56 and records 42 entries and 206.57 GiB.

Those entry counts and worktree image counts reproduce by direct `stat` of each path
(the gate read's recount script and its output,
copied into the evidence folder).
The distinct-inode column and the stage-folder column are that same recount's,
because the glob in the command in section `The home dataset's own content, hour by hour` matches only names that do not begin with a dot,
so it never sees the wrapper's own stage folders,
named `.cli-git-worktree-copy-<id>`.

### Each worktree carried a copy of a git-ignored disk image, and each copy is real

Until 2026-11-30T02:54:48-05:00
`~/Monochromatic/package/vm-builder/cli/output` was a mounted dataset in the main checkout
(`zp…/no…/vb…`) holding `qcow2/disk.qcow2`,
3,966,238,720 bytes.
The path is git-ignored:

```console
$ git check-ignore -v package/vm-builder/cli/output/qcow2/disk.qcow2
.gitignore:148:output/	package/vm-builder/cli/output/qcow2/disk.qcow2
```

A worktree has no mount there,
so the wrapper's ignored-state copy wrote the image into the worktree
as an ordinary file of the home dataset.
Measured on the worktrees standing at 02:38:22,
33 of the 38 visible worktree directories carried that file at exactly 3,966,238,720 bytes.
That 02:38:22 count is in no file in the evidence folder;
it is the first round's report text,
while the file at 2026-11-30T04:08:15-05:00 records
22 of the 25 worktrees older than the move carrying the image and none of the 6 newer ones
(`measure-the-move-and-the-worktree-images-output.txt`).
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
`zpool get -Hpo value allocated,bcloneused,bclonesaved zp…`:

- the first run deleted one worktree's copy of the image at 02:25:45 on 2026-11-30,
  and `allocated` fell 3,740,114,944 bytes within 25 seconds
  while `bclonesaved` stayed at 3,461,553,848,320 to the byte
  (this page's `The control` section);
- the gate read of 2026-11-30 made one copy itself,
  from `zp…/no…/uc…` into the home dataset,
  with the wrapper's own sequence of calls,
  and read at `03:37:59`,
  `03:38:31` and `03:38:46`:
  before the copy `allocated` was 2,400,124,026,880,
  after it 2,403,868,180,480 and then 2,404,218,568,704,
  so the copy took 3,744,153,600 bytes of `allocated` in 15 seconds,
  with `bcloneused` unchanged at 23,802,175,488 in all three,
  and `bclonesaved` at 3,495,197,544,448 in the first two and 3,495,168,462,848 in the third,
  a fall of 29,081,600 bytes.
  That read's own file is `gate-read-measurement-of-one-copy-output.txt` in the evidence folder,
  and its three readings are quoted in `gate-read-of-2026-11-30-a-second-pass-read.md` there.

The two measurements are 0.11 percent apart (3,744,153,600 against 3,740,114,944 bytes),
and neither showed the rise in `bclonesaved` a clone makes:
a clone of this file would have raised `bclonesaved` by about 3.97 gigabytes,
which is 136.4 times the 29,081,600-byte fall the third reading shows;
the control's deletion read it unchanged to the byte.
The two copies cost the pool about 3.74 gigabytes each;
the file's apparent size is 3,966,238,720 bytes,
which is 3.69 GiB and 3.97 GB.

#### Why a copy between these two datasets cannot be a clone

The wrapper asks for a clone first and copies the bytes only when that is refused,
in the fallback at `package/git-policy/cli/src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_stage_file_copying.rs:300-301`:

```rust
    if !clone(&input, &output) {
        let copied: std::io::Result<u64> = std::io::copy(&mut input, &mut output);
```

The clone call is `ioctl(FICLONE)`
(`package/git-policy/cli/src/linux_file_and_disk_calls/fast_copies_and_swaps_on_linux/cloning_file_data_and_swapping_paths.rs:50`),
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
<key GUID 1> for `zp…/RO…/co…/ho…`,
<key GUID 2> for `zp…/no…/uc…`,
and <key GUID 3> for `zp…/no…/cb…`,
all three encrypted `aes-256-gcm`.
That read covers three datasets;
it answered for `zp…/no…/vb…` until the owner destroyed that dataset at 2026-11-30T05:24:32-05:00,
and its guid then was <key GUID 4>.
So a copy from any of them into home takes real blocks because their master keys differ,
not because `FICLONE` refuses across datasets.
The word "only",
which an earlier version of this page used,
is a reading of the source and not a measurement:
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

The text in section `Why a copy between these two datasets cannot be a clone` is `man zpool-features` on this machine with its line breaks kept
and its justification collapsed to single spaces;
the last two sentences are the ones an earlier version of this page left out.

The project's own accepted design states the rule this page states,
and an earlier version of this page wrote the wrong reason beside a quotation of that manual:
`doc/planning/cli-git-zfs-worktree-design-proposal.md:2006-2008`,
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
and each is given as a gross figure with its denominator named beside it,
never as a ratio of unlike quantities:

- the hour from 19:00 to 20:00 wrote 281.96 GiB by the snapshot's own accounting,
  of which the worktrees place grew 270.99 GiB,
  96.1 percent;
- in that same hour 31 worktree image copies appeared,
  122.95 GB
  (122,953,400,320 bytes),
  114.51 GiB by apparent size,
  so the rest of the place's growth that hour is 156.48 GiB (270.99 less 114.51),
  and it is not all checkout content.
  The 68 entrants of that hour sum to 271.23 GiB,
  0.24 GiB more than the place's growth because the 25 entries present in both snapshots
  shrank by 252,900,352 bytes over the hour.
  Of the entrants,
  86.48 GiB is round-named worktree content besides the image
  (the 51 round-named entries' 200.99 GiB less the 31 images' 114.51 GiB),
  and 70.24 GiB is the wrapper's 17 staging folders that appeared in the same hour;
  those two parts sum to 156.72 GiB.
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
(`zpool get feature@block_cloning zp…`),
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

- `zpool get allocated,bcloneused,bclonesaved,bcloneratio zp…`:
  `allocated` 2,367,952,723,968,
  `bcloneused` 25,778,405,376,
  `bclonesaved` 3,461,553,848,320,
  `bcloneratio` 135.28;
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
The wrapper fills a worktree through `package/git-policy/cli/src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/`,
whose own module note at `mod.rs:149` says it issues "the clone request that copies its bytes when the filesystem can",
and `package/git-policy/cli/src/linux_file_and_disk_calls/which_disk_a_folder_is_on/which_kind_of_disk_a_folder_is_on.rs:199-203` answers that a
`FilesystemKind::Zfs` path may clone.
So the checkout files a worktree receives may be references rather than writes,
which is why the accounted figures in section `What written and used count, and why the two numbers disagree` are a ceiling on real space and not a measurement of it.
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
(the four `creation` values are read,
in the rows of `zfs-readings-of-2026-11-30.txt` in the evidence folder,
as 1796000430,
1796004001,
1796007601 and 1796011203,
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
  which is the 31 new copies the counts in section `By round` record,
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
  the measure of that is in the proposal's section `What it would have saved that night`,
  where the per-folder reading gives 9.16 GiB
  and the gross folder-hour growth is 13.53 GiB.
  An earlier version of this page,
  and the first gate read which repeated it,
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
and every dataset's `nwritten` and `unlinks` from `/proc/spl/kstat/zfs/zp…/objset-*`.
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
  `zp…/no…/cb…`'s `used` grew 2.61 GiB;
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
  `zp…/no…/cb…` above all.
  That dataset kept 1.13 TB of writes since the last boot
  (`/proc/spl/kstat/zfs/zp…/objset-*/nwritten`,
  `zp…/no…/cb…` 1,132,009,086,669 bytes against home's 1,479,925,181,004),
  and its 16 shard folders on that dataset's mount were each written during 19:00 to 23:00
  (`ls -l --directory <the dataset's mount>/*/`,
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
this page can set two growths beside it,
each by the `du` of both ends of the window,
and each is a gross figure with its denominator named,
and not a share of the pool's growth:

- the worktrees place's growth,
  338.71 GiB
  (460,716,622,848 bytes at 23:00 less 97,025,334,784 at 19:00);
- `~/temp/agent`'s growth,
  4.37 GiB
  (32,103,989,248 less 27,411,723,776),
  against the 693,738,405,888 bytes,
  646.09 GiB,
  the four snapshots recorded as `written`.

Neither is stated here as a percentage of that sum,
which an earlier version of this page did,
by writing 52.4 percent and 0.68 percent beside these two figures.
The third read of 2026-11-30 held that those were ratios of unlike quantities,
and the second gate read had asked for the same in its finding 4:
a file rewritten in three hours counts in three snapshots' `written` and once in `du`,
so `du` growth over a window is not the `written` sum of the same window,
and `written` also counts a cloned block at full size.
The two growths stay because they are `du` readings of one place at two instants,
and no reader should take either as a part of the pool's growth or of that sum.

This page states no part of the 646.10 GiB as image copies.
An earlier version did,
by multiplying 48,
the difference of two directory counts,
by the image's apparent size:
"177.30 GiB,
27.4 percent of the 646.10 GiB".
That is withdrawn here for three reasons,
any one of which is enough:
48 is a difference of counts per `du` of one place at two instants and not a count of files made;
apparent size is not what the pool paid,
since the two measured copies cost 3.74 gigabytes each;
and the paragraph it stood in contradicted the count of files in
`Each worktree carried a copy of a git-ignored disk image` above.
The counts that stand are 101 files,
95 of them at full size,
and the gross they imply at the smaller measured cost is 330.91 GiB,
which is larger than the whole net fall and therefore cannot be part of it
(`What the copies cost, and what cannot be computed as a share` above).

The rest of the 646.10 GiB is home's remaining folders,
which this page measures only as one total per hour,
and two things no record separates:
the clone-shared fraction of everything above,
and rewrites of bytes already counted once.
So each figure in section `The two gross figures this page can set beside the window's accounting` is of the dataset's own accounting,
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
zfs list -t snapshot -o name,creation,written,used -s creation zp…/RO…/co…/ho…
zfs get used,usedbysnapshots,referenced,written zp…/RO…/co…/ho…
zpool get allocated,free,bcloneused,bclonesaved,bcloneratio,capacity zp…
```

Read what each dataset has been writing since the module loaded,
which no snapshot can give:

```sh
for f in /proc/spl/kstat/zfs/zp…/objset-*; do
  awk '$1=="dataset_name"{n=$3} $1=="nwritten"{print n, $3}' "$f"
done
```

Read what sanoid took and pruned,
and when:

```sh
journalctl --no-pager --unit=sanoid-prune.service | grep 'pruning zp…/RO…/co…/ho…@'
systemctl list-timers --all sanoid.timer
```

`sanoid.service` takes the snapshots and `sanoid-prune.service` prunes them;
the pruning lines are in the second only.

Find the copies,
without walking a large tree,
where the worktrees are:

```sh
ls -d ~/Monochromatic/.claude/worktrees/*/package/vm-builder/cli/output/qcow2/disk.qcow2 \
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
  ~/.zfs/snapshot/autosnap_2026-11-30_02:00:01_hourly/@{HOME}/Monochromatic/.claude/worktrees
```

### A deleted file's space is still held, shown with the snapshots that exist

The round `troubleshooting-openzfs-relatime-records-a-read-at-most-once-a-day-so-unread-for-a-day-needs-an-access-time-two-days-old`
kept a shallow clone of the Linux source in its scratch and cleared it when it ended.
Its `keep/` folder is all that stands now.
The 21:00 snapshot still holds the clone:

```console
$ du --one-file-system --block-size=1 --summarize \
    ~/.zfs/snapshot/autosnap_2026-11-30_02:00:01_hourly/@{HOME}/temp/agent/troubleshooting-openzfs-relatime-records-a-read-at-most-once-a-day-so-unread-for-a-day-needs-an-access-time-two-days-old-scratch/source-clone-of-linux-stable-at-v7.3.6
1148548096	~/.zfs/snapshot/autosnap_2026-11-30_02:00:01_hourly/@{HOME}/temp/agent/troubleshooting-openzfs-relatime-records-a-read-at-most-once-a-day-so-unread-for-a-day-needs-an-access-time-two-days-old-scratch/source-clone-of-linux-stable-at-v7.3.6
$ head -3 ~/.zfs/snapshot/autosnap_2026-11-30_02:00:01_hourly/@{HOME}/temp/agent/troubleshooting-openzfs-relatime-records-a-read-at-most-once-a-day-so-unread-for-a-day-needs-an-access-time-two-days-old-scratch/source-clone-of-linux-stable-at-v7.3.6/README
Linux kernel
============
$ ls ~/temp/agent/troubleshooting-openzfs-relatime-records-a-read-at-most-once-a-day-so-unread-for-a-day-needs-an-access-time-two-days-old-scratch/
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
$ date --iso-8601=seconds; zpool get -Hpo value allocated,free,bclonesaved zp…
2026-11-30T02:25:45-05:00
2371692838912
1459417989120
3461553848320
$ rm -rf ~/Monochromatic/.claude/worktrees/<this run's worktree>/package/vm-builder/cli/output/qcow2
$ sync; sleep 13; date --iso-8601=seconds; zpool get -Hpo value allocated,free,bclonesaved zp…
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
which is why the sampler's own reading in section `The control: a file no snapshot saw gives its space back at once` is quoted beside them.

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
and the measured lag of 25 hours and one second to 25 hours,
15 minutes and 37 seconds between a snapshot's creation and its pruning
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

What a snapshot's `used` is,
and is not,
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
(`zfs list -t snapshot -Hp -o name,creation,written,used -s creation zp…/RO…/co…/ho…`,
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
(`dataset-and-pool-samples.tsv` in the evidence folder) and 1,074,087,153,664 bytes at 06:47:11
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
  Measured in section `What does not work`:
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
  It answered `cannot show history for pool 'zp…': permission denied`.
- Reading a per-dataset physical size.
  ZFS has none:
  `used`,
  `referenced` and `logicalused` all count each reference,
  as the probe in section `What does not work` shows,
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
Four things changed on the machine after it was written,
and this section states them so that no sentence in section `What changed since this page was written` reads as a description of a machine that no longer exists.
The fourth is this section's own reading at 06:41 to 06:49,
which supersedes the counts in the three before it wherever they disagree.

### The disk image moved out of the checkout at 02:54:48

`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`
lines 2265 to 2351,
as read on 2026-12-19,
section "The old VM image is moved out of the checkout into the builder's cache folder:
the session's pick,
veto open",
records it:
the image and the two small files beside it were copied to `~/.cache/monochromatic-dev/vm-builder/output/` at 02:53:16,
compared byte for byte,
and the originals were removed at 02:54:48 (lines 2322 to 2326).
That record says in its own words (line 2270 as read on 2026-12-19),
"The owner did not decide this":
it rests on the owner's standing instruction that the session make non-destructive choices itself,
with the veto open.
The dataset `zp…/no…/vb…` and its mount point stay,
"empty but for the folder `qcow2`" (line 2328).
The owner destroyed that dataset at 2026-11-30T05:24:32-05:00,
and `package/vm-builder/cli/output` is an ordinary Git-ignored folder of the checkout since then
(`What changed since this page was written` below).

Read at 2026-11-30T04:02:43-05:00:

- `zfs list -o name,mountpoint,used -r zp…` gives that dataset 200K at the checkout's `package/vm-builder/cli/output`,
  and `ls -la` of the folder shows one empty `qcow2/`;
- the image is at `~/.cache/monochromatic-dev/vm-builder/output/qcow2/disk.qcow2`,
  3,966,238,720 bytes,
  modified 2026-03-31 13:35:09,
  on `zp…/no…/uc…`.

A worktree made from the checkout after 02:54:48 therefore receives no copy of the image,
because the mount it would be copied from holds nothing.
Measured with one `find` under `.claude/worktrees`,
limited to that path
(`find ~/Monochromatic/.claude/worktrees -maxdepth 7 -path '*/package/vm-builder/cli/output/qcow2/disk.qcow2'`),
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
The night's figures in section `The disk image moved out of the checkout at 02:54:48` are the snapshots',
and the move does not change them.

### The dataset was destroyed at 05:24:32, once the image was out

The owner's answer of 2026-11-30 chose "Destroy it",
`sudo zfs destroy zp…/no…/vb…`,
after checking it still holds no image,
and a round then takes the dataset out of the wrapper's list of datasets left out of snapshots.
That answer is the decision record,
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Four answers of 2026-11-30 at about 05:22",
its subsection on `zp…/no…/vb…`.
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
`zfs list -r -o name,mountpoint,mounted zp…/no…` lists the container
and five children,
which are `cargo-build`,
`cargo-registry`,
`libvirt-images`,
`npm` and `user-cache`.
The sibling dataset the same answer keeps,
`zp…/no…/li…`,
is unchanged.

The way back is in that record:
`sudo zfs create -o mountpoint=<the main checkout>/package/vm-builder/cli/output zp…/no…/vb…`,
with `canmount` at its default,
a local `mountpoint`,
and `aes-256-gcm` inherited from `zp…/no…`.

Two places held that name until this round removed it,
then at `package/git-policy/cli/src/native/health/sanoid_coverage/decided_coverage.rs`
(now `package/git-policy/cli/src/the_doctor_report_of_your_setup/what_the_coverage_check_compares_and_the_corrections_it_writes/decided_coverage.rs`),
and the runbook,
`doc/runbook/zfs-sanoid-coverage-and-the-space-guard.md`.
`doctor` reads that list,
and its comparison reports a decided exclusion the measured tree does not hold
as an `exclusion-dataset` finding,
so the list would have reported a drift no INI line or property could end.
That edit is on `main` as `3b10821a30`,
whose `git log --format=%cI` is 2026-11-30T05:46:36-05:00,
"the decided sanoid coverage no longer names the dataset destroyed on 2026-11-30";
the list now names **eight** exclusions,
seven of which stand on this machine
(`git show 3b10821a30 -- package/git-policy/cli/src/native/health/sanoid_coverage/decided_coverage.rs`,
and the seven from `zfs-readings-of-2026-11-30.txt`).
The eighth is `zp…/no…/gw…`,
which the accepted design says plan step 20 writes;
read on 2026-12-19 its exclusion section stands at `/etc/sanoid/sanoid.conf:39`
and the decided list names it at `package/git-policy/cli/src/the_doctor_report_of_your_setup/what_the_coverage_check_compares_and_the_corrections_it_writes/decided_coverage.rs:157`;
the measured tree of 2026-11-30 did not hold the dataset,
so a `doctor` run then would have reported it.
The delivered list is the one that reads `decided_coverage()`:
`varcache`,
the unmounted `nosnap` container,
`cargo-build`,
`cargo-registry`,
`npm`,
`user-cache`,
`libvirt-images`
and `git-worktree-probe`.
The release `0.6.1-alpha.58` is the first release that carries this,
and it does not stand on this machine:
`3b10821a30` is not an ancestor of `f7c23421e9`,
the release commit of `0.6.1-alpha.57`,
and it is one of `3d083152cc`'s ancestors.

### A round mended the wrapper's copy, and its work is on `main`

The same decision record says at line 2347 that the wrapper "still copies whatever large ignored file or mounted file system a checkout holds",
and that the round `git-policy-cli-an-ignored-state-copy-that-cannot-finish-stops-costing-and-never-takes-what-another-file-system-holds`,
started at 02:55,
mends that.
That round's branch was merged into `origin/main` at `059db1f982`,
whose `git log --format=%cI` is 2026-11-30T04:21:27-05:00
(the tip read at 04:05:40 was `a292431790`).
Its new module says what it does:
a copy "stays on the checkout's own file system",
so "a mount point inside a checkout is left out whole and said in one line"
(`package/git-policy/cli/src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_other_file_systems.rs`,
its module note).
It reads each entry's device number with a `stat`,
so the wrapper runs no `findmnt` to learn a mount point.

The wrapper installed on this machine reports `0.6.1-alpha.57`:
`monochromatic-git-policy-cli --version` prints
`monochromatic-git-policy-cli 0.6.1-alpha.57, shadowing git at /usr/bin/git`
after a first line that is Git's own `git version 2.56.1`,
so an earlier version of this page read Git's version from the first line and reported it as the wrapper's,
and the second gate read's finding 8 says so.
Whether the binary that shadows `git` here also refuses a file system other than the checkout's is settled from Git,
and the answer is no:

- the notice "ended before it finished" has existed since `84de1c4bcf`,
  whose `git log --format=%cI` is 2026-11-09T17:40:18-05:00,
  and `git merge-base --is-ancestor 84de1c4bcf monochromatic-git-policy-cli-v0.6.1-alpha.56` answers 0,
  so printing that line says nothing about the copy code the wrapper carries;
  an earlier version of this page inferred from it that the copy code was at least the round's,
  and that inference is withdrawn;
- `b7b0a0e627`,
  "an ignored-state copy stays on the checkout's own file system",
  is not an ancestor of `f7c23421e9`,
  the release commit of `0.6.1-alpha.57`
  (2026-11-30T00:07:25Z,
  which is 2026-11-29T19:07:25-05:00),
  and the file it adds is absent at that release;
- it is an ancestor of `3d083152cc`,
  the release commit of `0.6.1-alpha.58`
  (2026-11-30T09:45:54Z,
  which is 2026-11-30T04:45:54-05:00),
  whose own subject is "An ignored-state copy leaves out files on another file system and is not made again once it has ended".

So `0.6.1-alpha.57` cannot hold the rule,
and none of the evening's copies was made by a wrapper that did.
The measured fact stands without the wrapper:
worktrees made after 02:54:48 carry no image because the mount they would be copied from holds nothing.
The releases that hold each rule this page names are in `The releases that hold each rule this page names` below.

The proposal beside this record now ends on no question:
the first question was withdrawn in `da37ec18fb6` and the owner's recorded answer of 2026-11-17 stands,
and in place of the question the owner answered on 2026-11-18 it puts a note open to a veto.

### Three stage folders still stand

At 2026-11-30T04:08:15-05:00 three folders named `.cli-git-worktree-copy-<id>` stood under `.claude/worktrees`,
born 2026-11-29 at 20:02:08,
20:18:23 and 20:18:23
(`stat --format=%w`,
the birth time),
and two of them hold the whole image at 3,966,238,720 bytes each.
Their modification times are 20:16:38,
20:29:32 and 20:30:13,
which is the three readings the decision record gives as 20:16,
20:29 and 20:30;
both are right,
one of a birth and one of a last write,
and this page reads the birth time.
Read again at 2026-11-30T06:41:45-05:00,
all three still stand and the same two hold the image,
which is more than nine hours after the wrapper that made them was killed.
The owner's answer of 2026-11-29 is that a later stage folder whose maker is gone is deleted whole
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "A later stage folder whose maker is gone is deleted whole"),
and the same record's section on the fourteen leftover folders says the round on the ignored-state copy takes up the three that stand.
The rule that removes one is in the released wrapper:
`dca708cc02`,
"a stage is removed once the process that made it is proved gone",
of 2026-11-28T20:48:38-05:00,
is an ancestor of `monochromatic-git-policy-cli-v0.6.1-alpha.56`,
so the installed `0.6.1-alpha.57` carries it.
What the package's own README says the rule needs is why these three may stand:
a stage "is removed by the next command that runs the recovery ...
when the record written beside the stage's claim names the object still standing at that name
and the folder holds nothing that record cannot account for;
a stage nothing proves is named,
left whole,
and keeps its claim" (`package/git-policy/cli/README.md`,
the paragraph on the ignored-state copy),
and a recovery runs in the worktree the copy fills,
so a stage whose destination no longer exists is not reached by a command there.
Which of those two clauses keeps each of these three was not established here:
the claim records beside them were not read,
and nothing on this page rests on the answer.
So these are a known cause with a decided remedy,
released in a wrapper this machine has,
and neither removed yet nor explained by a reading of their own records.

### What the pool and the worktrees hold at 06:41 to 06:49 on 2026-11-30

Read once,
at the times each line carries,
and kept in `zfs-readings-of-2026-11-30.txt` and `scratch-place-total-of-2026-11-30.txt` in the evidence folder:

- home holds 25 snapshots
  (`zfs list -t snapshot -H -o name -r zp…/RO…/co…/ho… | wc --lines`);
- home's `usedbysnapshots` is 1,074,087,153,664 bytes at 06:47:11,
  where the sampler read 843,965,632,512 at 02:12:19,
  so the twenty-five snapshots hold more today than they did before the evening's four were pruned;
- the pool's `allocated` is 2,473,347,383,296 bytes,
  its `free` 1,357,763,444,736,
  its `bclonesaved` 3,732,146,909,184,
  its `bcloneratio` 157.00
  and its `capacity` 64 percent at 06:47:11;
- 16 copies of the image stood under the 37 visible worktree directories at 06:41:45,
  and two of the three stage folders hold one each
  (`ls -d .../worktrees/*/package/vm-builder/cli/output/qcow2/disk.qcow2 | wc --lines`,
  and `find` under each stage folder);
  no file in the evidence folder holds this 06:41:45 reading;
  the last count a file holds is the 04:08:15 measurement in section `The disk image moved out of the checkout at 02:54:48`.
- the round scratch place holds 33,288,718,848 bytes,
  31.00 GiB,
  over 3,711 top-level entries at 07:00:45,
  and `du` could not read one directory inside it.
  The second gate read measured 30.01 GiB over 3,458 entries at 05:56:46,
  and could not read 23 directories.
  The two readings are an hour apart and neither is a floor either can be compared to;
  both are floors,
  and the growth between them is rounds starting.

### The releases that hold each rule this page names

Each answer is `git merge-base --is-ancestor <the rule's commit> <the release's commit>`,
with the release commits read by `git rev-list -n1` on the tags:

- an ignored-state copy stays on the checkout's own file system:
  `b7b0a0e627` (2026-11-30T03:15:23-05:00),
  first released in `monochromatic-git-policy-cli-v0.6.1-alpha.58`
  (`3d083152cc`,
  2026-11-30T09:45:54Z),
  not an ancestor of `0.6.1-alpha.57` (`f7c23421e9`,
  2026-11-30T00:07:25Z);
- a copy that ended is not made again and leaves no stage:
  `ddf3c39230` (2026-11-30T03:26:45-05:00),
  also first released in `0.6.1-alpha.58`;
- a stage is removed once the process that made it is proved gone:
  `dca708cc02` (2026-11-28T20:48:38-05:00),
  first released in `0.6.1-alpha.56` (`1a5a5db0a8`,
  2026-11-29T11:15:40Z);
- a stage a live command is filling is never removed:
  `30d7ee55b8` (2026-11-28T22:53:04-05:00),
  also first released in `0.6.1-alpha.56`;
- the notice that an ignored-state copy ended before it finished:
  `84de1c4bcf` (2026-11-09T17:40:18-05:00),
  first released in `0.6.1-alpha.6`;
- the decided coverage that names eight exclusions rather than nine:
  `3b10821a30` (2026-11-30T05:46:36-05:00),
  first released in `0.6.1-alpha.58`;
- the coverage check itself,
  which lists the exclusions at all:
  `82c49229bc`,
  first released in `0.6.1-alpha.47`.

The wrapper installed on this machine is `0.6.1-alpha.57`,
so it holds the stage rules and not the other-file-system rule and not the shortened coverage list.
The release `0.6.1-alpha.58` holds all of them and is not installed here;
installing it is the session's or the owner's act and not this round's.
With `alpha.58` in place the stage folders that stand would be removed by the next command
run in the worktree each was filling,
which is the rule `ddf3c39230` adds and which this page does not measure.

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
  and what the pruning of the 20:00:30 snapshot gives back at 21:00:31 to 21:16:07 on 2026-11-30;
  the first cannot be recovered and the second had not happened when this page was revised.
- Whether a wrapper release carrying the other-file-system rule is installed here:
  it is not,
  and `The releases that hold each rule this page names` above names the release that carries it and why this machine's cannot.
- Whether a standing worktree's checkout files are references or copies:
  the wrapper asks for a clone and `which_kind_of_disk_a_folder_is_on.rs:199-203` allows one for ZFS,
  but no standing worktree's blocks were counted here.

## Why this page exists, and the earlier reasons it withdrew

This page is a record of what was measured,
not a proposal.
Every version of it has stated things its own figures did not carry,
and each is withdrawn here so that a reader who met it elsewhere knows.
The first revision withdrew four:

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

The second revision withdraws these,
and each has the section that decided it:

- "48 times 3,966,238,720 bytes is 177.30 GiB,
  27.4 percent of the 646.10 GiB":
  the same withdrawn 48 with a new denominator
  (`The two gross figures this page can set beside the window's accounting` above);
- "every `git worktree add` copied a git-ignored 3.97 GB disk image",
  and "sanoid frees their space a day later":
  the title,
  in this page's status block;
- "each copy costs the pool about 3.74 gigabytes" for 95 files:
  two copies were measured,
  not 95 (`What the copies cost, and what cannot be computed as a share` above);
- "the other 156.5 GiB of that hour is the worktrees' own checkout content":
  it holds 70.24 GiB of the wrapper's staging folders
  (the same section);
- "one round's scratch grew 2.07 GiB in an hour,
  and no other round passed 0.23 GiB":
  the hour to 20:00 holds 2.69 GiB
  (`By round` above);
- "39.30 GiB at 01:00" for the scratch place:
  no file in the evidence folder holds that reading
  (`The home dataset's own content, hour by hour` above);
- "a snapshot's `used` counts a block shared with another snapshot ...
  so destroying the snapshot frees less than the column says":
  the manual says the opposite for a snapshot
  (`When the space held that night comes free` above);
- "six datasets,
  five of them mounted under `/home`" as the whole of the datasets without snapshots:
  there are seven
  (`One dataset, snapshotted whole` above);
- "the sampler two minutes apart shows the same thing without this run's `rm`":
  the window holds the `rm`
  (`The control: a file no snapshot saw gives its space back at once` above);
- "so its copy code is at least that round's",
  inferred from a notice of 2026-11-09:
  the notice is three weeks older than the rule
  (`A round mended the wrapper's copy` above);
- "22:00:00" for the third evening snapshot's creation:
  its creation is 22:00:01
  (`Where the 646.10 GiB of 19:00 to 23:00 went, as far as the files show` above);
- "122.9 GB" for 31 images:
  122,953,400,320 bytes is 122.95 GB
  (`What the copies cost, and what cannot be computed as a share` above);
- "no step of the route writes `sanoid.conf`" as a reason a scratch dataset is the route's act:
  it is the reason it is not
  (`The second gate read of 2026-11-30, finding by finding` below,
  its finding 3);
- the Fedora thread as support for the pattern of a dataset of its own left out of the snapshots:
  the page does not carry the claim on a load of 2026-11-30T07:06
  (its finding 26);
- "refuses such a clone for one reason only here":
  the source reading that says so is a reading and not a measurement,
  and no clone between datasets sharing a master key was attempted (its finding 24).


## The gate read of 2026-11-30, finding by finding

A read of this page and the proposal beside it was made on 2026-11-30 by a reviewer on Claude Sonnet.
It labels itself a second-pass read,
unapproved and not final,
and holds sixteen findings.
It lies in the evidence folder beside this page as `gate-read-of-2026-11-30-a-second-pass-read.md`,
copied there with the line breaks this repository's linter asks for,
with dated notes of 2026-12-16 naming moved paths,
and with one positional pointer corrected to name its heading;
it is otherwise as the reviewer wrote it.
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
lines 2265 to 2351 as read on 2026-12-19,
where the copy is made at 02:53:16 and the removal is at 02:54:48 (lines 2322 to 2326),
and where it says "The dataset and its mount point stay,
empty but for the folder `qcow2`" (lines 2327 to 2328);
line 2270 as read on 2026-12-19,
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
The wrapper's decided coverage lists eight datasets
(`package/git-policy/cli/src/the_doctor_report_of_your_setup/what_the_coverage_check_compares_and_the_corrections_it_writes/decided_coverage.rs` at `HEAD`,
the list `decided_coverage()` builds,
which held nine until `3b10821a30` took the destroyed dataset out of it),
so leaving the worktrees container out would add a ninth,
and `doc/runbook/zfs-sanoid-coverage-and-the-space-guard.md`,
"What this page does not cover",
says the policy for clone snapshots is measured in plan step 22.
When this answer was written the live `/etc/sanoid/sanoid.conf` had no `recursive = yes`;
read on 2026-12-19 its line 16 has `recursive = yes`,
installed at the checkout cutover of 2026-12-13
(`doc/runbook/zfs-sanoid-coverage-and-the-space-guard.md` lines 384 to 390).
Changed:
the proposal's Option 2 and its question list.
The order is no longer asked;
the snapshot question is withdrawn altogether
(`The second gate read of 2026-11-30, finding by finding` below,
its finding 2),
and the count of exclusions is given with the time it was read.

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
"By round" and "The two gross figures this page can set beside the window's accounting";
and every "61.7 percent" and "177.3 GiB of the fall" in both pages.
The two arithmetic slips this part lists were corrected with it:
the remainder became the measured gross,
330.91 GiB at 95 times 3,740,114,944 bytes,
and 25 times the image's apparent size is 92.35 GiB.
An earlier version of this answer said "107.93 GiB became the measured gross rather than a remainder",
which is not a figure either page holds;
the remainder the first read computed was 287.23 less 177.30,
which is 109.93 GiB,
and this round withdraws the 109.93 as well,
because a net fall is not divided into parts at all
(that page's `The second gate read of 2026-11-30, finding by finding` below,
its findings 4 and 12).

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
`package/git-policy/cli/src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_stage_file_copying.rs:300-301`.
Changed:
this page's new subsections "Why a copy is real,
measured twice" and "Why a copy between these two datasets cannot be a clone",
which give the control,
the gate read's own copy with its readings and its file,
the master-key reason with the source lines,
the full `zpool-features(7)` sentence including the two an earlier version left out,
and the project's own statement of the rule at `doc/planning/cli-git-zfs-worktree-design-proposal.md:2006-2008`.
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
and `doc/planning/cli-git-zfs-worktree-design-proposal.md:1959-1961`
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
The Fedora thread the first read could not load was loaded here,
and it does **not** carry the claim either read gave it:
post 6 of that thread is about keeping a Git repository of `/etc` up to date,
and its text holds no `auto-snapshot`,
no `var/cache`,
no `var/lib/containers` and no `var/lib/libvirt`
(`The second gate read of 2026-11-30, finding by finding` below,
its finding 26).
So the citation is withdrawn from both pages;
the `unix.stackexchange.com/questions/533040` link resolves to a question about `resolv.conf`
and was wrong,
and it was already gone from the first revision.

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
while `--unit=sanoid-prune.service` gives every `pruning zp…/RO…/co…/ho…@` line quoted on this page.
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
and `zfs list -o name,mountpoint,used -r zp…`,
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

## The second gate read of 2026-11-30, finding by finding

A second read of this page and the proposal beside it was made on 2026-11-30 at 06:18:19
by a reviewer on Claude Sonnet who wrote neither page and made neither earlier read.
It labels itself a second-pass read,
unapproved and not final,
and holds twenty-seven findings:
six that block asking the owner,
fourteen to fix before asking,
and seven minor.
It lies in the evidence folder beside this page as `second-gate-read-of-2026-11-30-a-second-pass-read.md`,
changed from the reviewer's file only by the line breaks this repository's linter asks for
and a dated note of 2026-12-16 naming moved paths:
removing every whitespace character from the file before that note and from the file the reviewer wrote gave
identical text of 59,452 characters;
with the note,
the copy holds 59,885 non-whitespace characters (the note adds 433).

This section answers every finding in the read's own order:
its number,
its claim in a sentence,
whether it held when this round opened the file or ran the command the finding cites,
the line or the row that decided,
and what changed here.
Where nothing changed,
the reason is given.
Three of the read's own statements did not hold and are answered where they stand:
its finding 26 says the Fedora thread names the three folders it is cited for,
and this round's load of that page does not;
its "What is sound" says the same,
for the same reason;
and its finding 1's count of the 2026-11-17 answer's lines is 333 to 337,
where the brief for this round said "about lines 336 to 346",
which is the same passage.

### Finding 1: Question 1 asks the owner to reverse an answer of 2026-11-17 and the page does not name it

Held.
The lines that decide,
read in this worktree:
`doc/decision/cachyos-zfs-desktop.md` lines 333 to 337:

- the recording session's bullet under the option the owner picked,
  whose last clause is the answer this question would change:
  "`~/temp/agent` stays snapshotted."
  The option's label names only the build folder and marks it Recommended;
  the bullet's wording is the recording session's gloss of that choice,
  not the owner's words
  (`doc/planning/where-round-worktrees-and-round-scratch-should-keep-their-bulk-data-so-home-s-hourly-snapshots-do-not-hold-it.md` lines 806 to 815).
  The record says above the bullet that it was moved verbatim on 2026-11-23
  from lines 45753 to 45753 of the old handover.

Nothing in `doc/decision/` reverses it:
`rg -n 'stays snapshotted|snapshot-free dataset' doc/decision/` finds those two lines and no other,
and the 2026-11-18 blocklist
(`doc/planning/cli-git-zfs-worktree.md` lines 782 to 812) names eight datasets and no scratch dataset,
ending "worktree clones and the pnpm store stay snapshotted".
The design that was accepted the next day uses that list
(`doc/planning/cli-git-zfs-worktree-design-proposal.md` lines 2112 to 2121).
Changed:
the proposal's first question was put as a change of that answer,
quoted it with its path and lines,
and gave what had been measured since that the answer could not know;
in `da37ec18fb6` the third read of 2026-11-30 withdrew that question,
so the recorded answer stands
and the proposal's section `The recorded answer, and why no question replaces it` states it.
An earlier version of this bullet added "where the comment beside that answer says 1.5 to 2.5 TB",
which the third read of 2026-11-30 held does not support the ratio drawn from it:
the comment's figure is measured by nothing on record,
its file's modification time is a last write and not an authoring time,
and the folder grew from 3.3 GiB on 2026-11-19
(old handover at `c84e2f1dbf`,
line 45228) to 31.00 GiB in 3,711 top-level entries at 07:00:45 on 2026-11-30,
so the answer was not given with a folder of a different order of size in view.
The ratio sentence the proposal drew from it is gone from both pages;
what stands is the two dated figures and the comment's own words.
The evening's per-folder reading gives 9.16 GiB held in scratch snapshots that the 23:00 tree no longer holds.
The option the owner chose is not offered as a question:
the first question is withdrawn and the recorded answer stands.

### Finding 2: Question 2 is already answered by the owner and the accepted design

Held.
The lines that decide:
`doc/planning/cli-git-zfs-worktree.md` lines 634 to 639,
the owner's answer of 2026-11-18 in the question tool,
"Make home recursive and blocklist dirs and datasets that shouldn't be snapshoted.
Worktrees are not necessarily throwaway.",
with the record's own gloss:
"worktree clones are snapshotted like the rest of home,
and whatever should not be snapshotted is excluded by name";
the same file at lines 811 to 812:
"Home's entry becomes recursive;
worktree clones and the pnpm store stay snapshotted";
and the accepted design,
`doc/planning/cli-git-zfs-worktree-design-proposal.md` lines 2112 to 2121,
whose section "Snapshots and setup reporting" opens with that sentence and says
"Keep the home hourly template with `recursive = yes`".
The route was accepted on 2026-11-19
(`doc/decision/cli-git-zfs-worktree-design.md` lines 5 to 32,
"Accepted 2026-11-19 in the question tool").
`rg -n 'Worktrees are not necessarily throwaway' doc/decision/` finds nothing,
so the phrase the brief for this round said to look for in `doc/decision/` is not there;
the answer it comes from is in `doc/planning/` and is carried into the design.
Changed:
the proposal's second question is withdrawn as a question.
What replaces it is a note with the record's path and lines,
open to a veto,
and it says what plan step 22 measures,
which is the retention and not the choice.

### Finding 3: "as your answer of 2026-11-26 says" is broader than its record

Held.
The lines that decide:
`doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md` lines 1 to 34,
which say the question "named the `zfs allow` grants for the account,
the boot and shutdown units,
the ZED hook,
...`sanoid.conf`,
and the snapshot properties on other datasets",
that it is "Every other change the route makes to this machine",
and that "the agent runs each with sudo once its step is wired and proven in a guest";
and `doc/runbook/zfs-sanoid-coverage-and-the-space-guard.md` lines 27 to 29,
"No step of the route writes `sanoid.conf`,
sets `com.sun:auto-snapshot`,
or changes a property on an existing dataset here."
A dataset for round scratch and a section for it in `sanoid.conf` are not a step of that route,
so the sentence settled an authority the owner gave for the route's own host setup and not for this.
Changed:
the withdrawn question said the agent applies the change only on the owner's yes to it,
and cited no answer for the authority.

### Finding 4: the withdrawn share survives at record lines 884 to 891, and the other shares divide unlike quantities

Held.
The lines that decide:
this page's old lines 884 to 891,
"48 times 3,966,238,720 bytes is 177.30 GiB,
27.4 percent of the 646.10 GiB,
and 48 is a count of files,
not of copies",
against its own lines 337 to 341,
which say 48 is 59 at 23:00 less 11 at 19:00 and "is not a count of copies".
Both arithmetic parts reproduce and are the proof that the ratio was computable and wrong:
48 × 3,966,238,720 = 190,379,458,560 bytes = 177.30 GiB,
and 177.30 / 646.10 = 27.4 percent
(`recompute-every-figure-the-pages-state.py`).
The 52.4 percent of the worktrees place and the 0.68 percent of scratch are 338.71 / 646.10 and 4.37 / 646.10,
a net `du` growth of one place divided by the sum of four snapshots' `written`,
and this page's own paragraph in section `Finding 4: the withdrawn share survives at record lines 884 to 891, and the other shares divide unlike quantities` them says rewrites make `written` larger than `du` growth.
Changed:
the bullet is withdrawn,
and the section is now "The two gross figures this page can set beside the window's accounting",
which states what each figure divides by what and says no part of the 646.10 GiB is stated as image copies.
The old answer to the first read's finding 4 is corrected where it stands.
The third read of 2026-11-30 then held that this page still states two ratios of unlike quantities,
and this revision drops them:
section `Finding 5: Question 1 carries two figures the evidence contradicts and the wrong measure of what the change buys` keeps the two gross figures and their bytes,
names the denominator,
and states no percentage at all.

### Finding 5: Question 1 carries two figures the evidence contradicts and the wrong measure of what the change buys

Held,
on all three parts.
The rows:
`recompute-every-figure-the-pages-state.py` prints each hour's three largest scratch growths
from the five `scratch-<snapshot>.tsv` files,
and the hour to 20:00 has 2.69 GiB
(`monochromatic-lint-measured-whether-dylint-built-from-upstreams-merged-fix-runs-the-closure-rule-on-the-locks-nightly`),
so "no other round passed 0.23 GiB" was false;
the same script's per-folder reading over the same five files gives
9,832,809,472 bytes = 9.16 GiB held at a snapshot's peak and absent or smaller at 23:00,
and a gross folder-hour growth of 14,525,074,944 bytes = 13.53 GiB,
against the 4.37 GiB net growth of the place that the question gave as the benefit;
and the "No" option's "the 4.37 GiB of that evening stays allocated for 25 hours after it was written"
is false in both directions,
because 4.37 GiB is the live tree's growth at 23:00,
which stays allocated whatever the answer.
Changed:
this page's paragraph on which rounds wrote into scratch now gives all four hours and the largest of each;
the proposal's question gives 2.69 GiB as the largest hour,
gives the 9.16 GiB floor with its method and its floor character,
gives the 13.53 GiB gross,
and gives the concrete example the read supplied:
the `monochromatic-lint-measured-whether-dylint...` folder held 2.69 GiB at the 20:00:30 snapshot
and was cleared by the 21:00 one,
so that snapshot alone holds those bytes until its pruning between 21:00:31 and 21:16:07 on 2026-11-30.
The "stays allocated for 25 hours" sentence is gone.

### Finding 6: neither question can be answered from the question alone, and neither ranks Yes against No

Held.
The labels the read names are all there in the old text:
"the marker property that page describes",
"a tenth line in the wrapper's list",
"your answer of 2026-11-26",
"It ranks third of the seven options",
"plan step 22",
"a tenth".
Changed:
both questions were rewritten to be answered from themselves.
Each gives how it works,
what it stores or changes for good,
what it gives up,
a concrete example with its figures,
and one ranking of the two options with the reason for the pair,
by what each delivers.
Neither refers to a number in a list of options;
the first no longer names the seven,
and the second is a note and not a question.

### Finding 7: statements about datasets and counts are stale after 05:24:32, and one list was wrong before it

Held,
on every item.
The rows:
`zfs list -r -o name,used,mounted zp…` at 06:47:11 lists no `vm-builder-output` and no `git-worktree-probe`,
and `zfs list -t snapshot -H -o name -r <dataset> | wc --lines` answers 0 for seven datasets:
`zp…/RO…/co…/vc…`,
`zp…/no…`,
`cargo-build`,
`cargo-registry`,
`libvirt-images`,
`npm` and `user-cache`,
so the old "six datasets" omitted `varcache` and the container;
the wrapper's decided list names eight exclusions,
not nine,
since `3b10821a30`
(2026-11-30T05:46:36-05:00) removed the destroyed dataset from it.
The old "nine" and "a tenth" were true of the source at the time they were written and are false as read now,
which is what the read says.
Changed:
this page's dataset section gives the seven,
by dataset name and not by mount point,
and says what the earlier count omitted;
its "six datasets" sentence is corrected in place;
the eighth decided exclusion is named with the step that writes it;
and the proposal's Option 1 no longer says "for this machine that is one path",
because no file system is mounted inside the checkout now.
Each count now says when it was read.

### Finding 8: the record infers that the installed wrapper carries the other-file-system rule from a notice older than the rule

Held,
and the read's Git answers reproduce.
The rows:
`git merge-base --is-ancestor 84de1c4bcf monochromatic-git-policy-cli-v0.6.1-alpha.56` answers 0,
and `git log -1 --format=%cI 84de1c4bcf` is 2026-11-09T17:40:18-05:00,
three weeks before the round;
`b7b0a0e627` is not an ancestor of `f7c23421e9`
(the release commit of `0.6.1-alpha.57`,
2026-11-30T00:07:25Z) and is one of `3d083152cc`'s ancestors
(the release commit of `0.6.1-alpha.58`,
2026-11-30T09:45:54Z);
and `monochromatic-git-policy-cli --version` prints `git version 2.56.1` on its first line and
`monochromatic-git-policy-cli 0.6.1-alpha.57, shadowing git at /usr/bin/git` on its second,
so the old reading took Git's version.
Changed:
the inference is withdrawn,
the two lines of that command are given,
and the release each rule this page names is in is given with its commit in
`The releases that hold each rule this page names` above.

### Finding 9: the record's title states a universal and an unobserved time

Held.
The counts that contradict "every `git worktree add` copied":
31 of the peak hour's 51 round-named entries carried the image
(`names-2000.tsv`),
and 3 of the 25 worktrees older than the move never received it,
which the wrapper itself says on every command in this repository;
and "sanoid frees their space a day later" was a time nobody had observed,
false for the copies that still stand,
16 of which stood under live worktrees at 06:41:45.
Changed:
the title states what was measured,
and it names the reason the copies are real rather than a time they come free.
The two superseded forms are in this page's status block with why each does not hold.

### Finding 10: record lines 497 to 509 attribute 156.5 GiB to checkout content that includes the stage folders

Held.
The rows:
`recompute-every-figure-the-pages-state.py` prints the 68 entrants of the peak hour as
51 round-named entries of 200.99 GiB and 17 staging folders of 70.24 GiB,
271.23 GiB together,
of which 31 images are 114.51 GiB by apparent size;
so 270.99 - 114.51 = 156.48 GiB is the place's growth besides the images.
The 68 entrants sum to 271.23 GiB,
0.24 GiB more than the place's growth:
86.48 GiB of round content besides the images plus 70.24 GiB of staging folders sum to 156.72 GiB,
and the 25 entries present in both snapshots shrank by 252,900,352 bytes (0.24 GiB).
That is not "the worktrees' own checkout content".
Changed:
this page's paragraph now names the two parts and gives the earlier wording and why it was wrong.

### Finding 11: the sentence on a snapshot's `used` contradicts the manual, and the hold has figures the page says do not exist

Held.
The lines that decide:
`zfsprops(7)` at the installed version,
whose snapshot paragraph this page now quotes and `check-the-quotations.ts` checks:
"The used space of a snapshot ... is space that is referenced exclusively by this snapshot.
If this snapshot is destroyed,
the amount of used space will be freed.
Space that is shared by multiple snapshots isn't accounted for in this metric."
The old sentence said destroying the snapshot frees "less than the column says where another reference remains",
which is the opposite of the manual's account for a snapshot,
though a block-clone reference could still make `used` overstate what a pruning frees,
which needs a measurement this page still lacks.
The hold's figures that do exist:
the four snapshots' `used`,
76.07,
29.00,
30.72 and 107.95 GiB,
243.73 GiB together at 06:47:11,
and home's `usedbysnapshots`,
843,965,632,512 bytes at 02:12:19 and 1,074,087,153,664 bytes at 06:47:11.
Changed:
this page's section on when the space comes free quotes the manual,
withdraws the old sentence,
gives the `used` values as a floor with the reason,
gives `usedbysnapshots` at two times,
and says what is true instead of "no figure anywhere":
no figure divides the fall.
The proposal no longer says "has no figure anywhere on this machine".

### Finding 12: Option 2's "ceiling" of 222.51 GiB is a net change of a place and bounds nothing

Held,
and the figure itself shifts by a hundredth:
460,716,622,848 bytes at 23:00 less 221,804,242,944 in the live `du` is 238,912,379,904 bytes,
which is 222.50 GiB,
and the 222.51 the page gave is the difference of the two rounded figures.
A removal is a fall plus whatever was added in the same hours,
so the net fall is a floor on removals and not a ceiling.
Changed:
the proposal calls it a net change between two instants of different kinds,
a snapshot's `du` and a live `du`,
states no ceiling,
and ranks without it.

### Finding 13: three adjacent-pair reasons in the ranking are about cost or risk, and the order contradicts a sentence of the page

Held.
The lines that decide are the proposal's old ranking and its own criterion,
"Ranked by one quantity ...
Effort is a cost and never a reason for a place in the list",
against reasons that named effort ("for one rule"),
risk ("risks nothing",
"cannot make anything worse") and evidence ("measurable from this machine's records"),
against Option 4 above Option 6 though Option 4 "would have saved nothing",
and against Option 2 above Option 3 above Option 7 while the page said it could not order Option 2 against Option 7.
Changed:
the proposal's ranking is now by one quantity per option,
the space of the window's accounting that the option removes,
or,
where it removes no writes,
what it gives back sooner with the measurement named;
each adjacent pair's reason is that quantity;
the pairs it cannot order are named;
and the cost and risk sentences are under each option's "What it gives up".

### Finding 14: Question 1's mechanism leaves out the costs of moving a live 30 GiB folder

Held.
The rows:
`du` over the scratch place reads 33,288,718,848 bytes = 31.00 GiB over 3,711 top-level entries at 07:00:45,
and could not read one directory inside it
(`scratch-place-total-of-2026-11-30.txt` in the evidence folder),
so a copy of it is a floor and a real copy,
because a copy between datasets with different master keys cannot share blocks
(`Why a copy between these two datasets cannot be a clone` above);
`man zfs-mount` documents `-O` as "Perform an overlay mount.
Allows mounting in non-empty mountpoint",
and an earlier version of this bullet drew from that quotation a claim the third read of 2026-11-30 showed false:
that the default does not mount over a populated folder.
The `overlay` property is `on` by default,
`zfs get -Hp -o name,property,value,source overlay` reads it `on` from `default` on home and on two caches,
`man zfsprops` says that is the default for Linux and FreeBSD file systems,
and OpenZFS 2.4.4's `lib/libzfs/libzfs_mount.c` reaches its "directory is not empty" refusal only when the overlay flag is unset.
So a mount over the populated folder succeeds,
and the old files stay hidden under it,
allocated and in every hourly snapshot until they are deleted;
no mount was made here or by that read.
home is `zstd-3` with a 32768-byte record size and `sync=standard`,
while the two cache datasets beside it are `on` with 131072 and `sync=disabled`
(`zfs-readings-of-2026-11-30.txt`);
and the pool's `bcloneratio` is 157.00 at 06:47:11,
which is how much of this machine's storage is shared references rather than bytes written twice.
Changed:
the proposal's option now gives the steps and what each costs:
the copy of about 31 GiB,
the day during which the pool holds both the copy and the old bytes,
the mount swap that a process holding the folder does not follow,
the lost cross-dataset sharing both ways,
the `sync` setting as the owner's choice,
and the guard's inability to reach a dataset with no snapshots.

### Finding 15: "decided remedy" is claimed for two things the owner did not decide, and three stage folders contradict one

Held in part.
What holds:
Option 1's rule was the session's pick and not the owner's,
which the decision record says in its own words (line 2270 as read on 2026-12-19),
"The owner did not decide this";
and the three stage folders still stood at 06:41:45,
more than nine hours after the wrapper that made them was killed.
What does not:
the reaping rule is decided,
released and carried by the wrapper installed here.
`dca708cc02`,
"a stage is removed once the process that made it is proved gone",
of 2026-11-28T20:48:38-05:00,
is an ancestor of `monochromatic-git-policy-cli-v0.6.1-alpha.56`,
so "released in a wrapper this machine has" is true and only the outcome was missing.
Changed:
both pages say whose act each thing is,
Option 1 is "the session's pick,
merged,
veto open",
and the stage section gives the rule's release,
the clause of the README that decides whether a stage is kept,
and says plainly that which clause keeps each of these three was not established here.

### Finding 16: the sampler window described as "without this run's `rm`" brackets the `rm`

Held.
The rows,
from `dataset-and-pool-samples.tsv`:
from 02:24:42 to 02:26:42 `allocated` fell 2,960,379,904 bytes = 2.76 GiB,
`bclonesaved` rose 31,657,984 bytes = 0.03 GiB,
and home's `referenced` fell 10,470,469,632 bytes = 9.75 GiB,
which is the control's deletion at 02:25:45 inside the window.
Changed:
the sentence now says the sampler is a second instrument reading the same two minutes,
and that the window holds 02:25:45.

### Finding 17: the withdrawn figures still stand in a decision record the proposal cites and in two handover passages

Held.
The lines that decide:
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md` lines 2302 to 2318,
which now quote the 48 copies,
177.3 GiB and 61.7 percent in a note saying they are withdrawn;
`doc/handover/cli-git-rust-implementation.md`,
whose passage carrying those figures is gone from the current file;
and `doc/handover/what-the-merge-owners-of-2026-11-29-and-30-left-to-hand-on.md` lines 649 to 660,
which lists the three old questions.
At the second gate read nothing had changed in them:
the brief for this round puts `doc/decision/` and `doc/handover/` out of its reach,
so editing either would be a change it was told not to make.
What this round did is name them here with their lines so the owner or the next round can act on them,
and this page now says where the withdrawal lives and what the withdrawn figures were.
Opening them is left to whoever holds them.

### Finding 18: the evidence folder is not self-contained, and one script reads expiring scratch that holds the unreduced listings

Held.
The rows:
the evidence folder held five `scratch-<snapshot>.tsv` files,
for 19:00 to 23:00,
and the record cited a 39.30 GiB reading for 01:00 that no file in it holds;
`check-the-quotations.ts` ran `zpool history`,
which this account cannot run and which the brief for this round forbids,
and needed an OpenZFS clone that had expired.
Changed:
the 39.30 GiB reading is withdrawn and the 00:00 reading is taken from a row the folder holds;
`check-the-quotations.ts` no longer runs any `zpool` verb but `get` and `list`,
reads the journal with `--since`,
`--until` and `--lines`,
and `recompute-every-figure-the-pages-state.py` is added,
which reads this folder alone and prints the row each figure comes from;
the whole-home listings' reduced form is described in the folder's `README.md`;
and the control's console block now says it is the first round's report text and not a capture.
The OpenZFS quotation still needs a clone and is still skipped,
and the checker prints that it did.

### Finding 19: "each copy costs the pool about 3.74 gigabytes" is stated for each of 95 files from two measured copies

Held.
Two copies were measured,
by two different runs,
and their costs are 3,740,114,944 and 3,744,153,600 bytes;
4,038,656 bytes apart,
which is 0.11 percent of the smaller.
Of the 95 files,
22 stood only in a staging folder at some time and 16 of those at full size.
Changed:
the sentence reads "the two copies measured each cost the pool about 3.74 gigabytes",
and says that what it implies for the other 93 is an extension and not a measurement of each.
The 330.91 GiB total says which of the two costs it multiplies.

### Finding 20: privacy

Held as a finding about what a round must search,
and answered by a search of every file this round adds.
What was searched:
this machine's host name,
its login name,
its Git author name and address,
its network connection profile names,
its search domains,
its IPv4 and IPv6 addresses,
and every name in the home folder,
against every file this round adds.
The patterns were read from this machine into a folder of mode 700 under this round's scratch,
never printed to any session,
and never committed.
The result:
no host name,
no address of any kind,
no network name,
no search domain,
no Git author field;
the login name appears only as the path component of a home folder path,
which 409 tracked files on `main` print and 239 of them under `doc/`;
and no file this round adds names a folder of the home folder other than the checkout and `temp/agent`,
with one exception given under the next heading.
Reading a key identifier:
the `keyguid` values are not secrets,
they identify the pool's own datasets,
and they are needed for the claim that the master keys differ,
so they stay with the file they were read in.
Provider,
service and rented-machine names inside round folder names:
the files that carry them were committed before this round,
and this round adds no listing of scratch folders at all:
the one file it could have added that way is `scratch-place-total-of-2026-11-30.txt`,
which holds two totals and a count and no folder name.
So nothing new of that kind is published by this round,
and whether what already stands should be reduced is the owner's decision.
What follows is the one thing found,
weighed the way the brief asks.

#### Names of folders the review carries, weighed against what `main` prints

The review names one folder of the home folder that is not this project's,
the build folder,
three times:
once in its finding 1's quotation of the owner's 2026-11-17 answer (twice,
the option's label and the bullet's gloss) and once in its rewritten question.
It is a name this repository already prints on `main`:
`doc/decision/cachyos-zfs-desktop.md` line 336 prints it inside the same answer,
and `package/git-policy/cli/src/the_doctor_report_of_your_setup/what_the_coverage_check_compares_and_the_corrections_it_writes/decided_coverage.rs` names the dataset that mounts there.
By the brief's own test,
a name its own packages and records already print is nothing new,
and the review may not be altered beyond line breaks,
so it stays.
The count of lines this round adds that name a folder of the home folder other than `Monochromatic`,
`temp` and `temp/agent` is therefore three,
all in that file,
all inside the answer `main` already carries.
Everything else the review lists as a match was reduced on `main` an hour before it was written
(the whole-home listings of 2026-11-30),
and the review's own account of that is right.

### Finding 21: wrong path in the proposal

Held.
The proposal said `~/.claude/worktrees` at its old line 202;
the worktree place is `~/Monochromatic/.claude/worktrees` (rule `WTU`).
Changed:
the path is corrected.

### Finding 22: a misquoted number in the answer to finding 4

Held.
This page's answer to the first read's finding 4 said "107.93 GiB became the measured gross rather than a remainder";
no figure on either page is 107.93,
and the first read's own arithmetic was 287.23 less 177.30,
which is 109.93.
Changed:
the sentence is corrected where it stands,
and it now gives the figures that replaced it rather than a derived remainder.

### Finding 23: small arithmetic and time items

Each held:

- 31 × 3,966,238,720 bytes is 122,953,400,320 bytes,
  which is 122.95 GB,
  not "122.9 GB" and not 123.0;
  it is given as 122.95 GB,
  its exact bytes beside it,
  and the rounded form it was compared with.
- the third evening snapshot's `creation` is 1796007601,
  which `date --date=@1796007601 --iso-8601=seconds` prints as 2026-11-29T22:00:01-05:00,
  so its name is 22:00:00 and its creation is 22:00:01;
  both places that said 22:00:00 are corrected,
  and the pruning window is 23:00:02 to 23:15:38.
- the pruning lag over the thirteen readings in `prunings-of-home-2026-11-30.txt` is 1 day,
  1:00:01 at the shortest and 1 day,
  1:15:37 at the longest,
  and this page now says that instead of "25 hours to 25 hours and 15 minutes".
- the proposal's "between 25 and 39 GiB for the whole evening" is corrected to the window's 25.53 to 32.66 GiB,
  with the 00:00 reading of 33.90 GiB given separately,
  and the 39.30 GiB reading withdrawn for the reason in finding 18.
- the `1.5-2.5 TB` comment in `/etc/sanoid/sanoid.conf` is now dated with the file's own `stat`,
  2026-11-17 13:43:33.
  The third read of 2026-11-30 held that this reading was used to draw a ratio it cannot carry:
  a modification time is a last write and not an authoring time,
  the comment's figure is measured by nothing on record,
  and the records show the folder growing,
  from 3.3 GiB on 2026-11-19 to 31.00 GiB at 07:00:45 on 2026-11-30.
  This revision therefore sets the two dated sizes beside each other and states no ratio.

### Finding 24: line citations that have drifted, and one reading stated as stronger than the lines

Held.
The rows,
read at `HEAD` in this worktree:
`package/git-policy/cli/src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_stage_file_copying.rs`
has `if !clone(&input, &output) {` at 300 and `std::io::copy` at 301;
`package/git-policy/cli/src/linux_file_and_disk_calls/fast_copies_and_swaps_on_linux/cloning_file_data_and_swapping_paths.rs`
has the `libc::ioctl` call at 50;
and `/usr/bin/sanoid` has `if ($skipChildren)` at 1103,
in a block 1103 to 1107.
Changed:
the first two citations are corrected on this page and the third in the proposal;
and "refuses such a clone for one reason only here" is now a reading of the source with that said,
because no clone between two datasets that share a master key was attempted.

### Finding 25: stage-folder dates differ between the two records

Held,
and both were right.
The rows:
`stat --format=%w` on the three folders answers 2026-11-29 20:02:08.770265008,
20:18:23.636260826 and 20:18:23.636260826;
`stat --format=%y` answers 20:16:38.481505479,
20:29:32.104296862 and 20:30:13.443161764,
which is the decision record's 20:16,
20:29 and 20:30.
Changed:
the stage-folders section says which of the two it reads and gives both.

### Finding 26: an outside source without a text fragment

Held about the fragment,
and the source does not carry the claim at all.
The row:
`curl --silent --show-error --location --max-time 90` on
<https://discussion.fedoraproject.org/t/zfs-partitioning-layout-recomendations/147199/6>
answered 200 on 2026-11-30T07:06,
and the page's text holds no `auto-snapshot`,
no `var/cache`,
no `var/lib/containers`,
no `var/lib/libvirt`,
no `recordsize`
and no `worktree`;
post 6 of that thread is about keeping a Git repository of `/etc` up to date.
So the record's and the proposal's use of it,
and the read's own statement that the thread names those folders,
all do not hold on a load today.
Changed:
the citation is withdrawn from both pages,
and the section on other projects now says that no outside source was found for the pattern,
which is what a reader can check.

### Finding 27: the control's console block is the report's text

Held.
The block's readings are the first round's report's text,
`rg -F 2371692838912` over that round's `keep/` folder found nothing,
and the sampler corroborates the fall.
Changed:
the block now says what it is,
and the sampler's own reading of the same two minutes is quoted beside it.

### The path past the key check, as the second read read it

The read's "What the OpenZFS source says" adds three things this page had not stated,
and they are readings of source rather than measurements:

- `zfs_clone_range` past the master-key check copies the source file's block size to an empty destination
  when the whole file is range-locked (`module/zfs/zfs_vnops.c` 1730 to 1747 and 1885 to 1896),
  and `zfs_grow_blocksize` (`module/os/linux/zfs/zfs_znode_os.c` 1458 to 1482)
  has no cap from the destination dataset's record size;
- so the 32K against 128K record sizes do not themselves refuse this clone,
  and the master-key refusal is the first one this machine's pair of datasets reaches;
- `module/os/linux/zfs/zpl_file_range.c` 93 to 135 falls back to the kernel's byte copy on `EXDEV`,
  `EINVAL`,
  `EOPNOTSUPP` or `EAGAIN`,
  through `generic_copy_file_range` before kernel 6.8 and `splice_copy_file_range` after,
  and which branch the installed module compiled was not checked by either read.

This page does not rest on any of the three:
what it rests on is that the copy took real blocks,
measured twice.

### What this section does not settle

Whether a pruning frees less than the `used` its snapshot shows,
because a block-clone reference outside the snapshot holds the block.
That needs a reading of `zpool get allocated` either side of a pruning,
and the first one that can be read is the pruning of the 20:00:30 snapshot between 21:00:31 and 21:16:07 on 2026-11-30.

Whether a clone between two datasets that share a master key succeeds.
No such pair exists here without a change to the pool,
and this round changes nothing on it.

Whether the copies still standing under live worktrees are freed by a pruning.
They are not,
while the worktree references them,
which is why the title no longer states a time anything comes free.

## The third gate read of 2026-11-30 and what it changed here

The proposal beside this page ends on no question now.
A third read of it,
begun at 2026-11-30T14:23:09-05:00 and written at 14:44:52,
found that the question should not be asked,
and the proposal's section `The third gate read of 2026-11-30, finding by finding` answers all twenty-five of its findings.
This section records only what bears on this page and on the records it cites.
The read is a second pass by a reader of the same vendor,
never an independent review,
and it lies in scratch that expires a day after its last change,
so what this page takes from it stands here and in the evidence folder.

### The two false statements, and where each stood

- That scratch was fifty to eighty times larger when the owner answered on 2026-11-17.
  It stood in the proposal's question,
  in this page's answer to the second gate read's finding 1,
  and in that answer's finding 23,
  and it grew from the second gate read's own inference.
  It is false because the records show the folder growing:
  3.3 GiB on 2026-11-19 (old handover at `c84e2f1dbf`,
  line 45228) and 31.00 GiB in 3,711 top-level entries at 07:00:45 on 2026-11-30.
  The comment's `1.5-2.5 TB` is measured by nothing on record,
  and the file's modification time is a last write and not an authoring time.
  What stands now is those two dated figures and the comment's own words,
  with no ratio.
- That ZFS refuses a mount over a folder that holds files.
  It stood in the proposal's Option 3 and its second answer,
  and in this page's answer to the second gate read's finding 14.
  It is false here because `overlay` is `on` by default:
  `zfs get -Hp -o name,property,value,source overlay` reads `on` from `default` on home and on two caches at 2026-11-30T15:37:53-05:00,
  `man zfsprops` says so for Linux and FreeBSD file systems,
  and OpenZFS 2.4.4's `lib/libzfs/libzfs_mount.c` reaches its "directory is not empty" refusal only when the overlay flag is unset.
  What stands now is that the mount succeeds and the old files stay under it,
  hidden,
  allocated and in every hourly snapshot,
  until they are deleted.
  No mount was made by that read or by this revision.

### The reader's measurement, copied here so it outlives its scratch

`third-read-of-2026-11-30-scratch-held-by-the-hourlies.txt` in the evidence folder holds it:
the four `du` totals of the scratch place (25.28,
45.96 and 32.11 GiB in three of the 25 snapshots,
29.95 GiB live),
the 22.51 GiB that the larger of the three snapshot sizes less the live size gives over the 27 folders where it is positive,
home's `usedbysnapshots` of 1,131,925,692,416 bytes at 14:44:52,
and the limits in each direction.
No folder name stands in it.
This revision did not measure it again:
no command of it walked a `.zfs/snapshot` folder,
and none changed a dataset,
a snapshot or a mount.
The counters this revision did read are in the same file,
dated 2026-11-30T15:37:53-05:00.

### The findings that bear on this page, one by one

- Finding 14,
  the mount mechanism:
  held,
  and corrected above and in the proposal's Option 3 and design section.
- Finding 16,
  drifted citations:
  held.
  This page cited "line 2127" three times and now cites the decision record by line;
  and the proposal then cited `doc/planning/cli-git-zfs-worktree.md` lines 868 to 869 for a sentence that now stands at lines 811 to 812.
  This revision also corrected three citations the read did not name,
  because the decision record grew a section on 2026-11-30 and its line numbers moved:
  what stood as 2122 to 2195,
  2166 to 2170,
  2171 to 2172 and 2191 to 2194 is now 2282 to 2360,
  2326 to 2330,
  2332 and 2351 at that reading;
  read again on 2026-12-19 the section is lines 2265 to 2351,
  the removal at 2322 to 2326,
  the dataset sentence at 2327 to 2328 and the wrapper sentence at 2347.
- Finding 17,
  the 52.4 and 0.68 percent ratios:
  held,
  and dropped.
  The section `The two gross figures this page can set beside the window's accounting` keeps the two `du` growths and their bytes,
  names the denominator,
  and states no percentage.
- Finding 18,
  the withdrawn 48 copies,
  177.3 GiB and 61.7 percent:
  held.
  The sentences that carried them outside this page were corrected in place,
  each with a dated note saying what it said and why it changed:
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  under its heading `The old VM image is moved out of the checkout into the builder's cache folder: the session's pick, veto open`,
  and `doc/handover/cli-git-rust-implementation.md`.
  A third passage the read names,
  the handover `what-the-merge-owners-of-2026-11-29-and-30-left-to-hand-on.md` in `doc/handover/`,
  lists the proposal's three old questions and carries neither figure;
  it was left as it stood,
  and this line is why.
- Finding 19,
  the privacy decision with no owner:
  held,
  and nothing was changed in it.
  The decision is the owner's:
  may the names of services and of rented machines in round folder names stay in a public evidence folder?
  What this page's answer to the second gate read's finding 20 already says is that it is,
  and `rg -n 'evidence folder|folder names|service name' doc/handover/questions-for-the-owner.md` returns no line carrying it.
- Finding 24,
  646.10 against 646.09:
  held.
  The four `written` values in `zfs-readings-of-2026-11-30.txt` sum to 693,738,405,888 bytes,
  which is 646.09 GiB,
  and 646.10 is the sum of the four rounded figures.
  This page now gives the bytes and 646.09 GiB where it states the sum,
  and keeps 646.10 GiB in its dated uses as the sum of the rounded figures.

### What this section does not do

It does not measure the hold,
scratch's share of what the snapshots hold,
or what a pruning frees.
It does not verify what the read's `du` saw inside the snapshots:
that would walk the `.zfs/snapshot` folders,
and the brief for this revision forbids it.
It does not close the privacy decision,
which is the owner's,
and it does not amend the handover that lists the three old questions.
