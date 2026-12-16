# Git refuses to remove a ZFS worktree when the staging folder inherits setgid

## Symptom on 2026-12-12T07:52:28+00:00

Codex saw `git worktree remove` stop at `staging-folder` in a disposable encrypted checkout.
The wrapper reported `cancelled` with no error number and suggested looking for a holder.
The clone still existed.
The checkout account's empty staging folder was still mode `2700`.
A search for an open file cannot change that mode.

## Cause

A directory under a cache with setgid can inherit that bit even when created with mode `0700`.
The unmount procedure requires a private directory.
The initial fix in `c78d45598a` covered a new directory.
An earlier failed attempt can leave an empty directory with exactly the same inherited bit.

At `25910d0490` the wrapper opens the directory relative to the cache,
checks the open directory's owner,
mode and contents,
and changes permissions through that descriptor.
Only an empty folder belonging to the effective user with mode `2700` qualifies for this repair.
The cache keeps its original permissions.
The normal staging checks still apply.
The refusal at this step now names the folder checks separately from a holder blocking an unmount.

## Verification on 2026-12-12T08:10:49+00:00

Run the controls from a checkout with the Git package's locked dependencies available.

```bash
# package/git-policy/cli
mise run //package/git-policy/cli:native:test:host -- staging_cleanup removal_staging_folder staged_unmount
```

- The controls in `1c41fc105f` reproduced the failure before the fix.
  In the encrypted guest an attached clone called `upgrade-in-place` had an empty folder owned by user 1000.
  Removal returned zero.
  Device and inode stayed `64:133` while mode changed from `2700` to `0700`.
  The other slots' protected identities and the interrupted add's binding kept their digests.
- A populated folder or extra permission bits do not meet the repair conditions.
  The test that creates a separate mount namespace got `unshare: unshare failed: Operation not permitted`
  in the unprivileged Kubernetes pod.
  The other 69 controls passed there.
  The same holder test passed separately on the workstation.
- Codex installed the [cache identity record](../runbook/zfs-checkout-migration-and-boot-setup.md)
  as root with mode `0644`.
  A different source was refused.
  Publishing again left the verified record intact.
  A detached add then reproduced the tracked file and the ignored cache file and ordinary removal succeeded.

## Recovery and limits

With an attached clone and the corrected wrapper,
repeat the original `git worktree remove` after checking for work to keep.
There is no need to relax the cache permissions.
Restarting the gate can leave a different state.
After a clean shutdown `legacy-cache` was unmounted.
Ordinary removal refused to decide that its unseen contents were safe to discard.
The wrapper kept the slot record.
That refusal does not verify the attached-clone retry.

The failure was in the wrapper's directory handling.
No upstream report was filed.
This is an unapproved guest record.
The workstation checkout was not migrated.
