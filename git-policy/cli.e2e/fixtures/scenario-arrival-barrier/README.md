# Scenario arrival barrier reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
It records TypeScript behavior before the Rust port of the prepared commit barrier and landing kill fixtures.
The owner has not accepted the Rust port or these fixtures.

## Boundary and revision

The corpus was captured from the TypeScript files at revision `3e909bc1768f735e07e4d451267076a5b4a006cc`,
the last change to the captured TypeScript files.
The capture worktree was at `3c11c520ae51ddc42d40df1d500548021d28169c`.
The captured files are:

- `package/git-policy/cli/e2e/prepared-commit-barrier-fixture.ts`
- `package/git-policy/cli/e2e/landing-kill-fixture.ts`
- `package/git-policy/cli/e2e/worker-fixture.ts`
- `package/git-policy/cli/e2e/process-fixture.ts`
- `package/git-policy/cli/e2e/barrier-fixture.ts`
- `package/git-policy/cli/e2e/work-record-fixture.ts`
- `package/git-policy/cli/e2e/scenario-shared-file-fixture.unit.test.ts`
- `package/git-policy/cli/e2e/scenario-subsumption-fixture.unit.test.ts`
- `package/git-policy/cli/e2e/scenario-sigkill-fixture-the-kill-points.ts`

No live concurrency suite,
commit service,
wrapper invocation,
Git repository or network was part of the capture.
Only disposable directories under the capture run's scratch tree were written.
The prepared barrier cases start inert Node stand-ins from a disposable `wrapbin` directory;
the landing kill cases use plain recording objects and start no process.

## Fixture files

- `prepared_commit_barrier_cases.json`:
  the observed phase variable and marker file names,
  `preparedAttemptsExpectation` outputs for marker,
  settled and timeout arrivals,
  `capturedTextExpectation` outputs for matching bytes,
  absent bytes,
  missing paths,
  mismatched labels and invalid UTF-8 decoding,
  `startPreparedAttempt` cases for marker arrival and release,
  nested labels,
  settled and failed stand-ins,
  missing captured paths and a refused head read,
  and `releasePreparedAttempt` writes,
  overwrites and missing or non-directory rejections.
- `landing_kill_cases.json`:
  `killWhenLanded` arrivals `moved`,
  `settled` and `timeout`,
  the order of the service stall and victim kill calls,
  settled callback counts,
  a missing branch reference rejection,
  service stall and victim kill rejections,
  and branch tip whitespace trimming.

Each JSON file records the source revision,
the captured files and its normalization limits.

## Reproduction steps

At the recorded source revision,
run Node v26.15.1 with an uncommitted script outside the repository.
Import `startPreparedAttempt`,
`releasePreparedAttempt`,
`preparedAttemptsExpectation`,
`capturedTextExpectation`,
`killWhenLanded`,
`BARRIER_TIMEOUT_MS`
and `RECORD_TIMEOUT_MS` from the captured TypeScript files.
Create disposable roots under the run's scratch tree with isolated `HOME` and `XDG_RUNTIME_DIR`.
Build the fixed inputs recorded in these files.
For each prepared barrier case,
write the case worktree files,
place an executable Node stand-in as `realgit` answering `rev-parse HEAD` and another as `git` under the disposable `wrapbin`,
and invoke the captured functions.
For the landing kill cases,
write the loose branch reference under the disposable common directory and advance `Date.now` in the timeout case.
Serialize every output document with two-space JSON indentation and a final newline.
Run the capture twice into separate output directories and compare each file with `cmp`.
The two captures matched byte for byte for every file,
including the rejection paths.
The capture script was not committed because these fixtures are the durable oracle.

## Encoding and normalization

- `prepared_commit_barrier_cases.json` replaces every occurrence of each case root in paths,
  environments,
  messages and the finished attempt with `<root>`.
  Stand-in and real Git invocation environment maps sort by variable name.
  `startedAt` and `outcome.durationMs` in the normalized finished attempt are zeroed.
  The refused head read keeps the normalized real Git path and both streams in its message.
  Rejection rows record the error name,
  code and normalized message.
- `landing_kill_cases.json` replaces every occurrence of the case root in rejection messages.
  The timeout case advances `Date.now` so the wait reaches its deadline on the first poll.
  No process number,
  duration,
  timestamp or host identifier appears in either file.

## Covered TypeScript tests

The TypeScript tests that exercise the captured expectation functions are:

- `rejects a second agent that captured the first agent hunk too`
- `accepts two adjacent edits that land with the second agent captured bytes`
- `rejects a second agent that captured only the first edit`
- `rejects a first agent that failed as already committed`
- `rejects an agent that settled before the preparation marker`

`prepared-commit-barrier-fixture.ts` and `landing-kill-fixture.ts` have no dedicated unit test files.
Their cases come from the exported functions,
the scenario workloads that call them and the named controls in
`scenario-shared-file-fixture.unit.test.ts` and `scenario-subsumption-fixture.unit.test.ts`.

## Limitations

- The corpus does not start the wrapper service or run Git.
  The prepared barrier stand-in answers only the head query and one commit launch,
  and the landing kill cases stop at the typed service stall and victim kill boundary.
- Rust error values are strings,
  so the Rust tests compare the rejection condition and the operating-system error phrase,
  not Node's full error wording.
- The task and service files used by the Rust controls are disposable,
  and the kill cases inject recording service and victim stand-ins with no signal to any real process.
