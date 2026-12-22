# Image retention, scratch, identity and ID file reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript before any Rust edit;
open:
the Rust port and its test binding.

## Boundary and revision

`cases.json` freezes the exported behavior of these TypeScript modules at commit
`392d0f685a746ea3fcd5407dd1d0f78d623cc1c1`:

- `package/git-policy/cli/bin/native-image-retention.ts`:
  `imageNames`,
  `isUnnamedImage`,
  `imagesToRemove` and `localImageNames`.
- `package/git-policy/cli/bin/native-container-scratch.ts`:
  `nativeScratchBase` and `createNativeContext`.
- `package/git-policy/cli/bin/native-gate-container-identity.ts`:
  `gateRunLabelName`,
  `gateRunIdOf`,
  `gateContainerIdentityOf`,
  `gateContainerArgumentsOf`,
  `gateRunLineOf`,
  `gateContainerLineOf`,
  `gateContainerIdLineOf`,
  `gateContainerNotCreatedLineOf` and
  `gateContainerNoIdLineOf`.
- `package/git-policy/cli/bin/native-gate-container-id-file.ts`:
  `containerIdDeadlineMilliseconds`,
  `containerIdWhenWritten` and
  `announceContainerId`.

The cases cover the terms of these TypeScript test files:

- `package/git-policy/cli/bin/native-image-retention.unit.test.ts`.
- `package/git-policy/cli/bin/native-container-scratch.unit.test.ts`.
- `package/git-policy/cli/bin/native-gate-container-identity.unit.test.ts`.
- The `containerIdWhenWritten` and `announceContainerId` terms of
  `package/git-policy/cli/bin/native-gate-container.unit.test.ts`.

## Fixture shape

`cases.json` holds one document with:

- `schemaVersion`,
  `about` and `captureCommit`;
- `sourceFiles` and `sourceTestFiles`,
  each repository-relative;
- `normalizedFields`,
  naming every normalized field;
- `gaps`,
  naming every limitation of the capture;
- `cases`,
  each with `id`,
  `group`,
  `sourceTest`,
  `operation`,
  `input` and `expected`.

An expected outcome is
`{"kind":"ok","value":...}`
or
`{"kind":"error","name":"...","message":"..."}`.

The `image-names`,
`unnamed-image`,
`images-to-remove`,
`gate-identity` and
`container-id-file` groups are pure text,
path and wait cases.
`local-image-names` runs `localImageNames` against an inert stand-in `podman`
program written into a disposable folder,
and records the exact argument arrays it received.
`scratch` creates and removes real disposable directories below
`$HOME/temp/agent`,
and records normalized entry names,
prefix checks and absence after disposal.

## Normalizations

- A disposable fixture path in an error message or printed line is `<root>`.
- The operating-system error detail after the stable ID-file unreadable prefix is `<os error>`.
- A generated context directory name is `<first>` or `<second>`;
  only its parent,
  prefix and presence are recorded.
- The clock reading and sleep duration of the deadline case are not recorded;
  only the `deadline` outcome kind is recorded.
- The `waitMillisecondsCalled` list is recorded only for cases with a deterministic
  custom wait and a full deadline remaining.
- No timing,
  temporary path,
  host name,
  address or machine identifier appears in the fixture.

## Limitations and gaps

- No live Podman,
  container,
  image or machine state is read or changed.
  `localImageNames` uses a disposable stand-in program,
  recorded as a stand-in in this document.
- `localImageNames` in TypeScript has no deadline;
  the Rust port adds a bounded wait through the shared program supervisor.
- The TypeScript capture limit of 64 MiB is not reproduced by the shared Rust bounded
  runner,
  which keeps the last 8 MiB;
  no oversized listing case is captured.
- `announceContainerId` prints through `console.log` and awaits an optional
  `onStarted` callback.
  The corpus records the printed lines in order and the started IDs;
  the Rust integration point is described by its tests and report.
- The private helpers `readContainerId` and `idsNamed` are covered through
  `containerIdWhenWritten`,
  `announceContainerId`,
  `isUnnamedImage` and `imagesToRemove`.
- No container removal is performed by these modules or by this corpus.

## Reproduction

See `REPRODUCE.md` for the exact verification command.
All recorded cases were captured twice into separate disposable homes and byte
compared with no differences.
