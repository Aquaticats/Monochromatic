# Release host command reference fixtures

Status:
captured reference corpus for the runnable release host control command.

## Boundary

These fixtures freeze the command-line behavior of:

- `package/git-policy/cli/bin/native-release-host-controls.ts`:
  its argument filters,
  dropped `--` separators,
  waiting line,
  run verdict output,
  notices,
  refusals and exit statuses.
- `runHostControlsOnThisHost` in
  `package/git-policy/cli/bin/native-release-host-control-run.ts`:
  the `pants` arguments and nextest status-level environment forwarded by the
  command.

The judge and gate branches are also held by
`fixtures/release-smoke-execution/host-controls.json`.
The requirements readers are held by
`fixtures/release-smoke-execution/host-control-requirements.json`.

## Source revision and capture

- Capture revision:
  `879c2d54de180254dbb6ec76b9501a296f7b9bf3`.
- The TypeScript sources and their SHA-256 hashes are listed under `sources`
  in `cases.json`.
- The capture ran with Node 26.15.1 on this checkout.
- The command captured each case twice in separate disposable work roots.
- The two captures were byte-identical after the normalizations below.
- No TypeScript generator and no host control ran during the capture.

## Fixtures

- `cases.json`:
  one command case per `native-release-host-controls.ts` invocation.
  It covers no filters,
  one filter,
  a dropped separator before a filter,
  several dropped separators between filters,
  hyphen-leading filter words,
  only separators,
  separators at both edges,
  a notice outside the required controls,
  a refused required failure,
  another not-run line,
  a nonzero run with only a failing stderr line,
  and a run ended by SIGTERM.

Every case records:

- the command arguments after the script name;
- the disposable `pants` stand-in response,
  when one is present;
- the exit status;
- standard output and standard error;
- the stand-in invocation arguments and selected nextest environment values.

## Normalizations and limits

- The disposable work root path is replaced with `<work-root>` in output.
- The stand-in invocation record keeps only its arguments and the selected
  `NEXTEST_STATUS_LEVEL` and `NEXTEST_FINAL_STATUS_LEVEL` values.
- The response file's record path is supplied by the capture and is not stored
  in the fixture.
- No elapsed duration is recorded.
- No machine identifier,
  account name,
  network address or credential is recorded.
- The stand-in program is the native
  `smoke_execution_recorded_answers` helper built from this checkout.
  It is symlinked as `pants` in a disposable folder and finds its response
  through `SMOKE_EXECUTION_RESPONSE`.
- The command deadline is fixed at 10800 seconds,
  so no command case waits for it.
  Deadline behavior at the runner function is held by
  `fixtures/release-smoke-execution/host-control-run.json`.
- A missing or non-executable `pants` program makes the TypeScript command
  wait in its Node stream handling after the spawn error;
  a bounded probe stopped after 30 seconds without a completed command result.
  That start-failure path has no command fixture.
  The gate's runner-error branch is held by the injected error case in
  `fixtures/release-smoke-execution/host-controls.json`.

## Reproduce

From the repository root at the capture revision,
with Node 26.15.1:

```sh
# repository root
node package/git-policy/cli/bin/native-release-host-controls.unit.test.ts
```

The command corpus called the TypeScript script directly with a disposable
environment and a symlink named `pants` pointing at the compiled native
stand-in:

```sh
# repository root, after building the stand-in
pants --no-pantsd export-codegen //package/git-policy/cli.container-tests:build

# disposable work root layout
# work/bin/pants -> target/debug/smoke_execution_recorded_answers
# work/bin/response.json
# work/home
# work/xdg-runtime (mode 0700)
# PATH=work/bin HOME=work/home XDG_RUNTIME_DIR=work/xdg-runtime
# SMOKE_EXECUTION_RESPONSE=work/bin/response.json
node package/git-policy/cli/bin/native-release-host-controls.ts <command arguments>
```

The capture driver ran each case twice in separate work roots and compared
the canonical JSON output byte for byte.
The driver is not committed.
