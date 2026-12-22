# Release smoke execution reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript release smoke execution modules;
open:
the Rust implementation,
its test binding and the named runner gaps.

## Boundary

These fixtures freeze the behavior of:

- `package/git-policy/cli/bin/native-release-smoke.ts`:
  the command line entry,
  its runner temp folders,
  three-route output,
  archive way in and exit statuses.
- `package/git-policy/cli/bin/native-release-smoke-run.ts`:
  `runReleaseSmokeCommand` over real child processes,
  including nonzero exits,
  an environment override,
  start refusals,
  deadlines and the 16 MiB capture limit.
- `package/git-policy/cli/bin/native-release-host-control-requirements.ts`:
  constants,
  nextest status-line parsing,
  not-run lines and last lines.
- `package/git-policy/cli/bin/native-release-host-controls.ts`:
  run judgement,
  notices,
  refusals and the gate around the runner.
- `package/git-policy/cli/bin/native-release-host-control-run.ts`:
  the `pants` invocation,
  environment,
  output capture,
  signal ending and deadline stop.
- `package/git-policy/cli/bin/release-archive-for-tests.ts`:
  the fixture archive layout,
  executable mode,
  folder name and tar refusal paths.

`native-release-smoke-error.ts`,
`native-release-smoke-arguments.ts`,
`native-release-smoke-checks.ts`,
`native-release-smoke-archive.ts` and
`stand-in-wrapper-for-release-smoke-tests.ts` are outside this corpus.
The first four already have their corpus in `fixtures/release-smoke-arguments`.
The stand-in stays a disposable TypeScript test helper.

## Source revision and capture

- Capture revision:
  `392d0f685a746ea3fcd5407dd1d0f78d623cc1c1`.
- The sources are the six TypeScript files named under `sources` in each JSON,
  with the SHA-256 each file had at that revision.
- The capture ran with Node 26.15.1 and GNU tar 1.35 on this checkout.
- Each fixture was captured twice into separate disposable folders.
- The two captures were byte-identical after the normalizations below.
- No TypeScript generator and no stand-in program is committed.

## Fixtures

- `host-control-requirements.json`:
  the constants and every branch of `statusNamesOf`,
  `namesIn`,
  `notRunLines`,
  `needsAnotherFilesystem` and `lastLines`.
- `host-controls.json`:
  `judgeHostControlRun` over passing,
  notice-only,
  refused,
  missing-control,
  deadline and signal-ended runs,
  and `runHostControlGate` over green,
  noticed,
  refused,
  runner-error and filtered runs.
- `host-control-run.json`:
  real `runHostControlsOnThisHost` runs with a disposable `pants` stand-in:
  invocation arguments and nextest status-level environment,
  stderr capture,
  nonzero exit,
  SIGTERM ending and deadline SIGKILL stops.
- `run-command.json`:
  `runReleaseSmokeCommand` outcomes over a disposable fixture program:
  success,
  nonzero exit,
  environment replacement,
  missing and non-executable starts,
  deadline with and without partial output,
  the exact 16 MiB capture limit and over-limit stdout and stderr.
- `release-smoke-cli.json`:
  real `native-release-smoke.ts` invocations:
  command-line misuses,
  a missing binary,
  passing and failing wrappers,
  the version check,
  a good release archive,
  an archive without the executable and a non-archive file,
  with the runner temp state left after each run.
- `release-archive-builder.json`:
  `createReleaseArchive` over text and executable entries,
  a suffix-less archive name that collides with its stage folder,
  and an empty entry list that leaves no stage folder.

## Normalizations and limits

- The disposable fixture root path is replaced with `<work-root>` in
  arguments and captured output.
- The marker `<case-root>` in a CLI case argument is replaced by that case's
  folder.
- Capture-limit cases record stream lengths and the first and last two
  characters instead of 16 MiB of repeated bytes.
- Archive member listings are sorted because GNU tar traversal order follows
  the filesystem.
- A deadline case uses a fixed `limitSeconds` value;
  no elapsed duration is recorded.
- No machine identifier,
  account name,
  network address or credential is recorded.
- The stand-in wrapper and fixture programs are disposable and not committed.
  Their answers and recorded invocation are stored in the fixture inputs.

## Limitations and gaps

- `runReleaseSmokeCommand` keeps partial stdout and stderr when its deadline
  ends a child.
  The shared supervisor's one-shot entry returns no output on a ceiling error,
  so the Rust port cannot retain that partial output without new runner
  support.
- The Node capture limit stops a streaming child at 16 MiB.
  The shared supervisor has no streaming byte ceiling and reads the whole
  output first,
  so the Rust port can only apply the limit after the read.
- The host control run streams chunks to the parent's standard streams and
  records them in arrival order.
  The shared supervisor returns separate captured streams after the child
  ends,
  so live tee and cross-stream arrival order are missing support.
- A deadline stop of the host control run is represented by the captured
  SIGKILL ending and timeout flag,
  not by elapsed duration.
- Archive extraction cases still depend on GNU tar with gzip support.

## Reproduce

From the repository root at the capture revision,
with Node 26.15.1 and disposable folders under `${HOME}/temp/agent`,
run the live TypeScript controls:

```sh
# repository root
node package/git-policy/cli/bin/native-release-smoke-archive.unit.test.ts
node package/git-policy/cli/bin/native-release-smoke-arguments.unit.test.ts
node package/git-policy/cli/bin/native-release-smoke-checks.unit.test.ts
node package/git-policy/cli/bin/native-release-host-controls.unit.test.ts
```

The capture driver called the exported TypeScript functions and the CLI with
fixed inputs twice in separate disposable folders,
normalized the fields above and compared the two folders byte for byte.
The driver is not committed.
