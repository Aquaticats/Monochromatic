# Rented machine hooks reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript before any Rust edit.
Open:
the Rust port,
its test binding and the owner's review.

## Boundary and revision

`cases.json` freezes the deterministic TypeScript behavior of the rented
machine preparation and worktree snapshot hooks at commit `879c2d54de180254dbb6ec76b9501a296f7b9bf3`.

The captured source files are listed in `sourceFiles`.
The TypeScript test files whose terms this group covers are listed in `sourceTestFiles`.

The fixture covers these TypeScript modules:

- `native-rented-machine-the-machine-steps.ts`:
  `prepareTheMachine`,
  its exit-status refusal,
  launcher refusal and push refusal,
  and the step and launch script files it writes.
- `native-rented-machine-worktree-snapshot.ts`:
  `pushTheWorktreeSnapshot` over the repository root and over a disposable root outside the worktree,
  for the libvirt and ovh backends,
  with tar,
  push and shared-folder refusals.
- `native-rented-machine.ts`:
  `main` with an injected push commit source,
  the machine listed already,
  covering the bound hooks in a successful call and in preparation and snapshot refusals.
- `native-rented-machine-prepare.ts`,
  `native-rented-machine-pins.ts`,
  `native-rented-machine-log-names.ts`,
  `mvm-guest-host-command.ts`,
  `mvm-guest-shared-folder.ts`,
  `mvm-guest-step-command.ts`,
  `mvm-guest-detached-script.ts` and `mvm-guest-detached-script-the-guest-log-files.ts`:
  the script,
  lock,
  log,
  host-command and detached-start behavior the hooks compose.

## Fixture shape

`cases.json` holds one document with:

- `schemaVersion`,
  `about` and `captureCommit`;
- `sourceFiles`,
  `sourceTestFiles` and `normalizedFields`;
- `lockText`,
  the repository lockfile text the preparation cases read;
- `cases`,
  each with `id`,
  `group`,
  `sourceTest`,
  `operation`,
  `input` and `expected`.

A successful operation records its status where it has one.
A refusal records `name` and `message`.
Every expected value records `calls`,
`stdout`,
`stderrLines` and `files`.
`files` records each file written in the disposable log folder with its relative name,
permission bits and exact text.

The `fakeProgramRules` input is the inert stand-in `mvm` and `tar` answer table.
A rule matches when its program and every substring match its argument array.
The first matching rule answers;
no match answers status zero with empty streams.

## What was edited and not recaptured

On 2026-12-23 the expected prepare script files in `cases.json` were edited over the parsed JSON,
not recaptured,
to add the mvm dev-tools image marker lookup,
per-tool link-or-install branches,
shared Rust toolchain with per-account Cargo home,
missing package check and one dev-tools log line.

On 2026-12-27 the expected prepare script files in `cases.json`
were written anew from the package's Rust builders over the parsed JSON,
not recaptured:
the preparation installs no environment launcher.

## Terms covered

The `native-rented-machine.unit.test.ts` terms covered here are `snapshotEntryNames`,
`snapshotTarWordsOf`,
the repository root entries and sidecar entries,
and the `prepareScriptOf` script terms
(packages,
toolchain,
digests,
btrfs,
Git lines,
deletion and folder literals).
The TypeScript suite has no direct unit test of `prepareTheMachine` or `pushTheWorktreeSnapshot`;
those positive and rejection paths are captured here from the live TypeScript before porting.

## Normalizations and limits

- Disposable case folders are recorded as `<case>`.
- The repository root is recorded as `<repo>`.
- File modes are recorded as `stat.mode & 0o777`.
- The preparation lock text is recorded once as `lockText`.
  The capture read the repository lockfile at the capture commit,
  whose bytes equal that text.
  The Rust replay materializes `lockText` into a disposable file and passes its path to the preparation hook,
  so a later lock change does not rewrite the oracle.
- No real machine,
  provider,
  guest,
  container,
  network,
  rental or host operation ran.
  The only programs reached were disposable Node stand-ins named `mvm` and `tar`.
- The `mvm` stand-in records its argument arrays and answers from the fixture rules.
  The `tar` stand-in records its argument array and creates no archive.
- Snapshot entry listing reads the repository tree.
  The outside-worktree refusal uses a disposable empty root.
- The preparation cases use the libvirt backend,
  whose guest mounts its shared folder.
  The ovh backend shared-folder path is captured on the snapshot operation.
- The two capture runs wrote byte-identical `cases.json` files.
  Their SHA-256 digest was `d1665fdd50f212f154fc8864ae689e067b6266c2c3932654eb58ded8ef184283`.

On 2027-01-02 the expected prepare script files in `cases.json` were edited over the parsed JSON,
not recaptured:
the OpenSSH build block and `CLI_GIT_OPENSSH_DIRECTORY` export are gone.
