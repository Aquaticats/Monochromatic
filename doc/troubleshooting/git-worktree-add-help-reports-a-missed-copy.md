# Git worktree help reports a missed copy

## Symptom on 2026-12-12T09:04:24+00:00

Inside a disposable repository,
Codex compared Git 2.56.1 with the installed wrapper `0.6.1-alpha.70`.
Run the same command through each executable and capture the output streams separately.

```sh
# At the repository root
git worktree add -h
git worktree add --help
git worktree -h add
```

For the first two commands both executables exited successfully and printed 910 bytes of usage.
The wrapper added a 348-byte message on standard error saying the worktree `received no ignored-state copy`.
Git wrote nothing there.
The variant with help before `add` also triggered the notice.
No worktree was requested.
The unrecognized option `--unknown-option` still returned 129 from both commands with Git's error.

## Cause and repair

Git returns success for an explicit usage request.
The wrapper treated that result as a successful creation with an unknown destination.
It did not need to search the worktree registry.
A concurrent command could have changed that registry anyway.

The copy parser at `60e8ef39d2` recognizes help within the add options,
including `-qh` and help after a path.
Commit `eba12d5055` also recognizes help addressed to `worktree` before `add`.
The parser consumes option values and respects the end of options.
A search for a word equal to `--help` would silently skip real copies.

## Controls and recovery

Use the corrected wrapper.
A help request needs no cleanup or repeat copy.
A successful creation whose path cannot be identified still warrants the warning described in the
[wrapper specification](../../package/git-policy/cli/SPEC.md).

The executable controls failed on the initial warning and again on help before the subcommand.
At `eba12d5055` all 22 selected copy controls passed.
The cases include an alias,
a literal path after `--` and a lock reason of `--help`.
Both real adds reproduced the expected ignored file.
The tests replace the manual viewer in the fixture while running real Git.
Two other controls that require Btrfs rejected the Kubernetes volume.
Both passed on the workstation's Btrfs fixture.

This is an unapproved verification record.
The issue was in the wrapper.
No upstream report was filed.
