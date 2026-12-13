# A refused ZFS removal unmounts the worktree on a later event

Codex reproduced this with the published `0.6.1-alpha.97` client,
the handler at `d2c1063856` and an enforcing `zed` profile on an encrypted disposable pool.
The candidate check is unapproved.
No workstation clone was involved.

## What the user sees

The ordinary command `git worktree remove .claude/worktrees/zed-later-check` exited with status 1.
It said “The root handler found another mount of the clone before its first mount call.”
The report named the other mount and said the clone stayed at its slot.
After the other process exited,
a history event about the clone parent unmounted that slot.
The dataset and its snapshot still existed.

## Reproduction at 2026-12-13T17:53:53+00:00

Give another process a private mount namespace containing the disposable clone.
Keep that process alive until after Git answers.
Confirm from both namespaces that both copies are private mounts of the same dataset.
Run an ordinary removal as the owning account.
Read the desired state on the clone and the receipt named by its numeric dataset identifier.
Let the private process exit and cause another event on the disposable parent.
Check the receipt again after the journal records the handler pass.

The root scan found mount 352 through task 8946.
The primary mount was 315.
The first receipt said `unmount` and `cancelled`.
The property `org.monochromatic:git-worktree-clone-mount-desired-state` still asked for `unmount`.
At 2026-12-13T17:54:07+00:00 the same request had a `done` receipt and no mount.
The remaining snapshot had identifier `8245027234289094228`.

## Cause and repair

The client reversed a busy unmount only when the handler had already moved the clone back from staging.
A refusal at the scan before the move returned the root report without changing the request.
A later pass was therefore still authorized to unmount the clone.
The [cancellation design][cancellation] requires reversal at that earlier scan too.

The new control at `1eaf4a9142` failed because the cancellation service received no request.
At `75e7f2e473` a verified `holder-held` answer on an ordinary removal requests a fresh mount
and preserves the original scan in the success and failure reports.
The control includes a forced refusal and a mismatched nonce.
The selected 47 tests passed.

## Guest check at 2026-12-13T18:00:32+00:00

The candidate client and the same handler repeated the case under confinement.
The private copy was held by a process under a different account.
The initial refusal kept its root scan and reported the new mount request.
The request already said `mount` before the other process exited.
It still said `mount` after a parent history event reached the handler.
The receipt and `findmnt` agreed on mount 315,
and the snapshot retained its original identifier `16113744441018792545`.
The fixture reused mount numbers from another test.
The dataset identity,
request and snapshot were checked separately within each run.

## Recovery and limits

Check the holder report and the current request.
For a standing removal the user wants to abandon,
run `git monochromatic-git-policy-cli cancel-worktree-removal <slot>` and verify the new receipt and mount.
Do not erase staging evidence to repair a request.
An [unseen private mount][private] can also cost a snapshot.
Cancellation cannot restore deleted snapshots.

This defect belongs to the Git wrapper.
There is no upstream filing.
Live cutover and the release check remain open.

[cancellation]: ../planning/cli-git-zfs-cancelled-or-interrupted-removal-and-cancel-command-design.md
[private]: git-zfs-removal-deletes-snapshots-while-a-private-copy-is-mounted.md
