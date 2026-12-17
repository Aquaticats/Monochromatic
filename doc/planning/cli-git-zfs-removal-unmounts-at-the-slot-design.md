# A removal unmounts the clone at its slot, so the checkout stays shared

Status:
proposed 2026-12-16T16:27:09-05:00 by the round answering issue 6992,
the owner's question "Why are we conflicting with Steam and can we avoid such conflicts?".
Unapproved and non-final.
It reverses part of
[the staging decision](../decision/cli-git-zfs-staging-under-cache.md)
and of
[the checkout propagation repair](../decision/cli-git-zfs-checkout-propagation-repair.md),
and it rests on
[the real-pool trial](cli-git-zfs-removal-under-a-shared-parent-real-pool-trial.md).

## What is wrong and how it is known

The boot unit makes the checkout's mount private
(`propagation_step.rs`,
`propagation_calls.rs`).
A removal moves the clone's mount to the staging folder under `~/.cache`
because the design requires a descriptor unmount and took moving the clone off its slot as the way to
keep it out of a path the account can change
([the worktree design](cli-git-zfs-worktree-design-proposal.md),
"Descriptor mount and unmount").
The kernel refuses `move_mount` when the moved mount's parent is shared
(`doc/planning/cli-git-zfs-measurements-owed-before-acceptance.md`,
item 3),
so the checkout's mount must be private for the move to pass.

Under a private parent a host unmount does not reach a copy that another mount namespace holds.
The real-pool trial shows this with a stand-in that has a user namespace of its own and a mount
namespace whose copies follow the host,
as Steam's container does:
under a private checkout the host unmount succeeds,
the stand-in's copy stays,
and `zfs destroy` answers `dataset is busy` until the stand-in ends.
Under a shared checkout,
and under a shared bind at `.claude/worktrees` below a private checkout,
the same unmount takes the idle copy away and `zfs destroy` succeeds.

## What the move to the staging place protects against, and what covers each

The records name these protections of moving the clone to the staging folder and unmounting there:

- **An unmount that resolves a path inside the account's tree.**
  The design forbids a path-based unmount on that tree because a link or a replaced component can
  steer it ([the clones document](cli-git-zfs-clones-mounted-under-the-checkout.md),
  "What the cloning itself needs from the handler").
  Covered by another route:
  the handler opens the slot's parent by the no-crossing walk and names the one validated slot
  component from a held descriptor with `umount2("/proc/self/fd/<parent fd>/<slot>", 0)`,
  the same shape the forced arm's way 8 uses from a recorded underlay handle
  (`recorded_handle.rs`).
  The mount table is read before and after the call,
  so a name the account swapped between the
  check and the call is reported rather than taken as the clone.
- **Acting on a mount that is not the clone.**
  The staging design checks the mount's identity before every call
  ([the staging design](cli-git-zfs-staging-under-cache-design.md),
  "The unmount call from staging").
  Covered by the checks already made before the unmount:
  `verify_the_slot` compares the mount id,
  the device,
  the inode,
  the canonical path,
  the source,
  the type,
  the root,
  the parent mount and the live dataset GUID,
  and the new pre-call and post-call reads of the slot's mount row repeat the mount id and source.
  The dataset is destroyed by the GUID the plan carries,
  so a different dataset under the same
  name is refused at the destroy as well.
- **A private bind whose unmount reaches no other namespace.**
  This is the property that causes the Steam conflict,
  so the new design gives it up on purpose.
  An unmount at the slot under a shared parent reaches the copies that follow the host,
  which is what the trial measured.
- **Holding the clone off its slot while snapshots are destroyed.**
  The staging folder is account-owned under `~/.cache`,
  so the accepted staging decision already
  gave up placement outside account-controlled trees
  ([staging decision](../decision/cli-git-zfs-staging-under-cache.md),
  "Decided defaults").
  The account can reach a staged clone as well as one at its slot;
  nothing unique is lost by unmounting at the slot,
  and an interrupted unmount leaves the clone at its
  slot where the existing slot state and recovery already read it.
- **The busy answer's move back.**
  With the clone still at its slot,
  a refused unmount leaves it there,
  so the checked reattach has nothing to move and the busy answer is the same refusal the removal
  reports today.

Therefore the move,
the bind,
the private propagation change and the staging folder's use in the
removal are dropped.
The wrapper's staging folder creation and cleanup stay while the claim machinery is still wired,
because a removal's receipt still names the folder it cleans.

## The propagation change

The checkout's mount is left shared as its parent `/home` is shared:
a ZFS mount made under a shared mount comes up shared
(the trial's `shared` and `worktrees` checkouts).
The boot step that made a shared checkout private becomes the step that makes a private checkout
shared,
so a checkout set up by an older build and still private changes over on the next root run
and at the next boot,
and the check that refused a shared checkout in `sweep_preconditions.rs` is
removed.
The step changes the checkout's own mount,
not the mounts beneath it.
An existing clone mount stays private until the next boot,
when it is unmounted,
or until one runbook command makes the subtree shared:
`sudo --non-interactive mount --make-rshared <checkout>`.

The alternative the brief names,
a shared bind at `.claude/worktrees` below a private checkout,
was tried in the trial and works for the copies as well.
It is not chosen:
it adds a second boot mount to create,
verify and audit under the checkout,
it would hide clones already mounted at the slots when the bind is made,
and it keeps the private-checkout mechanism that the same trial shows is unnecessary.
Leaving the checkout shared needs only the reversal of the propagation step.

## A worktree made while such a program runs

Under a shared parent,
a clone mounted at a slot propagates into the namespaces whose mounts follow
the host,
so a worktree added while Steam or another such program runs becomes visible inside that
program's container as well,
just as a worktree added before it was made was.
What follows:

- the program can read the worktree's files during its life,
  the same exposure this machine already accepts for every mount under a shared `/home`;
- when the removal unmounts the clone at its slot,
  the program's copy goes with it,
  so the program sees the worktree disappear and `zfs destroy` succeeds while it runs;
- a program whose namespace was made private on purpose keeps its copy,
  so the removal still stops on it,
  as the trial's `detached` cases show.

## A holder with an open file

The trial's `open` cases show that a file open through a copy in another namespace makes the
host's unmount at the slot refuse `target is busy` under both shared parents.
The removal therefore still stops on such a holder.
The copy is gone at the next unmount after the descriptor closes.

## The checks this change adds

- The propagation step makes a private checkout shared and proves the shared set on the same mount
  instance;
  a shared or shared-and-slave checkout is reported as already shared.
- `sweep_preconditions.rs` admits a shared checkout.
- The doctor's checkout propagation check passes a shared checkout and reports a private one with
  the one command that makes it shared.
- The unmount turn reads the slot's topmost mount row before the unmount,
  unmounts at the slot by
  the parent descriptor and the validated slot name,
  and reads the mount table after:
  the clone's mount id must be gone and the slot must not show the clone's source.
  A busy answer leaves the clone at its slot and is reported as the busy refusal.
- The slot's topmost mount must be the clone before the call;
  a stacked mount refuses without
  calling.
