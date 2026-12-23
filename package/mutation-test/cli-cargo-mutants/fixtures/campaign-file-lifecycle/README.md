# Campaign file lifecycle reference fixtures

## Status

Unapproved and non-final reference corpus for issue 6360.
These files freeze the behavior of the shared mutation engine's local campaign files and claim lock lifecycle
in `package/mutation-test/cli-cargo-mutants` before the Rust port.
The Rust implementation and its nextest controls are checked against this corpus.
No campaign,
container,
service or host process was started to capture it.

## Source revision and boundary

The corpus was captured from the TypeScript sources at commit
`392d0f685a746ea3fcd5407dd1d0f78d623cc1c1` under Node `v26.15.1`.
`manifest.json` records the SHA-256 digest and byte size of each captured source file,
each TypeScript test file that covers these modules and each fixture file.

The captured modules are:

- `package/mutation-test/cli-cargo-mutants/src/campaign-files.ts`.
- `package/mutation-test/cli-cargo-mutants/src/campaign-lock.ts`.
- `package/mutation-test/cli-cargo-mutants/src/campaign-attempt.ts`.
- `package/mutation-test/cli-cargo-mutants/src/claim-files.ts`.
- `package/mutation-test/cli-cargo-mutants/src/owner-claim.ts`.
- `package/mutation-test/cli-cargo-mutants/src/directory-watch.ts`.
- `package/mutation-test/cli-cargo-mutants/src/fs-guards.ts`.
- `package/mutation-test/cli-cargo-mutants/src/sync-written-path.ts`.

The assignment also names `campaign-baseline.ts`,
which does not exist in the captured TypeScript;
the baseline-skip builder lives in `campaign-files.ts` and its behavior is captured here.
`claim-record.ts` and the claim identity modules already have their own committed corpus under
`fixtures/mutation-process-identity`,
so this corpus reuses their typed records and only captures the
claims,
files and lifecycle layered over them.

## Fixture groups

- `campaign-files.json`:
  `campaignCommand`,
  `selectTestsArguments`,
  `skipBaselineArguments`,
  `campaignContainerfile`,
  `evidenceJson`,
  `exitRecord`,
  `campaignFailureMessage`,
  `isContentAddressedId` and the exported timeout constants,
  including rejected filtersets and baseline commands.
- `fs-guards.json`:
  `isRecord` over objects,
  arrays,
  null and primitives,
  and `isMissing` over an error carrying `ENOENT`,
  another code,
  no code and non-error values.
- `sync-written-path.json`:
  the sync deadline constant,
  real GNU coreutils `sync --data --` on a file and a directory,
  and the injected runner paths for success,
  nonzero status and thrown error or tooling timeout.
- `claim-files.json`:
  `publishNew`,
  `writePrivate`,
  `rewriteAsReleased`,
  `readClaimRecord`,
  `removeGenerations`,
  private file mode,
  missing directory,
  FIFO,
  directory and garbage claim inputs,
  file and directory sync failures,
  missing `sync`,
  and a stalled sync at a shortened test deadline.
- `owner-claim.json`:
  `takeClaim` and `liveOwnerOf` with fresh,
  released,
  live self,
  dead and reused-pid claims,
  missing directory,
  garbage and FIFO claims,
  unrelated file names,
  stale listing and withdrawn publication hooks,
  tombstone reuse prevention,
  and concurrent claimants.
- `campaign-lock.json`:
  `acquireCampaignLock` on missing and existing directories,
  live claim refusal,
  release tombstone and next generation,
  legacy kernel-lock refusal in both directions,
  claim give-back after legacy refusal,
  and concurrent acquirers.
- `directory-watch.json`:
  first change reported,
  quiet directory,
  closed watch and missing directory staying silent.
- `campaign-attempt.json`:
  `openCampaign` fresh,
  two-pass,
  mismatched identity,
  pass-mode refusal and torn identity,
  plus `prepareAttempt` fresh and resumed;
  `openAttempt` itself is already covered by `fixtures/mutation-records/campaign-resume.json`.

## Case shape

Every case has an `id`,
an `operation`,
an optional `setup`,
its tokenized `input` and its `expected` outcome.

