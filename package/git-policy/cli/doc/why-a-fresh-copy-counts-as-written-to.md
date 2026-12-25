# Why a fresh ZFS copy counts as written to, and where the settle time goes

## Status

Unapproved and non-final.
Pi measured this in a disposable libvirt guest (`mvm --backend libvirt`) on 2026-12-23.
The guest was destroyed after the measurements.
The wrapper now records a new clone's written space and destroys a clone that still counts the same after its unmount,
without the watch or the comparison:
[the README's account of the ZFS add](../README.md).
The pages of this measurement describe the wrapper as it was before that change.

## The guest, pool and mount

The guest ran Linux `7.3.5-1-cachyos` with OpenZFS `2.4.4-1`.
The file-backed pool `rkpool` was 8 GiB with `ashift=12`,
`autotrim=on`,
and `feature@block_cloning` enabled.
Its datasets had the owner's checkout properties:
`atime=off`,
`relatime=off`,
`recordsize=32K`,
`compression=zstd-3`,
`encryption=aes-256-gcm`,
`xattr=sa`,
`acltype=posix`,
`normalization=formD`,
`dnodesize=legacy`,
`sync=standard`,
`logbias=latency`,
`checksum=on`,
`dedup=off`,
`copies=1`,
`primarycache=all`,
`secondarycache=all`,
`prefetch=all`,
`special_small_blocks=0`.
The clone container had `mountpoint=legacy`,
`canmount=off`,
`setuid=off`,
`devices=off`,
`exec=on`,
and inherited `atime=off` and `relatime=off`.
The guest's `/dev/zfs` had mode `0666`.

The clone mounts used the wrapper's `fsopen`,
`fsconfig`,
`fsmount` and `move_mount` sequence with `MOUNT_ATTR_NOSUID | MOUNT_ATTR_NODEV`
(`package/git-policy/cli/src/making_and_mounting_a_worktree_clone/attaching_a_zfs_clone_folder/attach_the_clone.rs`'s `ATTACH_FSMOUNT_ATTRIBUTES`).
`/proc/self/mountinfo` then showed `rw,nosuid,nodev,relatime` for the clone:
ZFS adds `relatime` to the VFS flags from the mount option,
and the clone gains `relatime=on` with source `temporary` while mounted.
The standard `mount -t zfs -o nosuid,nodev` showed the same `relatime`.
An explicit `mount -o noatime` or a `MOUNT_ATTR_NOATIME` attach showed `noatime`.

## What `written@<origin snapshot>` reported

Every reading below followed `zpool sync rkpool`,
because before a sync the value can stay at its old value.
The property was read with:

```sh
# guest shell, package/git-policy/cli/doc/why-a-fresh-copy-counts-as-written-to.md
zpool sync rkpool
zfs get -Hp -o value written@rkpool/clean@base rkpool/clones/c1
```

### Access times: the first guess, tested on and off

The first guess was that the mounted clone's `relatime` option writes access times although the pool has `atime=off`.
With the clone's inherited `atime=off`,
it did not.
A clean clone was created,
given the add's two user properties,
mounted with the wrapper's attributes,
synced with `sync -f`,
read file by file,
watched on every folder,
and unmounted.
Every reading stayed `0`:

```text
# guest output, clean clone of rkpool/clean@base
baseline clean clone
c1 written=0
exact slot and intent properties
after properties written=0
mount with wrapper attributes
289 40 0:58 / /var/lib/rk-w-fresh-copy/mnt/test rw,nosuid,nodev,relatime shared:256 - zfs rkpool/clones/c1 rw,xattr,posixacl,casesensitive
zfs get:
atime	off	inherited from rkpool
relatime	on	temporary
after mount written=0
syncfs on clone
after syncfs written=0
read every file
read_all_files files=2001 bytes=1262404
after read all written=0
watch every folder (python mirror)
watch_tree dirs=112 entries=2112
after watch written=0
after unmount written=0
```

The two user properties were `org.monochromatic:git-worktree-clone-slot` and
`org.monochromatic:git-worktree-clone-mount-desired-state`.
The read of every file included `.git/index`,
and the watch was a Python mirror of `WritesAfterTheComparison::watch_every_folder`.
File and folder access times did not change.

The control switched the cause on with `zfs set atime=on rkpool/clones/c2`.
Reading `.git/index` once then changed access times and the reading became `90112`:

```text
# guest output, clone atime=on
atime-on clone after reading index written=90112
```

So `relatime` on the mount is not the cause on this pool.
The cause would appear only if the origin or clone had `atime=on`.

### The add's own steps before the proof: the second guess, tested one at a time

The second guess was that something the add does writes to the clone before the proof:
the slot property,
the mount-intent property,
the mount,
the settle marker,
or a sync.
On the clean clone each of these left `written@...` at `0`,
one at a time:

- the two user properties (`after properties written=0`);
- the descriptor mount with `MOUNT_ATTR_NOSUID | MOUNT_ATTR_NODEV`
  (`after mount written=0`);
- `sync -f` on the clone (`after syncfs written=0`);
- reading every regular file,
  including `.git/index` (`after read all written=0`);
- the watch on every folder (`after watch written=0`);
- unmounting (`after unmount written=0`).

The settle marker is written under the wrapper's record folder in the common Git directory,
not in the clone dataset.
The mount-intent property is stored as dataset metadata,
and setting the add's user properties did not change `written@...` on the clean clone.

### The cause found: the clone's ZIL header is zeroed at clone creation

The third cause is OpenZFS's clone creation itself.
In `zfs-2.4.4`,
`dsl_dataset_create_sync` in `module/zfs/dsl_dataset.c` calls
`dsl_dataset_zero_zil` for a clone whose origin is a snapshot.
`dsl_dataset_zero_zil` checks the snapshot's `os_zil_header`;
when it is not all zero,
it writes a zero ZIL header and syncs the clone dataset.
That is a write by ZFS to the clone while creating it,
before any file is written by the add.

A dataset with no synchronous write before the snapshot gave a clone whose root block was still the snapshot's block:

```text
# guest output, rkpool/zcheckout@base from a dataset with no fsync
clean snapshot before any fsync
clean clone written@base=0
rootbp snapshot base:
Dataset rkpool/zcheckout@base [ZPL], ID 435, cr_txg 445, 196K, 7 objects, rootbp DVA[0]=<0:c0230000:1000> DVA[1]=<0:180012000:1000> [L0 DMU objset] ... birth=442L/442P fill=7 ...
rootbp clone zc1:
Dataset rkpool/clones/zc1 [ZPL], ID 441, cr_txg 446, 196K, 7 objects, rootbp DVA[0]=<0:c0230000:1000> DVA[1]=<0:180012000:1000> [L0 DMU objset] ... birth=442L/442P fill=7 ...
```

After 200 `fsync` calls on one file of the origin,
then two snapshots and their clones,
the clone's reading was `8192`.
The snapshot's root block had birth `451`,
its own transaction group,
and the clone's root block had birth `452`,
the clone's transaction group:

```text
# guest output, rkpool/zcheckout after fsync
fsynced /var/lib/rk-w-fresh-copy/zil-checkout/one.txt
after fsync clone written@after=8192
rootbp snapshot after:
Dataset rkpool/zcheckout@after [ZPL], ID 451, cr_txg 451, 196K, 7 objects, rootbp DVA[0]=<0:b18000:1000> DVA[1]=<0:180076000:1000> [L0 DMU objset] ... birth=451L/451P fill=7 ...
rootbp clone zc2:
Dataset rkpool/clones/zc2 [ZPL], ID 457, cr_txg 452, 196K, 7 objects, rootbp DVA[0]=<0:b2e000:1000> DVA[1]=<0:18008c000:1000> [L0 DMU objset] ... birth=452L/452P fill=7 ...
```

Two further `zpool sync` calls and a snapshot after them gave another clone
with `written=8192` and root block birth one transaction group after its snapshot.
A normal buffered write without `fsync`,
followed by a snapshot,
also gave `written=8192`.
A later check with the dirty-ZIL origin gave:

```text
# guest output, clone from rkpool/zcheckout@zsrc
zsrc written=8192
csrc written=0
rootbp snapshot zsrc: ... birth=467L/467P ...
rootbp clone zsrc:   ... birth=786L/786P ...
rootbp snapshot csrc: ... birth=599L/599P ...
rootbp clone csrc:   ... birth=599L/599P ...
```

`zsrc` was the clone from the dirty-ZIL snapshot and `csrc` the clone from the clean snapshot;
`csrc` kept the snapshot's root block while `zsrc` wrote a new one in its creation transaction group.
The same clone from the dirty-ZIL snapshot still read `8192` after setting a user property,
and a person's write after mount changed it to `151552`.
So the property is a false positive from clone creation,
not from the add's files or reads.

One detail of the check is worth recording:
`zdb -dd` prints claim fields of the ZIL header as zeros even on the dirty-ZIL origin.
The full `os_zil_header` is what `dsl_dataset_zero_zil` compares,
and the root-block birth in the clone is the direct evidence that the zeroing write happened.

## What the kernel can say cheaply after a real unmount

A real unmount removes every writer.
The guest unmounted the clone before these readings.
The tests used a tree of 240,000 files in 2,534 folders (242,534 entries,
including folders and `.git/index`) and a small clone of 2,118 objects.

### `written@<origin snapshot>`

Command:

```sh
# guest shell, package/git-policy/cli/doc/why-a-fresh-copy-counts-as-written-to.md
zpool sync rkpool
zfs get -Hp -o value written@rkpool/bigtree@base rkpool/clones/bigclone
```

Cost on the 240,000-file tree,
after unmount,
five repetitions:

```text
# guest output, cost of reading written
read 1 sync_ms=5 get_ms=6 value=282624
read 2 sync_ms=4 get_ms=5 value=282624
read 3 sync_ms=5 get_ms=6 value=282624
read 4 sync_ms=5 get_ms=5 value=282624
read 5 sync_ms=5 get_ms=7 value=282624
```

It is a constant-time dataset property read,
5 to 7 ms here;
`zpool sync` was 4 to 5 ms when the pool had no dirty data.
`ZFS_IOC_SPACE_WRITTEN` is registered as a dataset read and needs no delegation;
in the guest it worked as `nobody` on the dirty tree (`282624`).
The wrapper's own account already reads it through its opened device.

What it cannot see:

- writes not yet synced to a transaction group,
  so before `zpool sync` the old value can remain;
- who wrote or which path changed:
  it is one byte total for the dataset;
- changes to user or dataset properties (the slot and intent properties left it unchanged);
- writes in another dataset mounted below the clone,
  because it is per dataset;
- the clone's own creation write,
  which is why the baseline matters.

After a real unmount and a sync,
writes by a person were visible in every arm tried on a dirty-ZIL clone whose baseline was `8192`:

- buffered write then unmount:
  `151552`;
- `fsync` write then unmount:
  `151552`;
- `mmap` write with flush then unmount:
  `151552`;
- `mmap` write without `msync` then unmount:
  `151552`;
- make a file then delete it before unmount:
  `131072`;
- same-size rewrite with times restored on `bigfresh`:
  `208896` (with a second person file on `bigclone`,
  `282624`).

### `zfs diff`

`zfs diff` needs the later dataset mounted.
After the real unmount it refused:

```text
# guest output, after unmount
Cannot diff an unmounted snapshot: operation not applicable to datasets of this type
```

With the clone mounted and its origin snapshot not mounted,
it worked with the default `snapdir=hidden` as well as with `snapdir=visible`.
On the 240,000-file mounted tree it took 17 ms unchanged (0 lines),
22 ms after writing one new file (2 lines:
the new path and its parent folder),
and it reported `M` for a same-size rewrite whose modification and access times had been restored.

What it costs and needs:

- 17 to 22 ms on this guest for the 240,000-file tree;
- root or the `diff` delegated permission.
  As `nobody` it refused with `The diff delegated permission is needed in order
  to create a just-in-time snapshot for diffing`;
- the clone must be mounted,
  so it cannot be the no-writer proof by itself:
  another writer can write while the clone is mounted,
  and the check must be followed by unmount or a read under no writers.

What it cannot see:

- any answer after unmount;
- the changed bytes or values,
  only path and status;
- changes outside the later dataset,
  such as user properties;
- it names paths by the mountpoint,
  not by dataset path.

### The transaction group of the last change

`zfs get createtxg` is cheap (5 to 6 ms here) but it is the creation transaction group,
`656` on `bigclone` before and after a person write,
and it does not move on a write.

The transaction group of the last write to the dataset's own objset is in the root block's `birth` field,
which `zdb` prints on its dataset header line:

```sh
# guest shell, package/git-policy/cli/doc/why-a-fresh-copy-counts-as-written-to.md
zdb -e -p /var/lib/rk-w-fresh-copy -dddd rkpool/clones/bigclone 0
```

The command took 1.02 seconds on the 240,000-file tree and 1.026 seconds on the 2,118-object small tree,
so its cost here was constant and was not a walk of the files.
It needs read access to the pool's vdev file or device;
it worked as `nobody` here because the file-backed pool image was readable,
while on the owner's machine the real device is normally root-only.
It printed:

```text
# guest output, root block birth after a person's write
Dataset rkpool/clones/bigclone [ZPL], ID 953, cr_txg 656, 1.17G, 242541 objects, rootbp ... birth=682L/682P ...
```

`bigfresh`,
unchanged,
had `createtxg=657` and root block birth `652` (its source snapshot's group),
while `bigclone` after the person's write had birth `682`.

What it cannot see:

- which path or bytes changed,
  only the last transaction group;
- a write in a child dataset;
- a change that leaves the dataset root block untouched,
  such as a user property change;
- its write in a cloned dataset from a dirty-ZIL snapshot,
  because clone creation itself advances the birth to the clone's creation group;
- anything without reading the pool device,
  and `zdb -d` omits the root block line;
  `-dddd` with object `0` prints the header and no object list.

`zdb -dddd` on a dataset with objects still walks object 0 only when an object filter is given;
without it the command dumps the object tree.

## The settle's time on a tree of known size

The incident in issue 7264 recorded about 130 seconds in
`WritesAfterTheComparison::watch_every_folder` and about 230 seconds in the
fresh-copy comparison on a 1.6-million-file checkout,
inside a settle of 371.4 seconds.
The tree here had 240,000 files,
2,534 directories including the root,
and 242,534 entries counted by the walks.
It was created in 12,647 ms.
The two trees compared were two clones of one snapshot,
each mounted with the wrapper's attributes.

The figures below come from a standalone Rust mirror compiled with `rustc -O` in the guest.
It runs the same loop and the same syscall classes as the wrapper's
`watch_every_folder` and the comparison's `entries_of` plus `compare_walked_trees`:
`inotify_init1`,
`inotify_add_watch` through `/proc/self/fd`,
directory listing,
`symlink_metadata` on `/proc/self/fd` paths,
a second metadata read
for identity,
`llistxattr` for folders,
the `.git/index` read,
and `BTreeMap<Vec<u8>, Entry>` maps plus a `BTreeSet` of handled paths.
It is not the wrapper binary:
it opens folders by path rather than through `DirectoryChain`,
uses a simple 64-bit hash for the index digest instead of SHA-256,
and omits the absent leave-out and restore records.
Its figures are a measurement of the loops and syscalls,
not a host run.

### The watch on every folder

Commands:

```sh
# guest shell, package/git-policy/cli/doc/why-a-fresh-copy-counts-as-written-to.md
/usr/local/bin/measure_tree watch /var/lib/rk-w-fresh-copy/mnt/bigclone
```

Output on the first and second run,
with the second run after the same tree was warm:

```text
# guest output, watch mirror on 240,000 files
watch total_ms=4108.105 dirs=2534 entries=242534 watches=2534 open_ms=13.700 watch_ms=16.128 readdir_ms=321.324 sort_ms=9.063 stat_ms=3727.262 ...
watch total_ms=917.650 dirs=2534 entries=242534 watches=2534 open_ms=5.738 watch_ms=28.963 readdir_ms=124.306 sort_ms=6.612 stat_ms=738.907 ...
```

The figure is mostly one metadata read per entry:
`stat_ms` is 3,727 ms of 4,108 ms cold and 739 ms of 918 ms warm.
The rest is `readdir` (321 ms cold,
124 ms warm),
one `inotify_add_watch` per folder (16 to 29 ms),
opening folders (6 to 14 ms),
and sorting names
(7 to 9 ms).
The warm per-folder fixed cost is about 65 microseconds and the warm per-entry metadata cost about 3.0 microseconds;
cold metadata cost was 15.4 microseconds per entry.
At 1.6 million entries with the same folder density,
that is about 16,700 folders and roughly 6 seconds warm and 27 seconds cold.
A checkout with more folders adds about 65 microseconds per folder warm and 142 microseconds per folder cold.
The 130-second host figure from issue 7264 is about five times the scaled cold figure;
this guest did not carry the host's concurrent load or cold ZFS metadata.

### The fresh-copy comparison

Commands:

```sh
# guest shell, package/git-policy/cli/doc/why-a-fresh-copy-counts-as-written-to.md
/usr/local/bin/measure_tree walk /var/lib/rk-w-fresh-copy/mnt/bigclone
/usr/local/bin/measure_tree compare /var/lib/rk-w-fresh-copy/mnt/bigclone /var/lib/rk-w-fresh-copy/mnt/bigfresh
```

Output:

```text
# guest output, comparison mirror on two clones of one snapshot
walk total_ms=1994.361 dirs=2534 entries=242534 map_len=242534 open_ms=8.926 ... readdir_ms=151.919 sort_ms=7.829 stat_ms=894.953 xattr_ms=82.809 identity_ms=702.809 insert_ms=86.970 ...
compare total_ms=6911.233 fresh_walk_ms=5115.667 clone_walk_ms=1633.835 compare_loop_ms=161.730 fresh_dirs=2534 fresh_entries=242534 clone_dirs=2534 clone_entries=242534 differences=0 root_differs=false
compare_phases open_ms=25.522 ... readdir_ms=479.781 sort_ms=14.648 stat_ms=4618.914 xattr_ms=124.624 identity_ms=1233.783 insert_ms=143.733 ... compare_ms=77.512 set_ms=60.338
compare total_ms=3324.420 fresh_walk_ms=1573.375 clone_walk_ms=1579.576 compare_loop_ms=171.469 ... differences=0 root_differs=false
compare_phases ... readdir_ms=251.179 sort_ms=12.705 stat_ms=1462.944 xattr_ms=87.910 identity_ms=1132.334 insert_ms=104.112 ... compare_ms=80.145 set_ms=67.962
```

`written@...` remained `0` before and after both watches and both comparisons,
so the reads themselves did not write.

The comparison reads each tree twice from a metadata standpoint:
one `symlink_metadata` for the facts and a second metadata read for the identity.
In the warm 3,324 ms run the two walks took 3,153 ms and the comparison loops took 171 ms.
Of the phases,
`stat_ms` is 1,463 ms (44 percent),
`identity_ms` is 1,132 ms
(34 percent),
`readdir_ms` is 251 ms (8 percent),
folder attribute reading
and file-fact encoding are 88 ms,
map insertion is 104 ms,
the compare loop is 80 ms,
and the handled-path set is 68 ms;
the rest is loop overhead.
Per entry per walk that is about 6.8 microseconds warm,
with the two metadata reads accounting for about 5.4 of it.
At 1.6 million entries with the same ratio the two walks and comparison are
about 22 seconds warm and 46 seconds cold on this guest.
The host's 230-second recorded comparison is about ten times the warm scaled figure and five times the cold scaled one,
under the host's load.
The comparison is therefore seconds to tens of seconds of metadata reads on this tree size,
not a content scan:
no file bytes were read except `.git/index`.

## Linter

The page itself reports nothing under
`monochromatic-lint --max-warnings 0 package/git-policy/cli/doc/why-a-fresh-copy-counts-as-written-to.md`
(exit 0).
The package-wide `monochromatic-lint --max-warnings 0 package/git-policy/cli` reports one existing warning,
`rust/avoidable-closure` at
`package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_proof_compare_clone_unmount.rs:230`.
That file is wrapper code this task did not change.
No test or guard was added;
this task changes no code.

## The one change I would make

For the frozen-proof settle before any fill writes,
record the clone's `written@<origin snapshot>` value once right after the clone is created and the pool is synced,
before the mount request is filed.
In the settle,
unmount the clone through the handler,
sync the clone file system and the pool,
and read `written@...` again.
Treat a value equal to that baseline as untouched and settle the clone as before;
any value above the baseline keeps the clone,
its snapshot and its records.
Do not arm the per-folder watch or make the second clone on that path.
Keep the existing watch and comparison for the rollback path after a fill has already written,
where the add's own records have to be matched.

What it would cost in safety:

- the inotify watch gives a path and covers the time a person could write while the old proof ran;
  the after-unmount reading relies on the kernel having no writer left,
  and unmount fails with a busy mount if someone still holds a file open,
  which keeps the clone;
- `written` is one dataset byte total:
  it does not give a path,
  does not see a user property change,
  and does not see a write to another dataset mounted below the clone;
- it is only used here before any fill write,
  so any increase above the clone's creation baseline is not the add's own file work;
- the comparison's per-path record is still needed after a fill has written,
  so the two paths must not be merged without a further check.

The control that would show work somebody wrote into the copy is still kept:
in the guest fixture,
mount a clone from a dirty-ZIL snapshot whose baseline is
`8192` (so the old zero test would fail even with no person write),
write one new file into the mounted copy,
unmount,
sync,
and run the settle decision.
The clone and its file must remain,
with the file's bytes readable after a remount,
and the duplicate fresh clone must not be made.
The paired control is the same clone with no write:
its `written` equals the `8192` baseline and it is destroyed.
A further control writes a same-size overwrite,
and one uses `mmap` without `msync`;
both must keep the clone as the measured `151552` readings did.

## The count rises again when the clone is mounted

Unapproved and non-final.
Measured on 2026-12-24.
The record of a new clone's written space did not keep an add that started again from comparing:
the three such adds of releases `0.6.1-alpha.139` and `0.6.1-alpha.140` on the owner's workstation each compared,
in 404 s,
434 s and 379 s.

### On the workstation

One ordinary `git worktree add` of a throwaway worktree of this repository,
with release `0.6.1-alpha.141`,
was stopped with `SIGSTOP` as soon as its clone was mounted,
read with `zfs get`,
and continued.
The add had recorded `written=8192`.
The clone answered `8192` at the stop and `532480` seven and twenty-two seconds later.
A walk of the clone (`find -newerct`) found no entry whose change time was at or after the second of the clone's creation,
apart from the add's own capture and record folder,
which the snapshot carried.
`zfs diff` answers the account that runs the adds with
`The diff delegated permission is needed in order to create a just-in-time snapshot for diffing`,
so no list of changed objects is open to the add.

### In a guest

A libvirt guest with OpenZFS `2.4.4-1`,
a file pool with `atime=off` and `relatime=off` and a dataset of 200 folders of 200 files.
One clone was of a snapshot taken with nothing held open,
one of a snapshot taken while a program held 100 removed files of 70,000 bytes,
each written and synced.
Each clone was mounted with `nosuid,nodev`,
left 8 s,
read and unmounted,
with a pool sync before each reading:

```text
# guest output, package/git-policy/cli/doc/why-a-fresh-copy-counts-as-written-to.md
quiet: after clone written=0
quiet: after mount written=0
quiet: 8 s later written=0
quiet: after reads written=0
quiet: entries with ctime after the snapshot: 0
quiet: after unmount written=0
held: after clone written=1024
held: after mount written=118784
held: 8 s later written=118784
held: after reads written=118784
held: entries with ctime after the snapshot: 0
held: after unmount written=118784
```

A file removed while a program holds it open stays in the dataset until the program closes it,
so a snapshot taken meanwhile carries it,
and the mount of a clone of that snapshot frees it.
That is a write by ZFS with no name in the tree and no change time moved.
The guest shows the mechanism;
which objects the workstation's clone freed was not read,
because reading them needs root.

### What could answer what was really changed

- `zfs diff`:
  17 to 22 ms in the section "`zfs diff`",
  and refused to this account without a new delegation on the owner's pool.
- The block pointers:
  `zdb` reads the pool's device,
  which needs root,
  and names no path.
- A written space that leaves out what ZFS frees:
  nothing says beforehand how much that is,
  and a change that rewrites a block already counted moves no count.
- The change times of the entries:
  one `stat` per entry,
  sound while the clock was not set back.
  This is what the add asks.

A walk of one mounted clone on the workstation,
2,004,915 entries,
in a Python mirror:

```text
# host output, package/git-policy/cli/doc/why-a-fresh-copy-counts-as-written-to.md
threads=1 entries=2004915 seconds=169.2
threads=8 entries=2004915 seconds=25.5
threads=1 entries=2004915 seconds=40.6
threads=8 entries=2004915 seconds=23.2
```

The wrapper's own walk,
which also puts the watches,
over the same checkout with a build in it,
in a test build,
at a load of 31 to 35 on 30 processors,
with the thread counts taking turns:

```text
# host output, package/git-policy/cli/doc/why-a-fresh-copy-counts-as-written-to.md
walkers=16 seconds=35.8
walkers=8  seconds=22.6
walkers=16 seconds=17.8
walkers=8  seconds=16.5
walkers=16 seconds=13.2
walkers=8  seconds=60.3
```

The watch pass it replaces took 126 to 144 s in the three adds,
and the comparison after it 180 to 269 s.
An add that starts again therefore still takes the walk on top of an ordinary add's 30 to 48 s:
tens of seconds,
not a few.

A second real add,
started 2026-12-24T17:11:31Z with release `0.6.1-alpha.141`,
left its two clones standing.
Its first clone,
read with `zfs get` and `find`,
counted `532480` written since its origin against `8192` recorded,
and held no entry whose change time was newer than that record.

## Asking the pool for the changed objects

Unapproved and non-final.
Measured on 2026-12-24 and 2026-12-25.

The settle now asks the pool before it walks:
a temporary snapshot of the clone,
the list of the objects in the dnode blocks rewritten since the origin snapshot,
and the change time of each of those in use.
It asks once while the clone is mounted and once after its unmount.
The requests need root or the `diff` permission on the clone,
and `zfs allow -d` on the clone container's dataset gives the latter.
`diff` on the checkout's descendants does not,
because the clones are not below the checkout.
The account of the owner's workstation holds `snapshot`,
`clone`,
`mount` and `destroy` on the checkout and no `diff` on either place there,
so the walk answers there until that permission is given.

On a guest with OpenZFS `2.4.4`,
as the account `ubuntu`,
over a clone of 2,000 files:

- without the permission the temporary snapshot was refused (`Operation not permitted`) after 0.2 ms;
- with it,
  an untouched clone answered in 11 ms mounted and 13 ms unmounted,
  with no object to ask about;
- after a write to one file and an unmount,
  that file was named in 17 ms,
  after 7 objects were asked about.

On the same guest,
as root,
in a release build,
with no other load (load 0.9 to 5.4 on 4 processors),
over the add test's checkout with 100,000 files beside it,
a clone ZFS itself wrote into,
taking turns:

```text
# guest output, package/git-policy/cli/doc/why-a-fresh-copy-counts-as-written-to.md
turn 1  pool: 315 ms for both questions, 32 objects asked each  walk: 880 ms
turn 2  pool: 165 ms for both questions, 24 objects asked each  walk: 875 ms
turn 3  pool: 379 ms for both questions, 51 objects asked each  walk: 883 ms
```

The pool's time is mostly its two temporary snapshots,
each of which waits for a transaction group to reach the disk,
so it does not grow with the number of files.
It was not measured on a busy pool or on the owner's workstation.

A walk of a fresh clone of the owner's checkout,
2,006,500 entries in 334,343 folders,
by one thread of a Python program at a load of 36 to 65 on 30 processors,
took 380.5 s.
The wrapper's walk of eight threads took 45.6 and 47.9 s in two real adds of release `0.6.1-alpha.142`.
