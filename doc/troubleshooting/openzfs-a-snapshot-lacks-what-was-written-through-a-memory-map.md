# OpenZFS 2.4.4 snapshots omit pages written through a shared mapping, so a new ZFS worktree starts them as zeros

**Written by Claude**.
Unapproved and non-final.
Done and checked:
read the OpenZFS `zfs-2.4.4` source at commit `71a9f9578616a90c3c14bb59629fb4d31bfd68d1`,
read Linux v6.12 `mm/msync.c` and `fs/sync.c`,
ran the three guest arms in a ZFS guest of `git-wrapper-zfs-worktree-tests.yml`,
and measured the ignored-build walk in this checkout read-only.
The repair is the decision that
[a build folder is copied at the first build of its package](../decision/a-build-folder-is-copied-at-the-first-build-of-its-package.md):
a new worktree holds no Cargo build folder at all,
so no file a linker wrote there reaches the worktree,
and the later copy reads the files themselves and not a snapshot.
Open:
the corrected measurement arm at commit `5d7a0dc` was not run again in a guest,
so the later rounds' `snapshot_holds_bytes=true` answers are not proven.

## Symptom

On 2026-12-31 a ZFS worktree add ran while the main checkout compiled.
In the source,
`package/ide/app/target/dylint/debug/build/rustix/<hash>/out/build_script_build`
was a 547,976-byte ELF program written at 23:30:30.284.
In the new worktree the same file had the same size and the same times,
and all 134 pages were zeros.
Cargo's fingerprint of that step,
written 7 milliseconds later with ordinary writes,
arrived whole,
so Cargo took the program for finished and tried to run it,
which failed with `cannot execute binary file`.
14 of 298 larger build files in that folder began with zeros.

The worktree add takes a ZFS snapshot of the checkout and clones it.
The file had been written through a shared memory map (`mmap` with `MAP_SHARED`),
and its dirty pages had not reached the dataset when the snapshot was taken.

## Root cause

A ZFS snapshot contains the state of the dataset's synced transaction groups,
not the dirty pages of the Linux page cache.

The snapshot request goes through these calls:

- [`zfs_ioc_snapshot` (`module/zfs/zfs_ioctl.c:3900`)][ioc-snapshot] handles the snapshot ioctl and calls
  [`dsl_dataset_snapshot` (`module/zfs/zfs_ioctl.c:3958`)][ioc-snapshot]:

  ```c
  // module/zfs/zfs_ioctl.c:3958
  error = dsl_dataset_snapshot(snaps, props, outnvl);
  ```

- [`dsl_dataset_snapshot` (`module/zfs/dsl_dataset.c:1937`)][dsl-snapshot] calls a sync task:

  ```c
  // module/zfs/dsl_dataset.c:1991-1993
  error = dsl_sync_task(firstname, dsl_dataset_snapshot_check,
      dsl_dataset_snapshot_sync, &ddsa,
      fnvlist_num_pairs(snaps) * 3, ZFS_SPACE_CHECK_NORMAL);
  ```

- [`dsl_sync_task_common` (`module/zfs/dsl_synctask.c:44`)][dsl-synctask] commits its transaction and waits for it:

  ```c
  // module/zfs/dsl_synctask.c:100-101
  } else
      txg_wait_synced(dp, dst.dst_txg);
  ```

  Nothing in this path asks the page cache to write dirty pages back.

A page written through a shared mapping stays dirty in the page cache until writeback calls `zfs_putpage`.
[`zfs_putpage` (`module/os/linux/zfs/zfs_vnops_os.c:3783`)][putpage-signature] is the page writeback callback,
and it puts a dirty page into the dataset with [`dmu_write` (`module/os/linux/zfs/zfs_vnops_os.c:3932`)][putpage-dmu]:

```c
// module/os/linux/zfs/zfs_vnops_os.c:3932-3933
dmu_write(zfsvfs->z_os, zp->z_id, pgoff, pglen, va, tx,
    DMU_READ_PREFETCH);
```

On a non-syncing writeback it logs the write and unlocks the page at once:

```c
// module/os/linux/zfs/zfs_vnops_os.c:3982
 *   for_sync:  0=unlock immediately; 1=unlock once on disk
```

```c
// module/os/linux/zfs/zfs_vnops_os.c:3996-4001
if (!for_sync) {
    /*
     * Async writeback is logged and written to the DMU, so page
     * can now be unlocked.
     */
    zfs_page_writeback_done(pp, 0);
```

