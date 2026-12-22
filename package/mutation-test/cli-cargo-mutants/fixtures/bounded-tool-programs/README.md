# Captured TypeScript behavior of the shared bounded program support

## Boundary and source revision

These fixtures hold the reference behavior of the mutation engine's supervised program support
before the Rust port.
The captured source revision is `392d0f685a746ea3fcd5407dd1d0f78d623cc1c1`,
and the capture ran on Node `v26.15.1`.

The boundary covers these TypeScript sources:

- `package/mutation-test/cli-cargo-mutants/src/run-program.ts`
  and `run-program.unit.test.ts`.
- `package/mutation-test/cli-cargo-mutants/src/run-captured.ts`
  and `run-captured.unit.test.ts`.
- `package/mutation-test/cli-cargo-mutants/src/fixture-process-group.ts`,
  `fixture-reaper.ts`
  and `run-fixture-program.ts`
  with `run-fixture-program.unit.test.ts`.
- The process-limit words and diagnostic that `run-fixture-program.ts` reads from `process-limits.ts`.

## Fixture groups

- `run-program.json`:
  success,
  nonzero status,
  exact standard-error capture including quotes and newlines,
  each argument passed without a shell,
  inherited streams,
  a signal ending the program,
  a start failure for a missing program,
  and the deadline rejection message.
- `run-captured.json`:
  inherited environment,
  a complete replacement environment,
  separate standard output and standard error on failure,
  the signal name and status one,
  capture off,
  and a start failure.
- `run-fixture-program.json`:
  program output,
  recorded calls,
  numeric containerfile order,
  target evidence tree,
  extra environment,
  background descendants gone after a normal leader end,
  the ceiling rejection with its descendant gone,
  and the three process-limit signatures.
- `process-group.json`:
  `killGroup` true for a live group and false after it ended,
  and a fixture program and descendants gone after their owner is killed with `SIGKILL`.

Every row records an `id`,
its `input`,
and its `expected` outcome.
A successful call records `{"ok":true,"value":...}`.
A rejected call records `{"ok":false,"error":{"name":...,"message":...}}`.

## Reproduction

The capture driver ran from a disposable scratch folder outside the repository
with Node `v26.15.1`,
using `node --experimental-strip-types` to import the package's TypeScript sources.
It created a temporary executable Node script implementing the fixture program modes
(`exit`,
`stderr`,
`streams`,
`join-args`,
`env-pair`,
`env-extra`,
`signal`,
`sleep`,
`stderr-exit1`,
`artifacts`,
`spawn-and-wait` and `spawn-and-exit`),
and ran every row through `runProgram`,
`runCaptured`,
`runInFixture` and `killGroup`
inside disposable `createFakePodman` fixtures under an isolated `HOME`.
The owner-killed case started a separate Node owner process with `HOME` isolated,
killed that owner with `SIGKILL`,
and observed its fixture descendant through `/proc/<pid>/stat`.
The driver wrote every file twice into two separate folders,
and `diff -rq` compared the folders byte for byte.
Both runs produced identical files.
The driver was not committed,
because the recorded rows and outcomes are the durable oracle.

The Rust tests replay these rows with the native `src/bin/bounded_tool_fixture.rs` helper,
which implements the same argument grammar without a shell or Node script,
and with disposable directories under the package build directory.

## Normalization limits

The temporary fixture program's absolute path is replaced by `<PROGRAM>`,
both in captured stream text and in rejection messages.
The captured process-limit location between `was reached: ` and `. Raise the limit`
is replaced by `<LOCATION>`,
because the control-group directory and limit belong to the host.
The confirmation that a descendant is gone reads `/proc/<pid>/stat`
so a zombie that the host has not reaped does not count as running.
All other fields,
statuses,
streams,
recorded calls,
containerfiles,
evidence files and rejection sentences are compared byte for byte.
