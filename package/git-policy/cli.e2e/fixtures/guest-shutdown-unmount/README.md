# Guest shutdown-unmount driver reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
They record the TypeScript behavior of
`package/git-policy/cli/e2e/shutdown-unmount-guest.ts` and
`package/git-policy/cli/e2e/shutdown-unmount-guest-scripts.ts`
before the Rust port.
The owner has not accepted the Rust port or these fixtures.

## Boundary

These fixtures are the durable oracle for the Rust module and
`check_guest_shutdown_unmount` binary.
They capture the parent driver's options,
backend resolution,
command arguments,
guest and log paths,
stdout,
stderr,
error names and messages,
written log files and file modes,
and the two script constants and builders.
They do not define Rust names,
crate layout,
task bindings,
shared interfaces or production rollout.

The capture never contacted a real guest,
VM or container service,
ZFS tool,
network,
provider,
credential,
installer or system state.
A disposable copy of the package ran with a fixed `PATH` of inert local stand-ins
for `mvm`,
`node` and `tar`,
including a temporary capture copy whose hard-wired external runner was removed
so no command escaped the fixture.
The stand-ins answered from each case's own input file and ran no shell scripts.
No real shutdown,
mount or guest action was performed.

## Captured revision

Captured at the worktree commit checked out before the fixture commit,
`6e6ed82e785153f75c33eebc1f583f51b9fa46b2`.
The captured TypeScript files were unchanged by the fixture commit.

- `package/git-policy/cli/e2e/shutdown-unmount-guest.ts`
- `package/git-policy/cli/e2e/shutdown-unmount-guest-scripts.ts`

The capture ran with Node `v26.15.1`.

## Determinism and normalization

Every case ran twice in separate Node processes and the two whole documents
were byte-identical.
Temporary case folders are written as `<case>` and the disposable repository root as `<repo>`.
Stack frames and logger timestamps are excluded from error records.
The `node` stand-in records only the named home and XDG variables,
the `mvm` stand-in records each invocation's argument words,
and no stand-in writes nondeterministic output.
Folders are made with mode `700` and logs with mode `600`,
matching the driver's explicit modes without relying on the capture host's umask.
No temporary path or machine field remains in a fixture.

## Driver cases

`driver_cases.json` holds 31 cases over the actual TypeScript driver entry point.
Its `input` names the argument words,
backend word,
optional `CHECK_HOME`,
answers and shared-folder files.
Its `expected` records the exit status,
stdout,
console stderr lines,
the name and message of a caught error,
every `mvm`,
`node` and `tar` invocation with the environment it saw,
the log directory's modes and files,
and the machine stores under the started home and a named `CHECK_HOME`.

The cases cover:

- the `shutdown-unmount-guest.ts` half of
  `guest-drivers-ask-whether-their-guest-is-listed.unit.test.ts`:
  an unreadable listing,
  a listing that names this guest and
  a listing that names another guest;
- the `shutdown-unmount-guest.ts` half of
  `a-check-gives-its-children-a-home.unit.test.ts`:
  a named `CHECK_HOME` reaches the recipe child and its store,
  and a run with no named home inherits the started home and writes there;
- the options and defaults of
  `guest-driver-commands-name-env-local-json.unit.test.ts`
  and the usage line that stays in the old TypeScript file;
- backend resolution from `--backend`,
  `MVM_BACKEND`,
  a missing backend and
  an unknown backend;
- the five step words `create`,
  `prepare`,
  `run`,
  `destroy` and
  `all`,
  an unknown step and a missing step word;
  `--name`,
  `--log-dir`,
  `--keep-guest` and `--backend`;
- failures in the listing,
  recipe steps,
  snapshot archive and push,
  pool script,
  launcher statuses,
  detached script status,
  pulled arm log markers,
  a skipped arm line and
  a failed pull;
- `all` with a failed create,
  prepare or work step,
  a failed work step whose destroy also fails,
  `--keep-guest` after a failed work step,
  and a successful whole run.

## Script cases

`scripts_cases.json` holds the exported constants,
`armEnvironmentLines` for two guest names,
`buildScript()` and
`armScript()` for two guest names,
byte for byte from the actual TypeScript module.

## Limitations

- The stand-ins do not execute the guest shell scripts.
  That they are constructed byte for byte is pinned by `scripts_cases.json`;
  the files written to the log folder are pinned by the driver cases.
- The detached completion timeout path is not captured here:
  a timeout case would wait out the driver's complete timing bound.
  The shared completion state machine owns that branch and is captured by
  the container-tests corpus.
- The `environment` record of the `node` stand-in lists only the named home,
  XDG,
  temporary and `DBUS_SESSION_BUS_ADDRESS` variables,
  so unrelated inherited variables are deliberately absent from the fixture.
- Logger timestamps and stack traces are excluded because they vary with the
  capture process;
  the error name and message are kept whole.

## Reproduction commands

The capture ran the unmodified TypeScript entry point from a disposable copy
of `package/git-policy/cli/e2e` and `bin` beside a disposable package-shaped
stand-in tree.
The copy's external program runner was replaced by an in-process fixed-`PATH`
stand-in dispatcher,
and the `mvm`,
`node` and `tar` stand-ins answered from each case's input file.
Run from the repository root:

```sh
# package/git-policy/cli.e2e/fixtures/guest-shutdown-unmount/README.md
# The stand-ins live under a disposable folder and never start a guest or service.
node --version
export PATH="<disposable-copy>/bin:/usr/bin:/bin"
export HOME="<case>/started-home"
export XDG_RUNTIME_DIR="<case>/started-runtime"
export MVM_BACKEND=ovh
node <disposable-copy>/package/git-policy/cli/e2e/shutdown-unmount-guest.ts \
  create --name zh-r1 --log-dir <case>/logs
```

Each case in `driver_cases.json` is replayed with its recorded `argv`,
backend,
environment variables,
answers and shared-folder files;
the log folder,
machine stores,
exit status and complete invocation list are compared with `expected`.