The comment at [`module/os/linux/zfs/zfs_vnops_os.c:3952`][putpage-for-sync]
says `for_sync==TRUE` keeps the page locked until it is `definitely on disk (ie zil_commit() or spa_sync())`:

```c
// module/os/linux/zfs/zfs_vnops_os.c:3954-3959
 * for_sync indicates that this is a syncing writeback, that is, kernel
 * caller expects the data to be durably stored before being notified.
 * Often, but not always, the call was triggered by a userspace syncing
 * op (eg fsync(), msync(MS_SYNC)). For our purposes, for_sync==TRUE
 * means that that page should remain "locked" (in the writeback state)
 * until it is definitely on disk (ie zil_commit() or spa_sync()).
```

An ordinary `write(2)` does not wait for writeback either:
[`zfs_write` (`module/zfs/zfs_vnops.c:625`)][zfs-write] writes the bytes into the dataset through
[`dmu_write_uio_dbuf` (`module/zfs/zfs_vnops.c:906`)][zfs-write-dmu] and commits the transaction before it returns
([`dmu_tx_commit` (`module/zfs/zfs_vnops.c:1046`)][zfs-write-commit]):

```c
// module/zfs/zfs_vnops.c:906-907
error = dmu_write_uio_dbuf(sa_get_db(zp->z_sa_hdl),
    uio, nbytes, tx, dflags);
```

```c
// module/zfs/zfs_vnops.c:1046
dmu_tx_commit(tx);
```

That transaction is part of the transaction group whose sync the snapshot waits for,
so the ordinary-write control arrives whole,
while a shared mapping's dirty page is not in that transaction group at all.

`zfs_sync` is not a page-cache flush either.
[`zfs_sync` (`module/os/linux/zfs/zfs_vfsops.c:94`)][zfs-sync] returns `0` at once when `wait` is zero,
and with `wait` set only calls `zil_commit_flags(..., ZIL_COMMIT_NOW)`:

```c
// module/os/linux/zfs/zfs_vfsops.c:104-105
if (!wait)
    return (0);
```

```c
// module/os/linux/zfs/zfs_vfsops.c:116
err = zil_commit_flags(zfsvfs->z_log, 0, ZIL_COMMIT_NOW);
```

The `syncfs` path calls it through [`zpl_sync_fs` (`module/os/linux/zfs/zpl_super.c:200`)][zpl-sync-fs].
On Linux,
`syncfs` gets the page writeback from `sync_filesystem`,
[`fs/sync.c:25`][linux-sync-filesystem],
which writes out and waits upon all dirty data of the superblock:

```c
// fs/sync.c:25-30
/*
 * Write out and wait upon all dirty data associated with this
 * superblock.  Filesystem data as well as the underlying block
 * device.  Takes the superblock lock.
 */
int sync_filesystem(struct super_block *sb)
```

```c
// fs/sync.c:64-66
sync_inodes_sb(sb);
if (sb->s_op->sync_fs) {
    ret = sb->s_op->sync_fs(sb, 1);
```

What each repair candidate does on Linux and ZFS:

- `sync_file_range(fd, 0, 0, SYNC_FILE_RANGE_WRITE)` enters
  [`sync_file_range` (`fs/sync.c:228`)][linux-sync-file-range] with only `SYNC_FILE_RANGE_WRITE`:

  ```c
  // fs/sync.c:285-293
  if (flags & SYNC_FILE_RANGE_WRITE) {
      int sync_mode = WB_SYNC_NONE;

      if ((flags & SYNC_FILE_RANGE_WRITE_AND_WAIT) ==
               SYNC_FILE_RANGE_WRITE_AND_WAIT)
          sync_mode = WB_SYNC_ALL;

      ret = __filemap_fdatawrite_range(mapping, offset, endbyte,
                           sync_mode);
  ```

  ZFS's [`zpl_writepages` (`module/os/linux/zfs/zpl_file.c:581`)][zpl-writepages] then sets `for_sync` to false:

  ```c
  // module/os/linux/zfs/zpl_file.c:602-604
  boolean_t for_sync = (sync_mode == WB_SYNC_ALL);
  wbc->sync_mode = WB_SYNC_NONE;
  result = zpl_write_cache_pages(mapping, wbc, &for_sync);
  ```

  So `zfs_putpage` puts the pages into the dataset's current transaction and returns without waiting for disk.
  The snapshot's own `txg_wait_synced` then waits for that transaction group,
  so the snapshot holds the bytes without adding a disk write round.
