# Reproducing the fuzz controls fixtures

The capture ran from the repository root at source commit
`392d0f685a746ea3fcd5407dd1d0f78d623cc1c1`.
A Node process copied the ten TypeScript sources named in `source.json`
into a disposable fixture repository under
`${HOME}/temp/agent/port-fuzz-controls-for-git-6360-scratch`.
It built fixture module files whose text holds each plant's `from` once,
created the wrapper snapshot inputs and cli.fuzz inputs,
and placed a Node stand-in for `cargo` first on `PATH`.
The stand-in returned recorded stdout,
stderr and status or signal,
and recorded each invocation's arguments,
working directory,
`CARGO_TARGET_DIR` and five copied cli.fuzz inputs.
The actual TypeScript modules and `planted-controls.ts` ran over that fixture.
The same capture ran twice into two separate output directories.
`diff -r` reported no difference.

The case files are the committed oracle.
Run them through the package test target:

```sh
# package/git-policy/cli.container-tests/fixtures/fuzz-controls/REPRODUCE.md
pants --no-pantsd export-codegen //package/git-policy/cli.container-tests:test.selected -- fuzz_controls
```

The corpus holds no real repository copy,
no real cargo or nextest run,
no mutation campaign,
no fuzz campaign and no container start.
The only normalized fields are the disposable paths recorded as `<root>`,
`<repository>`,
`<workingDirectory>` and `<evidence>`.
