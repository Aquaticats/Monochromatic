# Captured TypeScript behavior of the program unit arguments and launcher helpers

These fixtures hold the reference behavior of the pure launch,
unit-environment,
image-tag,
scope-listing,
shell-body,
Podman and launcher-main logic in
`package/mutation-test/cli-cargo-mutants/src` before the Rust port.

Unapproved and non-final:
the capture ran twice with byte-equal output,
and the Rust replay tests read these rows with inert stand-ins.
No owner acceptance is recorded,
and the named TypeScript sources remain in place.

## Source commit

The capture ran at
`392d0f685a746ea3fcd5407dd1d0f78d623cc1c1`
(`2026-12-21T23:30:33-05:00`).
The named sources were last changed at
`8906198493c7ff4e8c2ecda3bd74a058db38c129`
by the later-unchanged files.
The captured modules are
`launch-units.ts`,
`start-units.ts`,
`unit-environment.ts`,
`unit-images.ts`,
`scope-tools.ts`,
`launcher-main.ts`,
`shell-body.ts`,
`podman.ts`,
`report.ts`,
`options.ts`,
`task-arguments.ts`,
`error.ts`,
`excluded-mutants.ts`,
`constants.ts`,
`validate.ts`,
`names.ts` and
`campaign-files.ts`.

## Files

Each row records an `id`,
its `function`,
its `input` and its `expected` outcome.
A successful call records `{"ok":true,"value":...}`.
A rejected call records `{"ok":false,"error":{"name":...,"message":...}}`.

- `report.json`:
  `formatStartLine` and `formatWaitHint`.
- `unit-environment.json`:
  `buildUnitEnvironment`,
  `inspectionEnvironment` and
  `imageReferenceOf`.
- `start-units.json`:
  `startUnit` with a stand-in runner,
  its call record and outcome.
- `launch-units.json`:
  `launchUnits` with a stand-in starter,
  including the calls it made.
- `unit-images.json`:
  `ensureUnitImages` with an inert stand-in Podman caller,
  its calls,
  the final fake registry and its outcome.
- `scope-tools.json`:
  `takeShard`,
  `takeMutantRegex`,
  `coverageSummary` and
  `checkScopeCoverage`.
- `launcher-main.json`:
  `runLauncherMain` success,
  tooling error and unexpected error paths.
- `shell-body.json`:
  `buildShellBody` shape and rejection rows,
  and `runShellBody` execution rows under a real `sh` with inert stand-in `node` and `rg`.
- `podman.json`:
  `runPodman` results and failure messages with an inert stand-in `podman`.

## Reproduction steps

The capture driver ran outside the repository with Node v26.15.1,
using `node --experimental-strip-types` to import the package's TypeScript sources.
It wrote the same rows twice into two separate output folders,
and `diff -rq` compared the folders byte for byte.
Both runs produced identical files.
The driver was not committed,
because the recorded rows and outcomes are the durable oracle.

`parseLauncherOptions` calls Node's `path.resolve`,
which reads the process working directory.
The capture changed the process working directory to `/` for every options row,
recorded that directory as `workingDirectory`,
and restored it afterwards.
The Rust entry point takes the working directory as an explicit input so no test changes process state.

## Normalization limits

No real system manager,
systemd unit,
Podman,
cargo-mutants campaign or host service ran.
The Podman,
cargo and shell executions used inert stand-ins in the disposable capture folder.

- `checkScopeCoverage` makes a random `coverage-*` evidence directory under its evidence root.
  The full evidence path is replaced by `<EVIDENCE>` in the captured `report` strings and rejection messages.
  The evidence file contents are recorded by their relative names under `files`.
  The evidence root itself is not recorded.
- Object key order of environment maps is not compared in Rust.
  Environment semantics are map equality with later assignments replacing earlier ones.
  The `later tag entry overrides the first value` row pins that precedence.
- `shell-body.json` execution rows record the attempt count and the first call's arguments.
  Temporary log directories and stand-in program locations are not recorded.
  The Rust tests use native `grep`,
  `true` and `printf` stand-ins in place of the capture's shell stand-ins,
  and compare the same count and delivered argument lists.
- `podman.json` rows include the raw result obtained through `runPodman` with `allowFailure: true`.
  The Rust tests feed that inert response through a stand-in command runner rather than starting Podman.
- `launcher-main.json` records `sameObject: true` for the unexpected error path.
  Rust carries a typed error with its name and message instead of a JavaScript object identity or stack trace.
- `optionsInput` rows carry a fixed working directory of `/`,
  home `/h`,
  package directory `/repo/package/mutation-test/cli-cargo-mutants` and
  fixture paths such as `/fixture/fake`.
- Attempt counts in `shell-body.json` are JSON numbers.
  The Rust request type uses an unsigned 64-bit count,
  so the CLI option validation rejects negative and fractional values before this builder;
  the captured rows pin zero and the unsafe integer above JavaScript's safe range.
- No clocks,
  random values,
  host names or image content enter the expected outcomes.