- `msync(MS_ASYNC)` on Linux does not start I/O at all,
  [`mm/msync.c:19`][linux-msync-async]:

  ```c
  // mm/msync.c:21-23
   * MS_ASYNC does not start I/O (it used to, up to 2.5.67).
   * Nor does it marks the relevant pages dirty (it used to up to 2.6.17).
   * Now it doesn't do anything, since dirty pages are properly tracked.
  ```

  Only `MS_SYNC` calls `vfs_fsync_range`
  ([`mm/msync.c:92`][linux-msync-sync]):

  ```c
  // mm/msync.c:92-96
  if ((flags & MS_SYNC) && file &&
          (vma->vm_flags & VM_SHARED)) {
      get_file(file);
      mmap_read_unlock(mm);
      error = vfs_fsync_range(file, fstart, fend, 1);
  ```
- `fdatasync(fd)` reaches [`zpl_fsync` (`module/os/linux/zfs/zpl_file.c:119`)][zpl-fsync],
  which writes the dirty pages with `for_sync = 1` and then
  [`zfs_fsync` (`module/zfs/zfs_vnops.c:112`)][zfs-fsync] calls `zil_commit(...)`:

  ```c
  // module/os/linux/zfs/zpl_file.c:137-146
  if (filemap_range_has_page(inode->i_mapping, start, end)) {
      int for_sync = 1;
      struct writeback_control wbc = {
          .sync_mode = WB_SYNC_NONE,
          .nr_to_write = LONG_MAX,
          .range_start = start,
          .range_end = end,
      };
      error =
          zpl_write_cache_pages(inode->i_mapping, &wbc, &for_sync);
  ```

  ```c
  // module/zfs/zfs_vnops.c:120
  error = zil_commit(zfsvfs->z_log, zp->z_id);
  ```

  That waits for the file's data to reach stable storage:
  it pays a disk write round for each file.
- `syncfs(fd)` pays one filesystem-wide wait:
  `sync_filesystem` writes out and waits upon all dirty data of the superblock
  and calls `sync_fs(sb, 1)` ([`fs/sync.c:25`][linux-sync-filesystem]).

A `target` file written by a build tool through a mapping is therefore absent from the snapshot
until one of the calls that starts writeback has run.
The add already walks the checkout's folders for leave-outs,
but only after the snapshot:
[`package/git-policy/cli/SPEC.md:30796`][spec-steps] orders `zfsSnapshot`,
`zfsClone`,
`zfsMount` and `zfsFill`,
and `zfsLeaveOuts` is a nested step of `zfsFill`
([`package/git-policy/cli/SPEC.md:30816`][spec-steps]).
That walk lists every kept folder of the mounted clone,
not the source before the snapshot
([`package/git-policy/cli/doc/how-a-zfs-worktree-add-can-find-leave-outs-without-listing-every-folder-2026-12-26.md:14`][leave-outs-doc]).
So the add does not walk the source's ignored build folders before its snapshot.

## Verification

OpenZFS under test is `zfs-2.4.4` (module version `2.4.4-1`),
whose source is commit `71a9f9578616a90c3c14bb59629fb4d31bfd68d1`
and whose release tarball digest the recipe pins in
`package/zfs/request-to-openzfs-kernel-device/e2e/the-guest-and-openzfs-paths.ts`.
The guest runs on a GitHub Actions runner used as `this-machine`,
with the OpenZFS module and userspace the workflow builds
(`package/zfs/request-to-openzfs-kernel-device/e2e/README.md`).

The harness is two tests in the binary target's `zfs_add_guest` module,
in `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_add_guest_tests.rs`:

- `a_cargo_target_folder_written_before_the_add_snapshot_does_not_reach_the_worktree` creates an ignored 64 KiB file in a root Cargo `target` folder,
  writes all its bytes through a shared memory map without any sync,
  runs `git worktree add` for a new slot,
  and requires the target folder absent from the new worktree while a tracked file below another target folder stays.
- `a_plain_file_written_before_the_add_snapshot_arrives_whole_in_the_worktree` is the control:
  it writes the same bytes with `std::fs::write` before the same add and requires them whole.

The measurement arm `what_mends_a_file_written_before_the_add_snapshot` stood in the repository until this change,
at commit `7daf159913f265281bdccbd4f79900ad17ce073c` (`git show 7daf159913f265281bdccbd4f79900ad17ce073c:package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_add_guest_tests.rs`).
It wrote one file and 2,000 files of 500 KiB through shared mappings,
applied one candidate method before taking a snapshot and mounting a clone of it,
printed whether the clone held the bytes and how long the method took,
and printed the VM dirty settings it read from the guest.

