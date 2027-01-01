# Scope result checks fixtures

These fixtures capture the pure TypeScript behavior of the check result group for issue 6360.
The captured source revision is `392d0f685a746ea3fcd5407dd1d0f78d623cc1c1`.
`index.json` records every captured source file and every fixture file with its SHA-256 digest and size.

The boundary covers:

- `package/git-policy/cli/bin/native-check-answers.ts` and its unit test.
- `package/git-policy/cli/bin/native-check-answers-reading.ts`.
- `package/git-policy/cli/bin/native-check-commit-line.ts`.
- `package/git-policy/cli/bin/native-check-ran-what-it-says.ts`,
  `native-check-ran-what-it-says-the-ran-expectations.ts` and its unit test.
- The behavior those files call:
  `native-gate-paths.ts`,
  `native-gate-run.ts`,
  `native-gate-error.ts`,
  `native-release-host-control-requirements.ts`
  and `native-check-scope-bound-lines.ts`.
- The current outputs they involve:
  `native-ts-checks.ts`,
  `package/test-harness/core/src/describe.ts`,
  `package/test-harness/core/src/it.ts`,
  `package/test-harness/core/src/verdict.ts`,
  `package/logger/core/src/tagged.ts`
  and `package/logger/core/src/sink/console.ts`.

## Fixture groups

- `answers.json`:
  task labels,
  unique named checks,
  answer folder and file naming,
  schema version and recorded task constants,
  exact bytes of a start record and two answer records and an end record,
  reader round trips,
  missing and running answers,
  another gate's folder ignored,
  and malformed or truncated start,
  answer and end records.
- `commit-line.json`:
  checkout root found through a directory marker or a file marker,
  nearest marker,
  missing marker,
  nonzero exit with quoted last lines,
  empty and whitespace-only stdout,
  Unicode byte order mark trimming,
  a refused start,
  and the recorded Git argument array and promptless environment.
- `ran-what-it-says.json`:
  unit test file pattern and discovery over disposable trees,
  including nested files,
  hidden paths the TypeScript glob skips,
  `node_modules` and `.expensive.` exclusions
  and code unit sorting;
  suite line counting over complete,
  truncated and malformed output;
  passing and refused task lines for package,
  repository and type-check tasks.
- `named-expectations.json`:
  named suite and test expectations checked against complete,
  truncated and malformed suite lines.
  This group extends the TypeScript counter,
  which only reports a suite count,
  so its expected missing lists state the required behavior rather than a TypeScript capture.

## The check list without `lint.oxlint`

On 2026-12-22 the package `package/git-policy/cli` held no TypeScript any more,
so its task `lint.oxlint` was removed.
`answers.json` was edited over its parsed JSON,
not recaptured:
`recordedCheckTasks` and the default named-checks case lost the third task,
and that case's name lists the two remaining task names.
`ran-what-it-says.json` had its two type-check cases' three sentences replaced with what `cargo check` prints,
because `lint.types` now runs `cargo check --all-targets --locked --offline`.

## Normalization limits

- The disposable case root is recorded as `<case>` in messages,
  paths and recorded Git arguments.
- Reader failure text after `could not be read: ` or
  `is not JSON, so what it says cannot be read: ` is recorded as `<runtime-error>`,
  because Node and Rust phrase parser and filesystem errors differently.
- A refused Git start records `<start-error>`,
  because Node and Rust phrase a missing program differently.
- No timing value is compared.
- The TypeScript commit line uses a fixed ten-minute Git bound.
  Its timeout branch was read from the producer source and is covered by a Rust test that injects
  a timed-out outcome rather than waiting ten minutes.
- The captured trees contain no symbolic links.
  The Rust walker reads each entry's own type and does not follow links.
- The no-marker commit-line case searches upward to the filesystem root in the TypeScript capture.
  The Rust replay bounds that upward search at the disposable case root,
  because the package build folder lies inside this repository's checkout.
- All Git programs in the capture are inert stand-ins in the disposable scratch folder.
  No real repository,
  service,
  commit,
  network
  or host change was used.

## Reproduction

The corpus was captured before any Rust edit by a disposable Node process that imported the named
TypeScript modules from the revision above.
Every consistent case was captured into two separate disposable directories and compared byte for byte
with no differences,
including the rejection paths.
No TypeScript generator is committed.
The capture script and its stand-in binaries lived only in the run's scratch folder and were removed.

Replay the captured cases with the package Rust tests:

```sh
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- check_results
```

## The checks as one Pants command each

On 2026-12-25 the recorded check list of `answers.json` was edited over the parsed JSON,
not recaptured:
the gate no longer starts `test.unit`,
whose one Pants command canceled the other suites when one failed,
and starts `format.rust.check`,
the `test` task of `cli.container-tests`,
of `cli.e2e` and of `cli.mutation`,
each as a check of its own beside `lint.types`.

## The sidecar type checks

On 2026-12-26 the recorded check list and check lines of ``answers.json`` were edited over the parsed JSON,
not recaptured:
the gate also starts `//package/git-policy/cli.fuzz:lint.types` and `//package/git-policy/cli.bench:lint.types`,
each as a check of its own beside `lint.types`,
because both sidecar packages use public items of the wrapper,
and a moved constant broke the fuzz package in a release the gate had passed.
The checks and gate scripts also fetch the crates of those two sidecars with the other check crates.
