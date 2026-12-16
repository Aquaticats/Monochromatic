# `git add` in 0.6.1-alpha.78 can erase staging data without proof that its maker exited

## Symptom

In a linked worktree,
`git add -- sample.txt` succeeds and stages the file.
An interrupted copy's private staging folder,
its contents and the matching `.stage` file can disappear even though nothing proves that the maker exited.
Codex reproduced this with missing or malformed owner evidence and with a PID lacking a namespace.
An ordinary add did this without a request to clean up.

## Root cause

At `0077e3c33e`,
the recovery path for a worktree add already checked a maker when a creation record was unavailable.
The branch for a plain ignored-file copy accepted a private directory on its own.
That branch in `worktree_copy_stage_claim_reaping_of_a_claim.rs:243` went straight to removal.

```rust
// worktree_copy_stage_claim_reaping_of_a_claim.rs
            match assert_private_path(container, Role::PrivateStage) {
                Ok(()) => match remove_stage(container) {
```

A private directory can belong to a copy a live command is still filling.
Commit `6a5f363392` sent a plain copy through the same maker check and required a matching path.
The guard at `worktree_copy_stage_claim_reaping_of_a_claim.rs:184` in `c142c96687` starts this way.

```rust
// worktree_copy_stage_claim_reaping_of_a_claim.rs
            Provenance::Unrecorded => match maker_standing(claim)? {
                MakerStanding::Gone {
                    container: proved,
                    pid,
                    why,
                } => {
                    if proved.as_path() != container {
```

The claim recovery implementation is in
`package/git-policy/cli/src/extra_working_folders_for_one_project/copying_ignored_files_around_one_git_command/`.
Read it with the [Git specification][spec].
The owner decision to delete an abandoned private copy whole requires evidence of abandonment.

## Verification at 2026-12-12T16:34:47+00:00

The controls in `0a09703fde` failed because the staged contents were gone.
Commit `5738265f02` added a claim that now pointed to a different folder.
The stale path was also deleted before the repair.

```sh
# package/git-policy/cli/mise.toml
mise run //package/git-policy/cli:native:test:host -- \
  a_plain_copy_without_an_owner_stays \
  a_plain_copy_with_an_unreadable_owner_stays \
  a_plain_copy_without_a_pid_namespace_stays \
  a_changed_plain_copy_claim_cannot_authorize_removing_the_previous_path
```

Codex exercised both published x86-64 binaries against disposable linked worktrees.
Each case used its own staging folder,
a file found only inside that folder and a claim.
The worker issuing the command stayed alive for the live-maker case.
The dead-maker control used a process that had exited.

- `0.6.1-alpha.78` kept the live copy,
  removed the dead copy and wrongly removed all the copies whose owners could not be checked.
- `0.6.1-alpha.79` staged the requested change and removed only the dead copy.
  Codex compared the retained files and their claims byte for byte.
  The diagnostic still said ``was left by an interrupted `git worktree add` `` for a plain copy.

## Verified workarounds

Use the updated wrapper.
It leaves uncertain copies on disk,
which can require manual inspection and consume space.
Save any unique contents before deciding what to do with a retained folder.
No recovery of a deleted copy was demonstrated.

## What does not work

Checking the owner account,
permissions and canonical path did not identify the process making the copy.
A numeric PID by itself cannot establish which PID namespace recorded it.

## Upstream filing artifact

This failure was in the wrapper's recovery branch.
There is no upstream filing.
Codex's checks are unapproved.
Commit `75e3be1fef` adds a control for the misleading operation name.
The controls for missing and malformed ownership and a missing PID namespace all reproduced the misleading notice.
They passed at `175c478408` after the change to name the copy and withhold add removal commands.

## Installed release at 2026-12-12T17:29:48+00:00

Codex exercised `git worktree add` with `0.6.1-alpha.80` in disposable repositories.
A record proving the maker had exited allowed cleanup.
A live maker,
no record,
a damaged record and a record without the maker's namespace all left the staged bytes intact.
The retained copies were identified without suggesting an add or a removal command for those paths.
The checks are unapproved.

[spec]: ../../package/git-policy/cli/SPEC.md