`setup` creates directories,
symlinks,
files and FIFOs under a disposable root and expands tokens in those entries.
`setup.files` holds UTF-8 text.
The tokens are:

- `<root>`:
  the disposable case root.
- `<self-pid>`,
  `<self-birth>`,
  `<self-namespace>`:
  this test process's identity read from `/proc`.
- `<unused-pid>`:
  the value of `/proc/sys/kernel/pid_max`,
  which names no process.
- `<boot-id>`:
  the current boot id from `/proc/sys/kernel/random/boot_id`.

`expected` holds one of `value` or `error` with the error `name`,
its Node `code` when present and its `message`,
together with the post-operation `files`,
`dirs`,
`fifos`,
and observed permission `modes` when the case requested them.

## Normalizations

Only these fields were normalized:

- The disposable capture root and replay root become `<root>`.
- The capturing or replaying process id,
  birth text and PID namespace become `<self-pid>`,
  `<self-birth>` and `<self-namespace>`,
  both in returned values and in file text.
- An unused process id read from `/proc/sys/kernel/pid_max` becomes `<unused-pid>`.
- A private claim temporary file name `.owner-claim.tmp.<pid>.<suffix>` becomes
  `.owner-claim.tmp.<self-pid>.<random>`.
- The current boot id becomes `<boot-id>`.
- A non-application errors' message is recorded as `<system error message>` while its JavaScript `name`
  and Node `code` stay captured.
- A `JSON.parse` failure message is recorded as `<JSON.parse error>` while its `name` (`SyntaxError`) stays captured.
- `CargoMutantsToolingError` messages stay exact apart from the tokens above.

No input value,
file content,
list order,
count,
returned JSON field or application error sentence was rewritten.
No case holds a clock reading,
random identifier other than the normalized temporary suffix,
host name or machine identifier.

The TypeScript modules write diagnostic lines to stderr and `openCampaign`/`openAttempt` write console lines.
Those console side effects are not part of the corpus;
only returned values,
thrown errors and filesystem state are recorded.
The sync failure and stall cases use disposable stand-in `sync` programs during capture and injected runners during replay;
the successful sync cases run real GNU coreutils `sync --data --`.
The legacy lock cases hold a real `flock` lock on the disposable evidence directory during capture and a real
`flock` lock during replay.

## Floors and limitations

- The assignment's `campaign-baseline.ts` does not exist in the captured TypeScript.
  Its exported helper `skipBaselineArguments` is captured in `campaign-files.json`.
- `campaign-files.unit.test.ts`'s baseline proof and rerun scenarios run a fake container campaign,
  which is outside this inert corpus and outside this group's scope.
- Real child-process claim holders are not in the corpus because their process ids vary;
  the Rust tests cover a native child holder separately.
- Liveness across another PID namespace and earlier boots is covered by the existing
  `fixtures/mutation-process-identity` corpus with injected fake process trees.
- Invalid UTF-8 file contents and symlinked claim files are not captured.
- Default file modes and umask are recorded only for the cases that requested them.
- Sync enforcement uses the shared program supervisor in Rust;
  the timeout text is compared through the captured message for the shortened test deadline,
  while the real supervisor process-control path is exercised by a native Rust control.

## Reproduction

The capture ran twice with separate disposable roots under `$HOME/temp/agent`.
Each run imported the TypeScript modules named above with Node `v26.15.1`,
created one disposable directory per case,
expanded tokens in setup and input,
called the operation,
normalized only the fields listed above,
and collected files,
directories,
FIFOs and requested modes.
The two output folders were compared with `diff` and had no byte difference.
The capture script is disposable and is not committed.

To replay one case against the TypeScript at the recorded revision:

1. Create a disposable root and materialize `setup.dirs`,
   `setup.symlinks`,
   `setup.files`,
   `setup.fifos` and `setup.modes`
   after expanding the tokens above.
2. Expand the tokens in the case `input`.
3. Import the module named by the fixture and call the case `operation`.
4. Compare the returned value or thrown error against `expected` after the normalizations above.
5. Walk the root and compare every regular file,
   directory,
   FIFO and requested mode with `expected`.

The Rust port replays every case from these files in its nextest suite.
