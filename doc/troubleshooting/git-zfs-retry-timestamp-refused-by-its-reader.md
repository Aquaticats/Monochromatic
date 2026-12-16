# The Git wrapper rejects the timestamp it just wrote when retrying a snapshot

## Symptom

At 2026-12-12T11:11:40+00:00,
Codex retried a held snapshot on an encrypted guest with the Git candidate `15dc79f23b`.
This report is unapproved.
The wrapper reported `not-canonical` on `attemptedAt`.
A second listing reported the same failure.
The earlier cleanup record stayed byte for byte intact.

## Root cause

At `aef7287ce4`,
the retry used a JavaScript timestamp with milliseconds and a trailing `Z`.
The retry path lives in `package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves`.

```rust
// destroying_the_origin_snapshot_each_worktree_command_finds/origin_cleanup_look.rs:204
let now: String = now_iso();
```

The record reader accepts whole seconds with a numeric UTC offset.
The new attempt failed its own check before publication.
The existing tests supplied a fixed timestamp already in the reader's format.

## Verification

`a_real_command_clock_can_republish_a_block_and_a_repeat_is_quiet` failed with the real clock at `aef7287ce4`.
Commit `f745077831` reused the removal clock.

```rust
// destroying_the_origin_snapshot_each_worktree_command_finds/origin_cleanup_look.rs:206
let now: String = now_with_offset();
```

The control passed.
On the original guest the record accepted `2026-12-12T11:17:48+00:00`.
The direct listing printed one changed reason and the alias printed nothing.
A [separate count defect][holds] explained why that reason was a kernel refusal.

## Verified workarounds

Keep the existing record and use a corrected build to repeat `git worktree list`.
The writer only replaces the pending state after its reader accepts the result.

## What does not work

Repeating the old command with a different alias produces the same timestamp grammar.

[holds]: git-zfs-ordinary-hold-mistaken-for-a-free-origin.md
