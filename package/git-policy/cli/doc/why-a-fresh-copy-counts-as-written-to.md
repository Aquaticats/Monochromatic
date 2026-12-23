# Why a fresh ZFS copy counts as written to, and where the settle time goes

## Status

Unapproved and non-final.
Pi measured this in a disposable libvirt guest (`mvm --backend libvirt`) on 2026-12-23.
Nothing here changes the wrapper.
Open measurements are listed at the end of this page.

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

The clone mounts used the wrapper's `fsopen`,
`fsconfig`,
`fsmount` and
`move_mount` sequence with `MOUNT_ATTR_NOSUID | MOUNT_ATTR_NODEV`
(`attach_the_clone.rs`'s `ATTACH_FSMOUNT_ATTRIBUTES`).
`/proc/self/mountinfo` then showed `rw,nosuid,nodev,relatime` for the clone:
`opt/zfs` adds `relatime` to the VFS flags from the mount option,
and the clone gains `relatime=on` with source `temporary` while mounted.
The standard `mount -t zfs -o nosuid,nodev` showed the same `relatime`,
while an explicit `mount -o noatime` or a `MOUNT_ATTR_NOATIME` attach showed `noatime`.

The clone root was tested with one write watch on every folder
(a Python mirror of `WritesAfterTheComparison::watch_every_folder`),
with `sync -f` on the clone root (`syncfs`),
and with reads of every regular file,
including `.git/index`.

## What `written@<origin snapshot>` reported

Each reading followed `zpool sync rkpool`,
because before a sync the value can
stay at its old value.
The property was read with:

```sh
# guest shell, package/git-policy/cli/doc/why-a-fresh-copy-counts-as-written-to.md
zpool sync rkpool
zfs get -Hp -o value written@rkpool/clean@base rkpool/clones/c1
```

### A clean snapshot and a clone of it

With no synchronous write on the origin dataset before the snapshot:

```text
baseline clean clone
c1 written=0
```

Setting the add's two user properties on the clone,
mounting it with the
wrapper's attributes,
`syncfs`,
reading every file,
arming the watch on every
folder,
and unmounting each left the value at `0`:

```text
after properties written=0
289 40 0:58 / /var/lib/rk-w-fresh-copy/mnt/test rw,nosuid,nodev,relatime shared:256 - zfs rkpool/clones/c1 rw,xattr,posixacl,casesensitive
atime off inherited from rkpool
relatime on temporary
after mount written=0
after syncfs written=0
read_all_files files=2001 bytes=1262404
after read all written=0
watch_tree dirs=112 entries=2112
after watch written=0
after unmount written=0
```

The exact commands were
`zfs set org.monochromatic:git-worktree-clone-slot=c2 rkpool/clones/c1` and
`zfs set org.monochromatic:git-worktree-clone-mount-desired-state=v1:0123456789abcdef0123456789abcdef:mount rkpool/clones/c1`.
Before this run,
another clone of a clean snapshot also reported `0` after
mounting,
`sync -f`,
reads of every file,
and the watch,
and a fresh clone
created without any mount reported `0` after a sync.

### The two guesses, each switched on and off

The first guess was that the mounted clone's `relatime` option writes access
times although the pool has `atime=off`.
It did not,
because the clone's `atime` property was `off`.
The control was the same fixture with `zfs set atime=on rkpool/clones/c2`:

```text
atime-on clone after reading index written=90112
```

With `atime=off`,
reading every file and statting every entry left both the
file and folder access times unchanged and `written@...` at `0`.
With `atime=on`,
one read of a file changed its access time and made the value
`90112`.
So the access-time guess is not the cause on this pool;
it would be a cause if
an origin or clone ever had `atime=on`.

The second group of guesses was that the add itself writes before the proof:
setting the slot property,
mounting,
writing the mount-intent property,
`syncfs`,
reading the capture and proof,
the settle marker,
and the syncing
before the reading.
Each was run one at a time on the clean clone above and left the value at `0`.
The mount-intent property is the property the root handler reads;
it is stored
as dataset metadata and did not change `written@...` in this test.
The settle marker is written under the wrapper's record folder in the common
Git directory,
which is in the checkout dataset and not in the clone dataset.

### The cause found: the clone's ZIL header is zeroed at clone creation

The third cause was the clone's own creation from a snapshot whose dataset has
a non-zero intent log header.
OpenZFS `zfs-2.4.4` creates a clone with `dsl_dataset_create_sync` in
`module/zfs/dsl_dataset.c`.
When the origin is a snapshot,
`dsl_dataset_create_sync_dd` copies the
snapshot's root block pointer and then `dsl_dataset_create_sync` calls
`dsl_dataset_zero_zil`.
`dsl_dataset_zero_zil` writes a zero ZIL header and syncs the clone's dataset
when the snapshot's `os_zil_header` is not all zero.

In the guest,
a dataset with no synchronous write gave a clone whose root block
was still the snapshot's block:

```text
clean snapshot before any fsync
clean clone written@base=0
rootbp snapshot base:
Dataset rkpool/zcheckout@base [ZPL], ID 435, cr_txg 445, 196K, 7 objects, rootbp DVA[0]=<0:c0230000:1000> DVA[1]=<0:180012000:1000> [L0 DMU objset] fletcher4 uncompressed authenticated LE contiguous unique double size=1000L/1000P birth=442L/442P fill=7 cksum=...
rootbp clone zc1:
Dataset rkpool/clones/zc1 [ZPL], ID 441, cr_txg 446, 196K, 7 objects, rootbp DVA[0]=<0:c0230000:1000> DVA[1]=<0:180012000:1000> [L0 DMU objset] fletcher4 uncompressed authenticated LE contiguous unique double size=1000L/1000P birth=442L/442P fill=7 cksum=...
```

After 200 `fsync` calls on one file of the origin,
two snapshots and their clones
reported the following.
The snapshot's root block had birth `451`,
its own transaction group,
and the
clone's root block had birth `452`,
the clone's transaction group:

```text
== fsync a file on origin after base
fsynced /var/lib/rk-w-fresh-copy/zil-checkout/one.txt
after fsync clone written@after=8192
rootbp snapshot after:
Dataset rkpool/zcheckout@after [ZPL], ID 451, cr_txg 451, 196K, 7 objects, rootbp DVA[0]=<0:b18000:1000> DVA[1]=<0:180076000:1000> [L0 DMU objset] fletcher4 uncompressed authenticated LE contiguous unique double size=1000L/1000P birth=451L/451P fill=7 cksum=...
rootbp clone zc2:
Dataset rkpool/clones/zc2 [ZPL], ID 457, cr_txg 452, 196K, 7 objects, rootbp DVA[0]=<0:b2e000:1000> DVA[1]=<0:18008c000:1000> [L0 DMU objset] fletcher4 uncompressed authenticated LE contiguous unique double size=1000L/1000P birth=452L/452P fill=7 cksum=...
```

Two further `zpool sync` calls and a snapshot after them gave another clone with
`written=8192` and root block birth one transaction group after its snapshot
(`after two syncs clone written=8192`,
clone rootbp `birth=463L/463P`).
A normal buffered write without `fsync` followed by a snapshot also gave a clone
with `written=8192` (`after unsynced write clone written=8192`).
The clean run and this run used the same commands and the same dataset before
and after the `fsync`;
the only change was the presence of the intent log
header in the snapshot.
A person's write after the mount was a control,
not a cause:
`printf 'person work\n' > .../newfile.txt` followed by unmount and `zpool sync`
made the value `151552` on that clone.

This is a write ZFS makes while creating the clone,
before any file is written
by the add.
It is why a fresh copy that only the add has touched can report non-zero
`written@<snapshot>` even when no access time changed and no command wrote into
the mounted tree.

## What is still open

These measurements are not in this page yet and are being made next:

- the transaction group of the last change (root block birth through `zdb`),
  its cost,
  right and blind spots;
- `zfs diff` after unmount and while mounted,
  its cost,
  right and blind spots;
- the cost of `watch_every_folder` and of the fresh-copy comparison on a
  tree of a few hundred thousand files,
  and what each figure is made of;
- the one proposed change with its cost in safety and its control.
