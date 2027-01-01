# Fuzz controls reference fixtures

Status:
unapproved and non-final.
This is the reference capture for issue 6360;
the owner has not accepted the Rust port or these fixtures.

## Boundary and revision

The corpus freezes the pure generator and outcome behavior of `package/git-policy/cli.fuzz/bin/planted-controls.ts`,
`planted-dependent-version.ts`,
`planted-markdown.ts`,
`planted-table.ts` and `running-the-generator-controls-in-a-copy.ts`.
Captured from commit `392d0f685a746ea3fcd5407dd1d0f78d623cc1c1`.
`source.json` records each source file's path,
byte size and SHA-256 digest at that revision.

The capture imports the actual TypeScript modules in disposable fixture trees.
It replaces only the external `cargo` program with a Node stand-in that returns recorded streams,
exit status or termination signal,
and records its arguments,
working directory,
`CARGO_TARGET_DIR` and the presence of the five copied `cli.fuzz` inputs.
No cargo build,
nextest run,
generator control,
mutation campaign,
fuzz campaign or container started.

The boundary excludes the snapshot image build,
the fuzz target build,
a real cargo nextest run,
a real repository copy and container starts.
The copy behavior of `copyInputs` and `wrapperSnapshotEntries` is frozen separately
in [`../fuzz-plan-inputs/README.md`](../fuzz-plan-inputs/README.md).

## Fixture files

- `source.json`:
  captured source revision and the ten TypeScript files read by the capture.
- `plants.json`:
  the three plant arrays (`dependentVersionPlants`,
  `markdownPlants`,
  `plants`),
  including every defect name,
  crate,
  module and edit pair.
- `edit-cases.json`:
  cases for the `planted` edit function,
  covering unique replacement,
  missing and repeated matches,
  overlapping patterns,
  empty `from`,
  JavaScript replacement patterns (`$$`,
  `$&`,
  ``$` ``,
  `$'` and `$1`),
  sequential edits and line endings.
  Each case records the text,
  plant name and the literal result or the exact `NativeVerificationError` name and sentence.
- `outcome-cases.json`:
  cases for `controls` and its nextest result-line scan.
  Each case records the fake cargo input `outcome` (stdout,
  stderr,
  status or signal),
  whether the working directory exists,
  the normalized expected `ControlsOutcome` or error under `expected`,
  and the recorded invocation record.
  Cases cover passing and failing lines,
  `FAIL + LEAK`,
  repeated failure recap,
  status absent after a signal,
  JavaScript whitespace,
  near-miss lines,
  names containing spaces,
  CRLF and a missing working directory.
- `planted-cases.json`:
  six complete `planted-controls.ts` runs over fresh disposable copies,
  covering all noticed plants,
  baseline nonzero status,
  baseline with zero passing lines,
  two unnoticed plants,
  an edit matching zero times and an edit matching twice.
  Each case records the scenario inputs,
  normalized stdout and stderr,
  the typed error name and message,
  every evidence file's content and every fake cargo invocation.

## Normalizations

- `<root>` replaces the disposable copy root in planted results,
  edit error file paths and outcome-case invocation paths.
- `<repository>` replaces the copied fixture repository root in Node error stack text.
- `<workingDirectory>` replaces a scenario's working directory.
- `<evidence>` replaces the evidence directory path in stdout and error messages.
- No timings,
  host names,
  user names,
  process ids or random temporary-root identifiers appear.
- All other stdout,
  stderr,
  status,
  failed name order,
  evidence text and invocation text are exact TypeScript output.

## Limitations and gaps

- The capture probe is not committed (`SCR`,
  `NMJ`).
- The cargo stand-in tests the TypeScript process and outcome logic,
  not a real nextest run.
- Node stack frames in `planted-cases.json` stderr are retained after path normalization;
  the Rust tests compare the semantic error name and message,
  stdout,
  status,
  evidence and invocation fields.
- A real `controls` deadline is not present in TypeScript;
  the Rust runner takes a deadline parameter so no caller waits without a bound.
- The shared Rust supervisor truncates captured output at its own capture limit,
  where TypeScript throws on output over its capture limit.
  The corpus holds no oversized output case.
- The TypeScript capture ran with Node v26.15.1.
