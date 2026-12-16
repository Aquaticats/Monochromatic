# Git wrapper 0.6.1-alpha.103 missed an open test file on a FUSE overlay

## Symptom

On 2026-12-14 Codex ran the wrapper's local container tests at `b2a39b7730`.
The control `a_name_a_program_chose_cannot_rewrite_the_copy_s_line` failed after 30 seconds.

```text
no look of the process table named this process holding the copy within 30 s
```

The same test alone in the same image failed after 30.068 seconds.
A diagnostic copy of the test reported a file under the build's `test-fixtures` folder.
Its mount was `fuse.fuse-overlayfs`.
The run had set `CLI_GIT_TEST_ROOT` to the tmpfs at `/work/package/git-policy/cli/target/gate-fixtures`.

## Root cause

The library paths here are relative to
`package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away`.
At `b2a39b7730`,
`helper_process_test_support.rs:206` chose the folder before starting its helper.

```rust
    let root: PathBuf = fixture(fixture_name);
```

The first read in `the_statements_of_the_run.rs:102` keeps the default if the application has supplied no settings.

```rust
    return THE_STATEMENTS.get_or_init(TheStatementsOfTheRun::default);
```

`fixture_support_shared_by_both_test_targets.rs:170` uses those settings to choose the mount.

```rust
    let base: PathBuf = super::the_statements_of_the_run::fixture_root().map_or_else(
```

Seven calls started helpers directly.
The normal Git fixture setup had no chance to supply the requested directory.
The holder scan therefore encountered a file on the overlay.
Its refusal to read potentially blocking filesystem attributes is intentional.
See [FUSE descriptor attributes](./fuse-descriptor-attributes.md).

## Verification and fix

Codex added a direct check in `a2eea2627a`.
It failed in 21 ms with `the helper ignored the configured fixture root`.
In `c6522b8294`,
`package/git-policy/cli/src/the_real_git_and_the_stand_ins_a_control_starts/git_fixtures_shared_by_the_controls.rs:264`
hands the settings over before the library makes the first fixture.

```rust
    crate::the_real_git_and_the_stand_ins_a_control_starts::the_statements_of_the_run::the_run_states_this();
```

Run the container on a checkout that has the wrapper's dependencies cached.

```sh
mise run //package/git-policy/cli:native:test:container -- --test-filter a_name_a_program_chose_cannot_rewrite_the_copy_s_line
```

The diagnostic replay reused the compiled gate image with the four changed test source files.
All 328 selected tests passed,
including the source checks and the three groups of helper calls.
The original failure passed in 25 ms.
The full rerun at `c6522b8294` passed all 14,017 selected tests and Clippy.
This test took 23 ms in that run.
Without an explicit root a test continues to use the folder under its build output.
That folder still needs a filesystem suitable for the test.

## What does not work

Running just this test did not fix the original failure.
A longer wait cannot change what filesystem holds the file.
Do not broaden the production scan's filesystem list to make the control pass.

## Upstream filing decision

Codex made the following assessment on 2026-12-14.

1.  The Git test harness missed its own setup.
2.  The repository owns that setup.
3.  The configured tmpfs was available.
4.  There is no proposed external contribution.
5.  No upstream change is needed.
6.  The corrected calls and the regression check passed in the original container image.

No upstream issue,
duplicate search or filing rehearsal applies to this local test defect.
