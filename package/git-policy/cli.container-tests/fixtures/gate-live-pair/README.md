# Gate live pair reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript before any Rust edit for the gate-live-pair group of issue 6360.
Open:
the Rust port and its planted-defect control evidence.

## Boundary and revision

The captured source revision is `9d78fe0a37abd263bfef4b5f7e7d4f8239f4a0fb`.

The corpus freezes the behavior of the call pair in
`package/git-policy/cli/bin/test-native-container.ts` lines 340 to 397,
with its two `runGateContainer` calls inside `runGateChecks`,
over these captured modules:

- `package/git-policy/cli/bin/test-native-container.ts`:
  the manifest fields,
  toolchain sysroot,
  suite arguments,
  Clippy arguments,
  capture and allow-failure flags,
  and the role callbacks passed to `runGateContainer`.
- `package/git-policy/cli/bin/native-gate-checks.ts`:
  `runGateChecks`,
  its defaults and the passed-line and failure sentences.
- `package/git-policy/cli/bin/native-gate-container.ts`,
  `native-gate-container-id-file.ts`,
  `native-gate-container-identity.ts`,
  `native-verification-process.ts`,
  `command-deadline.ts` and `process-group-stop.ts`:
  container identity arguments,
  ID file waiting and reporting,
  capture,
  deadline stop,
  removal and refusal sentences.
- `package/git-policy/cli/bin/native-gate-container-limits.ts`,
  `native-gate-fixture-root.ts`,
  `native-gate-run-containers.ts`,
  `native-gate-run-manifest.ts` and
  `native-gate-test-filter.ts`:
  the computed suite and Clippy bounds,
  fixture root arguments,
  container identities and CID file paths,
  run manifest writes and callbacks,
  and the optional suite test filter.

The captured TypeScript tests whose terms this call pair carries are:

- `package/git-policy/cli/bin/native-gate-checks.unit.test.ts`:
  starts both checks together,
  waits for Clippy after a suite failure,
  fails on Clippy alone and quotes its output,
  names both failures,
  answers when both passed,
  gives each check the gate's bound,
  stops a check that never answers at the bound and grace,
  and quotes a check that stopped itself.
- `package/git-policy/cli/bin/native-gate-container.unit.test.ts`:
  runs one container under its ID file,
  gives it the run's name and label and its caller's limits,
  reports the ID to `onStarted`,
  removes it on success,
  failure and deadline,
  and captures Clippy output instead of streaming it.

Outside this corpus:

- the snapshot,
  earlier image build,
  argument or filter parsers,
  gate base images and the CLI entry
- any real container,
  Podman daemon,
  live host service,
  guest or provisioning
- real network access,
  a real gate image build or a real gate run
- a real systemd unit or host installer
- mutation campaigns and planted-control runs
- TypeScript generators,
  which are not committed

## Fixture cases

Every case in `cases.json` records its `input` and `expected` result:

- `accepted-both-pass-no-filter`:
  both checks pass,
  no filter is passed,
  both containers write IDs while they run,
  the manifest records both IDs and the pass line is printed.
- `accepted-both-pass-with-filter`:
  the same acceptance with a nextest name filter appended to the suite command.
- `rejected-suite-failure`:
  the suite exits nonzero and Clippy passes,
  so the gate refuses with the suite failure sentence.
- `rejected-clippy-failure`:
  the suite passes and Clippy exits nonzero with captured stderr,
  so the gate refuses with the trimmed Clippy diagnostic.
- `rejected-both-fail`:
  both checks fail,
  so the refusal names both lines in order.
- `rejected-suite-stops-at-deadline`:
  the suite hangs past the fixed 1200 ms bound,
  the gate stops and removes its container and names the deadline in its refusal.
- `rejected-clippy-stops-at-deadline`:
  Clippy hangs past the fixed 1200 ms bound,
  after the suite passed,
  and the refusal names Clippy and the deadline.

Each expected object holds:

- `caught` and,
  for refusals,
  `error.name` and `error.message`
- `printed`:
  every line the pair and its runs wrote,
  in order
- `calls`:
  every stand-in `podman` argument array,
  in call order
- `manifestText`:
  the final `manifest.json` bytes after the run ends
- `runRecords`:
  the final suite-then-Clippy records with their recorded IDs

## Normalizations and limits

The capture ran twice into separate disposable directories,
and the two `cases.json` files were byte-identical.

Only these normalizations and stand-ins were applied:

- The disposable case root is recorded as `<root>`.
- `CONTAINER_LIMIT_DISK_WEIGHT` is `off` during the capture,
  matching the gate limits fixture,
  so the bounds carry no host disk-weight probe.
- The memory watch is an inert stand-in that reads no host control group
  and reports no memory kill.
- The stand-in `podman` behavior is described by the `scenario` words in each input;
  the committed corpus contains no Node or shell program.
- Timing values are not recorded.
  The deadline cases carry their fixed 1200 ms input and the refusal sentence naming it.

Limitations:

- The run manifest is written before the pair and rewritten after it,
  as the surrounding task does;
  only the recording callbacks on Started events belong to this pair.
- The Clippy toolchain is a fixture value;
  resolving the repository lock and sysroot belongs to the arguments module.
- Memory watch behavior belongs to the measurement module;
  this corpus only proves the live pair passes the watch hook through its run.
- No real container,
  Podman daemon,
  gate image,
  unit,
  network or host service is used.
