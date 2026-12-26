# How a `du` total comes from the file system

This page records the capture behind the `du` total shortcut in `src/du_total.rs`,
the rule for which file systems count their own tree and what each rests on,
the small-file-system measurement of the two ways to count a folder,
the overlay probe,
and the GNU `du` size-text capture the unit tests hold.

Status:
unapproved and non-final.
The checks and measurements below were run on 2026-12-16 in the
`localhost/monochromatic/search-shadow-test:latest` container image
(GNU coreutils 9.12) with a small `tmpfs` mounted inside the container.
The container was bounded with `--memory=2g --cpus=2 --pids-limit=256`,
the lowest disk weight,
and `--cap-add=SYS_ADMIN --security-opt=seccomp=unconfined` so the mount was possible
inside the container's own namespace.
No workstation folder was walked.

## What the shortcut answers

The shortcut answers `du` only when all of these hold:

- the arguments ask for a summarized total (`-s` or `--summarize`);
- every option is one the shortcut reproduces:
  `-h` / `--human-readable`,
  `--si`,
  `-k`,
  `-m`,
  `-B` / `--block-size`,
  `-x` / `--one-file-system`,
  and `-P` / `--no-dereference`;
- every operand is an existing directory (not a file or a symbolic link),
  and no operand is repeated;
- at least one operand is the mount point of a whole file system whose type counts its own tree,
  or holds such a root below it unless `-x` was asked for;
- no mount below a file-system root operand (a whole mount or a bind mount of a subfolder) lies on a file system that is
  not itself a counting whole file system at or below that operand.

A folder whose device differs from its parent's but that is no mount point in `/proc/self/mountinfo` is no file-system
root;
a Btrfs subvolume is such a folder.
A mount whose own root field is not `/` is a bind mount of a subfolder and is no file-system root either.
A root operand that holds an uncounted mount below it is left to the real `du` as a whole;
it is not walked for that part alone,
because the root's `statvfs` used count already includes any blocks of the overlaid tree stored on the root's own
file system and adding a walk of the overlaid tree would count those blocks twice.
A folder that is no root but holds a counting whole mount below it walks its own entries and the entries of any
uncounted nested mount,
and adds only the used bytes of counting nested mounts.

Anything else returns to the real `du` unchanged.

## Which file systems count their own tree

A file system type counts its own tree when its `statvfs` `f_blocks - f_bfree` is the used bytes of the mounted tree,
not of a larger file system or pool shared with another tree.
The list in `src/du_total/mount_list.rs` holds only types verified from kernel source or measurement below;
every other type,
including `overlay`,
`fuse` and `fuse.*`,
`btrfs`,
`bcachefs` and an unknown type,
is walked.
No decision record asks the code to avoid file-system type names;
the earlier README sentence saying none is written was replaced by this list and its evidence.

Counting their own blocks:

- `tmpfs`:
  `mm/shmem.c` `shmem_statfs` (Linux v6.12 lines 3531-3553) sets `f_blocks` from the mount's own block limit
  and `f_bfree` from that minus its own used blocks.
  Measured on this workstation 2026-12-26:
  `stat -f` on `/run` (tmpfs) reported 8,083,470 blocks and 8,076,126 free.
- `ext2`,
  `ext3`,
  `ext4`:
  `fs/ext4/super.c` registers all three (`ext2_fs_type`,
  `ext3_fs_type`,
  `ext4_fs_type`)
  and `ext4_statfs` (lines 6796-6830) takes `f_blocks` from the superblock and `f_bfree` from its free-cluster counters.
  `fs/ext2/super.c` `ext2_statfs` (line 1410) does the same for ext2.
- `xfs`:
  `fs/xfs/xfs_super.c` `xfs_fs_statfs` (lines 819-890) sets `f_blocks` from `sb_dblocks` and `f_bfree` from
  the mount's `m_fdblocks` counter.
- `zfs`:
  OpenZFS `zfs-2.4.5` at commit `443d76f01410fe4e9365039b6950292a6a1d6119`,
  `module/os/linux/zfs/zfs_vfsops.c` `zfs_statvfs` (lines 983-1038),
  asks `dmu_objset_space` for the dataset's
  referenced and available bytes and sets `f_blocks = (refdbytes + availbytes) >> bshift` and
  `f_bfree = availbytes >> bshift`.
  `doc/decision/the-filesystem-identity-of-a-zfs-dataset-survives-a-reboot.md` records the same dataset-scoped
  `zfs_statvfs`.
- `f2fs`:
  `fs/f2fs/super.c` `f2fs_statfs` (line 1790) counts the mount's own segments and free blocks.
