# Gate live base reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript before any Rust edit for the gate-live-base port group of issue 6360.
Open:
the Rust LiveBase implementation and its nextest controls.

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
- disposable working directories are `<working-directory>`, and inherited process working directories are `<inherited-cwd>`;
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
  so the TypeScript `CommandStoppedAtItsDeadlineError` class name cannot cross that trait boundary even though its sentence is preserved.
- The TypeScript capture probes are not committed as generators;
  the committed inputs and normalized outputs are the durable oracle.
