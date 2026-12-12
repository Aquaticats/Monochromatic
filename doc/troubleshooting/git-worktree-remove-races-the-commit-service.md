# Git wrapper 0.6.1-alpha.69 reports failure when the service finishes a worktree removal

## Symptom

Codex reproduced [issue 6648](https://github.com/Aquaticats/Monochromatic/issues/6648)
with the published Linux x86-64 wrapper and its own service.
This record is unapproved.
The service removed a landed worktree while `git worktree remove` was still checking it.
By the time the typed command returned,
both the directory and the registration had gone.

- A pause during the listing or status check ended with status `128`.
  Git printed `fatal: '/work/list-guest-repro/main/.claude/worktrees/landed' is not a working tree`
  in the listing run.
- A pause during the reference check ended with status `1` and
  `keeps Git work that a removal would destroy, so nothing was removed`.
- A pause during the object check also ended with status `1`.
  The message included `no marked entry can be compared with its file.`
  The missing index was a consequence of the completed removal.
  The advice to use `--force` no longer applied.

## Root cause

Source names in this section are relative to
`package/git-policy/cli/src/what_happens_when_you_type_a_command/`
under `reading_a_typed_command_and_deciding_what_runs/`.

The excerpts break qualified Rust paths across lines.
The audit can outlive the registration.
At the failing test commit `b1c7997273`,
`entry_forward_action_planning.rs:314` resolved the target after the audit.
A fresh lookup alone could no longer tell which worktree the command had seen.

```rust
// entry_forward_action_planning.rs
let remove_plan: Option<RemovePlan> = if command.word() == b"worktree" {
    plan_worktree_remove(
```

A removal could also finish while the wrapper checked for work that must be kept.
At the same commit,
`worktree_copy_forward_the_removal_a_command_serves.rs:227` left a vanished directory to Git.
The refusal arm at line 297 returned its report even when the path had gone.

```rust
// worktree_copy_forward_the_removal_a_command_serves.rs
RemoveOutcome::LeftToGit => return None,
```

```rust
// worktree_copy_forward_the_removal_a_command_serves.rs
RemoveOutcome::Refused(report) => {
    // The return at line 307
    return Some(ServedAnswer::with_the_name_open(ForwardedRun::Failed {
```

At `8cea6c64f7`,
`deciding_what_one_git_command_does_a_forwarded_command_is_planned.rs:186`
keeps the repository and target seen before the audit.
The fresh plan still decides whether to remove anything.
In `entry_forward_action_planning.rs:357`,
the earlier observation can only explain a missing plan in the same repository.

```rust
// deciding_what_one_git_command_does_a_forwarded_command_is_planned.rs
let seen_before_the_audit: Option<(PathBuf, PathBuf)> =
```

```rust
// entry_forward_action_planning.rs
if !copy_bypassed
    && command.route == Route::Direct
    && remove_plan.is_none()
    && let Some((repository, target)) = seen_before_the_audit
    && common_dir.as_deref() == Some(repository.as_path())
```

`worktree_removal_already_the_state.rs:135` requires the common directory to exist.
Lines 89 to 92 require a successful negative registration lookup.
Lines 55 to 65 examine the name itself,
so a dangling link or a failed read cannot count as an empty place.

```rust
// worktree_removal_already_the_state.rs
if !common_dir.is_dir() || !no_registration_names(common_dir, target) || !holds_nothing(target)
{
    return None;
}
```

```rust
// worktree_removal_already_the_state.rs
return matches!(
    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::
        worktree_remove_registry::a_registration_names_exactly(common_dir, target),
    Ok(false)
);
```

```rust
// worktree_removal_already_the_state.rs
return match std::fs::symlink_metadata(path) {
    Ok(_something_stands) => false,
    Err(error) => error.kind() == std::io::ErrorKind::NotFound,
};
```

The same check applies before handing off to Git and before printing a refusal.
An incomplete removal stays a failure.
See `worktree_copy_forward_the_removal_a_command_serves.rs:227`,
line 285 and line 299.

```rust
// worktree_copy_forward_the_removal_a_command_serves.rs
RemoveOutcome::LeftToGit => {
    return crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::
        worktree_removal_already_the_state::the_removal_is_already_the_state(facts);
}
```

```rust
// worktree_copy_forward_the_removal_a_command_serves.rs
RemoveOutcome::Refused(report) => {
    if let Some(done) = crate::what_happens_when_you_type_a_command::
        reading_a_typed_command_and_deciding_what_runs::
        worktree_removal_already_the_state::the_removal_is_already_the_state(facts) {
        return Some(done);
    }
```

```rust
// worktree_copy_forward_the_removal_a_command_serves.rs
RemoveOutcome::Incomplete(report) => {
    // The error return at line 294
    return Some(ServedAnswer::with_the_name_open(ForwardedRun::Failed {
        stderr: format!("{report}\\n"),
        code: ENGINE_FAILURE_EXIT_CODE,
    }));
}
```

## Verification

Run the deterministic controls on a checkout with the Rust dependencies fetched.

```sh
# package/git-policy/cli/mise.toml
mise run //package/git-policy/cli:native:test:host -- a_removal_the_service_finished
mise run //package/git-policy/cli:native:test:binary:host -- worktree_removal_git_work
```

Both new source controls in `worktree_copy_forward_tests.rs` failed at `b1c7997273`.
The controls for completion during the audit and proof passed after `8cea6c64f7`.
The live command still printed early refusal advice on two paths.
With `5e23bb981e` the command printed just the final notice in all four cases.

In the live check,
a disposable home and local bare remote kept the service away from real checkouts.
A forwarding program ran the actual Git child,
held the typed command at a chosen child boundary past the ten-second notice,
and let the service finish.
The checks used `worktree list --porcelain -z`,
`status --porcelain=v1 --untracked-files=no`,
`for-each-ref` and `rev-list --objects`.
The test checked both names before releasing the typed command.
Each corrected command returned zero and said `nothing was removed here`.
A separate invocation for the same path returned `128`.
A surviving registration or directory also keeps its own handling.
A removal between the last observation and Git starting still has Git's own result.

## Verified workaround

Use the corrected wrapper.
On an older installation,
check both names before acting on a failure.
Run these checks from the main checkout with the path used in the failed command.

```sh
# Disposable checkout with the landed worktree from the control
git worktree list --porcelain
ls --directory -- .claude/worktrees/landed
```

In the reproduced case the listing omitted that worktree and the directory lookup reported a missing name.
There was nothing left to remove.
These checks cannot prove who removed a path or recover lost content.
When either name survives or a lookup fails for another reason,
keep the evidence and investigate that state.

## What does not work

Repeating the command after the service finished returned `128`.
Forcing a removal could delete new work if the name has been reused.
A test that starts with both names absent misses the order of events.

## Upstream filing artifact

Issue 6648 belongs to this repository.
No external filing is proposed.