- `vfat`:
  `fs/fat/inode.c` `fat_statfs` (line 826) sets `f_blocks` from `max_cluster` and `f_bfree` from `free_clusters`;
  measured on `/boot` 2026-12-26:
  1,046,526 blocks and 1,010,729 free.
- `exfat`:
  `fs/exfat/super.c` `exfat_statfs` (line 64) counts the volume's clusters and used clusters.
- `ntfs3`:
  `fs/ntfs3/super.c` `ntfs_statfs` (line 662) reads the volume bitmap's total and free bits.
- `squashfs`:
  `fs/squashfs/super.c` `squashfs_statfs` (line 563) reports the image's own `bytes_used` and zero free.
- `erofs`:
  `fs/erofs/super.c` `erofs_statfs` (line 923) reports the image's `total_blocks` and zero free.
- `udf`:
  `fs/udf/super.c` `udf_statfs` (line 2398) reports the partition length and its free blocks.

Virtual file systems with no blocks of their own (their entries have zero allocated blocks,
so the answer is 0):

- `proc`:
  `fs/proc/inode.c` sets `.statfs = simple_statfs`,
  and `fs/libfs.c` `simple_statfs` (line 43) leaves all block counts zero;
  measured on `/proc` 2026-12-26:
  0 blocks and 0 free.
- `sysfs`,
  `cgroup`,
  `cgroup2`:
  kernfs mounts use `fs/kernfs/mount.c` `kernfs_statfs` (line 51),
  which calls `simple_statfs`;
  measured on `/sys`,
  `/sys/fs/cgroup` and `/sys/fs/cgroup/net_cls`:
  0 blocks and 0 free.
- `devpts`,
  `securityfs`,
  `debugfs`,
  `tracefs`,
  `configfs`,
  `pstore`,
  `bpf`,
  `fusectl`,
  `mqueue`,
  `autofs`,
  `binfmt_misc`:
  measured on this workstation on 2026-12-26,
  each reported 0 blocks and 0 free;
  `fs/autofs/inode.c` line 109 and `fs/binfmt_misc.c` line 962 set `.statfs = simple_statfs`.

The kernel source lines above are from Linus Torvalds's `linux` tree at tag `v6.12` unless named otherwise.

Not counting their own tree:

- `overlay`:
  `fs/overlayfs/super.c` `ovl_statfs` (lines 240-259) picks the overlay root's real upper or lower path and
  calls `vfs_statfs` on it,
  so `statvfs` reports that underlying file system's used bytes,
  not the merged tree's.
  Measured in a user and mount namespace on 2026-12-26 (the probe below):
  a tmpfs holding a 40 MB file and the overlay's lower and upper folders,
  whose merged tree holds one 1 MB file,
  made the old shortcut report 41005056 for the merged folder while the real `du -s -B1` reported 1003520.
- `fuse` and every `fuse.*` type (including `fuse.fuse-overlayfs`):
  `fs/fuse/inode.c` `fuse_statfs` (line 607) asks the userspace daemon for the `statfs` numbers,
  so a bind-like or overlay daemon reports its source file system's used bytes;
  measured on `/run/user/1000/psd/user-chromium` (type `fuse.fuse-overlayfs`) on 2026-12-26:
  1,616,694 blocks and 1,518,059 free,
  a source file system's figure,
  not the merged folder's.
  Unknown `fuse.*` names never match the list.
- `btrfs`:
  `fs/btrfs/super.c` `btrfs_statfs` (lines 1716-1800) takes `f_blocks` from `btrfs_super_total_bytes` and
  its used bytes from all of the file system's space info,
  so every subvolume reports the whole file system's blocks.
  A folder inside a Btrfs subvolume is not a mount point in `/proc/self/mountinfo` even when its device differs from
  its parent's,
  so the mount-point test alone excludes it;
  a mounted subvolume is excluded because `btrfs` is not on the list.
- `bcachefs`:
  `fs/bcachefs/fs.c` `bch2_statfs` (lines 1916-1941) takes `f_blocks` and `f_bfree` from the whole `bch_fs` usage,
  shared by its subvolumes,
  so it is not on the list.
- `ramfs`,
  `devtmpfs`,
  `efivarfs`,
  `hugetlbfs` without a spool limit and any other type:
  not verified as counting the mounted tree itself,
  so they are walked.

## Overlay probe

Measured on 2026-12-26 in a user and mount namespace with a tmpfs holding a 40 MB file and,
beside it,
the folders of an overlay whose merged tree holds one 1 MB file.
The built shadow answered as `du` on `PATH`:

