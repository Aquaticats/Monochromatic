# Git mutation option and launch reference fixtures

Status:
captured before the Rust port;
replayed by the Rust tests in `package/git-policy/cli.mutation/tests/git_mutation_fixture_cases.rs`.

## Boundary and source commit

The corpus freezes the Git-specific option,
pass-one and launch-preparation behavior of these TypeScript files at commit
`392d0f685a746ea3fcd5407dd1d0f78d623cc1c1`:

- `package/git-policy/cli/bin/native-mutation-options.ts`
- `package/git-policy/cli/bin/native-pass-one.ts`
- `package/git-policy/cli/bin/native-mutation-parallel.ts`
- `package/git-policy/cli/bin/mutate-native-container.ts`

The capture also covers the terms of:

- `package/git-policy/cli/bin/native-pass-one.unit.test.ts`
- `package/git-policy/cli/bin/native-mutation-parallel.unit.test.ts`

The corpus records inputs and outputs only.
No campaign,
container,
systemd unit,
Podman image or host change ran.
The shared fake Podman and systemd stand-ins wrote only inside disposable folders.

## Files

- `options.json`:
  calls of `parseTimeout`,
  `parseScopes` and `baselineSkipArguments`,
  including timeout,
  build-timeout,
  passes,
  examine,
  scope and baseline-skip rejections.
- `pass-one.json`:
  `slowTestTargets` and `passOneFor` over the fixture crate,
  covering importer closure,
  excluded `native_binary`,
  test-target selection,
  nested module files,
  several scopes and every rejection sentence.
- `container.json`:
  the arguments and callback values `mutate-native-container.ts` passes to `runCampaign`,
  including its campaign command,
  witness of pass 1,
  printed pass-one line,
  manifest and rejection messages.
- `parallel.json`:
  the outcome of `native-mutation-parallel.ts` with inert stand-ins,
  covering missing gate images,
  a tooling option rejection,
  an unexpected directory error and two successful launches with plan recording.
- `fixture-crate/`:
  sample crate sources used by `pass-one.json` and `container.json`.
  Every source file keeps a `.fixture` suffix so the repository does not treat it as a Rust source or manifest.
  The probe copies it into a disposable directory and removes the suffix there.

## Reproduction

The capture ran with Node v26.15.1 and built-in TypeScript type stripping.
Each case ran twice in separate disposable folders under `$HOME/temp/agent`,
and `diff -r` compared the two output folders byte for byte.
Both runs were identical.

The probe was not committed.
For `options.json` and `pass-one.json`,
a disposable Node script imported the two TypeScript modules directly,
copied `fixture-crate/` into a fresh folder and called each exported function.
For `container.json`,
a Node loader hook replaced the shared package's `runCampaign` export with a stand-in that recorded its definition.
For `parallel.json`,
a loader hook replaced `startPlantedControls` and `launchUnits` with stand-ins,
while the shared fake Podman fixture answered image inspection and tagging in a disposable folder.

The Rust tests replay these files with
`pants --no-pantsd run //package/git-policy/cli.mutation:test.selected -- git_mutation`.

## Normalization limits

No clock,
duration,
process identifier,
random value or user name appears in any fixture.

- The repository root is recorded as `/repo`.
- In `pass-one.json`,
  the disposable crate root in a rejection message is recorded as `<crate>`.
  No captured pass-one message names it.
- In `container.json`,
  the disposable working directory is recorded as `/work`.
  Its `evidenceRoot` and `containerReport` paths use that placeholder.
- In `parallel.json`,
  the disposable fake fixture directory is recorded as `/work`,
  and the fake stand-in `PATH` is `/work/path:/usr/bin:/bin`.
- The unexpected-error case of `parallel.json` keeps the Node stack text as captured.
  The Rust port classifies that failure as unexpected and does not reproduce Node frame text.

## Limitations and shared gaps

- The TypeScript modules delegate campaign command construction and test-command extension to the shared engine.
  The Rust group exposes typed integration points for those missing shared helpers,
  so the Rust tests check the Git-specific request and tail,
  while the captured full command remains the oracle for the shared side.
- `container.json` records the planted-controls key parts and the `runCampaign` definition shape.
  Planted-control records and their digest are another port group's responsibility.
- `container.json` records only the `manifest` callback value with an empty outstanding obligation;
  deferral records and their validation are outside this group.
- The TypeScript wrapper captures no real container,
  systemd unit or campaign execution.
  Those runtime effects are integration points in the Rust port.