The first guest run of the measurement arm was at commit `0a355d0`.
Its measured times and VM dirty settings were:

```text
# guest log of what_mends_a_file_written_before_the_add_snapshot at 0a355d0
MEASUREMENT mapped-mend vm dirty_expire_centisecs=3000
MEASUREMENT mapped-mend vm dirty_writeback_centisecs=500
MEASUREMENT mapped-mend method=sync_file_range files=1 file_bytes=512000 seconds=0.001 snapshot_holds_bytes=true
MEASUREMENT mapped-mend method=msync_MS_ASYNC files=1 file_bytes=512000 seconds=0.000 snapshot_holds_bytes=true
MEASUREMENT mapped-mend method=syncfs files=1 file_bytes=512000 seconds=0.003 snapshot_holds_bytes=true
MEASUREMENT mapped-mend method=fdatasync files=1 file_bytes=512000 seconds=0.003 snapshot_holds_bytes=true
MEASUREMENT mapped-mend method=sync_file_range files=2000 file_bytes=512000 seconds=3.500 snapshot_holds_bytes=true
MEASUREMENT mapped-mend method=msync_MS_ASYNC files=2000 file_bytes=512000 seconds=0.001 snapshot_holds_bytes=true
MEASUREMENT mapped-mend method=syncfs files=2000 file_bytes=512000 seconds=4.537 snapshot_holds_bytes=true
MEASUREMENT mapped-mend method=fdatasync files=2000 file_bytes=512000 seconds=7.047 snapshot_holds_bytes=true
```

Those `snapshot_holds_bytes` answers after `sync_file_range` are invalid:
`0a355d0` rewrote the same bytes every round,
so after the `sync_file_range` round the dataset already held the expected bytes
and the later rounds compared against them without their own new dirty pages reaching the dataset.
Commit `5d7a0dc` shifts every round's bytes by a non-zero amount modulo 255,
so every byte differs from the earlier round's;
that commit compiled but its guest measurement was not re-run,
because this session allowed exactly one GitHub workflow run.
The times above are valid for every method,
and only the `sync_file_range` `snapshot_holds_bytes=true` line is valid
(the first round starts from fresh zero files).

The add already walks the source's ignored folders only after its snapshot,
as the root cause names,
so the repair leaves Cargo build folders out of the snapshot's clone rather than syncing their files.
The listing cost measured on this computer on 2027-01-01 read-only,
in a `systemd-run` scope sized for the probe,
was:

```text
# python3 os.scandir walk of /home/user/Monochromatic
MEASUREMENT ignored-build-discovery target_roots=107 node_roots=286
MEASUREMENT ignored-build-walk set=cargo_target roots=107 files=36790 changed_within_2_minutes=0 seconds=2.610
MEASUREMENT ignored-build-walk set=node_modules roots=286 files=81354 changed_within_2_minutes=42 seconds=17.791
MEASUREMENT ignored-build-walk set=both roots=393 files=118147 changed_within_2_minutes=31 seconds=31.541
```

The walk followed no symbolic link,
pruned `.git` and `.claude`,
counted files whose modification time was within the two minutes before the walk,
and ran while the host was busy:
the harness reported memory 74 percent used
and disk `nvme0n1` 97 to 100 percent busy.

## Verified workarounds

In a worktree that already holds such files,
delete the one `target` folder that fails and build again.
On 2026-12-31 that mended `package/ide/app/target/dylint`.
It costs one build of that folder from nothing.

Each method below was run in the same guest against a snapshot of the checkout,
using the same 500 KiB files.
The exact times and `snapshot_holds_bytes` values are the measured lines in the Verification section.

- `sync_file_range(fd, 0, 0, SYNC_FILE_RANGE_WRITE)` on the file or files before the snapshot:
  the snapshot holds the bytes,
  and the call does not wait for a disk write round;
  `SYNC_FILE_RANGE_WRITE` alone only starts the writeback into the dataset,
  and the snapshot's existing `txg_wait_synced` does the rest.
  Tradeoffs:
  the caller must open each file and know which files can hold mapped writes before the snapshot;
  the call reports no write error without a `WAIT` flag;
  the Linux man page warns that it does not write file metadata,
  so it fits overwrites of bytes already in the file,
  and a file created or grown through another call still needs its metadata in the dataset.
