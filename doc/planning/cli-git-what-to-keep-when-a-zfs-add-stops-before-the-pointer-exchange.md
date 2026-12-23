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
preserve the clone,
snapshot,
registration and records.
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
nested file,
executable,
dangling link and named pipe.
An edit changed the result.
This check did not run the interruption suite in a ZFS guest.

The real ZFS adds alternated the existing recovery build,
the trial,
then the existing build.
The same installed root handler served them.
Every add returned a mounted clone with a pointer to the registration and the requested revision.
Wall times and the wrapper's mount and fill timings in seconds were as follows.

- Existing at `3659e075e3d` took 54.246 overall,
  26.653 mounting and 19.419 filling.
- Direct at the same revision took 134.585 overall,
  35.049 mounting and 79.210 filling.
- Existing at `0df7a33db53` took 293.790 overall,
  86.601 mounting and 115.971 filling across attempts.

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

Each nextest run alternated original,
direct,
original,
direct,
original.
The test required every result within a run to match the first digest.
Both runs passed.

- The first run took 17.846,
  4.274,
  4.363,
  3.469 and 4.342 seconds respectively.
  The direct walker took 0.24 to 0.98 times its adjacent controls.
- Reusing that binary on the same tree took 7.084,
  18.706,
  17.124,
  8.035 and 6.833 seconds respectively.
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

## Retain the first digest of copied Git files at 2026-12-21T14:11:21-05:00

Codex implemented and checked the change under the [automatic rollback decision][automatic].
The owner chose "Keep automatic rollback of untouched clones."
There is no separate acceptance of this implementation.

The private index and the registration live outside the clone.
The fill has no reason to edit the contents of the copied top-level `.git`.
In `241e540cc3c` the [tree walk][walk] records its descendants separately at mount.
It keeps that part across leave-outs and restore.
The working files still include the top-level entry itself,
nested repositories and ignored files.
Before rollback the live tree is read in full.
A previous record with a single digest still uses the previous byte order.
An older wrapper cannot match its single digest against the new pair and keeps the clone.

### Interrupted commands on an encrypted guest

A disposable libvirt guest reproduced data loss in [issue 7148][copied-draft].
Codex stopped the first add after creating its private index,
saved a draft under `.git` and stopped a repeated add after restore.
With retention disabled the next `git status` reported rollback and the draft was gone.
With retention restored the draft survived.
A separate working file still disappeared in the same sequence ([issue 7152][working-draft]).

The retry now checks both parts before it changes working files or writes a replacement record.
Rechecking an inventory previously moved the phase back to `cloned`,
so the first version of the check refused an exchange the add had already prepared.
The guest caught that regression at `trash-entry`.
Commit `9f189b1a127` preserves the mounted phase across both inventory writes.
An add interrupted before its first durable digest has no proof and stays intact.
This checks what changed between commands.
The walks do not make concurrent file writes atomic.

Codex checked the following on the checkout with that commit.

- The host nextest selection passed 343 tests including the source rules.
  Clippy passed.
- The guest nextest selection passed eight tests.
  Both kinds of draft prevented the retry from reaching restore,
  survived `status` and allowed ordinary rollback after removal of the draft.
  The other controls checked an overwrite of the same size,
  a new file,
  a changed clone identity,
  the exchange,
  interruptions throughout the add and retries after kills.
- With just the retry check disabled,
  the working draft test failed because the retry reached restore.
  Rebuilding with the check restored passed both draft cases and the phase interruptions again.

For [issue 7151][device],
replacing the guest pool left a parent record on the root disk naming device 58 while the new parent used 55.
The test setup now uses the explicit handover only when the mounted checkout starts empty
and only the device differs.
A fresh pool passed seven recovery cases with the old record present.
Putting the same stale record back with a repository present produced `ParentAlreadyRecorded`
and left the record unchanged.
No production identity check changed.
After [interruption of the shared daemon][shared],
Codex restarted the test guest,
imported its healthy test pool and finished the controls.
Teardown listed no remaining pool or mount.
The guest listing and disk directory check both confirmed removal.

