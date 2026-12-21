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

[measure]: https://github.com/Aquaticats/Monochromatic/issues/7133#issuecomment-7899639124
[rules]: ../../package/git-policy/cli/README.md#what-it-does
[overwrite]: https://github.com/Aquaticats/Monochromatic/issues/7133#issuecomment-7899422794
[snapdir]: ../decision/cli-git-zfs-step-8-sweep-choices.md#what-hiding-comes-to-answered-2026-11-23
