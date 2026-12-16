# When Git and Cargo may finish a managed ZFS worktree removal

## Decision on December 14, 2026

The owner answered both questions in the session on the Git wrapper and shadows.
The first answer at 23:34 UTC was “A.
Enable it for newly proven clones only.
Keep manual removal for old or ambiguous ones.”
The second answer was “A.
Retire a proven completed clone automatically.
Keep every other mount protected.”

## Git

After a merge the wrapper may remove a newly created managed clone automatically.
The add must have left creation evidence for that specific registration and clone.
Require the exact wrapper lock,
a live matching dataset and every ordinary automatic removal check.
Those checks include ignored files,
running programs,
held commits,
registration identity,
other worktrees and unfinished operations.
A user lock keeps the worktree.
A ZFS binding on its own cannot opt in a worktree created before this change.
A failure of proof keeps manual removal available.

The account runs the existing unforced managed removal.
That operation can destroy the clone and its own snapshots.
The root handler keeps its [mount and unmount duties](./cli-git-zfs-worktree-design.md).
No fallback may turn an unproved managed removal into ordinary Git deletion.

## Cargo

A successful Git removal can retire protection for the exact clone that Cargo saw mounted.
A missing path alone proves nothing.
Keep the protection if the evidence is missing,
stale or ambiguous,
if the filesystem is offline or if the path has been reused.
Do not forget any other mount.
The existing pin,
age and use checks still decide which compilers are eligible for retirement.

## Coordinating updates

The owner delegated implementation choices to Codex.
The changed record can now retire one entry while another writer has observed a mount that still needs protection.
An atomic rename alone can replace the other writer's new line.
Changing the file format would strand older readers.
Codex chose a nonblocking kernel lock on a stable sibling for this one record.
A competing writer reports that the update was skipped.
No process ID or stale lock removal is required.
Older writers remain outside this coordination.

## Evidence and verification

Two merges kept managed clones and a fresh successful ZFS add lacked the ordinary creation marker.
The [Cargo recovery record](../troubleshooting/cargo-cleanup-after-a-zfs-worktree-removal.md)
shows 177 blocked checks from one completed removal.
Codex reproduced the registration result and recorded the owner's authorization.
The two answers approve the behavior above.
They do not claim the implementation has passed verification.
