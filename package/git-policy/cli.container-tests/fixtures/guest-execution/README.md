# Guest execution reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript before the Rust port;
open:
the Rust port and its tests.

## Boundary and source revision

These fixtures capture the deterministic behavior of the guest execution
group at commit
`2d62fe86f14607f7458401a242d814985ab8f450`.
`index.json` records the SHA-256 digest of each source file it reads.

Captured sources:

- `package/git-policy/cli/bin/mvm-guest-host-command.ts`
- `package/git-policy/cli/bin/mvm-guest-live-steps.ts`
- `package/git-policy/cli/bin/mvm-guest-whole-run.ts`
- `package/git-policy/cli/bin/mvm-guest-step-command.ts`
- `package/git-policy/cli/bin/mvm-guest-step-command-the-step-ending.ts`
- `package/git-policy/cli/bin/mvm-guest-script.ts`
- `package/git-policy/cli/bin/mvm-guest-shared-folder.ts`
- `package/git-policy/cli/bin/mvm-guest-detached-script.ts`

Test-input facts and constants come from sibling modules whose own API is
outside this corpus.
`index.json` lists them as `dependencyInputs`:
`mvm-guest-options.ts`,
`mvm-guest-backend.ts`,
`mvm-guest-command-line.ts`,
`mvm-guest-bounds.ts` and `mvm-guest-error.ts`.

## Fixtures

- `whole-run.json`:
  `runWholeGuestRun` order,
  keep-guest messages,
  creation refusal,
  work and destruction refusals and the destruction-failed line.
- `host-command.json`:
  `host` logs and refusals,
  `recipe` argument words,
  `pushWorktreeSnapshot` removal of an old snapshot,
  the `tar` and `mvm push` arrays and the two logs.
- `step-executor.json`:
  `runStepCommand`,
  `runRequiredStepCommand`,
  `runQuietStepCommand`,
  `runVisibleStepCommand`,
  `statusOf`,
  `answerOfHostCommand`,
  `captureHostCommand` and `readLog`,
  including nonzero exits,
  signals,
  timeouts,
  start refusals and kept failed logs.
- `live-steps.json`:
  watch listener counts while a step starts and while it is held,
  SIGHUP,
  SIGINT and SIGTERM driving the process exit as the signal would,
  the stop line naming each group,
  stopping every live step,
  and silence after a step ended.
- `guest-cli-hooks.json`:
  options and backend composition,
  the single guest script command and its refusal,
  shared-folder preparation and refusal,
  and detached completion by injected last-line and pull readers.

## Normalizations and limits

Each capture ran twice in separate disposable directories
(`run1b`,
`run2`) and `diff -rq` reported no differences.
Only these normalizations were applied:

- Every disposable case directory appears as `<case>` in inputs and expected values.
- The repository root appears as `<repo>` in recipe argument words.
- Each interrupt case replaces the started process group number with
  `<pid-1>` and `<pid-2>`.
- `pushWorktreeSnapshot` checks that the old `snapshot/stale.txt` was removed
  and that `logs/snapshot` exists and that both logs exist,
  but does not copy the snapshot's entire content into the fixture.
- The TypeScript failure message spells a missing program
  `spawn no-such-program-for-guest-execution ENOENT` and a timed-out
  `answerOfHostCommand` ends with `timedOut: true`.
  The Rust port produces its own OS-text spelling and reports the same
  outcome record;
  those tests normalize only the OS-text sentence.
- Signals,
  timeouts and the one poll in completion use real short waits;
  no clock value or host process identifier appears in the expected record.
- Failed copies,
  permission errors and snapshots with `tar` failure are not
  captured;
  `pushWorktreeSnapshot`'s snapshot copy is covered by
  existence checks alone.

No guest,
`mvm`,
service manager,
network,
host installer or real user state was touched.
The only programs started are Node stand-ins and short-lived shell stand-ins
inside disposable folders under the capture scratch folder.

## Reproduction

The capture probe was a disposable TypeScript program run with Node's type
stripping under the scratch folder of the run that produced these files.
Its kept copy is in the run report (`keep/capture.ts` would exceed the
fixture set,
so the fixture list and normalization above are the durable
record).
Run it twice from the repository root with two output directories and compare
the output directories with `diff -rq`.

## Limitations and gaps

- Process execution in Rust cannot reproduce Node's `spawn ... ENOENT` text:
  the Rust tests compare the typed outcome and normalize that OS sentence.
- The live-step tests in Rust use the shared supervisor's signal relay and
  process group stop;
  the TypeScript fixture records only the externally
  observable stderr,
  ending signal,
  stopped groups and log files.
- A missing program's `answerOfHostCommand` in TypeScript sets `problem`
  with Node's sentence;
  Rust records the OS error text in the same field.
- `pushWorktreeSnapshot` fixture cases cover the successful command arrays,
  removal of the stale snapshot entry and both logs;
  the copy of every
  wrapper crate file is checked by the existing wrapper snapshot tests.
- `step-timeout` corrects the captured value after a disposable TypeScript
  run with a closed inert `PATH` returned `-1` in 206 ms.
  `awaitStepCommand`'s stopped branch throws `GuestDriverError` with the
  deadline sentence,
  but its `endedOrRefused` race lets the killed child's
  close event win before the five-second grace sentinel resolves.
  The port reports the deadline sentence the TypeScript branch names;
  the correction and the observed race are open findings in the run report.
