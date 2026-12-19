# The filesystem identity of a ZFS dataset survives a reboot

## The decision

On Linux,
`fs-id` names a ZFS dataset `zfs-fsid_<number>`,
with the number the kernel reports as `f_fsid`,
and calls that identity stable.
Before this,
the same number was written `f-fsid_<number>` and called one that may change at the next reboot.

The owner asked on 2026-12-19:
"Can we make it more stable across reboots?
Should we?",
and then:
"No,
I mean the generated fs-id."
In the question tool the owner then chose "zfs-fsid from f_fsid (Recommended)",
whose text read:
"Same number as today,
written zfs-fsid_<number> and marked stable when statfs says the volume is ZFS."

Claude Code built it and checked it with the tests and the reboot test in "What a reboot did".

## Why it matters

`findmnt` prints no UUID for a ZFS dataset.
On the owner's computer `/`,
`/home`,
the checkout and every worktree are ZFS datasets,
so every path the repository works in was called one that may change at the next reboot.
No caller could keep such an identity past a reboot,
and `package/fs-id/core/src/host-evidence.ts` failed there.
It now prints `"source":"zfs-fsid","stable":true` there.

## Where the number comes from

OpenZFS `zfs-2.4.5`,
the release this computer runs,
at commit `443d76f01410fe4e9365039b6950292a6a1d6119`:

- [`zfs_statvfs`](https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/os/linux/zfs/zfs_vfsops.c#L1009-L1011) takes the number from the dataset:
  `fsid = dmu_objset_fsid_guid(zfsvfs->z_os);`,
  and [hands it out](https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/os/linux/zfs/zfs_vfsops.c#L1050-L1052) as `f_fsid`
  with the type `ZFS_SUPER_MAGIC`.
- [`dmu_objset_fsid_guid`](https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/dmu_objset.c#L2481-L2485) returns the dataset's `ds_fsid_guid`.
- A dataset [gets that number once](https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/dsl_dataset.c#L1202),
  when it is created:
  `dsphys->ds_fsid_guid = unique_create();`.
- Each time the dataset is opened,
  the number is [read back from the disk](https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/dsl_dataset.c#L757-L768):
  `ds->ds_fsid_guid = unique_insert(dsl_dataset_phys(ds)->ds_fsid_guid);`.
- [`unique_insert`](https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/unique.c#L76-L91) keeps a number unless it is zero,
  wider than [56 bits](https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/include/sys/unique.h#L37),
  or already held by another open dataset;
  then it draws a new one.
  A new number is [written back to the disk](https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/module/zfs/dsl_dataset.c#L2119-L2124):
  "in case we had to change ds_fsid_guid when we opened it,
  sync it out now".
- The type number is [`#define ZFS_SUPER_MAGIC 0x2fc12fc1`](https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/include/sys/fs/zfs.h#L1428).

## What a reboot did

Run 2026-12-19T03:01:40+00:00 in a throwaway virtual machine:
Ubuntu 24.04.5 LTS,
kernel `6.8.0-147-generic`,
`zfs-2.2.2-0ubuntu9.5`.
A pool on a file held datasets `a` and `b`,
and `clone`,
a clone of a snapshot of `a`.
After the reboot the pool was imported by hand,
two `tmpfs` were mounted first,
and the datasets were mounted in the reverse order.

```text
# stat --file-system --format='%i' and stat --format='%d', before and after the reboot
boot 911c5a5d-26fe-4286-ac6b-a8e8fb3ec0ab
reimported /fsidtest/a type=2fc12fc1 fsid=9979e8b900c1ddb3 dev=43
reimported /fsidtest/b type=2fc12fc1 fsid=3e2bf8310088aff9 dev=48
reimported /fsidtest/clone type=2fc12fc1 fsid=8bdbe5f40006dd26 dev=49
reimported /mnt/t1 type=1021994 fsid=645efb007bcb360d dev=50
boot 640e8149-d877-470a-92f9-38314112c91c
after-reboot /fsidtest/a type=2fc12fc1 fsid=9979e8b900c1ddb3 dev=50
after-reboot /fsidtest/b type=2fc12fc1 fsid=3e2bf8310088aff9 dev=49
after-reboot /fsidtest/clone type=2fc12fc1 fsid=8bdbe5f40006dd26 dev=48
after-reboot /mnt/t1 type=1021994 fsid=3530a35d7cd73e5 dev=51
```

The number of every dataset stayed.
The device numbers moved,
and a fresh `tmpfs` got a new number,
so the run could see a change.
Before the reboot the numbers also stayed through `zfs rename`,
`zfs rollback`,
and `zpool export` with `zpool import`,
and the clone had a number of its own.

## Limits

- The promise lives in OpenZFS code,
  not in its manual.
  The reboot ran OpenZFS 2.2.2;
  the source read is 2.4.5.
- A byte copy of a pool imported beside the original holds the same numbers.
  Whichever dataset is opened first keeps the number and the other gets a new one,
  so after a reboot the copy can hold the number of the original,
  as a disk copied with its UUID does.
- ZFS on macOS goes through `diskutil` like any other volume there;
  nobody has looked at what it answers.

## What was not chosen

- The `guid` property:
  the manual says it ["does not change over its entire lifetime"](https://github.com/openzfs/zfs/blob/443d76f01410fe4e9365039b6950292a6a1d6119/man/man7/zfsprops.7#L208-L215).
  It needs a `zfs` program on every call,
  fails where `zfs` is not installed,
  and a snapshot received into another pool keeps the same `guid`,
  so two copies would share one identity.
- Leaving ZFS as it was.

## Volumes that keep an identity that may change

- `tmpfs`,
  `/proc`,
  `/dev` and `/run` lose their contents at a reboot,
  so an identity for one boot is the honest answer.
- A FUSE mount has no UUID for `findmnt`
  and the `f_fsid` zero
  ([why](../troubleshooting/linux-statfs-gives-every-fuse-mount-the-filesystem-id-zero.md)).
  A name made of the mount source and the path would let another volume mounted later at the same path match,
  which this package exists to prevent.
- Nobody examined NFS,
  CIFS or overlayfs on Linux,
  or the volumes of macOS without a Volume UUID,
  for something stored on the volume.

## Other text that names a ZFS dataset

No other code in `package/` or `package-paused/` writes `f-fsid_` text
(`rg --files-with-matches --fixed-strings f-fsid` on 2026-12-19,
which finds only `package/fs-id`).
`doc/planning/cli-git-spawn-and-sync-reduction.md` describes records of the Git wrapper written that way,
but no code writes them.
