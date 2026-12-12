# Git 0.6.1-alpha.72 leaves a blocked ZFS origin after its permissions return

## Symptom

Codex saw this on 2026-12-12T10:31:29+00:00 in a disposable encrypted checkout.
This record is unapproved.
After a worktree removal,
`monochromatic-git-policy-cli` reported that the origin cleanup was unfinished with `errno 1`.
It promised “a later worktree command tries it again”.
The snapshot remained after giving the account the missing checkout grants and using `list`,
`add` and `remove`.

## Root cause

In release commit `970a3037e5`,
a removal selected the snapshot named by its own plan.
It looked up that record only.
These extracts are from `package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/`
in `proving_a_zfs_clone_may_be_removed`.

```rust
// removal_completion_head_present.rs:318
let origin: OriginCleanupDone = if the_clone_was_proved {
    attempt_the_origin_cleanup(input, &plan)?
```

```rust
// removal_origin_step.rs:225
let Some(own_name) = plan
    .facts
    .origin_snapshot
    .rsplit_once('@')
    .map(|pair| return pair.1)
```

```rust
// removal_origin_step.rs:236
match an_existing_cleanup_record(input.entry.common_dir, own_name) {
```

A search for `the_origin_cleanup_look(` in the release's `package/git-policy/cli/src`
found the definition and test calls alone.
The [decision][commands] names the worktree commands allowed to run this check.
It keeps `doctor` read-only.

## Verification

After the [partial removal][permission],
the cleanup record still reported `blockedReason=refused` and `blockedErrno=1`.
OpenZFS reported no clone,
no user reference and `defer_destroy=off`.
After both checkout grants were restored,
`doctor` found all nine expected grants.
A new removal reclaimed its own snapshot.
The first snapshot and the hash of its blocked record stayed unchanged.

## Retry verification on 2026-12-12T11:25:11+00:00

The command dispatcher now captures the names present before a worktree command.
A successful command checks the older names once.
An unrelated command,
help,
a preview and failure do no cleanup.
The real guest exposed a [timestamp failure][clock] and a [hold count error][holds] along that path.
After their fixes,
`2348ce3d18` reclaimed just the recorded snapshot on `worktree list`.
A separate boot of the exported fixture reproduced recovery with `worktree add`.
The new clone kept its own origin.
The [command decisions][commands] also keep `doctor` read-only.

[clock]: git-zfs-retry-timestamp-refused-by-its-reader.md
[holds]: git-zfs-ordinary-hold-mistaken-for-a-free-origin.md

## Verified workarounds

The full delegation before removal let the guest reclaim its new snapshot immediately.
That protects future removals.
Keep an existing record until its snapshot identity and absence have been proved.

## What does not work

Running `git worktree list` on the affected build after repairing the grants left the record and snapshot intact.
Deleting the record would lose the evidence needed to check the snapshot.

[commands]: ../decision/cli-git-zfs-clone-worktree-records-seven-answers.md
[permission]: git-zfs-removal-suggests-a-holder-for-a-permission-error.md