### Ordinary add measurements

Codex used the installed `0.6.1-alpha.126` as the control,
the release build of `241e540cc3c` for the change,
the same root handler and the same source commit `e01f24040d4`.
Each add produced a pointer file at the chosen commit and finished relinking.
Each worktree was removed normally.
The sequence was control,
control,
change,
control,
change,
control.
The wrapper step records gave these elapsed seconds in that order.

- Complete adds took 78.554,
  74.363,
  19.407,
  23.535,
  22.880 and 65.555.
- `zfsMount` took 23.482,
  47.676,
  11.033,
  10.767,
  11.737 and 23.354.
- `zfsFill` took 40.407,
  12.284,
  3.609,
  8.298,
  5.326 and 27.380.
  That includes `zfsLeaveOuts` at 7.045,
  6.779,
  0.802,
  0.831,
  0.868 and 7.289.
  The corresponding `zfsRestore` times were 0.474,
  0.320,
  0.308,
  0.304,
  0.322 and 0.331.

The changed adds took 0.26 to 0.97 times each adjacent control.
Their fill times were 0.19 to 0.64 times the adjacent fill times.
The controls alone ranged from 23.535 to 78.554 seconds for the whole add
and 8.298 to 40.407 seconds for the fill.
The spread and changes in unrelated steps preclude a stable speedup estimate.
The measured change omits both repeated walks of the copied administration.
The initial walk and repeated working file checks still cost time.

[automatic]: ../decision/cli-git-automatic-rollback-of-an-untouched-mounted-clone.md
[copied-draft]: https://github.com/Aquaticats/Monochromatic/issues/7148
[working-draft]: https://github.com/Aquaticats/Monochromatic/issues/7152
[device]: https://github.com/Aquaticats/Monochromatic/issues/7151
[shared]: https://github.com/Aquaticats/Monochromatic/issues/7154

## Publication and first add at 2026-12-21T15:31:12-05:00

Codex ran the host checks and the interrupted guest cases.
The host selection passed 343 tests including 310 source checks.
The last change to the proof names passed 29 affected tests.
Clippy and the package lint passed.
The guest controls covered the lost drafts and a repeated interruption of recovery.
This release used the affected controls without repeating the whole container suite.
No separate acceptance of the release is recorded.

The [build][build127] and [publication][publish127] delivered `0.6.1-alpha.127` from `dc2cc709485`.
Codex matched the Linux x86-64 archive to its release checksum and verified the GitHub attestation.
The `native.install` task updated the toolchain at `4b82acfd4e7`.
After replacing the handler by rename,
the owner's binary and the root-owned mode `755` handler had identical SHA-256 digests.
The wrapper's doctor accepted the handler.
The installed wrapper created the worktree for mvm issue 194 with a pointer file and usable package links.
That run did not exercise an interruption.
Continue to preserve the original draft from issue 7134.

[build127]: https://github.com/Aquaticats/Monochromatic/actions/runs/50880907681
[publish127]: https://github.com/Aquaticats/Monochromatic/actions/runs/50881228834

## Interrupted fills and queued removals at 2026-12-21T17:36:31-05:00

Codex implemented and checked changes after Sonnet reviewed the release candidate.
The [decisions](../decision/ownership-of-mvm-git-pi-chromapm-and-the-shadows.md)
preserve automatic rollback of unchanged clones.
This record cites no owner acceptance of the candidate.

