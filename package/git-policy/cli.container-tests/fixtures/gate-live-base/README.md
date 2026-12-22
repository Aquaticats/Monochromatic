# Gate live base reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript before any Rust edit for the gate-live-base port group of issue 6360,
then implemented in the Rust `gate_live_base` module and its nextest controls.
Open:
owner review and the gate helper wrapper binary binding owned by the integrating session.

## Rust API and source files

- `package/git-policy/cli.container-tests/src/gate_live_base.rs`:
  public `LiveBase` with `new`,
  `with_context_base`,
  `context_base`,
  `Default`,
  `TestBaseLayers::run_command`,
  `TestBaseLayers::create_build_context`,
  `TestSelectionArguments::select_tests_arguments` and
  `GateCommandLayer::run`.
- `package/git-policy/cli.container-tests/src/lib.rs`:
  the ordered `pub mod gate_live_base;` declaration with its doc comment.
- `package/git-policy/cli.container-tests/src/bin/gate_live_base_recording_stand_in.rs`:
  native recording stand-in answering the captured `node -e` script shapes.
- `package/git-policy/cli.container-tests/tests/gate_live_base_reference_cases.rs`:
  nextest entry with the fixture digest control and module declarations.
- `package/git-policy/cli.container-tests/tests/gate_live_base_reference_support/`:
  typed corpus readers,
  stand-in helpers,
  the four captured layer replays and edge branch controls.

The `LiveBase` implementation reuses
`base_image_command_process::run_command`,
`DefaultGateCommandLayer` and
`mutation_plan_campaign_pass_commands::select_tests_arguments`.
The older `campaign_files_build::select_tests_arguments` was checked and left untouched,
because it trims with Rust rules and returns `CampaignFilesError`.

## Terms covered by each TypeScript test and captured case

- `package/git-policy/cli/bin/native-test-base.unit.test.ts`,
  `native-test-base.ts`,
  `native-test-base-the-base-image.ts`,
  `native-test-base-download-control.ts`,
  `native-verification-process.ts` and
  `native-container-scratch.ts`:
  command capture,
  `allowFailure`,
  nonzero and signal outcomes and refusals,
  missing program,
  deadline refusal,
  explicit environment and inherited working directory,
  temporary context naming,
  base creation and cleanup on success and failure.
- `package/git-policy/cli/bin/native-gate-run.unit.test.ts` and
  `native-gate-run.ts`:
  `runGateCommand` and `runGateCommandOrThrow` over success,
  nonzero,
  timeout,
  missing program,
  signal ending,
  explicit environment and working directory,
  inherited working directory,
  status and both captured streams,
  timeout flag and `problem` field.
- `package/git-policy/cli/bin/native-pass-one.unit.test.ts` and
  `native-pass-one.ts`,
  with `selectTestsArguments` from the mutation engine:
  the slow binary target constant,
  reaching library modules and importer closure,
  test target selection,
  command insertion before the first bare `--`,
  empty scopes,
  glob scopes,
  undeclared library files,
  empty and whitespace filterset refusals,
  and the ECMAScript trim distinction where U+FEFF is trimmed and U+0085 is kept.

## Named comparisons

- TypeScript `runCommand` against `LiveBase::run_command` over
  `cases/test-base-layers.json`,
  with the `node -e` shape answered by `gate_live_base_recording_stand_in`.
- TypeScript `createNativeContext` against `LiveBase::create_build_context` over
  `cases/context-cleanup.json`.
- TypeScript `runGateCommand` and `runGateCommandOrThrow` against `LiveBase::run` over
  `cases/gate-command.json`.
- TypeScript `selectTestsArguments` and `passOneFor` against
  `LiveBase::select_tests_arguments` and `rust` `pass_one_for` over
  `cases/selection.json`.
- Captured error class names are compared with the trait boundary mapping:
  `CommandStoppedAtItsDeadlineError` maps to `NativeVerificationError`
  while its sentence stays exact,
  and `CargoMutantsToolingError` and `NativeGateError` keep their names.

## Boundary and revision

The captured source revision is `9d78fe0a37abd263bfef4b5f7e7d4f8239f4a0fb`.
`index.json` records each covered source file and each fixture file with its SHA-256 digest and byte count.

