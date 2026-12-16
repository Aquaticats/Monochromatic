# Git wrapper 0.6.1-alpha.77 reports lost ZFS snapshots on a cancelled removal before any delete

## Symptom

On a disposable guest at 2026-12-12T14:19:26+00:00,
`git worktree remove --force --force` reported `snapshots were destroyed and cannot be restored.`
The clone had no snapshots of its own and the plan said `attempts=0`.
Repeating with one snapshot and later without a holder printed the same words.
The snapshot's name and GUID survived each refusal.
The cancellation command reported `No snapshot was destroyed.` The first report also said it kept the staging folder,
record and claim while reporting a missing claim directory.

## Root cause

Paths here are relative to `package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/`.
In the released source,
`cancelling_a_zfs_clone_removal/the_cancelled_removal.rs:88` inferred loss from how far the removal got.

```rust
// cancelling_a_zfs_clone_removal/the_cancelled_removal.rs
WhereItStopped::ByAScanBeforeADelete
| WhereItStopped::AtTheHeadDestroy
| WhereItStopped::TheForcedArmsFailure => false,
```

The report chose its first sentence in `cancelling_a_zfs_clone_removal/the_cancelled_removal.rs:220` from that answer,
even with an empty list of destroyed names.

```rust
// cancelling_a_zfs_clone_removal/the_cancelled_removal.rs
loss = if self.stop.destroyed_nothing() { "nothing was destroyed and every snapshot survives." } else { "snapshots were destroyed and cannot be restored." }
```

That explains the warning.
The retry also went through staged unmount recovery.
In the old implementation,
a clear staging folder with a current record returned `Finished` without reading the mount at the slot.
The controls reproduced that answer even with the clone mounted back at its slot.
That explains how Git could skip a new unmount and run into its own mount.
The released retry subsequently passed with a new unmount and a live slot.
The fresh unmount intent was in the pool history.
The last holder scan still named the previous attempt.
A scan with another nonce cannot identify a current holder.

## Verification at 2026-12-12T14:24:42+00:00

Codex ran `monochromatic-git-policy-cli-v0.6.1-alpha.77` in both the root handler and the Git client
on CachyOS with OpenZFS.
Use a disposable managed checkout with the root handler active.
The commands that remove worktrees can destroy data and two forces can end processes.
Only use them on expendable clones in a guest with no other users.
The read-only checks in that checkout for the test clone named `held-copy` were as follows.

```sh
# From the checkout root in the guest
clone="$(findmnt --noheadings --output SOURCE --mountpoint "$PWD/.claude/worktrees/held-copy")"
guid="$(zfs get -H -o value guid "$clone")"
zfs list -H -r -t snapshot -o name,guid "$clone"
cat ".git/monochromatic-git-policy-cli/clone-destruction-plans/$guid"
cat "/run/git-worktree-clone-mount-results/$guid.holder-scan"
cat "/run/git-worktree-clone-mount-results/$guid"
```

### Working cases

- Another account held a private mount copy.
  Ordinary removal and one force each stopped with exit 1 and a fresh matching `holder-held` answer.
  The root file named the namespace,
  its representative task and the separate mount.
  The task's working directory was `/`.
  The clone mount,
  datasets,
  trusted folder records,
  registrations and file hashes were unchanged.
- A fresh separate clone with its own snapshot and no holder removed successfully.
  Git reported the snapshot,
  clone and origin cleanup.
  The slot and registration were gone.

### Failing cases

- Neither the ordinary refusal nor `git monochromatic-git-policy-cli doctor` identified the task.
  The account could read the scan.
- With a bind below the private copy,
  two forces left both that copy and its child in place.
  The final receipt was a fresh mount answer under another nonce.
  The head refusal claimed snapshot loss even with zero delete attempts.
- With `@proof-before-structural-refusal` on the clone,
  the plan showed `planned` and the same GUID remained live.
  Two ordinary retries after the only private holder exited also stopped at the clone's own mount.
  No command in this sequence changed the files in either clone.

## Verified workaround for checking the report

After these self-cancellations,
`git monochromatic-git-policy-cli cancel-worktree-removal held-copy` reported the existing mount,
the retained plan and no loss.
It issued no new request in this state.
Cancellation can change the desired mount state on an active removal.
Use the read-only checks to inspect first.
They establish the identities still present and cannot restore anything already lost.

## What does not work

Retrying the old plan after the private namespace went away repeated the warning.
Reading a historical task number as evidence of who holds the mount now can implicate another process.

## Regression checks at 2026-12-12T15:12:00+00:00

Codex ran the old report on the new cases in `8c95e4a0c4`.
It reported loss before a delete and missed the supplied prior loss at another stop point.
Both cases passed with `81c8ec7041`.
A separate control in `34cd76a6fd` rejected an assurance about every snapshot.
An unmount rollback can leave the previous removal's plan for another command.
The new report in `c0e7fa032d` scopes the empty list to this attempt.

With `4ffe9c3e56` the old recovery also finished on a foreign or stacked mount and an unreadable table.
With `67607ce6d6` the ordinary route rechecks the clone after a rollback and the ambiguous cases refuse.
Of the 122 selected checks,
91 passed on OVH Kubernetes.
The pod's `unshare` reported `Operation not permitted` on the rest.
Codex matched the failed names to the 31 passing host cases.
`54e9552c79` also checked a subtree bind and a different filesystem with the same source.
Both refused.

The ordinary `holder-held` report formerly pointed to `doctor`,
which gathered no facts about this clone in the guest.
The controls in `e37ec83e88` caught both the missing details and the referral.
With `176286b91c` the 82 selected tests passed,
including omission of a missing or unrelated scan and the matching task.
The task named the namespace at scan time.
The message cannot establish a current holder.

## Candidate verification at 2026-12-12T15:16:29+00:00

The new empty-list control failed against the unscoped wording and passed on `c0e7fa032d`.
Kubernetes passed the 467 selected tests including source layout checks and both Clippy configurations.
The host passed the real namespace case `a_holder_makes_the_staged_unmount_busy_then_it_succeeds`
on that same source after the pod refused `unshare`.
The checks overlap with the targeted runs.
The Sonnet reviewer returned its weekly limit before a verdict at 2026-12-12T15:05:40+00:00.
There is no independent release verdict.

## Released guest verification at 2026-12-12T15:39:41+00:00

Codex ran `0.6.1-alpha.78` as both the Git client and the service.
The ordinary and single-force refusals named the root scan's process and namespace.
The two-force refusal at the busy head reported that this attempt destroyed no snapshots when the list was empty.
With a real snapshot it named the [actual loss][mounted].
An explicit cancellation also reported that loss.
After stopping the holder,
retry on the remounted slot completed,
naming both the earlier loss and the second snapshot destroyed on retry.
The checkout and control clone retained their GUIDs and contents.

[mounted]: git-zfs-removal-deletes-snapshots-while-a-private-copy-is-mounted.md

## Upstream filing

Nothing to add upstream.
The incorrect words come from this repository's wrapper.
The release remains unapproved.
