# Git 0.6.1-alpha.72 suggests releasing a holder when ZFS denies clone removal

## Symptom

On 2026-12-12T10:29:18+00:00,
Codex ran `git worktree remove` as the account with just the grants an add needs.
After unmounting the clone,
`monochromatic-git-policy-cli` said “the head destroy of this clone did not take it (errno 1)”
and “release what holds the clone and run the removal again”.
The registration remained but its worktree was no longer mounted.
This record is unapproved.

## Root cause

At release commit `970a3037e5`,
the removal kept the kernel's answer alongside the remaining names.
In the following extracts the files are under
`package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/`
in `proving_a_zfs_clone_may_be_removed`.

```rust
// removal_completion_head_present.rs:313
return Err(and_the_write(RemovalStop::TheHeadDestroyWasRefused {
    errno: head.errno,
    names: the_states_of(&plan, left.as_slice()),
}));
```

The message passed on the number but gave the same advice regardless of its meaning.
In `the_head_destroy_stop_sentences.rs:34` the advice was part of the format string.

```text
# the_head_destroy_stop_sentences.rs:34 (excerpt)
Ways forward: release what holds the clone and run the removal again, which adopts the plan and destroys nothing twice.
```

## Verification

Codex checked the mount table,
the ZFS delegation,
the snapshot and clone GUIDs,
the binding and the root records in an isolated encrypted guest.
The clone was unmounted and kept its GUID.
The slot had its original device and inode.
The registration and the removal plan remained.

## Permission check on 2026-12-12T11:29:46+00:00

With only descendant `destroy` withdrawn from the clone container,
the candidate at `2348ce3d18` stopped with status 1.
It named the permission denial,
the delegation check in `doctor`,
both grants,
the system access rules and the preserved plan.
The same clone GUID and origin GUID remained after unmount.
The plan remained and the checkout hashes matched.
The [outer VM restarted the test kernel][upgrade] before the follow-up command.

## Recovery with the published wrapper on 2026-12-12T11:47:01+00:00

Codex repeated the denial using the Linux x86-64 binary of `0.6.1-alpha.73`.
Doctor named just the missing descendant `destroy` grant and the plan digest stayed the same.
After restoring that grant the same unprivileged account resumed the removal.
The clone,
origin,
plan and registration were gone.
The checkout files still matched.

[upgrade]: unattended-upgrade-restarts-a-test-kernel-without-its-virtiofs-server.md

## Verified workarounds

Run `git monochromatic-git-policy-cli doctor` as the account that removes the worktree.
In this guest the administrator added only the reported descendant `destroy` grant to the clone container.
The same removal then removed the clone,
the registration and the plan.
It left the [checkout snapshot][origin] for which the account still lacked permission.
With the full delegation,
a new add and removal reclaimed their own clone and snapshot.

## What does not work

A permission error alone does not identify a holder.
Do not discard the plan to get past it.
The permission grants apply to the disposable datasets in this check.
Codex made no delegation change on the workstation.

[origin]: git-zfs-worktree-commands-leave-a-recoverable-origin-snapshot.md
