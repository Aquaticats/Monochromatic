# Checking interrupted ZFS adds on a real guest

## Coverage at 2026-12-20T23:54:40-05:00

Codex exercised the wrapper from `main` on an encrypted ZFS pool inside a disposable local `mvm` guest.
This was the release check for the interrupted adds in issues 7133 and 7134.
The guest used Linux `7.3.5-1-cachyos` and OpenZFS `2.4.4-1`.
It was a local libvirt run.
It gives no evidence about Beam provisioning in issue 7038.

The [guest recipe][recipe] built the wrapper from the checkout snapshot with `test-only-switches`.
The `zfs-add-arm` run printed 23 passes,
including three tests that printed `UNRUN` because they need separate invocations.
Codex checked the test names and ran each of those invocations separately.

- The checkout tests rolled back stopped adds,
  completed the exchange in a copied slot and preserved a changed clone identity,
  a new file and a same-size overwrite.
- For issue 7130 Codex recreated the guest pool before each isolated nextest invocation.
  Both `a_dirty_checkout_is_restored_to_the_commit_the_add_asks_for` and
  `a_full_pool_at_the_snapshot_leaves_the_claim_the_slot_and_the_registration` passed first on a fresh pool.
  The managed checkout's shared mount check remains in force.
- The separate account run initially refused the change from root to the account.
  The fixture had changed directory ownership after recording the parent.
  Repeating initial publication gave `ParentAlreadyRecorded`.
  The fixture now uses the root store's adoption operation at both changes of owner.
  Codex transferred the changed test sources and nextest rebuilt the test binary in the guest.
  The add ran as the delegated account and inherited `legacy`.
  The companion and doctor reported no skip.
- The reboot check read the same bytes after restart and after export and import.
  Replacing the slot with an empty folder of the same name caused the required refusal,
  "no longer names the slot folder".
  The power-loss check read the flushed record with `bytes-match=yes`.
- The teardown listed no pool,
  dataset or mount under the checkout.
  Codex checked the guest identity before destruction and verified that its disk was gone.

## What changed for the checks

The test in `060296ef33f` reproduced a mismatch between template preparation and the worktree pool and build steps.
The latter expected files under `extra/` from a guest build even though the template supplied its own module.
The recipe in `d4620a5440f` uses the same image choice throughout.
The tooling checks now require the recovery test names in a successful log
and the virtual-machine requirement in the observed `mvm create` calls.
The binding's `test.tooling` and `lint.types` passed.

Pi implemented the recovery and investigated the index refusal.
Codex checked the implementation,
kept the index in the rollback evidence and corrected the test fixture in `cbe86ce80d0`.
The host selection passed 44 recovery and removal tests.
Clippy with the test switches and the repository linter passed.

The [automatic rollback decision][decision] keeps the scans while a cheaper proof is sought.
The old `async-prompt-cli-layout` binding reported `phase=settling`.
`meetings_for` selects only snapshotted,
cloned and mounted records.
The copied draft and its directory were left intact.
This record cites no owner review of the implementation.

[recipe]: ../../../zfs/request-to-openzfs-kernel-device/e2e/README.md
[decision]: ../../../../doc/decision/cli-git-automatic-rollback-of-an-untouched-mounted-clone.md
