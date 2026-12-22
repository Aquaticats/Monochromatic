# Concurrent process reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.

The capture records TypeScript behavior of
`package/git-policy/cli/e2e/process-fixture.ts`
before the Rust port of that module.
The owner has not accepted the Rust port or these fixtures.
This page states what was done,
what was checked and what remains open.

## Boundary

These files are the durable oracle for the process runner,
its outcomes,
its errors and its marker helpers:

- `runner_cases.json`:
  failed starts,
  captured streams,
  exit codes,
  signals,
  stdin input,
  complete environment,
  working directory,
  binary output through `runBytes`,
  `runChecked` success and failure messages,
  process group kills,
  active group counts and a held descendant pipe.
- `marker_cases.json`:
  `pathExists`,
  `readOptionalText`,
  `waitForMarker` ordering,
  a marker written while a process runs and the rejected filesystem paths.

The fixtures define no Rust names,
module layout or task bindings.
No live service,
Git repository,
network or host state is used.

## Captured revision

The TypeScript source is `package/git-policy/cli/e2e/process-fixture.ts`
at commit `5f58fa190e2fb2d4ac805d07f60001d7ca83aab9`.
The capture ran with Node `v26.15.1`.
The child program used during capture was an executable Node script kept outside the repository,
so it is not part of the capture and is never committed.

## Determinism and normalization

The capture ran twice in separate Node processes
and the two output folders were compared with `diff -r`.
Both runs matched byte for byte.
Outputs were written as `JSON.stringify(value, null, 2)` plus one newline.

Only these values were normalized:

- `durationMs` becomes `"<duration>"` because wall clock time varies between runs.
  The fixture keeps the field so the Rust comparison can check that the process
  reports a rounded nonnegative duration.
- The disposable scratch root becomes `"<root>"`.
- The child program path becomes `"<program>"`.
  The exact `FixtureCommandError` message format keeps the path placeholder in
  `runChecked` and `runBytes` failures.
- The held descendant case replaces its two marker paths with `"<root>/..."`.
  The descendant writes the second marker only after the leader is gone,
  so the check that the outcome is still unsettled does not race the leader's exit.

No PID,
host name,
user name,
machine identifier or runtime duration appears in either fixture.

## Reproduction steps

The capture driver was a scratch Node TypeScript script and is not committed.

1. Write a disposable executable child program that covers the modes named by
   the fixture arguments,
   among them `emit`,
   `fail`,
   `stdin-echo`,
   `binary`,
   `env-probe`,
   `cwd-probe`,
   `self-term`,
   `sleep`,
   `spawn-holder`,
   `holder` and `touch-after`.
   The holder descendant must check that its parent PID is gone before writing
   the leader-gone marker and must inherit the leader's stdout and stderr.
2. Import `package/git-policy/cli/e2e/process-fixture.ts` directly with Node's
   type stripping.
3. Run every row with a complete environment map and the disposable child
   program path,
   normalizing only the fields listed above.
4. Serialize each document with two-space indentation and a trailing newline.
5. Run the driver twice in separate Node processes and compare both output
   folders with `diff -r`.

## Limitations

- The held descendant case kills the process group after the leader exited.
  Its duration is normalized like every other outcome.
- The marker timeout case uses a short timeout.
  It pins the `timeout` word and its ordering,
  not the elapsed duration.
- Filesystem refusals cover `EISDIR` and `ENOTDIR`.
  Permission-denied checks are omitted because they depend on the account the
  tests run as.
- `runBytes` with a missing command is omitted because the TypeScript spawns the
  child without a spawn-error listener,
  so Node reports an uncaught exception rather than a rejected promise.
- The `waitForMarker` timeout row injects a short duration.
  The Rust test pins the `timeout` word and its order against a marker and a
  settled predicate,
  not the wall time of the poll loop.