- `syncfs(fd)` on the checkout before the snapshot:
  the source writes out and waits upon all dirty data of the superblock before the snapshot,
  with one call for the whole filesystem;
  the invalid guest check of it is noted in Verification.
  Tradeoffs:
  it waits for a filesystem write round,
  which the add avoids on purpose,
  and its measured time for 2,000 files is a wait on the pool's write cycle,
  not only on the caller's right to run.
- `fdatasync(fd)` on each file before the snapshot:
  the source writes each file's dirty pages with `for_sync = 1` and waits in `zil_commit`,
  so each call waits for that file's data to reach stable storage;
  the invalid guest check of it is noted in Verification.
  Tradeoffs:
  it pays a disk write round per file,
  and the measured time for 2,000 files shows that cost.

## What does not work

- `msync(MS_ASYNC)` on each mapping does not make the snapshot hold the bytes.
  Linux has made `MS_ASYNC` a no-op since 2.6.19
  ([`mm/msync.c:19`][linux-msync-async]),
  and unless `MS_SYNC` is passed,
  the kernel never calls `vfs_fsync_range` ([`mm/msync.c:92`][linux-msync-sync]).
  The single guest run printed `snapshot_holds_bytes=true` for it only because the test
  reused the earlier round's bytes (see Verification);
  with the fixed arm its check is not re-run.
- Waiting for the kernel's background writeback does not fit the add's timing:
  the guest's dirty settings printed in the Verification section name `dirty_expire_centisecs` (3,000,
  about 30 seconds) and `dirty_writeback_centisecs` (500,
  about 5 seconds),
  while the mapped-file proof fails,
  so the snapshot missed the pages.
- Walking the ignored build folders before the snapshot to find recent files is not free:
  the measured listing of the checkout's ignored build folders took 31.541 seconds
  for 118,147 files on this busy host,
  and the add does not do that walk at all before its snapshot.
- Nothing in the wrapper currently starts writeback of the checkout's dirty page cache
  between the user's write and the snapshot.

## Upstream filing decision

Nothing to file.
The snapshot describes OpenZFS's synced dataset state,
and Linux's page cache keeps dirty shared-mapping pages out of the dataset until writeback;
both are the documented behaviour of the two systems,
not a defect of OpenZFS.
The repair belongs in this repository's worktree add.
The `.out-of-scope/` folder has no exemption for OpenZFS or ZFS snapshots,
and nothing was sent to anybody.

[ioc-snapshot]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/zfs/zfs_ioctl.c#L3900-L3958
[dsl-snapshot]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/zfs/dsl_dataset.c#L1937-L1993
[dsl-synctask]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/zfs/dsl_synctask.c#L44-L101
[putpage-signature]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/os/linux/zfs/zfs_vnops_os.c#L3783-L3785
[putpage-dmu]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/os/linux/zfs/zfs_vnops_os.c#L3928-L3935
[putpage-for-sync]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/os/linux/zfs/zfs_vnops_os.c#L3952-L4002
[zfs-write]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/zfs/zfs_vnops.c#L625-L627
[zfs-write-dmu]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/zfs/zfs_vnops.c#L902-L908
[zfs-write-commit]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/zfs/zfs_vnops.c#L1042-L1046
[zfs-sync]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/os/linux/zfs/zfs_vfsops.c#L94-L118
[zpl-sync-fs]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/os/linux/zfs/zpl_super.c#L164-L208
[zpl-writepages]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/os/linux/zfs/zpl_file.c#L581-L604
[zpl-fsync]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/os/linux/zfs/zpl_file.c#L119-L146
[zfs-fsync]: https://github.com/openzfs/zfs/blob/71a9f9578616a90c3c14bb59629fb4d31bfd68d1/module/zfs/zfs_vnops.c#L112-L124
[linux-msync-async]: https://github.com/torvalds/linux/blob/adc218676eef25575469234709c2d87185ca223a/mm/msync.c#L19-L30
[linux-msync-sync]: https://github.com/torvalds/linux/blob/adc218676eef25575469234709c2d87185ca223a/mm/msync.c#L92-L96
[linux-sync-filesystem]: https://github.com/torvalds/linux/blob/adc218676eef25575469234709c2d87185ca223a/fs/sync.c#L25-L67
[linux-sync-file-range]: https://github.com/torvalds/linux/blob/adc218676eef25575469234709c2d87185ca223a/fs/sync.c#L275-L293
[spec-steps]: ../../package/git-policy/cli/SPEC.md
[leave-outs-doc]: ../../package/git-policy/cli/doc/how-a-zfs-worktree-add-can-find-leave-outs-without-listing-every-folder-2026-12-26.md
