# Git container campaign workflow fixtures

## What this corpus fixes

This corpus holds reference inputs and expected outputs for the composed native mutation campaign workflow of
`package/git-policy/cli/bin/mutate-native-container.ts`.
It was captured from the TypeScript implementation before the Rust workflow module existed,
at commit `b2d331183bd3312fb277dc2ac5c9ea1e42f05fec`.
Every case names its inputs and its expected result in `workflow.json`.

The corpus covers:

- campaign definition composition from arguments,
  environment,
  limits and the pass-one selection,
- accepted and rejected arguments through the shared option parsers,
- gate proof lookup for the baseline decision,
- `beforeBuild` planted controls decisions:
  skip,
  existing proof,
  deferred beside unit,
  ended beside unit,
  local runs with an unreadable or unpublished record and a failed run,
- `afterReport` validation of pending,
  validated,
  unvalidated,
  lost and invalid obligations,
- the manifest callback with pass one,
  pass two,
  baseline proof and a deferred obligation.

## Sources

The captured TypeScript sources are listed with their SHA-256 digests and byte sizes in `workflow.json`.
The capture also exercises these shared TypeScript modules through that script:

- `package/mutation-test/cli-cargo-mutants/src/campaign-files.ts`
- `package/mutation-test/cli-cargo-mutants/src/campaign-runner.ts`

## Files

- `workflow.json`:
  the fixture controls table,
  its digest,
  the fixture harness identity,
  the fixture image ID,
  the container arguments and the recorded limits,
  plus the definition,
  baseline proof,
  hook and refusal cases.

The pass-one case copies the sample crate in
`package/git-policy/cli.mutation/fixtures/git-mutation-options/fixture-crate`,
stripping the `.fixture` suffix in a disposable folder.
All other fixture inputs are written from `workflow.json`.
No file holds a TypeScript generator.

## Reproduction

The capture ran with Node `v26.15.1` and built-in TypeScript type stripping.
It used a closed fake `PATH` containing no programs,
an isolated `HOME` and `XDG_RUNTIME_DIR` below the disposable capture root,
and a disposable Node loader that replaced only these imports with local inert stand-ins:

- `@monochromatic-dev/mutation-test-cli-cargo-mutants/ts` `runCampaign`:
  records the definition instead of running containers,
- `native-planted-controls-harness.ts`:
  supplies the fixture harness identity `harness-fixture-a`,
- `native-planted-controls.ts`:
  supplies the fixture controls table and records or fails the control run instead of running Podman,
- `native-planted-controls-unit.ts`:
  answers unit state from the case input instead of asking systemd.

Every case ran in a fresh disposable working directory below `$HOME/temp/agent`.
The capture ran twice into separate output and work folders.
`diff --recursive` compared the two output folders byte for byte and reported no differences.
The disposable capture script and loader were not committed.

The Rust tests replay this file with:

```sh
# package/git-policy/cli.mutation/fixtures/run-git-container-campaign/README.md
pants --no-pantsd run //package/git-policy/cli.mutation:test.selected -- run_git_container_campaign
```

## Normalization limits

Only these replacements were applied while capturing:

- the disposable case directory in paths,
  lines and errors became `<root>`,
- the repository root in the scratch base became `<repo>`,
- the runtime detail after a Node filesystem error code became `<runtime-error>`,
- the generator replaced the planted controls table,
  harness identity,
  control runner,
  unit inspector and `runCampaign` with local inert stand-ins.

No clock,
duration,
process identifier,
random value or user name is part of an expected result.

## Limitations and shared boundaries

- No Podman command,
  container,
  systemd unit or mutation campaign ran.
- The fixture controls table and harness identity are small inert inputs.
  They do not equate the Rust planted controls table or the Rust harness identity with the TypeScript ones.
  Their own fixtures cover those modules.
- The Rust workflow tests compare the gate proof decision and error mapping.
  The shared gate proof reader writes its diagnostic lines to process standard output and exposes no public
  sink-taking entry point,
  so the captured baseline diagnostic lines are not replayed through an injected sink.
- The shared gate proof limit reader and gate proof reader write some diagnostic lines to process streams.
  The capture keeps its stderr line from the limit reader,
  while the Rust replay filters that shared-reader stderr line because the workflow effects cannot intercept it.
- The shared `CampaignHooks` trait returns a plain value for `baselineProof` and a message string for the other hook
  errors.
  The Rust workflow keeps a typed baseline proof result for its own tests and reports the shared trait boundary as a
  limitation for the outer runner.
- The separate planted evidence,
  planted guards,
  planted units and planted proof identity fixtures remain the oracle for those modules.
