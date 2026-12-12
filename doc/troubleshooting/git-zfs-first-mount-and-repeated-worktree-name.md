# A ZFS worktree stays locked after the clone is created

## Symptoms in the disposable checkout on 2026-12-12T07:29:41+00:00

Codex recorded these checks in a guest.
The record is unapproved.
The workstation still uses its shared home dataset.

On the published Git wrapper `0.6.1-alpha.70`,
`git worktree add --detach .claude/worktrees/event-test HEAD` stopped after the mount wait of 30000 ms.
The registration was locked,
the clone existed and the clone was unmounted.
The checkout and clone container were mounted and the boot gate had reported ready.

A second failure reached the same wait after an ordinary successful removal.
They need different evidence and remedies.

- On first use,
  the reconciliation service reported `step=identity-record` and
  “holds no identity for the `.claude/worktrees` parent folder”.
  The root-owned store existed and was empty.
- On reuse of `event-live`,
  the journal reported `step=identity-compare`.
  The slot had device and inode `62:280` and the retained record held `62:89`.
  The new clone was unmounted and the binding said `cloned`.
- Running `git monochromatic-git-policy-cli doctor` as the checkout account on the published build
  reported `zfs route: no check could be answered`.
  Its error named the root-owned configuration and user 1000.
  The root report could read it.

## Reproduce and distinguish the failures

Use only a disposable checkout with the [mount setup](../../doc/runbook/zfs-checkout-migration-and-boot-setup.md),
a functioning ZFS event daemon and a separate cache dataset for removal.
Run the wrapper from its ordinary executable path.
The handler path selects a different entry point.
From the main checkout,
record the clone dataset and the slot named in the add report.

```sh
# In the disposable checkout, run as the checkout account.
git monochromatic-git-policy-cli doctor
git worktree add --detach .claude/worktrees/event-test HEAD
git worktree list --porcelain
zfs list -t filesystem -o name,mounted,origin
journalctl --unit=reconcile-git-worktree-clone-mounts.service --boot
```

The first run used the real release with an empty store.
The pool history contained snapshot,
clone and set events 83 to 85 and the daemon had advanced through 85.
That alone cannot establish whether a handler ran.
An explicit reconciliation found the child and refused it at the missing parent.
The adoption command also refused the missing record and left the folder unchanged.
A separate probe failed a closing scan once and passed on retry.
Only a run that reaches the record check diagnoses this failure.

## Cause and repair

In `package/git-policy/cli/src/`,
the boot code in `boot_reconcile_mode.rs` at `6236893c13` went directly from completed prerequisites
to publishing the running sweep.
It never published the parent that the handler requires.
Tests had supplied the record themselves.
The configuration reader in `file_only_root_may_write.rs:174` selected
`read_file_only_root_may_write_owned_by(path, geteuid().as_raw())`,
which assigned the account's own user number to a file that belongs to root.

In `boot_reconcile_mode.rs:193` through `199` at `b270452fc6`,
the order is now

```rust
// package/git-policy/cli/src, boot_reconcile_mode.rs
let facts: BootFacts = complete(prepared, &reader, configuration.parent_dataset.as_str())
    .map_err(|refusal| return format!("{said}\n{}", refusal.message()))?;
record_or_check_the_parent(facts.checkout.as_path(), places.store.as_path())
    .map_err(|reason| return format!("{said}\n{reason}"))?;
let boot: String = facts.boot.clone();
readiness
    .publish(&record_of(&facts, SweepState::Running))
```

The boot service checks the same parent twice and publishes under root control before announcing readiness.
A changed parent or an unsafe store stops setup.
A reader creates nothing.
The live doctor now expects root ownership in `the_route_places.rs:142`.
The ownership controls failed with the old reader and passed with the new reader.
The absent store control failed until `31ab22d86f` added setup of the directory itself.

Reusing a name asks for a new folder.
Removal keeps the root identity of the prior folder.
The handler must reject a replacement.
In `add_route_run.rs:241` through `244`,
the fresh add checks this case while holding its claim and before creating a binding.
An existing binding takes the resume path.
Only a vacant name with no standing plan and no clone dataset can take ordinary Git's route.
A fresh name can still take the clone route.

## Verified recovery and controls

A guest on the rented host used a file-backed encrypted pool,
kernel `7.3.8-1-cachyos`,
ZFS module `2.4.5-1` and ZFS tools `2.4.4-1`.
The two kernel type descriptions and the ZFS binaries matched the workstation by SHA-256.
The outer Ubuntu kernel lacked the ZFS module's type information.
Its `record-checkout` refusal left the checkout record absent.
That machine alone could not run this test.

- Installing the boot repair and starting reconciliation with no store created it and attached the original child.
  Reloading kept the parent record's inode and digest.
  After checking the original request,
  origin and absence of edits,
  repeating the same add finished the locked registration with the original clone GUID.
  The Git file became a pointer.
  Both the tracked file and ignored build file matched the source by SHA-256.
  Ordinary removal then succeeded.
- With the published ownership checks repaired,
  the account could read the checkout record.
  Adding `event-live` from a fresh name attached through real ZFS history events.
  After removal,
  repeating that name on the intermediate build reproduced the different inode refusal.
- With `dde3419155`,
  the vacated `event-test` name took ordinary Git and copied both files.
  The parent,
  both old identities and the interrupted `event-live` binding kept their digests.
  Neither a populated slot nor a surviving unmounted dataset was accepted.
  Adding the fresh name `event-open` still mounted a clone and ordinary removal succeeded.

## What does not work

Creating an empty store or asking to adopt an absent record does not establish the parent.
Manually changing a root record to match a replacement would discard the evidence used for refusal.
A fresh name avoids the conflict but leaves any earlier interrupted add to be diagnosed separately.
No recovery of a mismatched live binding was attempted.
These failures belong to the wrapper.
There is no upstream filing for Git or OpenZFS.
