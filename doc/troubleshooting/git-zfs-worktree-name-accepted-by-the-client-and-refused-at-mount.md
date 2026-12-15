# Git wrapper 0.6.1-alpha.105 leaves a locked worktree when ZFS accepts a name the mount handler refuses

## Symptom at 2026-12-15T12:08:33+00:00

A worktree name containing an uppercase `T` stopped at the mount wait.
The Git wrapper reported `within 30000 milliseconds` and kept the request.
The registration was locked.
The binding said `phase=cloned`.
The dataset existed with no mount and no matching receipt.

The workstation had just rebooted.
The boot probe,
checkout identity and key checks passed.
ZED logged the Git handler's refusal at `step=clone-name`.
A new lowercase name mounted through the same running daemon.
A [reused name or missing parent record](git-zfs-first-mount-and-repeated-worktree-name.md)
can reach the same wait for different reasons.

## Check the evidence

Run from the main checkout.
Keep an unfinished worktree unused.
A mounted clone can still contain copied Git administration before the add finishes.

```sh
# Read the checkout and the event handler separately.
git worktree list --porcelain
git monochromatic-git-policy-cli doctor
sudo --non-interactive journalctl --boot --identifier=monochromatic-git-policy-cli _UID=0
```

Look for the affected dataset in the root handler's decision.
The boot service can report success without ever having handled that request.
An empty journal query alone cannot establish that a handler did not run.
See the [workstation boot record](../runbook/zfs-checkout-migration-and-boot-setup.md#after-the-boot).

## Cause

The add checked two different boundaries at different times.
The files cited here are under `package/git-policy/cli/src/` at `856769155d`.

The dataset character test in `add_slot_name_for_a_new_clone.rs:152` permits either case.

```rust
// making_and_mounting_a_worktree_clone/making_a_clone_of_a_worktree_with_zfs/add_slot_name_for_a_new_clone.rs
fn a_dataset_name_may_hold(character: char) -> bool {
    return character.is_ascii_alphanumeric()
        || character == '-'
        || character == '_'
        || character == '.'
        || character == ':'
        || character == ' ';
}
```

The handler in `sweep_clone_check.rs:94` accepts a smaller set for a mounted worktree.

```rust
// the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/sweep_clone_check.rs
let interior_hyphen: bool = *byte == b'-' && index > 0 && index + 1 < bytes.len();
let letter_or_digit: bool = byte.is_ascii_lowercase() || byte.is_ascii_digit();
```

The add in `alpha.105` could create the clone before the handler applied its rule.
In `a8872833b9` the client began using the handler's parser under the slot claim.
In `a_slot_that_already_has_a_root_record.rs:95` the client checks the full proposed name.

```rust
// the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/a_slot_that_already_has_a_root_record.rs
if let Err(refusal) = slot_of(&dataset, &route.container_dataset) {
```

In `792a37baf7` the diagnostic began reporting the actual budget.
The shared check in `probe_source_name.rs:37` keeps room for the boot probe's `@ready` suffix.
The parent and separating slash count toward the full dataset length.

```rust
// the_parts_that_run_as_root_and_the_scans_they_make/the_root_start_probe/probe_source_name.rs
const DATASET_BYTES_BEFORE_READY: usize = DATASET_NAME_BOUND - READY_SNAPSHOT_SUFFIX.len();
```

## Verification

Use a disposable checkout with the [ZFS route](../runbook/zfs-checkout-migration-and-boot-setup.md).
Use separate guests or fresh names for each release.
Repeating the same add after a failure exercises the old binding instead of a fresh add.

```sh
# In the disposable checkout with a clean commit and fresh destinations.
git worktree add --detach .claude/worktrees/releaseT2 HEAD
git worktree add --detach .claude/worktrees/lowercase-2 HEAD
git worktree list --porcelain
zfs list -t filesystem,snapshot -o name,guid,mounted,origin
```

Codex reproduced the refusal on `alpha.105` in an offline guest with OpenZFS `2.4.4-1`.
The workstation ran `2.4.5-1`.
The client built from `87f56d450f` ran against the guest's unchanged published handler.

- A fresh uppercase name reached ordinary Git with the requested spelling and no new clone or snapshot.
  A name with an underscore kept the caller's own Git lock and reason.
- A retry of the original failure stopped before another mount wait.
  The lock,
  pointer,
  binding and capture kept their digests.
  The unmounted clone kept its GUID,
  creation transaction and origin.
- An occupied directory kept its file.
  An existing unmounted dataset kept its GUID.
  The wrapper refused both adds.
- A legal lowercase name mounted and unmounted with matching receipts.
  The private origin disappeared on removal.
- OpenZFS accepted full names of 249,
  250 and 255 bytes and refused 256.
  The handler accepted 249.
  The client fell back at 250 and 255.
  At 256 the pool lookup failed and the add stopped before registration.
  The incorrect length explanation in the initial candidate failed a separate regression test.

## Recovery

For a new managed clone use a fresh lowercase name such as `release-2`.
The branch name is separate.
The fallback can take longer and occupy more space than a ZFS clone.

An incompatible name with an existing binding needs individual recovery.
Preserve its registration,
binding,
origin and clone until their identities and any work in them have been checked.
Changing the folder alone breaks the recorded identity.
Reloading the key or retrying a notification cannot change the name rule.
Forcing Git to delete a registration can strand the dataset.

Codex retired only the unfinished test created for this boot check.
The slot held just the saved pointer.
There was no index,
no mount in the checked namespaces,
no clone snapshot or dependent dataset and no root slot identity.
Codex matched both dataset GUIDs and creation transactions,
preserved the registration and records,
then removed the unused clone and its private origin individually.
Removing the pointer needed one force after unlocking because the index had never been created.
That procedure is specific to the observed test state.
The private evidence is under `~/.local/state/monochromatic-dev/shadow-reboot-20261215T120125Z/`.

## Upstream filing decision

The wrapper owns both checks.
Git and OpenZFS accepted the inputs they support.
The fix belongs here.
No upstream change or issue is needed.

The owner asked to fix the wrapper.
This record cites no owner review of the revision.
