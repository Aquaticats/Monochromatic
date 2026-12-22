# Guest cancel-and-settle driver reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
It records the TypeScript behavior of
`package/git-policy/cli/e2e/cancel-and-settle-commands-guest.ts`
before the Rust port.
The owner has not accepted the Rust port or these fixtures.
What was done,
checked and what stays open is stated in this file.

## Boundary and source revision

The capture ran at source commit
`6e6ed82e785153f75c33eebc1f583f51b9fa46b2`
with Node v26.15.1.
The TypeScript driver and every `package/git-policy/cli/bin` TypeScript source it
reaches were copied into a disposable repository-shaped folder.
`cases.json` `sources` lists the files read by the capture.
The old TypeScript and old commands were left untouched in the worktree.

The disposable copy removed the hard-wired external runner
`package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts`
before any case ran,
and no real guest,
VM,
container service,
ZFS tool,
network,
credential or installer was used.
A fixed `PATH` held only inert native stand-ins named `node`,
`mvm` and `tar`.
Each stand-in recorded its complete argument array and replayed scripted answers
from the case folder.
The `node` stand-in always exited with its scripted status,
so the recipe steps never started the hard-wired external runner.

## Fixtures

`cases.json` holds 31 cases driven by the real TypeScript entry point in
disposable case folders.
Each case records the input (`argv`,
`env`,
scripted stand-in answers and seed
files) and the normalized observed result:

- process exit status,
- standard output and standard error,
- ordered program calls (`program` and complete `args`),
- the log folder path,
  existence and permission mode,
  with the path coming from the live TypeScript `guestDriverOptions` answer for that case's argv,
- whether the snapshot folder and its removed stale entry exist,
- every remaining file under the log folder with its mode and text,
  excluding the copied `snapshot` contents except for the two existence facts.

Cases cover:

- missing or empty arguments,
  missing backend and unknown backend refusals,
- unknown step refusals and their check order against backend resolution,
- default guest name and default log directory,
- backend selection from `MVM_BACKEND` and from `--backend`,
- `create`,
  `prepare`,
  `destroy` recipe commands,
- `run` build and arm launches,
  pushes,
  pulls,
  polling and log judgments,
- launcher statuses `3` and `1` and their distinct refusals,
- build or arm ends other than zero,
  missing markers and `SKIPPED` lines,
- markers appearing inside longer lines and words merely containing `SKIPPED`,
- pull refusals when the guest holds the log or cannot be asked,
- shared-folder creation failure on `beam`,
- virtual provider hostname reads from the provider record,
- `all` ordering,
  create refusal,
  prepare refusal,
  work refusal,
  destruction refusal after work refusal,
  destruction refusal after success,
  `--keep-guest` success and failure,
- multiple failures:
  a destruction refusal printed beside the work refusal.

## Normalizations and limits

Each capture ran twice in separate output folders and
`cmp` reported `cases.json` byte-identical.

Only these normalizations were applied:

- The disposable case folder appears as `<case>`.
- The disposable repository copy appears as `<repo>`.
- The case-run home,
  runtime and temporary folders appear as
  `<home>`,
  `<runtime>` and `<tmp>`.
- The disposable stand-in `PATH` folder appears as `<standin-bin>`.
- Each case starts with the default log folder absent,
  so a case that creates it
  cannot leak existence into a later refusal case.
- No process identifier,
  clock value,
  host name,
  machine address or random value
  appears in any expected record.
- File modes were captured under the capture environment's `022` umask.
  Driver-made logs and script files are `0600`,
  directories are `0700`,
  and stand-in-created shared,
  pulled and archive files are `0644`.
  The Rust test stand-in states those stand-in modes explicitly.

Process scheduling,
timeout expiry,
signals,
live-step interruption,
real `mvm` transport and real ZFS actions are not captured.
The capture leaves `DBUS_SESSION_BUS_ADDRESS` unset and writes only under its
disposable scratch folder.

## Reproduction

The capture program is kept outside the repository as a disposable Node module
and is not committed.
From the repository root:

1. Copy the driver,
   all non-test `package/git-policy/cli/bin/*.ts` sources,
   `package.json`,
   and the three workspace packages `async-time/core`,
   `caught-value/core` and `test-harness/core` into a disposable
   repository-shaped folder beside placeholder path-crate entries.
2. Do not create
   `package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts`.
3. Put inert stand-ins named `node`,
   `mvm` and `tar` in one fixed `PATH`
   folder.
4. Remove the copy's default log folder before each case,
   then run the copied
   driver with `/usr/bin/node` and a cleaned environment holding
   only `PATH`,
   disposable `HOME`,
   `XDG_RUNTIME_DIR`,
   `TMPDIR`,
   `LANG=C`,
   `LC_ALL=C` and the stand-in case variable.
5. Write the observed records as JSON with two-space indentation and a trailing
   newline,
   and compare two independent output folders byte for byte.

The same cases are replayed by the Rust tests in
`package/git-policy/cli.e2e/tests/` without starting Node.
