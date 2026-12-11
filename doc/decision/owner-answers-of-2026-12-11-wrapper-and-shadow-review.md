# Owner answers of 2026-12-11 on the Git wrapper and shadow packages

Recorded `2026-12-11T11:24:16-05:00` during the owner review of post-split Git wrapper and shadow package questions.

## ZFS sweep guest arm item 5 (`binary_zfs_sweep_guest_tests.rs`, Round 858)

The owner noted verbatim:
"This isn't actually a design decision because it doesn't impact the general experience of end users.
Make this decision on your own and note that."

Decision taken by the session:
adopt Option B,
keeping the configured plain checkout mounted at `/root/sweep-checkout` so plan step 19's private-propagation check passes,
and putting the unloaded-key encrypted dataset in the clone lineage so the guest arm preserves both shipped propagation enforcement and real `step=key-unavailable` coverage.
Reference record:
`package/git-policy/cli/doc/the-zfs-holder-scan-sweep-and-unmount-guest-children-take-spawn-owned-2026-12-10.md`.

## Crates.io publishing of the five lifted crates and alpha releases

The owner reaffirmed the standing release policy (`doc/planning/crates-io-footprint.md`,
answers of `2026-11-07T02:03:01-05:00`):
only `rc` and stable releases publish to crates.io,
and `-alpha.N` releases never publish to crates.io.
The Git wrapper has not been declared stable,
and there is no reason to declare it stable now,
so all five lifted crates (`disposable-test-folders`,
`dependent-version-bump-check`,
`fix-packages-after-copying-a-folder`,
`parallel-work-within-a-budget`,
`starting-and-watching-programs`) keep `publish = false`,
and no crates.io release is dispatched for alpha wrapper or shadow packages.

## Delivered orphaned owed index records (issue 6657)

The owner chose:
**Settle automatically when the branch holds the landed commit and the index file is absent (with an opt-out).**
Context:
when a checkout moves or a worktree disappears after its landing is already an ancestor of the branch ref and the named index file is absent,
leaving the owed index record forever produces permanent `doctor` noise;
automatic settlement clears delivered orphaned records while keeping an opt-out so the behavior stays within the 2026-11-12 safety rule.
Exact opt-out spelling and settlement boundary wait for owner confirmation before implementation.
