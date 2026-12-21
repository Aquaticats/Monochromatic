# What to keep when a ZFS add stops before the pointer exchange

## Choice after the ordinary add measurement at 2026-12-20T21:35:17-05:00

Codex filed [issue 7138](https://github.com/Aquaticats/Monochromatic/issues/7138)
after [measuring ordinary adds][measure] with the recovery for issue 7133.
The [owner chose automatic rollback](../decision/cli-git-automatic-rollback-of-an-untouched-mounted-clone.md).
The proposal records the reasoning at the time of the question.

The [recovery rules][rules] finish an exchange once the replacement Git pointer is ready.
Before that point a mounted clone can hold both a copy of the checkout's Git administration and a person's new files.
The wrapper records its own tree at mount,
after leave-outs and after restore so a later rollback can recognize it.
Codex measured 23.766 seconds between installed controls of 5.575 and 5.332 seconds after compilation ended.
These times cover the whole add.

### What must stay safe

Never hand Git the copied administration.
Keep a person's edits and verify the identities again under the slot claim.
A [same-size rewrite in a guest][overwrite] left the ZFS byte totals unchanged.
Reading those totals alone cannot justify deleting the clone.
The [snapshot decision][snapdir] disables snapshot browsing and `zfs diff` on the checkout and clones.
Codex checked both datasets with `zfs get snapdir`.
`zfs allow` on the clone container grants the account creation on the container,
mount on both it and descendants,
and destruction and user properties on descendants.
It gives no snapshot grant on the clones.
No permission or dataset setting changed.

### A fast add with explicit cleanup on an early interruption

Drop the routine scans.
When an add stops with a mounted clone before the exchange is ready,
preserve the clone, snapshot, registration and records.
Refuse Git in that worktree and print how to save files and remove it explicitly.
Let commands in other working folders proceed with a warning.
An untouched clone would also need explicit cleanup in this case.
Keep automatic cleanup before a mount and automatic completion once the exchange is ready.

### Automatic cleanup of an untouched mounted clone

Keep proving which trees are untouched.
The next wrapped command can remove an unchanged clone even after a stop in the middle of filling it.
Keep the checks while investigating a cheaper proof.
This retains the measured cost until such a proof passes the interruption controls.

Codex recommends explicit cleanup for the uncertain case.
Every successful add pays for automatic cleanup today,
while manual intervention is confined to an interrupted mounted add whose exchange is unprepared.
Verify the selected behavior at each interruption point on a real guest and repeat the interleaved timings.

## Searching for a cheaper proof at 2026-12-20T21:53:18-05:00

The owner chose to keep automatic rollback and the scans while the search continues.
This measurement cites no acceptance of a replacement.

### What the filesystem can tell us

Pi investigated OpenZFS `zfs-2.4.5`.
Codex checked the relevant source passages against the host's grants and the existing guest control.

- A dataset's byte totals can stay equal after an in-place write.
  The guest in [issue 7133][overwrite] showed this even after syncing the pool.
- Dataset write counters measure write calls and bytes.
  OpenZFS creates the statistics at mount and destroys them on teardown
  (`module/os/linux/zfs/zfs_vfsops.c:741,845` and `module/zfs/dataset_kstats.c:187-235`).
  They cannot attest to the same tree across a remount or establish that a rename never happened.
- `dsl_dataset_modified_since_snap` compares internal dataset state with a snapshot
  (`module/zfs/dsl_dataset.c:2940-2966`).
  The clone's origin predates the wrapper's own edits.
  There is no delegated snapshot on the clone after each phase.
  `ZFS_IOC_DIFF` also checks a permission the account lacks
  (`module/zfs/zfs_ioctl.c:1174-1184,7846-7849`).

### Reading metadata through the open directory

Codex made a detached experimental build with `native.build.release`.
The [tree walk][walk] normally reads each name through a path under `/proc/self/fd`.
The trial used `rustix::fs::statat` relative to the same open directory with `SYMLINK_NOFOLLOW`.
It kept all scans and the existing field widths and order.
The local checkout held 920,265 entries,
642,461 of them under `.git`,
counting hard links separately on the checkout filesystem and excluding worktrees.
These counts describe the checkout at measurement time.

All 14 selected Rust tests passed through `native.test.host` and nextest.
The trial's control compared the old record with a direct lookup of a directory,
nested file, executable, dangling link and named pipe.
An edit changed the result.
This check did not run the interruption suite in a ZFS guest.

The real ZFS adds alternated the existing recovery build, the trial, then the existing build.
The same installed root handler served them.
Every add returned a mounted clone with a pointer to the registration and the requested revision.
Wall times and the wrapper's mount and fill timings in seconds were as follows.

- Existing at `3659e075e3d` took 54.246 overall, 26.653 mounting and 19.419 filling.
- Direct at the same revision took 134.585 overall, 35.049 mounting and 79.210 filling.
- Existing at `0df7a33db53` took 293.790 overall, 86.601 mounting and 115.971 filling across attempts.

The direct run took 2.48 times the first control and 0.46 times the last.
The last control retried after a concurrent edit to `doc/handover/bash-prompt-to-replace-starship.md`.
Compilation overlapped the measurements.
The mount and fill steps include work besides the walks.
These runs establish no end-to-end saving from the direct lookup.

### The same files in both arms at 2026-12-20T21:55:59-05:00

Codex compared the original and direct walkers in the same unoptimized Rust test binary.
The fixture was the copied Git administration set aside by a disposable ZFS add.
`du` counted 642,479 entries with hard links counted separately.
The first attempt passed a path containing parent components and the folder check rejected it.
The test resolved the fixture path before starting the timer and kept the check.

Each nextest run alternated original, direct, original, direct, original.
The test required every result within a run to match the first digest.
Both runs passed.

- The first run took 17.846, 4.274, 4.363, 3.469 and 4.342 seconds respectively.
  The direct walker took 0.24 to 0.98 times its adjacent controls.
- Reusing that binary on the same tree took 7.084, 18.706, 17.124, 8.035 and 6.833 seconds respectively.
  The direct walker took 0.47 to 2.64 times its adjacent controls.

The measurements do not support adopting that lookup for speed.
Codex kept the existing scans and removed the temporary worktrees.
Neither the lookup nor a dataset counter replaced any part of the proof.
This comparison covers one saved directory tree and says nothing about the speed of the remaining checkout.

[walk]: ../../package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_proof_tree.rs
[measure]: https://github.com/Aquaticats/Monochromatic/issues/7133#issuecomment-7899639124
[rules]: ../../package/git-policy/cli/README.md#what-it-does
[overwrite]: https://github.com/Aquaticats/Monochromatic/issues/7133#issuecomment-7899422794
[snapdir]: ../decision/cli-git-zfs-step-8-sweep-choices.md#what-hiding-comes-to-answered-2026-11-23

## Bounding open directory handles at 2026-12-21T00:32:28-05:00

Codex checked the cost of holding sibling folders open during each scan.
The released `0.6.1-alpha.124` walk queued a descriptor for every subdirectory before visiting any of them.
A child process with five spare descriptors and six sibling directories failed with
`Too many open files (os error 24)` in the control at `550eebb9e25`.

The change in `14bb1e293fb` and `1631ceea6c3` queues names and file identities.
The existing `DirectoryChain` holds the shared ancestors it needs and handles deep paths one component at a time.
The scan checks device and inode when opening a queued directory and reuses the path buffer across siblings.
The order of entries and the recorded fields are unchanged.
All three scans remain enabled.

Codex ran the host selection through nextest.
The constrained scan matched the unconstrained proof.
A replaced directory was refused and an independently ordered fixture matched the format of existing records.
The final selection passed 20 tests.
The nested-subvolume control required a real Btrfs root and passed on the mounted Btrfs filesystem.
Clippy and the repository linter passed.

Codex transferred the fresh `native.test.archive` and the package manifest to a local disposable libvirt guest.
Nextest ran six selected recovery controls against the encrypted OpenZFS pool,
including a kill at each phase,
the exchange inside a copied slot,
the changed clone identity,
a new file and a same-size overwrite.
All passed.
The pool and guest were destroyed and the guest disk was gone.

This establishes a smaller descriptor requirement for wide folders.
It gives no wall-time comparison and does not replace the search for a cheaper proof.
No owner acceptance of a replacement is recorded.

## Published directory handling at 2026-12-21T00:46:57-05:00

Codex checked the [Git alpha.125 release][build125] and the [published archives][publish125].
The GNU x86-64 checksum,
asset digest and workflow attestation matched the release from `69f0f3a63bd`.
The `native.install` task moved the checkout lock at `88915cf63b0` and the global lock.
The installed executable matched the archive contents.
Codex updated the root handler under the [standing authorization][handler125],
compared the file before and after the rename and made no manual backup.
The root handler and account executable were byte-identical.
The doctor reported `zfs: handler-installation: pass`.

Codex applied `prlimit --nofile=1024:1024` to one detached worktree add.
The limit matches the service limit used as a reference by the directory-chain tests.
The running process's `/proc` limits confirmed both values.
The ZFS add completed in 77.124 seconds,
exchanged the copied administration for a pointer and returned the requested revision.
The link repair completed and the worktree launcher ran Node.
Normal removal cleared the registration,
binding,
dataset and origin snapshot.
The layout slot in issue 7134 stayed in place.

This single run checks the file limit.
It has no interleaved timing control and cannot establish a speed improvement.

[build125]: https://github.com/Aquaticats/Monochromatic/actions/runs/50736050251
[publish125]: https://github.com/Aquaticats/Monochromatic/actions/runs/50736263963
[handler125]: ../decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md