```text
real du:   1003520	/tmp/du-overlay-probe-2026-12-26/m/merged
shadow du: 1003520	/tmp/du-overlay-probe-2026-12-26/m/merged
du is /tmp/du-overlay-probe-bin/du
tmpfs itself, real:   41005056	/tmp/du-overlay-probe-2026-12-26/m
tmpfs itself, shadow: 41005056	/tmp/du-overlay-probe-2026-12-26/m
```

The mount list showed `tmpfs` at the outer folder and `overlay` at `merged`.
The old shortcut had answered 41005056 for `merged` from the upper file system's `statvfs`.
With the list of counting types the overlay is walked,
so the shadow's line equals the real `du`'s 1003520 bytes,
and the tmpfs root holding the overlay below it is left to the real `du` as well.

## Small file system in a container

Measured with a 4 MiB `tmpfs` mounted at `/small-parent/inside` inside the container,
with one 1 MiB file on it and one small file on `/small-parent`,
and a stand-in real `du` that prints `WALKED` and exits 99 to prove the shortcut never starts it.

The root answered from the file system:

```text
$ PATH=/shadow-bin:/fakebin:/usr/bin:/bin du -s -B1 /small-parent/inside
1048576	/small-parent/inside
search-shadow: answered `du` from the file system instead of walking it: the size of the file system mounted at /small-parent/inside (1048576) came from the file system (statvfs), not from a walk of its files.
$ df -B1 --output=used /small-parent/inside
1048576
```

The folder that holds that root below it combined the walk of its own file system with the nested file system's
used bytes:

```text
$ PATH=/shadow-bin:/fakebin:/usr/bin:/bin du -s -B1 /small-parent
1049600	/small-parent
search-shadow: answered `du` from the file system instead of walking it: the size of the file system mounted at /small-parent/inside (1048576) came from the file system (statvfs), not from a walk of its files, and the remaining 1024 of /small-parent was walked on its own file system.
$ /usr/bin/du -sx -B1 /small-parent
1024	/small-parent
```

`1024 + 1048576 = 1049600`,
so the walked remainder plus the nested file system's used bytes is the answer.

A plain folder with no nested file-system root produced the real `du`'s own line byte for byte,
and an option the shortcut does not reproduce (`--apparent-size`) started the stand-in real `du` instead.

## The two ways to count can differ

Measured in the same container on a separate 8 MiB `tmpfs` mounted at `/mnt/t`,
with a 1 MiB file written on it and a second 1 MiB file written then unlinked while descriptor 9 still held it open:

```text
after a: walk=1048576 df=1048576
after unlinked open: walk=1048576 df=2097152
after close: walk=1048576 df=1048576
```

The walk sum came from `du -s -B1 /mnt/t`;
the file system's count came from `df -B1 --output=used /mnt/t`.
The file system's used count includes the one-megabyte file that was unlinked while still open,
which no walk can see.
Compression and blocks shared between copies are other reasons the two counts can differ on a file system that has
them.
The shortcut reports the file system's used bytes from `statvfs`:
`(f_blocks - f_bfree) * f_frsize`,
the same figure `df` shows in its Used column,
not the sum a walk of the entries would produce.

## Size-text capture from GNU `du`

Captured from `du (GNU coreutils) 9.12` inside the same container with `--apparent-size` over sparse files:

```text
0     h=[0]       B1=[0]        k=[0]
1     h=[1]       B1=[1]        k=[1]
999   h=[999]     B1=[999]      k=[1]
1023  h=[1023]    B1=[1023]     k=[1]
1024  h=[1.0K]    B1=[1024]     k=[1]
1025  h=[1.1K]    B1=[1025]     k=[2]
1536  h=[1.5K]    B1=[1536]     k=[2]
10240 h=[10K]     B1=[10240]    k=[10]
102400 h=[100K]   B1=[102400]   k=[100]
1048575 h=[1.0M]  B1=[1048575]  k=[1024]
1048576 h=[1.0M]  B1=[1048576]  k=[1024]
1048577 h=[1.1M]  B1=[1048577]  k=[1025]
1572864 h=[1.5M]  B1=[1572864]  k=[1536]
10485760 h=[10M]  B1=[10485760] k=[10240]
1073741823 h=[1.0G] B1=[1073741823] k=[1048576]
1073741824 h=[1.0G] B1=[1073741824] k=[1048576]
1099511627776 h=[1.0T] B1=[1099511627776] k=[1073741824]
```

The `--si` column without `-h` was captured separately:

```text
1000 si=[1.0k] 1024 si=[1.1k] 1536 si=[1.6k] 9999 si=[10k]
10000 si=[10k] 99999 si=[100k] 100000 si=[100k] 1500000 si=[1.5M]
```

The unit tests in `src/du_total/size_text_tests.rs` read these values.
