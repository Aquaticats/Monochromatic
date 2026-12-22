# Guest slot-state reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript before the Rust port.
Open:
the Rust port and its tests.

## Source revision

Captured at commit `6e6ed82e785153f75c33eebc1f583f51b9fa46b2`.
`index.json` records the SHA-256 digest of every source file and transitive input read while executing the driver.

Captured sources:

- `package/git-policy/cli/e2e/slot-state-and-move-refusal-guest.ts`
- `package/git-policy/cli/e2e/slot-state-guest-build.ts`
- the imported `package/git-policy/cli/bin/mvm-guest-*.ts` modules
- `package/git-policy/cli/bin/native-wrapper-snapshot.ts`

Transitive inputs whose own behavior is outside this corpus are listed as `dependencyInputs` in `index.json`.

## Fixtures

- `slot-state-build.json`:
  the four exported path constants,
  `theCrateBuildScript`,
  and `buildDetached` for a successful detached build,
  a launcher that never recorded its step start and a pull of an absent log.
- `slot-state-driver.json`:
  `EXPECTED_MARKERS` and the driver's steps,
  including unknown step,
  create,
  prepare,
  run,
  destroy and all,
  libvirt,
  beam,
  gcloud,
  ovh and local-beam-gcloud backends,
  missing and unknown backends,
  missing markers,
  missing shared folder,
  failed guest execution,
  --keep-guest,
  creation failure and work plus destruction failure.

Every case records the outcome,
both streams,
every stand-in program call and the resulting log directory and files.

## Normalization

Each capture ran twice in separate disposable directories and the two JSON documents were byte-identical.
Only these normalizations were applied:

- The disposable case directory appears as `<case>`.
- The disposable repository copy root appears as `<repo>`.
- Only the existence of the copied snapshot's `package/git-policy/cli/Cargo.toml` and `package/git-policy/cli/src/lib.rs` is recorded;
  the rest of the copied wrapper tree and its modes are not compared.

## Reproduction

The capture ran the TypeScript with Node type stripping against a disposable copy of the repository-shaped tree.
The copy removed the driver's shebang,
replaced the ZFS recipe driver and every snapshot crate entry with inert placeholders,
and used inert Node stand-ins named `mvm`,
`node` and `tar` in a fixed `PATH`.
It never started a guest,
VM,
container,
installed software,
used the network or touched real user state,
and it never performed a guest build.
Each case ran in a disposable folder with isolated `HOME`,
`XDG_RUNTIME_DIR` and `TMPDIR`.

The capture generator is not committed.
The reproduction steps above and `index.json` are the durable record.

## Limitations and gaps

- The snapshot copy is checked by one marker file only;
  failures inside the copy and permission errors were not captured.
- TypeScript prints a stack trace for an uncaught error;
  the fixtures record the error class name and sentence instead.
- A virtual provider record that exists but cannot be read makes the TypeScript print a diagnostic naming the record path;
  that diagnostic is not captured.
