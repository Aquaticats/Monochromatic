# Remote verification machine reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript before any Rust edit.

## Boundary and revision

`cases.json` freezes the rented gate machine-operation behavior at source commit
`879c2d54de180254dbb6ec76b9501a296f7b9bf3`.
The captured sources are listed in `sources` and `sourceTests`.
The operations cover the production binding side of the rented gate:

- `native-rented-gate-prepare.ts` and `native-rented-machine-pins.ts`:
  `gatePreparationScriptOf` over the repository lockfile.
- `native-rented-gate-script.ts`:
  `gateScriptOf` and `checksScriptOf` for archive and fetched-commit inputs.
- `native-rented-machine-the-machine-steps.ts`:
  `runInTheMachine`,
  `prepareTheMachine` and `fetchTheCommitInTheMachine`.
- `native-rented-machine-create-of-the-round.ts`:
  `makeTheMachineWhenNoneIsListed` for a fresh listing,
  an own listing,
  a sibling standing,
  an unreadable listing and an invalid name.
- `native-rented-machine-destroy-of-the-round.ts`:
  `destroyTheMachinesOfTheRound` for two ended machines,
  machines still standing,
  a failed destroy step whose machine is gone,
  and unreadable first and second listings.
- `native-rented-gate-snapshot.ts`:
  `pushTheGateSnapshot` over disposable Git,
  tar and mvm stand-ins and a tracked path outside the worktree.

## Fixture shape

Each case records `id`,
`group`,
`operation`,
`input` and `expected`.
A successful expectation records the normalized result,
both captured output streams,
the ordered stand-in calls and the log-folder files with their modes and text.
A refusal records the error class name,
normalized message,
the same output fields,
calls and files.

## Normalization

Each capture run used a fresh disposable working root,
home and temporary folder.
Only these fields were normalized:

- the disposable case folder is written as `<case>`;
- the disposable snapshot root is written as `<snapshotRoot>`;
- the repository checkout root is written as `<root>`;
- the fixed preparation call token is written as `<callToken>`;
- the Rust release `chromapm.lock.json` pins is written as `<lockedRust>`,
  because the daily toolchain update moves it;
- the cargo-nextest release `chromapm.lock.json` pins is written as `<lockedNextestRelease>`;
- the pnpm release and Linux archive digest `chromapm.lock.json` pins are written as `<lockedPnpmRelease>`
  and `<lockedPnpmSha256>`;
- the Node release and Linux archive digest `chromapm.lock.json` pins are written as `<lockedNodeRelease>`
  and `<lockedNodeSha256>`;
- the linter release and Linux archive digest `chromapm.lock.json` pins are written as `<lockedLintRelease>`
  and `<lockedLintSha256>`;
- the Pants release and Linux archive digest `chromapm.lock.json` pins are written as `<lockedPantsRelease>`
  and `<lockedPantsSha256>`.

No clock reading,
host name or absolute scratch path appears in `cases.json`.

## Limits

- Every external program is an inert stand-in that records its arguments and answers from scripted outcomes.
  No provider,
  machine,
  container,
  network or goal machine is reached.
- The TypeScript capture used disposable Node stand-ins.
  The Rust replay uses the native stand-in executable under the same `GUEST_EXECUTION_STANDIN_DIR` answer files.
- Gate preparation and script cases cover whole-number deadlines accepted by the command line.
  A non-integer deadline passed through the Rust trait's `f64` field is a limitation of the shared script builder,
  which takes whole seconds.
- A guest-driver or gate-command refusal thrown by an adapter is reported with
  the binding's plain refusal class because `RemoteVerdictError` has no
  `GuestDriverError` or `NativeGateError` constructor yet.
  The captured cases here keep refusal paths whose class the shared type represents.

## The check list without `lint.oxlint`

On 2026-12-22 the package `package/git-policy/cli` held no TypeScript any more,
so its task `lint.oxlint` was removed.
`cases.json` was edited over its parsed JSON,
not recaptured:
the expected gate scripts and checks scripts lost their third check's subshell line,
and the checks scripts lost the matching `CHECKS-END: lint.oxlint` grep.
The remaining `test.unit` and `lint.types` text is unchanged.

On the same day the first run on a rented machine showed that the Rust checks need crates the machine did not hold.
The expected gate scripts and checks scripts got a line with Cargo settings and four `cargo fetch` lines after the launcher build,
put in by a script over the parsed JSON.

On 2026-12-23 the expected gate preparation and preparation scripts in `cases.json` were edited over the parsed JSON,
not recaptured,
to add the mvm dev-tools image marker lookup,
per-tool link-or-install branches,
shared Rust toolchain with per-account Cargo home,
missing package check and one dev-tools log line.

## Rust binding

The production binding lives in `src/remote_verdict_production_machine.rs`,
with helpers in `src/remote_verification_machine_binding_helpers.rs`,
the interrupt watch in `src/remote_verification_machine_interrupt_watch.rs`
and the disposable snapshot and signal probe in `src/bin/remote_verification_machine_probe.rs`.
The nextest tests are `tests/remote_verification_machine_reference_cases.rs`,
`tests/remote_verification_machine_binding.rs` and `tests/remote_verification_machine_interrupt.rs`.

## Reproduction

See `REPRODUCE.md`.

Since 2026-12-22 the nextest binding test's stand-in answers include the cleanup
that destroys a gate or checks call's machine after its logs are read,
because a rented machine bills until it is destroyed,
while the recorded operation cases keep their captured behavior.
The committed `cases.json` is the durable oracle;
the TypeScript generator is not committed.

## Steps side by side

On 2026-12-24 the recorded gate and checks scripts and the recorded preparation files of `cases.json`
were edited over the parsed JSON,
with what the Rust writes,
not recaptured:
a gate call's preparation runs beside each other the steps that need nothing from each other,
and the gate and checks scripts time their steps.

## The checks as one Pants command each

On 2026-12-25 the check lines of `cases.json` were edited over the parsed JSON,
not recaptured:
the gate no longer starts `test.unit`,
whose one Pants command canceled the other suites when one failed,
and starts `format.rust.check`,
the `test` task of `cli.container-tests`,
of `cli.e2e` and of `cli.mutation`,
each as a check of its own beside `lint.types`.

## The sidecar type checks

On 2026-12-26 the recorded check list and check lines of ``cases.json`` were edited over the parsed JSON,
not recaptured:
the gate also starts `//package/git-policy/cli.fuzz:lint.types` and `//package/git-policy/cli.bench:lint.types`,
each as a check of its own beside `lint.types`,
because both sidecar packages use public items of the wrapper,
and a moved constant broke the fuzz package in a release the gate had passed.
The checks and gate scripts also fetch the crates of those two sidecars with the other check crates.

## Without the environment launcher

On 2026-12-27 the expected gate and checks scripts and preparation files of `cases.json`
were written anew from the package's Rust builders over the parsed JSON,
not recaptured:
the preparation installs no environment launcher,
each check runs `pants` directly with the repository's `node_modules/.bin` first on `PATH`,
and the gate script's `launcher-build` step is now `build-context-folder`.

On 2027-01-02 the expected preparation and action scripts in `cases.json` were edited over the parsed JSON,
not recaptured:
the OpenSSH build step and `CLI_GIT_OPENSSH_DIRECTORY` export are gone.
