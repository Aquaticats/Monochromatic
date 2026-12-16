# Git misses a hold when deferred snapshot destruction is off

## Symptom

At 2026-12-12T11:17:48+00:00,
Codex ran the Git wrapper from `f745077831` against a disposable OpenZFS snapshot.
This report is unapproved.
OpenZFS reported `userrefs=1`,
no clones and `defer_destroy=off`.
The wrapper requested `DESTROY_SNAPS` and reported `blockedReason=refused` with `blockedErrno=16`.
The kernel kept the snapshot.
A diagnosis relying on that count could also mistake a held snapshot for a free one.

## Root cause

A hold keeps a snapshot even if nobody has requested deferred destruction.
At `f745077831`,
the mark reader in
`the_parts_that_run_as_root_and_the_scans_they_make/checking_the_origin_mark_and_where_a_process_stands`
under `package/git-policy/cli/src` only needed counts when the property was on.

```rust
// origin_mark.rs:187
PropertyValue::Number(MARK_OFF) => OriginMark::Unmarked,
```

In the same source tree,
`removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed`
used the mark to decide whether to count holds.
The default arm of the count at that revision silently supplied zero for an unmarked snapshot.

```rust
// origin_cleanup_attempt_counts.rs, the_counts
_ => 0,
```

The fixture called `VisiblePool::holding` had set a deferred mark and zero holds.
The clone test also used a clone count alone.

## Verification

Commit `ae24fecbe3` gave the fixture independent properties.
Two controls failed on the old behavior.
Commit `52a1c7efe5` reads the hold property on an unmarked snapshot too.
An unknown count now prevents the request.
The controls check the requests the device received as well as the explanation.

On the same real snapshot at 2026-12-12T11:24:38+00:00,
`2348ce3d18` reported one hold,
`blockedReason=dependency` and `blockedErrno=0`.
A repeated list through a Git alias printed no warning.
Both listings matched the native Git bytes.
`doctor` offered no destruction command while a hold was present.
It kept the record unchanged before and after release of the test hold.
A successful list then reclaimed only this snapshot and its record.
The other snapshot,
mounted worktree,
tracked file and ignored file survived.
The final command spelling in `f53675c1ae` uses `zfs list -o clones --` and `zfs list -o defer_destroy --`.
Both forms read the expected properties in the guest.

## Verified workarounds

Inspect the exact snapshot with `zfs holds --` followed by its full name.
Keep the hold until its owner no longer needs it.
The corrected wrapper checks the live counts on the [next worktree command][retry].

## What does not work

A dry run of `zfs destroy -nv --` said “would destroy” even while this snapshot had a live hold.
Neither its output nor the deferred destruction mark proves the absence of a hold.

[retry]: git-zfs-worktree-commands-leave-a-recoverable-origin-snapshot.md
