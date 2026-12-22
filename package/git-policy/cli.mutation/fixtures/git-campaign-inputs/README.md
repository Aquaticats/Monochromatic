# Git campaign input reference fixtures

Status:
captured before the Rust port;
replayed by the Rust tests in `package/git-policy/cli.mutation/tests/git_campaign_inputs_cases.rs`.

## Boundary and source commit

The corpus freezes the native wrapper's campaign inputs at commit
`879c2d54de180254dbb6ec76b9501a296f7b9bf3`:

- `package/git-policy/cli/bin/native-gate-image-tag.ts`
- `package/git-policy/cli/bin/native-pass-one.ts`
- the shared `campaignCommand` and `selectTestsArguments` functions of
  `package/mutation-test/cli-cargo-mutants/src/campaign-files.ts`,
  as `boundary` called through `mutate-native-container.ts` and `native-pass-one.ts`.

The capture also covers the terms of:

- `package/git-policy/cli/bin/native-gate-image-tag.unit.test.ts`
- `package/git-policy/cli/bin/native-pass-one.unit.test.ts`

The corpus records inputs and outputs only.
No campaign,
container,
systemd unit,
Podman image or host change ran.

## Files

- `gate-image-tag.json`:
  the three exported constants,
  `gateImageTagOf` for the default,
  set,
  empty and unrelated environments,
  `launcherImageArguments` for the default and set tag,
  and parsed launcher options for the default tag,
  a set tag and a later `--from-tag` override.
- `pass-one.json`:
  `slowTestTargets`,
  `passOneFor` over the fixture crate covering importer closure,
  excluded `native_binary`,
  test-target selection,
  nested module files,
  several scopes,
  an empty command and every rejection sentence,
  plus direct `selectTestsArguments` cases covering insertion before the first bare `--`,
  appending without one,
  and empty and whitespace-only filterset rejections.
- `campaign-command.json`:
  the wrapper's `campaignCommand` request shape with an empty tail,
  option and feature tails,
  a baseline skip tail and additional exclusions,
  captured through the shared `campaignCommand`.
- `fixture-crate/`:
  sample crate sources used by `pass-one.json`.
  Every source file keeps a `.fixture` suffix so the repository does not treat it as a Rust source or manifest.
  The test copies it into a disposable directory and removes the suffix there.

## Reproduction

The capture ran with Node v26.15.1 and built-in TypeScript type stripping.
Each case ran twice in separate disposable output folders under `$HOME/temp/agent`,
and `diff -r` compared the two output folders byte for byte.
Both runs were identical,
including every rejection path.

The generator was a disposable Node script that imported the TypeScript modules directly,
copied `fixture-crate/` into each run's disposable folder and called each exported function.
The generator was not committed.

The Rust tests replay these files with
`pants --no-pantsd run //package/git-policy/cli.mutation:test.selected -- git_campaign_inputs`.

## Normalization limits

No clock,
duration,
process identifier,
random value or user name appears in any fixture.

- `parseLauncherOptions` outputs record only `imageRepository` and `fromTag`,
  which are the fields the TypeScript test reads.
  Other launcher defaults depend on the host working directory and are not recorded.
- `passOneFor` records `command`,
  `scope` and `filterset`.
  The disposable crate root is passed in as input and appears in no accepted output or rejection message.
- Fixture crate files are materialized by stripping `.fixture` in a disposable folder;
  all other fixture bytes are recorded exactly.

## Limitations and shared boundaries

- The capture records no real container,
  systemd unit or campaign execution.
  Those runtime effects are outside this group.
- The shared command and test-selection cases record the shared TypeScript implementation's behavior,
  which is the oracle for the Rust bindings to the shared Rust `campaign_files_build` helpers.
- Planted controls,
  digest records,
  parallel unit planning and container limits are other port groups' responsibilities.
