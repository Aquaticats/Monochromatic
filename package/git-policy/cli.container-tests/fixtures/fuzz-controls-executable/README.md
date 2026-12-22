# Fuzz controls executable reference fixtures

Status:
unapproved and non-final.
This is the reference capture for issue 6360;
the owner has not accepted the Rust executable or these fixtures.

## Boundary and revision

The corpus freezes the process behavior of
`package/git-policy/cli.fuzz/bin/planted-controls.ts`
when it runs as an executable over disposable fixture repositories.
It captures repository source resolution from the script location,
working directory evidence resolution,
scratch cleanup,
the baseline control run,
all named planted defects and their evidence,
the inert cargo invocation contracts,
and every refusal branch the executable reaches.
Captured from commit
`73aaa824c7045586738cd5319d9ea6e426156007`.
`source.json` records each of the ten TypeScript source files'
path,
byte size and SHA-256 digest at that revision.

The capture imported and ran the actual TypeScript modules in fresh disposable fixture repositories.
It replaced only the external `cargo` program with a Node stand-in that returns recorded streams,
exit status or termination signal,
records each invocation's arguments,
working directory,
`CARGO_TARGET_DIR` and five copied `cli.fuzz` inputs,
and appends its call log beside itself.
No real cargo build,
nextest run,
generator control,
mutation campaign,
fuzz campaign or container started.

## Fixture files

- `source.json`:
  captured source revision and the ten TypeScript files the executable reads.
- `fuzz-controls-executable.json`:
  eleven process cases.
  Each case records its inputs
  (`arguments`,
  `cargoPresent`,
  `sourcesOnly`,
  `overrides`,
  `moduleEdits` and the inert `outcomes` sequence)
  and its normalized expected result:
  exit `status`,
  `stdout`,
  the semantic error line in `stderr`,
  `error` name and message or `null`,
  `evidenceFiles` content,
  `invocations`,
  and the `scratchEntries` left in the scratch base.

Cases cover:

- `all-named-controls-noticed`:
  the unplanted baseline,
  all twenty-eight named plants noticed,
  every planted log and `results.json`,
  and all twenty-nine inert cargo invocations.
- `baseline-status-fails` and `baseline-zero-passed`:
  the unplanted refusal with `baseline.log`.
- `two-unnoticed-plants`:
  every plant runs and the final unnoticed refusal names the two defects.
- `edit-matches-zero` and `edit-matches-two`:
  the exact-once edit refusal before the affected plant runs.
- `missing-module` and `duplicate-module`:
  source module resolution refusals by crate and module name.
- `cargo-start-failure`:
  a missing cargo program refuses the baseline controls run.
- `copy-inputs-missing`:
  a source-only fixture repository copies no snapshot entry and refuses with the count of missing entries.
- `extra-arguments-ignored`:
  command words are accepted and ignored as the TypeScript script does.

## Normalizations

- `<root>` replaces the disposable copy root in errors,
  evidence files and invocation records.
- `<workingDirectory>` replaces the fixture working directory.
- `<evidence>` replaces the retained evidence directory.
- `<repository>` replaces the fixture repository root in Node stack frames.
- Node stack frames,
  source snippets and the Node version line are removed from `stderr`;
  the error class and sentence stay in `stderr` and `error`.
- `stdout`,
  evidence file text and invocation records keep their exact trailing newlines.
- No timings,
  host names,
  user names,
  process ids or random temporary-root identifiers appear.
- All other stdout,
  stderr error line,
  exit status,
  evidence text and invocation text are exact TypeScript output.

## Limitations and gaps

- The capture probe is not committed (`SCR`,
  `NMJ`).
- The cargo stand-in tests the TypeScript executable,
  outcome parsing and evidence logic,
  not a real nextest run.
- The TypeScript script has no controls deadline;
  the Rust executable carries a bounded controls deadline,
  so timeout refusal paths stay in module tests.
- The shared Rust supervisor truncates captured output at its own capture limit,
  where TypeScript throws on output over its capture limit.
  This corpus holds no oversized output case.
- The capture ran with Node v26.15.1.
