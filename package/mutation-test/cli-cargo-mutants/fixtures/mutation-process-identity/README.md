# Mutation process identity reference fixtures

## Status

Unapproved and non-final reference corpus for issue 6360.
These files freeze the behavior of the shared mutation engine claim and process modules in
`package/mutation-test/cli-cargo-mutants` before the Rust port.
The Rust implementation and its nextest controls are checked against this corpus.
No campaign,
container,
service or host process was started to capture it.

## Source revision and boundary

The corpus was captured from the TypeScript sources at commit
`f87292823fbc2cbcbb2b0bcd235f6ab8b445d324` under Node `v26.15.1`.
`manifest.json` records the SHA-256 digest and byte size of each captured source file,
each TypeScript test file that covers these modules and each fixture file.

The captured modules are:

- `package/mutation-test/cli-cargo-mutants/src/claim-record.ts`.
- `package/mutation-test/cli-cargo-mutants/src/claim-liveness.ts`.
- `package/mutation-test/cli-cargo-mutants/src/process-identity.ts`.
- `package/mutation-test/cli-cargo-mutants/src/process-limits.ts`.
- `package/mutation-test/cli-cargo-mutants/src/foreign-process-scan.ts`.

The supporting modules `error.ts` and `fs-guards.ts` define the error class and missing-file guard used here.

## Fixture groups

- `claim-record.json`:
  `encodeClaimRecord`,
  `decodeClaimRecord`,
  `claimPath` and `listGenerations`,
  including rejected record text,
  leading zeros,
  unsafe integers,
  CRLF text,
  extra lines,
  missing directory errors,
  directory entries that are not files and path normalization.
- `process-identity.json`:
  `errorCodeOf`,
  `startTicksFromStat`,
  `parseBirth`,
  `readBootId`,
  `readProcessBirth`,
  `readPidNamespace` and `currentProcessIdentity`,
  including zombie and dead states,
  malformed stat text,
  torn fields,
  injected `ENOENT`,
  `ESRCH` and `EACCES` failures,
  malformed birth text and a namespace mismatch.
- `foreign-process-scan.json`:
  `innerPidFromStatus` and `scanForOwner`,
  including every standing (`alive`,
  `gone`,
  `unknown`),
  malformed `NSpid` lines,
  vanished entries,
  unreadable links,
  unreadable status files,
  zombie owners,
  missing process directories and malformed birth text.
- `claim-liveness.json`:
  `liveOwnerPid`,
  including visible,
  foreign,
  nameless,
  earlier-boot,
  released,
  malformed stat and injected failure cases.
- `process-limits.json`:
  `nearestPidsLimit`,
  `ownPidsLimit`,
  `casesWithin`,
  `casesWithinRun`,
  `processLimitMessage` and `mentionsProcessLimit`,
  including missing and malformed `pids.max` values,
  unified and non-unified cgroup lines,
  environment variable forms and both diagnostic branches.

## Case shape

Every case has an `id`,
an `operation`,
an optional `setup`,
its `input` and its `expected` outcome.
`setup` creates directories,
regular files,
symlinks and controlled filesystem errors under one disposable root per case.
Relative setup paths live under `<root>`.
`setup.fsErrors` maps a fixture path to `code` and `message`;
the capture's filesystem reader throws an `Error` with that message and code for that path.

The tokens in inputs and expected values are:

- `<root>`:
  the disposable case root.
- `<system-proc-root>`:
  the fake tree that stands for hardcoded `/proc` in the TypeScript source.
- `<cgroup-root>`:
  the fake tree that stands for `/sys/fs/cgroup`.

A returned unique symbol is recorded as `{"symbol":"<name>"}`.
`expected` holds either `{"ok":true,"value":...}` or `{"ok":false,"error":{...}}`.
The operations read no file they did not find in setup and write no files.

## Normalizations

Only these values were normalized:

- The disposable case root path is replaced by `<root>`.
- Fake system process and control group roots are replaced by `<system-proc-root>` and `<cgroup-root>`.
- Path occurrences of `/proc/...` and `/sys/fs/cgroup/...` are replaced by the same two tokens.
- A non-application error keeps its JavaScript `name` and `code`,
  while its message is recorded as `<system error message>`.
- `CargoMutantsToolingError` messages stay exact apart from the path tokens.
- The capture sets `process.pid` to the inert fixture value `9001` before importing the modules,
  so no host process id appears in the corpus.
- The capture maps hardcoded `/proc` and `/sys/fs/cgroup` reads to disposable fake trees,
  so it reads no host process or cgroup state.
- Console side effects (`console.error` notes) are not part of the corpus;
  only returned values and thrown errors are recorded.

No case holds a clock reading,
random identifier,
host boot id,
host process id,
host name or machine identifier.

## Floors and limitations

- The TypeScript tests start real child processes and read the host `/proc`.
  Those cases were captured through disposable fake process trees and the fixed synthetic process id `9001`.
- `readProcessBirth` read-text injection in the TypeScript tests is represented by a controlled
  filesystem error on the same `stat` path.
- A real operating-system error message is not recorded,
  because its wording varies by platform and Node version.
  The controlled refusal cases record the exact application wrapping message.
- The missing-file failure of `readBootId` is not recorded separately from its controlled refusal branch,
  because its application message embeds the operating-system error text.
- Invalid UTF-8 file names and non-ASCII stat command names were not captured.
- JavaScript number formatting beyond the captured integer limits and environment forms is not exhausted.
- `ownPidsLimit` and `processLimitMessage` were captured through virtual `/proc/self/cgroup` and
  `/sys/fs/cgroup` trees rather than host control groups.
- No campaign,
  Podman command,
  systemd unit,
  network request or real process inspection was run.

## Reproduction

The TypeScript capture ran twice with separate disposable case roots under `$HOME/temp/agent`.
Both output folders were compared with `diff -r` and had no byte difference.
The capture script is disposable and is not committed.

To replay one case against the TypeScript at the recorded revision:

1. Create a disposable root and materialize `setup.dirs`,
   `setup.symlinks` and `setup.files`.
2. Expand `<root>`,
   `<system-proc-root>` and `<cgroup-root>` for the operation being replayed.
3. Make `setup.fsErrors` throw an `Error` with the recorded `code` and `message` for those paths.
4. Import the module named by the fixture and call the case `operation` with `input`.
5. Compare the returned value or thrown error against `expected` after the normalizations above.

The Rust port replays every case from these files in its nextest suite.
