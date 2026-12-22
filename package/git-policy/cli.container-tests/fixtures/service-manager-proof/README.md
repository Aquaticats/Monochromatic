# Service-manager proof reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript before any Rust edit;
open:
the Rust port and its regression tests.

## Boundary and revision

The corpus captures the behavior of the service-manager proof group at commit
`392d0f685a746ea3fcd5407dd1d0f78d623cc1c1`.
The committed TypeScript sources it covers are:

- `package/git-policy/cli/bin/service-manager-desktop.ts`
- `package/git-policy/cli/bin/service-manager-earlier-unit-text.data.ts`
- `package/git-policy/cli/bin/service-manager-install-proof-answers.ts`
- `package/git-policy/cli/bin/service-manager-install-proof-options.ts`
- `package/git-policy/cli/bin/service-manager-install-proof-the-proof-parts.ts`
- `package/git-policy/cli/bin/service-manager-install-proof.ts`
- `package/git-policy/cli/bin/service-manager-machine-the-machine-commands.ts`
- `package/git-policy/cli/bin/service-manager-machine.ts`
- `package/git-policy/cli/bin/service-manager-proof.ts`
- `package/git-policy/cli/bin/service-manager-scenario-planted-reload.ts`
- `package/git-policy/cli/bin/service-manager-scenario-steps.ts`
- `package/git-policy/cli/bin/service-manager-scenario.ts`
- `package/git-policy/cli/bin/service-manager-worktrees.ts`
- The imported helpers `container-limits.ts`,
  `native-container-scratch.ts`,
  `native-verification-process.ts`,
  `command-deadline.ts` and `process-group-stop.ts` in the same folder.

The fixture terms cover the TypeScript tests in:

- `package/git-policy/cli/bin/service-manager-worktrees.unit.test.ts`
- `package/git-policy/cli/bin/service-manager-scenario.unit.test.ts`
- `package/git-policy/cli/bin/service-manager-install-proof-options.unit.test.ts`
- `package/git-policy/cli/bin/service-manager-install-proof-answers.unit.test.ts`

## Fixture files

- `pure-cases.json`:
  exported constants,
  the earlier service unit text,
  `worktreeScript` and `starter` lines,
  desktop `describe`,
  `isAlive` and `reloadDuration` cases,
  install option parsing including every rejection sentence,
  `statusOf`,
  `nonEmptyLines` and `countsOfJournalLines` cases,
  and `isTransportFailure` cases.
- `service-proof-runs.json`:
  `service-manager-proof.ts` runs over fake command records,
  covering success,
  explicit unit and probe deadline options,
  repeated options with the last value winning,
  missing required options,
  failed commits,
  a dead desktop,
  a counted reload,
  a double recorded planted reload,
  a planted reload that did not end the desktop,
  and a failed caller.
- `install-proof-runs.json`:
  `service-manager-install-proof.ts` runs over fake command records,
  covering success,
  candidate wrapper from the environment,
  missing required options,
  a journal with no starts,
  EXEC failures,
  start-limit hits,
  failed installing and second-worktree commits,
  failed units before and after the pair,
  a wrong commit count,
  and each background commit failing.
- `machine-commands.json`:
  `inside` retrying a transport failure,
  `askedOrNothing` returning empty text after a failure,
  and `stopMachine` success and failure.
- `index.json`:
  capture commit and source file list with fixture byte counts.

Each run records its command arguments,
printed lines,
error lines,
thrown error name and message,
and every container file the fake stand-in materialized,
which includes generated unit files and fake wrapper placeholders.

## Normalization, limits and stand-ins

No real container,
user service manager,
session bus,
systemd unit,
commit service,
installation or network was used.
A disposable fake `podman` program recorded its arguments and answered the
scripts from scripted stateful rules.
It never executed a captured shell script.

The only normalizations applied are:

- the container name derived from the process id and wall clock is written
  `<container>`;
- the host scratch folder holding the machine identity file is written
  `<scratch>`;
- `podman` is the implied program word,
  so recorded arguments begin at the
  subcommand;
- `CONTAINER_LIMIT_DISK_WEIGHT=off` is fixed for deterministic shared limit
  arguments;
- the fake `date +%s` answers `1760000000` so the journal read is stable;
- the fake manager log uses one fixed finished reload line.

Generated unit files are stored under their container path in `files`,
and their bytes are exact for the captured probe deadlines and earlier release.
No clock reading,
process id,
host path,
machine identifier,
credential or network address appears in an expected value.

Limits of the corpus:

- Real podman startup,
  real systemd journal records,
  real wrapper behavior and elapsed durations are outside this fake boundary.
- A real supervisor failed start or timeout is not captured.
- The TypeScript `service-manager-proof.ts` option reader is not exported,
  so its defaults and repeated-option rule are captured through proof runs
  and its missing-option refusal through the run outcome.
- `planted-not-killed` takes its documented wait in the TypeScript capture,
  while the fixture records only its readings and verdict.
- Container removal in the TypeScript proof uses parallel promises;
  each captured run starts one machine,
  so ordering among several removals is
  not fixed by this corpus.

The capture generator and fake `podman` are disposable and not committed.

## Reproduction

See `REPRODUCE.md`.
