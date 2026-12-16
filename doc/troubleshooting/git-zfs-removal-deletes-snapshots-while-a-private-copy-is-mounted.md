# ZFS removal deletes a snapshot while a private copy stays mounted

## Symptom

With Git `0.6.1-alpha.78` on both sides,
`git worktree remove --force --force` lost a snapshot of a managed clone.
A different account still had the clone mounted in its own mount namespace.
The root service had identified that copy.
The wrapper reported the lost snapshot accurately,
cancelled after the head destroy returned `EBUSY` and remounted the checkout.
Cancellation cannot bring the snapshot back.
Only disposable guest data was involved.

## Root cause

Both paths start in `package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves`.
At release commit `0077e3c33e`,
the handler accepted the result of planning how to end the holders.
A successful plan did not establish that the mounts had gone.

```rust
// removing_a_clone_the_kernel_will_not_release/the_holders_before_the_first_mount_call.rs
            Ok(_plan) => None,
```

Before each delete the Git process took a new reading as the caller.
It did not also require the root service's evidence for the unmount it had just accepted.

```rust
// proving_a_zfs_clone_may_be_removed/removal_completion_holder_scan.rs
    let scan = input
        .holders
        .holders_of(plan.facts.clone_dataset.as_str(), plan.facts.clone_guid)?;
```

The account's scan and the service's scan can disagree.
An incomplete read alone does not imply a holder.
The root scan had a positive match by dataset,
request and namespace.
The guest did not establish which read caused the caller to miss the mount.

## Verification at 2026-12-12T15:38:17+00:00

Codex tested a throwaway checkout in a CachyOS guest with OpenZFS.
Use the published client and service,
the checkout delegations from the setup runbook and an independent control clone.
In the disposable guest,
start an idle process as a different unprivileged account in its own private mount namespace.
Keep its working directory outside the clone.
Confirm its mount table still names the clone.
Save the GUIDs of the checkout,
the control,
the clone and a fresh snapshot of the clone.
Determine loss from the pool inventory by GUID and the plan,
independently of the command's exit and wording.

### Refusal and successful retry

- An ordinary removal while the other namespace held the clone refused and kept a fresh snapshot.
  The ordinary and single-force refusals each named the namespace and process on the earlier clone.
- With the holder stopped,
  retry removed the intended clone and its origin.
  It reported the prior loss and the snapshot deleted on retry.
  The checkout and control retained their identities and contents.
  The service kept the record needed to recognise a reused slot.
- A separate unheld clone with a snapshot completed its requested removal.

### Cases that lost a snapshot before refusal

- With a child mount below the private copy,
  the two-force command deleted `@proof-before-structural-refusal` at 2026-12-12T15:34:47+00:00.
  The service had named process `609` in namespace `4026532343`.
  The private mount and its child were still there after cancellation.
- Without a child mount or an open path inside the clone,
  the same command deleted `@plain-proof`.
  Process `1978` still had the copy.
  Both failures had matching root reports and no incomplete reads in those reports.

## Verified workaround

On this release keep the ordinary refusal,
close the private copy,
then retry with the intended inventory verified.
Avoid two forces while a copy is mounted.
Inspect any previous loss before cancelling or retrying.

## What does not work

A refusal for lack of a destroy delegation stopped the test before it could exercise snapshot deletion.
Codex restored the checkout and clone grants in the guest before the loss controls.
An empty snapshot list checks [the wording of a cancellation][words] only.

## Upstream filing

The wrapper chose to send a snapshot request.
No upstream defect is established.
## Candidate checks at 2026-12-12T16:16:26+00:00

The two-force idle copy control failed before `8a2111f3e6`.
It passed with both a complete scan and an unrelated incomplete read.
A scan with only an incomplete read still passed.
With a successful unmount receipt and no corresponding scan,
the test in `c00d9765ab` reached the fixture's snapshot requests.
Commit `a03e27f65d` stopped those requests and preserved the plan.
The file controls checked another request,
a different source and a service scan with only the expected slot.
The caller still takes its own fresh reading.
Commit `8531668aba` removed the claim that every cancellation followed a failed unmount.

## Released refusal and retry at 2026-12-12T16:55:14+00:00

Codex checked the x86-64 release `0.6.1-alpha.79` at both ends in a disposable encrypted guest.

- With a private mount in another process's namespace,
  ordinary and single-force removal refused.
  Two forces also refused,
  both with no mount below that copy and with a child mount.
  Each attempt left the clone,
  snapshot GUID,
  contents,
  registration,
  service record and mounts in place.
  The service recorded the holder under a new request.
- A `0.6.1-alpha.78` client and the new service also kept the copy.
  The old client's hint about the force count was inaccurate.
- The new client and an old service exercised the later guard.
  The unmount receipt matched the scan's request.
  The scan reported a remaining private holder and no incomplete reads.
  The client cancelled removal and a fresh mount receipt confirmed reattachment.
  The snapshot survived.
  The wrapper reported the missing claim directory.
  The [retention checks][retained] confirmed that the release leaves the folder and record without a claim.
- Once the private holder exited,
  ordinary removal succeeded.
  The wrapper named the two snapshots it removed.
  The clone,
  registration and removal plan were gone.
  The slot identity record remained.
  The check also reported 200 incomplete namespace reads.
  Incomplete reads alone do not prove a holder under the current policy.
  A separate clone with a snapshot and no private holder also passed.

The checks are unapproved.
Sonnet returned its weekly limit before giving a release verdict.
See the [unattended startup results][probe] for the separate boot failure.

[probe]: git-zfs-start-probe-timeout-reports-no-step.md
[retained]: ../../package/git-policy/cli/doc/wrapper-and-shadow-integration-after-the-encrypted-sweep-2026-12-11.md

[words]: git-zfs-removal-reports-snapshot-loss-before-any-delete.md
