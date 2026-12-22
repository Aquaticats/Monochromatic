# Guest script control word fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript before the Rust port;
open:
the Rust port and its tests.

## Boundary and source revision

These fixtures capture the deterministic behavior of the guest script,
step command,
arm log and shared-folder modules at commit
`ce365d5d720bc7de3d96568c809fa2a108bbd734`.
The commit holds the TypeScript state last changed at
`96669ef1447167999594c301db8162b73ad57755`.
`index.json` records the SHA-256 digest of each source file it reads.

Captured sources:

- `package/git-policy/cli/bin/mvm-guest-script.ts`
- `package/git-policy/cli/bin/mvm-guest-detached-script.ts`
- `package/git-policy/cli/bin/mvm-guest-detached-script-the-guest-log-files.ts`
- `package/git-policy/cli/bin/mvm-guest-step-command.ts`
- `package/git-policy/cli/bin/mvm-guest-step-command-the-step-ending.ts`
- `package/git-policy/cli/bin/mvm-guest-arm-log.ts`
- `package/git-policy/cli/bin/mvm-guest-shared-folder.ts`

Test-input facts and constants come from sibling modules whose own API is outside this corpus.
`index.json` lists them as `dependencyInputs`:
`mvm-guest-backend.ts`,
`mvm-guest-bounds.ts`,
`mvm-guest-command-line.ts` and
`mvm-guest-error.ts`.
The helper module `mvm-guest-command-line.ts` is not a captured boundary;
the text it produces is only observed where an assigned module writes it,
passes it to `mvm` or reads a status back from a log.
Other `mvm` flags are excluded.

An inert `mvm` stand-in is written into each disposable case directory.
It records its argument array and answers from the case's recorded `answers`.
It starts no guest,
cloud machine or real step,
and it changes nothing outside its disposable directory.

## Fixtures

- `arm-log.json`:
  `holdsLineStartingWith`,
  `missingMarkers`,
  `requireMarkers` and
  `requireAPulledLogHoldsText` cases,
  including empty words,
  empty markers,
  markers inside longer lines,
  Unicode and rejected logs.
- `shared-folder.json`:
  `ensureTheGuestSharedFolder` with an injected runner and with the inert
  `mvm` stand-in,
  prepared-guest reuse,
  forgotten state,
  failed preparation and answer trimming and read failures.
- `step-command.json`:
  `stepTextOf`,
  `failedStepRefusal`,
  `keepTheFailedStepsOutput` and
  `runRequiredStepCommand` with the inert stand-in,
  including empty output,
  tail trimming,
  JavaScript trim boundaries,
  long output and kept-file persistence.
- `guest-script.json`:
  `guest` argument words,
  returned log text,
  nonzero refusals,
  timeout rounding boundaries,
  script quoting boundaries,
  unquoted guest names and local provider records.
- `detached-start.json`:
  `startDetachedGuestScript` written step and launch files,
  push destination prefixes,
  shared-folder calls,
  action words,
  guest name checks,
  launcher statuses and refusals,
  log name boundaries and normalized log directories.
- `guest-log-files.json`:
  `lastLineFromTheGuest`,
  `pullGuestLog`,
  guest-file probing and
  `discardGuestLog` argument words,
  output,
  absent,
  held,
  unknown and refused cases.
- `detached-await.json`:
  `awaitDetachedGuestScript` wait,
  pull order,
  empty-log refusal,
  timeout and status judgments,
  polling second look and injected errors.
- `host-path-helpers.json`:
  Node POSIX `path.join` and
  `path.basename` vectors used by the guest script helpers.

## Normalizations and limits

- Each case runs in a fresh disposable directory.
  Its absolute path appears as `<case>` in inputs and expected values;
  `REPRODUCE.md` substitutes its own disposable directory.
- File modes are recorded as `stat.mode & 0o777`,
  so owner-only `0600` is the decimal number `384`.
- The stand-in never runs concurrently with another case,
  and its recorded `answers` are part of each case's `input`.
- Process identifiers,
  clocks,
  host names and machine addresses do not appear in any expected value.
- The poll case in `detached-await.json` waits one real poll interval
  so the second look is observed;
  only its calls and result are recorded,
  not its duration.
- `startDetachedGuestScript` cases record only the `.step.sh` and `.launch.sh`
  files the module itself writes,
  not the logs of the stand-in runner.
- The shared-folder default-run case records the inert stand-in's call list
  and the shared folder log file record.

## Limitations and gaps

- Process execution is not captured:
  spawn,
  process groups,
  signals,
  deadlines and live-step cancellation remain in the TypeScript runner.
- The exported process wrappers `runStepCommand`,
  `runQuietStepCommand`,
  `runVisibleStepCommand`,
  `statusOf`,
  `answerOfHostCommand` and
  `captureHostCommand` have no pure text surface here beyond the required-step
  refusal path.
- The TypeScript tests for SIGINT and SIGTERM interruption,
  the watch before a step starts,
  and a signal after a step ended are process-control terms outside this corpus.
- File-system error messages from a missing log or failed write are not
  captured;
  the cases capture the module's own constructed refusals.
- Backend resolution from `--backend` or `MVM_BACKEND` and the virtual provider
  record reader are input facts here;
  only the resolved hostname rule is exercised.
- No live guest,
  cloud provider,
  network,
  service manager or real step was used.

## Reproduction

Run the command in `REPRODUCE.md` from the repository root.
It creates a disposable directory under `${HOME}/temp/agent`,
replays every case against the live TypeScript and compares the generated
files byte for byte with this directory.
