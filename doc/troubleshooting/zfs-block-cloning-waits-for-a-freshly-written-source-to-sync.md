# Zfs block cloning waits for a freshly written source to sync

Note 2026-12-16T23:25:58-05:00:
`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` left the tree on 2026-11-23 in `f0f870e305`.

## Status

Moved on 2026-11-23 from the old handover,
verbatim;
not yet edited into a record of its own.

## What it costs on a busy disk

Measured by Claude on 2026-12-27T08:01:00-05:00 on the owner's computer,
with ZFS 2.4.5 and coreutils 9.12,
in `~/.cargo/build`,
each on a file of a few bytes written right before:

- `cp fresh copied`:
  139,472 ms.
- `cp --reflink=never fresh copied`:
  4 ms.
- `mv fresh moved`:
  4 ms.

One round,
because the first line took over two minutes.
A test of `chromapm` that copied two such files went from 58.6 s to 1.8 s when it moved them instead.

A clone of a block that is not on the disk yet waits for its transaction group to be written.
In `/proc/spl/kstat/zfs/<pool>/txgs` the groups of these minutes took 40 to 90 s each to write (`stime`),
and they read 6 to 14 GB while they did (`nread`).
In November the groups were quick,
so the same wait was 0.7 s at most.

`man 4 zfs` names the setting,
`zfs_bclone_wait_dirty`:
with 1,
the default,
a clone waits,
and "for small files this may be slower than simply copying the file";
with 0 it fails at once when a block is not written yet.
`cp` then copies the bytes,
which is what `--reflink=never` measures here.

Since 2026-12-27T21:21:28-05:00 it is 0 on the owner's computer,
now and at every start,
by `/etc/tmpfiles.d/zfs-bclone-wait-dirty.conf`,
which writes `w /sys/module/zfs/parameters/zfs_bclone_wait_dirty - - - - 0`
(the owner,
asked with the question tool,
chose "For good (Recommended)").
A line in `/etc/modprobe.d/zfs.conf` would need a new initramfs;
the file in `tmpfiles.d` does not.
Measured in the same minute,
with the disk mostly quiet,
`cp` of a file of a few bytes written just before:

- with 1:
  3765,
  76 and 26 ms,
  and a minute earlier 666,
  261 and 38 ms;
- with 0:
  27,
  1 and 1 ms,
  each copy the same bytes,
  and 834 ms for a fresh file of 40 MB.

What gives up when a clone answers `EAGAIN`
(read in OpenZFS 2.4.5,
`module/zfs/zfs_vnops.c` and `module/os/linux/zfs/zpl_file_range.c`,
and in the Git wrapper):
`copy_file_range` falls back to copying inside the module,
so `cp`,
`std::fs::copy` and `std::io::copy` copy the bytes.
`FICLONE` fails.
The wrapper's copy of ignored files and build folders copies the bytes after any refused clone
(`worktree_copy_stage_file_copying.rs`);
a worktree add that clones file by file (`worktree_clone_entry.rs`),
which runs only where the dataset cannot be cloned,
leaves the work to Git's own checkout.
To go back:
delete the file and write 1 to the parameter.

What to do in our own code and tests:
move a file that is no longer needed (`mv`,
`rename`),
or write it where it belongs in the first place.

## Moved from the old handover

From lines 42088 to 42095 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

`native:test:host` cannot run here without `cargo-nextest` on the checkout's `PATH`.
The coordinator read on the host:
`zfs_bclone_enabled` 1,
`feature@block_cloning` active,
`zfs_bclone_wait_dirty` 1.
OpenZFS `zfs-2.4.4` `module/zfs/zfs_vnops.c:1839` to `:1857` (read;
excerpt in `~/temp/agent/openzfs-bclone-wait-dirty-source-check-2026-11-19/keep/`):
(scratch,
deleted on 2026-11-27;
what this record uses from it is stated here) a block created in the current transaction
group makes `dmu_read_l0_bps` answer `EAGAIN`,
and with that setting the clone waits for the next group to sync and retries,
so a freshly written source waits and a synced one does not.
The review's sources were freshly written;
how much of its 1.2 s this explains is unmeasured,
and the run was steered with these lines.
The wrapper removed the step 3 worktree when the pass merged the branch (its landed-worktree removal),
so it was made again at the same path.

From lines 42101 to 42108 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

(363 turns) at `6c72f75b3e` (six commits;
that folder's `keep/report-from-summary.md`).
Measured against `main` built the same way,
alternating:
the clean-source add was 1.76 to 2.23 times `main` (about 90 per cent of it the one-thread per-file clone,
not the checks and not a wait);
after cloning the tracked files in parallel slices under the measured eight-worker ceiling,
0.51 to 1.57,
median 0.66.
`zfs_bclone_wait_dirty` measured:
a source rewritten within the transaction group costs at most about 0.7 s once (median +288 ms over a synced one).
The dirty-source add stays 0.98 to 1.59 times `main` (about +0.2 s:
the checks `main` skipped on ZFS);
two attempts reverted or priced out.
The `/proc` control now fails with the rule reverted (shown red here);
README,
plan step 3's guest-arm needs,
`SPEC.md`
and the `doctor` line corrected;
`cargo fmt` and oxlint lows dismissed as `main`'s.
The 27 GB of timing repositories