The corpus freezes the TypeScript execution layers that the ported LiveBase struct implements:

- `package/git-policy/cli/bin/native-test-base.ts`,
  `native-test-base-the-base-image.ts` and
  `native-test-base-download-control.ts` with their imported
  `native-container-scratch.ts`,
  `native-verification-process.ts`,
  `command-deadline.ts`,
  `process-group-stop.ts` and
  `container-limits.ts`:
  the `runCommand` behavior behind `TestBaseLayers::run_command`,
  and the `createNativeContext` cleanup behind `TestBaseLayers::create_build_context`.
- `package/git-policy/cli/bin/native-gate-run.ts` with `native-gate-error.ts` and
  `native-release-host-control-requirements.ts`:
  `runGateCommand` and `runGateCommandOrThrow` behind `GateCommandLayer::run`.
- `package/git-policy/cli/bin/native-pass-one.ts` with
  `package/mutation-test/cli-cargo-mutants/src/campaign-files.ts`,
  `rust-test-scope.ts`,
  `error.ts`,
  `excluded-mutants.ts` and
  `constants.ts`:
  `selectTestsArguments` and `passOneFor` behind `TestSelectionArguments`.

## Fixture groups

- `cases/test-base-layers.json`:
  captured success,
  nonzero with and without `allowFailure`,
  signal-ended with and without `allowFailure`,
  missing program,
  deadline refusal,
  uncaptured output,
  explicit environment with and without a marker,
  and inherited working directory.
- `cases/gate-command.json`:
  `runGateCommand` and `runGateCommandOrThrow` over success,
  nonzero,
  timeout,
  missing program,
  explicit environment and working directory,
  inherited working directory,
  and a signal-ended child including the refusal text.
- `cases/selection.json`:
  direct `selectTestsArguments` command insertion and rejection cases,
  including JavaScript `trim` whitespace distinctions,
  and `passOneFor` scope,
  filterset,
  command insertion,
  slow-target exclusion and every validation rejection over the synthetic crate in
  `inputs/gate-live-base-crate/`.
- `cases/context-cleanup.json`:
  `createNativeContext` base creation,
  prefix placement,
  cleanup after success,
  and cleanup when the body throws.

## Inputs and normalization

`inputs/gate-live-base-crate/` stores synthetic sample Rust and manifest sources as
`*.rs.fixture` and `Cargo.toml.fixture` so their bytes stay unchanged.
Tests materialize them in a disposable folder by removing the suffix.

The capture normalized only these fields:

- the fixture executable is a symlink named `node` in a disposable bin folder,
  recorded as `fixture-node` (absolute) or `node-on-path`;
- disposable working directories are `<working-directory>`,
  and inherited process working directories are `<inherited-cwd>`;
- a missing program is `definitely-no-such-program-gate-live-base-fixture`;
- an operating-system spawn failure suffix is `<spawn-error>`;
- context cleanup records only booleans and the thrown text.

No timing,
elapsed duration,
process id,
random suffix or live host state appears in the corpus.
No Podman,
container,
image pull,
image build,
network request,
systemd unit or external service ran during capture.

## Limitations

- Timing is not compared beyond the fixed deadline values and the deadline refusal sentence.
- The node executable is a real Node process during capture;
  Rust controls run the native `gate_live_base_recording_stand_in` helper under the same `node -e` argument shape,
  so the script strings are interpreted by the helper rather than by Node.
- The `TestBaseLayers::run_command` trait returns `NativeVerificationError`,
  so the TypeScript `CommandStoppedAtItsDeadlineError` class name cannot cross that trait boundary.
  Its sentence is preserved exactly,
  and the trait's error name is checked as `NativeVerificationError` in that one case.
- The gate command signal problem sentence follows Node's `execFile` failure shape
  `Command failed: <program and arguments>\n`,
  because the shared supervisor reports a signaled child without a problem sentence.
  For a missing program,
  the captured token `<spawn-error>` replaces only the operating-system detail,
  and the Rust control requires the stable surrounding sentence and a non-empty detail.
- The TypeScript capture probes are not committed as generators;
  the committed inputs and normalized outputs are the durable oracle.
- No Podman,
  image pull,
  image build,
  container run,
  network request,
  systemd unit or real user state is used by the Rust controls.
