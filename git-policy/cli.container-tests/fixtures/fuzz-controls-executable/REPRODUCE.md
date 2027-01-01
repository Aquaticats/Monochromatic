# Reproducing the fuzz controls executable fixtures

The capture ran from the repository root at source commit `73aaa824c7045586738cd5319d9ea6e426156007`.
A Node process copied the ten TypeScript sources named in `source.json`
into fresh disposable fixture repositories under
`${HOME}/temp/agent/port-fuzz-controls-executable-for-git-6360-scratch`.
Each fixture repository held the wrapper snapshot entries,
the five cli.fuzz inputs from `fixtures/fuzz-plan-inputs/copy-inputs.json`
and a fixture module file holding every plant edit's `from` text once.
The process placed a Node stand-in for `cargo` first on a minimal `PATH`.
The stand-in returned recorded stdout,
stderr and status or signal,
and recorded each invocation's arguments,
working directory,
`CARGO_TARGET_DIR` and five copied cli.fuzz inputs.
The actual TypeScript modules and `planted-controls.ts` ran with the fixture
repository as script location and a separate fixture working directory as cwd.
The same capture ran twice into two separate output directories.
`diff -r` reported no difference across both fixture cases and raw normalized outputs.

The capture probe is not committed.
The case files are the committed oracle.
Run them through the package test target after the Rust tests exist:

```sh
# package/git-policy/cli.container-tests/fixtures/fuzz-controls-executable/REPRODUCE.md
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- fuzz_controls_executable
```

The corpus holds no real repository copy,
no real cargo or nextest run,
no mutation campaign,
no fuzz campaign and no container start.
The only normalized fields are the disposable paths recorded as `<root>`,
`<workingDirectory>`,
`<evidence>` and `<repository>`,
plus the documented Node stack removal from `stderr`.
