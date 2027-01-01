# Bounded check command reference corpus

Captured behavior of the TypeScript modules `package/git-policy/cli/bin/native-capped-scope-command.ts`
and `package/git-policy/cli/bin/native-ts-checks.ts`,
plus the tests of both modules,
before the Rust port.

The bytes were captured from the TypeScript at:

- repository commit `879c2d54de180254dbb6ec76b9501a296f7b9bf3`;
- last change to those TypeScript files,
  commit `db4f20a3f8911c6689e1e0a974721e3115a9655c`.

Every file was produced twice in separate disposable folders and compared byte for byte (`diff -r`),
including the rejection cases.

## Files

- `scope-cases.json`:
  scope names,
  `systemd-run` argument vectors,
  default caps,
  and every cap-validation refusal and acceptance branch.
- `check-result-cases.json`:
  task labels,
  unique named checks,
  failure-line selection,
  check result lines with every bound and leftover combination,
  and commit-line outcomes.
- `scope-run-cases.json`:
  `runInCappedScope` outcomes for exit status and output,
  deadline cancellation,
  stop refusal,
  accounting sampling and partial-group loss,
  working directory,
  leftover child cleanup and outside-process preservation,
  an unstartable scope program,
  and `endCappedScope` stop statuses including an unknown unit and a missing program.
- `ts-checks-cases.json`:
  `native-ts-checks` CLI outcomes for passing and failing checks,
  deadlines,
  cap and deadline refusals,
  commit lines,
  missing Git,
  suite-count refusals,
  results-directory records,
  option refusals,
  and two simultaneous runs in one second.

## Normalization limits

- Scope names made by the CLI carry a second-precise stamp and a random 32-hex run token.
  Those two fields are normalized as `gpc-check-<label>-<stamp>-<token>`;
  distinctness of two run tokens is recorded as its own boolean.
- The checkout path is recorded as `<worktree>`,
  the scratch root as `<scratch>`,
  the working directory as `<workdir>`,
  and the fixture short commit as `<head>`.
- A command program's full path is recorded as `<node>` where it was Node in the capture.
  The `systemd-run` prefix through `--` is recorded separately from the program after `--`.
- Elapsed milliseconds vary with the host.
  The corpus keeps only lower-bound assertions
  (`elapsedAtLeastMilliseconds`),
  never an exact duration.
- Recorded starts,
  calls and directory entries are sorted where concurrent checks make their order unattributable.
- `readAt` in a scope accounting sample is not compared;
  the numeric fields and counters are.
- No Markdown file digest is recorded here.

## The check list without `lint.oxlint`

On 2026-12-22 the package `package/git-policy/cli` held no TypeScript any more,
so its task `lint.oxlint` was removed.
`check-result-cases.json` was edited over its parsed JSON,
not recaptured:
`recordedCheckTasks` lost its third task,
and the passing type-check case's expected lines now say what `cargo check` prints instead of the
TypeScript type checker's `TSFILE` line and `--extendedDiagnostics` flag.
`ts-checks-cases.json` had the same three type-check sentences replaced in its lint.types case.
The TypeScript unit test wording of the other cases stays,
because those cases are packages holding `.unit.test.ts` files and no Cargo manifest.

## Limits

- The `endCappedScope` timeout sentence needs its fixed sixty-second deadline to occur in the TypeScript,
  so no capture case waits for it;
  the port tests that branch through its injectable stop runner.
- The committed corpus contains no generator.
  The two capture scripts stayed in the run scratch folder.

## The checks as one Pants command each

On 2026-12-25 the recorded check list of `check-result-cases.json` was edited over the parsed JSON,
not recaptured:
the gate no longer starts `test.unit`,
whose one Pants command canceled the other suites when one failed,
and starts `format.rust.check`,
the `test` task of `cli.container-tests`,
of `cli.e2e` and of `cli.mutation`,
each as a check of its own beside `lint.types`.

## The sidecar type checks

On 2026-12-26 the recorded check list and check lines of ``check-result-cases.json`` were edited over the parsed JSON,
not recaptured:
the gate also starts `//package/git-policy/cli.fuzz:lint.types` and `//package/git-policy/cli.bench:lint.types`,
each as a check of its own beside `lint.types`,
because both sidecar packages use public items of the wrapper,
and a moved constant broke the fuzz package in a release the gate had passed.
The checks and gate scripts also fetch the crates of those two sidecars with the other check crates.
