# pnpm-shadow checks the wrong workspace when pnpm changes directory

Codex reproduced this on Linux with `pnpm` 12.29.0
and the `pnpm-shadow` 0.1.3-alpha.7 source at `812ad521a2`.
This record of the fix in the checkout is non-final and unapproved.
It says nothing about which release is installed.

## Symptom

Start with sibling projects `from` and `to`,
each with a `pnpm-workspace.yaml` containing `packages: []`.
The package in `from` is named `calling-project` and has no dependencies.
The package in `to` is named `target-project` and declares `"is-odd": "^3.0.1"` in `dependencies`.

From `from`,
`pnpm --dir ../to pkg get name` printed `target-project` and exited successfully.
The shadow omitted its warning about the literal version of `is-odd`.
In the other direction `pnpm -C ../from pkg get name` printed `calling-project`
and warned about a dependency outside the selected workspace.

## Cause

The old caller in `package/pnpm-shadow/cli/src/shim.rs` at `812ad521a2`,
lines 391 to 395,
checked whether the command warranted a scan but always took its starting point from the process.

```rust monochromatic-lint-skip-rustdoc
// package/pnpm-shadow/cli/src/shim.rs at 812ad521a2
    if hops == 0
        && warning_makes_sense(&arguments)
        && let Ok(current) = env::current_dir()
    {
        warn_about_workspace(&current, &mut std::io::stderr());
```

The installed `pnpm --help` describes `-C, --dir <DIR>` as the working directory option,
accepted before or after the command.
The command can therefore act in a different workspace even though the process that launched it never changed folders.

## Using the fix

`99d3237a19` made the argument walk in `package/pnpm-shadow/cli/src/verb.rs` keep the directory with the verb.
`warning_start` resolves the selected folder before the upward walk.
`package/pnpm-shadow/cli/src/shim.rs` still passes the original arguments to pnpm.
An invalid directory or a repeated value leaves the error to pnpm.
An argument after `--` is not a directory option.

On an older build,
enter the intended project directory first and run `pnpm pkg get name` there.
A warning is advisory.
It cannot prevent a command from running.

## Evidence at 2026-12-11T21:01:53-05:00

Run `mise run //package/pnpm-shadow/cli:test -- the_directory_option`.
Both controls in `package/pnpm-shadow/cli/tests/shim.rs` failed at `812ad521a2` and passed with the fix.
They exercise a path containing a space,
a link,
malformed options,
other options' values and `--`.
After the style change in `92cef4679a`,
the package suite passed 218 tests and skipped a helper run by another test.
Clippy and the Rust formatting check passed.

Codex compared 18 invocations through the built shadow with the same arguments sent straight to `pnpm` 12.29.0.
The comparisons checked stdout,
exit status,
pnpm's own stderr and the workspace named by any added warnings.
In the sibling-project example the warning now starts with
`warning: 1 problem in the package manifests of the pnpm workspace at` and names `to`.
The reverse command emits no warning.
This is a local fix.
No upstream change is required.