At `6f2dc063c7b` a second mount answer accepted a draft in copied Git data.
At `110a4ffd25a` the same nonce had to match its first record.
A prepared pointer proceeds to the exchange without another restore.
For `b9401eda721` Codex removed that last check in the test build.
The encrypted guest stopped with "the fill tree record for draft-after-pointer is missing".
After restoring the check,
the same case finished the exchange and retained the changed tracked file.
All nine selected guest cases passed on kernel `7.3.5-1-cachyos` with OpenZFS `2.4.4`.
This included both draft locations,
equal-size overwrites and the phase-by-phase interruptions.
Codex checked the pool and mounts were gone before destroying the guest.

For [the retry issue](https://github.com/Aquaticats/Monochromatic/issues/6387),
a rewind at `227fa4ed6ef` still led to a removal request.
A rewind after the handover returned `Done` at `6f2dc063c7b`.
The checks at `589cf7a4d16` and `f33b3fc0b41` kept the worktree in both cases.
At `f47ce1f7afa` a missing directory could be saved as a valid identity.
The fix at `8f4857795d5` requires creation times and uses the
[stable ZFS identifier](../decision/the-filesystem-identity-of-a-zfs-dataset-survives-a-reboot.md).
In the encrypted guest the registration was inode 2 on device 56.
After unmounting its dataset,
a new peer had both those numbers.
The remounted original was inode 2 on device 57 with its old filesystem identifier and creation time.
The peer differed on both fields.
The Linux selection passed 443 tests and both Clippy configurations.
The checkout and the default test directory are on ZFS.
Codex had incorrectly inferred that the host lacked Btrfs.
`findmnt --types btrfs` identified the separate `/mnt/encrypted` volume.
The selected ZFS-host run skipped its Btrfs-only arms.

Codex repeated the disposable ignored-draft measurement with the landing check in place.
The debug test used a real merge and alternated an empty process table with the live one.
The empty controls took 19.253 and 17.710 ms.
Live,
empty,
live,
empty,
live and empty took 42.783,
17.937,
42.125,
18.323,
44.893 and 18.600 ms.
The process count ranged from 987 to 988.
A live retry took 2.30 to 2.45 times the adjacent empty control,
adding 23.802 to 26.570 ms.
The ignored draft stayed byte-identical throughout.
These measurements do not estimate the cost of a complete production merge.

## Keep the original proof and isolate failures at 2026-12-22T01:47:13-05:00

Codex reproduced [loss of a draft on a retry][draft7162] in the encrypted guest.
The controlled add waited after capture,
a commit changed the source checkout before its snapshot,
and the test wrote a draft to the mounted working folder and the copied Git folder.
At `01c5096cb7e` the first read after retry returned `None`.
The retry had recorded the edited tree as its own evidence.
In `986d6e351f1` the retry carries forward the proof taken at first mount.
It compares against that proof before a held or ordinary retry and before fallback.
An additional old record is checked before rollback.
The corrected guest preserved both drafts.
Checking the existing proof also removes the need to capture a new digest on the ordinary refusal path.

The owner chose “Keep automatic rollback of untouched clones.
Retain the current scans and their cost while looking for a cheaper way to prove no files changed.”
A prepared exchange can still publish its pointer.
If proof is missing,
the wrapper keeps the clone.
Commands in a healthy checkout can continue,
including when they share the repository.
A direct target in the copied tree or its unfinished registration needs the recovery and stays protected.
See [the installed checks][installed131] for the release and [the rationale][faults131] for the rule.

## Removal after the mount arrives late at 2026-12-22T01:47:13-05:00

A real Pi add exceeded its wait for the mount.
The handler mounted the correct dataset while the binding still read `phase=cloned`.
On [issue 7170][late7170] the advised removal reached Git,
which refused to remove the wrapper's own locked registration.
Codex reproduced the refusal in `3438e629c89` after saving an untracked draft elsewhere.
In `7a36012cbec` the slot classifier accepts the exact mount for the recorded clone.
The managed removal still checks lineage and reads the mount again.
An unforced removal must keep the draft.
One force can pass the cleanliness check,
so first copy any wanted files elsewhere and verify the copy.

Codex checked all 79 selected slot and removal tests.
On a reused guest,
a branch left behind still named the commit of a different run and the tracked file held 30 bytes.
The retry tests recreate their own branches and start at the fixture commit.
The overwrite test now changes the actual bytes without changing length.
The guest passed both repeated capture cases,
the unforced refusal followed by a single forced removal and the same-length overwrite.
The correction has no recorded owner acceptance.

[draft7162]: https://github.com/Aquaticats/Monochromatic/issues/7162
[installed131]: ../../package/git-policy/cli/doc/checks-of-the-installed-merge-and-worktree-repairs-2026-12-21.md
[faults131]: ../philosophy/agents.md#what-a-fault-can-affect
[late7170]: https://github.com/Aquaticats/Monochromatic/issues/7170

## Folder lookups and upgrade of an old record at 2026-12-22T08:18:02-05:00

The owner chose “Keep automatic rollback of untouched clones.
Retain the current scans and their cost while looking for a cheaper way to prove no files changed.”
This check cites no owner acceptance of a speed change.

Codex reproduced a descriptor failure in `6259f1e6826`.
A walk with space for the root and its open child failed while duplicating the child's descriptor.
In `c0c5d7db4f4` the lookup borrows the existing descriptor.
The target folder stays open for its siblings.
The lookup reuses the path buffer and the digest writer reuses its entry buffer.
The check of a legacy record now feeds the whole tree and the copied Git fields from the same observations.
It returns the copied digest only if the whole tree still matches.
The mount,
excluded files and restore checkpoints all remain.

Codex checked the old field order independently in `9ff0aaadac6`.
The host selection passed 349 tests including the source checks.
The Btrfs case ran on Btrfs.
The encrypted guest passed all 11 selected tests including same-length edits,
missing evidence,
drafts under the copied Git folder and every interruption step.
The release review asked about the legacy conversion.
The main run also passed `a_legacy_fill_digest_still_checks_both_the_checkout_and_its_copied_git_files`,
which reads a legacy record,
adds a draft,
checks refusal and verifies the upgraded checkpoint still excludes that draft.

Codex compared the old walk with the new one in a release build using the same 647,781 entries.
All 15 results gave the same digest.
The warm controls took 2.707,
2.464 and 2.317 seconds.
The intervening trials took 2.216 and 2.209 seconds,
0.857 and 0.924 times the mean of their respective neighbors.
In the last comparison the unchanged arms ranged from 2.322 to 14.411 seconds.
A single pass over a warm directory cannot predict a complete add.

### Ordinary ZFS add at 2026-12-22T07:55:34-05:00

Codex ran detached adds of `8665a328303` on this machine with the installed `0.6.1-alpha.134` handler.
The reference was its matching client.
The trial used the release build of `210ef9aa957`,
merged at `d4d20ed732a`.
For each command Codex matched its PID,
start time,
ZFS route,
exit status,
mount,
Git pointer and checked out revision.
The consecutive references took 94.195 and 87.785 seconds.
Then came the trial,
reference,
trial and reference at 90.272,
34.617,
35.833 and 32.712 seconds respectively.

- The first trial took 1.475 times the mean of its neighbors,
  or 1.028 to 2.608 times each neighbor.
  Mount took 55.710,
  16.094 and 15.653 seconds respectively over the reference,
  trial and reference.
  Fill took 18.724,
  48.789 and 8.381 seconds over those same commands.
- The second trial took 1.064 times the mean of its neighbors,
  or 1.035 to 1.095 times each neighbor.
  Fill took 8.381,
  8.276 and 8.916 seconds.
  Proof took 0.428,
  0.356 and 0.436 seconds.

The evidence supports fewer open descriptors and one fewer traversal when upgrading a legacy record.
It does not establish a repeatable wall time improvement on a normal add.
No scan was dropped on that path.
All the comparison worktrees were removed without force.
A blocked unmount of a reference left its snapshots in place until the retry.
Continue looking for a cheaper check that detects a draft made at any checkpoint.

## A snapshot after each phase as the cheaper proof at 2026-12-22T22:26:05-05:00

Claude Code measured this.
Nobody has accepted it,
and nothing of it is built.

### Why the wait matters

In `.git/monochromatic-git-policy-cli-worktree-add-timing.jsonl` of this computer,
adds through ZFS took a median of 154 seconds over the 156 adds of `0.6.1-alpha.135`,
62 of them in the mount step.
With `0.6.1-alpha.136` two adds took 177 and 127 seconds,
63 and 85 of them in that step,
although the root handler had attached each clone within about six seconds.
`finish_mount` records every file of the tree in that step.

### The idea

`written@<snapshot>` is the space ZFS wrote to a dataset after that snapshot.
When it is zero after a pool sync,
nothing was written since.
So a snapshot taken when a phase ends could replace the walk over every file:
a later command asks ZFS for one number.
The earlier search set this aside because the account has no right to snapshot a clone.
The root handler mounts the clone and could take the snapshot in the same turn.

### What a guest showed

A Google Cloud guest with `zfs-2.2.2` programs,
module `2.4.1` and a clone of 50,001 files,
on a pool in a file with `atime=off`:

- The snapshot took 11 milliseconds,
  and the sync with the read took 10.
- The value was zero when nothing was done,
  after reading every file,
  after a remount,
  after an unmount and mount,
  and after an export and import of the pool.
- The value was above zero after each of these:
  the same bytes rewritten in place,
  other bytes of the same size,
  the same with the old times put back,
  one byte in a large file,
  a rename,
  a changed mode,
  an empty file,
  a file made and deleted,
  a folder,
  a link,
  an extended attribute,
  and a write through a memory map.
- Setting a user property left it at zero.

The same-size rewrite is what defeated the byte totals in [issue 7133][overwrite].

### What is not known

- Nobody measured it on this pool,
  which is busy,
  encrypted and far larger,
  where a pool sync can take long.
- The measurement did not cover a write that is still in memory when the snapshot is taken,
  or a process that holds a file open for writing across it.
- The wrapper writes to the clone between its phases,
  so each phase needs a snapshot of its own,
  or the later walk stays.
- A clone with snapshots needs them gone before its removal.
  The removal already destroys the hourly ones.
- With `atime=on` reading a file writes to the dataset.
- The root handler would get a new duty,
  which is for the owner to decide.

## The same on the owner's pool, and a comparison only after an interruption at 2026-12-22T22:58:25-05:00

The owner allowed the root handler to take and delete snapshots of a new clone
([answer](../decision/cli-git-automatic-rollback-of-an-untouched-mounted-clone.md)).
The measurement that answer asked for points to a way that needs no such snapshot.
Claude Code measured and proposes it.
It is not built.

### What the busy pool showed

A throwaway worktree on the encrypted pool,
with a load between 17 and 21 on 30 threads:

- Reading `written@<origin snapshot>` took 5 to 11 milliseconds and works for the account.
- In eight rounds a pool sync took 361 milliseconds to 24.3 seconds,
  with 1 second in the middle.
  The account may ask for it without root.
- A snapshot took 33 milliseconds to 7.3 seconds.
- Without a pool sync the value stayed zero right after a write.
  So a zero proves nothing before a sync.
- A page changed through a memory map and not written back stayed invisible after a pool sync in one of two tries.
  So the file system has to be synced before the pool.
- A draft written just before a snapshot is part of that snapshot.
  The value since that snapshot is zero,
  so a snapshot taken between two phases can hide a person's draft.
- `zfs diff` refuses,
  because it looks for `.zfs/shares` and `snapdir` is `disabled`.

### The proposal

A normal add records no tree at all.
Only a command that meets an interrupted add compares:

1.  It syncs the clone's file system and then the pool.
2.  When `written` since the origin snapshot is zero,
    nobody wrote anything,
    the add included,
    and the clone can go.
    That is the state right after the mount.
3.  Otherwise it makes a second clone of the same origin snapshot and has it mounted the way every clone is mounted.
    It walks both trees.
    A difference is the add's own when the add's records explain it:
    a path it leaves out,
    or a path the restore wrote,
    with the content of the commit.
    Any other difference is a person's work,
    and everything is kept as today.
4.  It removes the second clone.

The origin snapshot stands until the add ends,
and the rollback checks its identity already.
The walks cost what they cost today,
but only after an interruption.

### What this would change for safety

- Today the first record is read from the clone after its mount,
  so a draft written before that walk ends counts as the add's own.
  The origin snapshot is from before the mount,
  so such a draft would be found.
- The same holds for a draft written while the add leaves folders out or restores files.
- An unexplained difference keeps the tree.
  A record that is missing or cannot be read explains nothing,
  so it keeps the tree too.

A temporary host test at 2026-12-22T23:03:08-05:00 confirmed the first two points for the present code.
With a draft written before the first record,
and with one written during the fill,
`keep_only_the_fills_tree` allowed the rollback.
With one written after the last record it kept the tree.
No pool took part,
so no deletion was run.

## A write watch from before the proof through the unmount at 2026-12-23T04:47:44-05:00

Unapproved and non-final.
A file saved in the mounted clone after the comparison looked at its entry
and before the clone was unmounted was lost when the comparison had answered unchanged.
The previous section's two ideas need a permission or a mount the account does not have:

- The documented delegation grants `snapshot` only on the checkout dataset,
  and the clone container's grants are `create` and `mount` locally and `mount`,
  `userprop` and `destroy` on descendants.
  OpenZFS `zfs-2.4.4` `zfs_secpolicy_snapshot_perms` requires `snapshot` on the clone itself,
  so the account cannot snapshot the clone.
- Setting `readonly` on a clone requires the `readonly` delegated permission,
  which the account lacks.
  The root handler's attach uses fixed `MOUNT_ATTR_NOSUID | MOUNT_ATTR_NODEV` attributes
  and takes no read-only request,
  so the handler is unchanged.
- A user namespace cannot mount ZFS here:
  `zfs_domount` refuses a source outside the global zone
  (`module/os/linux/zfs/zfs_vfsops.c` at `zfs-2.4.4`),
  as the start-probe design records.

The repair instead arms an inotify watch on every folder of the clone before either proof reads it,
and keeps the watch alive through the unmount.
The watch reports changes in child files and folders through the folder that holds them.
After the unmount and before the destroy it reads the queue:
a write,
creation,
deletion,
move or metadata change keeps the tree,
mounts the clone again through the existing handler request,
records the changed path in `<slot>.kept-tree` when there is one,
and returns the kept-tree sentence naming the path or the reason.
The mask excludes opens,
reads and access-time updates.
`IN_UNMOUNT` and `IN_IGNORED` are ignored.
`IN_Q_OVERFLOW` alone is ignored because a change before the unmount queues before the unmount's own events
and the first events stay readable while later ones are dropped;
a temporary host probe with ten thousand watched folders showed the write events before the overflow.

The watch runs for the zero-written-space path and the legacy digest path as well as the fresh-copy comparison.
If the watch cannot be armed the tree is kept.
A clone with more folders than `fs.inotify.max_user_watches` allows cannot use the watch and is kept.

Host controls in `add_proof_writes_after_the_comparison_tests.rs` passed four tests:
a file saved after its entry was compared keeps the tree and names its path,
a new file does the same,
a change to the clone root names that reason,
and reading files keeps nothing.
A guest arm in `binary_zfs_add_guest_tests.rs` holds the recovery after the comparison,
saves a file before the unmount and expects the clone kept and mounted again.
That guest arm was not run here;
the owner runs it.
No root-handler change was made.
