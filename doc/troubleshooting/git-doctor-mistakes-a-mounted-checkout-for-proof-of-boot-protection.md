# Git doctor promises an automatic check of the hidden checkout directory

## Symptom

At 2026-12-13T11:32:41+00:00,
Codex saw the same result after two encrypted checkout boots.
In `0.6.1-alpha.95`,
`git monochromatic-git-policy-cli doctor` reported `zfs: boot-protection: finding: mount`
and said the unmounted check was “what the boot does before it attaches anything”.
The first boot attached the clone without the immutable flag.
The second attached it with the flag present.
The [guest results][guest] are unapproved.

## Root cause

The message at release commit `94556a7fd3` in
`package/git-policy/cli/src/the_programs_a_machine_start_runs_and_the_dataset_it_reads/`
came from `the_dataset_the_checkout_sits_on/underlay_entry_verdict.rs:72`.

```rust
// underlay_entry_verdict.rs:72, excerpt from the mounted branch
"verify the entry while the checkout is unmounted, which is what the boot does before it attaches anything"
```

The guest used the installed `zfs-mount.service` and a separate import and key provider.
A normal mount covers the directory before the Git gate runs.
The sweep needs that mount to reach the worktrees.
The match in `sweep_covered_entry.rs:130` under
`package/git-policy/cli/src/the_parts_that_run_as_root_and_the_scans_they_make/`
in `the_root_modes_that_attach_and_unmount_zfs_clones/` admits the mounted result.

```rust
// sweep_covered_entry.rs, why_the_entry_refuses_an_attach
UnderlayVerdict::Unprotected(UnprotectedReason::MountedOver) => None,
```

The unmounted result also contained advice the guest could not follow.
The owner branch in `underlay_entry_verdict.rs:81` inserted a space after the colon in the ownership argument.
GNU `chown` 9.12 exited 1 with `chown: invalid spec: '1000:'` in an isolated fixture.
The numeric filename and intended file both retained their original ownership.
The verdict knows the required user ID and has no saved group ID.

## Published fix at 2026-12-13T12:35:40+00:00

In `0.6.1-alpha.96`,
the mounted report names the check it cannot make.
When an unmounted entry has the wrong owner,
the new advice changes just the owner using `chown --no-dereference`.
Codex used that repair in the [guest][guest],
kept the group and inode,
restored the immutable flag and saw a passing result.
The mounted result returned after attachment.
This verification is unapproved.

## Verified workarounds

Follow [the unmounted check][protect] before mounting and after reimport,
restore or rollback.
In the guest,
`lsattr -d` showed the immutable attribute on the original empty folder.
From a second ZFS repository,
the same released program reported `finding: immutable`,
`finding: owner` and `pass` for the three corresponding states.
The account could rename the unprotected folder.
It could neither rename nor remove the protected one.

## What does not work

- Running the command from the empty folder fails at `git rev-parse`.
  The entry is no longer a Git checkout.
  A repository on ext4 did not print a ZFS route section either.
- A successful clone attachment says nothing about the hidden flag.
  Running `lsattr` on the mounted checkout reads the root of the checkout dataset.
- Do not infer the visible folder from a mount table row alone.
  In a private mount namespace,
  a nonrecursive bind of the parent hid the checkout.
  Both `findmnt --target` and `findmnt --mountpoint` still printed its ZFS row.
  The `mountpoint` command also returned success.
  GNU `stat` saw the ext4 parent's device and the original folder inode,
  and `lsattr` read its flag.
  In util-linux `2.42.4`,
  `sys-utils/mountpoint.c:161` searches the mount table by target path
  and `misc-utils/findmnt.c:286` calls `mnt_table_find_mountpoint`,
  which checks the target in `libmount/src/tab.c:1113`.
  A mount record and the path visible to a file operation can differ.

[guest]: ../../package/git-policy/cli/doc/zfs-startup-and-worktree-checks-on-the-current-kernel-2026-12-11.md
[protect]: ../runbook/zfs-checkout-migration-and-boot-setup.md#protect-the-covered-entry
