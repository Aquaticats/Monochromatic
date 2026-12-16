# The original Git checkout stays writable after a ZFS unmount

Codex reproduced this migration error with OpenZFS `2.4.4-1` at 2026-12-13T16:35:07+00:00.
The tests used disposable guests.
The workstation checkout has not moved.
This record is open for owner review.

## Symptom

Changing the mount point of the mounted staging dataset succeeded.
The next `zfs mount` exited 1 with `cannot mount 'verify19/home/checkout': filesystem already mounted`.
After the checkout was unmounted,
`lsattr -d` showed the immutable flag on its directory.
The checkout account could still read the old `HEAD` and create a file under `.git`.
A user working there could change the wrong tree without noticing.
Mounting the copy again would hide those changes.

## Root cause

The migration covered the populated original directory.
An immutable directory protects its immediate entries.
The existing child directory `.git` was still writable.
The old guest check even ran Git from inside the original repository after the unmount.

OpenZFS could already have remounted the staging dataset at its new path.
In the guest's OpenZFS `2.4.4` source,
`lib/libzfs/libzfs_dataset.c` lines 1836 and 1891 surround the property change with mount handling.
`lib/libzfs/libzfs_changelist.c` lines 261 to 267 call `zfs_mount`.
The explicit mount's refusal is in `cmd/zfs/zfs_main.c` lines 7374 to 7391.
Neither ignoring that refusal nor removing the second mount protects the original directory.

## Verification

At 2026-12-13T16:42:22+00:00 a guest with an encrypted home dataset completed the
[corrected switch and rollback][move].
The original directory was owned by account 1000.
While unmounted,
the account could neither create `.git` in the empty directory nor reach the saved checkout.
After rollback,
the original directory had its original device and inode,
the linked worktree resolved at the original path and the home snapshot remained.
A read-only mount at staging exposed the file created only after the switch.

The standalone `migration` test takes a disposable guest with the boot layout,
the recorded checkout,
the installed root handler and a fresh migration pool name.
Run `layout` and `record` with the same driver on a prepared guest.
Install the verified release handler before `record`.
Keep a separate log directory for each command.
The guest must not contain a checkout anyone needs.

```bash
# doc/troubleshooting/git-zfs-migration-leaves-the-original-checkout-writable-while-unmounted.md
MVM_BACKEND=libvirt mise run //package/git-policy/cli:e2e:zfs-checkout-boot -- \
  migration --name "$guest" --log-dir "$logs"
```

Codex used the cached `cachyos-7.3.5-1-zfs-2.4.4` image without networking.
The installed boot units and decompressed kernel modules were copied to the recipe's expected paths.
The shell used the image's `lsof` and the supplied `jq` and `rsync`.
The executable matched Git release `0.6.1-alpha.97`.
The handler wrote the units and systemd read them back.
This check runs without a Rust test executable or a reboot.

- At 2026-12-13T16:44:15+00:00 the old switch failed the new empty-directory check.
  The listing included `.git` and the linked worktree.
- At 2026-12-13T16:46:49+00:00 the corrected path passed.
  The driver compared the whole copy with a checksum dry run,
  both Git registration files and the worktree list.
  It checked ignored data and uncommitted edits in both worktrees.
  The nested dataset was found and then detached before copying.
  Its own file was readable after reattachment.
  The boot configuration pointed back at the original checkout after rollback.
  Backups were outside this test.
- At 2026-12-13T16:47:28+00:00 the same checks accepted the recorded pair of directories,
  refused a hidden file,
  an empty replacement directory and changed permissions,
  then accepted the original pair again.
- At 2026-12-13T16:48:07+00:00 a fresh run with
  `STEP19_MIGRATION_UNMOUNTED_FAULT=the-flag-is-cleared` obtained the expected immutable finding.
  Reusing the guest refused the existing pool before installation.
  Pool and dataset IDs,
  hashes of the edited files and the loaded mount dependencies matched before and after refusal.

The fixture and checks live in `package/git-policy/cli/e2e/step-19-guest-arms/`.
Read `migration.ts`,
`migration-checkout-switch.ts` and `migration-unmounted-entry.ts` together.

## Check the written commands as the checkout account

At 2026-12-13T16:53:19+00:00 Codex exercised the runbook's copy,
switch and rollback commands in an offline guest with a dedicated account.
The fixture used its own paths and pool name.
The encrypted home had `acltype=posix`,
`xattr=sa`,
`normalization=formD` and `compression=zstd-3`.
The ordinary account ran Git and used noninteractive sudo for the privileged steps.
The tree included a hard link,
an access entry for another user,
ignored bytes and edits in both worktrees.

- An open file and a nonexistent target each stopped the holder check.
  Closing the file allowed a silent result for the real checkout.
- Changing ignored bytes while preserving the length and timestamp gave `>fc........ .ignored`.
  A second file in the destination gave `*deleting   .git/.copy-only` in the dry run.
  Reading it after the check proved it was still present.
  Restoring both inputs cleared the report.
- The mounted copy preserved the hard link and the other account's access.
  Rollback returned the original directory and linked files with their original inode numbers.
  The edit made on the copy survived.
  A write to its read-only mount failed with `Read-only file system`.
  The home snapshot remained.
- At 2026-12-13T16:54:10+00:00 the complete migration driver also passed with the stricter holder check.

The account test stopped at rollback.
The separate migration driver exercised the guest's boot configuration.

## Verified recovery

Keep the original in a root-only directory on the same dataset.
Exchange it atomically with a new empty directory and verify both recorded identities.
Set the immutable flag on the empty directory before mounting the copy.
Use the [migration runbook][move] for the commands,
backup requirements and rollback.
Preserving the original and the copy consumes space on the pool.
The separate copy can hold work that the original snapshot never saw.

## What does not work

Do not run the exchange a second time to recover from an interrupted command.
The same exchange reverses itself.
Inspect both identities and mount state first.
Never clear a populated directory to make this check pass.
Running `doctor` from the empty directory cannot find a Git repository.
Use another Git repository on the same ZFS filesystem for the unmounted check.

## Upstream filing

The error was in this repository's migration instructions and test.
The observed mount behavior agrees with the installed OpenZFS source.
There is no OpenZFS fix to request.

[move]: ../runbook/zfs-checkout-migration-and-boot-setup.md
