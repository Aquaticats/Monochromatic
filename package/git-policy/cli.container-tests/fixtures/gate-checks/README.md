# Gate checks dispatch reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript before any Rust edit for the gate-checks port group of issue 6360.
Open:
the Rust port and its control evidence.

## Boundary and revision

The captured source revision is `9f34c2218c4869e9604c78d8e259c06ed90975a5`.
`index.json` records the digest and size of every covered TypeScript source and every fixture file.

The corpus freezes these TypeScript modules:

- `package/git-policy/cli/bin/native-gate-checks.ts`:
  `gateCheckDeadlineMilliseconds`,
  `gateStopGraceMilliseconds`,
  `clippyPassedLine` and `runGateChecks`.
- `package/git-policy/cli/bin/native-gate-main.ts`:
  `gateRefusalExitCode`,
  `printLine` and `runGateMain`.
- `package/git-policy/cli/bin/native-gate-run.ts`:
  `stepNameOf`,
  `runGateCommand` and `runGateCommandOrThrow`,
  captured on inert Node processes and scripted spawn and timeout failures.
- `package/git-policy/cli/bin/native-gate-checks-start.ts`,
  with the caps helpers it reads in `native-capped-scope-command.ts`,
  `native-gate-caps.ts`,
  `native-check-answers.ts` and `native-gate-run.ts`:
  constants,
  `checkedScopeCaps`,
  `checksUnitArguments` and `startChecksBesideGate`.
- `package/git-policy/cli/bin/native-pass-one.ts`:
  `slowTestTargets` and `passOneFor`,
  on the synthetic crate under `inputs/pass-one-crate/`.
- `package/git-policy/cli/bin/native-test-base.ts`,
  `native-test-base-the-base-image.ts` and `native-test-base-download-control.ts`,
  with their local helpers:
  `localImageIds`,
  `pullCachyosLatest`,
  `ensureTestBase`,
  `ensureEndToEndBase`,
  the exact `podman build` and `podman run` invocations,
  printed lines,
  exit statuses and refusals.
- The Containerfile and lock checks of `package/git-policy/cli/bin/native-test-base.unit.test.ts`:
  installed packages,
  the Rust toolchain rules,
  the browserslist lock absence checks and the derived base instructions.

## Fixture groups

- `pair.json`:
  constants and every deterministic branch of `runGateChecks`,
  including start order,
  waiting for Clippy after a failing suite,
  both failures,
  non-Error rejection text,
  null status,
  trimmed diagnostics and the bound message for a check that never settles.
- `main.json`:
  returned status,
  reported `NativeGateError` refusal,
  rethrown defects and plain values,
  and printed lines.
- `command.json`:
  step naming and gate command outcomes for success,
  nonzero exit,
  missing program and timeout,
  with the stable refusal sentences.
- `checks-start.json`:
  checks constants,
  accepted and rejected `ScopeCaps`,
  exact `checksUnitArguments` arrays,
  and five `startChecksBesideGate` cases with the start record bytes,
  printed lines,
  recorded stand-in invocation and refusal paths.
- `pass-one.json`:
  pass-one scope,
  filterset and command insertion over the synthetic crate,
  including the excluded slow binary target,
  a command without a bare `--`,
  and every validation rejection.
- `test-base.json`:
  local image ID reading,
  pull success,
  pull refusal with a kept local copy,
  pull refusal with no copy,
  resolver refusal,
  existing and built derived bases,
  full gate base pull and build invocations,
  missing or malformed lock refusals,
  missing Containerfile error,
  Containerfile rule results and download-control cases,
  including its build and run invocations and argument refusals.

## Inputs and normalization

`inputs/` holds byte-identical copies of the Containerfiles,
lock files,
download programs and scripts read by the captured functions.
`inputs/pass-one-crate/` stores synthetic source and manifest fixtures with
`.rs.fixture` and `Cargo.toml.fixture` names;
tests materialize them in a disposable folder by removing the suffix.

The capture probe normalized only these fields:

- disposable case roots become `<root>`;
- the temporary podman build context folder becomes `<context>`;
- a spawn error suffix after the stable refusal prefix becomes `<spawn-error>`;
- malformed JSON parser detail becomes `<JSON.parse error>`;
- the missing Containerfile error message becomes `<runtime error: Error ENOENT>`;
- inherited `TMPDIR` is fixed to `/fixture-inherited-tmp`
  and `CONTAINER_LIMIT_DISK_WEIGHT` is `off`.

No timing,
elapsed duration,
process id,
random identifier or live host state appears in the corpus.
No systemd unit,
container,
image pull,
image build,
network request or guest ran while capturing.

## The check list without `lint.oxlint`

On 2026-12-22 the package `package/git-policy/cli` held no TypeScript any more,
so its task `lint.oxlint` was removed.
`checks-start.json` was edited over its parsed JSON,
not recaptured:
every `started.json` record in `startCases` lost its third check,
the `//package/git-policy/cli:lint.oxlint` task with label `package-git-policy-cli-lint-oxlint`,
so each record lists the remaining `test.unit` and `lint.types` checks.
No other field of this file changed.

## Limitations

- Timing values are not compared beyond the fixed deadline and grace numbers.
- The stand-in `systemd-run`,
  `node` and `podman` programs answered from a scripted response queue;
  their behavior is a stand-in and no claim about real image or unit behavior rests on it.
- The TypeScript generator probes are not committed;
  the committed inputs and normalized outputs are the durable oracle.
- The source-shape assertion that `native-test-base.ts` reads the lock is replaced by
  runtime cases whose toolchain build argument comes from the captured lock file.
- The Containerfile package helper reproduces the TypeScript test helper's quoted-word split,
  so its installed package list also holds continuation tokens;
  tests should assert the named tools are present rather than comparing that whole list.

## The checks as one Pants command each

On 2026-12-25 the start records of `checks-start.json` were edited over the parsed JSON,
not recaptured:
the gate no longer starts `test.unit`,
whose one Pants command canceled the other suites when one failed,
and starts `format.rust.check`,
the `test` task of `cli.container-tests`,
of `cli.e2e` and of `cli.mutation`,
each as a check of its own beside `lint.types`.

## The sidecar type checks

On 2026-12-26 the recorded check list and check lines of ``checks-start.json`` were edited over the parsed JSON,
not recaptured:
the gate also starts `//package/git-policy/cli.fuzz:lint.types` and `//package/git-policy/cli.bench:lint.types`,
each as a check of its own beside `lint.types`,
because both sidecar packages use public items of the wrapper,
and a moved constant broke the fuzz package in a release the gate had passed.
The checks and gate scripts also fetch the crates of those two sidecars with the other check crates.
