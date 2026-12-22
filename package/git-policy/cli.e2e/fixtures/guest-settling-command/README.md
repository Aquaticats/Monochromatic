# Guest settling-command driver reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
It records the TypeScript behavior of
`package/git-policy/cli/e2e/settling-command-guest.ts`
before the Rust port.
The owner has not accepted the Rust port or these fixtures.
What was done,
checked and what stays open is stated in this file.

## Boundary and source revision

The capture ran at source commit
`6e6ed82e785153f75c33eebc1f583f51b9fa46b2`
with Node v26.15.1.
The TypeScript driver and every reachable `package/git-policy/cli/bin` TypeScript source
were copied into a disposable repository-shaped folder per case.
`cases.json` `sources` lists the files read by the capture.
The old TypeScript and old commands were left untouched in the worktree.

The disposable copy replaced the hard-wired external runner path in
`mvm-guest-recipe-step.ts` with the literal `<recipe-driver>` before any case ran,
and created no runner file there.
No real guest,
VM,
container service,
ZFS tool,
network,
credential or installer was used.
A fixed `PATH` held only inert Node stand-ins named `node`,
`mvm` and `tar`.
Each stand-in recorded its complete argument array and replayed scripted answers
from the case folder.

## Fixtures

`cases.json` holds 52 cases driven by the real TypeScript entry point in disposable case folders.
Each case records the input (`argv`,
`env`,
scripted stand-in answers and seed files) and the normalized observed result:

- process exit status,
- standard output and standard error,
- ordered program calls (`program` and complete `args`),
- the log folder path,
  existence and permission mode,
- whether the snapshot folder and its removed stale entry exist,
- every remaining file under the log folder with its mode and text,
  excluding the copied `snapshot` contents except for the two existence facts.

Cases cover:

- missing or empty backend,
  unknown backend from the environment or the flag,
  unknown step,
  empty step and missing arguments,
- defaults for guest name and log directory,
- backend flag precedence over `MVM_BACKEND`,
  empty backend flag falling through to the environment,
- `create`,
  `prepare` and `destroy` recipe commands,
  including extra `--image` and `--kernel-release` words and their empty-value omission,
- refused recipe steps,
- `run` success for libvirt,
  OVH and the virtual provider with a recorded libvirt provider,
- `run` build and arm launches,
  pushes,
  pulls,
  tail queries and log judgments,
- launcher statuses 3 and 1,
  and their distinct refusals,
- build or arm log endings other than zero,
  empty pulled logs and logs without a status line,
- missing markers,
  markers inside longer lines,
  a `SKIPPED` line and a word merely containing `SKIPPED`,
  and missing-marker check order before the `SKIPPED` check,
- pull refusals when the guest holds the log,
  cannot be asked or reports it absent,
- shared-folder creation failure on Beam,
- `run` refusals from `tar` and `mvm push`,
- `all` ordering,
  create refusal,
  prepare refusal,
  work refusal,
  destruction refusal after work refusal,
  destruction refusal after success,
  `--keep-guest` success and failure,
  and multiple failures with a destruction refusal printed beside the work refusal.

## Normalizations and limits

Each capture ran twice in separate output folders and
`cmp` reported `cases.json` byte-identical.

Only these normalizations were applied:

- The disposable case folder appears as `<case>`.
- The disposable repository mirror appears as `<repo>`.
- The case home,
  runtime and temporary folders appear as `<home>`,
  `<runtime>` and `<tmp>`.
- The disposable stand-in `PATH` folder appears as `<standin-bin>`.
- The hard-wired recipe driver path appears as `<recipe-driver>`.
- No process identifier,
  clock value,
  host name,
  machine address or random value appears in any expected record.

Process scheduling,
timeout expiry,
signals,
live-step interruption,
real `mvm` transport and real ZFS actions are not captured.
The capture leaves `DBUS_SESSION_BUS_ADDRESS` unset and writes only under its disposable scratch folder.

The TypeScript driver scans flags by hand and ignores unknown flags,
while the Rust port uses clap for its documented flags.
The captured cases pass documented flags after the step word;
Rust CLI tests cover rejected grammar inputs separately.

## Reproduction

The capture program is kept outside the repository as a disposable Node module
and is not committed.
From the repository root:

1. Copy the reachable TypeScript files into a disposable repository-shaped mirror,
   preserving `package/git-policy/cli`.
2. Replace the `RECIPE_DRIVER` path expression in the copied
   `mvm-guest-recipe-step.ts` with the literal `<recipe-driver>`,
   and create no ZFS recipe runner file.
3. Seed placeholder files for every wrapper snapshot entry under the mirror's `package` folders.
4. Put inert Node stand-ins named `node`,
   `mvm` and `tar` in one fixed `PATH` folder.
5. Run the copied driver with `/usr/bin/node` and a cleaned environment holding
   only `PATH`,
   disposable `HOME`,
   `XDG_RUNTIME_DIR`,
   `TMPDIR`,
   `LANG=C`,
   `LC_ALL=C` and the stand-in case variables.
6. Write the observed records as JSON with two-space indentation and a trailing newline,
   and compare two independent output folders byte for byte.

The same cases are replayed by the Rust tests in
`package/git-policy/cli.e2e/tests/` without starting Node.
