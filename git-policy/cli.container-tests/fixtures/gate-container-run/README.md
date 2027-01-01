# Gate container run reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript before any Rust edit;
open:
the Rust port and its nextest test binding.

## Boundary and revision

These fixtures freeze the behavior of these TypeScript modules at commit `2d62fe86f14607f7458401a242d814985ab8f450`:

- `package/git-policy/cli/bin/native-gate-container.ts`
- `package/git-policy/cli/bin/native-gate-container-id-file.ts`
- `package/git-policy/cli/bin/native-gate-container-processes.ts`
- `package/git-policy/cli/bin/native-gate-run-containers.ts`
- `package/git-policy/cli/bin/native-gate-run.ts`

Their captured tests cover every term of these TypeScript test files:

- `package/git-policy/cli/bin/native-gate-container.unit.test.ts`
- `package/git-policy/cli/bin/native-gate-container-processes.unit.test.ts`
- `package/git-policy/cli/bin/native-gate-run-containers.unit.test.ts`
- `package/git-policy/cli/bin/native-gate-run.unit.test.ts`

The container ID file has no separate unit test file;
its terms live in `native-gate-container.unit.test.ts`.

Outside this corpus:

- any real container,
  Podman daemon,
  live host service,
  guest or provisioning
- real network access or public network calls
- a real gate image build or gate run
- a real systemd unit or host installer
- mutation campaigns and planted-control runs
- TypeScript generators (not committed)

## Fixture groups

- `constants.json`:
  exported deadline and poll constants of the runner,
  ID file reader and process reader.
- `process-labels.json`:
  `processLabelOf` over nextest exact filters,
  program plus first argument,
  program alone,
  empty argv,
  an exact filter with no following word,
  repeated exact filters,
  relative and trailing-slash programs.
- `container-processes.json`:
  `containerProcesses` over missing,
  empty and duplicate control-group listings,
  missing process records,
  a directory where a list belongs,
  and live children with normalized process numbers and resident sizes.
- `run-containers.json`:
  run id,
  container identities,
  both ID file paths and records before and after reported IDs,
  including a trailing slash evidence directory.
- `container-id-file.json`:
  `containerIdWhenWritten` with pre-written,
  trimmed,
  whitespace-only and unreadable ID files,
  an ID written during the wait,
  a client that ends before or right after writing,
  and a wait whose deadline passes;
  `announceContainerId` printed lines and started IDs for written,
  client-ended and deadline answers.
- `command-runner.json`:
  `stepNameOf`,
  `runGateCommand` for stdout,
  nonzero status,
  both streams,
  deadline,
  missing program,
  signal-ended command,
  working directory,
  environment and output past the 16 MiB capture limit;
  `runGateCommandOrThrow` for success,
  failure with last lines,
  deadline and refused start.
- `container-run.json`:
  `runGateContainer` over a disposable stand-in `podman`:
  run and removal argument arrays,
  identity name and label,
  limits,
  ID file reporting,
  memory-watch hook and memory kill line,
  deadline stop including a child that ignores `SIGTERM`,
  a descendant that holds an output pipe,
  nonzero client status with and without `allowFailure`,
  missing and empty ID files,
  allowed nonzero removal status,
  and output past the 64 MiB capture limit.

## How a case is read

Every fixture is a JSON object with `about`,
`captureCommit`,
`sources`,
`normalizedFields` and its cases.

- `process-labels.json` and `container-processes.json`:
  `cases`.
- `run-containers.json`:
  `cases` with `observations` and `recordsAfterEachAction`.
- `container-id-file.json`:
  `waitCases` and `announceCases`.
- `command-runner.json`:
  `stepNameCases`,
  `commandCases` and `throwCases`.
- `container-run.json`:
  `cases` with `ok`,
  `outcome` or `error`,
  recorded stand-in `calls`,
  `started` IDs,
  printed `lines`,
  `watched` IDs and `stopped`.

Naming line text,
container identities and the memory kill line are recorded in each case's input
as values captured from the live TypeScript identity and memory modules.
The Rust tests inject these values through the typed naming and measurement hooks,
so the runner tests check the hooks' arguments,
ordering and output wiring without duplicating the concurrent naming and measurement modules.

The committed fixtures contain no Node program,
shell program or TypeScript generator.
The capture used disposable stand-ins under the run's scratch folder.

## Parsed versus accepted as evidence

- `run-containers.json` and `container-run.json`:
  manifest-facing records are ordinary JSON objects and are not proof by themselves.
- `container-id-file.json`:
  parsed as ID-wait and announcement observations;
  never accepted as campaign proof.
- `command-runner.json` and `container-processes.json`:
  parsed as command and process observations;
  never accepted as campaign proof.
- `constants.json`:
  exported constants,
  not a record kind.

## Normalizations and limits

Every fixture was captured twice into separate disposable directories,
and `diff -r` reported both trees byte-identical.

Only these normalizations were applied:

- The disposable case root is recorded as `<root>`;
  the capture scratch parent is not recorded.
- Text after the colon in an OS error or refusal message is recorded as `<runtime-error>`
  where the operating system wording differs between Node and Rust.
- Live child process numbers are recorded as `<live-pid>` or `<other-pid>`;
  positive resident set sizes are recorded as `<positive-rss>`.
- In the command-runner capture-limit case,
  the repeated `a` stdout is recorded as an object with `repeatedChar`,
  `length` and `allSame` instead of the 16 MiB string.
- Timing values,
  elapsed durations,
  process start times and sample timestamps are not recorded.
- The disposable command stand-in appears as the program word `gate-child-test-program`;
  Rust tests use the native test helper with the same scenario words.
- The signal-ended command's Node `Command failed:` problem text is recorded as
  `<signal-command-failed>` because it names the disposable Node script text.
- Podman stand-in behavior is described by scenario fields in the input;
  no stand-in program is committed.

Limitations and gaps:

- The naming module,
  memory measurement module and evidence directory reader are concurrent modules;
  their captured values are hook inputs here,
  not reimplemented production code.
- `containerProcesses` live cases normalize process numbers and resident sizes;
  deterministic ordering and count narrowing are additionally tested with injected process observations.
- A removal that times out at its own 120 s bound is not captured by the TypeScript run,
  because the constant is not injectable;
  the Rust cleanup deadline is covered by its own focused test.
- No real container,
  live Podman daemon,
  gate image,
  unit,
  network or host service is used.

## Reproduction

See `REPRODUCE.md` for the capture and recheck steps.
